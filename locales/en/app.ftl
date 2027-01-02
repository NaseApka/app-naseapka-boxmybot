# App texts (SPEC.md §Překlady). Keys are stable, only the wording changes.

language-name = English

# Window
close = Close

# Projects folder
root-title = Folder for your projects
root-intro = The agent will work only with this folder. Each subfolder in it is one project.
root-chosen = Selected folder:
root-becomes-projects = These subfolders will become projects and the agent will get access to them:
root-use = Use this folder
root-choose = Choose another folder
picker-opening = Opening…
root-default = Use default folder
root-change = Change
root-change-note = Project data from the current folder stays saved. It applies again when you switch back.
root-cancel = Back
root-retry = Try again
root-open = Open folder
root-open-failed = The folder can't be opened: { $reason }
root-label = Projects folder:
root-lost = The projects folder isn't available, so the agent can't work with projects now.
root-overlaps-app = This folder can't be used because it also contains BoxMyBot files and the agent could change their settings. Choose a separate folder just for projects.
root-network = A network folder can't be used because the trash and change tracking don't work in it. Choose a folder on this computer.
root-not-folder = This isn't a folder. Choose a folder on this computer.
root-unavailable = The folder isn't available ({ $reason }). Check that it exists and that you have access to it.

# Projects
projects = Projects
projects-empty = There are no projects yet. A project is a subfolder of this folder: create one on your computer or ask the agent to do it.
projects-duplicate = { $path }: the folder “{ $name }” is listed twice (differs only in letter case)

projects-not-full-path = { $path }: “{ $name }” must be replaced by the full path to the project folder
project-attach-changed = The folders have changed in the meantime. Choose the folder again.

# About
about = About
about-version = Version { $version }
about-author = Made by NašeApka
about-news = What's new
about-no-news = No changes yet
change-new = New
change-improvement = Improvement
change-change = Change
change-fix = Fix

# Settings
settings = Settings
settings-theme = Appearance:
theme-system = System
theme-light = Light
theme-dark = Dark
settings-language = Language:
language-system = System
settings-update-check = Check for updates
settings-repair = Repair the app…
settings-autostart = Start after login
settings-uninstall = Uninstall BoxMyBot

# Uninstall from the window (Linux and macOS)
uninstall-title = Uninstall { $app }
uninstall-text = The app will quit and be removed from the computer. Saved logins and secrets are always deleted.
uninstall-commands-run = Agent commands are running in the background (for example a web server). Uninstalling stops them.
uninstall-delete-data = Also delete settings and Linux, including everything projects saved in it ({ $size })
uninstall-kept = Project folders and GitHub backups stay.
uninstall-agents = Remove the connections in the agents yourself: in Claude the BoxMyBot extension, in Codex the [mcp_servers.boxmybot] section in config.toml.
uninstall-trash = Just moving the app to the trash doesn't delete data or logins.
uninstall-confirm = Uninstall
technical-detail = Technical detail
uninstall-left = BoxMyBot is uninstalled, but something stayed on the computer. Project folders are unchanged.
uninstall-left-passwords = Saved passwords and secrets couldn't be deleted because the system keyring isn't running or is locked. Delete them in the Passwords and Keys app; their names start with boxmybot/.
uninstall-left-passwords-macos = Saved passwords and secrets couldn't be deleted because the system keychain isn't available. Delete them in the Keychain Access app.
uninstall-left-other = Left behind: { $item }
uninstall-failed = Uninstall failed: { $reason }
uninstall-ok = OK
uninstall-done = { $app } is uninstalled.
uninstall-data-kept = Settings and data stayed. To delete them, install again and uninstall with the box checked.
# What else stayed after uninstalling, the app's own sentence; empty = nothing.
uninstall-done-note = Project folders are unchanged. Remove the connections in the agents: in Claude the BoxMyBot extension, in Codex the [mcp_servers.boxmybot] section in config.toml.
misplaced = BoxMyBot can't be started this way. Install it with the command from the guide on the app's page and start it from the Applications folder.
uninstall-not-installed = The app isn't installed in the usual place.

# Updates
update-available = Version { $version } is available
update-install = Update
update-download = Download
update-failed = Update failed: { $reason }
update-checksum-mismatch = checksum doesn't match (expected { $expected }, downloaded { $actual })
update-size-mismatch = size doesn't match (expected { $expected } B, downloaded { $actual } B)
update-bad-signature = the release signature doesn't match the NašeApka key
update-wrong-app = the release description belongs to another app ({ $app })
update-bad-package = the release description has an invalid package { $name }
update-not-supported = the app can't update itself on this system
update-installer-failed = the installer can't be started: { $reason }
update-repair-unavailable = this version can no longer be downloaded for this computer
repair-title = Repair { $app }?
repair-text = The app will download and install its version again. Settings and data stay.
repair-confirm = Repair
repair-failed = Repair failed: { $reason }
repair-needs-update = Only the newest version can be repaired. Update to version { $version }, which repairs the app too.
update-replace-failed = the new version can't be installed, the previous one stays: { $reason }

# Icon and running in the background
tray-open = Open
tray-quit = Quit

# Window menu on macOS
menu-about = About { $app }
menu-hide = Hide { $app }
menu-hide-others = Hide Others
menu-show-all = Show All
menu-close-window = Close Window
menu-quit = Quit { $app }
tray-error = { $app } – something isn't working
tray-stopped = { $app } – work stopped
tray-stop-work = Stop work
tray-resume = Resume
stop-work = Stop work
resume-work = Resume
work-stopped = Work is stopped. Agents can't do anything and Linux is off until you press Resume.
work-stopped-nothing = Nothing was running.
work-stopped-transfer = Interrupted transfer in project { $project }: { $command } (files transferred: { $files }, { $size }). The target may be incomplete.
work-stopped-push = Interrupted upload in project { $project }: { $command } (sent { $size }). The backup may be incomplete.
work-stopped-command = Interrupted in project { $project }: { $command } (ran { $time })
ran-seconds = { $count } s
ran-minutes = { $count } min
tray-attention = { $app } – a request is waiting for you
notice-still-running = The app keeps running in the notification area. Quit it from the icon menu.
notice-still-running-macos = The app keeps running in the menu bar. Quit it from the icon menu.
notice-still-running-linux = The app keeps running in the background. Quit it with the Quit button in the window or from the icon menu, if your desktop shows it.
window-quit = Quit
notice-window-failed = The window couldn't be opened.
notice-project-request = { $request }. Allow or deny it in the BoxMyBot window.
project-request-open = Agent { $client } asks for access to project { $project }
project-request-create = Agent { $client } asks to create project { $project }
project-request-create-template = Agent { $client } asks to create project { $project } from template { $template }
grants = Allowed projects
grants-empty = No agent has an allowed project yet. The agent asks for a project itself and you allow it here in the window.
grant-line = { $project } – { $client }{ $count ->
    [1] { "" }
   *[other] , { $count } permissions
}, allowed { $granted }, last used { $used }, expires in { $days ->
    [one] { $days } day
   *[other] { $days } days
}
grant-revoke = Remove
notice-domain-request = The agent in project { $project } asks for access to an internet address. Allow or deny it in the BoxMyBot window.
core-lost = The background app stopped running.
core-lost-advice = Click Start again; if it keeps happening, restart the computer.
core-restart = Start again
core-connection-failed = Connection to the background app failed: { $reason }
core-not-responding = The running app isn't responding: { $reason }
previous-version-still-running = The previous version of the app didn't quit within a minute. Quit it and start the app again.
core-still-running = The running app didn't quit in time.
core-pipe-failed = The window connection can't be opened: { $reason }
core-icon-failed = The app icon can't be shown: { $reason }
window-already-open = The app window is already open.
starting-title = BoxMyBot is starting…
starting-step-check-data = Checking the app data
starting-step-clean-up = Cleaning up after interrupted work
starting-step-services = Starting Linux and the agent connection
starting-antivirus = The first start after an update can take several minutes because the antivirus checks the new files. You don't need to do anything.
starting-slow = The start takes longer than usual. You do not need to do anything.
starting-failed-title = BoxMyBot couldn't start
starting-failed-text = The app isn't working now and the agent can't connect to it. Close the window and start BoxMyBot again.
starting-failed-detail = Technical detail
window-failed = The window couldn't be opened: { $reason }
autostart-read-failed = Start after login can't be checked: { $reason }
autostart-write-failed = Start after login can't be changed: { $reason }
notifications-cleanup-failed = The notification sender registration couldn't be deleted: { $reason }

