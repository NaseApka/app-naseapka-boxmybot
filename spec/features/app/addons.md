# Doplňky

Doplněk je sada balíčků Debianu, kterou appka na žádost nainstaluje do systémové části Linuxu (`addons/R1`, `features/sandbox/linux.md` §Disky). Čerstvá instalace appky žádný doplněk neobsahuje: balíček appky ani obraz Linuxu je nenese a nic se nestahuje předem (`addons/R1`, `platform/R2`). Doplněk běží jen v Linuxu.

## Seznam doplňků

Doplňky jsou definované v kódu (`addons::CATALOG`), uživatel ani agent žádný nepřidá. Každý má:

| Pole | Význam |
|---|---|
| `id` | stálý identifikátor, `[a-z][a-z0-9-]*` |
| název a popis | texty okna v osmi jazycích (`ui.md` §Jazyky), klíče `addon-<id>-name` a `addon-<id>-description` |
| `packages` | seznam jmen balíčků Debianu, které se instalují |
| `check` | pevně daný skript obrazu, který ověří funkci doplňku (diagnostika, `addons/R4`) |

Zatím jediný doplněk:

| `id` | Název | `packages` | Používá |
|---|---|---|---|
| `browser` | Prohlížeč | `chromium`, `fonts-dejavu-core`, `fonts-liberation`, `fonts-noto-core`, `xvfb`, `x11vnc`, `novnc`, `websockify` | `take_screenshot`, `get_page_status`, nástroje `browser_*` a ruční okno (`browser/R7`, `features/browser/page.md`, `features/browser/control.md`) |

Jména balíčků ověří implementátor ve vydání Debianu obrazu; chybí-li některé, nahlásí to editorovi specifikace a jiné nedosadí. Písma jsou součástí doplňku, aby stránka v kterémkoli z jazyků okna měla znaky včetně diakritiky.

## Instalace

Instaluje jádro řídicím spojením (`runtime.md` §Spojení jádra s Linuxem) pevně daným skriptem obrazu: `apt-get install --no-install-recommends -o Dpkg::Options::=--force-unsafe-io` balíčků doplňku (bez fsync po každém souboru; měřeno asi 3× rychlejší) a před ohlášením hotové instalace jeden `sync`, z oficiálního repozitáře vydání Debianu, ze kterého je obraz (`sandbox/R5`, `features/network/domains.md` §Výchozí seznam). Stahování jde stejnou cestou a stejnými pravidly jako `install_package`; jiný zdroj ani adresu doplněk použít neumí. Instalace spustí Linux, když neběží, a drží ho zapnutý, dokud neskončí (`sandbox/R11`). Najednou běží nejvýš jedna instalace nebo odinstalace doplňku; další čeká.

**Zápis bez vyprazdňování** (Windows a Ubuntu, kde je systémová část `system.qcow2` v QEMU): jen po dobu instalace doplňku (včetně opakované instalace po výměně systémové části) jádro přepne disk `system.qcow2` přes QMP (`blockdev-reopen`) na `cache.no-flush=on` a po skončení instalace (úspěšné, neúspěšné i přerušené) a po závěrečném `sync` ho vrátí na výchozí. Měřeno: instalace Prohlížeče ve Windows 612 s → 205 s. `data.qcow2` s domovy se nikdy nepřepíná. Před přepnutím jádro zapíše do `state.yaml` `system_disk_unsafe_since` (čas) a po vrácení ho smaže; nejde-li disk přepnout, instalace proběhne s výchozím nastavením a nic se nehlásí, nejde-li ho vrátit, jádro Linux řádně vypne. Odinstalace ani `install_package` se nepřepínají.

**Poškození po výpadku**: zbude-li při startu jádra `system_disk_unsafe_since` (pád Windows, výpadek proudu nebo pád appky během instalace), jádro postupuje podle `features/app/repair.md` §Poškozená systémová část; po kontrole `system_disk_unsafe_since` smaže.

Po instalaci jádro zapíše doplněk do `installed_addons` (`entities.md`) s verzí balíčků a seznamem balíčků, které instalace skutečně přidala, a spustí `check`. Do seznamu patří i balíčky doplňku z katalogu a jejich závislosti, které už v systémové části byly (např. po přerušené odinstalaci), pokud nejsou součástí obrazu ani v `installed_packages`; velikost je součet `Installed-Size` všech zapsaných balíčků. Neprojde-li, doplněk se odinstaluje a instalace se hlásí jako neúspěšná.

