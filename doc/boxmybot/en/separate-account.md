# Separate computer account

BoxMyBot gives the agent access only to the projects folder and runs its commands
in a separate Linux. If you want your data as separate from the agent as possible, you can
use BoxMyBot in a **separate computer account**. The agent then can't see anything
from your regular account, even if there were a bug in the app.

Your regular account is more convenient, a separate one is safer. The choice is offered on
the welcome screen at first start: the **I want a separate account** button shows
text that you copy into Claude or another AI assistant. It will guide you through
creating the account and installing BoxMyBot in it. Finally, remove BoxMyBot from the original
account with the **Remove BoxMyBot from this account** button.

<a id="rules"></a>

## Rules for the separate account

- **An account without administrator rights.** Create a regular (standard) account, not an administrator.
  BoxMyBot doesn't need administrator rights.
- **Don't sign in to your accounts in it.** Don't connect OneDrive, iCloud,
  Google Drive or other cloud storage, and don't sign in in the browser
  to your e-mail, bank or social networks. The agent can't reach what isn't
  in the account.
- **Don't enter the administrator password without a clear reason.** If a request for the
  administrator password appears in the separate account and you don't know exactly why, cancel it.
  Neither installation nor normal work with BoxMyBot needs it.
- **Only what the agent works on belongs in the account.** Copy the project files
  into it; keep the originals in your regular account.

<a id="setup-again"></a>

## What to set up again in the new account

Each account has its own settings. So in the separate account you again:

- install and connect the agent app, that is Claude or
  ChatGPT/Codex, and sign in to it ([Connecting Claude and
  Codex](connecting-agents.md));
- connect GitHub if you want to back up projects.

<a id="windows"></a>

## Windows

**Creating the account:** Settings → Accounts → Other users → Add account. You can
create an account without a Microsoft account (option “I don't have this person's sign-in information”
and then “Add a user without a Microsoft account”). Leave the account type as **Standard
User**.

**Switching between accounts:** Start menu → account icon → the other account's name.
Programs in the original account keep running. You switch back the same way.

<a id="macos"></a>

## Mac

**Creating the account:** System Settings → Users & Groups → Add User.
Leave the account type as **Standard**. Don't sign in to iCloud in the new account.

**Switching between accounts:** in System Settings → Control Center turn on
**Fast User Switching**; then choose the account from the menu bar.

<a id="linux"></a>

## Linux (Ubuntu)

**Creating the account:** Settings → System → Users → Add User. Leave the account
type as **Standard**, not Administrator.

**Switching between accounts:** menu in the top right corner → power button → Switch
User.

<a id="what-it-does-not-protect"></a>

## What separation doesn't protect

A separate account separates the files and settings of individual accounts. It doesn't protect:

- **shared folders** available to all accounts, for example Public or Shared;
- **external drives and USB flash drives**, which are usually accessible from any account;
- **services running on the computer**, such as a shared printer, a database or another
  program listening on the local network;
- **files you copy into the account yourself.**