# Command line
cli-unknown-argument = Unknown argument: { $argument }
cli-no-background = This app can't run in the background on this platform.
cli-confirm-only = --confirm belongs only to --quit
cli-cleanup-only = --delete-data belongs only with --uninstall and --uninstall-cleanup, --report only with --uninstall-cleanup

# Files
lock-failed = Lock { $path } can't be used: { $reason }
home-not-found = The user's home directory couldn't be found.
directory-failed = Directory { $path } couldn't be created: { $reason }
settings-invalid = The app settings are damaged, so the app didn't start. Fix the file { $path }, or delete it and choose the projects folder again. Details: { $reason }
settings-read-failed = Settings { $path } can't be read: { $reason }
settings-write-failed = Settings { $path } can't be saved: { $reason }
quit-confirm-title = Quit { $app }?

# Project secrets
secret-invalid-name = The name may contain only capital letters without accents, digits and underscores, and must not start with a digit.
secret-reserved-name = The app uses this name for environment settings. Choose another one.
secret-too-short = The value must have at least 4 characters; shorter ones can't be safely hidden in output.
secret-too-long = The value is too long. At most 2,560 bytes fit (an accented letter takes two).
secret-invalid-value = The value contains a character that isn't allowed.

# Local MCP server and connector
mcp-failed = The MCP server can't be started: { $reason }
mcp-tool-failed = The tool failed because of an error in the app.
mcp-stop-timeout = calls in progress didn't finish in time
connector-not-running = { $app } isn't running. Start it and try again.
connector-interrupted = The connection to { $app } was interrupted. The call may have gone through; check the result before trying again.
connector-unsupported = Connector { $connector } can't be used with this app version ({ $app }). Set up the connection again using the guide in the app window.
connector-session-lost = The new app version doesn't continue the original session. Restart the agent.

# Connected agents
agents = Agents
agents-empty = No agent has connected yet.
agent-seen = { $name }: last connected { $when }
ago-now = just now
ago-minutes = { $count } min ago
ago-hours = { $count } h ago
ago-days = { $count ->
    [1] 1 day ago
   *[other] { $count } days ago
}

# Agent connection guide
agent-setup-open = Connect agent
agent-setup-choice = Connect an agent
agent-setup-choice-text = Which agent do you want to connect? You can do both.
agent-setup-terminal = The guide is for the Claude Desktop app (chat and the Code tab) and for ChatGPT/Codex. It doesn't cover Claude Code in the terminal.
agent-setup-title = Connection: { $agent }
agent-setup-next = Continue
agent-setup-back = Back
agent-setup-skip = Skip
agent-setup-done = Done
agent-setup-step = { $number }. { $text }
agent-setup-author = NašeApka
agent-setup-extension = Lets the agent work with your projects through BoxMyBot: files, commands in a separate Linux and a browser.
agent-setup-claude-extension = Install the extension
agent-setup-claude-extension-text = The app saves the boxmybot.mcpb extension to Downloads and shows it to you. Don't open the file; install it in Claude using the steps below.
agent-setup-save-extension = Save extension
agent-setup-extension-saved = Saved: { $path }
agent-setup-install-settings = In Claude, click your name in the bottom left and choose Settings.
agent-setup-install-extensions = Choose Desktop app, then Extensions and Advanced settings.
agent-setup-install-file = Click Install extension, choose boxmybot.mcpb in Downloads and click Preview.
agent-setup-install-confirm = Click Install and confirm Install in the next window.
agent-setup-extension-not-shown = The extension is saved in { $path }, but it couldn't be shown in the folder. ({ $reason })
agent-setup-codex-copy = Copy the settings block
agent-setup-codex-copy-text = The block holds only the connection with BoxMyBot; your other options in the file stay as they are.
agent-setup-copy = Copy
agent-setup-copied = Copied
agent-setup-paste = Paste the text into the settings file
agent-setup-paste-text = Open the file (create it if it is missing), paste the block at its end and save. The app does not write to the file itself.
agent-setup-paste-notepad = If Notepad offers to create the file, choose Yes.
agent-setup-open-file = Open file
agent-setup-file-missing = The file { $path } doesn't exist yet. Start the agent first, or create the file in a text editor and paste the copied text into it.
agent-setup-restart = Restart the agent
agent-setup-restart-text = Quit { $agent } completely, also from the icon next to the clock, and start it again. Then ask it: “List my projects in BoxMyBot.”
agent-setup-waiting = Waiting for connection
agent-setup-late = { $agent } hasn't connected yet. Check that you went through all the steps, then quit the agent completely and start it again.
agent-setup-again = Try again
agent-setup-connected = Connected: { $agent }, last { $when }
agent-setup-other = { $agent } connected ({ $when }). The app doesn't know this agent.
agent-setup-know = Good to know
agent-setup-know-project = At the start of a chat the agent asks for a project. Allow or deny the request in the BoxMyBot window; you can remove the permission at any time.
agent-setup-know-tools = The agent may ask whether it can use BoxMyBot tools. Allow them.
agent-setup-know-outside = BoxMyBot watches only what the agent does through it. What else the agent may do is set in the agent itself.
agent-setup-know-liability = BoxMyBot isn't liable for the consequences of what you allow the agent yourself.
agent-setup-remove-claude = To remove the connection in Claude: Settings, Desktop app, Extensions, BoxMyBot, Uninstall.
agent-setup-remove-codex = To remove the connection, delete the [mcp_servers.boxmybot] section from the settings file.
instructions-title = Text for project instructions in Claude or ChatGPT (optional)
instructions-text = In this project, work through BoxMyBot, project { $project }.

