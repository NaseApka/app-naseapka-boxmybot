# MCP interface

A complete description of what the app offers the agent through MCP. The agent uses the tools
itself; you just tell it what you want done. The description is useful for instructors and anyone who
wants to understand what the agent does.

The app offers only **tools**. It doesn't have the other two kinds of offering MCP knows:
no **resources** and no **prompts** (prepared instructions). When the agent
connects, the app also sends it working rules that summarize this document.

<a id="common-rules"></a>

## Common rules

**Project request and token.** The agent works only in projects that the
user allowed in the app window. At the start of a chat it asks for a project with the
`request_project` tool and, once allowed, gets a **token** (text starting with `bmb_`).
Every call except `list_projects` and `request_project` has a required parameter
`token`; a token is valid only for its own project. The agent remembers the token for each
project separately; the app doesn't remember any selected project between calls.
A token stops being valid when the user removes the permission in the window or when
nothing is done with it for 7 days. Then calls return `project_access_required` and the agent
asks again.

**Stopping work.** The `user_stopped` response means the user stopped
all work in the app. The agent doesn't repeat the call and waits for the user.

**Paths.** File tools work only in the project folder. A path is written
from it, for example `obrazky/logo.png`. The same place is also
`~/project/obrazky/logo.png`. `read_file` can also read temporary files
from `~/tmp/`. Anything else ends with an error.

**Places in Linux.** Commands see more places than the file tools:

| Place | What it's for | Permanent |
|---|---|---|
| `~/project` | the project folder, the same files as in Windows | yes, it's yours |
| `~` (project home) | tools and Python environments; the agreed place is `~/venv` | survives a restart, but expect that it may disappear |
| `~/tmp` | temporary files, full command output in `~/tmp/output/`; it's in Linux memory, at most 1 GB per project | no, disappears when Linux turns off |

When the app has recreated the project home empty (for example after it was deleted),
the response carries `home_recreated: true` with a hint. The agent should install the environment
(`~/venv`, packages) again. The flag disappears after the first successful
`run_command`.

**Read-only files.** The agent can read some files in the project but
not change them, because programs on the computer use them to run commands by themselves:
`.claude`, `.mcp.json`, `.codex`, `.agents`, `.vscode`, `.idea`,
`.devcontainer` and, in git, `hooks`, `config`, `config.worktree` and `commondir`.
The same applies to commands in Linux. Only you can change them, outside the app.

**Response length.** A text response has at most 20,000 characters. The app shortens longer ones,
adds `"truncated": true` and says in `how_to_continue` how to get the rest.

**Time.** A command may take at most 200 seconds, 120 if not specified. Longer work belongs
in the background.

**Linux start.** Linux starts only with the first command. A call waits for the start
at most 30 seconds and then runs right away. If the start takes longer (typically the first time after
installation, when an antivirus checks the files), the agent gets a response that
**is not an error**, and repeats the call right away:

```json
{"status": "linux_starting", "message": "Linux is still starting, this is not an error. Call the same tool again right away and keep retrying for at least 2 minutes."}
```

The call wasn't carried out; the repeated one waits again up to 30 seconds. The tools for commands and for reading
from `~/tmp` respond like this. Project file tools don't need Linux and respond right away.

**User confirmation.** In this version the app doesn't ask you anything. The agent
itself may ask whether it can use a tool.

**Concurrency.** Several agents can work at the same time. The app carries out two changes to the same file
one after the other.

**Response format.** A response is one or more texts. The examples below show them
one under another. An error is a response with the `isError` flag and an explanation in English.

<a id="common-errors"></a>

## Common errors

| Error | Cause and next step |
|---|---|
| `project_access_required: …` | the token is missing, belongs elsewhere, was removed or expired; ask again with the `request_project` tool |
| `project_closing: …` | the project is being closed; wait for the user, then repeat the call |
| `the folder of project … was not found …` | the allowed project's folder disappeared; the user attaches it to another folder in the window |
| `the folder for projects is not chosen yet …` | no folder is chosen in the app window yet; the user chooses it |
| `the projects folder is not available: …` | the projects folder disappeared or isn't accessible; the user fixes it in the window |
| `the project folder cannot be opened: …` | the project folder isn't accessible; check permissions |
| `project folder not found: …` | the project folder disappeared; put it back |
| `"…" is outside the project folder …`, `the path leads outside the project folder` | the path leads outside the project; use a path from the project folder |
| `invalid name "…": …` | a name Windows doesn't allow, for example with a colon; choose another |
| `"…" already exists and differs only in letter case …` | the same name exists with different letter case; use that one |
| `"…" is protected: …` | a read-only file (see above); only the user can change it |
| `too many links in the path` | links in the folder go in a circle; use the real path |
| `the file is used by another program` | another program holds the file open; close it and repeat |
| `failed to deserialize parameters: …` | a required parameter is missing or an unknown one is extra; fix the call |
| `Linux cannot run: …` | Linux didn't start; the message says why; the next call tries again |
| `Linux ended unexpectedly …` | Linux crashed; repeat the call, it starts Linux again |
| `too many projects run commands at once …` | commands are running in too many projects (at most 30); stop some |
| `BoxMyBot isn't running …` | start the app |
| `The connection to BoxMyBot was interrupted …` | the call may have gone through; check the result first |
| `The tool failed because of an error in the app.` | an app error; report it to NašeApka |

When a file doesn't exist or can't be accessed, the agent gets a system message,
for example `No such file or directory (os error 2)`. In Windows the wording is different.

<a id="list-projects"></a>

## list_projects

Lists the names of all projects and, for each, whether the agent has permission for it.

Parameters: none.

**Returns:** `{"projects": [{"access": true, "name": "web"}, …]}`. If there is no
project, a sentence advising to ask for a new one.

**Errors:** the common errors about the projects folder.

**Limits:** a project is only a folder directly in the projects folder. Files
and links to other folders aren't listed. Without permission the agent learns
nothing about projects beyond their names.

<a id="request-project"></a>

## request_project

Asks the user for access to a project, or with `create: true` to create a new one.
The user sees the request in the app window with the agent's reason and decides Allow
or Deny. The call waits for the decision at most 60 s.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `name` | text | yes | project name |
| `create` | yes/no | no | `true` creates a new project; default `false` |
| `template` | text | no | `template_id` or name of a template from `list_templates` for the new project (only with `create: true`) |
| `reason` | text | no | why the agent needs the project, for the user; at most 500 characters |

