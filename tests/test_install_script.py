"""install.sh against a local HTTPS server (scripts/release.py scripts,
SPEC.md §Instalační skripty): signature, checksum, the place of the program,
the app list and the switches of the first start. install.ps1 is checked by
a human on Windows. Run by `make check`; needs openssl, curl and Linux."""

import http.server
import os
import platform
import shutil
import ssl
import subprocess
import sys
import tarfile
import tempfile
import threading
import time
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "scripts"))
import install_texts
import release

FIXTURES = Path(__file__).parent / "fixtures" / "release"
PRIVATE = (FIXTURES / "test-key-private.pem").read_text()
SETTINGS = {
    "min_memory_mb": "",
    "min_cpus": "",
    "windows_min_build": "",
    "linux_min_os": "",
    "linux_verified_os": "",
    "first_run_switches": "separate-account",
}
# Stand-in for the app: records how the script called it.
FAKE_APP = """#!/bin/sh
case "$1" in
    --quit) exit 0 ;;
    --register) echo registered > "$HOME/register.log" ;;
    --swap-installation)
        # The real app swaps in one step (installation.rs put_in_place).
        d=$(cd "$(dirname "$0")" && pwd); d=${d%/Contents/MacOS}; t=${d%.new}
        if [ -e "$t" ]; then mv "$t" "$t.swap" && mv "$d" "$t" && mv "$t.swap" "$d"
        else mv "$d" "$t"; fi ;;
    *) echo "started $*" > "$HOME/start.log" ;;
esac
"""


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


