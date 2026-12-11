# MCP Buddy pro školení

Verze appky: 0.1.0

Dokumentace pro lektora a účastníky. Popisuje, co appka v této verzi opravdu
dělá. Co je v plánu, ale ještě nejde použít, je označené **Zatím nefunguje**.

> **Stav této verze:** appka je ve vývoji a pro účastníky ještě není hotová.
> Na skutečném počítači s Windows nebyla celá vyzkoušená, verze pro Mac se
> nevydává a v okně chybí návod k propojení s agentem.

## Kde co najdete

- [Co appka umí a co ne](capabilities.md)
- [Instalace a odinstalace](installation.md)
- [Propojení s Claude a Codexem](connecting-agents.md)
- [Rozhraní MCP: všechny nástroje a typické úlohy](mcp-interface.md)
- [Omezení a známé problémy](limitations.md)

## Jaký problém appka řeší

Agent, například Claude nebo Codex, je užitečný hlavně tehdy, když může
pracovat s vašimi soubory a spouštět programy. Na běžném počítači s Windows
nebo s Macem to ale znamená pustit ho k celému počítači: k dokumentům,
fotkám, heslům v souborech i k nastavení systému. Stačí jeden špatně pochopený
pokyn a škoda může vzniknout daleko od toho, na čem jste pracovali.

MCP Buddy dá agentovi jen to, co k práci potřebuje: **jednu složku**, kterou
vyberete, a **oddělený malý Linux**, ve kterém spouští příkazy. Zbytek počítače
přes appku nevidí.

## Pro koho je

Pro každého, kdo chce s agentem pracovat na vlastních souborech a nechce mu
otevřít celý počítač. Nemusíte být programátor ani znát Linux, příkazy v něm
spouští agent. Appka není vázaná na jedno školení ani na jeden druh práce.

## Čím se práce liší

| | Agent přímo v počítači | Agent s MCP Buddy |
|---|---|---|
| Soubory | podle svého nastavení i celý počítač | jen podsložky složky, kterou jste vybrali |
| Příkazy | běží přímo ve Windows nebo na Macu | běží v odděleném Linuxu |
| Nástroje jako Python | instalují se do počítače | jsou už v Linuxu |
| Internet pro příkazy | bez omezení | v této verzi žádný |
| Rychlost | plná | příkazy jsou znatelně pomalejší |

Srovnání platí, jen když má agent vypnuté vlastní spouštění příkazů a čtení
souborů. Proč a jak, je v [propojení](connecting-agents.md).

## Slovník

- **Agent** — program s umělou inteligencí, který sám provádí kroky: Claude,
  ChatGPT/Codex a podobné.
- **MCP** — domluvený způsob, jakým agent používá cizí programy. MCP Buddy je
  takový program a agentovi nabízí své nástroje.
- **Nástroj** — jedna věc, kterou agent může po appce chtít, například přečíst
  soubor.
- **Složka pro projekty** — složka, kterou vyberete při prvním spuštění.
- **Projekt** — každá složka přímo ve složce pro projekty.
- **Linux** — malý systém, který běží uvnitř appky. Agent v něm spouští příkazy.
- **Domov projektu** — místo v Linuxu na pomocné věci projektu. Vaše soubory
  v něm nejsou.
- **Příkaz na pozadí** — příkaz, který běží dál, i když agent dělá něco jiného,
  například webový server.
- **Git** — program, který ukládá verze souborů, abyste se mohli vrátit zpět.
