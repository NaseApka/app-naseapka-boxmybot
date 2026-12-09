<!-- KOSTRA: tenhle dokument ještě nikdo nevyplnil; implementátor appky tuhle značku odstraní -->
<!--
Tenhle dokument je určený zákazníkovi, ne nám. Píše ho implementátor appky
ze specifikace a deklarací appky (architecture.md §Provozní dokumentace appky);
ručně se do něj nedopisuje. Fakta se neopisují — mají zdroj v deklaracích.
-->
# naseapka-mcp-buddy — vývoj

## Lokální spuštění

```
cargo run
```

## Nástroje

_Toolchain Rustu (stable, `clippy`, `rustfmt`), cíle `x86_64-unknown-linux-gnu`
a `x86_64-pc-windows-gnu`, linker `x86_64-w64-mingw32-gcc` a systémové
knihovny pro okno (X11/Wayland/GL). Zdroj: `Cargo.toml`, `.cargo/config.toml`
a README._

## Testy

```
make check
```

_Co testy pokrývají. Zdroj: CI a `Makefile`._

## Nové vydání

Vydání je commit v `main`, který prošel CI, se zvýšenou `version`
v `Cargo.toml`. `make linux` a `make windows` z něj postaví binárky do
`dist/` pojmenované podle verze.

_Co appka k vydání přidává navíc, pokud vůbec._
