# TODO — rust-desktop-implementer (stav 2026-12-10)

Šablona v15 je převzatá, featura `mcp` zapnutá. Okno umí první spuštění (výběr kořenové složky s náhledem podsložek),
seznam projektů a hlášku při nedostupné složce. Zapnutá je featura `tray` a instalátor; spouštění po
přihlášení se zapne jednou (`autostart::initialize`). Agenta zatím připojit nejde.

Nepotvrzené generace `spec-*` (všech třináct): `spec-f8bb2c02` je z větší části neimplementovaná a potvrzení
novější by posunulo i ji. Ze `spec-7feb1c6b` zbývá: ukončení Linuxu do 4 s,
`--test` s konzolí, paměť v Nastavení.
Ze `spec-f33ed7e7` je hotové: data projektu podle cesty složky, chybějící projekt, připojení a smazání dat
(`store::attach`, `store::delete_data`, `State::find_project`), zákaz nových odkazů, tlačítko Změnit, kontrola
licencí v CI. Zbývá: totéž v okně a v jádru (viz níže), záloha (`github/*`), upozornění na riziko v detailu projektu.

## Hotová pravidla (modul → spec)
- `domains`, `domain_requests`, `proxy_policy`, `store` → `features/network/domains.md`, `entities.md`
  (včetně původu výjimky a kontroly SNI ze spec-55e665ea a spec-c05d6117)
- `project_fs`, `protected`, `file_tools` → `features/projects/files.md`, souborové nástroje MCP
- `tools` (i `init_git`), `agents`, `vault`, `connect` → `features/mcp/connection.md`, `interface.md`
- `projects`, `ports`, `output`, `secrets` (limit 2 560 bajtů), `root_dir`, `settings`

## Čeká na ověření na GitHubu
- Po prvním běhu CI ověřit, že u něj je v Artifacts `packages` s instalátorem (šablona v15).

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
- `AgentClient::display_name`: názvy `claude-ai`, `claude-code`, `codex-mcp-client` ověřit na skutečných agentech.
- Linux: globální konfigurace gitu jen pro `~/project`, autor bez účtu `MCP Buddy user` (`github/R12`), git v projektu
  zálohovaný není; pravidla o stahování cizích repozitářů doplnit do `tools::INSTRUCTIONS` s příkazy (`github/R13`).
- Servery: dočasná adresa přejde zpět na stálou, detail ukáže program držící port (`src/win32`).
- Nástroje, které Linux nepotřebují a chybí: `get_environment`, `request_domain`, `list_blocked_domains` (čekají na okno
  s žádostmi). Cesty `~/tmp` nástroje odmítají, dokud není Linux. Pravidla pro agenta (`tools::INSTRUCTIONS`) obsahují
  jen to, co už platí; doplnit s dalšími nástroji.
- `russh` přesunout na runtime jádra (`Host::handle`), vypnutí Linuxu souběžně s `mcp.stop()`.
- `cleanup::run` vždy, i bez smazání dat (`platform/R13`): zbývá ukončit a smazat kopii spojky, profil AppContaineru
  a v `state.yaml` vymazat `github_account`. Úložiště pověření a spouštění po přihlášení jsou hotové. Odinstalátor na konci připomene odebrání propojení v agentech, až půjdou připojit.
- `store::delete_data` vrací `project_id`, volající smaže jeho tajemství; `pending_home_removals` uklidit při startu
  Linuxu. Smazání projektu: nejdřív koš (`trash`), pak `delete_data`. Zrušit i otevřené `domain_requests`.
- Převod formátu `settings.yaml`, `projects.yaml`, `state.yaml` s kopií: až s první změnou formátu po prvním vydání.
- Balíček: texty licencí knihoven v Rustu a `THIRD_PARTY.md` (`constraints/R5`), spolu s QEMU v `package/prepare.sh`.
- `store::state_path()` je v místních datech; jádro i úklid stav čtou a zapisují přes něj.

## Blokováno
- Automatická aktualizace: featura `auto-update` je vypnutá, šablona ji dovoluje jen s veřejným repem
  a to je soukromé. Zdroj aktualizací je ve `spec/TODO.md` bod 1 otevřený.
- Otevřené body ve `spec/TODO.md`; zdrojové kódy GPL programů z obrazu Linuxu (bod 2) zatím neimplementovat.
- `doc/operations.md` popisuje současný stav; s každou funkcí doplnit (data, volání ven, přístupové údaje, limity).

## Knihovny (překlad pro `x86_64-pc-windows-gnu` ověřený 10. 12., slinkování a běh ne)
`russh` 0.66 s `default-features = false, features = ["ring"]` (výchozí `aws-lc` chce NASM), `russh-sftp` 4,
`rmcp` 3 (`server`), `notify` 9, `keyring` 4, `trash` 5, `rappct` 0.13, `tokio`. Žádná není GPL.

## Neověřené na Windows
Vše; hlavně výběr složky (`rfd`), ikona, jediná instance, instalátor, spouštění po přihlášení, junction a krátké názvy 8.3 v `project_fs`, atomické přejmenování, síťové cesty v `root_dir`.

## Prototyp Linuxu (feature `vm`, `make prototype`)
V kontejneru s linuxovým QEMU prošly body 2–4 z `spec/runtime.md` celé. Na Windows čeká na člověka:
rozbalit `dist/naseapka-mcp-buddy-prototype.zip`, spustit `.exe`, poslat `vm/report.txt`.
- `vm_process` (QEMU, AppContainer přes `rappct`, porty), `vm_link` (SSH po portu), `sftp` (server nad `ProjectFs`),
  `package/vm/` (obraz, init, `serve-port`, `project-start`).
- Port 0 si nechává QEMU, řídicí je 1, celkem 31. Roury ve Windows zůstávají otevřené, SSH spojení se na nich střídají.
- `sshd` nesmí číst port přímo: čekání v `poll()` občas neprobudí nová data (asi 1 příkaz ze 100). Čte ho `cat` přes rouru.
- Časy tady: start 7 s, 5 000 zapsaných souborů 104 s, `git add` 5 000 souborů 120 s, `git status` 3 s, 50 MB výstupu 4 s.
  Paměť QEMU 310 MB po startu, 540 MB po zátěži (`-m 512`).
- Místní QEMU: `package/vm/build.sh <práce> <vm>`; emulátor je alpinový balíček spuštěný přes jeho `ld-musl`.
- `rappct` linkuje `Advapi32` s velkým písmenem: `package/vm/mingw-case`; při zařazení do appky patří do `.cargo/config.toml` (šablona).
- Verze balíčků Alpine zatím nejsou zamčené (`packages.lock` je jen výpis); zamknout před zařazením do balíčku.

## Další krok
Podle `report.txt` z Windows opravit, pak body 5–7 a napojení do jádra (parametr `work`): spojka, MCP, příkazy, proxy.
`cargo audit` a `cargo deny`: nejsou v image, instalovat do scratchpadu.
