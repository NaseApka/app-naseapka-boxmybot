# Prohlížeč projektu: profily, ruční okno a ovládání agentem

Doplňuje `features/browser/page.md` (jednorázový snímek a stav stránky). Vše běží v Linuxu v doplňku Prohlížeč (`browser/R7`) se stejnou izolací: síťový prostor projektu a brána `netgate` (`network/R14`), plný sandbox Chromia (`browser/R6`), ovládání DevTools jen rourou. Na počítači uživatele žádný prohlížeč appky neběží (`browser/R1`).

## Profil prohlížeče (`browser/R10`, `browser/R13`)

`BrowserProfile` (`entities.md`) je položka nastavení appky, ne projektu. Uživatel ho spravuje v Nastavení, oddíl Profily prohlížeče (`ui.md` §Nastavení):

- **Nový profil:** název (1–60 znaků, jedinečný bez ohledu na velikost písmen) a režim pro agenta, výchozí „pouze prohlížení“ (`browser/R11`). Profil vznikne prázdný.
- **Přejmenovat** a **změnit režim** jde kdykoli; nový režim platí od dalšího volání agenta.
- **Smazat** jde jen nepřipojený profil. U připojeného appka smazání odmítne: „Profil <název> nejde smazat, je připojený k projektu <projekt>. Odpojte ho v detailu projektu, nebo projekt uzavřete.“ Smazání odstraní data profilu v Linuxu a při zapnuté záloze i ze zálohy nastavení při její další aktualizaci.

**Uložení.** Data profilu leží na datovém disku Linuxu (`data.qcow2`) v `/home/.bmb-profiles/<profile_id>/`, mimo domovy projektů a mimo systémovou část, takže přežijí výměnu systémové části (`sandbox/R16`) i obnovu prostředí projektu (`projects/R7`). Každý profil má vlastního uživatele Linuxu `bmbp-<n>` (`entities.md` §BrowserProfile), který adresář vlastní s právy 700; uživatelé projektů ani `bmb-browser` do něj nesmějí. Po výměně systémové části jádro uživatele profilů založí znovu se stejným číslem uživatele, stejně jako uživatele projektů. Chromium s profilem běží pod uživatelem profilu, bez profilu pod `bmb-browser` s prázdným dočasným profilem jako dosud (`features/browser/page.md`). Agent ani příkazy projektu se k souborům profilu, cookies ani uloženým přihlášením nedostanou jinak než přes nástroje prohlížeče (`browser/R13`).

**Připojení k projektu.** V detailu projektu (`ui.md` §Detail projektu) uživatel vybere profil a Připojí, nebo připojený Odpojí. Odpojit jde i v Nastavení u profilu, také když projekt chybí, je přejmenovaný (původní cesta je chybějící projekt) nebo leží v jiném kořenovém adresáři (`browser/R10`, `projects/R17`). Agent k tomu nástroj nemá. Profil je připojený nejvýš k jednomu projektu; připojení profilu, který patří jinému projektu, appka odmítne: „Profil <název> je připojený k projektu <projekt>. Připojit ho sem nejde. Odpojte ho v projektu <projekt>, nebo tam projekt uzavřete.“ Projekt má nejvýš jeden připojený profil. Odpojení i připojení nejdřív ukončí běžící prohlížeč projektu (ruční okno i ovládání agentem) a při zapnuté záloze uloží profil do zálohy (§Záloha profilu). Odpojený profil nepoužívá žádný projekt; po připojení k jinému projektu se data profilu nikam nekopírují, mění se jen záznam `attached_project_id` (`browser/R13`).

## Jeden prohlížeč v Linuxu

V Linuxu běží nejvýš jeden prohlížeč najednou: jednorázový snímek (`features/browser/page.md`), ruční okno, nebo relace agenta. Kvůli paměti Linuxu a limitu celé appky (`platform/R8`) se nespouští víc. Volání, které by potřebovalo prohlížeč, zatímco běží jiný, čeká nejvýš 30 s; potom vrátí chybu `browser/busy` s radou zkusit to za chvíli. Prohlížeč, který patří jinému projektu, se kvůli tomu neukončí. Je to známý limit a patří do `doc/operations.md` a do `limitations.md` (`features/app/documentation.md`).

Kromě jednorázového snímku prohlížeč běží, dokud uživatel nezavře ruční okno, agent neukončí relaci, neuplyne 10 minut bez volání agenta (u relace agenta), projekt se neuzavře (`projects/R19`), neodpojí se profil, Zastavit práci (`ui/R14`), nebo se nevypne Linux (`browser/R5`). Po konci skript `browser-run` ukončí celou skupinu procesů a uživatel profilu nemá žádný běžící proces.

## Ruční okno (`browser/R8`)

