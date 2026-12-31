# Historie ui/prvni-spusteni

## 2026-12-09 23:24

- Schváleno člověkem

## 2026-12-11 23:32

- Oprava: sada ui/prvni-spusteni, stránka Volba agenta: asi by bylo dobré podporovat i oba agenty zároveň

## 2026-12-11 23:33

- Schváleno člověkem

## 2026-12-15 12:49

- Oprava: sada ui/prvni-spusteni, stránka Claude Desktop: krok 1 „otevřete soubor .mcpb“ nefungoval ve Windows (Claude příponu neregistruje). Nahrazeno tlačítkem „Uložit rozšíření“ (uložení do Stažených souborů, ukázání označeného souboru ve složce) a návodem Settings → Desktop app → Extensions → Advanced settings → Install extension → vybrat uložený soubor → Preview → Install.

## 2026-12-15 12:56

- Oprava: sada ui/prvni-spusteni, stránky Claude Desktop a ChatGPT/Codex: upozornění přepsáno podle mcp/R20. Agent nemá mít povolené spouštět příkazy přímo v počítači, má je spouštět jen přes MCP Buddy. Přidán řádek „Co vypnout nejde:“ (Claude: ilustrativní text z návodu; Codex: vestavěný nástroj pro spouštění programu v omezeném prostředí Codexu). Ostatní texty a hlavičky beze změny.

## 2026-12-15 13:02

- Oprava: sada ui/prvni-spusteni, stránky Claude Desktop a ChatGPT/Codex: appka už nedává doporučené nastavení, které agenta omezuje. Odstraněn Krok 2 (text nastavení, pole a tlačítko Zkopírovat) a Krok 3 (postup vložení) na stránce Claude Desktop; nadpis kroku 1 změněn na „Uložte rozšíření a přidejte ho do Claude“. Na stránce ChatGPT/Codex změněn popisek na „Text nastavení pro propojení:“, pole, tlačítko a postup beze změny. Upozornění (včetně „Co vypnout nejde“ a věty o všech projektech a MCP serverech) nahrazeno jednou větou podle mcp/R20: „MCP Buddy hlídá jen to, co agent dělá přes něj. Co smí jinak, se nastavuje přímo v agentovi.“ Řádky o povolení nástrojů a „Co odpovědět“ a hlavičky beze změny.

## 2026-12-15 14:03

- Schváleno člověkem

## 2026-12-16 21:36

- Oprava: appka přejmenována z MCP Buddy na BoxMyBot (constraints/R7), texty jinak beze změny.

## 2026-12-16 23:16

- Schváleno člověkem

## 2026-12-17 10:56

- Schváleno člověkem

## 2026-12-23 22:36

- Oprava: sada ui/prvni-spusteni: nová stránka 03 Zrychlení ve Windows (nabídka zapnutí rychlé virtualizace, Windows Hypervisor Platform, podle sandbox/R14; stavy: nabídka, zapnuto a čeká na restart, nejde zapnout s důvodem). Zařazeno za výběr složky a před volbu agenta. Stránky 03–06 přejmenovány na 04–07 bez změny obsahu. Úvod _sada.md doplněn o zmínku o kroku zrychlení ve Windows.

## 2026-12-23 22:38

- Oprava: sada ui/prvni-spusteni, stránka 01 Úvodní obrazovka: podle změněného ui/R11 odstraněna volba samostatného účtu počítače (mimo rozsah, non-goals/R4), radio volby, hláška „Bez volby nejde pokračovat“ a druhý rámeček „2 · Samostatný účet: text pro AI“ na téže stránce. Obrazovka má jediný stav: text o souhlasu s licencí, odkaz „Zobrazit licenci“, tlačítko Pokračovat a šedá poznámka, že dokud uživatel nepokračuje, appka nezpřístupní složky ani nepřijme agenta. Úvod _sada.md: místo úvodní volby samostatného účtu počítače „úvodní souhlas s licencí“.

## 2026-12-23 23:38

- Schváleno člověkem
