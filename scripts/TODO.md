# TODO — rust-desktop-implementer (stav 2026-12-12)

## Stav (přerušeno 2026-12-12 na pokyn člověka)
**Hotové:** jádro s MCP a spojkou, projekty a soubory, okno, ikona (zviditelněná v liště), instalátor, Linux v jádru
(příkazy, čekání na start, restart při zaseknutí), zkouška ve Windows VM (instalace, odinstalace, Claude i Codex).
Šablona převedená na v24 (Linuxové jádro s ikonou, instalační skripty, požadavky v `[package.metadata.install]`),
licence GPL-3.0-or-later, `linux_min_os`. `make check` i `make windows` prochází. Šablona a architektura potvrzené
celé; changelog doplněný o „Příkazy v odděleném Linuxu“.

**Rozpracované:** nic napůl napsaného v kódu. Nepotvrzené generace `spec-*` (od `spec-f8bb2c02` po `spec-6855cae5`)
čekají na implementaci plánu níže. Čeká na člověka: zda poslat editorovi požadavků doplnění `platform/R3` o podpisu
QEMU (vypršelý certifikát, nepodepsané DLL). Otevřený požadavek na architekturu `8ce33751d1a2` (spolehlivost `vm_put`).

**Další krok:** bod 1 plánu pokračuje přenosem: hotová je čistá logika (2026-12-11) — `domains.rs` (`Protocol`,
`Permission` = trojice, sady `SETS`/`SetRef`, `grants`, `refusal_without_grant`, `Reason`, `BlockedConnection`),
`store.rs` (`allowed_sets`, `allow_set`/`remove_set`, `local_network_allowed` podle trojice, `agent_manages_domains`
odstraněno), `proxy_policy.rs` (rozpoznání: `check_start`, `HttpGate` s Host a WebSocket po 101, `ftps_command`,
`check_ftps_data`, `TcpWatch`, texty 403/502). Zbývá: program `netgate` v obrazu (x86_64 i aarch64, DNS se syntetickými
adresami 100.64/10, `SO_ORIGINAL_DST`, nftables při založení uživatele), zpětný tunel v jádru s kontrolou, pasivní
data FTPS podle řídicího spojení, ukončení spojení po odebrání povolení, `request_domain` s protokolem/portem/`reason`,
`list_blocked_connections`, `blocked_connections` v `run_command`, ověřit obsah sad proti skutečnému stahování.
Potom `publish_server` a prohlížeč (zkouška s webem chovatele holubů).

## Generace `spec-71321823` (nepotvrzená, nic neimplementováno)
Záloha nastavení: místo `machines/<machine_id>/` složky `backups/<backup_id>/` s `backup.json`, výchozí „Hlavní záloha“
sdílená počítači, konflikt commitu přes API = načíst a zapsat znovu, seznam záloh a kontrolní hodnota kódu (age
se známým textem) v `mcp-buddy-backup.json`, jeden kód na repozitář, „Založit další zálohu“ (`backup/R7`), nový kód
přešifruje jen vlastní zálohu. Patří k bodu 5 plánu (záloha nastavení dosud není). Návod k propojení: věta o souběhu
obou agentů (`mcp/R9`) + kritérium 8 – ověřit souběh Claude a Codexu ve Windows VM.

## Generace `spec-667552f1` (nepotvrzená, nic neimplementováno)
Stav práce na projektu (`ui/R13`, `ProjectActivity` jen v paměti jádra): agent/Linux/příkazy na pozadí v řádku
projektu a detailu, změna do 2 s posláním oknu (ne dotazováním), značka připojení na ikoně a „Připojení agenti: N“.
Navazuje na okno s detailem projektu a zprávy `ipc::Message`.

## Generace `spec-78f5522f`, `spec-33a22730`, `spec-c3bbd2a3`, `spec-96bee4d7`, `spec-eae495a2`, `spec-0110c9ba`, `spec-6855cae5` (nepotvrzené)

- `spec-6855cae5`: mění jen `TODO.md` specifikace, pro appku nic.

