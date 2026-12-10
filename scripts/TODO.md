# TODO — rust-desktop-implementer (stav 2026-12-10)

Šablona v12 je převzatá (v5–v12). Okno umí první spuštění (výběr kořenové složky s náhledem podsložek),
seznam projektů a hlášku při nedostupné složce. Zapnutá je featura `tray` a instalátor; spouštění po
přihlášení se zapne jednou (`autostart::initialize`). Agenta zatím připojit nejde.

Nepotvrzené generace `spec-*` (všech osm): `spec-f8bb2c02` je z větší části neimplementovaná a potvrzení
novější by posunulo i ji. Ze `spec-7feb1c6b` zbývá: spojka `<app-id>-connect`, ukončení Linuxu do 4 s,
úklid profilu AppContaineru a úložiště pověření v `cleanup::run`, `--test` s konzolí, paměť v Nastavení.
Ze `spec-f33ed7e7` je hotové: data projektu podle cesty složky, chybějící projekt, připojení a smazání dat
(`store::attach`, `store::delete_data`, `State::find_project`), zákaz nových odkazů, tlačítko Změnit, kontrola
licencí v CI. Zbývá: totéž v okně a v jádru (viz níže), záloha (`github/*`), upozornění na riziko v detailu projektu.

## Hotová pravidla (modul → spec)
- `domains`, `domain_requests`, `proxy_policy`, `store` → `features/network/domains.md`, `entities.md`
  (včetně původu výjimky a kontroly SNI ze spec-55e665ea a spec-c05d6117)
- `project_fs`, `protected`, `file_tools` → `features/projects/files.md`, souborové nástroje MCP
- `projects`, `ports`, `output`, `secrets` (limit 2 560 bajtů, párování), `root_dir`, `settings`

## Zbývá napojit
- `proxy_policy`: přenos (tunel, překlad jmen, `own` = adresy tohoto počítače, ukončení spojení po
  odebrání výjimky). `store::sync_domains` volat po každé změně `projects.yaml`.
- `output::Masker`: po změně tajemství maskovat i starou hodnotu u běžících příkazů.
- `secrets`: uložení do úložiště pověření jako bajty UTF-8 (`set_secret`, ne `set_password`).
- `project_fs`: výpis složky při každém zápisu kvůli velikosti písmen změřit na 5 000 souborech.
- Text nastavení agentů: přesné klíče až po prototypu (`connection.md` §Ověření).
- Pravidla pro agenta a `doc/operations.md`: známý limit „jen HTTP(S)“ a oddělení projektů.
- Okno: propojení agentů, detail projektu, žádosti o doménu, stav ikony `attention`, paměť pro Linux.
- Okno: chybějící projekty s Připojit a Smazat data. Stav zapisuje jen jádro, okno potřebuje zprávy `ipc::Message`;
  dřív, než nějaká funkce začne data projektu vytvářet, by nebylo co ukázat.
- `store::delete_data` vrací `project_id`, volající smaže jeho tajemství; `pending_home_removals` uklidit při startu
  Linuxu. Smazání projektu: nejdřív koš (`trash`), pak `delete_data`. Zrušit i otevřené `domain_requests`.
- Převod formátu `settings.yaml`, `projects.yaml`, `state.yaml` s kopií: až s první změnou formátu po prvním vydání.
- Balíček: texty licencí knihoven v Rustu a `THIRD_PARTY.md` (`constraints/R5`), spolu s QEMU v `package/prepare.sh`.
- `store::state_path()` je v místních datech; jádro i úklid stav čtou a zapisují přes něj.

## Blokováno
- Prototyp (první krok podle `spec/runtime.md`): domény `dl-cdn.alpinelinux.org` a `qemu.weilnetz.de`,
  žádost o povolení odeslaná 10. 12., čeká na člověka.
- Automatická aktualizace: featura `auto-update` je vypnutá, šablona ji dovoluje jen s veřejným repem
  a to je soukromé. Zdroj aktualizací je ve `spec/TODO.md` bod 1 otevřený.
- Otevřené body ve `spec/TODO.md`; zdrojové kódy GPL programů z obrazu Linuxu (bod 2) zatím neimplementovat.
- `doc/operations.md` je kostra, dokud appka nefunguje; `check_docs.py` a tím CI proto neprojde.

## Knihovny (překlad pro `x86_64-pc-windows-gnu` ověřený 10. 12., slinkování a běh ne)
`russh` 0.66 s `default-features = false, features = ["ring"]` (výchozí `aws-lc` chce NASM), `russh-sftp` 4,
`rmcp` 3 (`server`), `notify` 9, `keyring` 4, `trash` 5, `rappct` 0.13, `tokio`. Žádná není GPL.

## Neověřené na Windows
Vše; hlavně výběr složky (`rfd`), ikona, jediná instance, instalátor, spouštění po přihlášení, junction a krátké názvy 8.3 v `project_fs`, atomické přejmenování, síťové cesty v `root_dir`.

## Další krok
Po povolení domén prototyp bodů 1–4 z `spec/runtime.md` (a bod 5: dotyk složky u Vite, `sparse-checkout`)
a balíček do `dist/` k vyzkoušení člověkem.
`cargo audit` a `cargo deny`: nejsou v image, instalovat do scratchpadu.
