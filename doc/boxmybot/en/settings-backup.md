# Settings and password backup

Settings backup saves the app settings, the project list and their permissions to a
**private repository on your GitHub**. Passwords and secrets are
saved there only encrypted with a recovery code. On a new computer you can then
restore the app with everything you set up in it.

This is different from project backup: each project's files are backed up to
its own repository (the **GitHub backup** window).

<a id="what"></a>

## What is and isn't backed up

| Backed up | Not backed up |
|---|---|
| app settings (appearance, language, memory for Linux, checking for new versions) | project files (they have their own backup) |
| projects: folder name and link to their backup | GitHub access (connect it again after restoring) |
| allowed internet addresses and address sets | agent connections, Claude or Codex |
| remote servers, without passwords | nothing from the projects' Linux |
| added project templates (last version), for projects their template and applied version | |
| names of project secrets | |
| for each computer: its name, its projects folder and which projects are on it | |
| **only with a recovery code:** remote server passwords and keys, project secret values, template links and browser profiles, encrypted | |

The app creates and manages the repository itself; the agent has no access to it. It isn't
shown among repositories that can be downloaded as a project. After each change the backup
is updated within 30 seconds. Settings shows "Backed up" with the time, "Waiting to be sent",
or an error. If sending fails (e.g. without internet), the app tries again by itself after
1, 5 and then every 30 minutes, and with every further change.

<a id="turn-on"></a>

## Turning on

1. Connect GitHub in the **GitHub backup** window.
2. The app offers settings backup once. Check **I agree to back up
   settings** and choose **Turn on backup**. You can postpone the offer with
   **Not now** and turn on backup later in **Settings → Settings backup**.

This backs up everything except passwords and secrets. For those you need a recovery code.

<a id="code"></a>

## Recovery code

> **Warning:** anyone who gets the recovery code **and** access to your GitHub can read
> the backed-up passwords. So turn on two-factor authentication on GitHub and for your
> e-mail.

1. In **Settings → Password backup** choose **Create recovery code**. The code has
   25 characters in five groups, e.g. `7K3QD-…`.
2. Keep it in one or both ways:
   - **Print page**: the app saves a page with the code
     and a QR code to Downloads and opens it in the browser for printing;
   - **Open in e-mail**: prepares an e-mail with the code that you send to yourself
     (or **Copy message text**, **Save page with code as file**).
     The app doesn't send anything itself.
3. Enter the code back into the window (type it from paper or paste it from the e-mail)
   and choose **Confirm**. Only then do passwords start being backed up.

The code is created only on your computer. NašeApka doesn't know it and can't send it again.
Keep it somewhere other than the computer you're backing up, for example printed
at home. The app has no master password; the code is the only key to the backed-up passwords.

When you type the code, letter case, spaces and hyphens don't matter.
The app detects a typo in one character or two swapped neighboring characters and says which
group it's in.

<a id="lost-or-leaked"></a>

## Lost or leaked code

In **Settings → Password backup**:

- **Replace lost code**: a new code is created, which you keep and confirm
  the same way as the first one. Further backups are encrypted only with the new code.
- **Code leaked**: in addition, the window lists all passwords and secrets that were
  in any earlier backup, and all browser profiles that were ever in it. Change the
  passwords and sign out of services in the profiles: older backups stay in the
  repository history and the old code opens them.

The app re-encrypts the passwords and profiles in the backup with the new code right away.
Your other computers then stop backing up passwords and profiles and ask for the new code
in Settings; they keep synchronizing the other settings.

<a id="restore"></a>

## Restoring on a new computer

1. Install BoxMyBot, choose the projects folder and connect GitHub in the
   **GitHub backup** window.
2. The app offers **Restore from backup** with the list of projects in the backup.
   Tick the ones to download to this computer; all are ticked at first.
3. Enter the recovery code: type it, paste it, or choose **Load QR picture**
   and select a photo of the printed page. Without the code choose **Continue without code**.

What happens:

- The shared app settings and project templates are taken over. The projects folder
  stays the one you chose; settings of other computers are not taken over.
- Ticked projects with a backup on GitHub are downloaded. An existing folder isn't
  overwritten. Projects without a backup are only connected to a folder of the same
  name that is already on the computer; the window lists the others.
- Projects you didn't tick stay in the backup. Download them later with
  **Download project from backup** in the list of projects.
- Allowed addresses and remote servers of restored projects **don't apply until you
  confirm them** in the project detail (all at once or selected ones).
- With the code, passwords, secrets and browser profiles are restored (not attached to a
  project; services may ask you to sign in again). **Without the code** (or with a wrong
  code) the window lists the passwords and secrets to enter again by hand in the project
  detail, and profiles aren't restored.

The restored computer then joins the backup as another computer (see below).

<a id="more"></a>

## More computers

The backup has three parts:

- **computer settings**: the name of the computer, its projects folder, which projects are
  downloaded on it and which projects browser profiles are attached to. Only this computer
  writes them; the others only show its name and time;
- **shared app settings**: app settings, templates and browser profiles;
- **shared project settings**: allowed addresses and sets, remote servers, names and values
  of secrets, the link to the project's backup and the project template with the applied version. A project downloaded on another computer thus gets offers of further template versions. A move to a new version in progress belongs only to the computer where it started.

The shared settings are the same on all your computers. The app reads them at start, then
every minute and before every write, and merges them item by item: if you add an address on
one computer and a template on another, both stay. When the same item changes on two
computers, the newer change wins and the other computer shows a notice, for example: "The
item Appearance was changed on the computer Notebook. Your value (dark) was overwritten."
For passwords and secrets the value isn't shown. A deleted item doesn't come back from
another computer's older state.

A template from a link is restored without the recovery code only with its zip; the window then asks you to paste the link again.

Allowed addresses and servers that come from another computer apply at once. Synchronizing
never downloads or deletes projects and never changes the projects folder. A project that
isn't on this computer stays in the backup for download.

When you turn the backup on on another computer and a backup already exists, the app uses it
and merges the computer's settings with it; for items already in the backup, the backup wins.
For the password backup the app wants the **existing** recovery code and doesn't create a new
one. In **Settings → Settings backup** you see all computers backing up into the backup and
when they last did.

<a id="turn-off"></a>

## Turning off and deleting the repository

In **Settings → Settings backup** choose **Turn off backup**. The app stops
backing up and forgets the password key. The repository on GitHub stays with its history,
in which the passwords are still encrypted.

Delete the repository on GitHub: open the `boxmybot-settings` repository (possibly
with a number), **Settings**, at the bottom **Danger zone → Delete this repository**.

Disconnecting GitHub pauses the backup.