- `spec-0110c9ba`: `linux_min_os` hotové. `first_run_switches = "separate-account"` zapsat spolu s úvodní obrazovkou (bod 3, `--separate-account` v `src/cli.rs`); `required_files = "sources-{version}.tar"` a `package/release-files.sh` s archivem GPL (bod 7).

- `spec-eae495a2` (GPL-3.0-or-later): `LICENSE`, `Cargo.toml` `license`, README a seznam v `.cargo/deny.toml` hotové; `cargo deny` lokálně není, ověří CI. Zbývá: veřejný repozitář na GitHubu (rozhodne člověk), archiv zdrojů GPL (bod 7).
Hotové: čekání až 30 s na start Linuxu (`sandbox/R10`), zviditelnění ikony v liště (`ui/R6`, `tray_promoted`).
Zbývá, v navrženém pořadí (nejdřív to, co mění hotový kód a co blokuje zkoušku s webem):
1. Síť přes bránu `netgate` (`features/network/domains.md`): trojice doména–protokol–port, rozpoznání protokolu,
   `BlockedConnection`, sady `github` a `npm`, odstranění `agent_manages_domains`; `request_domain` s `reason`,
   `list_blocked_connections`. Nahrazuje dosud nezapojenou proxy (`proxy_policy`, `domains`, `store`). Brána je program
   v obrazu Linuxu pro `x86_64` i `aarch64`.
2. `publish_server` a vestavěný prohlížeč (`take_screenshot`, `get_page_status` s `device`) – potřebuje to zkouška s webem.
3. Úvodní obrazovka (`ui/R11`, `account_choice`, `--separate-account`) a režim okna (`ui_mode`, `ui/R12`).
4. Změny, stavy a verze (`features/github/changes.md`, nástroje git) – po zapojení gitu přes `gitsvc`.
5. Vzdálené servery SFTP/FTPS (`features/remote/files.md`, `suppaftp`), šablony projektů (`features/templates/templates.md`),
   záloha nastavení (`features/backup/settings.md`, `age`, `qrcode`, `rqrr`).
6. Obraz: ImageMagick s HEIC/JPEG/PNG/WebP, `exiftool`, `tools.yaml` pro `instructions` (`mcp/R16`).
7. Windows na ARM (`WINDOWS_ARCHS := x86_64 aarch64`, QEMU pro `aarch64`, obraz `aarch64`), archiv zdrojů GPL
   (`sources-<verze>.tar`, `THIRD_PARTY.md` generovaný), Ubuntu (čeká na šablonu).
Upřesnění z `spec-c3bbd2a3` a `spec-96bee4d7` (vše zatím neimplementované): automatická změna „Neuložené úpravy z …“
větví `change/<datum>-unsaved-<HHMM>`, verzi nejde smazat ani přejmenovat, samostatně povolená adresa přežije změnu sady,
zip šablony nejvýš 50 MB, projekt ze šablony má první stav bez značky verze, obnova vyjmenuje projekty bez složky.
Před každou knihovnou ověřit sestavení pro `x86_64-pc-windows-gnu` i `aarch64-pc-windows-gnullvm`.

## Zkouška rychlosti na webu (zadal Jarek 2026-12-11, čeká na funkce)
Ve virtuálních Windows říct Claude i Codexu: „vyrob jednoduchý web chovatele holubů“ (jeho chovy, jaké holuby pěstuje).
Agent web vyrobí, pustí server s hot reloadem a web je vidět ve vestavěném prohlížeči agenta; další instrukce se
v něm hned projeví. Změřit čas od zadání po první zobrazení a od další instrukce po obnovení stránky.
Chybí k tomu `publish_server` (`features/network/published-servers.md`) a pro balíčky z npm proxy s doménami.
Jarek chce počkat na další požadavky, kde má být připojení prohlížeče; zkoušku pustit, až dorazí a budou hotové.

## Zkušební Windows (`vm_*`)
Ověřeno 2026-12-11 ve Windows 11: instalace, nová verze přes starou za běhu Linuxu s připojenými agenty, odinstalace
s daty i bez nich, nová instalace se zachovanými daty, výběr složky, spouštění po přihlášení (jen zápis), Claude
(záložka Code) i Codex: `list_projects` a `run_command`, i po výměně verze bez restartu agenta. Chat v Claude se jen připojil.
- Klávesnice je česká: text vkládat schránkou (`Set-Clipboard` s `desktop=true`, potom `ctrl+v`).
- Instalátor nahrát `vm_put` bez `path` (s cestou spojení spadlo a vznikl prázdný soubor). Disk `R:` po přepsání souboru chvíli
  vrací chybu čtení a instalátor se pak tiše nespustí: zkopírovat na `C:` a před spuštěním porovnat SHA-256.
