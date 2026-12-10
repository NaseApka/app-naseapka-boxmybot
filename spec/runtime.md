# Běhové uspořádání

## Zásada: skládat z hotového

Vlastní kód je jen pravidlo (co je povoleno) a propojení hotových částí. Vlastní souborový systém, protokol ani program běžící v Linuxu nevzniká. Kdyby některá hotová část v prototypu nevyhověla, implementátor ji nenahrazuje vlastním složitým řešením, ale nahlásí to editorovi specifikace.

| Potřeba | Hotová část |
|---|---|
| emulace | QEMU pro Windows (přibalené), softwarový režim TCG |
| Linux | Alpine, balíčky z jeho repozitáře, skripty v `sh` |
| spojení s Linuxem, příkazy, výstupy, tunely | OpenSSH `sshd -i` v Linuxu, klient SSH v Rustu (`russh`) |
| složka projektu v Linuxu | `sshfs` v režimu `passive` proti SFTP serveru v jádře (`russh-sftp`) |
| přístup k souborům omezený na složku | `cap-std` |
| MCP | šablona, featura `mcp` (`rmcp`) |
| sledování změn ve Windows | `notify` |
| tajemství, koš | `keyring`, `trash` |
| oddělení sítě projektů | síťové jmenné prostory Linuxu |
| snímek stránky | Chromium řízené přes DevTools protokol |
| záloha | `git` v Linuxu |

Konkrétní knihovny smí implementátor zaměnit za rovnocenné hotové. Všechny musí jít sestavit `make windows` pro `x86_64`; ověří se to dřív, než se na nich staví.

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
- Volání Windows bez bezpečné náhrady (AppContainer a spuštění procesu v něm, Job, konzole pro `--test`, ukončení kopie spojky při odinstalaci, zjištění programu, který drží port, uvolnění místa na disku) patří do `src/win32/` podle šablony §Volání Windows API.

## Ukončení

Funkce vrácená z `work` má podle šablony 5 sekund. Jádro proto při ukončení appky, odhlášení i aktualizaci přestane přijímat volání, nechá Linux zapsat data na disk (`sync`), vypne ho a nejpozději po 4 s emulátor ukončí násilně. Zavření relací MCP (šablona, až 4 s) a vypnutí Linuxu běží souběžně, aby se obojí vešlo do limitu. Rozpracovaná volání skončí chybou.

## Spojení jádra s Linuxem

1. QEMU má jedno virtio-serial zařízení s 31 porty, každý je napojený na vlastní rouru ve Windows. Port 1 je řídicí, porty 2 až 31 jsou projektové; číslo 0 si QEMU vyhrazuje pro konzoli. QEMU nemá žádnou síťovou kartu ani sdílení disku (`sandbox/R3`).
2. Při každém startu jádro vygeneruje nové SSH klíče pro obě strany a předá je Linuxu přes `fw_cfg`. Nikam se neukládají.
3. Jádro se při startu emulátoru připojí ke všem rourám a drží je připojené, dokud emulátor běží: QEMU na všechny čeká a odpojenou rouru znovu neotevře. Spojení SSH se na portu střídají. Každé nové začíná pozdravem s náhodným číslem, které druhá strana potvrdí; zbytky předchozího spojení obě strany zahodí a `sshd` předchozího spojení předtím skončí. Pozdrav jen srovnává proud dat, totožnost ověřují klíče SSH.
4. `sshd -i` nikdy nečte port přímo, čekání nad ním občas neprobudí nová data a příkaz se zasekne. Port čte `cat` a `sshd` dostává data rourou.
5. Init spustí na řídicím portu `sshd -i` pro roota. Řídicí spojení používá jen jádro a spouští přes něj jen pevně dané skripty z obrazu.
6. Při prvním použití projektu jádro řídicím spojením založí uživatele (`projects/R2`), síťový jmenný prostor jen s loopbackem a na volném portu spustí v tomto prostoru `sshd -i`, který přijme pouze uživatele tohoto projektu.
7. Spojení projektu nese všechno jeho: příkazy (kanál SSH s odděleným stdout, stderr a návratovým kódem), složku `~/project` (SFTP), zpětný tunel k proxy a přímé tunely ke zpřístupněným serverům. **Projekt je vždy určen spojením, nikdy údajem z Linuxu.**
8. Dojdou-li porty, uvolní se projekt nejdéle bez požadavku a bez běžících příkazů; není-li takový, agent dostane srozumitelnou chybu.

Díky samostatnému síťovému prostoru smí dva projekty používat stejný port, aniž by se ovlivnily (`mcp/R9`).

## Hranice důvěry

- Nedůvěryhodné je vše z Linuxu (i od roota), obsah stránek i argumenty MCP. Jádro je kontroluje samo.
- Emulátor nemá přístup ani ke kořenové složce: soubory projektů dostává jen přes SFTP jádra. Je to přísnější, než dovoluje `sandbox/R7`.
- Proces téhož uživatele Windows, který běží mimo appku, se za útočníka nepovažuje.

## Protokolování

Jádro vede v adresáři cache šablony rotovaný protokol (5 souborů po 1 MB): události, chyby, starty a konce procesů, názvy projektů a domén. Nikdy obsah souborů, text příkazů, jejich výstup, tokeny ani tajemství. Nic se nikam neodesílá (`success-criteria/R1`).

## Co ověřit prototypem jako první

Pořadí podle rizika; spuštění na Windows dělá člověk. Dokud bod neprojde, nestaví se na něm další funkce.

1. Sestavení předepsaných knihoven `make windows`; QEMU v AppContaineru bez správce: TCG běží, roury portů vytvoří QEMU v prostoru `LOCAL\` a jádro se ke všem 31 připojí; trvalé připojení i střídání spojení na něm fungují.
2. `sshd -i` nad virtio-serial portem: opakované spojení na témže portu, 5 souběžných spojení, rychlost. S linuxovým QEMU 11.1.4 prošlo 1 500 příkazů bez zaseknutí; na Windows zbývá ověřit.
3. `sshfs -o passive` proti SFTP v jádře: čtení, zápis, `git status`, `uv venv`, instalace balíčku Pythonu; rychlost na 5 000 souborech.
4. Paměť: 50 MB v klidu, 700 MB s Linuxem, 1 GB se snímkem (`platform/R8`); doba startu na počítači se 4 jádry.
5. Dotyk nadřazené složky u Vite, `sparse-checkout` s chráněnými soubory (`features/github/backup.md`).
6. Vynucené nastavení agentů a propojení (`features/mcp/connection.md` §Ověření).
7. Defender ve výchozím nastavení (`platform/R9`).
