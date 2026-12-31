# Běhové uspořádání

Popisuje Windows; rozdíly na Macu jsou v `macos.md`, na Ubuntu v `ubuntu.md`. Kód závislý na systému je oddělený od společného, který se testuje na všech.

## Zásada: skládat z hotového

Vlastní kód je jen pravidlo (co je povoleno) a propojení hotových částí. Vlastní souborový systém, protokol ani program běžící v Linuxu nevzniká. Kdyby některá hotová část v prototypu nevyhověla, implementátor ji nenahrazuje vlastním složitým řešením, ale nahlásí to editorovi specifikace.

| Potřeba | Hotová část |
|---|---|
| emulace | Windows: QEMU (přibalené) pro svůj procesor, softwarový režim TCG, nebo WHPX, je-li zapnutá (`features/sandbox/linux.md` §Rychlá virtualizace ve Windows); Mac: Virtualization.framework; Ubuntu: QEMU (přibalené) s KVM, jinak TCG |
| Linux | minimální Debian, balíčky z jeho repozitáře (`apt`), skripty v `sh` |
| spojení s Linuxem, příkazy, výstupy, tunely | OpenSSH `sshd -i` v Linuxu, klient SSH v Rustu (`russh`) |
| složka projektu v Linuxu | `sshfs` v režimu `passive` proti SFTP serveru v jádře (`russh-sftp`), přednostně na vyhrazeném datovém portu (§Datový port složky projektu) |
| přístup k souborům omezený na složku | `cap-std` |
| MCP | šablona, featura `mcp` (`rmcp`) |
| sledování změn v počítači | `notify` |
| tajemství, koš | `keyring` (Správce pověření, Klíčenka, Secret Service), na Macu navíc `chacha20poly1305` (`macos.md` §Tajemství), `trash` |
| oddělení sítě projektů | síťové jmenné prostory Linuxu |
| snímek stránky, ovládání agentem | doplněk: Chromium z Debianu v Linuxu řízené přes DevTools protokol (`features/browser/page.md`, `features/browser/control.md`) |
| ruční okno prohlížeče | doplněk: `Xvfb`, `x11vnc`, `websockify` a klient `novnc` z Debianu (`features/browser/control.md` §Ruční okno) |
| záloha | `git` v Linuxu |

Konkrétní knihovny smí implementátor zaměnit za rovnocenné hotové. Všechny musí jít sestavit `make windows` pro `x86_64` i `aarch64`, `make linux` a společné i pro Mac (`aarch64`); ověří se to dřív, než se na nich staví.

## Procesy ve Windows

Jádro, okno, jediná instance, roura mezi nimi a ukončení jsou ze šablony (§Běh na pozadí s ikonou, featura `tray`), stejně jako spojka, kterou spouští agent. Navíc:

| Proces | Kdy běží | Práva |
|---|---|---|
| emulátor (QEMU) | `features/sandbox/linux.md` | AppContainer bez oprávnění, s WHPX jen schopnost `hypervisorPlatform` |

- Veškerá práce appky běží v jádru (parametr `work`): emulátor, spojení s Linuxem, soubory, proxy, MCP i záloha. Okno ji jen zobrazuje a zadává zprávami (`ui/R9`, limit 50 MB v klidu v `platform/R8`).
- MCP server a spojka jsou ze šablony (§Místní MCP server, featura `mcp`) beze změny (`features/mcp/connection.md`). Spojení spojky po představení nese jen zprávy MCP, nastavení, aktualizaci ani ukončení přes něj zadat nejde.
- `russh` běží na témže runtime `tokio` jako MCP server (`Host::handle`), vlastní nezakládá.
- Prohlížeč na počítači neběží, jen v Linuxu (`browser/R1`). Emulátor je v objektu Job, který je při konci jádra ukončí, i po jeho pádu. Jinak by držely soubory instalace a zablokovaly aktualizaci.
- MCP ani ovládání nenaslouchá na žádném síťovém portu. Na síti naslouchají jen zpřístupněné servery (`features/network/published-servers.md`), vždy jen na loopbacku (`network/R13`).
- Volání Windows bez bezpečné náhrady (AppContainer a spuštění procesu v něm, Job, konzole pro `--test`, ukončení kopie spojky při odinstalaci, zjištění programu, který drží port, uvolnění místa na disku) patří do `src/win32/` podle šablony §Volání systému s `unsafe`.

