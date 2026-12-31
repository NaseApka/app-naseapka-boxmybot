# What the app can and can't do

<a id="what-it-does"></a>

## What it does

- At first start it offers to choose the projects folder and shows in advance which
  subfolders will become projects. The folder can be changed later.
- The window lists projects and the agents that connected, with the time of the last
  connection.
- The agent works only in projects you allow. It asks for a project (or to create
  a new one) itself, and you allow or deny the request in the window. You see
  permissions in the window and can remove them at any time; after 7 days without work they expire by themselves.
- In an allowed project it lets the agent read, write, edit and search files.
- The **Stop work** button in the window or the icon menu immediately ends
  everything the agents are doing and turns off Linux. The agents then can't start anything until
  you press **Resume**.
- It runs the agent's commands in a separate Linux (Debian). It contains Python, uv (Python
  environment management), git, curl, ripgrep, jq, xmlstarlet, ImageMagick (converting,
  resizing and rotating images including HEIC, JPEG, PNG and WebP), exiftool and common
  Linux tools. The agent can install further programs from Debian.
- On request it starts a background command, such as a web server, and lets the agent read
  its output and stop it.
- It sets up git in the project so versions can be saved. Changes and versions are also shown
  in the project detail.
- It opens the project server's page in a browser without a window, takes
  a screenshot for computer or mobile and finds errors on the page. The browser
  (Chromium) is not part of the installation: it is the **Browser** add-on, which
  the app installs when the agent first needs it and you allow it.
- It backs up projects to private repositories on your GitHub, downloads them on
  another computer and also backs up the app settings.
- When a project folder disappears (you rename, move or delete it), it opens a warning within
  a minute. It offers a renamed folder right away: the data, the home
  in Linux and agent permissions move to it. You can choose another folder or
  confirm that you deleted the folder, and the app deletes the project data too.
- It shows how much space the Linux disk takes up on the computer and, in the project detail, the project's
  home. Space freed in Linux is returned to the computer at the latest when Linux turns off.
- In the project detail you can save a secret (password, service key). Project
  commands get it as an environment variable with the same name; in the output
  the agent sees, its value is replaced by `***`. The value is only in
  Windows Credential Manager, not in the app's files or the project folder.
- It works with files on the project's remote server (SFTP or FTPS with
  encryption): lists, downloads, uploads and syncs a folder. You set up the server
  in the project detail (the agent can suggest it without a password), choose what the agent
  may do, and confirm the server fingerprint. Syncing never deletes files that the app
  didn't upload to the server.
- In the project detail, after confirmation, it resets the environment (deletes the home in Linux)
  or deletes the project: the folder goes to the trash and the project data in the app is deleted.
- Project templates: you add a zip file and create a project from it in the window or at the agent's request. The project gets the content of the zip and git; a template with the same name replaces the one added before.
- The agent saves work in progress as changes, accepts them, returns to an earlier
  state and releases versions when you say so, all only on this computer.
- At first start it shows a welcome and a note about the license; no agent
  connects until you press **Continue**.
- The “Check that everything works” button (or `--test` from the command line)
  verifies Linux, files, commands, the web server, the internet, allowed
  and disallowed addresses, a regular browser and the agent connection. On an error it says what
  to do and offers text for AI without names, secrets or file contents.
- It keeps running as an icon next to the clock even when you close the window.

<a id="guarantees"></a>

## What you can rely on

- **Through the app, the agent can reach only projects you allow.** Without
  permission it learns only their names. A path outside the project folder ends with an error,
  even if it goes through a link to another folder.
- **Commands run separately.** Linux has no network card and sees only those
  computer files the app gives it: the folders of allowed projects the agent
  is currently working in.
  If separation can't be ensured, Linux doesn't start. The Browser add-on also
  runs only in Linux, in the project's network and under its own user, never
  directly on the computer.
- **Commands can reach only allowed addresses.** Without asking, only packages for
  Python and for Debian. You allow each further address, for one
  project: domain, protocol (for example `https` or `ssh`) and port. The agent can
  ask for it; only a person in the app window can allow it. Commands can't reach the local network
  or this computer, unless you enter an address on the local network
  yourself by its exact name.
- **The agent won't change files that programs on the computer use to run
  commands by themselves.** These are agent and editor settings and part of the git settings. It may
  read them. The overview is in the [MCP interface](mcp-interface.md).
- **The agent can't get secrets through the app,** but its commands receive them,
  so the agent could deliberately output them another way (for example into a file).
  Store only credentials with limited permissions that are easy to revoke.
- **The app doesn't write to Claude or Codex settings.**
- **Only programs you started on this computer under your account
  may connect.** Connecting from the internet, the local network or another account isn't possible.

<a id="not-working-yet"></a>

## What doesn't work yet

These parts are planned, but in this version they are **not working yet**:

- the Ubuntu version: it's ready but not yet tested on a real computer.

<a id="not-guaranteed"></a>

## What it doesn't do or guarantee

- **It doesn't watch the agent outside itself.** Claude and Codex can read files and run
  commands in their own way too. What they may do is set in the agent itself.
  The same applies to other extensions and MCP servers you add to the agent.
- **It doesn't watch what the agent writes in the project.** Inside the project it may change
  and delete files, and the app doesn't back them up. Back up important folders or use git.
- **It isn't responsible for files you run or open yourself.** A program made by
  the agent or downloaded elsewhere runs without protection once started in Windows.
- **It doesn't check that the agent's work is correct.** Always review the result.
- It doesn't work on Macs with an Intel processor, and that isn't planned.
- The packages for Windows, Mac and Linux aren't digitally signed; the system doesn't
  show a verified publisher for them.

<a id="responsibility"></a>

### Who is responsible for what

The app guards the boundaries described above if you use it according to the guide. You are
responsible for the consequences of your own decisions: for example when you let the agent work
outside the app, add other extensions to it, work with someone else's code or run what
the agent made.