**Returns:** `{"status": "granted", "project": "web", "token": "bmb_…", …}` after
it's allowed; `{"status": "denied", …}` after it's denied; `{"status": "pending",
"request_id": 1, …}` when the user hasn't decided yet. Then the agent tells
the user to look at the window and calls the tool again with the same
parameters; this continues the same request.

**Errors:** `unknown project "…"; …see list_projects` — the project doesn't exist.
`project "…" already exists; …` — with `create: true` for an existing name.
`invalid name "…": …` — a name Windows doesn't allow. `unknown template "…"` —
the template isn't added; `template needs create: true`.

**Limits:** the new project's folder is created only after it's allowed. A project from a template
gets the content of the template's zip, git and a first saved state. After a denial
the app refuses further requests for the same project from the same agent for 10 minutes without
asking. Letter case in the name doesn't matter.

<a id="list-directory"></a>

## list_directory

Lists the contents of one folder.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `path` | text | no | folder; if not given, the project folder |

**Returns:** lines with the kind (`file`, `dir` folder, `link`),
size in bytes, last change time (UTC) and name, separated by tabs.
After them the number of items `{"total": …}`.

**Errors:** common; a nonexistent folder returns a system message.

**Limits:** doesn't list the contents of subfolders. From 20,000 characters the listing is shortened
and the agent should use `find_files`.

<a id="read-file"></a>

## read_file

Reads a file, a part of its lines, or only its end.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `path` | text | yes | a file in the project, or `~/tmp/…` |
| `start_line` | number | no | first line, counted from 1 |
| `end_line` | number | no | last line, inclusive |
| `tail_lines` | number | no | only this many last lines; can't be combined with `start_line` or `end_line` |

**Returns:** the text followed by the number of the first returned line and the number of lines in the file,
for example `{"first_line": 1, "total_lines": 5}`. PNG and JPEG images up to 5 MB are returned
as images. For other files only the kind and size, for example
`binary file, 1024 bytes`.

**Errors:** `tail_lines cannot be combined …`, `start_line starts at 1`,
`end_line must not be before start_line` — fix the line numbers. Otherwise common.

**Limits:** text must be UTF-8 encoded; other files are reported as binary.
Longer text is shortened by whole lines. From `~/tmp` at most the first 20 MB of
a file is read.

<a id="write-file"></a>

## write_file

Creates a file or replaces its whole content. Creates missing folders.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `path` | text | yes | a file in the project |
| `content` | text | yes | the whole new content |

**Returns:** `Written … bytes.`

**Errors:** common, mainly a protected file, an invalid name and a file opened
by another program.

**Limits:** the existing content is overwritten and the app doesn't back it up. It writes only text
and only to the project, not to `~/tmp`. The file is replaced at once, so it never stays
half-written.

<a id="edit-file"></a>

## edit_file

Replaces one piece of text in a file with another.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `path` | text | yes | a file in the project |
| `old_text` | text | yes | exact text that occurs in the file exactly once |
| `new_text` | text | yes | text that replaces it |

**Returns:** `Edited.`

**Errors:** `old_text was not found …` — the piece isn't in the file; read the file
again. `old_text occurs … times …` — the piece is in the file several times; add surrounding
text. `old_text must not be empty` and `the file is not UTF-8 text`. With every
error the file stays unchanged.

**Limits:** only UTF-8 text files. Windows line endings are
preserved.

<a id="search-text"></a>

## search_text

Finds text in project files.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `pattern` | text | yes | text to find |
| `regex` | yes/no | no | `true`: `pattern` is a regular expression; default `false` |
| `path` | text | no | search only in this file or folder |
| `glob` | text | no | search only in files matching a pattern, for example `*.html` |

**Returns:** lines in the form `file:line:text` and the number of matches `{"total": …}`.

**Errors:** `invalid regular expression: …`, `invalid file pattern: …` — fix
the input. Otherwise common.

**Limits:** case-sensitive. Skips the `.git` folder, binary files,
files that can't be read, and links. From a long line it returns the first
500 characters.

<a id="find-files"></a>

## find_files

Finds files by a path pattern.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `pattern` | text | yes | pattern; `*.html` searches only directly in the folder, `**/*.html` also in subfolders |
| `path` | text | no | search only in this folder |

**Returns:** paths from the project folder, each on its own line, and the number of matches
`{"total": …}`.

**Errors:** `invalid file pattern: …` — fix the pattern. Otherwise common.

**Limits:** finds files, not folders. Doesn't follow links.

<a id="run-command"></a>

## run_command

Runs a command in Linux in the `~/project` folder and waits for it to finish.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `command` | text | yes | a bash command |
| `timeout_seconds` | number | no | longest run time in seconds, 1 to 200; default 120 |

**Returns:** the exit code and run time, for example
`{"duration_seconds": 0.9, "exit_code": 0}`, and separately the standard output (`stdout`)
and error output (`stderr`), if not empty. An exit code other than 0
means the program that ran is complaining, not the app. When time runs out, the response has
`"timed_out": true` and the output so far. If the app blocked
a connection during the command, the response has `blocked_connections` with the same data as
`list_blocked_connections` and advice on how to ask for the address. If Linux ended
the command for lack of memory, the response has `"out_of_memory": true` and advice
to give Linux more memory in Settings.

The command gets project secrets as environment variables (for example
`$API_KEY`); every occurrence of their values in the output is replaced by `***`. The same
applies to `start_background_command` and output saved to `~/tmp/output/`.

**Errors:** `timeout_seconds must be 1 to 200 …`; `cannot read secrets of the
project: …` when Credential Manager can't be read; otherwise the common errors about the project
and Linux.

**Limits:**

- internet only to allowed addresses (default: packages for Python and Debian),
- no administrator rights and no way to ask anything while running,
- when time runs out, the command ends with everything it started,
- from long output the beginning and end arrive; the whole output, at most 10 MB, is in a file
  in `~/tmp/output/`, and the response gives the path,
- the command can change and delete project files.

<a id="start-background-command"></a>

## start_background_command

Starts a command that keeps running while the agent does something else.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `command` | text | yes | a bash command |

**Returns:** the command ID, for example `{"command_id": "c1"}`.

**Errors:** the common errors about the project and Linux. An error of the command itself
shows only in its output.

**Limits:** runs until it ends, the agent stops it, or Linux turns off,
for example when the app quits. No internet. You'll see a website started this way in your
browser only after `publish_server`.

<a id="read-background-output"></a>

## read_background_output

Reads the output of a background command and says whether it's still running.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `command_id` | text | yes | ID from `start_background_command` |
| `offset` | number | no | where to read from: `next_offset` from the previous response; default 0, that is from the start |

