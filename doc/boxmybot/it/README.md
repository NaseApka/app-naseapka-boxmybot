# BoxMyBot

Versione dell'app: 0.1.0

BoxMyBot lascia a un agente di intelligenza artificiale, per esempio Claude o ChatGPT/Codex,
l'accesso a una sola cartella del tuo computer. I comandi dell'agente girano separati in un piccolo Linux.

La documentazione descrive cosa fa davvero l'app in questa versione. Ciò che è previsto ma
non si può ancora usare è segnato con **Non ancora disponibile**.

> **Stato di questa versione:** l'app è in sviluppo. Non è stata provata per intero
> né su un vero computer Windows né su un Mac pulito.

<a id="contents"></a>

## Dove trovare cosa

- [Panoramica delle funzioni](features.md)
- [Cosa sa fare l'app e cosa no](capabilities.md)
- [Installazione e disinstallazione](installation.md)
- [Account del computer separato](separate-account.md)
- [Collegamento con Claude e Codex](connecting-agents.md)
- [Modelli di progetto](project-templates.md)
- [Backup delle impostazioni e delle password](settings-backup.md)
- [Interfaccia MCP: tutti gli strumenti e attività tipiche](mcp-interface.md)
- [Limiti e problemi noti](limitations.md)

<a id="problem"></a>

## Quale problema risolve l'app

Un agente, per esempio Claude o Codex, è utile soprattutto quando può
lavorare con i tuoi file ed eseguire programmi. Su un normale computer Windows
o Mac però questo significa dargli accesso a tutto il computer: documenti,
foto, password nei file e impostazioni di sistema. Basta un'istruzione
fraintesa e il danno può nascere lontano da ciò su cui stavi lavorando.

BoxMyBot dà all'agente solo ciò che gli serve per lavorare: **una cartella**
che scegli tu e **un piccolo Linux separato** in cui esegue i comandi. Il resto
del computer, tramite l'app, non lo vede.

<a id="who-it-is-for"></a>

## Per chi è

Per chiunque voglia lavorare con un agente sui propri file senza aprirgli
tutto il computer. Non serve essere programmatori né conoscere Linux, i comandi
li esegue l'agente. L'app non è legata a un solo corso né a un solo tipo di lavoro.

<a id="comparison"></a>

## In cosa cambia il lavoro

| | Agente direttamente nel computer | Agente con BoxMyBot |
|---|---|---|
| File | secondo le sue impostazioni anche tutto il computer | solo le sottocartelle della cartella che hai scelto |
| Comandi | girano direttamente in Windows o sul Mac | girano in un Linux separato |
| Strumenti come Python | si installano nel computer | sono già in Linux |
| Internet per i comandi | senza limiti | solo indirizzi consentiti |
| Velocità | piena | i comandi sono sensibilmente più lenti |

BoxMyBot controlla solo ciò che l'agente fa tramite BoxMyBot. Cos'altro può fare si imposta
direttamente nell'agente.

<a id="glossary"></a>

## Glossario

- **Agente** — programma di intelligenza artificiale che esegue i passi da solo: Claude,
  ChatGPT/Codex e simili.
- **MCP** — modo concordato con cui un agente usa altri programmi. BoxMyBot è
  uno di questi programmi e offre all'agente i suoi strumenti.
- **Strumento** — una cosa che l'agente può chiedere all'app, per esempio leggere
  un file.
- **Cartella dei progetti** — la cartella che scegli al primo avvio.
- **Progetto** — ogni cartella direttamente dentro la cartella dei progetti.
- **Linux** — piccolo sistema che gira dentro l'app. L'agente vi esegue i comandi.
- **Home del progetto** — spazio in Linux per le cose di supporto del progetto. I tuoi file
  non ci sono.
- **Comando in background** — comando che continua a girare anche mentre l'agente fa altro,
  per esempio un server web.
- **Git** — programma che salva le versioni dei file, così puoi tornare indietro.
