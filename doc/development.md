# MCP Buddy — vývoj

## Lokální spuštění

```
cargo run
```

## Nástroje

Rust (stable, verze nejméně podle `rust-version` v `Cargo.toml`) s `clippy`
a `rustfmt`, cíle `x86_64-unknown-linux-gnu` a `x86_64-pc-windows-gnu`, linker
`x86_64-w64-mingw32-gcc` (balíček `gcc-mingw-w64-x86-64`), `zip`, `nsis`
a na Linuxu systémové knihovny pro okno (X11/Wayland/GL). Přesný postup
instalace na čistém Ubuntu je v `.github/workflows/release.yml`.

Verze knihoven zamyká `Cargo.lock`. Licence, které smějí mít, určuje
`.cargo/deny.toml` a hlídá je CI (`cargo deny check licenses`): nic, co by
vyžadovalo zveřejnit kód appky.

## Linux v balíčku a prototyp

QEMU pro Windows a obraz Linuxu do balíčku stáhne a sestaví `make prebuilt`
(`package/prebuild.sh`). Spusť ho před `make windows`; výsledek v `dist/prebuilt/`
stačí obnovit po změně v `package/vm/`. Obraz staví `package/vm/build.sh` na
Linuxu bez práv správce; stahuje z `dl-cdn.alpinelinux.org`
a `qemu.weilnetz.de` s kontrolním součtem.

`tests/linux.rs` zkouší příkazy na skutečném emulátoru. V CI nic nedělá; pustí
se s proměnnou `BUDDY_VM`, která vede na složku s obrazem a podsložkou `qemu`.

`make prototype` sestaví `dist/naseapka-mcp-buddy-prototype.zip`: QEMU pro
Windows, obraz Linuxu z balíčků Alpine a program, který ve Windows vyzkouší,
co appka od Linuxu potřebuje, a zapíše výsledek do `vm/report.txt`. Soubory si
před zkouškou zkopíruje do místních dat uživatele a po ní je smaže. Do
balíčku appky se nedostane.

## Uspořádání kódu

Pravidla (co je povoleno) leží v samostatných modulech knihovny `src/` bez
okna a bez sítě, `app.rs` jen vykresluje. K souborům projektu vede jediná
cesta přes `project_fs.rs`; seznam chráněných souborů je v `protected.rs`
a výchozí povolené domény v `domains.rs`.

## Testy

```
make check
```

Spustí kontrolu formátu, statickou kontrolu pro Linux i Windows a testy.
`tests/project_access.rs` zkouší dostat se ze složky projektu nebo změnit
chráněný soubor; každý takový pokus musí selhat. Testy běží na Linuxu, chování
na Windows ověřuje před vydáním člověk.

## Dokumentace pro školení

`doc/mcp-buddy/` čte editor školení, který z repozitáře nevidí nic jiného.
Mění se spolu s chováním, které popisuje; co appka ještě neumí, je označené
„Zatím nefunguje“. Testy hlídají, že `mcp-interface.md` popisuje přesně
nabízené nástroje a jejich parametry, že verze v `README.md` odpovídá
`Cargo.toml` a že odkazy nevedou mimo složku.

## Nové vydání

Vydání je commit v `main`, který prošel CI, se zvýšenou `version`
v `Cargo.toml`. `make prebuilt linux windows` z něj postaví balíčky do
`dist/` pojmenované podle verze.

Na GitHubu běží při změně v `main` a u pull requestu jen kontroly
(`ci.yml`), balíčky se tam nestaví. Po pushnutí tagu `v<verze>` postaví
`release.yml` balíčky všech zapnutých platforem, podepíše popis vydání
`release.json`, vyrobí instalační skripty a založí vydání. Další soubory
vydání (např. archiv zdrojů) vyrábí `package/release-files.sh`
(`make release-files`); ty, bez kterých vydání nesmí vyjít, jsou
v `required_files` v `Cargo.toml`. `macos.yml` staví balíček pro macOS jen
ručně k vyzkoušení; dokud je v `Makefile` `MACOS := 0`, nestaví nic.

`release.json` obsahuje i `installed_files`: pro každý balíček relativní
cestu a SHA-256 každého souboru, který se instaluje (spočítané z obsahu
archivu; instalátor instaluje obsah archivu téže verze a procesoru).
`release.py notes dist` z něj vyrobí tabulku, kterou `release.yml` vloží
do popisu vydání. Appka si otisk bere, když antivirus zablokuje její
součást (text pro AI v okně).

Před pushnutím tagu člověk odešle balíčky pro Windows (instalátor a programy
z instalace, sestavené v CI, se stejnými SHA-256 jako ve vydání) Microsoftu
ke kontrole: formulář pro vývojáře softwaru v Microsoft Security
Intelligence, „software bez škodlivého kódu“. Číslo podání zapíše do popisu
vydání. Automaticky to nejde: formulář vyžaduje přihlášení účtem Microsoft
a veřejné rozhraní pro odesílání nemá.

Před prvním vydáním nastaví člověk v repu na GitHubu:

1. Settings → Environments → `release`: tajemství `RELEASE_SIGNING_KEY`
   (hlavní soukromý klíč vydání NašíApky) a v „Deployment branches and
   tags“ jen tagy `v*`.
2. Settings → Rules → Rulesets: pravidlo pro tagy `v*`, které jejich
   vytvoření a smazání povolí jen správcům repa.
3. V `Cargo.toml` v `[package.metadata.release]` zvolit `channel`
   (`SPEC.md` šablony §Cesty vydání). U `github`: `update_url` je
   `https://github.com/<vlastník>/<repo>/releases/latest/download`, repo
   je veřejné a v Settings → General → Releases je zapnuté „Enable release
   immutability“. Ověření: `gh api repos/<vlastník>/<repo>/immutable-releases`
   vrátí `"enabled":true`.

Klíče se vyrábějí jednou pro všechny appky (`python3 scripts/release.py
keygen <adresář>`), veřejné leží v `installer/release-keys/`. Automatická
aktualizace je zatím vypnutá, protože adresa vydání (`update_url`
v `Cargo.toml`) není určená.