Tlačítko **Otevřít prohlížeč** v detailu projektu (i bez připojeného profilu) otevře záložku v běžném prohlížeči uživatele. Potřebuje doplněk Prohlížeč; bez něj tlačítko nabídne jeho instalaci (`features/app/addons.md` §Doplňky v Nastavení). Neběží-li Linux, otevření ho spustí (`sandbox/R9`) a záložka mezitím ukáže „Linux se spouští…“.

Skládá se z hotových částí v doplňku Prohlížeč (balíčky Debianu `xvfb`, `x11vnc`, `novnc`, `websockify`):

1. `browser-run` spustí v síťovém prostoru projektu pod uživatelem profilu (bez profilu `bmb-browser`) virtuální obrazovku `Xvfb` 1280 × 800 a na ní Chromium **s oknem** a vlastní lištou: adresní řádek, zpět, vpřed, obnovit. Sandbox Chromia a pravidla sítě jsou stejné jako jinde. `x11vnc` sdílí obrazovku jen na loopbacku síťového prostoru, s jednorázovým heslem, které vygeneruje jádro; `websockify` ho převádí na WebSocket.
2. Jádro otevře k tomuto portu přímý tunel spojením projektu (`runtime.md` §Spojení jádra s Linuxem) a na loopbacku počítače spustí na náhodném volném portu malou stránku: horní pruh appky a pod ním klient noVNC (statické soubory z balíčku `novnc`, servírované jádrem). Adresa obsahuje náhodný 128bitový klíč; bez něj stránka ani WebSocket nic nevrátí. Naslouchá jen na loopbacku (`network/R13`).
3. Horní pruh ukazuje název projektu, připojený profil (nebo „bez profilu, data se neukládají“) a „Agent prohlížeč nepoužívá“. Myš a klávesnice jdou přes noVNC, schránka (text) oběma směry přes jeho panel schránky.
4. **Konec:** zavřením záložky. Když jádro 10 s nemá od stránky spojení WebSocket, ukončí prohlížeč; obnovení záložky v této lhůtě se připojí znovu. Tlačítko Otevřít prohlížeč u běžícího okna otevře novou záložku k témuž prohlížeči a starou odpojí.

Dokud je ruční okno otevřené, volání agenta na prohlížeč projektu (§Ovládání agentem, `take_screenshot`, `get_page_status`) vrací `browser/in_use_by_user` s textem, že prohlížeč právě používá uživatel. Linux se nevypne (`sandbox/R11`). První stránka ručního okna je `about:blank`. Ruční okno režim profilu neomezuje (`browser/R11`).

**Paměť.** Interaktivní prohlížeč (ruční okno i relace agenta) potřebuje paměť Linuxu (`vm_memory_mb`) aspoň 1024 MB; při 512 MB ho systém Linuxu ukončí pro nedostatek paměti (naměřeno asi 464 MB obsazených už s prázdnou stránkou). Výchozí 512 MB se nemění, protože drží limity `platform/R8` pro běžnou práci. Je-li paměť nižší, Otevřít prohlížeč neotevře záložku, ale nabídne „Zvýšit paměť Linuxu na 1024 MB“ s upozorněním, že se Linux restartuje (běžící příkazy projektů skončí, proto se ptá jako Zastavit práci); volání agenta, které by relaci zahájilo, vrátí `browser/out_of_memory` s radou, že uživatel má zvýšit paměť Linuxu v Nastavení. Jednorázový snímek (`features/browser/page.md`) se při 512 MB spouští dál. Kdyby prohlížeč i tak skončil pro nedostatek paměti, vrátí se `browser/out_of_memory` a zbytky procesů po nenaběhlém okně se uklidí. Otevře-li uživatel ruční okno, zatímco s týmž projektem pracuje relace agenta, má přednost uživatel: relace agenta se ukončí a její další volání vrací `browser/in_use_by_user`.

## Ovládání agentem (`browser/R9`, `browser/R11`)

Relace agenta je prohlížeč projektu bez okna (`--headless`), s připojeným profilem projektu, nebo bez profilu s prázdným dočasným profilem. Řídí ho jádro přes DevTools rourou (`--remote-debugging-pipe`) jako u snímku. Relaci zakládá první nástroj níže; trvá do `browser_close` nebo do 10 minut bez volání prohlížeče, pak se ukončí (`browser/R5`).