request-title = The agent asks for access to an internet address
request-project = Project: { $project }
request-address = { $domain } · { $protocol } · port { $port }
request-reason = The agent's reason:
request-wildcard = The asterisk allows all addresses ending in .{ $base }, but not { $base } itself.
request-risk-data = The agent can send project data to an allowed address.
request-risk-ssh = Allowing file transfer over SSH also lets the agent run commands on that server, if the server allows it.
request-risk-tcp = For other TCP connections the app can't tell what is being transferred.
request-risk-uploads = Anyone can upload content to these addresses; the agent can download anything someone put there.
request-set = The address belongs to the set { $set }: { $hosts }
request-allow = Allow
request-deny = Deny
request-allow-set = Allow the whole set { $set }
detail-back = Back to projects
detail-file-invalid = The projects.yaml file has an error; its last valid version applies: { $reason }
detail-published = Published addresses
detail-published-none = The agent hasn't published any website yet.
detail-open-risk = The agent made this page; allowed addresses don't apply to it in your browser.
detail-open = Open
detail-unpublish = Turn off
detail-port-occupied = The fixed port { $port } is used by another program. The website is temporarily at another address.
detail-exceptions = Allowed addresses beyond the default list
detail-exceptions-none = No allowed addresses yet.
detail-from-agent = suggested by agent
detail-remove = Remove
detail-domain-hint = for example example.com
detail-add = Add
detail-domain-address = Enter only the domain: { $domain }
detail-domain-ip = A numeric address can't be allowed; enter a name, for example example.com.
detail-domain-invalid = Invalid domain. Enter a name like example.com or *.example.com.
detail-wildcard-protocol = The asterisk can be used only with the https and http protocols.
detail-port-invalid = The port must be a number from 1 to 65535; it's required for the tcp protocol.
detail-sets = Address sets
detail-set-newer = New version of the set. Added: { $added }. Removed: { $removed }.
detail-set-accept = Accept new version
detail-blocked = Blocked connections (check to allow)
detail-blocked-none = No blocked connections yet.
detail-blocked-allow = Allow
detail-default-list = Default list (applies to all projects)
detail-open-file = Open configuration file
reason-not-allowed = the domain isn't allowed
reason-protocol-not-allowed = the domain is allowed only for another protocol or port
reason-local-network = leads to the local network; it can be allowed only by entering the exact name
reason-this-computer = this computer's address is never available
reason-address-without-name = connection to an address without a name
detail-init-git = Turn on git
detail-no-git = This project's files aren't protected. What the agent overwrites or deletes can't be undone in BoxMyBot. Put copies in the project, not your only originals, and turn on version saving.
detail-secrets = Secrets
detail-secrets-warning = The agent can get these secrets because its commands receive them. Store only credentials with limited permissions that are easy to revoke.
detail-secrets-empty = The project has no secrets yet.
detail-secrets-hint = Project commands get each secret as an environment variable with the same name. After saving, the value is never shown again; it can only be replaced or deleted. Changes apply to newly started commands.
secret-name = Name
secret-value = Value
secret-save = Save secret
secret-replace = Replace
secret-delete = Delete
secrets-unavailable = The system password storage isn't available; secrets can't be saved or passed to commands.
secrets-unavailable-linux = The system password storage isn't available; secrets can't be saved or passed to commands. Unlock the keyring in the Passwords and Keys app, or log out and log in again. Then open this project again.
secrets-read-failed = Secrets couldn't be loaded from the password storage: { $reason }
detail-grants = Agent permissions
detail-grants-empty = No agent has this project allowed.
antivirus-blocked = Linux didn't start: the system blocked part of BoxMyBot ({ $component }). An antivirus most likely blocked it.
installation-incomplete = Linux didn't start: { $component } is missing from the BoxMyBot installation. The installation is incomplete; install BoxMyBot again.
antivirus-copy = Copy text for AI
antivirus-copied = The text is in the clipboard. Paste it into Claude or another AI assistant.
antivirus-unknown = the system reports none
antivirus-sha-unknown = couldn't be found; see the release description
antivirus-ai-text =
    Please help me with the BoxMyBot app by NašeApka. The system didn't start one of its components; an antivirus most likely blocked it.

    Component: { $component }
    What the system reports: { $reason }
    Antivirus: { $antivirus }
    App folder: { $folder }
    App version: { $version }
    Release on GitHub: { $release }
    Published SHA-256 hash of the file: { $sha }

    Explain step by step:
    1. How do I check that the file on disk has exactly this published SHA-256 hash (if the file is missing, how do I restore it by reinstalling).
    2. Only if the hash matches: how do I allow only the BoxMyBot app folder in my antivirus, nothing else.
    3. How do I report a false positive to the antivirus vendor.
    I don't want to turn off the antivirus, please don't turn it off, not even temporarily.
missing-title = Project folder not found
missing-text = The folder of project { $project } has disappeared. BoxMyBot deleted nothing and stopped the agents' work on the project.
missing-path = Original location: { $path }
missing-attach = Attach to “{ $folder }”
missing-attach-other = Choose another folder…
missing-no-free = There is no folder without its own data in the root folder.
missing-deleted = I deleted the folder – delete data
missing-still-gone = The folder still isn't at its original path. Put it back there or choose another option.
missing-will-return = I'll put the folder back
missing-cancel-hint = Cancel = decide later; the warning will show again.
missing-delete-confirm = Really delete the data of project { $project } permanently? The settings and permissions in BoxMyBot and the project's home and user in Linux will be deleted. The GitHub backup stays.
missing-delete-yes = Yes, delete data
missing-delete-back = Back
missing-row = { $project } – folder not found
missing-delete-data = Delete data
linux-disk-size = The Linux disk takes { $size } on the computer.
detail-home-size = Space in Linux: the project home takes up { $size } (checked { $when }).

# Diagnostics
diag-title = Check that everything works
diag-open = Check that everything works
diag-progress = Step { $step } of { $count }
diag-waiting = waiting
diag-again = Run again
diag-running = running…
diag-ok = OK
diag-done-ok = Everything works.
diag-done-ok-not-installed = Everything works. Add-ons that are not installed were not checked; the step says why.
diag-done-partial = Everything important works, { $count ->
    [one] 1 step couldn't be verified
   *[other] { $count } steps couldn't be verified
}. The reason is shown at the step; run the check again.
diag-done-failed = Some steps failed. Each one says what to do.
diag-copy-ai = Copy text for AI
diag-open-page = Open test page
diag-skipped = skipped because the step “{ $step }” failed
diag-step-linux = Linux
diag-step-files = Files
diag-step-command = Command
diag-step-web = Web server
diag-step-internet = Internet
diag-step-allowed = Allowed domain
diag-step-denied = Disallowed domain
diag-step-browser = Regular browser
diag-step-agent = Agent
diag-advice-linux = Linux in BoxMyBot didn't start. Restart the computer and run the check again; if it keeps happening, copy the text for AI.
diag-advice-files = Linux doesn't see the files correctly. Run the check again; if it keeps happening, copy the text for AI.
diag-advice-command = A command in Linux didn't return the expected result. Run the check again; if it keeps happening, copy the text for AI.
diag-advice-web = The web server in Linux can't be opened on this computer. Check that no other program blocks local addresses and run the check again.
diag-advice-built-in-browser = The web server works, but the BoxMyBot built-in browser didn't start or didn't show the page, so the agent won't see what pages look like. Use Copy text for AI and get advice.
diag-advice-internet = The computer isn't connected to the internet. Check Wi-Fi or the cable and run the check again.
diag-advice-allowed = The internet works, but the app blocked the connection from Linux. Copy the text for AI and send it to support.
diag-advice-denied = The app let through a connection to a disallowed address. Stop the agents' work and contact support.
diag-advice-browser = The test page didn't respond from the browser. Click Open test page and let it load.
diag-browser-waiting = Click Open test page; waiting for the browser.
diag-browser-not-clicked = not verified: nobody clicked Open test page or the page didn't respond within 30 s
diag-advice-agent = not connected yet – connect Claude or Codex to BoxMyBot and run the check again
diag-work-stopped = Work is stopped; you can run the check after pressing Resume.
diag-test-url = Open the test page in your browser (waiting 60 s): { $url }

