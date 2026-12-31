//! Where the time of installing and removing the add-on Prohlížeč goes
//! (U-145: spec features/app/addons.md, the installation in Windows).
//! A measurement, not a check: it runs only with `BOXMYBOT_TIMING` and
//! `BOXMYBOT_VM` and prints the time of each step.
#![cfg(all(feature = "mcp", feature = "test-hooks"))]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use boxmybot::linux::{Config, Linux, NotReady};

#[tokio::test(flavor = "multi_thread")]
async fn time_the_steps_of_the_browser_addon() {
    let (Some(_), Some(image)) = (
        std::env::var_os("BOXMYBOT_TIMING"),
        std::env::var_os("BOXMYBOT_VM").map(PathBuf::from),
    ) else {
        return;
    };
    #[cfg(unix)]
    boxmybot::vm_process::LAUNCHER.get_or_init(|| env!("CARGO_BIN_EXE_boxmybot").into());
    let dir = tempfile::tempdir().unwrap();
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(1024)),
        gate: Some(std::sync::Arc::new(boxmybot::gate::Gate::new(
            dir.path().join("projects.yaml"),
            dir.path().join("gate.yaml"),
            boxmybot::gate::World::real(),
        ))),
    });
    let started = Instant::now();
    let call = loop {
        match linux.ready() {
            Ok(call) => break call,
            Err(NotReady::Starting) if started.elapsed() < Duration::from_secs(600) => {
                tokio::time::sleep(Duration::from_millis(300)).await;
            }
            Err(e) => panic!("{e:?}"),
        }
    };
    println!("STEP linux-start {:.1}", started.elapsed().as_secs_f64());
    // The gate of the namespace `system` opens with the first system-apt.
    call.system_apt("repair", &[]).await.unwrap();
    for (name, no_flush, discard) in [
        ("flush, discard", false, true),
        ("no-flush, discard", true, true),
        ("no-flush, nodiscard", true, false),
    ] {
        call.set_system_no_flush(no_flush).await.unwrap();
        let mount = if discard { "discard" } else { "nodiscard" };
        call.as_root_for_tests(&format!("mount -o remount,{mount} /mnt/system"))
            .await
            .unwrap();
        println!("--- {name}");
        let t = Instant::now();
        let out = call.system_apt("install", &["chromium"]).await;
        println!(
            "STEP install {:.1} ok {}",
            t.elapsed().as_secs_f64(),
            out.is_ok()
        );
        let t = Instant::now();
        let out = call.system_apt("purge", &["chromium"]).await;
        println!(
            "STEP purge {:.1} ok {}",
            t.elapsed().as_secs_f64(),
            out.is_ok()
        );
        let t = Instant::now();
        let _ = call.as_root_for_tests("fstrim /mnt/system; sync").await;
        println!("STEP fstrim {:.1}", t.elapsed().as_secs_f64());
    }
    drop(call);
    linux.stop(Duration::from_secs(30)).await;
}
