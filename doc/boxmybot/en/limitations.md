# Limitations and known issues

Features that aren't in this version yet are listed in the
[overview of what doesn't work yet](capabilities.md#not-working-yet). Here is
what to keep in mind about what does work.

<a id="security"></a>

## Security

- **Whoever gets the private key of a template author can release a version
  that the app accepts as genuine.** The author protects the key and, if it
  leaks, releases the template again with a new identifier.
- **The app doesn't distinguish programs running under your account.** Any program
  you run on the computer under your account can reach projects through it. Don't let
  programs you don't trust do that: don't run them.
- **Allowed projects are separated from each other in Linux only by a Linux user account.**
  If a command exploited a Linux bug and gained administrator rights, it would see all
  allowed projects and the homes of all projects in Linux, even the ones not allowed. Projects you
  haven't allowed the agent don't get into Linux. It couldn't reach anything else on the computer.
- **The app doesn't protect project files from changes.** What the agent overwrites or deletes
  can't be undone in BoxMyBot unless it's in the git history. Put copies in the project,
  not your only originals, and save your work as versions.

<a id="computer-and-installation"></a>

## Computer and installation

- **Windows 10 only with Extended Security Updates (ESU)
  and no later than 12 Oct 2027.** Without them, Windows 10 gets no security
  fixes.
- **The packages for Windows, Mac and Linux aren't digitally signed.** The system
  won't show a verified publisher and may warn during installation or block the app,
  on Windows 11 mainly Smart App Control. The steps are in [installation](installation.md#install-windows).
- **The installer doesn't detect a dual-core processor with four threads.** Such a computer
  doesn't meet the requirements, but no warning appears. Check the number of cores yourself.
- **Macs with an Intel processor and systems older than macOS 15 aren't supported.**
  The system refuses the app on them with its own message.
- **On a Mac the app doesn't see when starting after login is disabled in System Settings.**
  The switch in the app's Settings then shows on, even though the app doesn't start
  after login.
- **On a Mac the app doesn't notice when a new version crashes after an update.** It restores
  the previous version only if replacing or starting fails right away. If
  the new version crashes only after starting, install the app again with the command from the guide.
- If you disable the app's startup in Task Manager, the app window doesn't show it.
- The projects folder must not be on a network drive.
- The "System" appearance is taken when the app starts. If you switch
  the light or dark mode of the system while it runs, the window changes only
  after the app starts again.

<a id="speed"></a>

## Speed

- **Commands are slower than directly on the computer**, because they run in
  a virtual machine.
- **Without fast virtualization Linux runs in the slow software mode**, several
  times slower. In Windows the Windows Hypervisor Platform feature speeds it up
  (the **Speed up** button, takes effect after restarting Windows); if
  virtualization is turned off in the BIOS/UEFI settings, it needs to be turned on
  there. On Ubuntu without KVM Linux stays in the slow mode.
  In Windows 10 fast virtualization doesn't work in the app's isolation, so Linux always runs in the slow mode there.
- **On Windows reading large files from a project is slower**: from Linux about 9 times slower than directly in Windows (around 45 MB/s); writing about 1.5 times slower. Video conversion isn't held back by it, the processor decides; operations on large files without conversion (copying, cutting) are. `git status` on a project with thousands of files takes several seconds on Windows.
- **Writing many small files to a project is slow**, tens of milliseconds per
  file. The agent is instructed to keep downloaded packages and helper files in the project
  home, where this doesn't apply.
- **The first Linux start after installation may take longer** when an antivirus
  checks the new files.
- Linux turns off after 30 minutes without work, and the next command waits a moment for it
  to start. Background commands prevent turning off.
- **At most one browser runs in Linux at a time** (a screenshot, the window
  or the browser of the agent). Another project waits for it at most 30 s and
  then is told to try again in a while.

<a id="agent-work"></a>

## Agent work

- **Commands have internet access only to allowed addresses.** Without asking, only packages for
  Python (PyPI) and for Debian. GitHub and npm need to be allowed. The app ends a connection to
  an address that isn't allowed right away, and the agent learns about it with the reason.
- **You allow addresses in the project detail** (by clicking the project in the window), by confirming
  the agent's request, or by writing to the `projects.yaml` file. Protocol, port and blocked connections are in the project detail after expanding **Details**.
- **A website from Linux is visible only on this computer.** The agent publishes it at
  `http://localhost:<číslo>/`; it can't be opened from a phone or another computer on the network.
  Publishing ends when Linux or the server is turned off; the agent then publishes it
  again at the same address.
- **Links to files (symlinks) can't be created in the project folder.** The agent
  uses a copy. The app refuses an existing link that leads outside the project.
- **You can't have two files that differ only in letter case**, for example
  `Obrazek.png` and `obrazek.png`.
- **The `git init` command fails in a project**, and so does downloading another repository into
  it. Git is set up by the app's tool.
- **The author of saved versions is `BoxMyBot user`** unless the agent gives a name
  and e-mail with the command. They can't be set permanently in the project.
- **Programs that watch for file changes may not notice a new, deleted or
  renamed file** when the change was made in Windows. The agent should then
  restart them. Changed file content is noticed within a second.
- **After Linux turns off, background commands and their output are forgotten.**
- **Programs the agent installed disappear after an app update with a new
  Linux.** They survive a restart of Linux; after the update the agent asks for
  them again. Project homes stay.
- **The Browser add-on is downloaded from the internet** and takes about 750 MB.
  It can't be installed without internet.
- The longest wait for one command is 200 seconds. Longer work belongs in the background.
- The app recognizes a renamed or moved folder as missing within a minute
  and offers to attach it to the new folder. If you decline, the renamed
  folder becomes a new project with an empty home.
- Files in `~/tmp` disappear when Linux turns off, including full command output.