# Remote servers
remote-empty = The project has no remote server. The agent can suggest one, or add it yourself.
remote-add = Add server
remote-edit = Edit
remote-delete = Delete
remote-test = Test connection
remote-testing = Testing connection…
remote-test-ok = The connection works.
remote-waiting = waiting for confirmation
remote-confirmed = confirmed
remote-no-secret = password or key missing
remote-name = Name
remote-protocol = Protocol
remote-host = Server
remote-port = Port
remote-user = User
remote-auth = Login
remote-auth-password = Password
remote-auth-key = Key
remote-password = Password
remote-password-keep = The password is saved; fill in only to change it.
remote-dir = Folder on the server
remote-permission = The agent may
remote-perm-read = only read
remote-perm-write = read, upload and delete
remote-write-warning = Write access means the agent can upload, overwrite and delete files on the server. Syncing a folder also deletes files on the server that are not in the project, no matter who created them.
remote-host-keys = Enter server fingerprints manually (SHA256:… or known_hosts lines)
remote-host-keys-later = BoxMyBot will show you the server fingerprint to confirm on the first connection.
remote-dir-hint = The agent can't get outside this folder.
remote-error-name = Fill in a name, at most 60 characters.
remote-error-host = Fill in the server address, e.g. ftp.example.cz, without a path or spaces.
remote-error-user = Fill in the user.
remote-error-dir = Enter the full path starting with a slash, e.g. /www, without “..”.
remote-error-host-keys = The fingerprints aren't in the right format. Each line should be SHA256:… or a known_hosts line.
remote-new-key = Create key
remote-public-key = Put the public key on the server (in ~/.ssh/authorized_keys):
remote-copy = Copy
remote-save = Save and confirm
remote-cancel = Cancel
remote-trust = Confirm fingerprint { $fingerprint }
remote-advice-unreachable = The server can't be reached. Check the address and port.
remote-advice-host-key = The server presented an unknown fingerprint. Verify it with the server provider and confirm it.
remote-advice-host-key-changed = The server fingerprint has changed! Check with the provider that the change is fine, and only then confirm it.
remote-advice-certificate = The server has no valid certificate for this address. The app doesn't transfer over unencrypted connections.
remote-advice-login = Login failed. Check the name and password; for a key, put the public key on the server.
remote-advice-missing-dir = The folder on the server doesn't exist. Check the path.
remote-advice-permission = Permission to the folder is missing. Check the rights with the provider.
remote-advice-other = The connection failed. The reason is shown below the advice.

# Templates
templates-title = Project templates
templates-empty = No template added yet. A template is a zip file from a course author or a colleague.
templates-add = Add template…
templates-drop-hint = You can also drag the template file into the window.
templates-remove = Remove
templates-new-project = New project from template
templates-new-name = Folder name
templates-choose = Choose a template
templates-create = Create project
templates-refused = The template can't be added. { $reason }
template-new-version-refused = The new version can't be uploaded: { $reason }
template-bad-zip = The file isn't a valid zip or is damaged. Download it again.
template-too-big = The template is larger than 50 MB.
template-outside = The template contains a file outside its folder ({ $name }). Such a template can't be added safely; ask the author to fix it.
template-link = The template contains a link to another file ({ $name }); links aren't allowed in templates.
template-file-too-big = The file { $name } in the template is larger than 100 MB.
template-unpacked-too-big = The template is larger than 1 GB when unpacked.
template-git = The template contains a .git folder, which doesn't belong in a template. Ask the author to fix it.
template-gone = Template { $template } is no longer added, so the project can't be created from it.
templates-protected = These files can run commands on the computer by themselves. Check only those you trust; the others won't be created in the project:
templates-add-confirm = Add template

# Deleting and resetting
delete-project = Delete project
delete-project-title = Delete project { $name }?
delete-project-text = The project folder will go to the system trash, where you can restore it (a restored folder is a new project).
    Permanently deleted: the home in Linux, secrets, allowed addresses and blocked connections, remote servers with passwords and keys, settings and ports.
    The GitHub repository stays.
delete-project-confirm = Delete project
delete-project-trash-failed = The folder can't be moved to the trash; nothing was deleted: { $reason }
delete-project-done = The project is deleted; the folder is in the trash.
delete-project-unpushed = The latest project changes aren't backed up to GitHub yet. After deleting, they'll remain only in the folder in the trash.
delete-project-maybe-unpushed = The latest project changes may not be backed up to GitHub yet. After deleting, they'll remain only in the folder in the trash.
reset-env = Reset environment
reset-env-title = Reset the environment of project { $name }?
reset-env-text = The project home in Linux will be deleted: the Python environment, the project's installed tools and temporary files. The project's running commands and published servers will stop. The project folder on the computer stays unchanged.
reset-env-confirm = Reset environment
reset-env-done = The project environment is reset; the agent will set it up again next time it works.
cancel = Cancel
diag-test-page = BoxMyBot: the test page works, you can close the window.

# Welcome screen
welcome-title = Welcome to BoxMyBot
welcome-text = BoxMyBot gives an AI agent access only to the folder with projects and runs its commands in a separate Linux. The agent can work on its own without reaching your other files or the rest of the computer.
welcome-license = By continuing you agree with the app license. The app is provided as is, without warranty.
welcome-license-show = Show license
welcome-license-title = License
welcome-license-failed = The license can't be shown because its file is missing from the installation or can't be read. The app isn't complete without it. Install BoxMyBot again.
welcome-continue = Continue
# Project work status
activity-idle = The agent isn't working
activity-working = { $client } is working
activity-last = { $client } last { $ago }
activity-linux-running = Linux is running
activity-linux-starting = Linux is starting
activity-linux-unused = Linux is running, this project isn't using it yet
activity-linux-work-stopped = Linux is off, work is stopped
activity-linux-stopped = Linux is off, it will start with the agent's next request
activity-background = Background commands: { $count }
activity-connected = Connected agents: { $count }

# Linux in the window
tray-stop-linux = Turn off Linux
settings-memory = Memory for Linux
settings-memory-mb = { $mb } MB
settings-memory-hint = More memory helps demanding commands. Takes effect the next time Linux starts. At most half the computer's memory is offered.
linux-title = Linux
linux-stop = Turn off Linux
linux-stop-title = Turn off Linux?
linux-stop-text = Agent commands are running in the background (for example a web server). Turning off Linux stops them and published addresses stop working. The agent's next request starts Linux again.
linux-stop-confirm = Turn off Linux
quit-title = Quit BoxMyBot?
quit-text = Agent commands are running in the background (for example a web server). Quitting BoxMyBot stops them and published addresses stop working.
quit-confirm = Quit
secret-saving = Saving…
secret-save-failed = The secret { $name } couldn't be saved or deleted. { $reason } Error code: { $code }
secret-deleting = Deleting…
secret-delete-title = Delete secret?
secret-delete-text = Delete secret { $name }? The value can't be restored; the app has no other copy.

## GitHub backup (features/github/backup.md)
github-open = GitHub backup
github-title = GitHub backup
github-intro = You can back up projects to private GitHub repositories, including all saved states and versions. First connect your GitHub account. You'll log in in the browser; BoxMyBot never sees your GitHub password.
github-no-account = Don't have a GitHub account yet?
github-signup = Create a free account
github-connect = Connect GitHub
github-starting = Preparing login…
github-code-intro = On the GitHub page, enter this code and confirm access for BoxMyBot:
github-copy-open = Copy code and open GitHub
github-copied = The code is in the clipboard; paste it on the page.
github-waiting = Waiting for confirmation on GitHub…
github-denied = Access wasn't allowed on GitHub. You can try again.
github-expired = The code expired before you confirmed access. Try again.
github-try-again = Try again
github-connected = Connected GitHub account: { $login }
github-connected-hint = Turn on backup in the project detail.
github-disconnect = Disconnect GitHub
github-disconnect-confirm = After disconnecting, projects stop being sent to GitHub. Neither projects nor GitHub repositories will be deleted.
github-back = Back
github-disconnected = GitHub is disconnected. You can also revoke access directly on GitHub:
github-revoke = Open app permissions on GitHub

