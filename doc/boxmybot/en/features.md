# Feature overview

Everything you'll find in BoxMyBot in one place: what each feature does, what it's for
and how to use it. Details are in the linked guides.

<a id="basics"></a>

## Basics: projects, agent and Linux

- **Projects folder.** At first start you choose one folder; the default
  is `BoxMyBot` in your home folder. Each of its subfolders is a **project**.
  The agent works only with the files of a project you allow. You can change the folder
  with the **Change** button in the main window and open it with **Open folder**.
- **Connecting an agent.** Claude or ChatGPT/Codex connects to the app through
  the MCP interface. The **Connect agent** button in the main window shows the steps
  ([Connecting Claude and Codex](connecting-agents.md)). The **Agents** list
  shows who connected and when they last did.
- **Allowing a project.** When the agent first wants to work with a project, a request
  with **Allow** and **Deny** buttons appears at the top of the window. Allowed
  projects are in the **Allowed projects** list; the **Remove** button takes
  the agent's access away. The agent can also create a project, always after you allow it.
- **Separate Linux.** The agent's commands run in a small Linux inside the app, not in
  your system. It starts by itself with the first command and turns off after a while
  of inactivity. The status is shown for each project; the **Turn off Linux** button turns it off
  right away. The window shows how much space the Linux disk takes up.
- **What the agent can do through the app:** read and edit project files, search
  in them, run commands and background programs, install programs in
  Linux, start a web server and take a screenshot of a page, save changes
  and versions, transfer files to remote servers. The full description is in [MCP
  interface](mcp-interface.md), and what the app doesn't guarantee in [What the app can and
  can't do](capabilities.md).

<a id="main-window"></a>

## Main window

- **Stop work** (red button at the top, also in the icon menu): immediately
  ends all commands, transfers and uploads to GitHub and turns off Linux. The agent
  then may do nothing until you press **Resume**; this applies even after restarting
  the app. The window lists what was interrupted. The “everything works” check can't be run
  while work is stopped.
- **Agent requests** at the top of the window: for a project, an internet address, turning on
  backup, and a remote server. You allow or
  deny each one. A request for an add-on (for example **Browser**) has the
  **Install** and **Decline** buttons and shows progress during installation; the app
  doesn't offer a declined add-on again, you can install it in Settings.
- **Errors with advice**: when something stops working (Linux unexpectedly stops or
  doesn't respond, the same error repeats), the window says so and offers a check.
- **Projects**: each one shows whether the agent is working or when it last did, the Linux
  status, running background commands and a warning about an unsent backup.
  Click the name to open the project detail. A missing folder is marked
  in red with **Choose another folder…** and **Delete data** buttons.
- **Project templates**: **Add template…** (or drag a zip into the window),
  **New project from template**, removing a template
  ([Project templates](project-templates.md)).
- **Check that everything works**: tests step by step Linux, files,
  a command, the web server, the internet, an allowed and a disallowed address, your
  browser and the connection to the agent. On an error it gives advice and offers to **Copy** text
  for AI. The same can be run with the `boxmybot --test` command. When the Browser
  add-on isn't installed, its check is skipped.
- **Linux mode** next to the size of the Linux disk: “Linux runs with fast
  virtualization.” or “Linux runs in the slow software mode.” In Windows the slow
  mode has a **Speed up** button: it turns on the Windows Hypervisor Platform
  feature (Windows asks for administrator rights). The speed-up takes effect after
  you restart Windows, which you plan yourself; the app doesn't restart the computer.
  If virtualization is turned off in the computer's BIOS/UEFI settings, the app says so.
- **GitHub backup**: connecting a GitHub account, downloading projects from GitHub
  (**Download projects from GitHub**) and disconnecting.
- **Settings** and **About** (version and what's new).

<a id="project-detail"></a>

## Project detail

- **Allowed addresses**: which internet addresses the project may reach besides
  the default list. You add or remove an address; **address sets** (e.g. GitHub
  or npm) are added with one click. After expanding **Details** you also see the protocol, port and the list of blocked connections, which can be allowed by checking them.
- **Changes and versions**: the agent works in named changes and saves states.
  **Accept**, **Postpone** or **Discard** a change, **Return to an earlier
  state**, **Create version**. A project without git shows a warning
  and a **Turn on git** button.
- **Backup**: turning project backup to a private GitHub repository on and off,
  the time of the last backup and files that aren't backed up.
- **Remote servers**: adding a server (SFTP or FTPS), confirming a server
  suggested by the agent, **Test connection**. Passwords stay on the computer;
  the agent can't see them.
- **Published addresses**: websites the agent started in Linux and published in
  your browser, with **Open** and **Turn off** buttons.
- **Secrets**: passwords and keys that the agent's commands get as environment
  variables. The agent can obtain them, so store only credentials with limited
  permissions.
- **Space in Linux**: how much the project home in Linux takes up.
- **Agent permissions**: who has access to the project, with a **Remove** button.
- **Text for project instructions**: optional text for Claude or Codex
  with a Copy button; the agent then knows by itself to work through BoxMyBot.
- **Close project**: ends the commands, the browser and the connection of
  the project with Linux and shows what ended and which changes stay unsaved
  or unpushed. The agent keeps its access to the project.
- **Reset environment** (deletes the project home in Linux; project files
  stay) and **Delete project**.
- **Browser of the project**: attaching a browser profile from Settings
  (**Attach** and **Detach**) and **Open browser**: the browser of the project
  in a tab of your usual browser. You can sign in to services there; the agent
  then works with that sign-in according to the mode of the profile.

<a id="settings"></a>

## Settings

- **Appearance** (light, dark, system). The window has a single mode; technical details are in the relevant section after expanding **Details**.
- **Start after login**: on since installation, so the agent can
  connect at any time.
- **Check for updates.** Automatic installation of a new version: **Not working
  yet**; install a new version with the command from the
  [guide](installation.md).
- **Add-ons**: the list of add-ons (so far **Browser**) with a description, state
  and the space an installed one takes, and the **Install** and **Uninstall**
  buttons.
- **Linux speed-up** (Windows only): the state of the Windows Hypervisor Platform
  feature and the **Speed up** button when it isn't on.
- **Memory for Linux**: at most half the computer's memory; takes effect the next time
  Linux starts.
- **Settings backup** and **Password backup**: settings, projects and passwords to
  GitHub ([Settings and password backup](settings-backup.md)).
- **Logs**: what the app did; **View content** and **Save to file**
  for support or your AI. They contain no passwords or file contents
  ([Installing and uninstalling](installation.md)).
- On Linux, **Uninstall BoxMyBot**.
- **Browser profiles**: profiles with saved sign-ins, their mode for the
  agent (**View only** or **Full control**), the project they are attached to
  and the state of the backup. Profiles are backed up only with the backup of
  passwords on; otherwise they are only on this computer.

<a id="tray"></a>

## Icon in the notification area

The app keeps running in the background even with the window closed. The icon shows the status (all fine,
something isn't working, work stopped, a request is waiting for you) and the number of connected
agents. Menu: **Open**, **Stop work** / **Resume**, **Turn off
Linux**, **Quit**. A new request, an error or a new version arrives as a
system notification.

<a id="first-start"></a>

## Welcome screen

At first start the app shows a welcome and a note about the license. Read the
license with the **Show license** button; with **Continue** you agree with it and
the app goes on with choosing the projects folder.
