# TODO – specifikace MCP Buddy

## Stav při přerušení (12. 12. 2026)
- **Hotové:** všechny doručené generace a zprávy jsou zapracované a generace potvrzené, naposledy `req-ade5a15f` (GPL-3.0-or-later, veřejný repozitář), `architecture-b5594ab5`, `app_template-b2308091` (v24) a `app_template-819c361f`, `app_template-6c84843a` (v25, vydání přes GitHub Releases), `app_template-ba62324c` (v26, klíče vydání). Požadavek na šablonu 916bd17515e2 je splněný (v nástroji už není mezi otevřenými).
- **Rozpracované:** nic. Specifikace není úplná jen v bodech níže, které čekají na někoho jiného.
- **Otevřený dotaz na člověka:** paměť ve spec `min_memory_mb` 7000, šablona pro 8 GB radí asi 7500; ponechat, nebo změnit (`features/app/distribution.md`).
- **Další krok:** zpracovat další doručenou generaci nebo zprávu; výsledky prototypu od implementátora nebo novou verzi šablony pro Mac.

## Zásada zadavatele
Připojení složky i ostatní části skládat z hotového; co by bylo hodně složité, neřešit a předat editorovi požadavků.

## Čeká na editora požadavků
Dotčené části spec řeší pracovně, rozhodnutí patří zadavateli.
Nic. (Rozpor GPL u `platform/R6` a `constraints/R5` zanikl přechodem appky na GPL v `req-ade5a15f`.)

## Čeká na šablonu
Šablona: Mac (ikona s během na pozadí, MCP server se spojkou, aktualizace) má v plánu ve svém `TODO.md`.

## Čeká na člověka z NašíApky
Před prvním vydáním zveřejnit repozitář appky a zapnout v něm neměnná vydání (šablona v25 §Cesty vydání, `platform/R14`) a nastavit tajemství `RELEASE_SIGNING_KEY` v prostředí `release` repozitáře (šablona v26).
OAuth aplikace na GitHubu s device flow (`client_id`), než se začne záloha.
Fyzický Mac s procesorem Apple na zkoušky.

## Po prototypu
Přesné klíče nastavení Claude a Codexu ověřit v dokumentaci; z kontejneru se ji nepodařilo otevřít, znění stojí na výsledcích vyhledávání a na `req/TODO.md`.
Doplnit výsledky bodů z `runtime.md` §Co ověřit a `features/mcp/connection.md` §Ověření a `macos.md` §Co ověřit.