# Project backup to GitHub (github/R3, github/R5, github/R9, github/R10)
backup-title = GitHub backup
backup-last = Last backup: { $when }
backup-never = Backup is on; nothing has been sent yet.
backup-repository = Repository: { $repository }
backup-turn-on = Turn on backup
backup-turn-off = Turn off backup
backup-off = Backup is off. The agent won't turn it back on by itself. Repository: { $repository }
backup-connect-first = You can turn on backup once you connect GitHub in the GitHub backup window.
backup-not-connected = GitHub isn't connected; changes aren't being sent. Connect it in the GitHub backup window.
backup-unpushed = The latest changes may not be backed up yet. Ask the agent to save and send them.
backup-copy-message = Copy message for the agent
backup-agent-message = In the project “{ $name }”, please save the current state and send it to the GitHub backup.
backup-confirm-title = Turn on backup of project { $name }?
backup-confirm-text = The project already has its own git. The whole history so far will be sent to GitHub, including files already deleted from the project. Existing remotes and branches won't change.
backup-reading = Checking the project's repositories on GitHub…
backup-where = Where to back up:
backup-new-repository = To a new private repository
backup-new-only = The backup will go to a new private repository.
backup-failed = Backup couldn't be turned on or off: { $reason }
backup-request-title = The agent asks for a project backup
backup-request-text = The agent wants to turn on backup of project { $project } to GitHub. The project has its own git, so you decide.
backup-request-open = Open and decide
notice-backup-request = The agent asks for a backup of project { $project } to GitHub.
withheld-intro = The app didn't write these files from GitHub to the folder. Programs on the computer can run commands by themselves based on them. Add them only if you understand them.
withheld-show = Show
withheld-title = File { $path } from GitHub
withheld-warning = Programs on the computer (editor, agent) can run commands by themselves based on this file. Add it only if you understand and agree with its content.
withheld-add = Add file to project
withheld-read-failed = The file couldn't be loaded: { $reason }
withheld-binary = Binary file, { $size } bytes. The content can't be shown.
withheld-failed = The file couldn't be added: { $reason }
download-open = Download projects from GitHub
download-title = Download projects from GitHub
download-intro = Choose repositories. Each one is downloaded into a new folder in the projects root folder, with full history and backup turned on. Existing folders don't change.
download-reading = Loading repositories from GitHub…
download-read-failed = Repositories couldn't be loaded: { $reason }
download-search = Search:
download-none = The account has no repositories.
download-start = Download selected ({ $count })
download-progress = Downloading projects
download-waiting = { $repository }: waiting
download-running = { $repository }: downloading…
download-done = { $repository }: downloaded
download-exists = { $repository }: skipped, a folder with this name already exists
download-failed = { $repository }: failed ({ $reason })
github-token-missing = GitHub isn't connected. Connect it again in the GitHub backup window.
backup-missing = The project doesn't have backup turned on.

# Settings backup (backup/R1, backup/R6, backup/R7)
settings-backup-title = Settings backup
settings-backup-connect = You can turn on settings backup once you connect GitHub in the GitHub backup window.
settings-backup-working = Working with GitHub…
settings-backup-off = Settings backup is off.
settings-backup-what = The app creates a private repository on your GitHub and saves the project list, network exceptions and remote servers there. Passwords and secrets are backed up only encrypted with a recovery code, once you create one.
settings-backup-turn-on = Turn on backup
settings-backup-not-now = Not now
settings-backup-on = Settings backup is on.
settings-backup-failed = The settings backup couldn't be updated. The app will try again by itself.
settings-backup-unreachable = GitHub can't be reached. Check the internet connection and try again.
settings-backup-action-failed = The action couldn't be finished. Try again.
settings-backup-gone = The backup repository on GitHub is missing. The app won't recreate it without you; turn backup off and on again.
settings-backup-retry = Try again
settings-backup-turn-off = Turn off settings backup
settings-backup-off-text = Backup will be turned off. The repository on GitHub stays with its history; you can delete it on GitHub in its settings (Settings → Danger zone).
# Restore from backup (backup/R5)
settings-backup-offer = You connected GitHub. Back up settings?
settings-backup-consent = I agree to back up settings
restore-title = Restore from backup
restore-start = Restore from backup
restore-done = Restore from backup is complete.
restore-templates = Restored templates: { $count }
restore-downloads = Projects with backup are downloading: { $count }. You can see the progress above.
restore-missing = These projects have no backup and their folder isn't on the computer, so they weren't restored:
restore-without-code = Passwords and secrets weren't restored without the recovery code. Enter them again in the project detail:
restore-secret = { $name } (project { $project })
restore-offers-hint = Allowed addresses and remote servers from the backup apply once you confirm them in the project detail.
restore-close = Done
restore-offer-title = Permissions from backup
restore-offer-text = The backup contains allowed addresses and remote servers of this project. They apply once you confirm them.
restore-offer-domains = Allowed addresses
restore-offer-set = set { $set }
restore-offer-servers = Remote servers
restore-offer-all = Confirm all at once
restore-offer-picked = Confirm selected

# Changes and versions in the detail (github/R14, github/R15, github/R16)
changes-title = Changes and versions
changes-no-git = Changes and versions are saved only for a project with git.
changes-init-git = Turn on versions
changes-unknown = The change status will show once Linux is running. Linux isn't started just to show it.
changes-stale = Last known state ({ $when }); Linux isn't running now.
changes-error = The operation failed: { $reason }
changes-unusual = Git is in an unusual state: { $reason }
changes-current = Change in progress
changes-current-line = { $name } · started { $date } · saved states: { $states }
changes-none = No change is in progress.
changes-accept = Accept
changes-postpone = Postpone
changes-discard = Discard
changes-conflict = The change can't be accepted because of a conflict. The main branch didn't change. The conflict is in the files:
changes-conflict-message = In the project “{ $name }”, the change “{ $change }” can't be accepted because of a conflict. Please resolve the conflict, save the state and accept the change again.
changes-postponed = Postponed changes
changes-postponed-line = { $name } · postponed, started { $date }
changes-resume = Resume
changes-versions = Versions
changes-no-versions = No version yet.
changes-version-line = Version { $number } · { $date }
changes-unversioned = The main branch has accepted changes without a version.
changes-create-version = Create version
changes-files = Project files
changes-restore = Return to an earlier state
changes-restore-hint = Returns the files to a saved state of a change in progress, to an accepted change or to a version. The current state is saved first, so nothing is lost.
changes-kind-saved = saved state
changes-kind-accepted = accepted change
changes-kind-version = version
changes-discard-title = Discard the change?
changes-discard-text = The change disappears from the list. Its saved states stay in the git history, so they can be found.
changes-restore-title = Return the files to an earlier state?
changes-restore-text = The current state is saved first. Files in .gitignore and protected files won't change.
changes-confirm = Continue
backup-unpushed-sure = The latest changes aren't backed up yet. Ask the agent to save and send them.

# Recovery code (backup/R3, backup/R4, backup/R5)
code-page-title = BoxMyBot – backup recovery code
code-page-why = With this code you restore backed-up passwords and secrets on a new computer. Without the code they can't be restored; NašeApka doesn't know it and can't send it again.
code-page-how-title = How to restore
code-page-how = On the new computer, install BoxMyBot, connect GitHub in the GitHub backup window and choose Restore from backup. When the app asks for the code, type it, paste it, or load a picture of this QR code.
code-page-keep = Keep the code somewhere other than this computer, for example printed at home. Anyone who gets the code and access to your GitHub can read the backed-up passwords.
code-mail-body = BoxMyBot backup recovery code: { $code }
    With this code you restore backed-up passwords on a new computer: in BoxMyBot, connect GitHub, choose Restore from backup and enter the code. Without the code, passwords can't be restored.