- Složka projektů je `C:\Users\jarek\buddy-test\projekty`, spojka vedle ní. Claude má server
  v `%LOCALAPPDATA%\Claude-Data\claude_pzs8sxrjxfjjc\claude_desktop_config.json`, Codex v `.codex\config.toml`.
  Původní nastavení agentů je v `C:\Windows\Temp\buddytest`.

Šablona v22 je převzatá (podepsaný popis vydání; `release.yml` ani `macos.yml` ještě neběžely, `update_url` čeká na spec), featura `mcp` zapnutá. Okno umí první spuštění (výběr kořenové složky s náhledem podsložek),
seznam projektů a hlášku při nedostupné složce. Zapnutá je featura `tray` a instalátor; spouštění po
přihlášení se zapne jednou (`autostart::initialize`). Agenta jde připojit jen ručně, návod v okně chybí.

Nepotvrzené generace `spec-*` (`spec-90779502` a `spec-2011d077` jsou hotové celé): `spec-f8bb2c02` je z větší části neimplementovaná a potvrzení
novější by posunulo i ji. Ze `spec-7feb1c6b` zbývá: ukončení Linuxu do 4 s,
`--test` s konzolí, paměť v Nastavení.
Ze `spec-f33ed7e7` je hotové: data projektu podle cesty složky, chybějící projekt, připojení a smazání dat
(`store::attach`, `store::delete_data`, `State::find_project`), zákaz nových odkazů, tlačítko Změnit, kontrola
licencí v CI. Zbývá: totéž v okně a v jádru (viz níže), záloha (`github/*`), upozornění na riziko v detailu projektu.

Ze `spec-9ddd37be` a `spec-050b4381` (dokumentace pro školení, `doc/mcp-buddy/`) a `spec-94a159b5` je hotové všechno, co jde bez nových
funkcí. **S každou novou funkcí** upravit `mcp-interface.md` (nástroj přesunout z tabulky „zatím nefungují“ do vlastního
nadpisu, ukázku z běhu na emulátoru), `capabilities.md` §Co zatím nefunguje, `limitations.md` a `connecting-agents.md`.
Se zvýšením verze i `README.md` a `installation.md` (hlídá test). Postupy ve Windows podle dokumentace nikdo neprošel.

## Hotová pravidla (modul → spec)
- `domains`, `domain_requests`, `proxy_policy`, `store` → `features/network/domains.md`, `entities.md`
  (včetně původu výjimky a kontroly SNI ze spec-55e665ea a spec-c05d6117)
- `project_fs`, `protected`, `file_tools` → `features/projects/files.md`, souborové nástroje MCP
- `tools` (i `init_git`), `agents`, `vault`, `connect` → `features/mcp/connection.md`, `interface.md`
- `projects`, `ports`, `output`, `secrets` (limit 2 560 bajtů), `root_dir`, `settings`

## Ve Windows zkontroluje člověk
- Ikona okna, `.exe`, instalátoru a zástupce (šablona v17); paměť otevřeného okna s Direct3D (limit 700 MB s Linuxem
  platí i s otevřeným oknem, `runtime.md` bod 4).

