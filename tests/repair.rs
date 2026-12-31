//! Self-repair with a real emulator (spec features/app/repair.md
//! §Akceptační kritéria 1 and 2). Needs `BOXMYBOT_VM` (the folder made by
//! `scripts/test_vm.sh`) and `BOXMYBOT_ADDONS` (the add-ons download their
//! packages); without them nothing runs.
//!
//! Criterion 1 ends the core for real: each run of the core is a child
//! process of this test (the test binary started again with `ROLE`), the
//! test kills it and its emulator with SIGKILL at a random moment of the
//! operation and starts the next run, which has to repair without any step
//! of the user.
#![cfg(all(feature = "mcp", feature = "test-hooks", target_os = "linux"))]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use boxmybot::addon_service::AddonService;
use boxmybot::addons::Shown;
use boxmybot::health::{self, Problem};
use boxmybot::linux::{Call, Command, Config, Linux, NotReady, Project};
use boxmybot::project_fs::ProjectFs;
use boxmybot::repair::{OperationKind, Repaired};
use boxmybot::store::{self, State};

/// What the started run of the core does: `prepare`, `work` or `check`,
/// then the operation, e.g. `work addon_install`.
const ROLE: &str = "REPAIR_TEST_ROLE";
/// The folder of one test: state, disks, project.
const DIR: &str = "REPAIR_TEST_DIR";

const OPERATIONS: [OperationKind; 4] = [
    OperationKind::SystemSwap,
    OperationKind::AddonInstall,
    OperationKind::AddonUninstall,
    OperationKind::InstallPackage,
];

fn image() -> Option<PathBuf> {
    boxmybot::vm_process::LAUNCHER.get_or_init(|| env!("CARGO_BIN_EXE_boxmybot").into());
    std::env::var_os("BOXMYBOT_ADDONS")?;
    std::env::var_os("BOXMYBOT_VM").map(PathBuf::from)
}

fn kind_of(code: &str) -> OperationKind {
    OPERATIONS
        .into_iter()
        .find(|k| k.code() == code)
        .unwrap_or_else(|| panic!("unknown operation {code}"))
}

/// One run of the core over the folder of the test.
struct Core {
    dir: PathBuf,
    state: PathBuf,
    linux: Linux,
    addons: AddonService,
    project: Project,
}

impl Core {
    /// Made the way the core makes it: the repair is connected before the
    /// first start of Linux, the clean-up runs when Linux is ready.
    fn new(dir: &Path) -> (Self, boxmybot::repair::AtStart) {
        let state = dir.join("state.yaml");
        let data = dir.join("data");
        let gate = Arc::new(boxmybot::gate::Gate::new(
            dir.join("projects.yaml"),
            dir.join("gate.yaml"),
            boxmybot::gate::World::real(),
        ));
        let linux = Linux::new(Config {
            image: image().unwrap(),
            data,
            memory_mb: Box::new(|| Ok(1024)),
            gate: Some(gate),
        });
        let at_start = boxmybot::repair::connect(&linux, &state);
        for item in &at_start.repaired {
            health::report(Problem::Repaired(*item));
        }
        let handle = tokio::runtime::Handle::current();
        let addons = AddonService::new(linux.clone(), state.clone(), handle.clone());
        {
            let (l, s, a) = (linux.clone(), state.clone(), addons.clone());
            linux.set_ready_listener(move || {
                let (l, s, a) = (l.clone(), s.clone(), a.clone());
                handle.spawn(async move { boxmybot::repair::after_linux_start(&l, &s, &a).await });
            });
        }
        let folder = dir.join("web");
        std::fs::create_dir_all(&folder).unwrap();
        let project = Project {
            fs: Arc::new(ProjectFs::open(&folder).unwrap()),
            folder,
            user: "p-web".into(),
        };
        let core = Self {
            dir: dir.to_owned(),
            state,
            linux,
            addons,
            project,
        };
        (core, at_start)
    }

    async fn ready(&self) -> Call {
        let started = Instant::now();
        loop {
            match self.linux.ready() {
                Ok(call) => return call,
                Err(NotReady::Starting) if started.elapsed() < Duration::from_secs(600) => {
                    tokio::time::sleep(Duration::from_millis(300)).await;
                }
                Err(e) => panic!("{e:?}"),
            }
        }
    }

    async fn run(&self, call: &Call, text: &str) -> (String, Option<u32>) {
        let command = Command {
            text: text.to_owned(),
            secrets: vec![],
        };
        let done = call
            .run(
                &self.project,
                &command,
                Duration::from_secs(120),
                std::future::pending(),
            )
            .await
            .unwrap();
        let mut out = String::from_utf8_lossy(&done.stdout.bytes).into_owned();
        out.push_str(&String::from_utf8_lossy(&done.stderr.bytes));
        (out, done.exit_code)
    }