restore-code = Enter the recovery code (type it, paste it from the e-mail, or load a picture of the QR code):
restore-code-picture = Load QR picture
restore-code-picture-failed = No recovery code was found in the picture. Try a sharper photo or type the code.
restore-without-code-button = Continue without code
restore-secrets-done = Restored passwords and secrets: { $count }
code-typo-group = There's a typo in the code, most likely in group { $group }.
code-bad-character = The character “{ $character }” can't be in a recovery code.
code-typo = The code has a different length or several typos. Please check all of it.
code-not-this = The code is typed correctly but doesn't belong to this backup. Do you have a newer code?
code-none = The backup doesn't have a recovery code yet.

# Password backup (backup/R2, backup/R3, backup/R4)
passwords-title = Password backup
passwords-off = Passwords and secrets aren't backed up yet. Turn on password backup with a recovery code.
passwords-warning = Anyone who gets the recovery code and access to your GitHub can read the backed-up passwords. We recommend turning on two-factor authentication on GitHub and for your e-mail.
passwords-create = Create recovery code
passwords-existing = The backup already has a recovery code from another computer. Enter it; no new one is created:
passwords-code-intro = Recovery code for restoring passwords. Keep it safe; you can use both ways:
passwords-print = Print page
passwords-mail = Open in e-mail
passwords-copy = Copy message text
passwords-save = Save page with code as file
passwords-no-sending = The app doesn't send e-mails itself. Send the message from your e-mail program.
passwords-saved = The page with the code is saved: { $path }
passwords-type-back = Enter the code from the e-mail or paper:
passwords-confirm = Confirm
passwords-wrong = The code doesn't match. Check whether you mistyped a character. Password backup isn't on yet.
passwords-on = Passwords and secrets are backed up encrypted with the recovery code.
passwords-replace = Replace lost code
passwords-leak = Code leaked
passwords-code-new = The code matches. Password backup is on with the new code; the old code won't open new backups.
passwords-code-first = The code matches. Password backup is on.
passwords-leaked = Older backups stay in the repository history. So change these passwords:
vault-keyring = The system keyring is locked, isn't running, or has no default keyring, so passwords can't be saved or read. Unlock it in the Passwords and Keys app, or create a new keyring there and set it as the default; then try again.
vault-unreadable = Saved passwords and secrets can't be read (the key in Keychain is missing or the file is damaged). You can delete them in Settings and enter them again.
vault-delete = Delete saved passwords and secrets
linux-slow = Linux runs in a slower software mode because the app has no access to processor virtualization (/dev/kvm). Agent commands work the same, they just take longer.
linux-slow-understood = Got it

# Activity logs
logs-title = Logs
logs-text = Logs stay on this computer. They are never sent anywhere automatically and old ones are deleted automatically.
logs-preview = View content
logs-preview-title = Log content
logs-contains = Logs don't contain passwords, file contents or command output. They contain times, names of programs run, remote server addresses and domains.
logs-save = Save to file
logs-saved = The file is saved. You can give it to support or your AI.
logs-disk-full = There isn't enough space on the disk. Free up space and try again.
logs-save-failed = The file can't be saved. Choose another location and try again. ({ $reason })
logs-read-failed = The logs can't be read. Try again. ({ $reason })
logs-file-type = BoxMyBot logs (*.jsonl)
logs-try-again = Try again

# Broken parts of the app
problem-core-crashed = BoxMyBot unexpectedly stopped last time. The agent's ongoing commands were interrupted; it is running again now. If it keeps happening, run diagnostics.
problem-window-crashed = The BoxMyBot window unexpectedly closed. The agent may have kept working. If it keeps happening, run diagnostics.
problem-linux-crashed = Linux unexpectedly stopped and the agent's commands were interrupted. It will start again with the agent's next request. If it keeps happening, run diagnostics.
problem-linux-not-responding = Linux hasn't responded for two minutes; the agent's commands are probably stuck. Wait a while, or turn Linux off; it will start again with the agent's next request.
problem-browser-crashed = The built-in browser unexpectedly stopped, so the agent didn't get a screenshot of the page. It can try again. If it keeps happening, run diagnostics.
problem-browser-out-of-memory = Linux ended the built-in browser for lack of memory. The browser needs at least 1024 MB of memory for Linux; raise it in Settings (Linux restarts).
problem-open-settings = Open Settings
problem-repeated = The same error keeps repeating in BoxMyBot and some part probably doesn't work. Diagnostics will show what to do.
repaired-system-disk = The system part of Linux was damaged, so I made it again. Your projects and homes stayed unchanged. Add-ons are being installed again; packages the agent asked for, the agent will ask for again.
repaired-system-swap = Replacing the system part of Linux was interrupted. I made it again; your projects and homes stayed unchanged and add-ons are being installed again.
repaired-addon-install = Installing an add-on was interrupted. I undid the unfinished changes; you can install the add-on again.
repaired-addon-uninstall = Uninstalling an add-on was interrupted. I undid the unfinished changes; the add-on stays installed.
repaired-install-package = Installing a package for the agent was interrupted. I undid the unfinished changes; the agent can ask for the package again.
repaired-app-install = Installing BoxMyBot was interrupted. The program stayed in a complete version and keeps running.
problem-system-repair-failed = The system part of Linux is damaged and making it again did not help. Run the diagnostics and try Repair.
problem-diagnostics = Run diagnostics

# Add-ons (features/app/addons.md)
addon-browser-name = Browser
addon-browser-description = Chromium in Linux, in which the agent takes a screenshot of a project page and finds its errors. Takes about 750 MB.
addon-request = Agent { $client } in project { $project } needs the { $addon } add-on
notice-addon-request = { $request }. Install or decline it in the BoxMyBot window.
addon-install = Install
addon-deny = Decline
addon-uninstall = Uninstall
addon-retry = Try again
addon-install-again = Install again
addon-interrupted-turned-off = The installation was interrupted by turning off Linux.
addon-interrupted-restarted = The installation was interrupted by a restart of Linux.
addon-interrupted-stopped-work = The installation was interrupted by stopping work.
addon-interrupted-app-ended = The installation was interrupted by quitting the app.
addon-interrupted-crashed = The installation was interrupted by Linux ending unexpectedly.
addon-stop-interrupts = The add-on { $addon } is being installed. Turning off interrupts it and the add-on stays not installed.
addon-installing-wait = Working on it. Please wait a moment; the agent waits until the add-on is ready.
addon-done = Done
addon-stopped = Work is stopped; add-ons can be changed after Resume.
addon-state-not-installed = not installed
addon-state-installing = installing
addon-state-uninstalling = uninstalling
addon-state-installed = installed
addon-state-installed-size = installed, takes up { $size }
addon-state-failed = failed
addon-state-waiting = waiting for the installation of { $addon } to finish
addon-uninstall-failed = Uninstalling failed: { $reason }
addon-uninstall-failed-disk-full = There is not enough space on the disk.
addon-uninstall-failed-other = The package system refused the uninstallation.
addon-failed-no-internet = The installation failed: the computer is not connected to the internet. Try again once it is online.
addon-failed-repository-error = The installation failed: the Debian repository did not provide the packages. Try again later.
addon-failed-disk-full = The installation failed: there is not enough free space on the disk. Free some space and try again.
addon-failed-check-failed = The add-on was installed but did not work, so it was removed again. Try again.
settings-addons = Add-ons
diag-browser-not-installed = skipped – the Browser add-on is not installed; install it in Settings only if you need it
diag-addon-installing = The { $addon } add-on is being installed right now; run the check again when it is done.