| Nástroj | Parametry | Režim | Chování |
|---|---|---|---|
| `browser_open` | `url` | prohlížení | otevře adresu (`http`, `https`; `localhost:<port>` je server projektu) a vrátí totéž co `browser_snapshot` |
| `browser_snapshot` | – | prohlížení | adresa, titulek a textová podoba stránky ze stromu přístupnosti (`Accessibility.getFullAXTree`): role, název a hodnota prvků, odkazy a ovládací prvky s krátkým odkazem `e<N>`; oříznutí podle `mcp/R13` |
| `browser_screenshot` | `full_page` | prohlížení | snímek aktuální stránky do `~/tmp/screenshots/` jako `take_screenshot` (`browser/R2`) |
| `browser_page_status` | – | prohlížení | totéž co `get_page_status` pro aktuální stránku (`browser/R3`) |
| `browser_back` | – | prohlížení | zpět v historii |
| `browser_click` | `ref` | plné ovládání | klikne doprostřed prvku `e<N>` z posledního `browser_snapshot` |
| `browser_fill` | `ref`, `value`, volitelně `submit` | plné ovládání | zaměří pole, smaže obsah a vloží text; `submit: true` pak stiskne Enter |
| `browser_select` | `ref`, `option` | plné ovládání | vybere položku seznamu |
| `browser_download` | `ref` | plné ovládání | klikne na odkaz a počká na stažení, nejvýš 1 GB a 5 minut; soubor zapíše spojením projektu jako uživatel projektu do `~/tmp/downloads/` a vrátí cestu a velikost |
| `browser_close` | – | – | ukončí relaci |

- **Režim** určuje připojený profil (`browser/R11`). V režimu „pouze prohlížení“ nástroje plného ovládání nic neprovedou a vrátí chybu `browser/view_only` s textem, že profil <název> dovoluje agentovi jen prohlížet a že plné ovládání zapíná uživatel v Nastavení u profilu. Popisy nástrojů a pravidla (`mcp/R16`) říkají, že ani prohlížení nezaručuje, že se na službě nic nezmění.
- **Bez profilu** má agent vždy plné ovládání (`browser/R11`); prohlížeč běží s prázdným dočasným profilem, který po konci relace zmizí.
- **Odkazy `e<N>`** platí jen pro stránku a stav z posledního `browser_snapshot`; po navigaci nebo změně stránky vrací `browser/stale_ref` s radou zavolat `browser_snapshot` znovu.
- Stažení jde nejdřív do adresáře uživatele prohlížeče a jádro ho přenese do `~/tmp/downloads/`; uživatel prohlížeče do domova projektu nesmí. Nevejde-li se do `~/tmp` (`sandbox/R13`), vrátí chybu s velikostí.
- Adresy omezují jen pravidla sítě projektu (`network/R14`): nepovolená doména skončí zablokovaným spojením a `browser_open` vrátí stav stránky s ním. `file://` ani jiná schémata neotevře.
- Výsledky z Linuxu jádro kontroluje jako nedůvěryhodná data (`runtime.md` §Hranice důvěry).
- Nástroje potřebují doplněk Prohlížeč a postupují podle `features/app/addons.md` §Žádost agenta.

## Záloha profilu (`browser/R12`, `backup/R1`, `backup/R2`)

Při zapnuté záloze nastavení se zapnutou zálohou hesel (`secrets_enabled`, `features/backup/settings.md`) jádro uloží profil po každém konci prohlížeče s tímto profilem, při odpojení profilu a při uzavření projektu (`projects/R19`):

1. Pevně daný skript obrazu `profile-export` řídicím spojením zabalí adresář profilu do `tar` (seřazené názvy, nulové časy a vlastník, aby stejný obsah dal stejný soubor) bez cache a dočasných souborů: `Cache`, `Code Cache`, `GPUCache`, `GrShaderCache`, `ShaderCache`, `GraphiteDawnCache`, `Service Worker/CacheStorage`, `Service Worker/ScriptCache`, `Crashpad`, `component_crx_cache`, `Safe Browsing`, `Singleton*` a `*.tmp`. Seznam je v kódu na jednom místě.
2. Jádro spočítá SHA-256 archivu. Je-li stejný jako `backup_sha256` posledního uložení, nic se nenahrává; jinak se nahraje celý archiv. Při jednom ukončení práce (zavření prohlížeče, po němž hned následuje odpojení nebo uzavření projektu) se profil uloží nejvýš jednou: spouštěče do 30 s po sobě se sloučí do jednoho uložení (`browser/R12`).
3. Archiv zkomprimuje (`zstd`), zašifruje formátem age pro stejného příjemce jako `secrets.age` a zapíše do zálohy jako `shared/profiles/<profile_id>.tar.zst.age`; metadata profilu (id, název, režim, SHA-256) jsou položkou v `shared/app.json` (`features/backup/settings.md` §Vrstvy a slučování), připojení k projektu je v nastavení počítače.
3a. Do odeslání Nastavení u profilu ukazuje „čeká na odeslání“, po odeslání „zálohováno“ s časem. Nepodaří-li se odeslat, jádro to zkouší znovu stejně jako ostatní zálohu (`backup/R6`); zašifrovaný archiv čekající na odeslání drží v datech appky, takže přežije i restart (`browser/R12`).
4. Je-li zašifrovaný soubor větší než 90 MB (limit souboru GitHubu je 100 MB), neuloží se; Nastavení u profilu ukáže „příliš velký pro zálohu“ a velikost.