## Ukončení

Funkce vrácená z `work` má podle šablony 5 sekund. Jádro proto při ukončení appky, odhlášení i aktualizaci přestane přijímat volání, nechá Linux zapsat data na disk (`sync`), vypne ho a nejpozději po 4 s emulátor ukončí násilně. Zavření relací MCP (šablona, až 4 s) a vypnutí Linuxu běží souběžně, aby se obojí vešlo do limitu. Rozpracovaná volání skončí chybou. Vypnutím Linuxu skončí i příkazy, prohlížeč a ostatní doplňky.

**Před aktualizací a odinstalací** (`platform/R19`) platí přesné pořadí a soubory se mění až po něm:

1. Jádro přejde do stavu `updating` a každé nové volání nástroje i nové spojení spojky odmítne výsledkem s chybou `app_updating`: „BoxMyBot is being updated or closed. Wait about a minute and call the tool again.“ Čekající žádosti agenta zamítne. Jádro důvod ukončení nerozlišuje: při `--quit` od instalátoru i odinstalátoru (šablona předává jen `--quit --confirm`) i před automatickou aktualizací platí tentýž stav a tatáž odpověď. Samostatná odpověď pro odinstalaci není.
2. Běží-li příkazy na pozadí (`mcp/R15`), okno je vyjmenuje a aktualizace či odinstalace čeká na potvrzení uživatele; Zrušit vrátí jádro do běžného stavu a nic se nezmění.
3. Ukončí příkazy, prohlížeč a instalace doplňků, nechá Linux zapsat data (`sync`) a vypne ho; emulátor nejpozději po 4 s násilně. Jádro ověří, že žádný jeho proces emulátoru (ve Windows v objektu Job) neběží.
4. Teprve potom předá řízení aktualizaci nebo úklidu šablony, které soubory mění.

Ve Windows ruční instalace i odinstalace volají `--quit --confirm` (šablona v59 §Instalátor pro Windows, Ukončení běžící appky). Jádro zaregistruje v `work` kontrolu `handle.set_quit_check`, která bez blokování vrátí výčet běžících příkazů na pozadí (bod 2), nebo `None`; potvrzení pak ukáže okno šablony a Zrušit vrátí kód 11, instalace či odinstalace skončí beze změny a jádro se vrátí do běžného stavu. Tichá instalace se neptá; před automatickou aktualizací se ptá appka sama podle bodu 2. Na Macu a Ubuntu odinstalace z okna potvrzení má.

Agent, který se ozve, když jádro kvůli aktualizaci už skončilo a nové ještě neběží, dostane od spojky text ze značky `core-updating` (šablona v58 §Místní MCP server); `tools::updating_message` vrací stejný text jako `app_updating` v bodě 1. Po startu nové verze se spojka připojí sama (`features/mcp/connection.md`).

## Zátěž v klidu (`platform/R16`)

Limity: bez Linuxu nejvýš 1 %, s nečinným Linuxem nejvýš 3 % výkonu jednoho jádra; průměr za 60 s, součet všech procesů appky.

- **Nic se nezjišťuje opakovaným dotazováním**, dokud jde čekat na událost: vlákna jádra, okna, spojky, brány `netgate` i init skript čekají blokujícím voláním nebo na oznámení systému, bez krátkých uspání ve smyčce. Pravidelná činnost smí běžet nejvýš jednou za 30 s a jen ta, kterou specifikace jmenuje.
- **Okno** se překreslí jen po vstupu uživatele, zprávě od jádra nebo změně zobrazeného času, a to nejvýš jednou za minutu. Animace běží, jen dokud trvá práce, kterou ukazuje. Skryté okno se nepřekresluje.
- **Dotaz, zda Linux odpovídá** (`features/app/logging.md` §Pád a nefunkční části), jde po otevřeném řídicím spojení a nezakládá nové.
- **Linux:** jádro bez pravidelného tiku na nečinném procesoru (`NO_HZ_IDLE`), v obrazu běží jen služby, které appka potřebuje, bez plánovače úloh. Po dokončení práce nezůstane běžet žádný její proces, spojení ani prohlížeč.