# Speed of Linux in Windows (features/sandbox/linux.md)
acceleration-fast = Linux runs with fast virtualization.
acceleration-slow = Linux runs in the slow software mode.
acceleration-slow-off = Linux will run in the slow software mode.
acceleration-fast-off = Linux will run with fast virtualization.
acceleration-enable = Speed up
acceleration-offer = Linux can run much faster with the Windows Hypervisor Platform feature. Windows asks for administrator rights, and after turning it on the computer needs a restart, which you schedule yourself.
acceleration-enabling = Turning on the speed-up; confirm the Windows question about administrator rights.
acceleration-restart = The speed-up starts after Windows restarts. Until then Linux runs in the slow mode.
acceleration-firmware-off = Virtualization is turned off in the BIOS/UEFI settings of the computer. Turn it on there; without it Linux runs slower.
acceleration-failed = The speed-up could not be turned on ({ $reason }). Linux keeps running in the slow mode.
acceleration-refused = Windows did not get the administrator's consent, the speed-up was not turned on. Linux will run in the slow mode; you can turn it on later in Settings.
acceleration-unusable = Windows Hypervisor Platform is turned on, but Linux could not use it because it did not start with it. Linux therefore runs in the slow mode.
acceleration-on = Windows Hypervisor Platform is turned on.
settings-acceleration = Linux speed-up
acceleration-turn-on = Turn on
acceleration-not-now = Not now
acceleration-later = You can also turn it on later in Settings.
details = Details
template-empty = The template is empty, it contains no file.
templates-content = Content of the template: { $files } files, { $size } in total. This is how it appears in a new project:
templates-more = … and { $count } more items
agent-setup-codex-done = Already set up.
agent-setup-codex-show = Show settings
agent-setup-codex-differs = The file { $path } has a connection with BoxMyBot, but it differs in: { $keys }. Replace this table with the corrected block below.
agent-setup-codex-current = Now in the file:
agent-setup-codex-invalid = The file { $path } is not valid settings; the error is on line { $line }. Fix it, then paste the block into it.
agent-setup-codex-unreadable = The file { $path } cannot be read ({ $reason }). Once it can be opened, paste the block into it.
agent-setup-paste-replace = Open the file, replace the table [mcp_servers.boxmybot] with the copied block and save. The app does not write to the file itself.
detail-home-size-none = Space in Linux: the size of the project home is not measured yet.
remote-row = Remote servers ({ $count })
remote-row-waiting = The agent proposed a server; it waits for your confirmation
remote-request = The agent proposed the remote server { $server } in the project { $project }; it waits for your confirmation.
remote-request-show = Show

