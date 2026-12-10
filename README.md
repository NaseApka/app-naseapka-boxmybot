# MCP Buddy

Appka pro Windows 10 a 11, která agentovi (např. Claude nebo Codex) zpřístupní
jen jednu vybranou složku a příkazy spouští v odděleném Linuxu. Je ve vývoji:
zatím umí vybrat složku pro projekty a ukázat jejich seznam, agenta ještě
připojit nejde.

## Instalace na Windows a SmartScreen

Instalátor ani program nejsou digitálně podepsané. Windows proto při prvním
spuštění zobrazí modré okno „Systém Windows ochránil váš počítač“. Klikněte
na **Další informace** a pak na **Přesto spustit**. Instalace nepotřebuje
práva správce a appku najdete v nabídce Start.

## Build

```sh
make linux     # dist/naseapka-mcp-buddy-<verze>-x86_64-linux.tar.gz
make windows   # dist/naseapka-mcp-buddy-<verze>-x86_64-windows.zip
               # a instalátor …-windows-setup.exe
```

Hotové binárky leží v `dist/` v kořeni repa (gitignorované). Verze je
`version` z `Cargo.toml`.

## Licence

Všechna práva vyhrazena, viz `LICENSE`.

## Vývoj

```sh
cargo run
make check                    # texty, formát, clippy, testy
python3 scripts/check_docs.py
python3 scripts/check_reqvis.py
```