    async fn shown(&self, want: Shown, limit: u64) {
        let started = Instant::now();
        loop {
            let views = self.addons.info().views;
            if views.iter().any(|v| v.id == "browser" && v.shown == want) {
                return;
            }
            assert!(
                started.elapsed() < Duration::from_secs(limit),
                "{want:?}: {views:?}"
            );
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    async fn browser_present(&self, call: &Call) -> bool {
        let addon = boxmybot::addons::find("browser").unwrap();
        call.addon_present(addon).await.unwrap()
    }

    /// Records left in `state.yaml`.
    fn pending(&self) -> Vec<OperationKind> {
        State::load(&self.state)
            .map(|s| s.pending_operations.iter().map(|p| p.kind).collect())
            .unwrap_or_default()
    }

    /// Bytes of all files in the homes and the browser profiles.
    async fn homes(&self, call: &Call) -> String {
        let (out, code) = self
            .run(
                call,
                "cd ~ && find . -type f ! -path './.cache/*' -print0 | sort -z | xargs -0 sha256sum",
            )
            .await;
        assert_eq!(code, Some(0), "{out}");
        out
    }

    async fn stop(&self) {
        self.linux.stop(Duration::from_secs(30)).await;
    }
}

fn wait_for(what: &str, limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let started = Instant::now();
    while !done() {
        if started.elapsed() > limit {
            eprintln!("not in {limit:?}: {what}");
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

/// Runs a role of the core in a child process.
fn spawn(dir: &Path, role: &str) -> std::process::Child {
    std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "interrupted_operations_are_repaired",
            "--nocapture",
        ])
        .env(ROLE, role)
        .env(DIR, dir)
        .env("HOME", dir.join("home"))
        .env_remove("XDG_DATA_HOME")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_CACHE_HOME")
        .spawn()
        .unwrap()
}

fn run_role(dir: &Path, role: &str) {
    let status = spawn(dir, role).wait().unwrap();
    assert!(status.success(), "{role}: {status}");
}

/// Ends the core and its emulator as a power cut would.
fn kill(child: &mut std::process::Child, data: &Path) {
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::process::Command::new("pkill")
        .args(["-9", "-f", &data.to_string_lossy()])
        .status();
    std::thread::sleep(Duration::from_secs(1));
}

/// Up to `limit`, at random.
fn random_wait(limit: Duration) -> Duration {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as u64;
    Duration::from_millis(n % (limit.as_millis() as u64 + 1))
}

/// spec features/app/repair.md §Akceptační kritéria 1.
#[test]
fn interrupted_operations_are_repaired() {
    if image().is_none() {
        return;
    }
    if let Ok(role) = std::env::var(ROLE) {
        let dir = PathBuf::from(std::env::var_os(DIR).unwrap());
        let (role, kind) = role.split_once(' ').unwrap();
        let kind = kind_of(kind);
        let runtime = tokio::runtime::Runtime::new().unwrap();
        match role {
            "prepare" => runtime.block_on(prepare(&dir, kind)),
            "work" => runtime.block_on(work(&dir, kind)),
            "check" => runtime.block_on(check(&dir, kind)),
            _ => panic!("{role}"),
        }
        return;
    }
    // REPAIR_TEST_ONLY=<code> tries only that operation.
    let only = std::env::var("REPAIR_TEST_ONLY").ok();
    for kind in OPERATIONS {
        if only.as_deref().is_some_and(|o| o != kind.code()) {
            continue;
        }
        let mut caught = false;
        for attempt in 0..3 {
            let dir = tempfile::tempdir().unwrap();
            std::fs::create_dir(dir.path().join("home")).unwrap();
            let state = dir.path().join("state.yaml");
            run_role(dir.path(), &format!("prepare {}", kind.code()));
            let mut child = spawn(dir.path(), &format!("work {}", kind.code()));
            let limit = match kind {
                OperationKind::SystemSwap => Duration::from_secs(600),
                _ => Duration::from_secs(900),
            };
            let seen = wait_for(kind.code(), limit, || {
                State::load(&state)
                    .is_ok_and(|s| s.pending_operations.iter().any(|p| p.kind == kind))
            });
            let moment = match kind {
                OperationKind::SystemSwap => Duration::ZERO,
                OperationKind::InstallPackage => random_wait(Duration::from_secs(5)),
                _ => random_wait(Duration::from_secs(20)),
            };
            std::thread::sleep(moment);
            let left = State::load(&state)
                .is_ok_and(|s| s.pending_operations.iter().any(|p| p.kind == kind));
            kill(&mut child, &dir.path().join("data"));
            eprintln!(
                "{}: attempt {attempt}, killed after {moment:?}, record left {left}",
                kind.code()
            );
            if !seen || !left {
                continue;
            }
            run_role(dir.path(), &format!("check {}", kind.code()));
            caught = true;
            break;
        }
        assert!(
            caught,
            "{}: never interrupted while its record was there",
            kind.code()
        );
    }
}

/// What has to be there before the operation.
async fn prepare(dir: &Path, kind: OperationKind) {
    let (core, _) = Core::new(dir);
    core.ready().await;
    if kind == OperationKind::AddonUninstall {
        core.addons.install("browser");
        core.shown(Shown::Installed, 1800).await;
    }
    core.stop().await;
}

/// Runs the operation until the test kills this process.
async fn work(dir: &Path, kind: OperationKind) {
    if kind == OperationKind::SystemSwap {
        // The system part was made for an older image: this start swaps it.
        store::change_state(&dir.join("state.yaml"), |s| {
            s.system_image_id = Some("older".into());
            Ok(())
        })
        .unwrap();
    }
    let (core, _) = Core::new(dir);
    let call = core.ready().await;
    match kind {
        OperationKind::SystemSwap => {}
        OperationKind::AddonInstall => core.addons.install("browser"),
        OperationKind::AddonUninstall => core.addons.uninstall("browser"),
        OperationKind::InstallPackage => {
            // As the tool install_package does it.
            let record = boxmybot::repair::begin(&core.state, kind, "cowsay").unwrap();
            call.install_package("cowsay").await.unwrap();
            record.end();
        }
        _ => unreachable!(),
    }
    std::future::pending::<()>().await;
}

/// The next run of the core: repaired with no step of the user.
async fn check(dir: &Path, kind: OperationKind) {
    boxmybot::logbook::connect(boxmybot::logbook::Process::Core);
    let (core, _) = Core::new(dir);
    let call = core.ready().await;
    let started = Instant::now();
    while !core.pending().is_empty() {
        assert!(
            started.elapsed() < Duration::from_secs(300),
            "{:?}",
            core.pending()
        );
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    // The window tells what the app did.
    let item = Problem::Repaired(Repaired::Interrupted(kind));
    assert!(
        health::problems().contains(&item),
        "{:?}",
        health::problems()
    );
    assert!(!item.text().is_empty());
    let (out, code) = core.run(&call, "dpkg --audit").await;
    assert_eq!(code, Some(0), "{out}");
    assert!(out.trim().is_empty(), "dpkg --audit: {out}");
    // The add-on is in its former state.
    match kind {
        OperationKind::AddonInstall => {
            // Not installed, with the reason of the interruption.
            let views = core.addons.info().views;
            assert!(
                views
                    .iter()
                    .any(|v| v.id == "browser" && matches!(v.shown, Shown::Interrupted(_))),
                "{views:?}"
            );
            assert!(!core.browser_present(&call).await);
            // The first new attempt works (U-155).
            core.addons.install("browser");
            core.shown(Shown::Installed, 1800).await;
            assert!(core.browser_present(&call).await);
        }
        OperationKind::AddonUninstall => {
            core.shown(Shown::Installed, 1800).await;
            assert!(core.browser_present(&call).await);
        }
        OperationKind::InstallPackage => {
            let state = State::load(&core.state).unwrap();
            assert!(!state.installed_packages.contains("cowsay"), "{state:?}");
        }
        _ => {}
    }
    diagnostics_pass(&core).await;
    core.stop().await;
    // The records have repair_done.
    boxmybot::logbook::finish();
    let folder = boxmybot::logbook::folder().unwrap();
    let mut all = String::new();
    for entry in std::fs::read_dir(&folder).unwrap() {
        all.push_str(&std::fs::read_to_string(entry.unwrap().path()).unwrap_or_default());
    }
    assert!(
        all.lines()
            .any(|l| l.contains("\"repair_done\"") && l.contains(kind.code())),
        "repair_done of {} not in {}",
        kind.code(),
        folder.display()
    );
}

/// The steps of the diagnostics that belong to Linux pass.
async fn diagnostics_pass(core: &Core) {
    use boxmybot::diagnostics::{Probe, Step};
    use boxmybot::{diagnostics_run::Real, published::Published};
    let real = Real::new(
        core.linux.clone(),
        Published::new(core.linux.clone(), core.state.clone()),
        core.state.clone(),
        core.dir.join("projects.yaml"),
        &core.dir,
        Box::new(|_| {}),
        Duration::from_secs(1),
    )
    .unwrap();
    for step in [Step::Linux, Step::Files, Step::Command] {
        let result = real.step(step).await;
        assert!(result.is_ok(), "{step:?}: {result:?}");
    }
    real.clean_up().await;
}

/// spec features/app/repair.md §Akceptační kritéria 2: a damaged
/// `system.qcow2` and, separately, a damaged database of `dpkg` make the
/// system part again; the add-on is installed again, homes and browser
/// profiles stay byte for byte. `file system` is damage inside the disk
/// with an intact header and no `system_disk_unsafe_since`: only the start
/// of Linux finds it (U-157).
#[tokio::test(flavor = "multi_thread")]
async fn damaged_system_part_is_made_again() {
    if image().is_none() || std::env::var_os(ROLE).is_some() {
        return;
    }
    let only = std::env::var("REPAIR_TEST_DAMAGE").ok();
    for damage in ["system.qcow2", "dpkg", "file system", "header"] {
        if only.as_deref().is_some_and(|o| o != damage) {
            continue;
        }
        let dir = tempfile::tempdir().unwrap();
        let before;
        {
            let (core, _) = Core::new(dir.path());
            let call = core.ready().await;
            core.addons.install("browser");
            core.shown(Shown::Installed, 1800).await;
            let (out, code) = core
                .run(&call, "mkdir -p ~/.mozilla/p && head -c 100000 /dev/urandom > ~/.mozilla/p/places.sqlite && echo žluťoučký > ~/poznámky.txt")
                .await;
            assert_eq!(code, Some(0), "{out}");
            before = core.homes(&call).await;
            if damage == "dpkg" {
                // A damaged database found by the clean-up after an
                // interrupted installation of a package.
                drop(call);
                core.stop().await;
                damage_dpkg(&core).await;
                let _ =
                    boxmybot::repair::begin(&core.state, OperationKind::InstallPackage, "cowsay")
                        .map(std::mem::forget);
            } else {
                drop(call);
                core.stop().await;
            }
        }
        if damage == "file system" {
            damage_inside(&dir.path().join("data"));
        }
        if damage == "header" {
            // As the tester did, without any record (U-157, criterion 2).
            damage_header(&dir.path().join("data"));
        }
        if damage == "system.qcow2" {
            damage_disk(&dir.path().join("data"));
            store::change_state(&dir.path().join("state.yaml"), |s| {
                s.system_disk_unsafe_since = Some(1);
                Ok(())
            })
            .unwrap();
        }
        for p in health::problems() {
            health::clear(p);
        }
        let (core, _) = Core::new(dir.path());
        let started = Instant::now();
        while !health::problems().contains(&Problem::Repaired(Repaired::SystemDisk)) {
            let _ = core.linux.ready();
            assert!(
                started.elapsed() < Duration::from_secs(900),
                "{damage}: {:?}",
                health::problems()
            );
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
        assert!(!Problem::Repaired(Repaired::SystemDisk).text().is_empty());
        // The record still says installed: what counts is the add-on in
        // the new system part.
        let started = Instant::now();
        let call = loop {
            let call = core.ready().await;
            if core.browser_present(&call).await {
                break call;
            }
            drop(call);
            assert!(
                started.elapsed() < Duration::from_secs(1800),
                "{damage}: the add-on was not installed again"
            );
            tokio::time::sleep(Duration::from_secs(5)).await;
        };
        core.shown(Shown::Installed, 600).await;
        assert_eq!(core.homes(&call).await, before, "{damage}: homes changed");
        let (out, code) = core.run(&call, "dpkg --audit").await;
        assert_eq!(code, Some(0), "{out}");
        assert!(out.trim().is_empty(), "{damage}: dpkg --audit: {out}");
        drop(call);
        core.stop().await;
    }
}

/// Overwrites the first 64 MB of `system.qcow2` with random bytes; no
/// record of an operation is left (U-157).
fn damage_header(data: &Path) {
    use std::io::{Seek, SeekFrom, Write};
    let disk = find_file(data, boxmybot::vm_process::SYSTEM_DISK)
        .unwrap_or_else(|| panic!("no system part in {}", data.display()));
    let mut file = std::fs::OpenOptions::new().write(true).open(&disk).unwrap();
    file.seek(SeekFrom::Start(0)).unwrap();
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut block = vec![0u8; 1 << 20];
    for _ in 0..64 {
        for b in block.iter_mut() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            *b = seed as u8;
        }
        file.write_all(&block).unwrap();
    }
    file.sync_all().unwrap();
}

/// Overwrites the header of `system.qcow2`: `qemu-img check -r all` cannot
/// repair that.
fn damage_disk(data: &Path) {
    use std::io::{Seek, SeekFrom, Write};
    let disk = find_file(data, boxmybot::vm_process::SYSTEM_DISK)
        .unwrap_or_else(|| panic!("no system part in {}", data.display()));
    let mut file = std::fs::OpenOptions::new().write(true).open(&disk).unwrap();
    file.seek(SeekFrom::Start(0)).unwrap();
    file.write_all(&[0xAB; 4096]).unwrap();
    file.sync_all().unwrap();
}

/// Overwrites 64 MB of `system.qcow2` from 1 MB on, as the tester did
/// (U-157): the header stays, the file system in it does not.
fn damage_inside(data: &Path) {
    use std::io::{Seek, SeekFrom, Write};
    let disk = find_file(data, boxmybot::vm_process::SYSTEM_DISK)
        .unwrap_or_else(|| panic!("no system part in {}", data.display()));
    let mut file = std::fs::OpenOptions::new().write(true).open(&disk).unwrap();
    file.seek(SeekFrom::Start(1 << 20)).unwrap();
    let mut noise = vec![0u8; 1 << 20];
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..64 {
        for b in noise.iter_mut() {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *b = x as u8;
        }
        file.write_all(&noise).unwrap();
    }
    file.sync_all().unwrap();
}

/// Breaks `/var/lib/dpkg/status` in the system part from inside Linux.
async fn damage_dpkg(core: &Core) {
    let call = core.ready().await;
    call.as_root_for_tests(
        "printf 'Package: dpkg\\nStatus: rozbito\\n\\n\\0\\0' > /var/lib/dpkg/status && sync",
    )
    .await
    .unwrap();
    drop(call);
    core.stop().await;
}

fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    for entry in std::fs::read_dir(dir).ok()? {
        let path = entry.ok()?.path();
        if path.file_name().is_some_and(|n| n == name) {
            return Some(path);
        }
        if path.is_dir()
            && let Some(found) = find_file(&path, name)
        {
            return Some(found);
        }
    }
    None
}

/// spec features/app/addons.md §Akceptační kritéria 12 and 13 (U-156):
/// after an interrupted removal the core installs Prohlížeč again; meanwhile
/// it is shown installing, the browser steps of the diagnostics are skipped
/// at once, the window gets no error of the browser, and afterwards the
/// diagnostics pass.
#[tokio::test(flavor = "multi_thread")]
async fn the_browser_installed_again_is_skipped_by_the_diagnostics() {
    use boxmybot::diagnostics::{BROWSER_INSTALLING, Probe, Step};
    use boxmybot::{diagnostics_run::Real, published::Published};
    if image().is_none() || std::env::var_os(ROLE).is_some() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    {
        let (core, _) = Core::new(dir.path());
        let call = core.ready().await;
        core.addons.install("browser");
        core.shown(Shown::Installed, 1800).await;
        // A removal interrupted after apt removed the browser.
        call.system_apt("purge", &["chromium"]).await.unwrap();
        let _ = boxmybot::repair::begin(&core.state, OperationKind::AddonUninstall, "browser")
            .map(std::mem::forget);
        drop(call);
        core.stop().await;
    }
    for p in health::problems() {
        health::clear(p);
    }
    let (core, _) = Core::new(dir.path());
    let real = Real::new(
        core.linux.clone(),
        Published::new(core.linux.clone(), core.state.clone()),
        core.state.clone(),
        core.dir.join("projects.yaml"),
        &core.dir,
        Box::new(|_| {}),
        Duration::from_secs(1),
    )
    .unwrap();
    let _ = core.ready().await;
    core.shown(Shown::Installing, 120).await;
    for step in [Step::Linux, Step::Files, Step::Command] {
        let result = real.step(step).await;
        assert!(result.is_ok(), "{step:?}: {result:?}");
    }
    for step in [Step::WebServer, Step::UserBrowser] {
        let began = Instant::now();
        let result = real.step(step).await;
        assert!(
            matches!(&result, Err(f) if f.detail == BROWSER_INSTALLING),
            "{step:?}: {result:?}"
        );
        assert!(began.elapsed() < Duration::from_secs(5), "{step:?} waited");
    }
    core.shown(Shown::Installed, 1800).await;
    let result = real.step(Step::WebServer).await;
    assert!(result.is_ok(), "after the installation: {result:?}");
    assert!(
        !health::problems().contains(&Problem::BrowserCrashed),
        "{:?}",
        health::problems()
    );
    real.clean_up().await;
    core.stop().await;
}
