# Propojení s Claude a Codexem

> **Zatím nefunguje.** Okno appky v této verzi nemá návod ani soubory
> k propojení. Vyzkoušet propojení jde jen s pomocí NašíApky, která ho na
> počítači připraví ručně. Postupy níže popisují, jak to má fungovat. Přesná
> nastavení agentů se ještě ověřují, proto tu nejsou; nehledejte za ně náhradu
> jinde.

Propojení má vždy dvě části a potřeba jsou obě:

1. **Připojení:** agent se dozví o MCP Buddy a může používat jeho nástroje.
2. **Bezpečné nastavení:** agentovi se vypne vlastní spouštění příkazů
   a čtení souborů mimo složku projektu.

## Povolení projektu

Agent na začátku chatu požádá o projekt, se kterým chcete pracovat, případně
o založení nového. V okně MCP Buddy se ukáže žádost s jeho zdůvodněním
a vy ji povolíte, nebo zamítnete. Povolení najdete v okně v oddílu
**Povolené projekty** a můžete ho kdykoli odebrat.

Agent se může ptát i na povolení samotných nástrojů MCP Buddy; ty povolte.

## Proč je potřeba bezpečné nastavení

Claude i Codex umějí pracovat s počítačem i bez MCP Buddy. Bez druhé části by
agent mohl appku obejít a číst soubory nebo spouštět příkazy přímo v počítači.
Appka tomu nezabrání, protože o tom neví.

Bezpečné nastavení platí pro všechny projekty, se kterými v daném agentovi
pracujete, i pro ty mimo MCP Buddy. Neomezuje jiná rozšíření a MCP servery,
které jste agentovi přidali.

## Claude

Platí pro aplikaci Claude Desktop, pro chat i záložku Code. Claude Code
v terminálu návod nepokrývá.

### Windows — zatím nefunguje

1. V okně MCP Buddy zvolit propojení s Claude. Appka uloží do Stažených souborů
   `mcp-buddy.mcpb`, po otevření Claude nabídne instalaci rozšíření.
2. Zkopírovat připravený text nastavení a vložit ho do souboru
   `%USERPROFILE%\.claude\settings.json` místo celého obsahu. Text zachová, co
   v souboru už bylo. Appka do něj sama nezapisuje.
3. Claude úplně ukončit a znovu spustit.

### Mac — zatím nefunguje

Stejný postup, jen soubor nastavení je `~/.claude/settings.json`. Rozšíření je
nutné připravit v MCP Buddy na Macu, soubor z Windows na něm nefunguje.

## ChatGPT/Codex

### Windows — zatím nefunguje

1. V okně MCP Buddy zvolit propojení s Codexem a zkopírovat připravený text.
   Obsahuje připojení i bezpečné nastavení najednou.
2. Vložit ho do souboru `%USERPROFILE%\.codex\config.toml` místo celého obsahu.
3. Codex úplně ukončit a znovu spustit.

### Mac — zatím nefunguje

Stejný postup, jen soubor nastavení je `~/.codex/config.toml`.

## Povolování nástrojů

Agent se může ptát, jestli smí použít nástroj MCP Buddy. To je v pořádku
a nástroje MCP Buddy povolte. Chce-li agent spustit příkaz nebo číst soubor
jinak než přes MCP Buddy, odmítněte to.

## Ověření spojení

Tohle v této verzi funguje, jakmile je propojení připravené:

1. MCP Buddy musí běžet, jeho ikona je vedle hodin.
2. Požádejte agenta: „Vypiš mi projekty v MCP Buddy.“
3. Odpoví seznamem vašich projektů. V okně appky se v části **Agenti** objeví
   jeho jméno a čas posledního připojení.

První příkaz trvá déle, protože appka teprve spouští Linux, obvykle 10 až 25
sekund. Poprvé po instalaci to může trvat i přes půl minuty, protože nové
soubory kontroluje antivirus; agent pak dostane zprávu, že se Linux teprve
spouští, a příkaz zopakuje. Není to chyba.

## Když se agent nepřipojí

| Co vidíte | Co s tím |
|---|---|
| Agent hlásí „MCP Buddy neběží“ | spusťte MCP Buddy z nabídky Start a zkuste to znovu |
| Agent o MCP Buddy vůbec neví | agenta úplně ukončete, i z ikony vedle hodin, a spusťte znovu; pak zkontrolujte připojení v jeho nastavení |
| „Spojení s MCP Buddy se přerušilo“ | poslední krok mohl proběhnout; nechte agenta nejdřív zkontrolovat výsledek |
| „Spojka … je pro tuto verzi appky … nepoužitelná“ | propojení připravte znovu pro novou verzi appky |
| „Nová verze appky nepokračuje v původní relaci“ | restartujte agenta |
| Agent nevidí žádný projekt | v okně appky zkontrolujte složku pro projekty; projekt je její přímá podsložka |

## Odebrání propojení

- **Claude:** v nastavení aplikace otevřete rozšíření a odeberte MCP Buddy.
- **Codex:** v souboru `config.toml` smažte část `mcp_servers`, která patří
  MCP Buddy.

Bezpečné nastavení doporučujeme ponechat. Když ho odeberete, agent bude moci
znovu spouštět příkazy přímo v počítači.
