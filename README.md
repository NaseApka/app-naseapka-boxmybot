![BoxMyBot](assets/media/banner.png)

🇬🇧 **English** · [🇨🇿 Čeština](assets/cs/README.md) · [🇩🇪 Deutsch](assets/de/README.md) · [🇫🇷 Français](assets/fr/README.md) · [🇪🇸 Español](assets/es/README.md) · [🇵🇱 Polski](assets/pl/README.md) · [🇮🇹 Italiano](assets/it/README.md) · [🇵🇹 Português](assets/pt/README.md)

Installation: [Windows](#install-windows) · [Mac](#install-macos) · [Linux](#install-linux) | [Website](https://boxmybot.com/en/)

**A unified environment for people who want to work with AI but are not programmers
or administrators. Chatbots use it to run potentially dangerous operations
separately from your computer and data, and they can only get where you let them.**

✅ Works with OpenAI (ChatGPT/Codex) and Anthropic (Claude), in their desktop versions<br>
✅ Works on Windows, Mac and Linux<br>
✅ Works even under a regular user without administrator rights<br>
✅ Tries to apply software development best practices:<br>
&emsp;&ensp;• a separate environment for each project<br>
&emsp;&ensp;• versions in git<br>
&emsp;&ensp;• backups to GitHub<br>
&emsp;&ensp;• passwords in the system keychain<br>
✅ Has documented properties and limitations<br>
✅ Doesn't change its principles over time, and if it does, the change is clearly communicated<br>
✅ Has open source code, so you can verify for yourself how it works

**What is it good for?**

BoxMyBot came about when I wanted to teach website development and needed 15
different versions of the instructions for different operating systems and AI
vendors. Now it's enough to install a desktop
chatbot and start BoxMyBot. From then on, the whole course runs the same for
everyone, and I don't have to go from computer to computer finding out why
something works for one person and not for another.

For participants, the environment keeps working after the course ends. And when the
old computer gives out or they need to move to a new one, they can restore their
projects and settings on it fairly easily from the backup on GitHub.

**What is it not good for?**

❌ Isn't suited to advanced users, who have better sandboxing options<br>
❌ Isn't suited to a sandbox that needs more performance; another form of virtualization is better for that<br>
❌ Doesn't control what the chatbot does outside BoxMyBot<br>
❌ Doesn't protect against very sophisticated attacks<br>
❌ Doesn't protect the files in a project; the chatbot can overwrite or delete them<br>
❌ Doesn't protect you from the consequences of your own decisions

**What is planned?**

🔜 Working with video (editing, subtitles)<br>
🔜 Working with photos and graphics<br>
🔜 Working with Office documents (texts, spreadsheets, presentations)<br>
🔜 Connecting to an email inbox<br>
🔜 Integration with marketing tools (email marketing, social networks, website traffic)<br>
🔜 Scheduled tasks that run on their own<br>
🔜 Support for more chatbots (such as Google Gemini)<br>
🔜 Remote work: a web chatbot connected to BoxMyBot on your computer

---

- [Description](#description)
- [Architecture](#architecture)
    - [Windows](#architecture-windows)
    - [Mac](#architecture-macos)
    - [Linux](#architecture-linux)
- [Installation](#install)
    - [Windows](#install-windows)
    - [Mac](#install-macos)
    - [Linux](#install-linux)
    - [Verifying a package's origin](#verify-package)
    - [If your antivirus blocks the app](#antivirus)
    - [Uninstalling](#uninstall)
- [Development](#development)
    - [Build](#build)
    - [Running and checks](#run-and-check)
- [License](#license)

<a id="description"></a>

## Description

BoxMyBot lets you use AI safely for programming, data processing, and similar
work. The chatbot, which we call the agent from here on, gets only the folders you
choose and only the internet addresses you allow. It has to ask for anything more.
It runs commands in an isolated environment.

<a id="your-part"></a>

### What is expected of you

For BoxMyBot to help you and keep your data safe, it needs this from you:

- **Put copies in a project, not the only originals, and save versions
  regularly (git).** The app helps you save versions. A saved version can
  always be restored. What you create after the last saved version can be
  lost if the agent overwrites or deletes it. This only affects the folder
  you gave it access to; the rest of your computer is not touched.
- **Think about where you let the agent in.** The app gives it access only
  to what you choose, so choose carefully. If you are not sure, ask for
  advice.
- **Keep in mind that BoxMyBot only controls what the agent does through
  it.** What else it may do is set in the agent itself.

<a id="responsibility"></a>

### Who is responsible for what

When you use BoxMyBot as instructed, the app is designed to keep the agent from
crossing, on its own, the boundaries the app guards. You are responsible for the consequences of your own
decisions: for example, when you allow the agent more internet addresses, let it
work outside the app, add other extensions to it, work with someone else's code,
or run or open something the agent created.

BoxMyBot is an open project that we make available for free. We do what we can to
make it work reliably and safely, but we provide it without warranty. See the
[license](#license) for details.

<a id="architecture"></a>

## Architecture

<a id="security-layers"></a>

### Security is like an ogre… ahem, an onion

<img src="assets/media/security-layers.png" alt="Ogre with the word “Layers!”" width="224">

The established practice is to defend against attacks in layers: when one fails,
the next one can still stop the attack. BoxMyBot therefore follows these principles:

- **Keep things separate.** The agent's commands don't run directly on your
  computer but off to the side, in a virtual machine with Linux. Each project has
  its own user there.
- **What isn't allowed is forbidden.** The agent can only get into projects you
  allow, and commands can only reach allowed internet addresses. Only packages
  for Python and Debian are available without asking.
- **Grant only the necessary permissions.** The app doesn't need administrator
  rights. You can revoke the agent's access to a project at any time, and it
  expires on its own after 7 days without use.
- **Keep passwords out of the way.** They are in the system keychain; on a Mac,
  in a file encrypted with a key from the Keychain. They never touch the disk in
  readable form.
- **Know what happened.** The app records what the agent did and what it
  blocked. The records stay on your computer and contain neither passwords nor
  file contents.

<a id="architecture-windows"></a>

### Windows

![Isolation layers on Windows: a computer with my account containing the ChatGPT / Claude desktop app and my data. ChatGPT / Claude is connected to BoxMyBot via MCP. Inside BoxMyBot, a virtual machine (QEMU) with Linux (Debian) runs in Windows isolation (AppContainer). Linux provides Python, a shell, Git, ImageMagick, curl, jq, and standard Linux tools; the project user there has a project folder and runs commands that work with the project folder. The project folder reaches the project data inside my data through the BoxMyBot firewall, and commands reach the internet through the firewall. On request, Linux provides a browser add-on (Chromium). Next to the virtual machine, BoxMyBot provides Git (GitHub) and copying to servers (SFTP, FTPS).](assets/media/isolation-layers-windows.en.svg)

<a id="architecture-macos"></a>

### Mac

![Isolation layers on a Mac: a computer with my account containing the ChatGPT / Claude desktop app and my data. ChatGPT / Claude is connected to BoxMyBot via MCP. Inside BoxMyBot, a virtual machine (Virtualization.framework) runs Linux (Debian). Linux provides Python, a shell, Git, ImageMagick, curl, jq, and standard Linux tools; the project user there has a project folder and runs commands that work with the project folder. The project folder reaches the project data inside my data through the BoxMyBot firewall, and commands reach the internet through the firewall. On request, Linux provides a browser add-on (Chromium). Next to the virtual machine, BoxMyBot provides Git (GitHub) and copying to servers (SFTP, FTPS).](assets/media/isolation-layers-macos.en.svg)

<a id="architecture-linux"></a>

### Linux

![Isolation layers on Linux: a computer with my account containing the ChatGPT / Claude desktop app and my data. ChatGPT / Claude is connected to BoxMyBot via MCP. Inside BoxMyBot, a virtual machine (QEMU, KVM) with Linux (Debian) runs in Linux isolation (Landlock, seccomp). Linux provides Python, a shell, Git, ImageMagick, curl, jq, and standard Linux tools; the project user there has a project folder and runs commands that work with the project folder. The project folder reaches the project data inside my data through the BoxMyBot firewall, and commands reach the internet through the firewall. On request, Linux provides a browser add-on (Chromium). Next to the virtual machine, BoxMyBot provides Git (GitHub) and copying to servers (SFTP, FTPS).](assets/media/isolation-layers-linux.en.svg)

<a id="install"></a>

## Installation

You don't have to find out yourself whether your computer meets the
requirements. The installation command checks it before downloading the app.
If something doesn't meet them, it tells you what and asks whether to continue.
On an unsupported system or processor, you can't continue.

If the installation fails, it shows the step and the error code, for example
"step download-package, code download-failed".
Copy them and send them to podpora@naseapka.cz.

<a id="install-windows"></a>

### Installing on Windows

Open PowerShell and run:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

Requirements: Windows 10 (build 17763 or later) or 11 on x86-64,
Windows 11 on ARM; 8 GB of memory and 4 logical processors.

Installation does not require administrator rights, and you will find the app in the Start menu.

Neither the installer nor the program is digitally signed, so Windows may display the blue “Windows protected your PC” window. If it does, click **More info**, then **Run anyway**. If Smart App Control blocks the app, it can't make an exception for a single program. Don't turn it off; write to us at podpora@naseapka.cz.

**Windows 10** is supported only with Extended Security Updates (ESU)
enabled, and no later than October 12, 2027. [Microsoft](https://learn.microsoft.com/windows/whats-new/extended-security-updates)
explains how to enable ESU.

<a id="install-macos"></a>

### Installing on Mac

Open Terminal and run:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Requirements: a Mac with Apple silicon, macOS 15 or later; 8 GB of memory
and 4 logical processors. The app installs into `~/Applications` without an
administrator password.

If macOS blocks the app, open **System Settings → Privacy & Security**, find the message about this app near the bottom, and click **Open Anyway**. Your Mac may ask for an administrator password. If that doesn't help, write to us at podpora@naseapka.cz.

<a id="install-linux"></a>

### Installing on Linux

Open a terminal and run:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Requirements: Linux on x86-64; 8 GB of memory and 4 logical processors. We
test it on Ubuntu 26.04 LTS. It may also work on other distributions and
versions, but we don't guarantee it. If you want to run it on another system
or help us test it there, let us know. The app installs into `~/.local/lib/boxmybot/`
without administrator rights and appears in the application list.

<a id="verify-package"></a>

### Verifying a package's origin

For every package, GitHub publishes an attestation that it was built from the
app's public source code. You can verify a downloaded package with
[GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify <file> --repo NaseApka/app-naseapka-boxmybot
```

<a id="antivirus"></a>

### If your antivirus blocks the app

Don't turn your antivirus off. Allow only the BoxMyBot folder in it, and only
after verifying that the file really comes from us. An AI can guide you through
it if you send it this text. Fill in the details in parentheses:

> I installed the program BoxMyBot by the company NašeApka, version (fill in),
> into the folder (fill in). My antivirus (fill in its name) is blocking the file
> (fill in). The SHA-256 hashes of all files are in the release description at
> https://github.com/NaseApka/app-naseapka-boxmybot/releases. Tell me step by
> step how to first verify that the file on my disk has the same hash as in the
> release of my version. Only if it matches, tell me how to allow just the
> BoxMyBot folder in the antivirus and how to report a false positive to the
> antivirus vendor. I don't want to turn the antivirus off.

The folder is `%LOCALAPPDATA%\Programs\boxmybot` on Windows,
`~/Applications/boxmybot.app` on Mac, and `~/.local/lib/boxmybot/` on Linux.

<a id="uninstall"></a>

### Uninstalling

- **Windows:** go to Settings → Apps → Installed apps (**Apps & features** on
  Windows 10), find BoxMyBot and choose **Uninstall**.
- **Mac and Linux:** in the app's settings, click **Uninstall BoxMyBot**. On
  Mac, moving the app to the Trash isn't enough; your
  data and credentials would stay on the computer.

Saved credentials and secrets are always deleted. The app's settings and data are
deleted only if you tick that option when uninstalling. The folders with your
projects always stay.

Remove the connection to your agent yourself:

- **Anthropic (Claude):** in Claude's settings, open the extensions and remove BoxMyBot.
- **OpenAI (ChatGPT/Codex):** in the `config.toml` file (in `%USERPROFILE%\.codex\` on Windows,
  `~/.codex/` on Mac and Linux), delete the `mcp_servers` section that belongs to
  BoxMyBot.

<a id="development"></a>

## Development

The whole app is written with AI. People decide what it should do and check the result.

<a id="build"></a>

### Build

```sh
make dev          # dist/boxmybot-<version>-x86_64-linux/, fast build
make windows-dev  # dist/boxmybot-<version>-x86_64-windows/, fast build

# For a release, on GitHub in release.yml (not run locally):
make linux     # dist/boxmybot-<version>-x86_64-linux.tar.xz
make windows   # dist/boxmybot-<version>-x86_64-windows.zip
               # and the …-windows-setup.exe installer
```

The built binaries are in `dist/` at the repository root (ignored by git).
The version comes from `version` in `Cargo.toml`.

<a id="run-and-check"></a>

### Running and checks

```sh
cargo run
make check                    # text checks, formatting, clippy, tests
python3 scripts/check_docs.py
python3 scripts/check_reqvis.py
```

<a id="license"></a>

## License

The app is free software licensed under GNU GPL version 3 or later
(GPL-3.0-or-later). The full text is in `LICENSE`.
