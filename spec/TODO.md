# TODO – specifikace BoxMyBot

## Otevřené
- Paměť `min_memory_mb` 7000, šablona pro 8 GB radí asi 7500; zatím platí 7000 (`features/app/distribution.md`).

## Zásada zadavatele
Připojení složky i ostatní části skládat z hotového; co by bylo hodně složité, neřešit a předat editorovi požadavků.

## Čeká na člověka z NašíApky
Před prvním vydáním ověřit, že repozitář na GitHubu nemá v názvu dřívější jméno (`constraints/R7`), zveřejnit ho a zapnout v něm neměnná vydání (šablona v25 §Cesty vydání, `platform/R14`) a nastavit tajemství `RELEASE_SIGNING_KEY` v prostředí `release` repozitáře (šablona v26).
OAuth aplikace na GitHubu s device flow (`client_id`), než se začne záloha.
Web (`features/app/website.md` §Zveřejnění): DNS domény `boxmybot.com`, Pages s vlastní doménou a HTTPS, prostředí `github-pages` povolené pro tagy `v*`.
Fyzický Mac s procesorem Apple na zkoušky.

## Po prototypu
Při prvním vydání ověřit cestu šablony v40, kterou zatím žádné vydání neprošlo: `gh attestation verify` u každého balíčku a koncept zveřejněný ručně (`features/app/distribution.md` §Otisky a kontrola u Microsoftu).
Vyzkoušet celý instalační příkaz proti skutečnému vydání ve Windows a na Macu (šablona v44): po instalaci vypíše „Hotovo“ a vrátí příkazovou řádku, i když appka běží; při selhání, např. bez sítě, ukáže krok a kód a appka záznam po startu převezme (`features/app/logging.md` §Události ze šablony). Záznam z instalátoru pro Windows už je vyzkoušený.
Propojení agentů: Claude v záložce Code i Codex jsou ve Windows vyzkoušené. Zbývá text do pokynů projektu (`mcp/R23`), přetažení `.mcpb`, volání nástroje v chatu i v záložce Code, studený start jádra u Codexu a totéž na Macu a Ubuntu (`features/mcp/connection.md` §Ověření).
Ověřit, že MSYS2 `clangarm64` má balíček QEMU pro Windows na ARM (`features/app/distribution.md` §QEMU pro Windows); chybí-li, vrátit se k volbě zdroje.
Doplnit výsledky bodů z `runtime.md` §Co ověřit a `features/mcp/connection.md` §Ověření a `macos.md` §Co ověřit (včetně ikony, spojky a aktualizace ze šablony v34–v36).