Bez zapnuté zálohy nebo bez zálohy hesel zůstává profil jen na tomto počítači a Nastavení u něj ukazuje „jen zde“ s upozorněním, že při ztrátě počítače se přihlášení neobnoví.

**Obnova** (`backup/R5`): s obnovovacím kódem appka profily ze zálohy založí nepřipojené, se stejným názvem a režimem, a data rozbalí skriptem `profile-import` při příštím startu Linuxu. Okno u obnovených profilů upozorní: „Služby mohly přihlášení mezitím zneplatnit. Pokud ano, přihlaste se v profilu znovu.“ Existuje-li na počítači profil se stejným názvem (bez ohledu na velikost písmen), obnovený dostane název `<název> (<prvních 6 znaků profile_id>)`, zkrácený tak, aby měl nejvýš 60 znaků. Upozornění zůstává u profilu, dokud ho uživatel nezavře (`restored_notice`). Bez kódu se profily neobnoví.

## Akceptační kritéria

1. Uživatel se v ručním okně přihlásí ke službě s povolenou doménou a agent pak v témže projektu pořídí `browser_screenshot` přihlášené stránky (`browser/R8`, `browser/R10`).
2. Během otevřeného ručního okna vrací každé volání agenta na prohlížeč projektu `browser/in_use_by_user` a Linux se nevypne; 10 s po zavření záložky neběží žádný proces prohlížeče (`browser/R8`, `browser/R5`, `sandbox/R11`).
3. Adresa ručního okna bez klíče nic nevrátí a stránka naslouchá jen na loopbacku (`browser/R8`, `network/R13`).
4. V profilu s plným ovládáním agent vyplní a odešle formulář na stránce serveru projektu (`browser/R9`).
5. V projektu bez profilu agent formulář vyplní a odešle; v režimu pouze prohlížení vrátí každý pokus o `browser_click`, `browser_fill`, `browser_select` a `browser_download` chybu `browser/view_only` a stránka nedostane žádný vstup (`browser/R11`).
6. Připojení profilu, který patří jinému projektu, a smazání připojeného profilu appka odmítne s názvem projektu; v Nastavení jde profil odpojit i od chybějícího projektu a projektu z jiného kořenového adresáře (`browser/R10`, `projects/R17`).
7. Automatický test: příkaz projektu nepřečte soubor ani cookies připojeného ani odpojeného profilu; po výměně systémové části a po obnově prostředí projektu profil funguje a přihlášení zůstalo (`browser/R13`, `sandbox/R16`, `projects/R7`).
8. Při zapnuté záloze je po zavření prohlížeče v záloze `shared/profiles/<id>.tar.zst.age`, který jde rozšifrovat identitou z kódu; bez změny profilu nový commit nevznikne; zavření prohlížeče a hned uzavření projektu dají jedno uložení; neodeslaný profil má v Nastavení „čeká na odeslání“ a po odeslání „zálohováno“; archiv neobsahuje adresáře cache (`browser/R12`, `backup/R2`).
9. Obnova s kódem na čistém počítači založí profily nepřipojené a s upozorněním na možné nové přihlášení; bez kódu se neobnoví (`browser/R12`, `backup/R5`).
10. Po 10 minutách bez volání agenta relace skončí a neběží žádný proces prohlížeče (`browser/R5`).
11. Druhý projekt během běžícího prohlížeče jiného projektu dostane po 30 s `browser/busy` a prohlížeč prvního projektu běží dál.
12. Otevře-li uživatel ruční okno během relace agenta téhož projektu, relace skončí a její další volání vrací `browser/in_use_by_user` (`browser/R8`).
13. Při paměti Linuxu 512 MB Otevřít prohlížeč neotevře záložku a nabídne „Zvýšit paměť Linuxu na 1024 MB“ s upozorněním na restart; volání agenta, které by zahájilo relaci, vrátí `browser/out_of_memory`; jednorázový snímek funguje dál. Po zvýšení na 1024 MB ruční okno i relace agenta naběhnou (`browser/R8`, `platform/R8`).
14. Obnova s kódem na počítači, kde už je profil se stejným názvem (jiná velikost písmen), založí obnovený profil s názvem `<název> (<6 znaků profile_id>)` nejvýš o 60 znacích; dosavadní profil se nezmění. Upozornění na nové přihlášení zůstane i po restartu appky, dokud ho uživatel nezavře (`browser/R12`, `backup/R5`).
15. Připojit profil jde i u projektu, který agent ještě nepoužil; připojení založí záznam projektu v `state.yaml` (`browser/R10`, `projects/R17`).
