"""install.sh killed at a random moment (SPEC.md §Automatická aktualizace,
Přerušená výměna): the installed program is always the old or the new
version, and the next installation goes through. The swap of the stand-in app
is the same single renameat2(RENAME_EXCHANGE) as installation.rs
put_in_place. Run by `make check`; needs Linux x86-64, openssl and curl."""

import os
import random
import signal
import subprocess
import time
import unittest

import test_install_script as base

# Like base.FAKE_APP, but `--version` says which build it is and the swap is one
# atomic call.
SWAPPING_APP = """#!/bin/sh
case "$1" in
    --version) echo "app {build}" ;;
    --swap-installation)
        d=$(cd "$(dirname "$0")" && pwd)
        exec python3 -c '
import ctypes, os, sys
new, dir = sys.argv[1], sys.argv[1][:-4]
if not os.path.exists(dir):
    os.rename(new, dir); sys.exit(0)
libc = ctypes.CDLL(None, use_errno=True)
if libc.renameat2(-100, new.encode(), -100, dir.encode(), 2) != 0:
    sys.exit(os.strerror(ctypes.get_errno()))
' "$d" ;;
    *) ;;
esac
"""
ATTEMPTS = 25


class InterruptedInstallTest(base.InstallScriptTest):
    def setUp(self):
        super().setUp()
        # A killed download breaks the connection; that is expected here.
        self.server.handle_error = lambda *args: None

    def run_install(self) -> subprocess.Popen:
        env = {**os.environ, "HOME": str(self.home), "CURL_CA_BUNDLE": str(self.cert)}
        return subprocess.Popen(
            ["sh", str(self.root / "scripts" / "install.sh")],
            env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            start_new_session=True,
        )

    def installed_build(self) -> str:
        program = self.home / ".local" / "lib" / "app" / "app"
        result = subprocess.run([str(program), "--version"], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout.strip()

    def test_killed_install_leaves_a_complete_version(self):
        seed = int(os.environ.get("INTERRUPT_SEED", time.time_ns() % 10**6))
        print(f"\nINTERRUPT_SEED={seed}")
        rng = random.Random(seed)
        self.publish(SWAPPING_APP.format(build="old"))
        self.assertEqual(self.install().returncode, 0)
        # How long a whole run takes, to pick moments inside it.
        start = time.monotonic()
        self.assertEqual(self.install().returncode, 0)
        whole = time.monotonic() - start
        builds = ["old", "new"]
        for attempt in range(ATTEMPTS):
            build = builds[attempt % 2]
            self.publish(SWAPPING_APP.format(build=build))
            before = self.installed_build()
            process = self.run_install()
            time.sleep(rng.uniform(0, whole))
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            process.wait()
            self.assertIn(self.installed_build(), {before, f"app {build}"},
                          f"attempt {attempt}, seed {seed}")
        # The next installation goes through and leaves no leftovers.
        self.publish(SWAPPING_APP.format(build="final"))
        self.assertEqual(self.install().returncode, 0)
        self.assertEqual(self.installed_build(), "app final")
        lib = self.home / ".local" / "lib"
        self.assertEqual(sorted(p.name for p in lib.iterdir()), ["app"])


# Only the test above; the inherited ones run in test_install_script.
for name in list(vars(base.InstallScriptTest)):
    if name.startswith("test_"):
        setattr(InterruptedInstallTest, name, None)

if __name__ == "__main__":
    unittest.main()
