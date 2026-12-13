# MCP Buddy

![MCP Buddy](doc/banner.png)

Appka pro Windows 10 a 11, která agentovi (např. Claude nebo Codex) zpřístupní
jen jednu vybranou složku a příkazy spouští v odděleném Linuxu. Je ve vývoji:
co zatím umí a co ne, popisuje `doc/mcp-buddy/capabilities.md` v repozitáři.
Návod k propojení s agentem v okně ještě chybí.

## Instalace na Windows a SmartScreen

Instalátor ani program nejsou digitálně podepsané. Windows proto při prvním
spuštění zobrazí modré okno „Systém Windows ochránil váš počítač“. Klikněte
na **Další informace** a pak na **Přesto spustit**. Instalace nepotřebuje
práva správce a appku najdete v nabídce Start.

## Než začnete

- **Windows 10** se podporují jen se zapnutými rozšířenými bezpečnostními
  aktualizacemi (ESU) a nejdéle do 12. 10. 2027. Jak ESU zapnout, popisuje
  [Microsoft](https://learn.microsoft.com/windows/whats-new/extended-security-updates).
- **Do projektu dávejte kopie, ne jediné originály.** Co agent přepíše nebo
  smaže, appka vrátit neumí. Ukládejte práci do verzí (git).

## Build

```sh
make linux     # dist/naseapka-mcp-buddy-<verze>-x86_64-linux.tar.gz
make windows   # dist/naseapka-mcp-buddy-<verze>-x86_64-windows.zip
               # a instalátor …-windows-setup.exe
```

Hotové binárky leží v `dist/` v kořeni repa (gitignorované). Verze je
`version` z `Cargo.toml`.

## Licence

Appka je svobodný software pod licencí GNU GPL verze 3 nebo pozdější (GPL-3.0-or-later), úplné znění je v `LICENSE`.

## Vývoj

```sh
cargo run
make check                    # texty, formát, clippy, testy
python3 scripts/check_docs.py
python3 scripts/check_reqvis.py
```