Neúspěch (bez internetu, chyba repozitáře, nedostatek místa) okno ukáže srozumitelně s důvodem a tlačítkem Zkusit znovu (`ui/R4`). Rozpracovaná instalace přerušená vypnutím Linuxu, Zastavit práci nebo koncem appky se nepočítá za hotovou: `apt-get` se při dalším startu dokončí nebo vrátí (`dpkg --configure -a`) a doplněk zůstane nenainstalovaný. Okno to neskryje: u doplňku (v Nastavení i v žádosti agenta) ukáže „Instalaci přerušilo vypnutí Linuxu.“ (případně „…restart Linuxu.“, „…zastavení práce.“, „…ukončení appky.“) a tlačítko Nainstalovat znovu; u žádosti agenta zůstává i Odmítnout. Restartuje-li Linux sama appka kvůli instalaci související změně, kterou uživatel potvrdil (např. „Zvýšit a restartovat“ paměť Linuxu), instalace po startu Linuxu pokračuje sama. Dialog „Vypnout Linux?“ (i restart Linuxu) při běžící instalaci doplňku přidá řádek „Probíhá instalace doplňku <název>. Vypnutí ji přeruší a doplněk zůstane nenainstalovaný.“ U „Zvýšit a restartovat“ tento řádek není, protože instalace po restartu pokračuje. Skončí-li Linux bez ohlášené příčiny (pád), okno ukáže „Instalaci přerušilo neočekávané ukončení Linuxu.“ Žádost agenta po takovém přerušení nezaniká: čeká na nové rozhodnutí uživatele, agent mezitím dostává `addon_preparing` (bod 3) a jeho volání Linux nespustí, dokud uživatel nezvolí Nainstalovat znovu.

## Žádost agenta (`addons/R2`)

Když agent zavolá nástroj, jehož doplněk chybí:

1. jádro založí žádost `AddonRequest` (projekt, agent, doplněk). Čeká-li už žádost o tentýž doplněk, další volání (i jiného agenta nebo projektu) se k ní připojí, nová nevzniká. Žádost je položka nahoře v hlavním okně jako ostatní žádosti agenta, s textem, který agent v kterém projektu potřebuje který doplněk a k čemu je, a tlačítky Nainstalovat a Odmítnout; ikona přejde do `attention` a přijde systémové upozornění (`ui.md` §Ikona, `ui/R6`);
2. po Nainstalovat ukazuje položka průběh: „Pracuji na tom. Chvilku počkejte, agent počká, až bude doplněk připravený.“, po dokončení „Hotovo“ a po neúspěchu důvod a Zkusit znovu (`ui/R1`);
3. volání agenta čeká na rozhodnutí i instalaci nejvýš 30 s, stejně jako na start Linuxu (`sandbox/R10`, `features/mcp/interface.md` §Spuštění Linuxu na požadavek). Je-li doplněk do té doby nainstalovaný, volání se rovnou provede. Jinak vrátí **běžný výsledek, ne chybu**: `status: "addon_preparing"` a text „The <name> add-on is being prepared (waiting for the user or installing), this is not an error. Call the same tool again right away and keep retrying for at least 5 minutes.“ Volání se přitom neprovede;
4. po Odmítnout dostanou čekající volání chybu `addon_denied`: „The <name> add-on is not installed and the user did not allow installing it. Do not retry; tell the user that this function needs the add-on, which can be installed in BoxMyBot settings.“ Žádost zanikne a id doplňku se zapíše do `denied_addons` (`entities.md`). Dokud tam je, appka se na doplněk neptá v žádném projektu a každé volání, které ho potřebuje, vrátí hned stejnou chybu bez žádosti a bez čekání. Záznam smaže jen instalace doplňku z Nastavení (§Doplňky v Nastavení); přetrvá restart i aktualizaci;
5. selže-li instalace, čekající volání dostanou chybu `addon_install_failed` s důvodem bez technického výstupu (`no_internet`, `repository_error`, `disk_full`, `check_failed`) a radou; žádost zůstane v okně s Zkusit znovu.

Ve stavu Zastavit práci (`ui/R14`) se žádosti zamítnou jako ostatní a instalace se přeruší. Žádost nečeká déle než do konce běhu jádra; po restartu jádra se znovu vytvoří až dalším voláním.

## Doplňky v Nastavení (`addons/R3`)

Oddíl Doplňky v Nastavení vypíše každý doplněk ze seznamu: název, popis, stav (nainstalovaný, nenainstalovaný, instaluje se, odinstalovává se, selhalo) a u nainstalovaného místo, které zabírá. Tlačítka Nainstalovat a Odinstalovat; instalace z Nastavení probíhá stejně jako po žádosti, jen bez agenta. Během instalace nebo odinstalace doplňku, včetně opakované instalace po startu Linuxu (§Výměna systémové části, §Poškození po výpadku), je doplněk ve stavu „instaluje se“, resp. „odinstalovává se“, a jeho tlačítka jsou neaktivní; žádost agenta o tentýž doplněk se k běžící instalaci připojí (§Žádost agenta bod 1). Čeká-li jiný doplněk ve frontě (nejvýš jedna instalace najednou, §Instalace), ukazuje „čeká na dokončení instalace <název>“. Žádné spuštění instalace nesmí skončit bez stavu v okně; odmítnuté souběžné spuštění se zapíše do záznamů. Ve stavu Zastavit práci jsou tlačítka neaktivní s vysvětlením.

