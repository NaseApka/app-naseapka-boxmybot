#![cfg(feature = "mcp")]
use boxmybot::linux::{Call, Command, Config, Linux, NotReady, Project};
use boxmybot::project_fs::ProjectFs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

async fn ready(linux: &Linux) -> Call {
    let s = Instant::now();
    loop {
        match linux.ready() {
            Ok(c) => {
                eprintln!("M start {:?}", s.elapsed());
                return c;
            }
            Err(NotReady::Starting) => tokio::time::sleep(Duration::from_millis(200)).await,
            Err(e) => panic!("{e:?}"),
        }
    }
}
async fn run(call: &Call, p: &Project, text: &str, limit: u64) -> String {
    let c = Command {
        text: text.into(),
        secrets: vec![],
    };
    let d = call
        .run(p, &c, Duration::from_secs(limit), std::future::pending())
        .await
        .unwrap();
    format!(
        "{}{}",
        String::from_utf8_lossy(&d.stdout.bytes),
        String::from_utf8_lossy(&d.stderr.bytes)
    )
}
fn mem(tag: &str) {
    let mut out = String::new();
    for e in std::fs::read_dir("/proc").unwrap().flatten() {
        let p = e.path();
        let Ok(cmd) = std::fs::read_to_string(p.join("comm")) else {
            continue;
        };
        if !(cmd.contains("qemu")
            || cmd.contains("zz_measure")
            || cmd.contains("ld-musl")
            || cmd.contains("chrom"))
        {
            continue;
        }
        if let Ok(s) = std::fs::read_to_string(p.join("smaps_rollup")) {
            let pss = s
                .lines()
                .find(|l| l.starts_with("Pss:"))
                .unwrap_or("")
                .to_owned();
            out += &format!("{} {pss}; ", cmd.trim());
        }
    }
    eprintln!("M mem {tag}: {out}");
}
const WATCH: &str = r#"
import ctypes, os, struct, select, time
l=ctypes.CDLL(None); fd=l.inotify_init()
p=os.path.expanduser('~/project')
for f in ['', '/a.txt', '/sub', '/sub/b.txt']:
    l.inotify_add_watch(fd,(p+f).encode(),0xfff & ~0x31)
open(os.path.expanduser('~/ready'),'w').close()
end=time.time()+45
while time.time()<end:
    r,_,_=select.select([fd],[],[],1)
    if r:
        b=os.read(fd,65536); i=0
        while i<len(b):
            w,m,c,n=struct.unpack_from('iIII',b,i); name=b[i+16:i+16+n].rstrip(b'\0').decode(); i+=16+n
            print(f'{time.time():.2f} wd{w} {m:#x} {name}',flush=True)
"#;
#[tokio::test(flavor = "multi_thread")]
async fn measure() {
    boxmybot::vm_process::LAUNCHER.get_or_init(|| env!("CARGO_BIN_EXE_boxmybot").into());
    let image = PathBuf::from(std::env::var_os("BOXMYBOT_VM").unwrap());
    let dir = tempfile::tempdir_in(std::env::var("MEAS").unwrap()).unwrap();
    let folder = dir.path().join("p");
    std::fs::create_dir_all(folder.join("sub")).unwrap();
    std::fs::write(folder.join("a.txt"), "1").unwrap();
    std::fs::write(folder.join("sub/b.txt"), "1").unwrap();
    std::fs::write(folder.join("w.py"), WATCH).unwrap();
    let data = dir.path().join("data");
    let mk = || {
        Linux::new(Config {
            image: image.clone(),
            data: data.clone(),
            memory_mb: Box::new(|| Ok(512)),
            gate: None,
        })
    };
    let disk = || std::fs::metadata(data.join("data.qcow2")).map_or(0, |m| m.len()) / 1_000_000;
    let project = Project {
        folder: folder.clone(),
        user: "p".into(),
        fs: Arc::new(ProjectFs::open(&folder).unwrap()),
    };
    mem("before");
    let linux = mk();
    let call = Arc::new(ready(&linux).await);
    run(&call, &project, "true", 60).await;
    mem("Linux idle");
    // events
    let t = {
        let (c, p) = (call.clone(), project.clone_handle());
        tokio::spawn(async move { run(&c, &p, "python3 ~/project/w.py", 80).await })
    };
    tokio::time::sleep(Duration::from_secs(12)).await;
    let now = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64()
    };
    let step = |n: &str| eprintln!("M host {:.2} {n}", now());
    step("modify a.txt");
    std::fs::write(folder.join("a.txt"), "22").unwrap();
    tokio::time::sleep(Duration::from_secs(4)).await;
    step("modify sub/b.txt");
    std::fs::write(folder.join("sub/b.txt"), "22").unwrap();
    tokio::time::sleep(Duration::from_secs(4)).await;
    step("create new.txt");
    std::fs::write(folder.join("new.txt"), "1").unwrap();
    tokio::time::sleep(Duration::from_secs(4)).await;
    step("rename");
    std::fs::rename(folder.join("new.txt"), folder.join("new2.txt")).unwrap();
    tokio::time::sleep(Duration::from_secs(4)).await;
    step("delete");
    std::fs::remove_file(folder.join("new2.txt")).unwrap();
    tokio::time::sleep(Duration::from_secs(4)).await;
    step("create in sub");
    std::fs::write(folder.join("sub/c.txt"), "1").unwrap();
    eprintln!("M events:\n{}", t.await.unwrap());
    // visibility in listing
    for i in 0..3 {
        run(&call, &project, "ls ~/project >/dev/null", 20).await;
        std::fs::write(folder.join(format!("v{i}")), "1").unwrap();
        let t0 = Instant::now();
        while !run(&call, &project, "ls ~/project", 20)
            .await
            .contains(&format!("v{i}"))
        {}
        eprintln!("M listing sees a new file after {:?}", t0.elapsed());
    }
    eprintln!(
        "M memory tool: {}",
        run(&call, &project, "free -m", 20).await
    );
    run(
        &call,
        &project,
        "python3 -c \"b=bytearray(700*1024**2); import time; time.sleep(3)\"",
        120,
    )
    .await;
    mem("after 700 MB command");
    eprintln!(
        "M swap {} MB",
        std::fs::metadata(data.join("swap.qcow2")).map_or(0, |m| m.len()) / 1_000_000
    );
    let before = disk();
    let t0 = Instant::now();
    eprintln!(
        "{}",
        run(
            &call,
            &project,
            "dd if=/dev/urandom of=$HOME/big bs=1M count=5000 2>&1 | tail -1; sync",
            1500
        )
        .await
    );
    eprintln!(
        "M disk before {before} MB, with 5 GB {} MB, in {:?}",
        disk(),
        t0.elapsed()
    );
    run(&call, &project, "rm ~/big; sync", 300).await;
    drop(call);
    let t0 = Instant::now();
    linux.stop(Duration::from_secs(20)).await;
    eprintln!(
        "M disk after delete and stop {} MB, stop {:?}",
        disk(),
        t0.elapsed()
    );
}
