"""Choice and order of what scripts/sign_macos.py signs; codesign itself runs
only on a Mac. Run by `make check`."""

import plistlib
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "scripts"))
import sign_macos

MACHO = b"\xcf\xfa\xed\xfe" + b"\0" * 28
FAT = b"\xca\xfe\xba\xbe" + (2).to_bytes(4, "big")
JAVA = b"\xca\xfe\xba\xbe" + (65).to_bytes(4, "big")


class SignMacosTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.app = Path(temp.name, "demo.app")
        self.rights = Path(temp.name, "entitlements")
        self.rights.mkdir()
        self.plist("Contents/Info.plist", "demo")
        self.file("Contents/MacOS/demo", MACHO)

    def file(self, path, content):
        target = self.app / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(content)

    def plist(self, path, program):
        self.file(path, plistlib.dumps({"CFBundleExecutable": program} if program else {}))

    def right(self, name):
        (self.rights / f"{name}.plist").write_bytes(plistlib.dumps({"com.apple.security.virtualization": True}))

    def signed(self):
        return [str(item.path.relative_to(self.app)) for item in sign_macos.find_items(self.app)]

    def add_chromium(self):
        framework = "Contents/Helpers/Chromium.app/Contents/Frameworks/Chromium Framework.framework"
        version = f"{framework}/Versions/1"
        self.plist("Contents/Helpers/Chromium.app/Contents/Info.plist", "Chromium")
        self.file("Contents/Helpers/Chromium.app/Contents/MacOS/Chromium", MACHO)
        self.plist(f"{version}/Resources/Info.plist", "Chromium Framework")
        self.file(f"{version}/Chromium Framework", MACHO)
        self.file(f"{version}/Libraries/libEGL.dylib", FAT)
        self.plist(f"{version}/Helpers/Chromium Helper.app/Contents/Info.plist", "Chromium Helper")
        self.file(f"{version}/Helpers/Chromium Helper.app/Contents/MacOS/Chromium Helper", MACHO)
        (self.app / framework / "Versions/Current").symlink_to("1")
        (self.app / framework / "Chromium Framework").symlink_to("Versions/Current/Chromium Framework")
        return version

    def test_app_alone_is_signed_once(self):
        self.assertEqual(self.signed(), ["."])

    def test_nested_programs_are_signed_from_the_innermost(self):
        version = self.add_chromium()
        self.file("Contents/MacOS/demo-connect", MACHO)
        signed = self.signed()
        self.assertCountEqual(
            signed,
            [
                ".",
                "Contents/MacOS/demo-connect",
                "Contents/Helpers/Chromium.app",
                version,
                f"{version}/Libraries/libEGL.dylib",
                f"{version}/Helpers/Chromium Helper.app",
            ],
        )
        for index, path in enumerate(signed):
            for earlier in signed[:index]:
                self.assertFalse(Path(path).is_relative_to(earlier), f"{earlier} before {path}")

    def test_entitlements_go_to_the_named_program_only(self):
        self.add_chromium()
        self.right("demo")
        self.right("Chromium Helper.app")
        with_rights = {
            Path(command[-1]).name: Path(command[command.index("--entitlements") + 1]).name
            for command in sign_macos.commands(self.app, self.rights)
            if "--entitlements" in command
        }
        self.assertEqual(
            with_rights, {"demo.app": "demo.plist", "Chromium Helper.app": "Chromium Helper.app.plist"}
        )

    def test_entitlements_without_a_program_fail(self):
        self.right("missing")
        with self.assertRaisesRegex(sign_macos.SignError, "missing"):
            sign_macos.commands(self.app, self.rights)

    def test_broken_entitlements_fail(self):
        (self.rights / "demo.plist").write_text("<plist")
        with self.assertRaisesRegex(sign_macos.SignError, "neplatný"):
            sign_macos.commands(self.app, self.rights)

    def test_missing_entitlements_directory_is_fine(self):
        self.rights.rmdir()
        self.assertEqual(len(sign_macos.commands(self.app, self.rights)), 2)

    def test_program_in_resources_fails(self):
        self.file("Contents/Resources/tool", MACHO)
        with self.assertRaisesRegex(sign_macos.SignError, "Resources/tool"):
            self.signed()

    def test_data_and_bundles_without_program(self):
        self.file("Contents/Resources/Tool.class", JAVA)
        self.file("Contents/Resources/linux.img", b"\x7fELF")
        self.plist("Contents/Resources/Data.bundle/Contents/Info.plist", None)
        self.assertEqual(self.signed(), ["Contents/Resources/Data.bundle", "."])


if __name__ == "__main__":
    unittest.main()