**Zabrané místo** je součet `Installed-Size` z `dpkg` balíčků, které instalace doplňku přidala (`installed_addons`), zjištěný po instalaci a uložený. Okno ho ukáže i při vypnutém Linuxu.

**Odinstalace** ukončí běžící použití doplňku (volání skončí chybou, že doplněk byl odinstalován), spustí `apt-get purge` všech balíčků, které instalace doplňku přidala (seznam v `installed_addons`, nejen balíčků doplňku ze seznamu, protože `autoremove` kvůli Recommends základních balíčků část nechá), a `apt-get autoremove --purge`, smaže záznam z `installed_addons` a spustí `fstrim` systémového disku, aby se místo vrátilo počítači nejpozději při dalším vypnutí Linuxu (`sandbox/R13`, `features/sandbox/linux.md` §Místo na disku). Balíčky, které si agent vyžádal `install_package`, a balíčky, na kterých závisí jiný nainstalovaný doplněk, zůstanou, i když je doplněk také používal.

**Selhání odinstalace** (`apt-get` skončí chybou, dojde místo, Linux se přeruší): doplněk zůstane v `installed_addons` a v okně je veden jako nainstalovaný, s textem „Odinstalace se nezdařila“, krátkým důvodem (`disk_full` – „Na disku není dost místa.“, `other` – „Systém balíčků odinstalaci odmítl.“, přerušení stejnými texty jako u instalace) a tlačítkem Zkusit znovu. Rozpracovaný `dpkg` se při dalším startu dokončí nebo vrátí (`dpkg --configure -a`). Událost s důvodem jde do záznamů (`features/app/logging.md`). Odinstalace nikdy neodstraní balíček, který není v seznamu přidaných balíčků doplňku.

## Výměna systémové části (`sandbox/R16`)

Smaže-li aktualizace systémovou část Linuxu (`features/sandbox/linux.md` §Výměna systémové části), jádro při prvním dalším startu Linuxu samo, bez dotazu, nainstaluje znovu každý doplněk z `installed_addons`. Do dokončení se doplněk v okně hlásí „instaluje se“ a volání agenta se chovají jako v §Žádost agenta bod 3, jen bez žádosti. Selže-li to, doplněk zůstane v `installed_addons` se stavem selhalo, okno ukáže chybu s Zkusit znovu, volání vrátí `addon_install_failed` a další start Linuxu to zkusí znovu. Totéž platí pro každou automatickou instalaci, kterou jádro spustí samo: po obnově systémové části, po přerušené odinstalaci i po přerušené instalaci. Po celou dobu je doplněk v Nastavení „instaluje se“, nikdy „nainstalováno“.

**Pád prohlížeče během instalace.** Skončí-li vestavěný prohlížeč (snímek stránky nebo relace), zatímco Prohlížeč instaluje jakákoli instalace, okno to jako chybu nehlásí a volání agenta vrátí `addon_preparing` jako v §Žádost agenta bod 3.

## Diagnostika (`addons/R4`, `ui/R5`)

Diagnostika (`features/app/diagnostics.md`) spustí `check` každého nainstalovaného doplňku; nenainstalovaný přeskočí s výsledkem „přeskočeno – není nainstalovaný“ a radou nainstalovat ho v Nastavení, jen když ho uživatel potřebuje. Doplněk ve stavu selhalo je chyba s radou nainstalovat ho znovu v Nastavení. Právě instalovaný doplněk diagnostika nečeká a jeho kroky (u Prohlížeče webový server a vestavěný prohlížeč) přeskočí s textem „Doplněk Prohlížeč se právě instaluje; po dokončení spusťte kontrolu znovu.“ (v jazyce okna, u jiného doplňku jeho jméno).

## Akceptační kritéria

