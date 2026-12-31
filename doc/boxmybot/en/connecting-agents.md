# Connecting Claude and Codex

The guide is right in the app: in the main window press **Connect agent**. At
first start it opens by itself, right after you choose the projects folder.

BoxMyBot watches only what the agent does through it. What else the agent may do is set
in the agent itself.

<a id="project-access"></a>

## Allowing a project

At the start of a chat the agent asks for the project you want to work with, or
to create a new one. A request with its reason appears in the BoxMyBot window
and you allow or deny it. You'll find permissions in the window in the
**Allowed projects** section and you can remove them at any time.

The agent may also ask for permission to use the BoxMyBot tools themselves; allow them.

<a id="claude"></a>

## Claude

Applies to the Claude Desktop app, for chat and the Code tab. The guide doesn't cover
Claude Code in the terminal.

1. Press **Connect agent**, choose Claude and continue.
2. Press **Save extension**. The app saves
   `boxmybot.mcpb` to Downloads and shows it. Don't open the file; install it in Claude:
   click your name in the bottom left, then **Settings**, **Desktop app**,
   **Extensions**, **Advanced settings**, **Install extension**, choose the file,
   click **Preview**, **Install** and confirm **Install** again.
3. Quit Claude completely and start it again.

An extension prepared on one system doesn't work on another.

<a id="codex"></a>

## ChatGPT/Codex

1. Press **Connect agent**, choose ChatGPT/Codex and continue.
2. Press **Copy** and then **Open file**. Paste the copied block at the end
   of the file and save; if the file is missing, Notepad offers to create it,
   choose **Yes**. The block holds only the connection with BoxMyBot; your other
   options in the file stay. The app doesn't write to the file itself.
3. Quit Codex completely and start it again.

The settings file is `%USERPROFILE%\.codex\config.toml`, on Mac and Linux
`~/.codex/config.toml`.

The app only reads the file. If the connection in it is already right, the window
says **Already set up**. If it differs, the window shows only the table
`[mcp_servers.boxmybot]` with the differences marked and a corrected block to
replace it with. If the file isn't valid, the window shows the line with the error.

<a id="tool-approval"></a>

## Allowing tools

The agent may ask whether it can use a BoxMyBot tool. That's fine;
allow the BoxMyBot tools.

<a id="project-instructions"></a>

## Text for project instructions (optional)

In the project detail in the BoxMyBot window there is a short text “In this project, work through
BoxMyBot, project …” with a **Copy** button. If you paste it into the project
instructions in Claude or ChatGPT, it hints to the agent in a new chat to ask for the project
itself and work through the app. The text only advises; it enforces nothing and doesn't replace
allowing the project. The app works without it too.

<a id="check-connection"></a>

## Checking the connection

The guide window shows **Connected** by itself as soon as the agent responds. You can
also try it like this:

1. BoxMyBot must be running; its icon is next to the clock.
2. Ask the agent: “List my projects in BoxMyBot.”
3. It replies with a list of your projects. In the app window, its name and the time of the last
   connection appear in the **Agents** section.

The first command takes longer because the app is only starting Linux, usually 10 to 25
seconds. The first time after installation it may take over half a minute, because an antivirus
checks the new files; the agent then gets a message that Linux is still
starting, and repeats the command. This isn't an error.

<a id="troubleshooting"></a>

## When the agent doesn't connect

| What you see | What to do |
|---|---|
| The agent reports “BoxMyBot isn't running” | start BoxMyBot from the Start menu and try again |
| The agent doesn't know about BoxMyBot at all | quit the agent completely, also from the icon next to the clock, and start it again; then check the connection in its settings |
| “The connection to BoxMyBot was interrupted” | the last step may have gone through; let the agent check the result first |
| “Connector … can't be used with this app version …” | set up the connection again for the new app version |
| “The new app version doesn't continue the original session” | restart the agent |
| The agent doesn't see any project | check the projects folder in the app window; a project is its direct subfolder |

<a id="disconnect"></a>

## Removing the connection

- **Claude:** open extensions in the app settings and remove BoxMyBot.
- **Codex:** in the `config.toml` file, delete the `mcp_servers` section that belongs
  to BoxMyBot.
