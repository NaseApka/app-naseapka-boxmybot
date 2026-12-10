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
instalace na čistém Ubuntu je v `.github/workflows/ci.yml`.

Verze knihoven zamyká `Cargo.lock`. Licence, které smějí mít, určuje
`.cargo/deny.toml` a hlídá je CI (`cargo deny check licenses`): nic, co by
vyžadovalo zveřejnit kód appky.

## Prototyp Linuxu

`make prototype` sestaví `dist/naseapka-mcp-buddy-prototype.zip`: QEMU pro
Windows, obraz Linuxu z balíčků Alpine a program, který ve Windows vyzkouší,
co appka od Linuxu potřebuje, a zapíše výsledek do `vm/report.txt`. Do
balíčku appky se nedostane. Obraz staví `package/vm/build.sh` na Linuxu bez
práv správce; stahuje z `dl-cdn.alpinelinux.org` a `qemu.weilnetz.de`
v pevných verzích s kontrolním součtem. Kód je za featurou `vm`.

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

## Nové vydání

Vydání je commit v `main`, který prošel CI, se zvýšenou `version`
v `Cargo.toml`. `make linux` a `make windows` z něj postaví binárky do
`dist/` pojmenované podle verze. Má-li appka automatickou aktualizaci,
vydání na GitHubu založí CI po pushnutí tagu `v<verze>`.
