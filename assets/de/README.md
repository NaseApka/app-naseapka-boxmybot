![BoxMyBot](../media/banner.png)

[🇬🇧 English](../../README.md) · [🇨🇿 Čeština](../cs/README.md) · 🇩🇪 **Deutsch** · [🇫🇷 Français](../fr/README.md) · [🇪🇸 Español](../es/README.md) · [🇵🇱 Polski](../pl/README.md) · [🇮🇹 Italiano](../it/README.md) · [🇵🇹 Português](../pt/README.md)

Installation: [Windows](#install-windows) · [Mac](#install-macos) · [Linux](#install-linux) | [Website](https://boxmybot.com/de/)

**Eine einheitliche Umgebung für Menschen, die mit KI arbeiten möchten, aber keine
Programmierer oder Administratoren sind. Chatbots führen darin potenziell
gefährliche Vorgänge getrennt von Ihrem Computer und Ihren Daten aus und kommen
nur dorthin, wohin Sie sie lassen.**

✅ Funktioniert mit OpenAI (ChatGPT/Codex) und Anthropic (Claude), in den Desktop-Versionen<br>
✅ Funktioniert unter Windows, Mac und Linux<br>
✅ Funktioniert auch als normaler Benutzer ohne Administratorrechte<br>
✅ Versucht, bewährte Verfahren der Softwareentwicklung anzuwenden:<br>
&emsp;&ensp;• eine getrennte Umgebung für jedes Projekt<br>
&emsp;&ensp;• Versionen in Git<br>
&emsp;&ensp;• Sicherung auf GitHub<br>
&emsp;&ensp;• Passwörter im Schlüsselbund des Systems<br>
✅ Hat dokumentierte Eigenschaften und Einschränkungen<br>
✅ Ändert seine Grundsätze im Lauf der Zeit nicht, und wenn doch, wird deutlich darauf hingewiesen<br>
✅ Hat offenen Quellcode, sodass Sie selbst überprüfen können, wie es funktioniert

**Wofür ist es gut?**

BoxMyBot entstand, als ich Schulungen zur Entwicklung von Webseiten geben wollte
und dafür 15 verschiedene Versionen von Anleitungen für unterschiedliche
Betriebssysteme und KI-Anbieter brauchte. Jetzt genügt es, einen
Desktop-Chatbot zu installieren und BoxMyBot zu starten. Von da an läuft die
ganze Schulung für alle gleich, und ich muss nicht von Computer zu Computer
gehen und herausfinden, warum bei dem einen etwas funktioniert und bei dem
anderen nicht.

Für die Teilnehmenden funktioniert die Umgebung auch nach der Schulung weiter. Und wenn der alte Computer
ausgedient hat oder sie auf einen neuen umziehen müssen, können sie darauf ihre Projekte und Einstellungen
aus der Sicherung auf GitHub recht einfach wiederherstellen.

**Wofür ist es nicht gut?**

❌ Nicht geeignet für fortgeschrittene Nutzer, für die es bessere Sandbox-Lösungen gibt<br>
❌ Nicht geeignet für eine Sandbox mit höherer Leistung, dafür ist eine andere Form der Virtualisierung besser<br>
❌ Überwacht nicht, was der Chatbot außerhalb von BoxMyBot tut<br>
❌ Schützt nicht vor sehr raffinierten Angriffen<br>
❌ Schützt die Dateien im Projekt nicht, der Chatbot kann sie überschreiben und löschen<br>
❌ Schützt nicht vor den Folgen Ihrer eigenen Entscheidungen

**Was ist geplant?**

🔜 Arbeit mit Video (Schnitt, Untertitel)<br>
🔜 Arbeit mit Fotos und Grafiken<br>
🔜 Arbeit mit Office-Dokumenten (Texte, Tabellen, Präsentationen)<br>
🔜 Anbindung an ein E-Mail-Postfach<br>
🔜 Anbindung an Marketing-Werkzeuge (E-Mail-Marketing, soziale Netzwerke, Besucherzahlen der Website)<br>
🔜 Regelmäßige Aufgaben, die sich von selbst starten<br>
🔜 Unterstützung weiterer Chatbots (z. B. Google Gemini)<br>
🔜 Arbeit aus der Ferne: ein Web-Chatbot, der mit BoxMyBot auf Ihrem Computer verbunden ist

---

- [Beschreibung](#description)
- [Architektur](#architecture)
    - [Windows](#architecture-windows)
    - [Mac](#architecture-macos)
    - [Linux](#architecture-linux)
- [Installation](#install)
    - [Windows](#install-windows)
    - [Mac](#install-macos)
    - [Linux](#install-linux)
    - [Herkunft des Pakets überprüfen](#verify-package)
    - [Wenn das Antivirenprogramm die App blockiert](#antivirus)
    - [Deinstallation](#uninstall)
- [Entwicklung](#development)
    - [Build](#build)
    - [Starten und Prüfungen](#run-and-check)
- [Lizenz](#license)

<a id="description"></a>

## Beschreibung

BoxMyBot ermöglicht es, KI sicher für Programmierung, Datenverarbeitung und
ähnliche Arbeiten zu nutzen. Der Chatbot, den wir im Folgenden Agent nennen,
bekommt nur die Ordner, die Sie auswählen, und nur die Internetadressen, die Sie
ihm erlauben. Für alles Weitere muss er um Erlaubnis bitten. Befehle führt er in
einer isolierten Umgebung aus.

<a id="your-part"></a>

### Was von Ihnen erwartet wird

Damit BoxMyBot Ihnen hilft und Ihre Daten sicher bleiben, braucht es von Ihnen
Folgendes:

- **Legen Sie in ein Projekt Kopien, nicht die einzigen Originale, und speichern
  Sie laufend Versionen (Git).** Die App hilft Ihnen beim Speichern von
  Versionen. Eine gespeicherte Version lässt sich immer wiederherstellen. Was
  seit der letzten gespeicherten Version entstanden ist, können Sie verlieren,
  wenn der Agent es überschreibt oder löscht. Das betrifft aber nur den Ordner,
  den Sie ihm zugänglich gemacht haben; der Rest des Computers bleibt unberührt.
- **Überlegen Sie, wohin Sie den Agenten lassen.** Die App macht ihm nur das
  zugänglich, was Sie auswählen, wählen Sie also mit Bedacht. Wenn Sie
  unsicher sind, lassen Sie sich beraten.
- **Bedenken Sie, dass BoxMyBot nur überwacht, was der Agent über BoxMyBot
  tut.** Was er sonst darf, wird direkt im Agenten eingestellt.

<a id="responsibility"></a>

### Wer wofür verantwortlich ist

Wenn Sie BoxMyBot nach der Anleitung verwenden, ist die App so konzipiert, dass
der Agent von sich aus die Grenzen nicht überschreitet, die sie überwacht. Für die
Folgen Ihrer eigenen Entscheidungen sind Sie verantwortlich: zum Beispiel, wenn
Sie dem Agenten weitere Internetadressen erlauben, ihn außerhalb der App
arbeiten lassen, ihm andere Erweiterungen hinzufügen, mit fremdem Code arbeiten
oder etwas starten oder öffnen, was der Agent erstellt hat.

BoxMyBot ist ein offenes Projekt, das wir kostenlos zur Verfügung stellen. Wir
tun, was wir können, damit es zuverlässig und sicher funktioniert, stellen es
aber ohne Gewähr bereit. Einzelheiten stehen in der [Lizenz](#license).

<a id="architecture"></a>

## Architektur

<a id="security-layers"></a>

### Sicherheit ist wie ein Oger … äh, eine Zwiebel

<img src="../media/security-layers.png" alt="Oger mit der Aufschrift „Layers!“" width="224">

Bewährt ist es, die Abwehr gegen Angriffe in Schichten aufzubauen: Wenn eine
versagt, kann die nächste den Angriff noch aufhalten. BoxMyBot hält sich deshalb
an diese Grundsätze:

- **Dinge voneinander trennen.** Die Befehle des Agenten laufen nicht direkt auf
  Ihrem Computer, sondern abseits davon, in einer virtuellen Maschine mit Linux.
  Jedes Projekt hat darin einen eigenen Benutzer.
- **Was nicht erlaubt ist, ist verboten.** Der Agent kommt nur in Projekte, die
  Sie ihm erlauben, und Befehle erreichen nur erlaubte Internetadressen. Ohne
  Nachfrage sind nur Pakete für Python und Debian verfügbar.
- **Nur die nötigsten Rechte vergeben.** Die App braucht keine
  Administratorrechte. Den Zugriff des Agenten auf ein Projekt können Sie
  jederzeit entziehen, und nach 7 Tagen ohne Nutzung läuft er von selbst ab.
- **Passwörter beiseitehalten.** Sie liegen im Schlüsselbund des Systems, auf
  einem Mac in einer Datei, die mit einem Schlüssel aus dem Schlüsselbund
  verschlüsselt ist. Auf der Festplatte liegen sie nie in lesbarer Form.
- **Wissen, was passiert ist.** Die App protokolliert, was der Agent getan hat und
  was sie ihm verboten hat. Die Protokolle bleiben auf Ihrem Computer und
  enthalten weder Passwörter noch Dateiinhalte.

<a id="architecture-windows"></a>

### Windows

![Isolationsschichten unter Windows: ein Computer mit meinem Konto, darin die Desktop-App ChatGPT / Claude und meine Daten. ChatGPT / Claude ist über MCP mit BoxMyBot verbunden. In BoxMyBot läuft in der Windows-Isolation (AppContainer) eine virtuelle Maschine (QEMU) mit Linux (Debian). Linux bietet Python, eine Shell, Git, ImageMagick, curl, jq und Standard-Linux-Werkzeuge; der Projektbenutzer hat dort einen Projektordner und führt Befehle aus, die mit dem Projektordner arbeiten. Der Projektordner erreicht über die Firewall von BoxMyBot die Projektdaten in meinen Daten, die Befehle erreichen über die Firewall das Internet. Linux bietet auf Anfrage ein Browser-Add-on (Chromium). Neben der virtuellen Maschine bietet BoxMyBot Git (GitHub) und das Kopieren auf Server (SFTP, FTPS).](../media/isolation-layers-windows.de.svg)

<a id="architecture-macos"></a>

### Mac

![Isolationsschichten auf dem Mac: ein Computer mit meinem Konto, darin die Desktop-App ChatGPT / Claude und meine Daten. ChatGPT / Claude ist über MCP mit BoxMyBot verbunden. In BoxMyBot läuft eine virtuelle Maschine (Virtualization.framework) mit Linux (Debian). Linux bietet Python, eine Shell, Git, ImageMagick, curl, jq und Standard-Linux-Werkzeuge; der Projektbenutzer hat dort einen Projektordner und führt Befehle aus, die mit dem Projektordner arbeiten. Der Projektordner erreicht über die Firewall von BoxMyBot die Projektdaten in meinen Daten, die Befehle erreichen über die Firewall das Internet. Linux bietet auf Anfrage ein Browser-Add-on (Chromium). Neben der virtuellen Maschine bietet BoxMyBot Git (GitHub) und das Kopieren auf Server (SFTP, FTPS).](../media/isolation-layers-macos.de.svg)

<a id="architecture-linux"></a>

### Linux

![Isolationsschichten unter Linux: ein Computer mit meinem Konto, darin die Desktop-App ChatGPT / Claude und meine Daten. ChatGPT / Claude ist über MCP mit BoxMyBot verbunden. In BoxMyBot läuft in der Linux-Isolation (Landlock, seccomp) eine virtuelle Maschine (QEMU, KVM) mit Linux (Debian). Linux bietet Python, eine Shell, Git, ImageMagick, curl, jq und Standard-Linux-Werkzeuge; der Projektbenutzer hat dort einen Projektordner und führt Befehle aus, die mit dem Projektordner arbeiten. Der Projektordner erreicht über die Firewall von BoxMyBot die Projektdaten in meinen Daten, die Befehle erreichen über die Firewall das Internet. Linux bietet auf Anfrage ein Browser-Add-on (Chromium). Neben der virtuellen Maschine bietet BoxMyBot Git (GitHub) und das Kopieren auf Server (SFTP, FTPS).](../media/isolation-layers-linux.de.svg)

<a id="install"></a>

## Installation

Ob Ihr Computer die Anforderungen erfüllt, müssen Sie nicht selbst
herausfinden. Der Installationsbefehl prüft das, noch bevor er die App
herunterlädt. Wenn etwas nicht erfüllt ist, gibt er aus, was, und fragt, ob
fortgefahren werden soll. Auf einem nicht unterstützten System oder Prozessor
kann nicht fortgefahren werden.

Wenn die Installation fehlschlägt, zeigt sie den Schritt und den Fehlercode an,
zum Beispiel „Schritt download-package, Code download-failed“. Schreiben Sie
beides ab und schicken Sie es uns an podpora@naseapka.cz.

<a id="install-windows"></a>

### Installation unter Windows

Öffnen Sie PowerShell und führen Sie aus:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

Voraussetzungen: Windows 10 (Build 17763 oder neuer) oder 11 auf x86-64,
Windows 11 auf ARM; 8 GB Arbeitsspeicher und 4 logische Prozessoren.

Die Installation braucht keine Administratorrechte, und Sie finden die App im Startmenü.

Weder das Installationsprogramm noch das Programm sind digital signiert, deshalb kann Windows das blaue Fenster „Der Computer wurde durch Windows geschützt“ anzeigen. Klicken Sie in diesem Fall auf **Weitere Informationen** und dann auf **Trotzdem ausführen**. Wenn die Funktion Smart App Control die App blockiert, lässt sich darin keine Ausnahme für ein einzelnes Programm festlegen. Schalten Sie sie nicht aus und schreiben Sie uns an podpora@naseapka.cz.

**Windows 10** wird nur mit aktivierten erweiterten Sicherheitsupdates (ESU)
und längstens bis zum 12. Oktober 2027 unterstützt. Wie Sie ESU aktivieren, beschreibt
[Microsoft](https://learn.microsoft.com/windows/whats-new/extended-security-updates).

<a id="install-macos"></a>

### Installation auf dem Mac

Öffnen Sie das Terminal und führen Sie aus:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Voraussetzungen: ein Mac mit Apple-Prozessor, macOS 15 oder neuer; 8 GB
Arbeitsspeicher und 4 logische Prozessoren. Die App wird ohne
Administratorpasswort in `~/Applications` installiert.

Wenn macOS die App blockiert, öffnen Sie **Systemeinstellungen → Datenschutz & Sicherheit**, suchen Sie unten die Meldung zu dieser App und klicken Sie auf **Trotzdem öffnen**. Der Mac verlangt eventuell ein Administratorpasswort. Wenn das nicht hilft, schreiben Sie uns an podpora@naseapka.cz.

<a id="install-linux"></a>

### Installation unter Linux

Öffnen Sie ein Terminal und führen Sie aus:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Voraussetzungen: Linux auf x86-64; 8 GB Arbeitsspeicher und 4 logische
Prozessoren. Wir prüfen es unter Ubuntu 26.04 LTS. Auf anderen Distributionen und
Versionen kann es auch funktionieren, das garantieren wir aber nicht. Wenn Sie
es auf einem anderen System betreiben oder uns bei der Überprüfung helfen
möchten, sagen Sie uns Bescheid. Die App wird ohne
Administratorrechte in `~/.local/lib/boxmybot/` installiert und erscheint in der Liste der Anwendungen.

<a id="verify-package"></a>

### Herkunft des Pakets überprüfen

GitHub veröffentlicht zu jedem Paket eine Bestätigung, dass es aus dem
öffentlichen Quellcode der App entstanden ist. Ein heruntergeladenes Paket
überprüfen Sie mit [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify <Datei> --repo NaseApka/app-naseapka-boxmybot
```

<a id="antivirus"></a>

### Wenn das Antivirenprogramm die App blockiert

Schalten Sie das Antivirenprogramm nicht aus. Erlauben Sie darin nur den Ordner
von BoxMyBot, und zwar erst, nachdem Sie überprüft haben, dass die Datei wirklich
von uns stammt. Eine KI kann Sie dabei anleiten, wenn Sie ihr diesen Text
schicken. Ergänzen Sie die Angaben in Klammern:

> Ich habe das Programm BoxMyBot der Firma NašeApka, Version (ergänzen), in den
> Ordner (ergänzen) installiert. Mein Antivirenprogramm (Namen ergänzen) blockiert
> die Datei (ergänzen). Die SHA-256-Prüfsummen aller Dateien stehen in der
> Beschreibung des Releases unter
> https://github.com/NaseApka/app-naseapka-boxmybot/releases. Schreib mir Schritt
> für Schritt, wie ich zuerst überprüfe, ob die Datei auf meiner Festplatte
> dieselbe Prüfsumme hat wie im Release meiner Version. Nur wenn sie
> übereinstimmt, rate mir, wie ich im Antivirenprogramm nur den Ordner von
> BoxMyBot erlaube und wie ich dem Hersteller des Antivirenprogramms einen
> Fehlalarm melde. Ich möchte das Antivirenprogramm nicht ausschalten.

Der Ordner ist unter Windows `%LOCALAPPDATA%\Programs\boxmybot`, auf dem Mac
`~/Applications/boxmybot.app` und unter Linux `~/.local/lib/boxmybot/`.

<a id="uninstall"></a>

### Deinstallation

- **Windows:** Einstellungen → Apps → Installierte Apps (unter Windows 10
  **Apps & Features**), suchen Sie BoxMyBot und wählen Sie **Deinstallieren**.
- **Mac und Linux:** Klicken Sie in den Einstellungen der App auf **BoxMyBot
  deinstallieren**. Auf dem Mac genügt es nicht, die App in
  den Papierkorb zu verschieben, auf dem Computer blieben Daten und
  Zugangsdaten zurück.

Gespeicherte Zugangsdaten und Geheimnisse werden immer gelöscht. Die
Einstellungen und Daten der App werden nur gelöscht, wenn Sie das bei der
Deinstallation ankreuzen. Die Ordner mit Ihren Projekten bleiben immer erhalten.

Die Verbindung zum Agenten entfernen Sie selbst:

- **Anthropic (Claude):** Öffnen Sie in den Einstellungen der Anwendung die Erweiterungen und entfernen Sie BoxMyBot.
- **OpenAI (ChatGPT/Codex):** Löschen Sie in der Datei `config.toml` (unter Windows
  `%USERPROFILE%\.codex\`, auf dem Mac und unter Linux `~/.codex/`) den Abschnitt `mcp_servers`, der zu BoxMyBot gehört.

<a id="development"></a>

## Entwicklung

Die ganze App ist mithilfe von KI geschrieben. Menschen legen fest, was sie
können soll, und prüfen das Ergebnis.

<a id="build"></a>

### Build

```sh
make dev          # dist/boxmybot-<Version>-x86_64-linux/, schneller Build
make windows-dev  # dist/boxmybot-<Version>-x86_64-windows/, schneller Build

# Für ein Release, auf GitHub in release.yml (nicht lokal):
make linux     # dist/boxmybot-<Version>-x86_64-linux.tar.xz
make windows   # dist/boxmybot-<Version>-x86_64-windows.zip
               # und der Installer …-windows-setup.exe
```

Die fertigen Binärdateien liegen in `dist/` im Stammverzeichnis des Repositorys (von Git ignoriert). Die Version ist
`version` aus `Cargo.toml`.

<a id="run-and-check"></a>

### Starten und Prüfungen

```sh
cargo run
make check                    # Texte, Format, Clippy, Tests
python3 scripts/check_docs.py
python3 scripts/check_reqvis.py
```

<a id="license"></a>

## Lizenz

Die App ist freie Software unter der Lizenz GNU GPL Version 3 oder später (GPL-3.0-or-later), der vollständige Text steht in `LICENSE`.
