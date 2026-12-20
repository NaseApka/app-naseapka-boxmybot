# Eigenes Benutzerkonto

BoxMyBot lässt den Agenten nur an den Projektordner und führt seine Befehle
in einem getrennten Linux aus. Wer die eigenen Daten bestmöglich vom Agenten trennen will, kann
BoxMyBot in einem **eigenen Benutzerkonto** nutzen. Dann sieht der Agent nichts
aus Ihrem normalen Konto, selbst bei einem Fehler in der App.

Im normalen Konto ist die Arbeit bequemer, im eigenen sicherer. Die Wahl bietet der
Startbildschirm beim ersten Start: Die Schaltfläche **Ich will ein eigenes Konto** zeigt einen
Text, den Sie in Claude oder einen anderen KI-Assistenten kopieren. Dieser führt Sie durch
das Anlegen des Kontos und die Installation von BoxMyBot darin. Zum Schluss entfernen Sie
BoxMyBot aus dem ursprünglichen Konto mit **BoxMyBot aus diesem Konto entfernen**.

<a id="rules"></a>

## Regeln für das eigene Konto

- **Konto ohne Administratorrechte.** Legen Sie ein normales (Standard-)Konto an, kein Administratorkonto.
  BoxMyBot braucht keine Administratorrechte.
- **Melden Sie sich darin nicht bei Ihren Konten an.** Verbinden Sie weder OneDrive, iCloud,
  Google Drive noch andere Cloudspeicher und melden Sie sich im Browser nicht
  bei E-Mail, Bank oder sozialen Netzwerken an. Was nicht im Konto ist, erreicht
  der Agent nicht.
- **Geben Sie das Administratorpasswort nicht ohne klaren Grund ein.** Erscheint im eigenen
  Konto eine Abfrage nach dem Administratorpasswort und wissen Sie nicht genau warum, brechen Sie ab.
  Installation und normale Arbeit mit BoxMyBot brauchen es nicht.
- **In das Konto gehört nur, woran der Agent arbeitet.** Kopieren Sie die Projektdateien
  hinein; die Originale bleiben in Ihrem normalen Konto.

<a id="setup-again"></a>

## Was im neuen Konto neu einzurichten ist

Jedes Konto hat eigene Einstellungen. Im eigenen Konto also erneut:

- die Agenten-App installieren und verbinden, also Claude oder
  ChatGPT/Codex, und sich anmelden ([Verbindung mit Claude und
  Codex](connecting-agents.md));
- GitHub verbinden, wenn Sie Projekte sichern wollen.

<a id="windows"></a>

## Windows

**Konto anlegen:** Einstellungen → Konten → Andere Benutzer → Konto hinzufügen. Sie können
ein Konto ohne Microsoft-Konto anlegen (Option „Ich kenne die Anmeldeinformationen für diese Person nicht“
und dann „Benutzer ohne Microsoft-Konto hinzufügen“). Lassen Sie als Kontotyp **Standardbenutzer**.

**Zwischen Konten wechseln:** Startmenü → Kontosymbol → Name des anderen Kontos.
Programme im ursprünglichen Konto laufen dabei weiter. Zurück geht es genauso.

<a id="macos"></a>

## Mac

**Konto anlegen:** Systemeinstellungen → Benutzer:innen & Gruppen → Benutzer:in hinzufügen.
Lassen Sie als Kontotyp **Standard**. Melden Sie sich im neuen Konto nicht bei iCloud an.

**Zwischen Konten wechseln:** Schalten Sie in Systemeinstellungen → Kontrollzentrum
**Schneller Benutzerwechsel** ein; dann wählen Sie das Konto in der Menüleiste.

<a id="linux"></a>

## Linux (Ubuntu)

**Konto anlegen:** Einstellungen → System → Benutzer → Benutzer hinzufügen. Lassen Sie als
Kontotyp **Standard**, nicht Administrator.

**Zwischen Konten wechseln:** Menü oben rechts → Ein/Aus-Schalter → Benutzer
wechseln.

<a id="what-it-does-not-protect"></a>

## Was die Trennung nicht schützt

Ein eigenes Konto trennt Dateien und Einstellungen der einzelnen Konten. Es schützt nicht:

- **gemeinsame Ordner**, die allen Konten zugänglich sind, z. B. Öffentlich oder Freigegeben;
- **externe Festplatten und USB-Sticks**, die meist von jedem Konto erreichbar sind;
- **Dienste auf dem Computer**, etwa einen gemeinsamen Drucker, eine Datenbank oder ein anderes
  Programm, das im lokalen Netz lauscht;
- **Dateien, die Sie selbst in das Konto kopieren.**
