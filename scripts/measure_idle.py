#!/usr/bin/env python3
"""Measures how much processor time the idle app takes (spec runtime.md
§Zátěž v klidu, platform/R16). Run on an installed release package:

    python3 scripts/measure_idle.py <path to the app>

It restarts the app, runs the diagnostics and measures with Linux and without
it, with the window closed and open. Ends with an error above a limit. Nobody
may use the app or the computer much meanwhile; it takes about 9 minutes.
"""

import json
import os
import subprocess
import sys
import time
from pathlib import Path

REST = 30
MEASURED = 60
LIMITS = {True: 3.0, False: 1.0}  # with Linux, without it; % of one processor
EMULATOR = "qemu-system"
# On a Mac the system runs Linux in a process of its own.
MAC_LINUX = "com.apple.Virtualization.VirtualMachine"
WINDOWS = os.name == "nt"


def processes_windows():
    script = (
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8;"
        "Get-CimInstance Win32_Process | Select-Object ProcessId,ExecutablePath,"
        "CommandLine,KernelModeTime,UserModeTime | ConvertTo-Json -Compress"
    )
    out = subprocess.run(
        ["powershell", "-NoProfile", "-Command", script], capture_output=True, check=True
    ).stdout
    for p in json.loads(out.decode("utf-8")):
        if p["ExecutablePath"]:
            spent = (p["KernelModeTime"] + p["UserModeTime"]) / 1e7
            yield p["ProcessId"], p["ExecutablePath"], p["CommandLine"] or "", spent


def processes_linux():
    tick = os.sysconf("SC_CLK_TCK")
    for entry in Path("/proc").iterdir():
        if not entry.name.isdigit():
            continue
        try:
            exe = os.readlink(entry / "exe")
            command = (entry / "cmdline").read_bytes().replace(b"\0", b" ").decode(errors="replace")
            fields = (entry / "stat").read_text().rpartition(")")[2].split()
        except OSError:
            continue  # of another user, or it has ended
        yield int(entry.name), exe, command, (int(fields[11]) + int(fields[12])) / tick


def processes_mac():
    out = subprocess.run(
        ["ps", "-axo", "pid=,time=,command="], capture_output=True, check=True, text=True
    ).stdout
    for line in out.splitlines():
        pid, spent, command = line.split(None, 2)
        seconds = 0.0
        for part in spent.replace("-", ":").split(":"):
            seconds = seconds * 60 + float(part)
        yield int(pid), command, command, seconds


def processes():
    if WINDOWS:
        return processes_windows()
    return processes_mac() if sys.platform == "darwin" else processes_linux()


def of_app(app):
    """Processes of the app: from its folder and the copy of the connector."""
    folder = str(app.parent).lower()
    if sys.platform == "darwin":
        folder = str(app.parent.parent).lower()  # Contents
    found = {}
    for pid, exe, command, spent in processes():
        path = exe.lower()
        if path.startswith(folder) or "boxmybot-connect" in path or MAC_LINUX.lower() in path:
            name = Path(exe.split(" --")[0]).name
            if "--window" in command:
                name += " (window)"
            # The bundled emulator of Ubuntu starts through its own loader.
            elif EMULATOR in command and EMULATOR not in name:
                name = EMULATOR
            found[pid] = (name, spent)
    return found


def measure(app):
    before, started = of_app(app), time.monotonic()
    time.sleep(MEASURED)
    after, took = of_app(app), time.monotonic() - started
    rows = []
    for pid, (name, spent) in after.items():
        earlier = before[pid][1] if pid in before else 0.0
        rows.append((100 * (spent - earlier) / took, name, pid))
    for pid, (name, _) in before.items():
        if pid not in after:
            sys.exit(f"{name} ({pid}) ended during the measurement; measure again")
    return sorted(rows, reverse=True)


def is_linux(name):
    return EMULATOR in name or MAC_LINUX in name


def quiet(app, *args):
    return subprocess.run(
        [app, *args], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False
    ).returncode


def start(app, *args):
    subprocess.Popen(
        [app, *args], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, stdin=subprocess.DEVNULL
    )
    time.sleep(8)


def restart(app):
    if quiet(app, "--quit") != 0:
        sys.exit("the running app did not quit")
    start(app, "--background")


def check(app, linux, window):
    time.sleep(REST)
    rows = measure(app)
    names = [name for _, name, _ in rows]
    if any(is_linux(n) for n in names) != linux:
        sys.exit(f"Linux {'does not run' if linux else 'runs'}: {names}")
    if any("(window)" in n for n in names) != window:
        sys.exit(f"the window is {'closed' if window else 'open'}: {names}")
    total = sum(row[0] for row in rows)
    limit = LIMITS[linux]
    verdict = "ok" if total <= limit else "OVER THE LIMIT"
    state = f"{'with' if linux else 'without'} Linux, window {'open' if window else 'closed'}"
    print(f"{state}: {total:.2f} % (limit {limit:g} %) {verdict}")
    for share, name, pid in rows:
        print(f"    {share:6.2f} %  {name} ({pid})")
    sys.stdout.flush()
    return total <= limit


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    app = Path(sys.argv[1]).resolve()
    if not app.is_file():
        sys.exit(f"no app at {app}")
    restart(app)
    if quiet(app, "--test") != 0:
        sys.exit("the diagnostics failed; run the app with --test to see why")
    good = [check(app, linux=True, window=False)]
    start(app)
    good.append(check(app, linux=True, window=True))
    # A new start of the app has no Linux until somebody needs it.
    restart(app)
    good.append(check(app, linux=False, window=False))
    start(app)
    good.append(check(app, linux=False, window=True))
    if not all(good):
        sys.exit("the idle app takes too much processor time")


if __name__ == "__main__":
    main()