**Měření** dělá `scripts/measure_idle.py` z času procesoru, který všem procesům appky započítal systém: jádro, okno, spojka, emulátor, na Macu i systémový proces virtualizace. Spustí diagnostiku celého řetězce (`features/app/diagnostics.md`), 30 s po jejím konci měří 60 s a vypíše součet i podíl každého procesu. Pak vypne Linux a po dalších 30 s měří znovu. Obojí s otevřeným i skrytým oknem. Nad limitem skončí chybou. Měří se vydaná verze balíčku, ne ladicí.

## Spojení jádra s Linuxem

1. QEMU má jedno virtio-serial zařízení s 31 porty, každý je napojený na vlastní rouru ve Windows. Port 1 je řídicí, porty 2 až 31 jsou projektové; číslo 0 si QEMU vyhrazuje pro konzoli. QEMU nemá žádnou síťovou kartu ani sdílení disku (`sandbox/R3`).
2. Při každém startu jádro vygeneruje nové SSH klíče pro obě strany a předá je Linuxu přes `fw_cfg`. Nikam se neukládají.
3. Jádro se při startu emulátoru připojí ke všem rourám a drží je připojené, dokud emulátor běží: QEMU na všechny čeká a odpojenou rouru znovu neotevře. Spojení SSH se na portu střídají. Každé nové začíná pozdravem s náhodným číslem, které druhá strana potvrdí; zbytky předchozího spojení obě strany zahodí a `sshd` předchozího spojení předtím skončí. Pozdrav jen srovnává proud dat, totožnost ověřují klíče SSH.
4. `sshd -i` nikdy nečte port přímo, čekání nad ním občas neprobudí nová data a příkaz se zasekne. Port čte `cat` a `sshd` dostává data rourou.
5. Init spustí na řídicím portu `sshd -i` pro roota. Řídicí spojení používá jen jádro a spouští přes něj jen pevně dané skripty z obrazu.
6. Při prvním použití povoleného projektu (`features/mcp/project-access.md`) jádro řídicím spojením založí uživatele (`projects/R2`), síťový jmenný prostor jen s loopbackem a na volném portu spustí v tomto prostoru `sshd -i`, který přijme pouze uživatele tohoto projektu.
7. Spojení projektu nese všechno jeho: příkazy (kanál SSH s odděleným stdout, stderr a návratovým kódem), složku `~/project` (SFTP; s datovým portem jen její připojení a odpojení, §Datový port složky projektu), zpětný tunel brány `netgate` k jádru a přímé tunely ke zpřístupněným serverům. **Projekt je vždy určen spojením, nikdy údajem z Linuxu.**
8. Dojdou-li porty, uvolní se projekt nejdéle bez požadavku a bez běžících příkazů; není-li takový, agent dostane srozumitelnou chybu. Datové porty se pro spojení SSH neberou, dokud jsou přidělené (§Datový port složky projektu).

## Datový port složky projektu (`sandbox/R17`, `sandbox/R18`)

Složka `~/project` se přednostně připojuje přímým SFTP na vyhrazeném portu virtio-serial, bez SSH a bez šifrování souborových dat; podklad je `req/analysis/direct-sftp.md` a `req/analysis/local-sftp.md`. Spojení projektu přes SSH dál nese příkazy, tunely a řízení připojení.

