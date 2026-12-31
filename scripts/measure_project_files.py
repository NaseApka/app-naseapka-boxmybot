#!/usr/bin/env python3
"""Measures the project folder from Linux over the data port and directly
on the computer over the same folder (spec runtime.md §Datový port složky
projektu, Měření; sandbox/R17). Run on an installed release package, on the
computer with fast virtualization (WHPX, KVM or macOS); in the software
mode TCG the limits do not hold and the script refuses to measure:

    python3 scripts/measure_project_files.py <path to the app> <root folder>

<root folder> is the folder of projects chosen in the app. The script asks
for the project "measure-files" once: allow it in the window. Then it runs
the same set at least five times in alternating order from Linux and as a
native process of this script over the folder, compares the medians and
prints the ratios. From Linux, writing 1 GiB and random reads of 4 KiB are
at most 10 times slower, reading 1 GiB at most 20 times slower, git status
takes at most 1 s (4 s on Windows) and a short command answers within 1 s during a transfer. A
criterion not met ends the script with an error. Results go to the
description of the release. Nobody may use the computer much meanwhile.
"""

import json
import os
import statistics
import shutil
import subprocess
import tempfile
import sys
import time
from pathlib import Path

ROUNDS = 5
PROJECT = "measure-files"
WINDOWS = os.name == "nt"
# From Linux at most this many times slower than directly on the disk
# (sandbox/R17); operations without a ratio have an absolute limit.
SLOWER_AT_MOST = {"write_1g": 10.0, "random_read_4k": 10.0, "read_1g": 20.0}
# Seconds from Linux at most; git status on Windows has its own limit.
SECONDS_AT_MOST = {"git_status": 4.0 if WINDOWS else 1.0}
# The limits hold only with fast virtualization (sandbox/R17); in TCG the
# script refuses to measure.
FAST = {"whpx", "kvm", "apple"}
SHORT_COMMAND_LIMIT = 1.0

# Run in ~/project; prints the seconds of one operation.
BENCH = r'''
import os, random, sys, time, subprocess
GIB = 1 << 30
op = sys.argv[1]
def drop(path):
    if not hasattr(os, "posix_fadvise"):
        return
    fd = os.open(path, os.O_RDONLY)
    os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
    os.close(fd)
class Unbuffered:
    """Windows has no posix_fadvise: read past the file cache of the system
    with FILE_FLAG_NO_BUFFERING (aligned buffer and offsets)."""
    def __init__(self, path):
        import ctypes
        from ctypes import wintypes
        self.k = ctypes.WinDLL("kernel32", use_last_error=True)
        self.k.CreateFileW.restype = wintypes.HANDLE
        self.k.VirtualAlloc.restype = ctypes.c_void_p
        self.k.VirtualAlloc.argtypes = [ctypes.c_void_p, ctypes.c_size_t,
                                        wintypes.DWORD, wintypes.DWORD]
        self.k.ReadFile.argtypes = [wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD,
                                    ctypes.POINTER(wintypes.DWORD), ctypes.c_void_p]
        self.k.SetFilePointerEx.argtypes = [wintypes.HANDLE, ctypes.c_longlong,
                                            ctypes.c_void_p, wintypes.DWORD]
        self.k.CloseHandle.argtypes = [wintypes.HANDLE]
        self.h = self.k.CreateFileW(os.path.abspath(path), 0x80000000, 1, None, 3,
                                    0x20000000, None)
        if self.h in (None, ctypes.c_void_p(-1).value):
            sys.exit("CreateFileW: %d" % ctypes.get_last_error())
        self.buf = self.k.VirtualAlloc(None, 1 << 20, 0x3000, 0x04)
        self.n = wintypes.DWORD()
        self.ctypes = ctypes
    def read(self, size):
        if not self.k.ReadFile(self.h, self.buf, size, self.ctypes.byref(self.n), None):
            sys.exit("ReadFile: %d" % self.ctypes.get_last_error())
        return self.n.value
    def seek(self, offset):
        self.k.SetFilePointerEx(self.h, offset, None, 0)
    def close(self):
        self.k.CloseHandle(self.h)
UNBUFFERED = os.name == "nt"
start = time.monotonic()
if op == "write_1g":
    block = os.urandom(1 << 20)
    with open("big", "wb") as f:
        for _ in range(GIB >> 20):
            f.write(block)
        f.flush(); os.fsync(f.fileno())
elif op == "read_1g":
    drop("big"); start = time.monotonic()
    if UNBUFFERED:
        f = Unbuffered("big")
        while f.read(1 << 20):
            pass
        f.close()
    else:
        with open("big", "rb") as f:
            while f.read(1 << 20):
                pass
elif op == "random_read_4k":
    rng = random.Random(7)
    drop("big"); start = time.monotonic()
    if UNBUFFERED:
        f = Unbuffered("big")
        for _ in range(128):
            f.seek(rng.randrange(GIB >> 12) << 12)
            f.read(4096)
        f.close()
    else:
        with open("big", "r+b", buffering=0) as f:
            for _ in range(128):
                f.seek(rng.randrange(GIB >> 12) << 12)
                f.read(4096)
elif op == "git_status":
    subprocess.run(["git", "status", "--porcelain"], check=True,
                   stdout=subprocess.DEVNULL)
elif op == "prepare":
    # The project folder itself is the repository: git in it is set up by
    # init_git, `git init` in it fails (github/R12).
    with open(".gitignore", "w") as f:
        f.write("/big\n/big2\n/small\n/many/\n/bench.py\n/copied.done\n/out\n/done.*\n")
    for n in range(5000):
        d = f"d{n // 100}"
        os.makedirs(d, exist_ok=True)
        with open(f"{d}/f{n}.txt", "w") as f:
            f.write(str(n))
else:
    sys.exit("unknown operation " + op)
print(time.monotonic() - start)
'''

