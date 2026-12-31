# Installing and uninstalling

The app is installed with one command. It first checks whether the computer
meets the requirements, and only then downloads the app. Administrator rights aren't needed.
The commands work only after the app's first release.

<a id="install"></a>

## Installation by system

- [Windows](#install-windows)
- [Mac](#install-macos)
- [Linux](#install-linux)

When installation fails: [what to do](#install-failed).

<a id="install-failed"></a>

## When installation fails

The message at the end gives the step and code, for example “step download-package, code
download-failed”. Your current version of the app, if you have one, stays. Check
your internet connection and try the command again. If that doesn't help, write down the step and code,
add your system and send them to podpora@naseapka.cz.

<a id="install-windows"></a>

## Windows

<a id="windows-requirements"></a>

### What a Windows computer needs

| Requirement | How to check it |
|---|---|
| Windows 11, or Windows 10 build 17763 or newer | press Windows + R, type `winver` and confirm |
| Intel or AMD processor, not ARM | Settings → System → About, the **System type** line: it should say “x64” |
| at least 4 processor cores | Task Manager → Performance → CPU, the **Cores** line |
| at least 8 GB of memory | Settings → System → About, the **Installed RAM** line |

Administrator rights aren't needed.

<a id="windows-steps"></a>

### Steps in Windows

1. Open PowerShell: press the Windows key, type `powershell`
   and confirm.
2. Paste this command and confirm it:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

3. If the computer doesn't meet a requirement, the command lists it and asks
   whether to continue. On a weaker computer the app may not work correctly.
4. Windows may show a blue **Windows protected your PC** window,
   because the program isn't digitally signed. Click **More info**
   and then **Run anyway**.
5. The app opens by itself after installation. Next time you'll find it in the Start menu as
   **BoxMyBot**.

The file `boxmybot-0.3.2-x86_64-windows-setup.exe`
from the app release does the same installation.

<a id="first-start"></a>

### First start

1. The welcome screen greets you. Read the license with **Show license**; with
   **Continue** you agree with it.
2. Choose the projects folder:

   - The app offers the `BoxMyBot` folder in your user folder. Keep it, or
     choose another with the **Choose another folder** button.
   - Check the list of subfolders. The agent gets access to all of them, including the right
     to change and delete files. So don't choose a folder with private documents.
   - Confirm with the **Use this folder** button.

The folder must not be on a network drive, and you can't use the whole user folder,
because the app has its own settings there.

Closing the window doesn't quit the app. It keeps running as an icon next to the clock (sometimes hidden
under an arrow), and you quit it with **Quit** in the icon menu. After logging in to
Windows it starts by itself; you can turn that off in **Settings**.

<a id="antivirus"></a>

### When an antivirus blocks installation or starting

Don't turn off the antivirus. Allow only BoxMyBot in it. An agent can advise you
on the steps if you send it this text and fill in the name of your antivirus:

> I installed the BoxMyBot program by NašeApka into the folder
> `%LOCALAPPDATA%\Programs\boxmybot`. My antivirus (fill in the name)
> blocks it. Tell me step by step how to allow only this program in it.
> I don't want to turn the antivirus off.

<a id="windows-update"></a>

### New version in Windows

The app announces a new version in its window. Start the installation there, or again
with the install command. Don't uninstall the old version first. Commands
the agent was running are interrupted. Settings, projects and the project homes
in Linux stay. If the new version brings a new Linux, programs the agent installed
disappear and the agent asks for them again; the app reinstalls installed add-ons
by itself the first time Linux starts.

<a id="windows-uninstall"></a>

### Uninstalling in Windows

1. Open Windows Settings → Apps → Installed apps (in
   Windows 10 **Apps & features**), find BoxMyBot and choose
   **Uninstall**.
2. The uninstaller offers the option **Also delete my data and settings** and shows
   how much space they take. If unchecked, they stay for the next installation.
3. Remove the connection in the agent yourself, see
   [removing the connection](connecting-agents.md#disconnect). The last
   page of the uninstaller also shows the steps.

| What | Unchecked | Checked |
|---|---|---|
| program and start after login | deleted | deleted |
| saved passwords and activity logs | deleted | deleted |
| settings, Linux and project homes | stays | deleted |
| folder with your projects | stays | stays |
| connection set up in the agent | stays | stays |

<a id="logs"></a>

### Activity logs

The app keeps logs on the computer of what it did and what failed. It never sends them
anywhere by itself and deletes old ones. They contain times, names of programs run, remote
server addresses and domains. They contain no passwords, file contents or command output.

When you need help, open **Settings → Logs** in the app. The
**View content** button shows what's in the logs, and the **Save to
file** button saves them for support or your AI. Uninstalling always deletes the logs.

<a id="install-linux"></a>

## Linux

The app is verified and tested only on **Ubuntu 26.04 LTS** with an x86-64 processor.
It may work on other Linux distributions and versions, but we don't guarantee it.
If you want to run it on another system or help verify it, let
us know at podpora@naseapka.cz.

<a id="linux-requirements"></a>

### What a Linux computer needs

| Requirement | How to check it |
|---|---|
| Ubuntu 26.04 LTS (elsewhere only with a warning, see above) | the `cat /etc/os-release` command in the terminal |
| x86-64 processor | the `uname -m` command should print `x86_64` |
| at least 4 logical processors | the `nproc` command |
| at least 8 GB of memory | the `free -h` command, the **Mem** line, the **total** column |

Administrator rights aren't needed.

<a id="linux-steps"></a>

### Steps on Linux

1. Open a terminal (Ctrl + Alt + T).
2. Paste this command and confirm it:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

3. On a system other than Ubuntu 26.04 LTS, the command only warns that the app
   isn't verified there, and continues the installation.
4. The app is installed into `~/.local/lib/boxmybot/`, appears in the list of
   applications as **BoxMyBot** and starts.
   [First start](#first-start) is the same as in Windows.

<a id="linux-update-and-uninstall"></a>

### New version and uninstalling on Linux

Install a new version with the same command. You can uninstall with the
**Uninstall BoxMyBot** button in the app's Settings. It deletes the program, saved passwords,
activity logs, the entry in the list of applications and start after login. At the
end a small window confirms it's done and says what stayed; if something can't be
deleted, it lists what.

<a id="install-macos"></a>

## Mac

The Mac version is released starting with the first version with a `.dmg` package. Installation with the command
on a clean Mac hasn't been tested yet.

<a id="macos-requirements"></a>

### What a Mac needs

An Apple processor (M1 or newer), macOS 15 or newer, 8 GB of memory and 4 processor
cores. The processor, memory and system version are shown in the Apple menu in the top left
corner → **About This Mac**. On a Mac with an Intel processor or an older macOS, the system
won't start the app and shows its own message.

<a id="macos-steps"></a>

### Steps on a Mac

1. Open Terminal (Launchpad → Other → Terminal) and paste this command:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

2. The command checks the processor, macOS version, memory and virtualization availability, installs
   the app into `~/Applications` without an administrator password and starts it.
3. The app runs as an icon in the menu bar. Clicking the icon opens a menu;
   the **Open** item opens the window. At first start the app asks
   for permission to show notifications.
4. macOS won't start the app if it's run directly from the downloaded `.dmg` or from anywhere other than the
   Applications folder; the app shows a message asking you to install it
   with the command.
5. The app installs a new version by itself with a button in Settings, or you can just run
   the install command again. Data and connections stay.
6. Uninstall with the **Uninstall BoxMyBot** button in the app settings. Just
   moving it to the trash would leave data and saved logins on the computer.
