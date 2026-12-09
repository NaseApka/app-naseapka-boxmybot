# naseapka-mcp-buddy

Desktopová appka v Rustu (eframe/egui) vzniklá ze šablony
`template-rust-desktop`. Běží na Linuxu i Windows.

## Build

```sh
make linux     # dist/naseapka-mcp-buddy-<verze>-x86_64-linux
make windows   # dist/naseapka-mcp-buddy-<verze>-x86_64-windows.exe
```

Hotové binárky leží v `dist/` v kořeni repa (gitignorované). Verze je
`version` z `Cargo.toml`.

## Vývoj

```sh
cargo run
make check                    # cargo fmt --check, clippy -D warnings, testy
python3 scripts/check_docs.py
python3 scripts/check_reqvis.py
```
