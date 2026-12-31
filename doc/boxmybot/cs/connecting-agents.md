# Propojení s Claude a Codexem

Návod je přímo v appce: v hlavním okně stiskněte **Propojit agenta**. Při
prvním spuštění se otevře sám, hned po výběru složky pro projekty.

BoxMyBot hlídá jen to, co agent dělá přes něj. Co smí jinak, se nastavuje
přímo v agentovi.

<a id="project-access"></a>

## Povolení projektu

Agent na začátku chatu požádá o projekt, se kterým chcete pracovat, případně
o založení nového. V okně BoxMyBot se ukáže žádost s jeho zdůvodněním
a vy ji povolíte, nebo zamítnete. Povolení najdete v okně v oddílu
**Povolené projekty** a můžete ho kdykoli odebrat.

Agent se může ptát i na povolení samotných nástrojů BoxMyBot; ty povolte.

<a id="claude"></a>

## Claude

Platí pro aplikaci Claude Desktop, pro chat i záložku Code. Claude Code
v terminálu návod nepokrývá.

1. Stiskněte **Propojit agenta**, vyberte Claude a pokračujte.
2. Stiskněte **Uložit rozšíření**. Appka uloží do Stažených souborů
   `boxmybot.mcpb` a ukáže ho. Soubor neotevírejte, nainstalujte ho v Claude:
   vlevo dole klikněte na své jméno, pak **Settings**, **Desktop app**,
   **Extensions**, **Advanced settings**, **Install extension**, vyberte soubor,
   klikněte na **Preview**, **Install** a znovu potvrďte **Install**.
3. Claude úplně ukončete a znovu spusťte.

Rozšíření připravené na jednom systému na jiném nefunguje.

<a id="codex"></a>

## ChatGPT/Codex

1. Stiskněte **Propojit agenta**, vyberte ChatGPT/Codex a pokračujte.
2. Stiskněte **Zkopírovat** a potom **Otevřít soubor**. Zkopírovaný blok
   vložte na konec souboru a uložte; chybí-li soubor, Poznámkový blok nabídne
   jeho vytvoření, zvolte **Ano**. Blok obsahuje jen propojení s BoxMyBot,
   ostatní volby v souboru zůstanou. Appka do souboru sama nezapisuje.
3. Codex úplně ukončete a znovu spusťte.

Soubor nastavení je `%USERPROFILE%\.codex\config.toml`, na Macu a Linuxu
`~/.codex/config.toml`.

Appka soubor jen čte. Je-li v něm propojení už správně, okno řekne **Už je
nastaveno**. Liší-li se, okno ukáže jen tabulku `[mcp_servers.boxmybot]`
s vyznačenými rozdíly a opravený blok, kterým ji nahradíte. Není-li soubor
platný, okno ukáže číslo řádku s chybou.

<a id="tool-approval"></a>

## Povolování nástrojů

Agent se může ptát, jestli smí použít nástroj BoxMyBot. To je v pořádku
a nástroje BoxMyBot povolte.

<a id="project-instructions"></a>

## Text do pokynů projektu (nepovinné)

V detailu projektu v okně BoxMyBot je krátký text „V tomto projektu pracuj přes
BoxMyBot, projekt …“ s tlačítkem **Zkopírovat**. Vložíte-li ho do pokynů
projektu v Claude nebo ChatGPT, agentovi v novém chatu napoví, ať si o projekt
požádá sám a pracuje přes appku. Text jen radí, nic nevynucuje a povolení projektu
nenahrazuje. Appka funguje i bez něj.

<a id="check-connection"></a>

## Ověření spojení

Okno s návodem samo ukáže **Propojeno**, jakmile se agent ozve. Vyzkoušet to
jde i takto:

1. BoxMyBot musí běžet, jeho ikona je vedle hodin.
2. Požádejte agenta: „Vypiš mi projekty v BoxMyBot.“
3. Odpoví seznamem vašich projektů. V okně appky se v části **Agenti** objeví
   jeho jméno a čas posledního připojení.

První příkaz trvá déle, protože appka teprve spouští Linux, obvykle 10 až 25
sekund. Poprvé po instalaci to může trvat i přes půl minuty, protože nové
soubory kontroluje antivirus; agent pak dostane zprávu, že se Linux teprve
spouští, a příkaz zopakuje. Není to chyba.

<a id="troubleshooting"></a>

## Když se agent nepřipojí

| Co vidíte | Co s tím |
|---|---|
| Agent hlásí „BoxMyBot neběží“ | spusťte BoxMyBot z nabídky Start a zkuste to znovu |
| Agent o BoxMyBot vůbec neví | agenta úplně ukončete, i z ikony vedle hodin, a spusťte znovu; pak zkontrolujte připojení v jeho nastavení |
| „Spojení s BoxMyBot se přerušilo“ | poslední krok mohl proběhnout; nechte agenta nejdřív zkontrolovat výsledek |
| „Spojka … je pro tuto verzi appky … nepoužitelná“ | propojení připravte znovu pro novou verzi appky |
| „Nová verze appky nepokračuje v původní relaci“ | restartujte agenta |
| Agent nevidí žádný projekt | v okně appky zkontrolujte složku pro projekty; projekt je její přímá podsložka |

<a id="disconnect"></a>

## Odebrání propojení

- **Claude:** v nastavení aplikace otevřete rozšíření a odeberte BoxMyBot.
- **Codex:** v souboru `config.toml` smažte část `mcp_servers`, která patří
  BoxMyBot.
