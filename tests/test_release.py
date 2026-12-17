"""Release description and its signature (scripts/release.py, SPEC.md
§Automatická aktualizace). The app checks the same fixtures in src/update.rs.
Run by `make check`; needs openssl."""

import base64
import json
import shutil
import sys
import io
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "scripts"))
import release

FIXTURES = Path(__file__).parent / "fixtures" / "release"
# Test-only key pair, never used for a real release.
PRIVATE = (FIXTURES / "test-key-private.pem").read_text()
PUBLIC = FIXTURES / "test-key.pem"
OTHER = FIXTURES / "other-key.pem"


def zip_of(files):
    data = io.BytesIO()
    with zipfile.ZipFile(data, "w") as archive:
        archive.writestr("app-1.3.0-x86_64-windows/", b"")
        for name, content in files.items():
            archive.writestr(f"app-1.3.0-x86_64-windows/{name}", content)
    return data.getvalue()


def tar_of(files):
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w:gz") as archive:
        for name, content in files.items():
            info = tarfile.TarInfo(f"app-1.3.0-x86_64-linux/{name}")
            info.size = len(content)
            archive.addfile(info, io.BytesIO(content))
    return data.getvalue()


def sha(data):
    import hashlib

    return hashlib.sha256(data).hexdigest()


class ReleaseTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.dist = Path(temp.name)
        self.placeholder = self.dist / "placeholder.pem"
        self.placeholder.write_text("PLACEHOLDER\n")
        for name, data in {
            "app-1.3.0-x86_64-windows-setup.exe": b"setup",
            "app-1.3.0-x86_64-windows.zip": zip_of({"app.exe": b"exe", "sub/a.txt": b"a"}),
            "app-1.3.0-x86_64-linux.tar.gz": tar_of({"app": b"elf"}),
            "app-1.3.0-aarch64-macos.dmg": b"dmg",
            "app-1.2.0-x86_64-linux.tar.gz": b"old",
            "other-1.3.0-x86_64-linux.tar.gz": b"other",
        }.items():
            (self.dist / name).write_bytes(data)
        (self.dist / "app-1.3.0-x86_64-windows").mkdir()

    def sign(self, keys):
        release.sign(self.dist, PRIVATE, keys, "app", "1.3.0", "2026-12-11")

    def test_describes_only_this_version_and_app(self):
        self.sign([self.placeholder, PUBLIC])
        info = json.loads((self.dist / "release.json").read_text())
        self.assertEqual((info["app"], info["version"]), ("app", "1.3.0"))
        kinds = {(p["os"], p["arch"], p["kind"]) for p in info["packages"]}
        self.assertEqual(
            kinds,
            {
                ("windows", "x86_64", "installer"),
                ("windows", "x86_64", "archive"),
                ("linux", "x86_64", "archive"),
                ("macos", "aarch64", "dmg"),
            },
        )
        setup = next(p for p in info["packages"] if p["kind"] == "installer")
        self.assertEqual(setup["path"], "1.3.0/app-1.3.0-x86_64-windows-setup.exe")
        self.assertEqual(setup["size"], 5)
        self.assertEqual(release.verify(self.dist, [PUBLIC], "app")["version"], "1.3.0")

    def test_installed_files_with_hashes_per_package_and_in_the_notes(self):
        self.sign([PUBLIC])
        info = json.loads((self.dist / "release.json").read_text())
        rows = {(f["package"], f["path"], f["sha256"]) for f in info["installed_files"]}
        for package in ("app-1.3.0-x86_64-windows-setup.exe", "app-1.3.0-x86_64-windows.zip"):
            self.assertIn((package, "app.exe", sha(b"exe")), rows)
            self.assertIn((package, "sub/a.txt", sha(b"a")), rows)
        self.assertIn(("app-1.3.0-x86_64-linux.tar.gz", "app", sha(b"elf")), rows)
        self.assertFalse(any(f["package"].endswith(".dmg") for f in info["installed_files"]))
        text = release.notes(self.dist)
        self.assertIn(f"| `app.exe` | `{sha(b'exe')}` |", text)
        self.assertIn("### app-1.3.0-x86_64-windows-setup.exe", text)

    def test_signing_fails_when_no_trusted_key_verifies(self):
        with self.assertRaises(release.ReleaseError):
            self.sign([self.placeholder, OTHER])
        with self.assertRaises(release.ReleaseError):
            release.sign(self.dist, "PLACEHOLDER", [PUBLIC], "app", "1.3.0", "d")

    def test_verify_catches_changed_package_or_description(self):
        self.sign([PUBLIC])
        (self.dist / "app-1.3.0-x86_64-linux.tar.gz").write_bytes(b"evil")
        with self.assertRaises(release.ReleaseError):
            release.verify(self.dist, [PUBLIC], "app")
        (self.dist / "app-1.3.0-x86_64-linux.tar.gz").write_bytes(tar_of({"app": b"elf"}))
        self.sign([PUBLIC])
        description = self.dist / "release.json"
        description.write_text(description.read_text().replace("2026-12-11", "2026-12-12"))
        with self.assertRaises(release.ReleaseError):
            release.verify(self.dist, [PUBLIC], "app")
        with self.assertRaises(release.ReleaseError):
            release.verify(self.dist, [PUBLIC], "other")

    def test_no_package_is_an_error(self):
        with self.assertRaises(release.ReleaseError):
            release.describe(self.dist, "app", "9.9.9", "d")

    def test_fixture_checked_by_the_app_verifies(self):
        target = self.dist / "fixture"
        shutil.copytree(FIXTURES, target)
        (target / "app-1.3.0-x86_64-windows-setup.exe").write_bytes(b"abc")
        self.assertEqual(release.verify(target, [PUBLIC], "app")["app"], "app")

    def test_required_files_must_be_there_and_are_described(self):
        with self.assertRaises(release.ReleaseError):
            release.sign(self.dist, PRIVATE, [PUBLIC], "app", "1.3.0", "d", ["sources-1.3.0.tar"])
        files = self.dist / release.FILES_DIR
        files.mkdir()
        (files / "sources-1.3.0.tar").write_bytes(b"src")
        release.sign(self.dist, PRIVATE, [PUBLIC], "app", "1.3.0", "d", ["sources-1.3.0.tar"])
        info = json.loads((self.dist / "release.json").read_text())
        self.assertEqual(
            [(f["name"], f["path"], f["size"]) for f in info["files"]],
            [("sources-1.3.0.tar", "1.3.0/sources-1.3.0.tar", 3)],
        )
        release.verify(self.dist, [PUBLIC], "app")
        (files / "sources-1.3.0.tar").write_bytes(b"other")
        with self.assertRaises(release.ReleaseError):
            release.verify(self.dist, [PUBLIC], "app")

    def test_github_release_has_files_without_directory(self):
        files = self.dist / release.FILES_DIR
        files.mkdir()
        (files / "sources-1.3.0.tar").write_bytes(b"src")
        release.sign(self.dist, PRIVATE, [PUBLIC], "app", "1.3.0", "d", flat=True)
        info = json.loads((self.dist / "release.json").read_text())
        self.assertTrue(all(p["path"] == p["name"] for p in info["packages"] + info["files"]))
        release.verify(self.dist, [PUBLIC], "app")

    def test_channel(self):
        url = "https://github.com/NaseApka/app/releases/latest/download"
        self.assertEqual(release.check_channel("github", url + "/", "NaseApka/app"), "github")
        for channel, address in (
            ("github", "https://github.com/NaseApka/other/releases/latest/download"),
            ("github", "https://example.com/app"),
            ("private", url),
            ("", url),
            ("s3", url),
        ):
            with self.assertRaises(release.ReleaseError, msg=(channel, address)):
                release.check_channel(channel, address, "NaseApka/app")

    def test_publish(self):
        for value in ("auto", "manual"):
            self.assertEqual(release.check_publish(value), value)
        for value in ("", "Manual", "draft"):
            with self.assertRaises(release.ReleaseError, msg=value):
                release.check_publish(value)

    def test_a_human_publishes_the_release(self):
        # Spec distribution.md §Otisky a kontrola u Microsoftu.
        self.assertEqual(release.main(["publish"]), 0)
        self.assertEqual(release.cargo_value("package.metadata.release", "publish"), "manual")

    def test_install_scripts_get_the_values_of_the_app(self):
        settings = dict.fromkeys(release.INSTALL_SETTINGS, "")
        settings["first_run_switches"] = "separate-account"
        out = self.dist / "scripts"
        with self.assertRaises(release.ReleaseError):  # placeholder keys
            release.write_scripts(out, "app", "https://x/app", [self.placeholder, PUBLIC], settings)
        with self.assertRaises(release.ReleaseError):  # not https
            release.write_scripts(out, "app", "http://x/app", [PUBLIC], settings)
        release.write_scripts(out, "app", "https://x/app/", [PUBLIC, OTHER], settings)
        ps1 = (out / "install.ps1").read_bytes()
        self.assertTrue(ps1.startswith(b"\xef\xbb\xbf"), "PowerShell 5.1 needs the BOM")
        ps1 = ps1.decode("utf-8-sig")
        self.assertIn("[switch]$SeparateAccount,", ps1)
        self.assertIn("if ($SeparateAccount) { $FirstRun += '--separate-account' }", ps1)
        self.assertIn("$UpdateUrl = 'https://x/app'", ps1)
        sh = (out / "install.sh").read_text()
        self.assertIn("SWITCHES='separate-account'", sh)
        self.assertEqual(sh.count("-----BEGIN PUBLIC KEY-----"), 2)
        for bad in ({"min_cpus": "four"}, {"linux_min_os": "Ubuntu"}, {"linux_verified_os": "Ubuntu"}, {"first_run_switches": "--x"}):
            with self.assertRaises(release.ReleaseError):
                release.write_scripts(out, "app", "https://x", [PUBLIC], {**settings, **bad})

    def test_rsa_numbers_match_openssl(self):
        modulus, exponent = release.rsa_numbers(PUBLIC.read_text())
        text = release.openssl("rsa", "-pubin", "-in", str(PUBLIC), "-noout", "-modulus").stdout
        expected = text.strip().split("=", 1)[1].lower().lstrip("0")
        self.assertEqual(base64.b64decode(modulus).hex().lstrip("0"), expected)
        self.assertEqual(base64.b64decode(exponent), b"\x01\x00\x01")

    def test_reads_cargo_toml(self):
        manifest = self.dist / "Cargo.toml"
        manifest.write_text('[package]\nname = "app"\n\n[package.metadata.release]\nupdate_url = "https://x/"\n')
        self.assertEqual(release.cargo_value("package.metadata.release", "update_url", manifest), "https://x/")
        with self.assertRaises(release.ReleaseError):
            release.cargo_value("package", "version", manifest)


if __name__ == "__main__":
    unittest.main()