1. Čerstvá instalace na všech systémech: `installed_addons` je prázdné, v obrazu Linuxu ani v balíčku appky není Chromium a v Nastavení je Prohlížeč nenainstalovaný (`addons/R1`).
2. Automatický test: volání `take_screenshot` bez doplňku založí jednu žádost; druhé souběžné volání se k ní připojí. Po Nainstalovat volání do 30 s buď vrátí snímek, nebo `addon_preparing` bez příznaku chyby, a zopakované po instalaci snímek vrátí; po Odmítnout vrátí `addon_denied`. Další volání z jiného projektu i po restartu appky vrátí hned `addon_denied` bez nové žádosti; po instalaci z Nastavení snímek funguje (`addons/R2`, `addons/R3`).
3. Automatický test: instalace bez internetu ukáže v okně důvod a Zkusit znovu a agent dostane `addon_install_failed` s `no_internet`; doplněk zůstane nenainstalovaný (`addons/R2`).
4. Automatický test: po instalaci z Nastavení je u doplňku vidět stav a velikost; po odinstalaci a vypnutí Linuxu zabírají disky Linuxu na počítači nejvýš o 200 MB víc než před instalací a balíček vyžádaný agentem zůstal (`addons/R3`, `sandbox/R13`).
5. Automatické testy před každým vydáním nainstalují všechny doplňky ze seznamu přes žádost i přes Nastavení, ověří jejich funkce (u Prohlížeče kritéria `features/browser/page.md`) a odinstalují je (`addons/R4`).
6. Diagnostika s nainstalovaným Prohlížečem ho ověří, bez něj krok přeskočí a řekne proč (`addons/R4`, `ui/R5`).
7. Po aktualizaci s výměnou systémové části je Prohlížeč po prvním startu Linuxu znovu nainstalovaný bez dotazu a snímek funguje; balíček vyžádaný agentem v systému není (`sandbox/R16`).
8. Automatický test: instalace přerušená vypnutím Linuxu, Zastavit práci, ukončením appky i pádem Linuxu nechá doplněk nenainstalovaný, `dpkg` je po dalším startu v pořádku a okno ukáže důvod přerušení s Nainstalovat znovu; čekající žádost agenta zůstane, agent dostává `addon_preparing` a Linux se jeho voláním nespustí, dokud uživatel nerozhodne. Instalace přerušená restartem po „Zvýšit a restartovat“ po startu Linuxu pokračuje sama; dialog vypnutí při běžící instalaci ukáže řádek o přerušení (`addons/R2`, `addons/R3`).
9. Automatický test ve Windows a na Ubuntu: během instalace doplňku je `system.qcow2` přes QMP v režimu `cache.no-flush=on` a `data.qcow2` ne; po úspěšné, neúspěšné i přerušené instalaci je disk zpět ve výchozím režimu a `system_disk_unsafe_since` v `state.yaml` není. Instalace Prohlížeče ve Windows trvá nejvýš 300 s na referenčním stroji: skutečný počítač s Windows (ne vnořený virtuál), nejméně 4 vlákna a 4 GB RAM, měřeno v režimu WHPX i bez něj (softwarová emulace). Limit platí jen pro instalaci, odebrání se neměří (`addons/R2`).
10. Automatický test: se zapsaným `system_disk_unsafe_since` a záměrně poškozeným `system.qcow2` jádro při startu systémovou část obnoví, okno ukáže hlášku o obnově, doplněk z `installed_addons` se nainstaluje znovu, domovy jsou beze změny a událost je v záznamech; s nepoškozeným diskem se jen smaže `system_disk_unsafe_since` a nic se neobnovuje (`sandbox/R16`).
11. Automatický test: při selhání `apt-get purge` zůstane doplněk v `installed_addons`, okno ho neukáže jako odinstalovaný, ukáže „Odinstalace se nezdařila“ s důvodem a Zkusit znovu, záznamy obsahují událost s důvodem a žádný balíček mimo seznam přidaných balíčků doplňku nezmizel (`addons/R3`).
12. Automatický test: během automatické opakované instalace doplňku po startu Linuxu je doplněk v Nastavení ve stavu „instaluje se“ s neaktivními tlačítky; pokus o druhé spuštění instalace nezaloží souběžnou instalaci, okno dál ukazuje běžící instalaci a záznamy obsahují odmítnuté spuštění (`addons/R3`). Totéž platí pro automatickou instalaci po přerušené odinstalaci a po obnově systémové části (`sandbox/R16`).
13. Automatický test: během automatické instalace Prohlížeče (po přerušené odinstalaci) diagnostika krok webového serveru a vestavěného prohlížeče přeskočí s textem „Doplněk Prohlížeč se právě instaluje; po dokončení spusťte kontrolu znovu.“ a nečeká; ukončený vestavěný prohlížeč během instalace nepřidá do okna žádnou chybu a `take_screenshot` vrátí `addon_preparing`. Po dokončení instalace diagnostika projde (`addons/R4`, `ui/R5`, `addons/R2`).
14. Automatický test: po odinstalaci Prohlížeče přerušené během `apt-get purge` a nové instalaci ukáže Nastavení nenulovou velikost a další odinstalace balíčky doplňku odstraní; balíček vyžádaný agentem zůstane (`addons/R3`).