# Záloha nastavení ve vrstvách (backup/R7)
settings-backup-backed-up = Backed up { $when }.
settings-backup-pending = Waiting to be sent.
settings-backup-code-changed = A new recovery code was created on another computer. Passwords and browser profiles from this computer aren't backed up until you enter the new code below. Other settings keep synchronizing.
settings-backup-computers = Computers backing up into the backup:
settings-backup-computer = { $name }, last { $when }
settings-backup-this-computer = (this computer)
backup-notice = The item { $item } was changed on the computer { $computer }. Your value { $value } was overwritten.
backup-notice-secret = The item { $item } was changed on the computer { $computer }. Your value was overwritten.
backup-notice-ok = Got it
backup-item-update-check = Check for new versions
backup-item-theme = Appearance
backup-item-language = Language
backup-item-vm-memory-mb = Memory for Linux
backup-item-template = template { $name }
backup-item-profile = browser profile { $name }
backup-item-secret = secret { $name } (project { $project })
backup-item-password = server password { $name } (project { $project })
backup-item-domain = allowed address { $name } (project { $project })
backup-item-set = address set { $name } (project { $project })
backup-item-server = remote server { $name } (project { $project })
backup-value-deleted = (deleted)
backup-value-default = (default)
backup-value-present = (set)
passwords-leaked-profiles = These browser profiles were in the backup. Sign out of services in them (in the profile's browser, or end all sessions on the service):
restore-found = There is a settings backup on GitHub. This computer takes the shared app settings from it.
restore-projects = Choose the projects to download to this computer:
restore-projects-later = Projects you don't choose stay in the backup; download them later with Download project from backup in the list of projects.
restore-project-backup = { $name } (backup on GitHub { $repository })
restore-project-no-backup = { $name } (no backup on GitHub, only an existing folder of the same name is connected)
later-download = Download project from backup
later-none = All projects from the backup are already on this computer.
later-start = Download selected

# Closing a project (projects/R19)
close-project = Close project
close-project-running = Closing the project…
close-project-done = The project is closed. The agent keeps its access and uses the project again with its next request.
close-project-done-no-agent = The project is closed. No agent has a permission for it now.
close-project-no-commands = No command was running.
close-project-commands = Ended commands ({ $count }): { $list }
close-project-published = Published servers on ports { $ports } ended.
close-project-browser = The browser of the project closed.
close-project-profile-saved = Browser profile “{ $name }” is saved to the backup and detached.
close-project-profile-detached = Browser profile “{ $name }” is detached; it was not saved to the backup.
close-project-git = Unsaved files: { $unsaved }, states not pushed to GitHub: { $unpushed }.
close-project-git-no-backup = Unsaved files: { $unsaved }. Backup to GitHub is not turned on.
close-project-no-git = The project has no git.
close-project-git-unknown = The state of git could not be found out.
close-project-not-saved = BoxMyBot does not save or push these changes.
close-project-failed = The project could not be closed: { $reason }

## Browser profiles (browser/R10–R13)
profiles-title = Browser profiles
profiles-empty = No profile yet. A profile keeps sign-ins to services for the browser of a project.
profiles-col-name = Profile
profiles-col-mode = Mode for the agent
profiles-col-project = Attached to project
profiles-col-backup = Backup
profiles-not-attached = not attached
profiles-local-only = Profiles are only on this computer. If the computer is lost, the sign-ins in them will not be restored.
profiles-backup-link = Backup management on GitHub
profiles-selected = Selected profile: { $name }
profiles-new = New profile
profiles-rename = Rename
profiles-rename-save = Save name
profiles-delete = Delete
profiles-name = Profile name
profiles-create = Create
profile-mode = Mode for the agent
profile-mode-view-only = View only
profile-mode-full-control = Full control
profile-mode-view-only-text = View only: the agent may open addresses and take screenshots. A page itself may send something as soon as it loads.
profile-mode-full-control-text = Full control: the agent may also click and fill in forms.
profile-backup-local-only = only here
profile-backup-done = backed up
profile-backup-done-at = backed up { $when }
profile-backup-pending = waiting to be sent
profile-backup-too-large = too large for the backup ({ $size })
profile-restored-notice = The profile { $name } was restored from the backup. Services may have invalidated the sign-ins in the meantime. If so, sign in again in the profile.
profile-name-length = The profile name must have 1 to { $max } characters.
profile-name-taken = A profile named { $name } already exists.
profile-delete-attached = The profile { $name } cannot be deleted, it is attached to the project { $project }. Detach it in the project detail, or close the project.
profile-attached-elsewhere = The profile { $name } is attached to the project { $project }. It cannot be attached here. Detach it in the project { $project }, or close the project there.
profile-project-has-one = The profile { $name } is already attached to the project. Detach it first.
profile-attach = Attach
profile-detach = Detach
detail-browser = Browser of the project
detail-profile-choose = Browser profile:
detail-profile-none = Choose a profile
detail-profile-name = Profile: { $name }
detail-profile-mode = Mode for the agent: { $mode }
detail-profile-attached = Attached to this project.
detail-profile-without = A project without a profile uses a browser without saved data.
detail-profile-make-in-settings = Create a profile in Settings, in the Browser profiles section.
detail-browser-open = Open browser
detail-browser-opens = It opens in a tab of your usual browser.
detail-browser-addon-install = Install the Browser add-on
detail-browser-addon-installing = The Browser add-on is being installed…
delete-project-profile-stays = The attached browser profile { $name } stays in Settings and is detached.
delete-project-profile = Also delete the browser profile { $name }
browser-window-title = Browser of the project { $project }
browser-window-profile = Profile: { $name }
browser-window-no-profile = no profile, data are not saved
browser-window-agent-not-using = The agent is not using the browser
browser-window-starting = Linux is starting…
browser-window-preparing = Preparing the browser… The Browser add-on is being installed; the window opens when it finishes.
browser-window-failed = The browser could not start:
browser-window-closed = The browser is closed. Open it again in the project detail.
close-project-git-last-known = Last known state from { $when } (files may have changed since):
close-project-git-not-known = State of git not found out. It is found out at the next work in the project.

# Data in an older format (features/app/distribution.md §Aktualizace)
format-outdated-title = The app's data are from an older version
format-outdated-text = This version of BoxMyBot does not read data saved by an older or different version (first of them: { $path }), so it does not start over them.
format-outdated-safe = Start over moves the app's data into a backup-<time> folder next to them and the app starts clean. Nothing is deleted and project folders stay unchanged.
format-start-over = Start over
format-close = Close
format-start-over-failed = The data could not be moved, nothing has changed: { $reason }
format-start-over-kept = The running BoxMyBot kept running, the data were not moved.

browser-memory-low = The browser needs at least 1024 MB of memory for Linux. With less, Linux ends it.
browser-memory-raise = Raise the memory of Linux to 1024 MB
browser-memory-raise-confirm = Linux restarts and running commands of projects end. You can change the memory later in Settings.
browser-memory-raise-commands = Background commands in these projects will end:
browser-memory-raise-continue = Raise and restart
browser-window-ended = The browser in Linux ended. Open it again in the project detail.
diag-advice-browser-memory = Linux ended the built-in browser of BoxMyBot for lack of memory. Raise the memory of Linux in Settings (at least 1024 MB) and run the check again.
diag-advice-addon-failed = Installing the Browser add-on failed, so no screenshot was tried. Install the add-on again in Settings › Add-ons (Try again).

notice-template-request = Project { $project } can get a new version of template { $template }. Decide in the BoxMyBot window.
backup-item-template-link = Link of template { $name }
backup-item-project-template = Template of project { $project }
template-link-invalid = The template cannot be updated: the link is no longer valid, for example after leaving a course. The project stayed unchanged.
template-source-unavailable = The source of the template is not responding now. The app will try again at the next check.
template-version-bad = Version { $version } from the source is faulty: { $reason }.
template-link-not-https = The link must start with https:// and contain the address of a server.
template-sha-mismatch = the zip does not match the sha256 checksum from the list of versions.
template-record-mismatch = boxmybot-template.yaml in the zip has another id or version than the list of versions.
template-no-git = The project has no git, so the new version of the template cannot be applied. Turn git on and confirm again.
template-status-removed = The template was removed from the list; the project gets no more versions.
template-saved-state = Before applying template { $name } { $version }
template-save-failed = The state of the project could not be saved, the update did not start: { $reason }
template-already-added = Template { $name } is already in the list.
template-other = The file is a different template.
template-link-other = The link belongs to another template. Paste the link to the template { $name }.
template-not-newer = Version { $new } is not newer than { $old }.
template-manifest-bad = The file boxmybot-template.yaml in the template is not valid YAML in UTF-8. Ask the author to fix it.
template-manifest-id = boxmybot-template.yaml has no valid id in the form of a UUID. Ask the author to fix it.
template-manifest-name = boxmybot-template.yaml has no name, or it is longer than 60 characters. Ask the author to fix it.
template-manifest-version = boxmybot-template.yaml has no valid version (for example "1.0" in quotes). Ask the author to fix it.
template-manifest-key = boxmybot-template.yaml has no valid public_key (the author's ssh-ed25519 public key). Ask the author to fix it.
template-signature-unsigned-warning = WARNING: the version has no signature of the author. It may not come from the author of the template.
template-signature-other-key-warning = WARNING: the version is signed with a different key than before. It may not come from the author of the template.
template-signature-author = signed by the author
template-signature-unsigned = without a signature
template-signature-other-key = signed with a different key
template-signature-result = Signature of version { $version }: { $result }
template-signature-version-warning = Version { $version }: { $warning }
template-signature-accept-anyway = Accept anyway
template-signature-needs-user = The version has no signature of the author; only Accept anyway accepts it.
template-no-manifest = The root of the zip has no boxmybot-template.yaml with the id, name and version of the template. Ask the author to fix it.
templates-origin-file = from a file
templates-origin-link = from link { $host }
templates-version = version { $version }
templates-about = { $origin }, { $size }, added { $date }
templates-new-version = Upload a new version…
templates-new-version-confirm = Upload the new version
templates-link-missing = The template has no stored link. Paste it again.
templates-paste-link = Paste a new link
templates-save-link = Save the link
templates-link-label = Template from a link:
templates-link-reading = Reading the link…
templates-link-add = Add from the link…
template-request-title = New version of template { $template } for project { $project }
template-request-versions = The project has version { $applied }, the new one is { $newest } ({ $origin }). Versions to apply: { $missing }.
template-request-changes = Show the changes
template-request-version = Version { $version }
template-request-no-instructions = No instructions for the update.
template-request-added = Added files: { $files }
template-request-changed = Changed files: { $files }
template-request-removed = Removed files: { $files }
template-request-protected = These files can run commands on the computer by themselves: { $files }
template-request-protected-confirm = I trust them, take them from the template
template-request-confirm = Confirm
templates-preview-about = Version { $version } { $origin }
templates-updates = A new version of template { $name }, so far { $version }.
template-detail-title = Template
template-detail-applied = { $name }, applied version { $version }
template-detail-check = Check for a new version
template-detail-migrating = Update in progress: { $done } of { $total } applied, versions left: { $versions }. The project's state before the update is saved and you can return to it.
template-detail-waiting = A new version waits for confirmation.
template-detail-up-to-date = The template is up to date.
template-detail-kept = You changed { $path }, so the app did not take its new version { $version }.
template-detail-compare = Compare
template-compare-about = − the present file, + version { $version } from the template
template-first-state = Project from template { $name } { $version }
missing-row-downloading = { $project } – downloading from the backup
changes-linux-restarted = Linux was started again in the meantime. Please try once more.
diag-repair = Repair
repair-app = Repair the app…
report-problem = Report a problem
report-text = Send the message to the support from your own mail program; BoxMyBot sends nothing by itself. The message contains no passwords and no contents of files.
report-attach = Attach the log file
report-mail = Open e-mail
report-copy = Copy text
report-no-mail = The mail program cannot be opened. Copy the text and send it to podpora@naseapka.cz; save the log file with Save to file.
report-attach-sentence = Please attach the file { $file } that BoxMyBot saved to { $folder }.
project-broken = Commands of the project cannot start: an interpreter is missing or the Python environment is broken.
repair-project-title = Repair the environment of project { $name }?
repair-project-text = The home of the project will be deleted (installed libraries, caches, command history). Files in the project folder stay.
