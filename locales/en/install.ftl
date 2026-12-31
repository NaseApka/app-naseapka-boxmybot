# Texts of the install scripts, the installer and the uninstaller for Windows
# (SPEC.md §Installation language). Single-line messages only, with variables { $name }.

## Install scripts (install.sh, install.ps1)
install-failed = Installing { $app } failed: { $reason }
install-failed-at = Installing { $app } failed: { $reason } (step { $step }, code { $code })
install-failed-unexpected = Installing { $app } failed (step { $step }, code unexpected)
install-unknown-switch = unknown switch { $switch }
install-unknown-argument = unknown argument { $argument }
install-cancelled = cancelled
install-linux-processor = processor { $processor }, the Linux version is for x86-64 only
install-mac-intel = Mac with an Intel processor, { $app } needs Apple Silicon
install-macos-old = needs macOS { $required } or later (this one has { $found })
install-unsupported-system = system { $system } is not supported; for Windows use install.ps1
install-windows-processor = processor { $processor } is not supported
install-unmet-linux = { $required } or later (this one has { $found })
install-unverified-linux = Note: on Linux, { $app } is only tested on { $verified } (this one has { $found }). Installation continues.
install-unmet-windows = Windows build { $required } or later (this one has { $found })
install-unmet-memory = at least { $required } MB of memory (this one has { $found } MB)
install-unmet-cpus = at least { $required } logical processors (this one has { $found })
install-unmet-title = This computer doesn't meet what { $app } needs:
install-unmet-risk = The program may not work properly.
install-ask-terminal = Install anyway? [y/N]
# "Yes" answers separated by spaces, lowercase; y and yes always work.
install-yes-answers = y yes
install-unmet-no-terminal = can't ask without a terminal; to install anyway, use the switch { $switch }
install-missing-tool = program { $tool } is missing
install-missing-download-tool = neither curl nor wget is available
install-download-failed = can't download { $address }
install-bad-signature = the release description's signature doesn't match the NašeApka key
install-wrong-app = the release description belongs to a different app
install-no-package = release { $version } has no package { $package }
install-bad-path = invalid package path { $path }
install-downloading = Downloading { $app } { $version }…
install-bad-size = the package size doesn't match the release description
install-bad-checksum = the package checksum doesn't match the release description
install-app-running = the running { $app } didn't quit; quit it and try again
install-unpack-failed = the package can't be unpacked
install-attach-failed = the disk image can't be opened
install-copy-failed = the app can't be copied
install-program-missing = { $app } is missing from the package
install-replace-failed = the new version can't be written to { $path }
install-register-failed = the app can't be added to the list of applications
install-done-linux = Done: { $app } { $version } is in the list of applications.
install-done-macos = Done: { $app } { $version } is in the Applications folder in your home folder.
install-record-failed = The failure record couldn't be written.
install-no-installer = release { $version } has no installer for { $processor }
install-installer-exit = the installer ended with code { $number }
install-done-windows = Done: { $app } { $version } is in the Start menu.

## Installer for Windows (windows.nsi)
installer-report-contact = Send to { $contact }: step { $step }, code { $code }.
installer-report = For support: step { $step }, code { $code }.
installer-retry-report-contact = If that doesn't help, send to { $contact }: step { $step }, code { $code }.
installer-not-finished = The installation wasn't completed
installer-arm-only = This version is only for computers with an ARM processor. Download the x86_64 version.
installer-needs-64bit = The program needs a 64-bit computer.
installer-unmet-arm = x86-64 processor (this computer has ARM, the program will run slower or not at all)
installer-ask = Install anyway?
installer-kept-previous = You still have your previous version of { $app }.
installer-files-locked = The { $app } files are in use by another program, such as an antivirus. Close other programs and try again.
installer-unpacking = Unpacking files, this may take a few minutes…
installer-write-failed = The files couldn't be written. The previous state remains.

## Uninstaller for Windows (windows.nsi)
uninstaller-data-title = User data
uninstaller-data-subtitle = Data and settings are usually kept.
uninstaller-delete-data = Also delete my data and settings ({ $size })
uninstaller-size-unknown = the size couldn't be determined
uninstaller-size-small = less than 1 kB
uninstaller-size-kb = { $whole } kB
uninstaller-size-mb = { $whole }.{ $tenths } MB
uninstaller-size-gb = { $whole }.{ $tenths } GB
uninstaller-cancelled = Uninstall cancelled, { $app } keeps running.
uninstaller-not-started = not started
uninstaller-exit-code = code { $number }
uninstaller-cleanup-failed = Cleanup before uninstalling failed: { $reason }
uninstaller-continue = Continue uninstalling? Some things from the program may stay on the computer.
uninstaller-files-left = Some files are still in use by a running program and were left in:
uninstaller-data-left = Some data couldn't be deleted. It was left in:

## BoxMyBot uninstaller (app pages in windows.nsi)
uninstaller-data-note = Deletes the settings and Linux, including everything projects saved in it. Project folders with your files stay.
uninstaller-done-title = { $app } is uninstalled
uninstaller-done-subtitle = Project folders were left unchanged.
uninstaller-done-agents = Remove the connections to agents yourself:
uninstaller-done-claude = Claude: Settings, Desktop app, Extensions, { $app }, Uninstall.
uninstaller-done-codex = Codex: in the file { $file }, delete the [mcp_servers.boxmybot] section.
uninstaller-done-guide = The steps are also in the downloadable guide.
uninstaller-finish = Finish
