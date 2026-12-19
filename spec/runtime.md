# Běhové uspořádání

Popisuje Windows; rozdíly na Macu jsou v `macos.md`, na Ubuntu v `ubuntu.md`. Kód závislý na systému je oddělený od společného, který se testuje na všech.

## Zásada: skládat z hotového

Vlastní kód je jen pravidlo (co je povoleno) a propojení hotových částí. Vlastní souborový systém, protokol ani program běžící v Linuxu nevzniká. Kdyby některá hotová část v prototypu nevyhověla, implementátor ji nenahrazuje vlastním složitým řešením, ale nahlásí to editorovi specifikace.

| Potřeba | Hotová část |
|---|---|
| emulace | Windows: QEMU (přibalené) pro svůj procesor, softwarový režim TCG; Mac: Virtualization.framework; Ubuntu: QEMU (přibalené) s KVM, jinak TCG |
| Linux | Alpine, balíčky z jeho repozitáře, skripty v `sh` |
| spojení s Linuxem, příkazy, výstupy, tunely | OpenSSH `sshd -i` v Linuxu, klient SSH v Rustu (`russh`) |
| složka projektu v Linuxu | `sshfs` v režimu `passive` proti SFTP serveru v jádře (`russh-sftp`) |
| přístup k souborům omezený na složku | `cap-std` |
| MCP | šablona, featura `mcp` (`rmcp`) |
| sledování změn v počítači | `notify` |
| tajemství, koš | `keyring` (Správce pověření, Klíčenka, Secret Service), na Macu navíc `chacha20poly1305` (`macos.md` §Tajemství), `trash` |
| oddělení sítě projektů | síťové jmenné prostory Linuxu |
| snímek stránky | Chromium řízené přes DevTools protokol |
| záloha | `git` v Linuxu |

Konkrétní knihovny smí implementátor zaměnit za rovnocenné hotové. Všechny musí jít sestavit `make windows` pro `x86_64` i `aarch64`, `make linux` a společné i pro Mac (`aarch64`); ověří se to dřív, než se na nich staví.

## Procesy ve Windows

Jádro, okno, jediná instance, roura mezi nimi a ukončení jsou ze šablony (§Běh na pozadí s ikonou, featura `tray`), stejně jako spojka, kterou spouští agent. Navíc:

| Proces | Kdy běží | Práva |
|---|---|---|
| emulátor (QEMU) | `features/sandbox/linux.md` | AppContainer bez oprávnění |
| Chromium | jen po dobu jednoho snímku nebo zjištění stavu | vlastní sandbox Chromia, síť jen přes jádro |

- Veškerá práce appky běží v jádru (parametr `work`): emulátor, spojení s Linuxem, soubory, proxy, MCP i záloha. Okno ji jen zobrazuje a zadává zprávami (`ui/R9`, limit 50 MB v klidu v `platform/R8`).
- MCP server a spojka jsou ze šablony (§Místní MCP server, featura `mcp`) beze změny (`features/mcp/connection.md`). Spojení spojky po představení nese jen zprávy MCP, nastavení, aktualizaci ani ukončení přes něj zadat nejde.
- `russh` běží na témže runtime `tokio` jako MCP server (`Host::handle`), vlastní nezakládá.
- Emulátor a Chromium jsou v objektu Job, který je při konci jádra ukončí, i po jeho pádu. Jinak by držely soubory instalace a zablokovaly aktualizaci.
- MCP ani ovládání nenaslouchá na žádném síťovém portu. Na síti naslouchají jen zpřístupněné servery (`features/network/published-servers.md`) a po dobu snímku proxy pro Chromium, vždy jen na loopbacku (`network/R13`).
- Volání Windows bez bezpečné náhrady (AppContainer a spuštění procesu v něm, Job, konzole pro `--test`, ukončení kopie spojky při odinstalaci, zjištění programu, který drží port, uvolnění místa na disku) patří do `src/win32/` podle šablony §Volání systému s `unsafe`.