## Linux v jádru (`linux.rs`, hotovo 2026-12-11, příkaz ve Windows ověřený)
Stavy a start na požadavek bez limitu, vypnutí po 30 minutách, `run_command`, příkazy na pozadí, celý výstup
v `~/tmp/output/`, čtení z `~/tmp`, ukončení příkazu se vším, co spustil (řídicí skupiny v `/run/cgroup`), QEMU a obraz
v balíčku. Testy na emulátoru: `BUDDY_VM=<složka> cargo test --test linux`. Zbývá:
- „Vypnout Linux“ v nabídce ikony, potvrzení při běžících příkazech, stav Linuxu a chyba startu v okně.
- Konec projektu při zmizení složky nebo změně kořene (`Running::projects`), `pending_home_removals`, obnova prostředí.
- Tajemství: `Command::secrets` je připravené i s maskováním, nástroje zatím předávají prázdný seznam.
- Šifrovaný swap, hláška při nedostatku paměti, čas po uspání, `install_package`, sledování změn z Windows.
- Proxy a domény: do té doby příkazy nemají internet a agent to má v pravidlech.
- Cesta k disku se znaky mimo kódovou stránku Windows (jméno uživatele): QEMU ji nejspíš neotevře, vyzkoušet.
- Zamknout verze balíčků Alpine, `THIRD_PARTY.md` doplnit o licence (`spec/TODO.md` bod 2).

## Zbývá napojit
- `proxy_policy`: přenos (tunel, překlad jmen, `own` = adresy tohoto počítače, ukončení spojení po
  odebrání výjimky). `store::sync_domains` volat po každé změně `projects.yaml`.
- `output::Masker`: po změně tajemství maskovat i starou hodnotu u běžících příkazů.
- `secrets`: uložení do úložiště pověření jako bajty UTF-8 (`set_secret`, ne `set_password`).
- `project_fs`: výpis složky při každém zápisu kvůli velikosti písmen změřit na 5 000 souborech.
- Text nastavení agentů: přesné klíče až po prototypu (`connection.md` §Ověření).
- Pravidla pro agenta a `doc/operations.md`: známý limit „jen HTTP(S)“ a oddělení projektů.
- Okno: návod k propojení, detail projektu, žádosti o doménu, stav ikony `attention`, paměť pro Linux.
- Okno: chybějící projekty s Připojit a Smazat data. Stav zapisuje jen jádro, okno potřebuje zprávy `ipc::Message`;
  dřív, než nějaká funkce začne data projektu vytvářet, by nebylo co ukázat.
- Propojení: ověření je celé ze šablony, jádro, spojka, přehled agentů v okně a nástroje pro projekty a soubory hotové
  s testy. Chybí návod v okně: `.mcpb` (manifest 0.3, `server.type: binary`, `command: server/<název>`, `.exe` si
  doplní Claude), text pro Codex a Claude, kopie spojky v místních datech. Blokuje to dokumentace agentů: klíče
  bezpečného nastavení nejsou ověřené, domény `developers.openai.com` a `code.claude.com` jsou z kontejneru nedostupné.
- Linux: globální konfigurace gitu jen pro `~/project`, autor bez účtu `MCP Buddy user` (`github/R12`), git v projektu
  zálohovaný není; pravidla o stahování cizích repozitářů doplnit do `tools::INSTRUCTIONS` s příkazy (`github/R13`).
- Servery: dočasná adresa přejde zpět na stálou, detail ukáže program držící port (`src/win32`).
- Nástroje, které Linux nepotřebují a chybí: `get_environment`, `request_domain`, `list_blocked_domains` (čekají na okno
  s žádostmi). Pravidla pro agenta (`tools::INSTRUCTIONS`) obsahují
  jen to, co už platí; doplnit s dalšími nástroji.
- `russh` přesunout na runtime jádra (`Host::handle`), vypnutí Linuxu souběžně s `mcp.stop()`.
- `cleanup::run` vždy, i bez smazání dat (`platform/R13`): zbývá ukončit a smazat kopii spojky
  a v `state.yaml` vymazat `github_account`. Úložiště pověření a spouštění po přihlášení jsou hotové. Odinstalátor na konci připomene odebrání propojení v agentech, až půjdou připojit.
- `store::delete_data` vrací `project_id`, volající smaže jeho tajemství; `pending_home_removals` uklidit při startu
  Linuxu. Smazání projektu: nejdřív koš (`trash`), pak `delete_data`. Zrušit i otevřené `domain_requests`.
- Převod formátu `settings.yaml`, `projects.yaml`, `state.yaml` s kopií: až s první změnou formátu po prvním vydání.
- Balíček: texty licencí knihoven v Rustu a `THIRD_PARTY.md` (`constraints/R5`), spolu s QEMU v `package/prepare.sh`.
- `store::state_path()` je v místních datech; jádro i úklid stav čtou a zapisují přes něj.

