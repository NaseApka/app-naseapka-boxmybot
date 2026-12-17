//! The built-in browser with a real Chromium (spec features/browser/page.md
//! §Akceptační kritéria). Needs `BOXMYBOT_CHROMIUM`; in a container also
//! `BOXMYBOT_CHROMIUM_NO_SANDBOX`. Without it nothing runs.
#![cfg(feature = "mcp")]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use boxmybot::browser::{self, Viewport};
use boxmybot::browser_proxy::{self, Routes, Stream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const PAGE: &str = r#"<!doctype html><html><head><title>Start</title><meta name="viewport" content="width=device-width">
<style>@media (max-width: 500px) { body { background: rgb(255, 0, 0); } }</style></head>
<body><div id="app"></div>
<img src="https://blocked.example/x.png">
<script>
document.getElementById('app').textContent = 'made by script';
document.title = (matchMedia('(max-width: 500px)').matches ? 'narrow' : 'wide') + innerWidth;
console.error('something is wrong');
Promise.reject(new Error('not handled'));
undefinedFunction();
</script></body></html>"#;

/// A server of the project: answers every request with the page.
async fn project_server() -> Stream {
    let (ours, mut theirs) = tokio::io::duplex(1 << 16);
    tokio::spawn(async move {
        let mut buf = vec![0u8; 8192];
        let _ = theirs.read(&mut buf).await;
        let answer = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{PAGE}",
            PAGE.len()
        );
        let _ = theirs.write_all(answer.as_bytes()).await;
    });
    Box::new(ours)
}

fn chromium() -> Option<PathBuf> {
    std::env::var_os("BOXMYBOT_CHROMIUM").map(PathBuf::from)
}

fn processes() -> usize {
    let out = std::process::Command::new("sh")
        .args(["-c", "pgrep -f 'boxmybot-browse[r]-' | wc -l"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse()
        .unwrap_or(0)
}

#[tokio::test(flavor = "multi_thread")]
async fn page_status_screenshot_and_isolation() {
    let Some(exe) = chromium() else {
        eprintln!("BOXMYBOT_CHROMIUM is not set, nothing tested");
        return;
    };
    let outside = Arc::new(Mutex::new(Vec::new()));
    let seen = outside.clone();
    let routes = Arc::new(Routes {
        project: Box::new(|port| {
            Box::pin(async move {
                if port == 8000 {
                    Ok(project_server().await)
                } else {
                    Err("nothing listens".to_owned())
                }
            })
        }),
        outside: Box::new(move |host, port| {
            seen.lock().unwrap().push(format!("{host}:{port}"));
            Box::pin(async { Err("blocked".to_owned()) })
        }),
    });
    let (proxy, task) = browser_proxy::start(routes).await.unwrap();
    let url = "http://localhost:8000/";
    let desktop = Viewport::of(None, None, None).unwrap();
    let (e, x) = (exe.clone(), url.to_owned());
    let (report, shot) =
        tokio::task::spawn_blocking(move || browser::visit(&e, proxy, &x, desktop, Some(false)))
            .await
            .unwrap()
            .unwrap();
    // Criterion 1: content made by JavaScript.
    assert_eq!(report.http_status, Some(200), "{report:?}");
    assert_eq!(report.title, "wide1280");
    let shot = shot.unwrap();
    assert_eq!((shot.width, shot.height), (1280, 800));
    // Criterion 2: errors of the script.
    assert!(
        report
            .console
            .iter()
            .any(|m| m.text.contains("something is wrong")),
        "{report:?}"
    );
    assert!(
        report
            .exceptions
            .iter()
            .any(|m| m.text.contains("undefinedFunction")),
        "{report:?}"
    );
    assert!(
        report
            .exceptions
            .iter()
            .any(|m| m.text.contains("not handled")),
        "{report:?}"
    );
    // Criterion 5: other domains only through the gate.
    // Nothing of Chromium itself: the agent would see it as blocked.
    let asked = outside.lock().unwrap().clone();
    assert!(!asked.is_empty());
    assert!(
        asked.iter().all(|t| t == "blocked.example:443"),
        "{asked:?}"
    );
    assert!(
        report
            .failed_requests
            .iter()
            .any(|f| f.url.contains("blocked.example")),
        "{report:?}"
    );
    // Criterion 4: the narrow screen on mobile.
    let mobile = Viewport::of(Some("mobile"), None, None).unwrap();
    let (e, x) = (exe.clone(), url.to_owned());
    let (report, shot) =
        tokio::task::spawn_blocking(move || browser::visit(&e, proxy, &x, mobile, Some(true)))
            .await
            .unwrap()
            .unwrap();
    assert_eq!(report.title, "narrow390");
    assert_eq!(shot.unwrap().width, 390 * 3);
    // Another port of this computer and file:// are not reachable.
    let (e, p) = (exe.clone(), proxy);
    let (report, _) = tokio::task::spawn_blocking(move || {
        browser::visit(&e, p, "http://localhost:9999/", desktop, None)
    })
    .await
    .unwrap()
    .unwrap();
    assert!(
        report.navigation_error.is_some() || report.http_status != Some(200),
        "{report:?}"
    );
    // Criterion 3: no Chromium and no profile stay.
    std::thread::sleep(std::time::Duration::from_millis(500));
    assert_eq!(processes(), 0);
    let left: Vec<_> = std::fs::read_dir(std::env::temp_dir())
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("boxmybot-browser-")
        })
        .collect();
    assert!(left.is_empty(), "{left:?}");
    task.abort();
}