## Ukončení

Funkce vrácená z `work` má podle šablony 5 sekund. Jádro proto při ukončení appky, odhlášení i aktualizaci přestane přijímat volání, nechá Linux zapsat data na disk (`sync`), vypne ho a nejpozději po 4 s emulátor ukončí násilně. Zavření relací MCP (šablona, až 4 s) a vypnutí Linuxu běží souběžně, aby se obojí vešlo do limitu. Rozpracovaná volání skončí chybou.

## Zátěž v klidu (`platform/R16`)

Limity: bez Linuxu nejvýš 1 %, s nečinným Linuxem nejvýš 3 % výkonu jednoho jádra; průměr za 60 s, součet všech procesů appky.

- **Nic se nezjišťuje opakovaným dotazováním**, dokud jde čekat na událost: vlákna jádra, okna, spojky, brány `netgate` i init skript čekají blokujícím voláním nebo na oznámení systému, bez krátkých uspání ve smyčce. Pravidelná činnost smí běžet nejvýš jednou za 30 s a jen ta, kterou specifikace jmenuje.
- **Okno** se překreslí jen po vstupu uživatele, zprávě od jádra nebo změně zobrazeného času, a to nejvýš jednou za minutu. Animace běží, jen dokud trvá práce, kterou ukazuje. Skryté okno se nepřekresluje.
- **Dotaz, zda Linux odpovídá** (`features/app/logging.md` §Pád a nefunkční části), jde po otevřeném řídicím spojení a nezakládá nové.
- **Linux:** jádro bez pravidelného tiku na nečinném procesoru (`NO_HZ_IDLE`), v obrazu běží jen služby, které appka potřebuje, bez plánovače úloh. Po dokončení práce nezůstane běžet žádný její proces, spojení ani Chromium.

**Měření** dělá `scripts/measure_idle.py` z času procesoru, který všem procesům appky započítal systém: jádro, okno, spojka, emulátor, na Macu i systémový proces virtualizace. Spustí diagnostiku celého řetězce (`features/app/diagnostics.md`), 30 s po jejím konci měří 60 s a vypíše součet i podíl každého procesu. Pak vypne Linux a po dalších 30 s měří znovu. Obojí s otevřeným i skrytým oknem. Nad limitem skončí chybou. Měří se vydaná verze balíčku, ne ladicí.

## Spojení jádra s Linuxem

1. QEMU má jedno virtio-serial zařízení s 31 porty, každý je napojený na vlastní rouru ve Windows. Port 1 je řídicí, porty 2 až 31 jsou projektové; číslo 0 si QEMU vyhrazuje pro konzoli. QEMU nemá žádnou síťovou kartu ani sdílení disku (`sandbox/R3`).
2. Při každém startu jádro vygeneruje nové SSH klíče pro obě strany a předá je Linuxu přes `fw_cfg`. Nikam se neukládají.
3. Jádro se při startu emulátoru připojí ke všem rourám a drží je připojené, dokud emulátor běží: QEMU na všechny čeká a odpojenou rouru znovu neotevře. Spojení SSH se na portu střídají. Každé nové začíná pozdravem s náhodným číslem, které druhá strana potvrdí; zbytky předchozího spojení obě strany zahodí a `sshd` předchozího spojení předtím skončí. Pozdrav jen srovnává proud dat, totožnost ověřují klíče SSH.
4. `sshd -i` nikdy nečte port přímo, čekání nad ním občas neprobudí nová data a příkaz se zasekne. Port čte `cat` a `sshd` dostává data rourou.
5. Init spustí na řídicím portu `sshd -i` pro roota. Řídicí spojení používá jen jádro a spouští přes něj jen pevně dané skripty z obrazu.
6. Při prvním použití povoleného projektu (`features/mcp/project-access.md`) jádro řídicím spojením založí uživatele (`projects/R2`), síťový jmenný prostor jen s loopbackem a na volném portu spustí v tomto prostoru `sshd -i`, který přijme pouze uživatele tohoto projektu.
7. Spojení projektu nese všechno jeho: příkazy (kanál SSH s odděleným stdout, stderr a návratovým kódem), složku `~/project` (SFTP), zpětný tunel brány `netgate` k jádru a přímé tunely ke zpřístupněným serverům. **Projekt je vždy určen spojením, nikdy údajem z Linuxu.**
8. Dojdou-li porty, uvolní se projekt nejdéle bez požadavku a bez běžících příkazů; není-li takový, agent dostane srozumitelnou chybu.

