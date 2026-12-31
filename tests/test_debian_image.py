"""The Linux image keeps the programs of its overlay runnable (U-141)."""

import importlib.util
import tarfile
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("debian", ROOT / "package/vm/debian.py")
debian = importlib.util.module_from_spec(spec)
spec.loader.exec_module(debian)


class AssembleTest(unittest.TestCase):
    def test_uv_and_scripts_are_executable_other_files_not(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            with tarfile.open(tmp / "image.tar", "w"):
                pass
            overlay = tmp / "overlay"
            for name in ["usr/local/bin/uv", "usr/local/bin/uvx", "usr/lib/boxmybot/system-apt", "etc/motd"]:
                (overlay / name).parent.mkdir(parents=True, exist_ok=True)
                (overlay / name).write_text("x")
            debian.assemble(str(tmp / "image.tar"), str(overlay), str(tmp / "out.tar"))
            with tarfile.open(tmp / "out.tar") as out:
                modes = {m.name.removeprefix("./"): m.mode for m in out if m.isfile()}
        for name in ["usr/local/bin/uv", "usr/local/bin/uvx", "usr/lib/boxmybot/system-apt"]:
            self.assertEqual(modes[name], 0o755, name)
        self.assertEqual(modes["etc/motd"], 0o644)


if __name__ == "__main__":
    unittest.main()