**Returns:** the status (`running`, `ended`), `next_offset` for the next read,
after it ends `exit_code` (`null` when the command was stopped) and the output. Standard
and error output are combined.

**Errors:** `unknown command_id "…" …` — the ID doesn't belong to this project or
is already forgotten. `no background command runs: Linux is turned off …` — Linux
turned off in the meantime; start the command again.

**Limits:** the app keeps the last 5 MB of output; if an older part is missing, the response
has `"older_part_lost": true`. For a project it remembers at most 20 finished
commands, and none after Linux turns off.

<a id="stop-background-command"></a>

## stop_background_command

Stops a background command and everything it started.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `command_id` | text | yes | ID from `start_background_command` |

**Returns:** `Stopped.`, even if the command had already ended.

**Errors:** the same as `read_background_output`.

**Limits:** stops only a command of the same project.

<a id="request-domain"></a>

## request_domain

Asks the user to allow an address for the project. Only a person in the app window
can allow it.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `domain` | text | yes | domain, for example `registry.npmjs.org`; `*.example.com` only with `https` and `http` |
| `protocol` | text | yes | `https`, `http`, `ssh` (also SFTP), `ftps`, or `tcp` for other connections |
| `port` | number | no | port; default 443 for `https`, 80 `http`, 22 `ssh`, 21 `ftps`; required for `tcp` |
| `reason` | text | yes | why the project needs it, at most 500 characters; the user sees it as the agent's text |

**Returns:** `{"status": "allowed"}`, `{"status": "denied"}`, or after 45
seconds without a decision `{"status": "pending"}` with advice to call again with the
same data. An already allowed address returns `allowed` right away, without asking.

**Errors:** invalid domain, asterisk with a protocol other than `https` and `http`,
`tcp` without a port, missing or too long reason; otherwise the project errors.

**Limits:** the window shows the project, address, protocol, port and the agent's reason.
If the address belongs to a set (GitHub, npm), it also offers to allow the whole set. The permission
applies to the project permanently until you remove it. Restarting the app cancels a waiting
request. An address on the local network can't be allowed this way.

<a id="list-blocked-connections"></a>

## list_blocked_connections

