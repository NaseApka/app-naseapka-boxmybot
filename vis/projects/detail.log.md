# Historie projects/detail

## 2026-12-09 23:24

- Schváleno člověkem

## 2026-12-09 23:30

- Schváleno člověkem

## 2026-12-11 23:42

- Schváleno člověkem

## 2026-12-13 12:55

- Schváleno člověkem

## 2026-12-15 13:02

- Upraveno agentem: přidán rámeček „Text do pokynů projektu v Claude nebo ChatGPT (nepovinné)“ (mcp/R23), čeká na schválení člověkem

## 2026-12-15 14:02

- Schváleno člověkem

## 2026-12-16 21:36

- Oprava: appka přejmenována z MCP Buddy na BoxMyBot (constraints/R7), texty jinak beze změny.

## 2026-12-16 23:16

- Schváleno člověkem

## 2026-12-25 10:42

- Přidáno agentem: stránka 08 „Detail projektu – profil prohlížeče a uzavření“ (browser/R10, projects/R19, browser/R8), čeká na schválení člověkem

## 2026-12-25 11:45

- Schváleno člověkem

## 2026-12-25 11:45

- Otázka (app-requirements-editor): Jde smazat profil prohlížeče, který je zrovna připojený k projektu?
- Dotčené požadavky: browser/R10
- Výběr: Ne – appka smazání odmítne a řekne, od kterého projektu ho odpojit

## 2026-12-25 12:12

- Schváleno člověkem

## 2026-12-25 18:31

- Upraveno agentem (ui/R12, jediný režim): stránka 01 „Detail projektu – síť a přístup“ bez protokolů a portů na první pohled, přidán stav 2 „Rozbalené podrobnosti“ (protokol, port, zablokovaná spojení, diagnostika); stránka 03 „Detail projektu – změny a verze“ s rozbalenými odloženými změnami a verzemi; sada `detail/_sada.md` bez zmínek o režimech; čeká na schválení člověkem

## 2026-12-25 19:34

- Otázka (app-requirements-editor): Mají být adresy serverů z Linuxu, na které uživatel kliká pro otevření v prohlížeči (např. localhost:6020), v detailu projektu vidět hned, nebo až po rozbalení podrobností?
- Dotčené požadavky: ui/R12, network/R1
- Výběr: Hned – jako odkaz k otevření, protokol a port až v podrobnostech

## 2026-12-25 19:34

- Otázka (app-requirements-editor): Jak se uživatel z detailu projektu dostane ke vzdáleným serverům projektu?
- Dotčené požadavky: ui/R12, remote/R2
- Výběr: V detailu je řádek „Vzdálené servery (počet)“, kliknutím se otevřou

## 2026-12-25 19:35

- Schváleno člověkem

## 2026-12-25 20:05

- Upraveno agentem (ui/R12, network/R1, remote/R2): stránka 01 „Detail projektu – síť a přístup“ na prvním pohledu s odkazem „Otevřít stránku: localhost:6020“ (protokol a port jen v rozbaleném stavu 2) a řádkem „Vzdálené servery (2) ▸“ (odkaz na stránku 04); přidán `remote/R2` do `req:`; ostatní stavy beze změny; čeká na schválení člověkem

## 2026-12-25 20:21

- Schváleno člověkem