Díky samostatnému síťovému prostoru smí dva projekty používat stejný port, aniž by se ovlivnily (`mcp/R9`).

## Hranice důvěry

- Nedůvěryhodné je vše z Linuxu (i od roota), obsah stránek i argumenty MCP. Jádro je kontroluje samo.
- Emulátor nemá přístup ani ke kořenové složce: soubory projektů dostává jen přes SFTP jádra a jen u projektů s platným povolením (`sandbox/R7`, `sandbox/R8`).
- Proces téhož uživatele počítače, který běží mimo appku, se za útočníka nepovažuje.

## Záznamy o činnosti

Popisuje `features/app/logging.md`. Nic se nikam neodesílá (`success-criteria/R1`).

## Co ověřit prototypem jako první

Pro Windows; pro Mac je seznam v `macos.md`.

Pořadí podle rizika; spuštění na Windows dělá člověk. Dokud bod neprojde, nestaví se na něm další funkce.

Body 1 až 3 prošly 11. 12. 2026 ve Windows 10.0.26300 a smí se na nich stavět. Zbývají body 4 až 8.

1. **Ověřeno.** QEMU v AppContaineru bez správce: TCG běží, jádro se připojí ke všem 31 portům, program v téže izolaci nečte cizí soubory a nemá síť.
2. **Ověřeno.** `sshd -i` nad virtio-serial portem: 5 opakovaných spojení na jednom portu, 5 projektů současně, 500 příkazů za sebou za 18 s, 20 najednou za 0,8 s.
3. **Ověřeno.** `sshfs -o passive` proti SFTP v jádře: čtení, zápis, chráněné soubory, uložení verze gitem, `uv venv`, instalace balíčku Pythonu. Na 5 000 souborech: zápis 178 s (asi 36 ms na soubor), `git add` 187 s, `git status` 15 s, výpis 6 s. Zápis mnoha malých souborů je známý limit: patří do `doc/operations.md` a agent má pravidlo, jak se mu vyhnout (`features/mcp/interface.md`).
4. Paměť celé appky: 50 MB v klidu, 700 MB s Linuxem při běžné práci, 800 MB při příkazu, který vyčerpá paměť Linuxu, 1 GB se snímkem (`platform/R8`), poslední tři i s otevřeným oknem; doba startu na počítači se 4 jádry. Zatím změřeno jen QEMU, nejvýš 523 MB, a opakovaný start za 8 s; první start jednou trval přes 30 s.
5. Dotyk nadřazené složky: nový stav ve výpisu po vytvoření, přejmenování i smazání je **ověřený** v Linuxu appky (do 0,3 s). Zbývá, zda změnu zaznamená samotný Vite; `sparse-checkout` s chráněnými soubory (`features/github/backup.md`); Vite v `~/project` s balíčky v `~/node_modules`.
6. Propojení agentů a text do pokynů projektu (`features/mcp/connection.md` §Ověření).
7. Defender ve výchozím nastavení (`platform/R9`), i jeho vliv na první start.
8. Zátěž v klidu podle §Zátěž v klidu (`platform/R16`), hlavně nečinný Linux v softwarové emulaci. Nevejde-li se do 3 % ani po odstranění zbytečných probuzení, nahlásit editorovi specifikace s podílem jednotlivých procesů.
