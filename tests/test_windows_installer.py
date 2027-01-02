"""installer/windows.nsi (SPEC.md §Instalátor pro Windows): the installer
compiles without warnings and the final page after a failure carries the
step, the code and what stayed installed. NSIS calls .onInstFailed only after
the user closes that page, so the note must be ready before Abort. How the
page looks is checked by a human on Windows. Run by `make check`; needs
makensis."""

import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import install_texts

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
        self.assertIn("$(installer_kept_previous)", body)
        self.assertLess(body.rindex("StrCpy $AbortNote"), body.index('DetailPrint "$AbortNote"'))
        self.assertLess(body.index("SetDetailsPrint both"), body.index('DetailPrint "$AbortNote"'))

    def test_page_header_uses_the_note(self):
        self.assertIn('MUI_INSTFILESPAGE_ABORTHEADER_SUBTEXT "$AbortNote"', self.text)

    def test_section_aborts_only_through_fail(self):
        section = re.search(r'^Section "Install"\n(.*?)^SectionEnd', self.text, re.S | re.M).group(1)
        self.assertNotRegex(section, r"(?m)^\s*Abort\b")

    def test_kept_app_cancels_without_a_failure_record(self):
        body = function_body(self.text, "Cancelled")
        self.assertIn("$(installer_kept_previous)", body)
        self.assertNotIn("RecordFailure", body)
        self.assertLess(body.index("StrCpy $Cleaned 1"), body.index("Abort"))
        self.assertIn("--quit --confirm", self.text)
        self.assertIn("$(uninstaller_cancelled)", self.text)

    def test_new_program_asks_again_when_the_old_one_could_not_quit(self):
        # U-170: 0.3.4 crashes at --quit, its core keeps the files busy.
        section = re.search(r'^Section "Install"\n(.*?)^SectionEnd', self.text, re.S | re.M).group(1)
        ask = '"$INSTDIR.new\\${APP_ID}.exe" --quit'
        self.assertLess(section.index("File /r"), section.index(ask))
        self.assertLess(section.index(ask), section.index('Rename "$INSTDIR" "$INSTDIR.old"'))
        self.assertIn("IDRETRY retry", section)
        self.assertLess(section.index("retry:"), section.rindex(ask))

    def test_data_page_offers_the_choice_and_is_repainted(self):
        # U-172: the page came up with the confirm page still painted over
        # it, so the choice to delete the data could not be seen.
        pages = self.text.index("UninstPage custom un.DataPage un.DataPageLeave")
        self.assertLess(self.text.index("!insertmacro MUI_UNPAGE_CONFIRM"), pages)
        self.assertLess(pages, self.text.index("!insertmacro MUI_UNPAGE_INSTFILES"))
        body = function_body(self.text, "un.DataPage")
        self.assertIn("$(uninstaller_delete_data)", body)
        self.assertNotIn("${NSD_Check}", body)  # unchecked by default
        self.assertLess(body.index("${NSD_CreateTimer} un.DataPageRedraw"), body.index("nsDialogs::Show"))
        redraw = function_body(self.text, "un.DataPageRedraw")
        self.assertIn("${NSD_KillTimer} un.DataPageRedraw", redraw)
        self.assertIn("user32::RedrawWindow(p $HWNDPARENT", redraw)
        # Without user data there is nothing to ask.
        self.assertLess(body.index("Call un.DataSize"), body.index("Abort"))
        self.assertLess(body.index("Abort"), body.index("nsDialogs::Create"))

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
            # The app's texts, and the same texts in more languages (SPEC.md
            # §Jazyk instalace): NSIS must know every language of the table.
            czech = install_texts.load(ROOT)
            many = {code: next(iter(czech.values())) for code in ("en", *install_texts.NSIS_LANGUAGES)}
            script = NSI.read_text(encoding="utf-8")
            for name, texts in (("app", czech), ("many", many)):
                (tmp / f"{name}.nsh").write_text(install_texts.nsis(texts, script), encoding="utf-8")
            for contact, lang in (([], "app"), (["-DSUPPORT_CONTACT=podpora@example.cz"], "many")):
                result = subprocess.run(
                    ["makensis", "-V2", "-WX", *contact, "-DAPP_ID=app", "-DVERSION=0.0.0",
                     "-DARCH=x86_64", f"-DSRC={src}", f"-DICON={icon}", f"-DLANG_NSH={tmp / lang}.nsh",
                     f"-DOUTFILE={tmp / 'app-0.0.0-x86_64-windows-setup.exe.part'}", str(NSI)],
                    cwd=ROOT, check=False, capture_output=True, text=True,
                )
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
