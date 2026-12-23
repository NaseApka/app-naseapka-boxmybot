# BoxMyBot

App version: 0.1.1

BoxMyBot lets an artificial intelligence agent, such as Claude or ChatGPT/Codex,
access only one folder on your computer. The agent's commands run separately in a small Linux.

This documentation describes what the app really does in this version. What is planned
but can't be used yet is marked **Not working yet**.

> **Status of this version:** the app is in development. It hasn't been fully tested
> on a real Windows computer or on a clean Mac.

<a id="contents"></a>

## Contents

- [Feature overview](features.md)
- [What the app can and can't do](capabilities.md)
- [Installing and uninstalling](installation.md)
- [Separate computer account](separate-account.md)
- [Connecting Claude and Codex](connecting-agents.md)
- [Project templates](project-templates.md)
- [Settings and password backup](settings-backup.md)
- [MCP interface: all tools and typical tasks](mcp-interface.md)
- [Limitations and known issues](limitations.md)

<a id="problem"></a>

## What problem the app solves

An agent such as Claude or Codex is most useful when it can
work with your files and run programs. On a regular Windows computer
or Mac, though, that means giving it the whole computer: documents,
photos, passwords in files and system settings. One misunderstood
instruction is enough to cause damage far from what you were working on.

BoxMyBot gives the agent only what it needs for the work: **one folder** that
you choose, and a **separate small Linux** where it runs commands. It can't see
the rest of the computer through the app.

<a id="who-it-is-for"></a>

## Who it is for

For anyone who wants to work with an agent on their own files without
opening the whole computer to it. You don't need to be a programmer or know Linux;
the agent runs the commands in it. The app isn't tied to one course or one kind of work.

<a id="comparison"></a>

## How the work differs

| | Agent directly on the computer | Agent with BoxMyBot |
|---|---|---|
| Files | depending on its settings, even the whole computer | only subfolders of the folder you chose |
| Commands | run directly in Windows or on the Mac | run in a separate Linux |
| Tools like Python | are installed on the computer | are already in Linux |
| Internet for commands | unrestricted | only allowed addresses |
| Speed | full | commands are noticeably slower |

BoxMyBot watches only what the agent does through it. What else the agent may do is set
in the agent itself.

<a id="glossary"></a>

## Glossary

- **Agent** — an artificial intelligence program that carries out steps by itself: Claude,
  ChatGPT/Codex and similar.
- **MCP** — an agreed way for an agent to use other programs. BoxMyBot is
  such a program and offers its tools to the agent.
- **Tool** — one thing the agent can ask the app to do, for example read
  a file.
- **Projects folder** — the folder you choose at first start.
- **Project** — each folder directly inside the projects folder.
- **Linux** — a small system running inside the app. The agent runs commands in it.
- **Project home** — a place in Linux for the project's helper files. Your files
  aren't in it.
- **Background command** — a command that keeps running while the agent does something else,
  for example a web server.
- **Git** — a program that saves versions of files so you can go back.
