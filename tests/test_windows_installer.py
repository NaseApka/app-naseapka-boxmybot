"""installer/windows.nsi (SPEC.md §Instalátor pro Windows): the installer
compiles without warnings and the final page after a failure carries the
step, the code and what stayed installed. NSIS calls .onInstFailed only after
the user closes that page, so the note must be ready before Abort. How the
page looks is checked by a human on Windows. Run by `make check`; needs
makensis."""

import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).parent.parent
NSI = ROOT / "installer" / "windows.nsi"


def function_body(text, name):
    match = re.search(rf"^Function {re.escape(name)}\n(.*?)^FunctionEnd", text, re.S | re.M)
    assert match, f"Function {name} not found"
    return match.group(1)


class AbortNoteTest(unittest.TestCase):
    def setUp(self):
        self.text = NSI.read_text(encoding="utf-8")

    def test_fail_prepares_the_page_before_abort(self):
        body = function_body(self.text, "Fail")
        self.assertLess(body.index("Call FailCleanup"), body.index("Abort"))

    def test_cleanup_sets_the_note_and_prints_it(self):
        body = function_body(self.text, "FailCleanup")
        self.assertIn("Zůstala vám dosavadní verze", body)
        self.assertLess(body.rindex("StrCpy $AbortNote"), body.index('DetailPrint "$AbortNote"'))
        self.assertLess(body.index("SetDetailsPrint both"), body.index('DetailPrint "$AbortNote"'))

    def test_page_header_uses_the_note(self):
        self.assertIn('MUI_INSTFILESPAGE_ABORTHEADER_SUBTEXT "$AbortNote"', self.text)

    def test_section_aborts_only_through_fail(self):
        section = re.search(r'^Section "Install"\n(.*?)^SectionEnd', self.text, re.S | re.M).group(1)
        self.assertNotRegex(section, r"(?m)^\s*Abort\b")

    def test_on_inst_failed_is_only_a_safety_net(self):
        self.assertEqual(function_body(self.text, ".onInstFailed").strip(), "Call FailCleanup")


@unittest.skipUnless(shutil.which("makensis"), "makensis is not installed")
class CompileTest(unittest.TestCase):
    def test_compiles_without_warnings(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            src = tmp / "pkg"
            src.mkdir()
            (src / "app.exe").write_bytes(b"MZ")
            icon = tmp / "app.ico"
            subprocess.run(
                ["python3", "scripts/make_icon.py", "assets/media/app.png", str(icon)],
                cwd=ROOT, check=True,
            )
            for contact in ([], ["-DSUPPORT_CONTACT=podpora@example.cz"]):
                result = subprocess.run(
                    ["makensis", "-V2", "-WX", *contact, "-DAPP_ID=app", "-DVERSION=0.0.0",
                     "-DARCH=x86_64", f"-DSRC={src}", f"-DICON={icon}",
                     f"-DOUTFILE={tmp / 'app-0.0.0-x86_64-windows-setup.exe.part'}", str(NSI)],
                    cwd=ROOT, check=False, capture_output=True, text=True,
                )
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
