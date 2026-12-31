# Stav 31. 12. 2026 (přerušeno na žádost člověka)

## Hotové (necommitnuto, commituje app-release-lead)
- Všechny opravy do rc.16 (U-143 až U-167, samooprava, QMP zápis bez vyprazdňování, ui/R17) a opravné verze:
  - 0.3.1: clippy items-after-test-module.
  - 0.3.2: v nástrojích z Alpine chyběl zstd → package/vm/build.sh.
  - 0.3.3: `qmp_exchange` omezen přes cfg na systémy mimo macOS.
  - 0.3.4: required_files = sources-debian/alpine/msys2.
- Verze je 0.3.4 v Cargo.toml, Cargo.lock a doc/boxmybot.
- Ověřeno pro 0.3.4:
  - make check, make dev a make windows-dev OK.
  - clippy -D warnings pro Linux, Windows i macOS (stable i 1.101).
  - make prebuilt (Python 3.12, čistý target) OK.
  - make release-files OK.
  - release.py sign/verify/notes/scripts s testovacím klíčem OK.
  - check_package_size notes OK.

## Rozpracované
- Nic. Hlášení 0.3.4 vedoucímu (86bc8432e898) čeká na schválení člověkem.

## Další krok
- Počkat na výsledek release v0.3.4 od app-release-lead. Případný pád opravit a vždy lokálně projít odpovídající job z release.yml.
- check_package_size check: lokální zip z windows-dev (profil fast) měl 250,8 MB, tedy nad limitem 250 MB (R20). Releasový zip je menší, ale pokud CI spadne na velikosti, je to první podezření.
- Pak U-163 (antivirus na Linuxu): v `diagnostics_run.rs` převést prázdný `reported_antivirus()` na None, přidat unit test a záznam v changelogu.

## Čeká na jiné
- Spec editor: U-145 (05cfee5b2328), U-146 UI (b674ba0f81a6), U-143 (4041aafc48a5), U-144 (3cb97779619c).
- Otevřené U-116, U-117.
- Neověřeno: Windows živě (QMP v AppContainer), aarch64 obraz za běhu, macOS, U-166 souběh živě, šablona z odkazu proti serveru.

## Trvalé poznámky
- Po každém vm_* hned vm_release; ubuntu používá tester.
- pc-mamka a pc-tatka nepoužívat.
- Při dalších instrukcích primárně aktualizovat dokumentaci (doc/).
- Mounty nejdou přes sed -i: zapisovat Pythonem (open r+, truncate).
- Kroky publish lokálně: scratchpad pub_run.py nastaví release.KEYS na kopii tests/fixtures/release/test-key.pem (primary/backup), RELEASE_SIGNING_KEY = test-key-private.pem.
