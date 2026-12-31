//! A template from a link against a local test server on 127.0.0.1 (spec
//! features/templates/templates.md §Rozhraní zdroje, criteria 6, 7 and 10).
#![cfg(feature = "mcp")]

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use boxmybot::template_source::{Https, sha256_hex};
use boxmybot::template_updates::{Ctx, Status, TemplateUpdates};
use boxmybot::templates::SourceState;

const ID: &str = "b5c29f0e-a192-4e75-a416-8d7685c06619";

/// Status, content type and body by path; `None` never answers.
type Routes = Arc<Mutex<BTreeMap<String, Option<(u16, &'static str, Vec<u8>)>>>>;

fn serve() -> (String, Routes) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let routes: Routes = Arc::default();
    let shared = routes.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let routes = shared.clone();
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                reader.read_line(&mut first).unwrap();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                }
                let path = first.split(' ').nth(1).unwrap_or("/").to_owned();
                let answer = routes.lock().unwrap().get(&path).cloned();
                let (status, kind, body) = match answer {
                    Some(Some(a)) => a,
                    Some(None) => {
                        std::thread::sleep(Duration::from_secs(10));
                        return;
                    }
                    None => (404, "text/plain", b"no".to_vec()),
                };
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(&body);
            });
        }
    });
    (base, routes)
}

/// A version signed by the author's key (`templates/R15`).
fn zip_of(version: &str, files: &[(&str, &str)]) -> Vec<u8> {
    use sha2::Digest;
    let key = ssh_key::PrivateKey::from(ssh_key::private::Ed25519Keypair::from_seed(&[1; 32]));
    let manifest = format!(
        "id: {ID}\nname: Web\nversion: \"{version}\"\npublic_key: {}\n",
        key.public_key().to_openssh().unwrap()
    );
    let mut all = vec![("boxmybot-template.yaml", manifest.as_str())];
    all.extend_from_slice(files);
    let hashes = all
        .iter()
        .map(|(p, t)| ((*p).to_owned(), sha2::Sha256::digest(t.as_bytes()).into()))
        .collect();
    let digest = boxmybot::templates::content_digest(&hashes);
    let signature = ssh_key::SshSig::sign(
        &key,
        "boxmybot-template",
        ssh_key::HashAlg::Sha512,
        digest.as_bytes(),
    )
    .unwrap()
    .to_pem(ssh_key::LineEnding::LF)
    .unwrap();
    all.push(("boxmybot-signature.sig", signature.as_str()));
    let mut out = std::io::Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut out);
        let options = zip::write::SimpleFileOptions::default();
        for (name, text) in all {
            zip.start_file(name, options).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    }
    out.into_inner()
}

fn publish(routes: &Routes, versions: &[(&str, Vec<u8>)]) {
    let mut entries = Vec::new();
    let mut r = routes.lock().unwrap();
    for (v, bytes) in versions {
        r.insert(
            format!("/kurz/{v}.zip?t=SECRET"),
            Some((200, "application/zip", bytes.clone())),
        );
        entries.push(serde_json::json!({"version": v, "url": format!("{v}.zip?t=SECRET"), "sha256": sha256_hex(bytes)}));
    }
    let list = serde_json::json!({"boxmybot_template_source": 1, "id": ID, "versions": entries});
    r.insert(
        "/kurz/web?token=SECRET".into(),
        Some((200, "application/json", list.to_string().into_bytes())),
    );
}

#[derive(Default)]
struct Vault(Mutex<BTreeMap<String, Vec<u8>>>);

impl boxmybot::vault::Vault for Vault {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        Ok(self.0.lock().unwrap().get(name).cloned())
    }
    fn set(&self, name: &str, value: &[u8]) -> Result<(), String> {
        self.0.lock().unwrap().insert(name.into(), value.into());
        Ok(())
    }
    fn delete(&self, name: &str) -> Result<(), String> {
        self.0.lock().unwrap().remove(name);
        Ok(())
    }
    fn clear(&self) -> Result<(), String> {
        self.0.lock().unwrap().clear();
        Ok(())
    }
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(files_under(&path));
        } else {
            out.push(path);
        }
    }
    out
}