## Blokováno
- Mac (`spec/macos.md`, `spec-d5eba6ee`): `MACOS := 0`, čeká na šablonu (ikona, MCP, ostrý podpis) a na skutečný
  Mac. Zapne se s prvním prototypem (`MACOS_MIN := 15.0`, oprávnění virtualizace v `installer/entitlements/`, volání
  systému v `src/macos/` přes `objc2`). Hotová společná pravidla, testovaná na Linuxu: porovnání názvů s Unicode, neviditelné znaky, `..namedfork`,
  zachování práv souboru (`projects`, `protected`, `project_fs`).
  Jde dělat i bez Macu: `package/prebuild.sh` (obrazy pro oba systémy, `prepare.sh` je přibalí), obraz pro `aarch64` ze stejných skriptů (`package/vm/build.sh`), klíče SSH první zprávou řídicího
  portu místo `fw_cfg`. Prototyp s Virtualization.framework jde sestavit jen na Macu nebo v CI.
  Zbývá: nevhodné kořenové složky (`/Users`, `~/Library`), texty okna podle systému, odinstalace z Nastavení; do
  `doc/operations.md` limit: starší nebo jiný Mac odmítne appku sám systém vlastní hláškou.
- Šablona v26 převzatá: skutečné klíče vydání, `auto-update` zapnutá, `make linux`/`windows` prochází.
  Neověřeno: aktualizace proti skutečnému vydání (ještě žádné není); `RELEASE_SIGNING_KEY` nastavuje člověk.
  Ze `spec-7f0e3afa` (nepotvrzená) zbývá návod ke stažení v `README.md` (instalační příkaz s touto adresou).
- Otevřené body ve `spec/TODO.md`; zdrojové kódy GPL programů z obrazu Linuxu (bod 2) zatím neimplementovat.
- `doc/operations.md` popisuje současný stav; s každou funkcí doplnit (data, volání ven, přístupové údaje, limity).

## Knihovny (překlad pro `x86_64-pc-windows-gnu` ověřený 10. 12., slinkování a běh ne)
`russh` 0.66 s `default-features = false, features = ["ring"]` (výchozí `aws-lc` chce NASM), `russh-sftp` 4,
`rmcp` 3 (`server`), `notify` 9, `keyring` 4, `trash` 5, `rappct` 0.13, `tokio`. Žádná není GPL.

## Neověřené na Windows
Windows 10, Defender, skutečné přihlášení, jediná instance, junction a krátké názvy 8.3 v `project_fs`, atomické přejmenování, síťové cesty v `root_dir`.

## Prototyp Linuxu (feature `vm`, `make prototype`)
Body 1–3 a paměť z bodu 4 z `spec/runtime.md` prošly 2026-12-11 ve Windows 10.0.26300 (0 chyb), featura `vm` se smí
zapojit do jádra. Zbývá: Vite a `sparse-checkout` (bod 5), snímek stránky, paměť v klidu, počítač se 4 jádry, Defender.
- Časy ve Windows: QEMU 6 s, Linux 5 s, další start celkem 8 s, projekt 1 s, příkaz 37 ms; 5 000 zapsaných souborů
  178 s, `git add` 187 s, `git status` 15 s, výpis 6 s; 50 MB výstupu 16 s. Paměť QEMU 302 MB po startu, nejvýš 523 MB.
  Měřeno ve virtuálním počítači (KVM na Core Ultra 7 255H, 8 GB RAM, disk SATA). Měl 8 vCPU jako 8 patic, Windows
  z nich používaly jen 2, emulátor tedy nejspíš dostal 1 procesor. Zopakovat s 1 paticí a 4 jádry (emulátor dostane 2).
