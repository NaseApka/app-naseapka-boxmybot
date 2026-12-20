# BoxMyBot

App-Version: 0.1.0

BoxMyBot lässt einen KI-Agenten, zum Beispiel Claude oder ChatGPT/Codex,
nur an einen Ordner auf Ihrem Computer. Die Befehle des Agenten laufen getrennt in einem kleinen Linux.

Die Dokumentation beschreibt, was die App in dieser Version wirklich tut. Was geplant ist,
aber noch nicht nutzbar, ist mit **Funktioniert noch nicht** markiert.

> **Stand dieser Version:** Die App ist in Entwicklung. Auf einem echten Windows-Computer
> und auf einem frisch eingerichteten Mac wurde sie noch nicht vollständig getestet.

<a id="contents"></a>

## Inhalt

- [Funktionsübersicht](features.md)
- [Was die App kann und was nicht](capabilities.md)
- [Installation und Deinstallation](installation.md)
- [Eigenes Benutzerkonto](separate-account.md)
- [Verbindung mit Claude und Codex](connecting-agents.md)
- [Projektvorlagen](project-templates.md)
- [Sicherung der Einstellungen und Passwörter](settings-backup.md)
- [MCP-Schnittstelle: alle Werkzeuge und typische Aufgaben](mcp-interface.md)
- [Einschränkungen und bekannte Probleme](limitations.md)

<a id="problem"></a>

## Welches Problem die App löst

Ein Agent wie Claude oder Codex ist vor allem dann nützlich, wenn er mit Ihren
Dateien arbeiten und Programme starten kann. Auf einem normalen Computer mit Windows
oder Mac heißt das aber, ihm den ganzen Computer zu öffnen: Dokumente, Fotos,
Passwörter in Dateien und Systemeinstellungen. Eine falsch verstandene Anweisung
genügt, und der Schaden entsteht weit weg von dem, woran Sie gearbeitet haben.

BoxMyBot gibt dem Agenten nur, was er zum Arbeiten braucht: **einen Ordner**, den
Sie wählen, und **ein getrenntes kleines Linux**, in dem er Befehle ausführt. Den Rest
des Computers sieht er über die App nicht.

<a id="who-it-is-for"></a>

## Für wen

Für alle, die mit einem Agenten an eigenen Dateien arbeiten wollen, ohne ihm den
ganzen Computer zu öffnen. Sie müssen weder programmieren noch Linux kennen, die
Befehle darin führt der Agent aus. Die App ist an keinen Kurs und keine Art von Arbeit gebunden.

<a id="comparison"></a>

## Was anders ist

| | Agent direkt am Computer | Agent mit BoxMyBot |
|---|---|---|
| Dateien | je nach Einstellung der ganze Computer | nur Unterordner des gewählten Ordners |
| Befehle | laufen direkt unter Windows oder auf dem Mac | laufen im getrennten Linux |
| Werkzeuge wie Python | werden auf dem Computer installiert | sind bereits in Linux |
| Internet für Befehle | ohne Einschränkung | nur erlaubte Adressen |
| Geschwindigkeit | voll | Befehle sind deutlich langsamer |

BoxMyBot überwacht nur, was der Agent darüber tut. Was er sonst darf, stellen Sie
direkt im Agenten ein.

<a id="glossary"></a>

## Begriffe

- **Agent** — ein KI-Programm, das selbst Schritte ausführt: Claude,
  ChatGPT/Codex und ähnliche.
- **MCP** — ein vereinbarter Weg, wie ein Agent fremde Programme nutzt. BoxMyBot ist
  so ein Programm und bietet dem Agenten seine Werkzeuge an.
- **Werkzeug** — eine Sache, die der Agent von der App verlangen kann, z. B. eine
  Datei lesen.
- **Ordner für Projekte** — der Ordner, den Sie beim ersten Start wählen.
- **Projekt** — jeder Ordner direkt im Ordner für Projekte.
- **Linux** — ein kleines System, das in der App läuft. Der Agent führt darin Befehle aus.
- **Home des Projekts** — ein Ort in Linux für Hilfsdateien des Projekts. Ihre Dateien
  liegen nicht dort.
- **Befehl im Hintergrund** — ein Befehl, der weiterläuft, während der Agent anderes tut,
  z. B. ein Webserver.
- **Git** — ein Programm, das Versionen von Dateien speichert, damit Sie zurückkehren können.