#[test]
fn a_template_from_a_link_gets_versions_and_tells_an_invalid_or_silent_source() {
    boxmybot::i18n::apply(Some("cs"));
    let (base, routes) = serve();
    let link = format!("{base}/kurz/web?token=SECRET");
    publish(&routes, &[("1.0", zip_of("1.0", &[("a.txt", "1")]))]);
    let dir = tempfile::tempdir().unwrap();
    let ctx = Ctx {
        templates_dir: dir.path().join("data"),
        state: dir.path().join("state.yaml"),
        vault: Some(Arc::new(Vault::default())),
        fetch: Arc::new(Https::with_wait(true, Duration::from_secs(2))),
    };
    // Adding from the link (criterion 3: name, version, host).
    let (_, preview) = boxmybot::template_updates::fetch_newest(&ctx, &link).unwrap();
    assert_eq!(
        (preview.name.as_str(), preview.version.as_str()),
        ("Web", "1.0")
    );
    let added = boxmybot::template_updates::add_link(&ctx, &link, vec![], 1).unwrap();
    assert_eq!(added.host.as_deref(), Some(&base["http://".len()..]));
    let project = dir.path().join("root/web");
    std::fs::create_dir_all(&project).unwrap();
    boxmybot::access::fill_from_template(&ctx.templates(), &ctx.state, &project, ID).unwrap();
    let updates = TemplateUpdates::default();
    assert_eq!(updates.check(&ctx, &project), Status::UpToDate);
    // Criterion 7: a new version on the source makes the request.
    publish(
        &routes,
        &[
            ("1.0", zip_of("1.0", &[("a.txt", "1")])),
            ("1.1", zip_of("1.1", &[("a.txt", "2")])),
        ],
    );
    assert_eq!(updates.check(&ctx, &project), Status::AwaitingUser);
    let request = updates.request(&project).unwrap();
    assert_eq!(request.missing, ["1.1"]);
    assert_eq!(request.changes[0].changed, ["a.txt"]);
    updates.deny(&project);
    assert_eq!(updates.check(&ctx, &project), Status::AwaitingUser);
    updates.deny(&project);
    // Criterion 10: 403 is an invalid link, the project stays.
    let state_before = std::fs::read(&ctx.state).unwrap();
    routes.lock().unwrap().insert(
        "/kurz/web?token=SECRET".into(),
        Some((403, "text/plain", b"gone".to_vec())),
    );
    assert_eq!(updates.check(&ctx, &project), Status::InvalidLink);
    let t = ctx.templates().get(ID).unwrap();
    assert_eq!(t.source_state, SourceState::InvalidLink);
    assert_eq!(
        boxmybot::template_source::SourceError::InvalidLink.text(),
        "Šablonu nejde aktualizovat: odkaz už neplatí, například po odhlášení z kurzu. Projekt zůstal beze změny."
    );
    assert_eq!(
        boxmybot::template_source::SourceError::Unavailable.text(),
        "Zdroj šablony teď neodpovídá. Appka to zkusí znovu při další kontrole."
    );
    // templates/R14: a link of another template, a missing link, a faulty version.
    use boxmybot::template_source::SourceError;
    assert_eq!(
        SourceError::OtherTemplate { name: "Web".into() }.text(),
        "Odkaz patří jiné šabloně. Vložte odkaz na šablonu Web."
    );
    assert_eq!(
        SourceError::NoLink.text(),
        "Šablona nemá uložený odkaz. Vložte ho znovu."
    );
    assert_eq!(
        SourceError::BadVersion {
            version: "2".into(),
            reason: "zip neodpovídá kontrolnímu součtu sha256 ze seznamu verzí.".into()
        }
        .text(),
        "Verze 2 ze zdroje je vadná: zip neodpovídá kontrolnímu součtu sha256 ze seznamu verzí."
    );
    // A source that does not answer in time is unavailable.
    routes
        .lock()
        .unwrap()
        .insert("/kurz/web?token=SECRET".into(), None);
    assert_eq!(updates.check(&ctx, &project), Status::Unavailable);
    assert_eq!(std::fs::read(&ctx.state).unwrap(), state_before);
    assert_eq!(std::fs::read_to_string(project.join("a.txt")).unwrap(), "1");
    // The next check tries again.
    publish(
        &routes,
        &[
            ("1.0", zip_of("1.0", &[("a.txt", "1")])),
            ("1.1", zip_of("1.1", &[("a.txt", "2")])),
        ],
    );
    assert_eq!(updates.check(&ctx, &project), Status::AwaitingUser);
    // Criterion 6: the link is in no file of the app's data.
    for file in files_under(dir.path()) {
        let bytes = std::fs::read(&file).unwrap();
        assert!(
            !String::from_utf8_lossy(&bytes).contains("SECRET"),
            "{}",
            file.display()
        );
    }
    assert!(ctx.link(ID).unwrap().contains("SECRET"));
}