@unittest.skipUnless(
    platform.system() == "Linux" and platform.machine() == "x86_64" and shutil.which("curl"),
    "needs Linux x86-64 and curl",
)
class InstallScriptTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.home = self.root / "home"
        self.home.mkdir()
        self.site = self.root / "site"
        (self.site / "1.3.0").mkdir(parents=True)
        cert, key = self.root / "cert.pem", self.root / "key.pem"
        subprocess.run(
            ["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
             "-subj", "/CN=localhost", "-addext", "subjectAltName=IP:127.0.0.1",
             "-keyout", str(key), "-out", str(cert)],
            check=True, capture_output=True,
        )
        self.cert = cert
        handler = lambda *a, **kw: Quiet(*a, directory=str(self.site), **kw)
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(cert, key)
        self.server.socket = context.wrap_socket(self.server.socket, server_side=True)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.shutdown)
        self.url = f"https://127.0.0.1:{self.server.server_address[1]}"
        self.publish(FAKE_APP)

    def publish(
        self, app_text: str, settings: dict = SETTINGS, flat: bool = False, texts: dict | None = None
    ) -> None:
        dist = self.root / "dist"
        shutil.rmtree(dist, ignore_errors=True)
        package = dist / "app-1.3.0-x86_64-linux"
        package.mkdir(parents=True)
        (package / "app").write_text(app_text)
        (package / "app").chmod(0o755)
        archive = dist / "app-1.3.0-x86_64-linux.tar.xz"
        with tarfile.open(archive, "w:xz") as tar:
            tar.add(package, arcname=package.name)
        shutil.rmtree(package)
        release.sign(dist, PRIVATE, [FIXTURES / "test-key.pem"], "app", "1.3.0", "2026-12-12", flat=flat)
        for name in ("release.json", "release.json.sig"):
            shutil.copy(dist / name, self.site / name)
        shutil.copy(archive, (self.site if flat else self.site / "1.3.0") / archive.name)
        # The other key first: any of the keys may sign.
        keys = [FIXTURES / "other-key.pem", FIXTURES / "test-key.pem"]
        release.write_scripts(self.root / "scripts", "app", self.url, keys, settings, texts)

    def install(
        self, *args: str, tools: Path | None = None, lang: str | None = "cs_CZ.UTF-8"
    ) -> subprocess.CompletedProcess:
        # The Czech source texts; the fallback of the app is English.
        env = {**os.environ, "HOME": str(self.home), "CURL_CA_BUNDLE": str(self.cert)}
        for name in ("LC_ALL", "LC_MESSAGES", "LANG"):
            env.pop(name, None)
        if lang is not None:
            env["LANG"] = lang
        if tools:
            env["PATH"] = f"{tools}:{env['PATH']}"
        for name in ("XDG_DATA_HOME", "XDG_CONFIG_HOME", "XDG_CACHE_HOME"):
            env.pop(name, None)
        # A new session has no terminal to ask in.
        return subprocess.run(
            ["sh", str(self.root / "scripts" / "install.sh"), *args],
            env=env, capture_output=True, text=True, start_new_session=True, timeout=60,
        )

    def fake_mac(self, version: str) -> Path:
        """Commands that make the script believe it runs on a Mac."""
        tools = self.root / f"mac-{version}"
        tools.mkdir()
        for name, body in {
            "uname": 'if [ "$1" = -m ]; then echo arm64; else echo Darwin; fi',
            "sw_vers": f"echo {version}",
            "sysctl": "echo 17179869184",
        }.items():
            (tools / name).write_text(f"#!/bin/sh\n{body}\n")
            (tools / name).chmod(0o755)
        return tools

    def record(self, cache: str = ".cache/app") -> dict[str, str]:
        """Record of the failure for the app (SPEC.md §Záznam o selhání instalace)."""
        path = self.home / cache / "install-failure.txt"
        record = dict(line.split("=", 1) for line in path.read_text().splitlines())
        self.assertRegex(record.pop("time"), r"^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$")
        self.assertEqual(record.pop("source"), "script")
        return record

    def assert_no_record(self):
        self.assertFalse((self.home / ".cache").exists())

    def wait_for(self, path: Path) -> str:
        for _ in range(50):
            if path.exists() and path.read_text():
                return path.read_text()
            time.sleep(0.1)
        self.fail(f"{path} missing")

    def test_installs_registers_and_starts_with_the_switches(self):
        result = self.install("--separate-account")
        self.assertEqual(result.returncode, 0, result.stderr)
        program = self.home / ".local" / "lib" / "app" / "app"
        self.assertTrue(os.access(program, os.X_OK))
        self.assertEqual(self.wait_for(self.home / "register.log"), "registered\n")
        self.assertEqual(self.wait_for(self.home / "start.log"), "started --separate-account\n")
        self.assertEqual(sorted(p.name for p in program.parent.parent.iterdir()), ["app"])
        self.assert_no_record()

    def test_installs_from_github_release_without_directory(self):
        shutil.rmtree(self.site / "1.3.0")
        self.publish(FAKE_APP, flat=True)
        result = self.install()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(os.access(self.home / ".local" / "lib" / "app" / "app", os.X_OK))

    def installed_quits_with(self, code: int) -> Path:
        """The installed app answers `--quit` with `code` and logs its arguments."""
        program = self.home / ".local" / "lib" / "app" / "app"
        text = FAKE_APP.replace(
            "--quit) exit 0 ;;", f'--quit) echo "$*" > "$HOME/quit.log"; exit {code} ;;'
        )
        # Replaced, not rewritten: the started app may still be running.
        new = program.with_name("app.tmp")
        new.write_text(text)
        new.chmod(0o755)
        new.replace(program)
        return program

    def test_update_over_the_running_app_goes_on_after_it_quit(self):
        # U-169: 10 = the app ran and has ended; the user confirmed its work.
        self.assertEqual(self.install().returncode, 0)
        self.installed_quits_with(10)
        result = self.install()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.home / "quit.log").read_text(), "--quit --confirm\n")
        self.assertEqual((self.home / ".local" / "lib" / "app" / "app").read_text(), FAKE_APP)
        self.assert_no_record()

    def test_update_cancelled_by_the_user_keeps_the_running_version(self):
        self.assertEqual(self.install().returncode, 0)
        program = self.installed_quits_with(11)
        kept = program.read_text()
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Zůstala vám dosavadní verze", result.stderr)
        self.assertEqual(program.read_text(), kept)
        self.assert_no_record()

    def test_app_that_does_not_quit_fails_the_update(self):
        self.assertEqual(self.install().returncode, 0)
        self.installed_quits_with(1)
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(
            self.record(), {"version": "1.3.0", "step": "stop-app", "code": "app-running", "error": "1"}
        )

    def test_unknown_switch_is_refused(self):
        result = self.install("--nope")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("--nope", result.stderr)
        self.assert_no_record()

    def test_changed_package_is_refused_and_installed_version_stays(self):
        self.assertEqual(self.install().returncode, 0)
        archive = self.site / "1.3.0" / "app-1.3.0-x86_64-linux.tar.xz"
        data = archive.read_bytes()
        archive.write_bytes(data[:-1] + bytes([data[-1] ^ 1]))
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("součet", result.stderr)
        self.assertTrue((self.home / ".local" / "lib" / "app" / "app").exists())
        expected = {"version": "1.3.0", "step": "verify-package", "code": "bad-checksum"}
        self.assertEqual(self.record(), expected)
        self.assertIn("krok verify-package, kód bad-checksum", result.stderr)
        # A later success leaves the record for the app.
        archive.write_bytes(data)
        self.assertEqual(self.install().returncode, 0)
        self.assertEqual(self.record(), expected)

    def test_foreign_signature_is_refused(self):
        (self.site / "release.json").write_text(
            (self.site / "release.json").read_text().replace("2026-12-12", "2026-12-13")
        )
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("podpis", result.stderr)
        self.assertFalse((self.home / ".local" / "lib" / "app").exists())
        self.assertEqual(self.record(), {"step": "verify-description", "code": "bad-signature"})

    def test_failed_download_is_recorded_without_the_address(self):
        (self.site / "release.json").unlink()
        self.assertNotEqual(self.install().returncode, 0)
        self.assertEqual(
            self.record(),
            {"step": "download-description", "code": "download-failed", "error": "22"},
        )

    def test_version_of_macos_is_not_recorded_as_the_version_of_the_app(self):
        (self.site / "release.json").unlink()
        for version, step, code in (
            ("1.0", "check-computer", "unsupported-system"),
            ("99.1", "download-description", "download-failed"),
        ):
            with self.subTest(code):
                result = self.install(tools=self.fake_mac(version))
                self.assertNotEqual(result.returncode, 0)
                record = self.record("Library/Caches/cz.naseapka.app")
                self.assertEqual((record["step"], record["code"]), (step, code))
                self.assertNotIn("version", record)

    def test_unexpected_failure_is_recorded(self):
        (self.home / ".local").write_text("not a directory")
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        record = self.record()
        self.assertEqual((record["step"], record["code"]), ("unpack", "unexpected"))
        self.assertIn("kód unexpected", result.stderr)

    def test_unwritable_record_does_not_hide_the_failure(self):
        (self.home / ".cache").write_text("not a directory")
        (self.site / "release.json").unlink()
        result = self.install()
        self.assertEqual(result.returncode, 1)
        self.assertIn("kód download-failed", result.stderr)

    def test_unmet_requirement_without_terminal_needs_force(self):
        self.publish(FAKE_APP, {**SETTINGS, "min_memory_mb": "99999999", "linux_min_os": "nix 99"})
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("paměť aspoň 99999999 MB", result.stderr)
        self.assertIn("nix 99", result.stderr)
        self.assertIn("--force", result.stderr)
        self.assertEqual(self.record(), {"step": "check-computer", "code": "unmet-requirements"})
        self.assertEqual(self.install("--force").returncode, 0)

    def test_unverified_linux_gets_only_a_warning(self):
        os_release = platform.freedesktop_os_release()
        here = f"{os_release['ID']} {os_release.get('VERSION_ID', '0')}"
        for verified, warned in (("nix 99", True), (here, False)):
            with self.subTest(verified):
                self.publish(FAKE_APP, {**SETTINGS, "linux_verified_os": verified})
                result = self.install()
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual("Upozornění" in result.stderr, warned, result.stderr)
                if warned:
                    self.assertIn(f"nix 99 (tady je {here})", result.stderr)

    def test_language_follows_lang_and_falls_back_to_the_first(self):
        """SPEC.md §Jazyk instalace: the first language of the app is the fallback."""
        czech = install_texts.load()["cs"]
        english = {**czech, "install-unknown-switch": "unknown switch { $switch }",
                   "install-failed": "Installing { $app } failed: { $reason }",
                   "install-done-linux": "Done: { $app } { $version } is in the app list."}
        self.publish(FAKE_APP, texts={"en": english, "cs": czech})
        for lang, expected in (
            ("cs_CZ.UTF-8", "Instalace app selhala: neznámý přepínač --nope"),
            ("en_GB.UTF-8", "Installing app failed: unknown switch --nope"),
            ("de_DE.UTF-8", "Installing app failed: unknown switch --nope"),
            ("", "Installing app failed: unknown switch --nope"),
            ("C", "Installing app failed: unknown switch --nope"),
        ):
            with self.subTest(lang):
                result = self.install("--nope", lang=lang)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(expected, result.stderr)
        result = self.install(lang="en_US.UTF-8")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Done: app 1.3.0 is in the app list.", result.stderr)

    def test_text_with_shell_characters_stays_literal(self):
        czech = install_texts.load()["cs"]
        tricky = {**czech, "install-unknown-switch": "a \\ \" $HOME `id` ' { $switch }"}
        self.publish(FAKE_APP, texts={"cs": tricky})
        result = self.install("--nope")
        self.assertIn("a \\ \" $HOME `id` ' --nope", result.stderr)


class InstallTextsTest(unittest.TestCase):
    def parse(self, text: str) -> dict:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "install.ftl"
            path.write_text(text, encoding="utf-8")
            return install_texts.parse(path)

    def test_variables_are_normalised(self):
        self.assertEqual(self.parse("# c\na-b = x {$name} y\n"), {"a-b": "x { $name } y"})

    def test_other_fluent_is_refused(self):
        for text in ("a = { NUMBER($n) }\n", "a = {\"{\"}\n", "a =\n    x\n", "a = x\na = y\n"):
            with self.subTest(text), self.assertRaises(install_texts.TextsError):
                self.parse(text)


if __name__ == "__main__":
    unittest.main()