1. **Přidělení.** Datový port dostane projekt z projektových portů 2–31, jen když po přidělení zůstane aspoň 5 portů volných pro spojení SSH. Jinak se složka připojí SFTP přes SSH jako dosud a funguje stejně, jen pomaleji. Po dobu běhu emulátoru patří datový port jedinému projektu (`project_id`) a jedné úplné cestě jeho složky; po uzavření projektu (`projects/R19`) zůstává přidělený a týž projekt ho při dalším použití dostane znovu. Přidělení se drží jen v paměti jádra.
2. **Spárování** při každém připojení: jádro pošle řídicím spojením pevně danému skriptu `project-mount` dvojici náhodných 128bitových značek. Skript otevře port (zařízení přístupné jen rootovi) a přečte první značku; jádro ji na portu pošle a skript ji porovná, pak skript pošle druhou a jádro ji porovná. Teprve po potvrzení shody řídicím spojením jádro spustí nad portem SFTP server s `ProjectFs` nad složkou, kterou samo vybralo, a skript předá otevřený port procesu `sshfs -o passive,default_permissions` pod uživatelem projektu (bez `allow_other`). Při neshodě nebo chybě se připojení zastaví, port se vyřadí do restartu emulátoru a složka se připojí SFTP přes SSH. Na neověřené SFTP se nikdy nepřechází jinak.

   **Ztráta připojení.** `sshfs` běží pod uživatelem projektu, takže ho agent může ukončit. Před každým příkazem projektu jádro ověří, že `~/project` je připojený; když není, příkaz nespustí, projekt uzavře (`end_project`: skončí i jeho příkazy na pozadí a servery, protože by jinak zapisovaly do prázdného adresáře místo do složky projektu) a připojí ho znovu. Nepovede-li se to, volání vrátí `project_folder_lost` s radou zavolat `close_project`.
3. **Kontroly** jsou stejné jako přes SSH: každý požadavek prochází `ProjectFs` (`features/projects/files.md`), projekt a složku určuje jádro přidělením, nikdy údaj z Linuxu (`runtime.md` §Hranice důvěry).
4. **Konec relace** (uzavření projektu, odebrání posledního povolení, Zastavit práci, odpojení před obnovou prostředí): jádro hned přestane přijímat nové požadavky, probudí čekající čtení i zápis a počká, až doběhnou rozpracované diskové operace a `ProjectFs` se uvolní; teprve pak smí port znovu použít. Zápis, jehož výsledek je nejistý, se neopakuje. Nepotvrdí-li se konec do 5 s, port se vyřadí do restartu emulátoru. Stejně se ukončuje i SFTP přes SSH.
5. **Změna složky** (připojení k jiné složce, `projects/R17`) port vyřadí do restartu emulátoru a nové připojení dostane jiný port.
6. Platí na všech systémech; na Macu jsou porty konzole virtio stejné (`macos.md`).

**Měření** (`sandbox/R17`): `scripts/measure_project_files.py` změří tutéž pevnou sadu nad toutéž složkou projektu dvakrát: z Linuxu přes datový port a přímo v systému počítače (nativní proces skriptu nad složkou na disku). Sada: čtení a zápis souboru 1 GiB, 128 náhodných čtení po 4 KiB, `git status` nad projektem s 5 000 soubory a odezva krátkého příkazu v Linuxu během přenosu 1 GiB. Každou variantu pustí aspoň pětkrát se střídáním pořadí a porovná mediány: zápis 1 GiB a náhodné čtení 4 KiB z Linuxu nejvýš 10× pomalejší než přímo na disku, čtení 1 GiB nejvýš 20× pomalejší, `git status` z Linuxu nejvýš 1 s, ve Windows nejvýš 4 s, a krátký příkaz do 1 s. Skript vypíše i naměřené poměry. Nesplněné kritérium ukončí skript chybou. Spouští se před vydáním na každém podporovaném systému s rychlou virtualizací (Windows s WHPX, macOS podle `macos.md`, Ubuntu s KVM); v softwarovém režimu TCG stropy neplatí a skript ho odmítne měřit. Výsledky jdou do popisu vydání (`sandbox/R17`). Testovací volba `--files-transport ssh` zůstává jen pro diagnostiku.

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

Body 1 až 3 prošly 11. 12. 2026 ve Windows 10.0.26300 s obrazem z Alpine; s Debianem se opakují (bod 9). Zbývají body 4 až 11.