OPERATIONS = [
    "write_1g",
    "read_1g",
    "random_read_4k",
    "git_status",
]


def connector_copy(app):
    """A copy of the connector outside the installation, as agents run it
    (spec features/mcp/connection.md §Spojka): it waits for a starting core,
    the one next to the app ends without it."""
    name = "boxmybot-connect.exe" if WINDOWS else "boxmybot-connect"
    copy = Path(tempfile.gettempdir()) / "boxmybot-measure" / name
    copy.parent.mkdir(exist_ok=True)
    shutil.copy2(Path(app).with_name(name), copy)
    return copy


class Agent:
    """The connector of the app as an agent sees it (MCP over stdio)."""

    def __init__(self, app):
        self.process = subprocess.Popen(
            [str(connector_copy(app))],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )
        self.next = 1
        self.ask("initialize", {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "measure-project-files", "version": "1"},
        })
        self.say("notifications/initialized", {})

    def say(self, method, params):
        message = {"jsonrpc": "2.0", "method": method, "params": params}
        self.process.stdin.write((json.dumps(message) + "\n").encode())
        self.process.stdin.flush()

    def ask(self, method, params):
        number = self.next
        self.next += 1
        message = {"jsonrpc": "2.0", "id": number, "method": method, "params": params}
        self.process.stdin.write((json.dumps(message) + "\n").encode())
        self.process.stdin.flush()
        while True:
            line = self.process.stdout.readline()
            if not line:
                sys.exit("the connector ended")
            answer = json.loads(line)
            if answer.get("id") == number:
                if "error" in answer:
                    sys.exit(f"{method}: {answer['error']}")
                return answer["result"]

    def tool(self, name, arguments):
        """The text of the result; waits while Linux starts."""
        while True:
            result = self.ask("tools/call", {"name": name, "arguments": arguments})
            text = "".join(c.get("text", "") for c in result.get("content", []))
            if result.get("isError"):
                sys.exit(f"{name}: {text}")
            try:
                data, end = json.JSONDecoder().raw_decode(text)
            except ValueError:
                return text
            if isinstance(data, dict) and end < len(text):
                # run_command: a JSON head, then "stdout:" and "stderr:" sections.
                rest = text[end:]
                for name in ("stderr", "stdout"):
                    head, _, part = rest.rpartition(name + ":\n")
                    if _:
                        data[name] = part
                        rest = head
            if isinstance(data, dict) and data.get("status") == "linux_starting":
                continue
            return data

    def close(self):
        self.process.stdin.close()
        self.process.wait(timeout=30)


def connect(app):
    """The connector right after a restart: the core may still be starting."""
    for _ in range(30):
        try:
            return Agent(app)
        except SystemExit as error:
            print("waiting for the app:", error, flush=True)
            time.sleep(2)
    sys.exit("the app did not start")