Lists the project's connections that the app blocked in the last 24 hours.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** a `blocked_connections` list with the domain (or address), port,
recognized protocol (`unknown` when it couldn't be recognized), reason, its
explanation, count and time of the last attempt. Reasons: `not_allowed` (the domain
isn't allowed), `protocol_not_allowed` (allowed only for another protocol or
port), `local_network`, `this_computer` and `address_without_name`. For the last
three a request won't help.

**Errors:** the common errors about the project.

**Limits:** a blocked connection never asks anything; the agent must ask for permission
itself through `request_domain`.

<a id="publish-server"></a>

## publish_server

Publishes a server running in the project in Linux on this computer. Returns
an address that you open in a browser, or that the agent opens in the built-in
browser of its app.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `port` | number | yes | the port the server listens on in Linux |

**Returns:** the address and port number on this computer, for example
`{"port": 6020, "url": "http://localhost:6020/"}`. If the project's fixed number
is currently used by another program, the address is temporary and the response has
`"temporary": true` with an explanation.

**Errors:** `nothing listens on port … in the project …` — nothing listens on the port;
the server needs to be started first. Otherwise the common errors.

**Limits:** the address is available only from this computer, not from other devices
on the network. Each project has a fixed number from 6020 up, the same even after a restart
and app update; another concurrent server of the project gets the next number.
Publishing ends when the server stops listening or Linux turns off; then
the agent publishes it again and the address stays the same. The app never opens
a browser by itself.

<a id="take-screenshot"></a>

## take_screenshot

Opens a page of the project's server in a browser without a window and saves a PNG screenshot to
`~/tmp/screenshots/`.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `port` | number | yes | port of the project's server in Linux |
| `path` | text | no | page path, default `/` |
| `device` | text | no | `desktop` (1280 × 800, default), or `mobile` (390 × 844, density 3, touch, mobile browser) |
| `width` | number | no | page width in CSS pixels, 320–3840; overrides `device` |
| `height` | number | no | page height in CSS pixels, 240–2160; overrides `device` |
| `full_page` | yes/no | no | full page length, at most 16,000 px |

**Returns:** the path to the screenshot, width and height in pixels. The agent views the screenshot
with the `read_file` tool. If the page was still loading after 30 s, the response has
`still_loading`. A longer page is cut and `cut_at_px` is given. Blocked connections
are in `blocked_connections`.

**Browser add-on.** The browser (Chromium) is not part of the installation, it is an
add-on. If it is missing, the app shows a request in its window with the Install
and Decline buttons and the call waits at most 30 s. If the add-on is ready by
then, the call goes ahead. Otherwise it returns a normal result, not an error:
`{"status": "addon_preparing", "message": …}`. The agent then repeats the call
right away and keeps trying for at least 5 minutes. The browser runs only in
Linux, in the project's network and under its own user, never directly on the
computer.

**Errors:** disallowed values of `device`, `width`, `height` and `path`;
`addon_denied` when the user declined installing the add-on (the agent doesn't
retry and tells the user that the add-on can be installed in the app's Settings;
the app doesn't offer a declined add-on again); `addon_install_failed` with the
reason `no_internet` (no internet), `repository_error` (the Debian repository
didn't provide the packages), `disk_full` (not enough disk space) or
`check_failed` (the add-on didn't work after installation); the common errors
about the project and Linux. If the server isn't running, the response has
`navigation_error`.

**Limits:** the page can reach only servers of this project (the address
`localhost`) and domains allowed for the project; another project, another computer port,
local files and downloads aren't possible. Each call starts a new browser with the profile attached to the project, or without one with an empty temporary profile, which ends after the result. At most one browser runs in Linux at a time ([browser tools](#browser-tools)).

<a id="get-page-status"></a>

## get_page_status

Opens a page of the project's server in a browser without a window and describes what happened
on it. Doesn't take a screenshot.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `port` | number | yes | port of the project's server in Linux |
| `path` | text | no | page path, default `/` |
| `device` | text | no | `desktop` (default), or `mobile` |
| `width` | number | no | page width; overrides `device` |
| `height` | number | no | page height; overrides `device` |

**Returns:** HTTP status, title, console errors and warnings, unhandled exceptions
and rejected Promises with source and line, failed requests
(`failed_requests`) and blocked connections (`blocked_connections`).

**Browser add-on:** the same as for `take_screenshot`, including the
`addon_preparing` result.

**Errors:** the same as for `take_screenshot`, including `addon_denied`
and `addon_install_failed`.

**Limits:** the same as for `take_screenshot`.

<a id="browser-tools"></a>

## browser_open, browser_snapshot and other browser tools

A browser of the project that stays open between calls. It uses the browser
profile the user attached to the project in the project detail, and its mode
for the agent. Without a profile it runs with an empty temporary profile and
the agent has full control. All tools take `token` and need the Browser
add-on like `take_screenshot`.

| Tool | Other parameters | Mode | What it does |
|---|---|---|---|
| `browser_open` | `url` | view | opens an `http` or `https` address (`localhost:<port>` is a server of the project) and returns the same as `browser_snapshot` |
| `browser_snapshot` | – | view | address, title and text of the page; links and controls have refs `e<N>` |
| `browser_screenshot` | `full_page` | view | a screenshot of the page to `~/tmp/screenshots/` |
| `browser_page_status` | – | view | address and title of the page and blocked connections |
| `browser_back` | – | view | back in the history |
| `browser_click` | `ref` | full control | clicks the element `e<N>` from the last `browser_snapshot` |
| `browser_fill` | `ref`, `value`, `submit` | full control | clears the field and types the text; `submit: true` then presses Enter |
| `browser_select` | `ref`, `option` | full control | chooses an item of a list by its value or text |
| `browser_download` | `ref` | full control | downloads a file from a link to `~/tmp/downloads/`, at most 1 GB and 5 minutes; returns the path and size |
| `browser_close` | – | – | ends the browser |

**Mode:** in “view only” the full control tools return `browser/view_only`
and the page gets no input. The user turns on full control in Settings at the
profile. Even opening a page does not guarantee that nothing changes on a
service.

**Errors:** `browser/stale_ref` (the page changed since the last
`browser_snapshot`; call it again), `browser/in_use_by_user` (the user is
using the browser of the project in its window), `browser/out_of_memory` (Linux does not have enough memory for the browser; the user raises it to at least 1024 MB in Settings), `browser/busy` (another
project uses the browser; try again in a while; while the browser session of this project runs, `take_screenshot` and `get_page_status` return `browser/busy` at once – take the screenshot in the session with `browser_screenshot`, or end it with `browser_close`), `browser/bad_url` (a scheme
other than `http` and `https`), download errors with the size, and the common
errors.

**Limits:** addresses are limited only by the network rules of the project;
a domain that is not allowed ends with a blocked connection. After 10 minutes
without a call the browser ends. At most one browser runs in Linux at a time.

<a id="browser-open"></a>

## browser_open

Opens an address in the browser of the project. See [browser tools](#browser-tools).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `url` | text | yes | an `http` or `https` address; `localhost:<port>` is a server of the project |

**Returns:** address, title and text of the page with refs like `browser_snapshot`, and blocked connections.

**Errors:** `browser/bad_url` for a scheme other than `http` and `https`; otherwise as the other browser tools.

**Limits:** A domain that is not allowed ends with a blocked connection. Even opening a page does not guarantee that nothing changes on a service.

<a id="browser-snapshot"></a>

## browser_snapshot

Describes the current page of the browser of the project. See [browser tools](#browser-tools).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** address, title and text of the page from the accessibility tree; links and controls have refs `e<N>`.

**Errors:** `browser/in_use_by_user`, `browser/busy` and the common errors.

**Limits:** Refs hold only until the page changes.

<a id="browser-screenshot"></a>

## browser_screenshot

Saves a screenshot of the current page of the browser of the project to `~/tmp/screenshots/`. See [browser tools](#browser-tools).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `full_page` | yes/no | no | the whole length of the page, at most 16,000 px |

**Returns:** the path of the screenshot, width and height; the agent looks at it with `read_file`.

**Errors:** `browser/in_use_by_user`, `browser/busy` and the common errors.

**Limits:** A longer page is cut at 16,000 px with `cut_at_px`.

<a id="browser-page-status"></a>

## browser_page_status

Tells which page the browser of the project is on. See [browser tools](#browser-tools).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** address and title of the page and connections blocked since the last call.

**Errors:** `browser/in_use_by_user`, `browser/busy` and the common errors.

**Limits:** Does not load the page again.

<a id="browser-back"></a>

## browser_back

Goes back one page in the history of the browser of the project. See [browser tools](#browser-tools).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** address and title of the previous page.

**Errors:** `browser/in_use_by_user`, `browser/busy` and the common errors.

**Limits:** Without a previous page returns `browser/no_history`.

<a id="browser-click"></a>

## browser_click

Clicks the middle of an element from the last `browser_snapshot`. See [browser tools](#browser-tools).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `ref` | text | yes | the ref `e<N>` of an element from the last `browser_snapshot` |

**Returns:** address and title of the page after the click.

**Errors:** `browser/view_only` in view only mode, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` and the common errors.

**Limits:** Needs full control in the profile of the project; without a profile the agent always has it.

<a id="browser-fill"></a>

## browser_fill

Fills in a field from the last `browser_snapshot`. See [browser tools](#browser-tools).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `ref` | text | yes | the ref `e<N>` of an element from the last `browser_snapshot` |
| `value` | text | yes | the text typed into the field; the field is cleared first |
| `submit` | yes/no | no | presses Enter afterwards |

**Returns:** address and title of the page afterwards.

**Errors:** `browser/view_only` in view only mode, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` and the common errors.

**Limits:** Needs full control in the profile of the project; without a profile the agent always has it.

<a id="browser-select"></a>

## browser_select

Chooses an item of a list from the last `browser_snapshot`. See [browser tools](#browser-tools).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `ref` | text | yes | the ref `e<N>` of an element from the last `browser_snapshot` |
| `option` | text | yes | the value or visible text of an item of the list |

**Returns:** address and title of the page afterwards.

**Errors:** `browser/view_only` in view only mode, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` and the common errors; `browser/no_option` when the list has no such item.

**Limits:** Needs full control in the profile of the project; without a profile the agent always has it.

<a id="browser-download"></a>

## browser_download

Clicks a link and waits for the download of a file. See [browser tools](#browser-tools).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `ref` | text | yes | the ref `e<N>` of an element from the last `browser_snapshot` |

**Returns:** the path of the file in `~/tmp/downloads/` and its size.

**Errors:** `browser/view_only` in view only mode, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` and the common errors; an error with the size when the file does not fit into `~/tmp`, is larger than 1 GB or does not download within 5 minutes.

**Limits:** Needs full control in the profile of the project; without a profile the agent always has it.

<a id="browser-close"></a>

## browser_close

Ends the browser of the project opened by the browser tools. See [browser tools](#browser-tools).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** `closed`: whether the browser ran.

**Errors:** the common errors about the project.

**Limits:** Data of a browser without a profile are gone; an attached profile is saved with the backup on.

<a id="init-git"></a>

## init_git

Sets up git in the project so file versions can be saved.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** `created`, or `already_exists` when the project already has git. Then nothing
changes.

**Errors:** common.

**Limits:** doesn't save a version or send anything anywhere; the agent saves it with the command
`git commit`. Creates the `main` branch and a `.gitignore` file if missing. That file
excludes passwords, keys, downloaded packages and temporary files from versions. The command
`git init` fails in a project, which is why this tool exists.

<a id="enable-backup"></a>

## enable_backup

Turns on project backup to a new private repository on the user's GitHub.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** `enabled`, or `already_enabled` when backup is already running. Then nothing
changes. If the project has its own git or the user turned backup off, the user decides
in the window: the tool waits at most 45 s and returns `enabled`, `denied`, or
`pending` with advice to call it later (the request stays in the window).

**Errors:** GitHub isn't connected (the user connects it in the GitHub backup
window); a GitHub error. Otherwise the common errors about the project and Linux.

**Limits:** needs Linux. When the project has no git, it sets it up with the `main` branch
and the default `.gitignore`, saves the first state and sends it. Every further `git push`
of the project goes to the backup; rewriting history, deleting a branch and changing a tag are
refused. The GitHub token is never in Linux.

<a id="close-project"></a>

## close_project

Closes the project, for example when the user says “we are done for today”.
Ends its commands including background ones, the browser, the published
servers and the connection with Linux, and disconnects the project folder.
Saves and pushes nothing.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** `status: "closed"`, the ended commands (`ended_commands`),
ports of ended published servers (`ended_published_servers`), whether the
browser closed (`browser_ended`), what happened to the browser profile
(`profile`) and the state of git (`git`: the number of unsaved files
`unsaved_files` and of states not pushed to GitHub `unpushed_states`). With
unsaved or unpushed changes, `git.note` says the app does not save or push them.

**Errors:** common project errors; `project_closing` while the project is
being closed.

**Limits:** does not start Linux. Save work you want to keep before the call.
Access stays: the next call with the same token uses the project again. When
the project does not run, the state of git is the last one known to the window.

The last known state of git has the time it was found out (`last_known_at`); when there is none, the answer has `git_status: "unknown"` and the state is found out at the next work in the project. Linux does not start for closing, the profile is only detached.

<a id="get-environment"></a>

## get_environment

Describes the project environment. Doesn't wait for Linux to start.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** paths (`paths`: project, home, `~/tmp`) and which of them are permanent;
the Python version (`python`), or `not_known_yet` when Linux isn't running; allowed
domains (`allowed_domains`: default, project exceptions, sets); secret names
(`secret_names`, never values); additionally installed packages
(`installed_packages`); preinstalled image tools with version and description
(`tools`); running background commands; published servers;
backup status; `home_recreated` when the home was recreated empty.

It also returns the project template (`template`) with the applied version and the same status as `check_template_update`; nothing for a project without a template.

**Errors:** the common errors about the project.

**Limits:** the backup status (`backup`) gives whether it's on, the repository,
the remote repository in git, the time of the last upload and whether the user turned it off.

<a id="install-package"></a>

## install_package

Installs a Debian package (for example `ffmpeg`) from the official Debian
repository into the system part of Linux. The package is shared by all projects.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `name` | text | yes | Debian package name: lowercase letters, digits and `+ _ . -`, starting with a letter or digit; no options, versions or addresses |

**Returns:** `{"installed": "ffmpeg"}`; an already installed package is also
a success.

**Errors:** refuses a name with an option, address or other characters; `Linux refused
…` when the package doesn't exist. Otherwise the common errors about the project and Linux.

**Limits:** an installed package survives a restart of Linux. After an app update
that brings a new Linux, the system part is replaced and packages from
`install_package` disappear; the agent installs them again. Project homes stay.

<a id="get-git-status"></a>

## get_git_status

Tells the state of the project's changes and versions.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** The operation result and `project_git_status`: the main branch, the change in progress (name, branch, date, number of saved states), postponed changes, the number of unsaved files and unsent states, the last version, whether the main branch has accepted changes without a version, and `next_steps` with a recommendation of what to do next.

**Errors:** A project without git is refused with advice to call `init_git`; a merge in progress or a detached `HEAD` is refused with a description of how to finish it. Otherwise the common errors about the project and Linux.

**Limits:** only reads; needs Linux; the date in the change name follows Linux time (UTC). Nothing is sent to GitHub by itself; with backup on, the agent sends the states with the `git push` command.

<a id="start-change"></a>

## start_change

Creates a change (branch `change/<datum>-<název>`) and switches to it. It first saves and postpones a change in progress, and moves unsaved edits of the main branch into the new change.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `name` | text | yes | an understandable name for the change |

**Returns:** `{"started": "change/…"}` and the operation result and `project_git_status`: the main branch, the change in progress (name, branch, date, number of saved states), postponed changes, the number of unsaved files and unsent states, the last version, whether the main branch has accepted changes without a version, and `next_steps` with a recommendation of what to do next.

**Errors:** A project without git is refused with advice to call `init_git`; a merge in progress or a detached `HEAD` is refused with a description of how to finish it. Otherwise the common errors about the project and Linux.

**Limits:** Needs Linux; the date in the change name follows Linux time (UTC). Nothing is sent to GitHub by itself; with backup on, the agent sends the states with the `git push` command.

<a id="save-state"></a>

## save_state

Saves the state of the change in progress (all edits) with an understandable description.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `message` | text | yes | what the state contains |
| `change_name` | text | no | if no change is in progress, creates it first |

**Returns:** `{"saved": true}`, or `false` with a reason when there was nothing to save; and the operation result and `project_git_status`: the main branch, the change in progress (name, branch, date, number of saved states), postponed changes, the number of unsaved files and unsent states, the last version, whether the main branch has accepted changes without a version, and `next_steps` with a recommendation of what to do next.

**Errors:** without a change in progress and without `change_name`, an error with advice to create a change; a project without git is refused with advice to call `init_git`; a merge in progress or a detached `HEAD` is refused with a description of how to finish it. Otherwise the common errors about the project and Linux.

**Limits:** Needs Linux; the date in the change name follows Linux time (UTC). Nothing is sent to GitHub by itself; with backup on, the agent sends the states with the `git push` command.

<a id="show-diff"></a>

## show_diff

Shows differences against the main branch, or against a given saved state or version. Unsaved edits are shown separately.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `against` | text | no | a saved state (commit), `main` or `v<N>` |
| `include_content` | yes/no | no | also the content of the differences, not just files |

**Returns:** lists of files with counts of added and removed lines (`saved_differences`, `unsaved_differences`, `new_unsaved_files`), optionally `content`; and the operation result and `project_git_status`: the main branch, the change in progress (name, branch, date, number of saved states), postponed changes, the number of unsaved files and unsent states, the last version, whether the main branch has accepted changes without a version, and `next_steps` with a recommendation of what to do next.

**Errors:** A project without git is refused with advice to call `init_git`; a merge in progress or a detached `HEAD` is refused with a description of how to finish it. Otherwise the common errors about the project and Linux.

**Limits:** long content is shortened according to the response length; needs Linux; the date in the change name follows Linux time (UTC). Nothing is sent to GitHub by itself; with backup on, the agent sends the states with the `git push` command.

<a id="postpone-change"></a>

## postpone_change

Saves the change in progress and switches to the main branch.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** The operation result and `project_git_status`: the main branch, the change in progress (name, branch, date, number of saved states), postponed changes, the number of unsaved files and unsent states, the last version, whether the main branch has accepted changes without a version, and `next_steps` with a recommendation of what to do next.

**Errors:** an error without a change in progress; a project without git is refused with advice to call `init_git`; a merge in progress or a detached `HEAD` is refused with a description of how to finish it. Otherwise the common errors about the project and Linux.

**Limits:** Needs Linux; the date in the change name follows Linux time (UTC). Nothing is sent to GitHub by itself; with backup on, the agent sends the states with the `git push` command.

<a id="resume-change"></a>

## resume_change

Saves and postpones the change in progress and switches to the chosen postponed one.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `change` | text | yes | name or branch of the change from `get_git_status` |

**Returns:** The operation result and `project_git_status`: the main branch, the change in progress (name, branch, date, number of saved states), postponed changes, the number of unsaved files and unsent states, the last version, whether the main branch has accepted changes without a version, and `next_steps` with a recommendation of what to do next.

**Errors:** unknown change; a project without git is refused with advice to call `init_git`; a merge in progress or a detached `HEAD` is refused with a description of how to finish it. Otherwise the common errors about the project and Linux.

**Limits:** Needs Linux; the date in the change name follows Linux time (UTC). Nothing is sent to GitHub by itself; with backup on, the agent sends the states with the `git push` command.

<a id="accept-change"></a>

## accept_change

Saves the change in progress and accepts it into the main branch (a merge with the message `Accept change: <název>`).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** The operation result and `project_git_status`: the main branch, the change in progress (name, branch, date, number of saved states), postponed changes, the number of unsaved files and unsent states, the last version, whether the main branch has accepted changes without a version, and `next_steps` with a recommendation of what to do next. On a conflict, `accepted: false`, `conflict_files` and the steps; the main branch and the change stay unchanged.

**Errors:** an error without a change in progress; a project without git is refused with advice to call `init_git`; a merge in progress or a detached `HEAD` is refused with a description of how to finish it. Otherwise the common errors about the project and Linux.

**Limits:** Needs Linux; the date in the change name follows Linux time (UTC). Nothing is sent to GitHub by itself; with backup on, the agent sends the states with the `git push` command.

<a id="discard-change"></a>

## discard_change

Discards a change. Its saved states stay in the history in the `discarded/<název>` branch.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `change` | text | yes | name or branch of the change |

**Returns:** `discarded` and `kept_in`; and the operation result and `project_git_status`: the main branch, the change in progress (name, branch, date, number of saved states), postponed changes, the number of unsaved files and unsent states, the last version, whether the main branch has accepted changes without a version, and `next_steps` with a recommendation of what to do next.

**Errors:** unknown change; a project without git is refused with advice to call `init_git`; a merge in progress or a detached `HEAD` is refused with a description of how to finish it. Otherwise the common errors about the project and Linux.

**Limits:** Needs Linux; the date in the change name follows Linux time (UTC). Nothing is sent to GitHub by itself; with backup on, the agent sends the states with the `git push` command.

<a id="restore-state"></a>

## restore_state

Returns the project files to a saved state, the main branch or a version as a new saved state; history isn't rewritten, and the return can be undone.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `target` | text | yes | a saved state (commit), `main` or `v<N>` |

**Returns:** `restored_to`, possibly `protected_files_unchanged` with files that didn't change because they are protected; and the operation result and `project_git_status`: the main branch, the change in progress (name, branch, date, number of saved states), postponed changes, the number of unsaved files and unsent states, the last version, whether the main branch has accepted changes without a version, and `next_steps` with a recommendation of what to do next.

**Errors:** unknown target; a project without git is refused with advice to call `init_git`; a merge in progress or a detached `HEAD` is refused with a description of how to finish it. Otherwise the common errors about the project and Linux.

**Limits:** files excluded in `.gitignore` and protected files don't change; needs Linux; the date in the change name follows Linux time (UTC). Nothing is sent to GitHub by itself; with backup on, the agent sends the states with the `git push` command.

<a id="create-version"></a>

## create_version

Releases a version: the tag `v<N>` on the last state of the main branch. The agent calls it only when the user says so.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** `{"created": "v3"}`, or `false` with a reason when the last state is already a version; and the operation result and `project_git_status`: the main branch, the change in progress (name, branch, date, number of saved states), postponed changes, the number of unsaved files and unsent states, the last version, whether the main branch has accepted changes without a version, and `next_steps` with a recommendation of what to do next.

**Errors:** A project without git is refused with advice to call `init_git`; a merge in progress or a detached `HEAD` is refused with a description of how to finish it. Otherwise the common errors about the project and Linux.

**Limits:** Needs Linux; the date in the change name follows Linux time (UTC). Nothing is sent to GitHub by itself; with backup on, the agent sends the states with the `git push` command.

<a id="remote-list"></a>

## remote_list

Lists files on the project's remote server.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `server` | text | yes | name of the project's remote server |
| `path` | text | no | folder relative to the server folder; empty is the server folder |
| `recursive` | yes/no | no | all files under it with paths |

**Returns:** The project, server, folder on the server (`remote_dir`) and local folder (`local_dir`) and `entries` with name, type, size and change time.

**Errors:** `unknown_server` when the project has no server with that name (another project's server can't be used); a server waiting for user confirmation; `unknown_host_key` with a fingerprint that only the user can confirm in the window; unreachable server, rejected login, invalid FTPS certificate; a path outside the server or project folder; insufficient server permissions. Otherwise the common errors about the project.

**Limits:** The app does the transfer outside Linux directly from the computer's network; the Linux allowed-address rules don't apply to it, only the configured server sets the scope. The agent never gets the password or key.

<a id="remote-download"></a>

## remote_download

Downloads a file from the remote server into the project folder.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `server` | text | yes | name of the project's remote server |
| `remote_path` | text | yes | file relative to the server folder |
| `local_path` | text | yes | file in the project folder |

**Returns:** The project, server, folder on the server (`remote_dir`) and local folder (`local_dir`), the number of files and bytes.

**Errors:** `unknown_server` when the project has no server with that name (another project's server can't be used); a server waiting for user confirmation; `unknown_host_key` with a fingerprint that only the user can confirm in the window; unreachable server, rejected login, invalid FTPS certificate; a path outside the server or project folder; insufficient server permissions. Otherwise the common errors about the project.

**Limits:** protected project files can't be written; the app does the transfer outside Linux directly from the computer's network; the Linux allowed-address rules don't apply to it, only the configured server sets the scope. The agent never gets the password or key.

<a id="remote-upload"></a>

## remote_upload

Uploads a project file to the remote server; overwrites an existing file.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `server` | text | yes | name of the project's remote server |
| `local_path` | text | yes | file in the project folder |
| `remote_path` | text | yes | file relative to the server folder |

**Returns:** The project, server, folder on the server (`remote_dir`) and local folder (`local_dir`), the number of files and bytes.

**Errors:** `unknown_server` when the project has no server with that name (another project's server can't be used); a server waiting for user confirmation; `unknown_host_key` with a fingerprint that only the user can confirm in the window; unreachable server, rejected login, invalid FTPS certificate; a path outside the server or project folder; insufficient server permissions. Otherwise the common errors about the project.

**Limits:** only with a server with read and upload permission; the file is uploaded under a temporary name and renamed only when complete; the app does the transfer outside Linux directly from the computer's network; the Linux allowed-address rules don't apply to it, only the configured server sets the scope. The agent never gets the password or key.

<a id="remote-sync"></a>

## remote_sync

Syncs a folder on the server with a project folder: uploads only changed files (by size and change time).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `server` | text | yes | name of the project's remote server |
| `local_dir` | text | no | project folder; empty is the whole project |
| `version` | text | no | version `v<N>` instead of `local_dir`; the project folder doesn't change; needs Linux |
| `remote_dir` | text | no | folder relative to the server folder |
| `dry_run` | yes/no | no | only say what would happen |

**Returns:** The project, server, folder on the server (`remote_dir`) and local folder (`local_dir`) and `result`: uploaded, number skipped, deleted (files and empty folders), errors and bytes.

**Errors:** `unknown_server` when the project has no server with that name (another project's server can't be used); a server waiting for user confirmation; `unknown_host_key` with a fingerprint that only the user can confirm in the window; unreachable server, rejected login, invalid FTPS certificate; a path outside the server or project folder; insufficient server permissions. Otherwise the common errors about the project.

**Limits:** only with a server with permission to read and upload (`read_write`); with `read` it ends with `permission_denied` before transferring anything; after uploading, it deletes in the target folder on the server all files and empty folders that are not in the source, no matter who created them; `dry_run` only lists them; the next call finishes an interrupted sync; `local_dir` and `version` together are an error; with `version`, a file's content decides when sizes are equal; the app does the transfer outside Linux directly from the computer's network; the Linux allowed-address rules don't apply to it, only the configured server sets the scope. The agent never gets the password or key.

<a id="remote-delete"></a>

## remote_delete

Deletes a file on the remote server.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `server` | text | yes | name of the project's remote server |
| `remote_path` | text | yes | file relative to the server folder |

**Returns:** The project, server, folder on the server (`remote_dir`) and local folder (`local_dir`) and `deleted: true`.

**Errors:** `unknown_server` when the project has no server with that name (another project's server can't be used); a server waiting for user confirmation; `unknown_host_key` with a fingerprint that only the user can confirm in the window; unreachable server, rejected login, invalid FTPS certificate; a path outside the server or project folder; insufficient server permissions. Otherwise the common errors about the project.

**Limits:** only with a server with the `read_write` permission; the app does the transfer outside Linux directly from the computer's network; the Linux allowed-address rules don't apply to it, only the configured server sets the scope. The agent never gets the password or key.

<a id="propose-remote-server"></a>

## propose_remote_server

Suggests a remote server for the project without a password. The user adds the password or key in the window and confirms the server; until then it can't be used.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `name` | text | yes | server name in the project |
| `protocol` | text | yes | `sftp` or `ftps` |
| `host` | text | yes | domain or address |
| `port` | number | no | default 22 (SFTP), 21 (FTPS) |
| `username` | text | yes | user on the server |
| `auth` | text | no | `password` (default) or `key` (SFTP only) |
| `remote_dir` | text | yes | absolute folder on the server that the agent can't get outside of |
| `permission` | text | no | `read` or `read_write` (default; uploading, overwriting and deleting) |

**Returns:** `{"status": "pending"}` with advice to ask the user to confirm.

**Errors:** invalid data (relative folder, key with FTPS, empty name). Otherwise the common errors about the project.

**Limits:** suggesting a server with the same name again changes it and requires new confirmation.

<a id="list-templates"></a>

## list_templates

Lists the project templates the user added in the window.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| – | | | |

**Returns:** `templates` with `template_id`, name, last version, source (`file` or `url`; never the link itself), size in bytes and time added.

**Errors:** none in particular.

**Limits:** only the user adds a template in the window; the agent can't add it.

<a id="check-template-update"></a>

## check_template_update

Checks whether the project template has a newer version. For a template from a link the app downloads the list of versions, for a template from a file it compares the accepted versions.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** the status (`status`):

| Status | Meaning and next step |
|---|---|
| `up_to_date` | the project has the newest version |
| `awaiting_user` | a new version waits for the user to confirm it in the window; the agent doesn't get the content of the changes yet, wait for the user |
| `migration_pending` | the user confirmed, a version is due to be applied; continue with `get_template_update` |
| `invalid_link` | the link of the template is no longer valid; the project doesn't change, the user pastes a new link |
| `unavailable` | the template source isn't answering right now; try later |
| `no_template` | the project wasn't created from a template |
| `template_removed` | the user removed the template from the list; there will be no further versions |

**Errors:** the common errors about the project.

**Limits:** the check also runs by itself every time the project is allowed. The agent never gets the link of the template.

<a id="get-template-update"></a>

## get_template_update

Returns the version of the template due to be applied. Works only after the user's confirmation (status `migration_pending`).

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |

**Returns:** the template, the applied version, the version due, its instructions (`boxmybot-migration.md`) and the files changed between the previous and this version, each with one kind:

| Kind | What to do with it |
|---|---|
| `added` | new in the template; create it |
| `removed` | dropped from the template; remove it unless the instructions or the user want otherwise |
| `unchanged_by_user` | the user hasn't changed it since the previous version; replace it with the new content |
| `changed_by_user` | the user changed it or it's missing; merge so that the user's changes aren't lost, and ask the user if unsure |
| `protected` | a protected file (for example `.vscode`); the app writes it itself after `complete_template_version`, only if the user confirmed it |

**Errors:** the common errors about the project; nothing to apply until the user confirms.

**Limits:** versions are applied one by one, always the lowest pending one.

<a id="read-template-file"></a>

## read_template_file

Reads a file of a stored version of the template, for example to merge it with the user's file.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `version` | text | yes | version of the template, also the previous (applied) one |
| `path` | text | yes | path of the file in the template |

**Returns:** the content of the file with the same rules as `read_file`.

**Errors:** the common errors about the project; unknown version or path.

**Limits:** only stored versions of the project's template; template description files and files outside the template are not returned.

<a id="complete-template-version"></a>

## complete_template_version

Reports that the version due is applied.

| Parameter | Type | Required | Meaning |
|---|---|---|---|
| `token` | text | yes | project token from `request_project` |
| `version` | text | yes | the version due |

**Returns:** the new applied version and what remains. The app writes the confirmed protected files of this version; a file the user changed stays unchanged and the user sees the difference in the project detail.

**Errors:** the common errors about the project; only the version due can be reported; the error says which one it is.

**Limits:** after the last version the project template is up to date. An application in progress survives a restart of the app and the removal of the permission.

<a id="get-template-prompt"></a>

## get_template_prompt (removed)

This tool no longer exists. A template is just a zip with the project files; instructions
for the agent are usually in the `AGENTS.md` file of a project from a template.

<a id="typical-tasks"></a>

## Typical tasks

The examples are from a real run of the app with the `web` project. Each call shows the tool
name and parameters, with the response below.

<a id="task-environment"></a>

### Finding out the environment

There's no dedicated tool for this yet; the agent asks with a command.

```text
list_projects {}

{"projects":[{"access":false,"name":"web"}]}
```

```text
request_project {"name": "web", "reason": "Upravím úvodní stránku webu."}

{"how_to_use":"pass this token as `token` in every call for this project; …","project":"web","status":"granted","token":"bmb_…"}
```

```text
run_command {"token": "bmb_…", "command": "python3 --version; uv --version; git --version"}

{"duration_seconds": 1.3, "exit_code": 0}
stdout:
Python 3.13.5
uv 0.14.0
git version 2.47.3
```

On the first command the response arrives only after Linux starts, usually in 10 to 25 seconds.

<a id="task-edit-file"></a>

### Reading and editing a file

```text
read_file {"token": "bmb_…", "path": "index.html"}

<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
{"first_line": 1, "total_lines": 5}
```

```text
edit_file {"token": "bmb_…", "path": "index.html",
           "old_text": "<h1>Vítejte</h1>", "new_text": "<h1>Vítejte v kavárně</h1>"}

Edited.
```

When the piece isn't in the file, nothing changes and the agent gets an error:

```text
old_text was not found, the file is unchanged; read the file and copy the exact text
```

<a id="task-python"></a>

### Python script

The project has a table `ceny.csv`. The agent writes a script and runs it:

```text
write_file {"token": "bmb_…", "path": "prumer.py",
            "content": "import csv\n\nwith open(\"ceny.csv\", encoding=\"utf-8\") as f:\n    ceny = [int(r[\"cena\"]) for r in csv.DictReader(f)]\nprint(\"Průměrná cena:\", sum(ceny) / len(ceny))\n"}

Written 163 bytes.
```

```text
run_command {"token": "bmb_…", "command": "python3 prumer.py"}

{"duration_seconds": 0.9, "exit_code": 0}
stdout:
Průměrná cena: 67.0
```

A Python package is downloaded without asking; the PyPI addresses are in the default list:

```text
run_command {"token": "bmb_…", "command": "uv venv ~/venv && uv pip install --python ~/venv requests"}
```

<a id="task-internet"></a>

### Asking for internet access

A command that needs an address that isn't allowed ends with an error, and the
`run_command` response has `blocked_connections` with the domain, port, protocol and reason.
The agent then calls `request_domain` with a reason. A request with Allow and Deny buttons
appears at the top of the app window, and a system notification arrives. After
it's allowed, the agent repeats the command.

<a id="task-web-server"></a>

### Web server in the background

```text
start_background_command {"token": "bmb_…", "command": "python3 -u -m http.server 8000"}

{"command_id": "c1"}
```

```text
run_command {"token": "bmb_…", "command": "sleep 10; curl -s http://localhost:8000/"}

{"duration_seconds": 10.7, "exit_code": 0}
stdout:
<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
```

```text
read_background_output {"token": "bmb_…", "command_id": "c1"}

{"next_offset": 121, "status": "running"}
Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...
127.0.0.1 - - [11/Dec/2026 12:20:59] "GET / HTTP/1.1" 200 -
```

```text
stop_background_command {"token": "bmb_…", "command_id": "c1"}

Stopped.
```

The agent finds out what the page looks like with the `take_screenshot` tool, and errors on it
with the `get_page_status` tool. The first time, the app offers to install the
Browser add-on for this.

<a id="task-save-version"></a>

### Saving a version

```text
init_git {"token": "bmb_…"}

created
```

The agent gives the author's name and e-mail directly in the command; otherwise the author will be
`BoxMyBot user`:

```text
run_command {"token": "bmb_…",
             "command": "git add -A && git -c user.name='Jana' -c user.email='jana@example.com' commit -q -m 'První verze webu' && git log --oneline"}

{"duration_seconds": 2.9, "exit_code": 0}
stdout:
a7ceae6 První verze webu
```

Without backup turned on, the version is saved only in the project folder; with backup, the agent sends it with the `git push` command.
