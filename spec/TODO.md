# TODO – specifikace BoxMyBot

## Stav při přerušení (2026-12-31, odpoledne)
Hotové: všechny doručené generace až po architecture-1e9d4d4c potvrzené (architecture-dd8df72d a -1e9d4d4c appky netýkají). Podle req-a24b7c64 (`ui/R11`) doplněno v `ui.md` §Úvodní obrazovka a AK 7, že před souhlasem neběží Linux ani kontrola prostředí, a v `features/app/diagnostics.md`, že `--test` před souhlasem skončí kódem 1. Podle zprávy implementátora (U-157) doplněno v `features/app/repair.md` §Poškozená systémová část spuštění `qemu-img check` po selhání startu Linuxu a věta v AK 2. Nic rozpracovaného. Další krok: po navázání zkontrolovat frontu `/workspace/generations` a stav zpráv níže.

## Nejisté
- Rozsah UID uživatelů projektů není ve spec určen (profily od 61000); zda se jednorázové snímky při 512 MB vejdou (měření UX testera nerozlišilo).
- Zprávy čekající na schválení člověkem: 1bc93b56b2ce a 69496fab226e (vyřešené novými req, lze zamítnout), 3bd322a2f509, 6715f99b2371 implementátorovi a 421423379b0c editorovi požadavků (neaktuální, zamítnout); 2354642bcc93 a 8393c2ad2d85 implementátorovi (odpovědi k šablonám a UAC) a 4df2a76ccfa0 vedoucímu vydání (U-143 je vada implementace, U-145 vyžaduje QMP podle addons AK 9) – odeslat.
- Rozhodnutí člověka: zda zrychlení instalace přes QMP (U-145) jde do 0.3.0.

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
Přechod na Debian, prohlížeč jako doplněk v Linuxu a WHPX (`req-3512bdf7`): body `runtime.md` §Co ověřit 9–11 a `macos.md` §Co ověřit 3. Potvrzení příkazů na pozadí při ruční instalaci a odinstalaci ve Windows (šablona v59) a text spojky při aktualizaci (v58) ověřit ve Windows.
První vydání po šabloně v57 vyzkoušet jako kandidáta `v<verze>-rc.1`; instalátor pro Windows naroste kompresí zlib asi o 27 %, takže `check_package_size.py` vyžaduje záznam v `package/size-approvals.yaml`, který přidává jen člověk z NašíApky (`features/app/distribution.md` §Hlídání růstu).
Velikost balíčků (`platform/R17`): balíček pro Linux je od šablony v46 `.tar.xz`; při prvním vydání s ním ověřit instalaci a aktualizaci na Ubuntu.
Při prvním vydání ověřit cestu šablony v40, kterou zatím žádné vydání neprošlo: `gh attestation verify` u každého balíčku a koncept zveřejněný ručně (`features/app/distribution.md` §Otisky a kontrola u Microsoftu).
Vyzkoušet celý instalační příkaz proti skutečnému vydání ve Windows a na Macu (šablona v44): po instalaci vypíše „Hotovo“ a vrátí příkazovou řádku, i když appka běží; při selhání, např. bez sítě, ukáže krok a kód a appka záznam po startu převezme (`features/app/logging.md` §Události ze šablony). Záznam z instalátoru pro Windows už je vyzkoušený.
Propojení agentů: Claude v záložce Code i Codex jsou ve Windows vyzkoušené. Zbývá text do pokynů projektu (`mcp/R23`), přetažení `.mcpb`, volání nástroje v chatu i v záložce Code, studený start jádra u Codexu a totéž na Macu a Ubuntu (`features/mcp/connection.md` §Ověření).
Ověřit, že MSYS2 `clangarm64` má balíček QEMU pro Windows na ARM (`features/app/distribution.md` §QEMU pro Windows); chybí-li, vrátit se k volbě zdroje.
Doplnit výsledky bodů z `runtime.md` §Co ověřit a `features/mcp/connection.md` §Ověření a `macos.md` §Co ověřit (včetně ikony, spojky a aktualizace ze šablony v34–v36).
