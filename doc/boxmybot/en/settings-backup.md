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
| app settings and the projects folder | project files (they have their own backup) |
| projects: folder name and link to their backup | GitHub access (connect it again after restoring) |
| allowed internet addresses and address sets | agent connections, Claude or Codex |
| remote servers, without passwords | nothing from the projects' Linux |
| added project templates and agreements to their licenses | |
| names of project secrets | |
| **only with a recovery code:** remote server passwords and keys and project secret values, encrypted | |

The app creates and manages the repository itself; the agent has no access to it. It isn't
shown among repositories that can be downloaded as a project. After each change the backup
is updated within 30 seconds. If that fails (e.g. without internet), Settings
shows it with the time of the last success, and the app tries again by itself.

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
  in any earlier backup. Change them: older backups stay in the repository
  history and the old code opens them.

Backups from other computers (see below) stay encrypted with the old code until
they back up again; the window lists them. After the code changes, another computer
stops backing up passwords and asks for the new code.

<a id="restore"></a>

## Restoring on a new computer

1. Install BoxMyBot and connect GitHub in the **GitHub backup** window.
2. The app offers **Restore from backup**. If there are several backups, choose which one.
3. Enter the recovery code: type it, paste it, or choose **Load QR
   picture** and select a photo of the printed page. Without a code, choose **Continue without
   code**.
4. The app offers the projects folder that the backup used
   (**Use this folder**), or you choose another one.

What happens:

- The app settings are taken over.
- Projects with a GitHub backup are downloaded. An existing folder isn't overwritten.
  Projects without a backup are restored only if their folder is on the computer;
  the window lists the others.
- Allowed addresses and remote servers **don't apply until you confirm them**
  in the project detail (all at once or selected ones).
- With the code, passwords and secrets are restored. **Without the code** (or with a wrong code)
  the window lists the passwords and secrets to enter again manually in the project
  detail.
- Project templates and agreements to their licenses are restored too.

The restored computer then backs up to the backup it was restored from.

<a id="more"></a>

## Several backups and computers

By default there is one backup, **Main backup**, which all your
computers back up to. The state of the computer that backed up last always applies; older states
stay in the repository history.

If you want each computer separately, in **Settings → Settings backup** choose
**Create another backup**, enter a name (at most 60 characters, different from the others)
and choose **Create**. This computer then backs up to it. In the **Back up
to** list you can switch the computer to another backup.

When you turn on backup on another computer and a backup already exists, the app:

- uses it if there is one backup, and asks which one if there are several;
- warns that another computer has already backed up to it and the backups will
  overwrite each other; it turns backup on only after you confirm;
- for password backup, asks for the **existing** recovery code and doesn't create a new one.

<a id="turn-off"></a>

## Turning off and deleting the repository

In **Settings → Settings backup** choose **Turn off backup**. The app stops
backing up and forgets the password key. The repository on GitHub stays with its history,
in which the passwords are still encrypted.

Delete the repository on GitHub: open the `boxmybot-settings` repository (possibly
with a number), **Settings**, at the bottom **Danger zone → Delete this repository**.

Disconnecting GitHub pauses the backup.