def restart(app):
    subprocess.run([app, "--quit"], check=False)
    subprocess.Popen([app, "--background"], stdin=subprocess.DEVNULL,
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(5)


TOKEN = []


def grant(agent, root):
    """The permission once; later rounds reuse its token (mcp/R22)."""
    if TOKEN:
        return TOKEN[0]
    while True:
        asked = {"name": PROJECT, "reason": "measurement of the project folder"}
        if not (Path(root) / PROJECT).is_dir():
            asked["create"] = True
        answer = agent.tool("request_project", asked)
        status = answer.get("status")
        if status == "granted":
            TOKEN.append(answer["token"])
            return answer["token"]
        if status == "denied":
            sys.exit("the project was not allowed")
        print("Allow the project", PROJECT, "in the window of the app ...", flush=True)
        time.sleep(3)


def command(agent, token, text, timeout=200):
    answer = agent.tool("run_command", {"token": token, "command": text,
                                        "timeout_seconds": timeout})
    if not isinstance(answer, dict) or answer.get("exit_code") != 0:
        sys.exit(f"{text}: {answer}")
    return answer.get("stdout", "")


def long_command(agent, token, text):
    """A command that may take longer than the limit of run_command (200 s,
    mcp/R14): run in the background, then wait for it in shorter calls."""
    marker = f"done.{time.monotonic_ns()}"
    agent.tool("start_background_command", {
        "token": token,
        "command": f"({text}) > out 2>&1; echo $? > {marker}",
    })
    while True:
        answer = agent.tool("run_command", {
            "token": token,
            "command": f"while [ ! -e {marker} ]; do sleep 0.5; done; cat out; "
                       f"code=$(cat {marker}); rm -f {marker}; exit $code",
            "timeout_seconds": 180,
        })
        if isinstance(answer, dict) and answer.get("timed_out"):
            continue
        if not isinstance(answer, dict) or answer.get("exit_code") != 0:
            sys.exit(f"{text}: {answer}")
        return answer.get("stdout", "")


def short_command_during_transfer(agent, token):
    agent.tool("start_background_command",
               {"token": token, "command": "cat big > big2; touch copied.done"})
    time.sleep(1)
    started = time.monotonic()
    command(agent, token, "true")
    took = time.monotonic() - started
    # The copy may take longer than one call (emulation without
    # acceleration): wait in repeated calls like long_command.
    while True:
        answer = agent.tool("run_command", {
            "token": token,
            "command": "while [ ! -e copied.done ]; do sleep 0.2; done; rm -f big2 copied.done",
            "timeout_seconds": 180,
        })
        if isinstance(answer, dict) and answer.get("timed_out"):
            continue
        if not isinstance(answer, dict) or answer.get("exit_code") != 0:
            sys.exit(f"waiting for the copy: {answer}")
        return took


def native(folder, op):
    """The operation as a process of this computer directly over the folder."""
    out = subprocess.run([sys.executable, "bench.py", op], cwd=folder, check=True,
                         stdout=subprocess.PIPE, text=True).stdout
    return float(out.strip())


def prepare(agent, root):
    token = grant(agent, root)
    folder = Path(root) / PROJECT
    (folder / "bench.py").write_text(BENCH, encoding="utf-8")
    long_command(agent, token, "python3 bench.py prepare")
    agent.tool("init_git", {"token": token})
    long_command(agent, token, "git add -A && git -c user.name=m -c user.email=m@example.com "
                               "commit -qm m --allow-empty")
    return token, folder


def linux_round(agent, token, results):
    for op in OPERATIONS:
        took = float(long_command(agent, token, f"python3 bench.py {op}").strip())
        results["linux"].setdefault(op, []).append(took)
    took = short_command_during_transfer(agent, token)
    results["linux"].setdefault("short_command", []).append(took)


def log_dir():
    """The logs of the app (platform data folder, src/paths.rs)."""
    home = Path.home()
    if WINDOWS:
        base = Path(os.environ["LOCALAPPDATA"]) / "naseapka" / "boxmybot" / "data"
    elif sys.platform == "darwin":
        base = home / "Library" / "Application Support" / "cz.naseapka.boxmybot"
    else:
        base = Path(os.environ.get("XDG_DATA_HOME", home / ".local" / "share")) / "boxmybot"
    return base / "logs"


def last_acceleration(folder):
    """The mode of the last start of Linux from the operational log."""
    mode = None
    for path in sorted(folder.glob("operational-*.jsonl"), key=lambda p: p.stat().st_mtime):
        for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
            try:
                record = json.loads(line)
            except ValueError:
                continue
            if record.get("event") == "acceleration":
                mode = record.get("acceleration")
    return mode


def require_fast(folder):
    mode = last_acceleration(folder)
    if mode not in FAST:
        sys.exit(f"Linux runs in mode {mode!r}; the limits hold only with fast virtualization")
    print("acceleration:", mode, flush=True)


def native_round(folder, results):
    for op in OPERATIONS:
        results["native"].setdefault(op, []).append(native(folder, op))


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    app, root = sys.argv[1], sys.argv[2]
    restart(app)
    agent = connect(app)
    token, folder = prepare(agent, root)
    require_fast(log_dir())
    results = {"linux": {}, "native": {}}
    for n in range(ROUNDS):
        for side in (("linux", "native") if n % 2 == 0 else ("native", "linux")):
            if side == "linux":
                linux_round(agent, token, results)
            else:
                native_round(folder, results)
    agent.close()
    failed = []
    print(f"{'operation':18} {'native (s)':>11} {'Linux (s)':>10} {'slower':>8}")
    for op in OPERATIONS:
        here = statistics.median(results["native"][op])
        linux = statistics.median(results["linux"][op])
        ratio = linux / here if here else float("inf")
        print(f"{op:18} {here:11.3f} {linux:10.3f} {ratio:7.2f}x")
        if op in SLOWER_AT_MOST and ratio > SLOWER_AT_MOST[op]:
            failed.append(f"{op}: {ratio:.2f}x slower, at most {SLOWER_AT_MOST[op]}x")
        if op in SECONDS_AT_MOST and linux > SECONDS_AT_MOST[op]:
            failed.append(f"{op}: {linux:.2f} s from Linux, at most {SECONDS_AT_MOST[op]} s")
    short = statistics.median(results["linux"]["short_command"])
    print(f"{'short_command':18} {'':>11} {short:10.3f}")
    if short > SHORT_COMMAND_LIMIT:
        failed.append(f"short command during a transfer: {short:.2f} s")
    if failed:
        sys.exit("Not met: " + "; ".join(failed))
    print("All criteria met.")


if __name__ == "__main__":
    main()