1. **Ověřeno.** QEMU v AppContaineru bez správce: TCG běží, jádro se připojí ke všem 31 portům, program v téže izolaci nečte cizí soubory a nemá síť.
2. **Ověřeno.** `sshd -i` nad virtio-serial portem: 5 opakovaných spojení na jednom portu, 5 projektů současně, 500 příkazů za sebou za 18 s, 20 najednou za 0,8 s.
3. **Ověřeno.** `sshfs -o passive` proti SFTP v jádře: čtení, zápis, chráněné soubory, uložení verze gitem, `uv venv`, instalace balíčku Pythonu. Na 5 000 souborech: zápis 178 s (asi 36 ms na soubor), `git add` 187 s, `git status` 15 s, výpis 6 s. Zápis mnoha malých souborů je známý limit: patří do `doc/operations.md` a agent má pravidlo, jak se mu vyhnout (`features/mcp/interface.md`).
4. Paměť celé appky: 50 MB v klidu, 700 MB s Linuxem při běžné práci, 800 MB při příkazu, který vyčerpá paměť Linuxu, 1 GB se snímkem (`platform/R8`), poslední tři i s otevřeným oknem; doba startu na počítači se 4 jádry. Zatím změřeno jen QEMU, nejvýš 523 MB, a opakovaný start za 8 s; první start jednou trval přes 30 s.
5. Dotyk nadřazené složky: nový stav ve výpisu po vytvoření, přejmenování i smazání je **ověřený** v Linuxu appky (do 0,3 s). Zbývá, zda změnu zaznamená samotný Vite; `sparse-checkout` s chráněnými soubory (`features/github/backup.md`); Vite v `~/project` s balíčky v `~/node_modules`.
6. Propojení agentů a text do pokynů projektu (`features/mcp/connection.md` §Ověření).
7. Defender ve výchozím nastavení (`platform/R9`), i jeho vliv na první start.
8. Zátěž v klidu podle §Zátěž v klidu (`platform/R16`), hlavně nečinný Linux v softwarové emulaci. Nevejde-li se do 3 % ani po odstranění zbytečných probuzení, nahlásit editorovi specifikace s podílem jednotlivých procesů.
9. Obraz z Debianu místo Alpine: body 1 až 3 a 8 znovu (start, `sshd -i`, `sshfs`, zátěž v klidu), velikost obrazu a balíčku a doba prvního startu proti Alpine.
10. QEMU s `-accel whpx` v AppContaineru bez správce na x86-64 i Windows na ARM, po zapnutí funkce a restartu, s jedinou schopností navíc `hypervisorPlatform` podle `features/sandbox/linux.md` §Rychlá virtualizace ve Windows (bez ní vrací E_ACCESSDENIED; **ověřeno** ve Windows 11, ve Windows 10 19045 WHPX v AppContaineru nejde ani s ní a appka běží v TCG); izolace podle bodu 1. Nejde-li to na ARM, nahlásit editorovi specifikace; izolace se jinak neuvolňuje.
11. Doplněk Prohlížeč v Linuxu: instalace z Debianu, sandbox Chromia v jádru Linuxu obrazu, snímek v TCG i s WHPX a KVM a paměť celé appky během snímku do 1 GB (`platform/R8`) při výchozí paměti Linuxu 512 MB. Nevejde-li se snímek do výchozí paměti Linuxu, nahlásit editorovi specifikace s naměřenými čísly. Ruční okno a relace agenta s profilem se ověřují při 1024 MB (`features/browser/control.md` §Paměť); paměť celé appky při nich nejvýš 1,5 GB (`platform/R8`).
12. Datový port a opětovné připojení (`sandbox/R18`, `projects/R3`, `projects/R4`): automatický test opakovaně připojuje a odpojuje projekty během zápisu. Rozlišuje nedoručený požadavek (zápis se neprovede) a provedený zápis s nedoručeným potvrzením (změna zůstane jen ve složce téhož projektu). Při zablokovaném výstupu i vyprázdnění port nedostane jiné spojení, dokud se `ProjectFs` staré relace neuvolní; starý zápis po konci selže a do jiného projektu se nic nezapíše. Totéž při souběžném připojování, pádu skriptu `project-mount`, zbytcích dat v portu, změně složky a odebrání povolení jednomu ze dvou agentů (`mcp/R22`). Ověřit i dlouhé čekání `sshfs` přímo na portu (bod 4 §Spojení jádra s Linuxem); zasekne-li se, nahlásit editorovi specifikace. Podklad: `req/analysis/local-sftp.md` §Předání portu a odebrání přístupu.
13. Přínos datového portu proti klientovi `russh` na dodávaném Debianu podle §Datový port složky projektu, Měření; nevyjde-li, nahlásit editorovi specifikace s čísly.
