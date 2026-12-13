# TODO – požadavky MCP Buddy (13. 12. 2026)

## Jak se zadavatelem
Otázky po jedné v terminálu, vždy s celým navrženým zněním. Buddy je obecný nástroj (`purpose/R3`): požadavky formulovat jako schopnost appky, ne jako podporu tvorby webu; neříkat „hosting“, ale „vzdálený server“. Školení patří jen do `success-criteria`.

## Čeká na zadavatele
- Nastavit tajemství `RELEASE_SIGNING_KEY` v prostředí `release` repa appky; před prvním vydáním zveřejnit repo a zapnout neměnná vydání (Settings → General → Releases → „Enable release immutability“).
- Založit na GitHubu OAuth aplikaci NašíApky s device flow (`github/R2`); do appky jde jen veřejné `client_id`.
- Zvážit smlouvu s přispěvateli (CLA) a ochranu jména appky (`constraints/R1`, `R2`).
- Předat změny do stagingu; prohlédnout nové obrázky (`ui/hlavni-okno/01`, `07`, `08`, `projects/detail/01`, `07`).

## Čeká na šablonu
- Požadavky 076867622b9e (instalace a vydání) a 7bc31748b5e2 (Linux, Windows na ARM).

## Ověří prototyp, podle výsledku upravit `req/`
- `platform/R2`, `R3`, `R9`, `R10`: instalace příkazem na čistém Windows 10 a 11 (výchozí Defender, Smart App Control) a na čistém Macu.
- `mcp/R3`, `R5`, `platform/R5`: připojení Claude Desktop a Codexu spojkou přes rouru, i po aktualizaci; z Linuxu ani z jiného účtu se připojit nesmí. `.mcpb` v záložce Code.
- `mcp/R20`: výchozí stav vlastních příkazů obou agentů na čisté instalaci.
- `projects/R12`: projde-li událost pro všechny změny souborů, vypustit známý limit.
- `platform/R8`, `sandbox/R12`, `R13`: čísla o paměti a disku jsou odhad.
- Mac: Linux přes Virtualization.framework (`sandbox/R1`, `R7`, `projects/R3`, `R14`, `R16`), omezení agentů (`mcp/R20`), paměť (`platform/R8`), dotazy klíčenky po aktualizaci (`platform/R4`, `R5`). Zkoušet na celém fyzickém Macu s procesorem Apple.