- První start po zkopírování jednou trval přes 30 s (nejspíš antivirus); limit je 120 s, okno to má ukázat.
- Zápis mnoha malých souborů (`vm_speed.rs`, řádky `SPEED` v prototypu), změřeno v kontejneru: na soubor připadá 6 zpráv
  SFTP, u `git add` 20, každá čeká 4–5 ms. Kontroly appky jsou jen 2–4 % času, šifra nehraje roli (ChaCha20 i AES
  stejně), `negative_timeout=1` taky ne. Čeká se na průchod `cat` → `sshd` → `sshfs`; čtyři zápisy najednou jsou 5× rychlejší.
  `sshfs` přímo na samostatném portu bez SSH je asi 2× rychlejší (zápis 13 místo 25 ms, `git add` 43 místo 78 ms).
  Cena: druhý port pro projekt (31 portů = nejvýš 15 projektů), spouští ho řídicí spojení, port nesmí být dostupný
  projektu. Po potvrzení ve Windows navrhnout editorovi specifikace (`runtime.md` §Spojení jádra s Linuxem).
- Virtuální Windows (11. 12., 2 jádra × 2 vlákna): čítač cyklů procesoru (TSC) běžel několikrát rychleji než časovače,
  Linux se zasekl („soft lockup“) nebo nenaběhl („IO-APIC + timer doesn't work“). Proto `-cpu max,tsc=off` a
  `no_timer_check`; rychlost tady beze změny, ve Windows Linux naběhl. Prototyp porovnává hodiny obou stran.
- **Kolik procesorů emulátoru, není rozhodnuté** (`--compare`). V kontejneru je 1 nejrychlejší (zápis 9 ms na soubor proti
  23 se 4), ve virtuálních Windows naopak 2 (37 proti 56 ms). Měření z Windows ale kazí pomalé hodiny: jedno přečtení
  5,4 µs (běžně pod 0,1), v Linuxu 16 µs, a totéž nastavení dalo jednou 73 a jednou 37 ms. Nejspíš chybí `hypervclock`
  ve virtuálu; hostitel je v pořádku. Opakovat po nápravě, nejlíp i na skutečném počítači.
- Windows, 2 procesory emulátoru (11. 12., celý test prošel kromě chybného měření hodin): zápis 73 ms na soubor, bez SSH 34;
  `git add` 214, bez SSH 148; 5 000 souborů 208 s a `git add` 466 s (s 1 procesorem dřív 178 a 187 s). Paměť 504 MB.
- **Appka je ve Windows znát** (v Linuxu ne; i to mohou zkreslovat pomalé hodiny): z `git add` 37–60 ms na soubor. `lstat` 1,3 ms, `open` 2,9, `rename` 6,4.
  Příčina: `ProjectFs::resolve` ověřuje každou úroveň cesty znovu od kořene a operace pak cestu prochází ještě jednou;
  `check_change` a `check_case_all` vypisují tytéž složky. Vrátit z `resolve` otevřenou nadřazenou složku a vlastnosti,
  výpisy v rámci jedné operace sdílet. Až po výsledku `--compare`.
- `rappct` předává prázdný seznam schopností neplatně, proto spouští `win32/isolated.rs`. Cesty k diskům QEMU musí
  začínat `\\?\` (`vm_process::without_drive`), i budoucí `swap.qcow2`.
- `vm_process` (QEMU, AppContainer: profil a práva `rappct`, spuštění `win32`, porty), `vm_link` (SSH po portu), `sftp` (server nad `ProjectFs`),
  `package/vm/` (obraz, init, `serve-port`, `project-start`).
- Port 0 si nechává QEMU, řídicí je 1, celkem 31. Roury ve Windows zůstávají otevřené, SSH spojení se na nich střídají.
- `sshd` nesmí číst port přímo: čekání v `poll()` občas neprobudí nová data (asi 1 příkaz ze 100). Čte ho `cat` přes rouru.
- Časy tady: start 7 s, 5 000 zapsaných souborů 104 s, `git add` 5 000 souborů 120 s, `git status` 3 s, 50 MB výstupu 4 s.
  Paměť QEMU 310 MB po startu, 540 MB po zátěži (`-m 512`).
- Místní QEMU: `package/vm/build.sh <práce> <vm>`; emulátor je alpinový balíček spuštěný přes jeho `ld-musl`.
- Verze balíčků Alpine zatím nejsou zamčené (`packages.lock` je jen výpis); zamknout před zařazením do balíčku.

## Nástroje
`cargo audit` a `cargo deny`: nejsou v image, instalovat do scratchpadu.
