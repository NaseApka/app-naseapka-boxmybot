![BoxMyBot](../media/banner.png)

[🇬🇧 English](../../README.md) · 🇨🇿 **Čeština** · [🇩🇪 Deutsch](../de/README.md) · [🇫🇷 Français](../fr/README.md) · [🇪🇸 Español](../es/README.md) · [🇵🇱 Polski](../pl/README.md) · [🇮🇹 Italiano](../it/README.md) · [🇵🇹 Português](../pt/README.md)

Instalace: [Windows](#install-windows) · [Mac](#install-macos) · [Linux](#install-linux) | [Web](https://boxmybot.com/cs/)

**Jednotné prostředí pro lidi, kteří chtějí pracovat s AI, ale nejsou programátoři
ani administrátoři. Chatboti v něm spouštějí potenciálně nebezpečné operace
odděleně od vašeho počítače a dat a dostanou se jen tam, kam je pustíte.**

✅ Funguje pro OpenAI (ChatGPT/Codex) i Anthropic (Claude), v desktopových verzích<br>
✅ Funguje na Windows, Macu i Linuxu<br>
✅ Funguje i pod běžným uživatelem bez práv správce<br>
✅ Snaží se uplatňovat osvědčené postupy vývoje softwaru:<br>
&emsp;&ensp;• oddělené prostředí pro každý projekt<br>
&emsp;&ensp;• verze v gitu<br>
&emsp;&ensp;• zálohování na GitHub<br>
&emsp;&ensp;• hesla v systémové klíčence<br>
✅ Má zdokumentované vlastnosti i omezení<br>
✅ Nemění v čase své principy, a když ano, dá o tom dostatečně vědět<br>
✅ Má otevřený zdrojový kód, takže si můžete sami ověřit, jak to funguje

**K čemu je to dobré?**

BoxMyBot vznikl, když jsem chtěl školit vývoj webových stránek a potřeboval jsem
k tomu 15 různých verzí návodů pro různé operační systémy a dodavatele AI. Teď
stačí nainstalovat desktopového chatbota a spustit BoxMyBot. Od té chvíle běží
celé školení u všech stejně a nemusím obcházet počítače a zjišťovat, proč jednomu
něco funguje a druhému ne.

Účastníkům školení bude prostředí fungovat i po jeho skončení. A když starý počítač
doslouží nebo se potřebují přestěhovat na nový, projekty i nastavení si na něm
poměrně jednoduše obnoví ze zálohy na GitHubu.

**K čemu to není dobré?**

❌ Nehodí se pro pokročilé uživatele, pro ty existují lepší volby sandboxingu<br>
❌ Nehodí se pro sandbox s větším výkonem, na ten je lepší jiná forma virtualizace<br>
❌ Nehlídá, co chatbot dělá mimo BoxMyBot<br>
❌ Nechrání proti velmi sofistikovaným útokům<br>
❌ Nechrání soubory v projektu, chatbot je může přepsat i smazat<br>
❌ Nechrání před následky vlastních rozhodnutí

**Co je v plánu?**

🔜 Práce s videem (střih, titulky)<br>
🔜 Práce s fotkami a grafikou<br>
🔜 Práce s dokumenty Office (texty, tabulky, prezentace)<br>
🔜 Napojení na e-mailovou schránku<br>
🔜 Napojení na marketingové nástroje (e-mail marketing, sociální sítě, návštěvnost webu)<br>
🔜 Pravidelné úlohy, které se spouštějí samy<br>
🔜 Podpora dalších chatbotů (např. Google Gemini)<br>
🔜 Práce na dálku: webový chatbot připojený k BoxMyBotu na vašem počítači

---

- [Popis](#description)
- [Architektura](#architecture)
    - [Windows](#architecture-windows)
    - [Mac](#architecture-macos)
    - [Linux](#architecture-linux)
- [Instalace](#install)
    - [Windows](#install-windows)
    - [Mac](#install-macos)
    - [Linux](#install-linux)
    - [Ověření původu balíčku](#verify-package)
    - [Když appku blokuje antivirus](#antivirus)
    - [Odinstalace](#uninstall)
- [Vývoj](#development)
    - [Build](#build)
    - [Spuštění a kontroly](#run-and-check)
- [Licence](#license)

<a id="description"></a>

## Popis

BoxMyBot umožňuje bezpečně používat AI k programování, zpracování dat a podobné
práci. Chatbot, kterému dál říkáme agent, dostane jen složky, které vyberete,
a jen ty adresy na internetu, které mu povolíte. O další musí požádat. Příkazy
spouští v izolovaném prostředí.

<a id="your-part"></a>

### Co se očekává od vás

Aby vám BoxMyBot pomohl a vaše data zůstala v bezpečí, potřebuje od vás tohle:

- **Do projektu dávejte kopie, ne jediné originály, a průběžně ukládejte
  verze (git).** Appka vám s ukládáním verzí pomůže. Uložená verze se vždycky
  dá vrátit. Co vznikne od poslední uložené verze, o to můžete přijít, když to
  agent přepíše nebo smaže. Týká se to ale jen složky, kterou jste mu
  zpřístupnili; zbytku počítače se to nedotkne.
- **Rozmyslete si, kam agenta pustíte.** Appka mu zpřístupní jen to, co
  vyberete, takže vybírejte s rozmyslem. Když si nejste jistí, nechte si
  poradit.
- **Počítejte s tím, že BoxMyBot hlídá jen to, co agent dělá přes něj.** Co smí
  jinak, se nastavuje přímo v agentovi.

<a id="responsibility"></a>

### Kdo za co odpovídá

Když BoxMyBot používáte podle návodu, appka je navržená tak, aby agent sám
nepřekročil hranice, které hlídá. Za následky vlastních rozhodnutí odpovídáte
vy: například když agentovi povolíte další adresy na internetu, necháte ho
pracovat mimo appku, přidáte mu jiná rozšíření, pracujete s cizím kódem nebo
spustíte či otevřete, co agent vytvořil.

BoxMyBot je otevřený projekt, který dáváme k dispozici zdarma. Děláme, co můžeme,
aby fungoval spolehlivě a bezpečně, ale poskytujeme ho bez záruky. Podrobnosti
jsou v [licenci](#license).

<a id="architecture"></a>

## Architektura

<a id="security-layers"></a>

### Bezpečnost je jako zlobr… ehm, cibule

<img src="../media/security-layers.png" alt="Zlobr s nápisem „Layers!“" width="224">

Osvědčený postup je stavět obranu proti útokům ve vrstvách: když jedna selže,
může útok zastavit další. BoxMyBot se proto drží těchto zásad:

- **Oddělovat věci od sebe.** Příkazy agenta neběží přímo ve vašem počítači, ale
  bokem, ve virtuálním počítači s Linuxem. Každý projekt v něm má vlastního
  uživatele.
- **Co není povolené, je zakázané.** Agent se dostane jen do projektů, které mu
  povolíte, a příkazy jen na povolené adresy na internetu. Bez ptaní mají
  jen balíčky pro Python a Debian.
- **Dávat jen nejnutnější práva.** Appka nepotřebuje práva správce. Přístup
  k projektu můžete agentovi kdykoli odebrat a po 7 dnech bez použití vyprší sám.
- **Držet hesla stranou.** Jsou v systémové klíčence, na Macu v souboru
  zašifrovaném klíčem z Klíčenky. Na disku nikdy nejsou v čitelné podobě.
- **Vědět, co se stalo.** Appka si zapisuje, co agent dělal a co mu zakázala.
  Záznamy zůstávají ve vašem počítači a neobsahují hesla ani obsah souborů.

<a id="architecture-windows"></a>

### Windows

![Vrstvy izolace ve Windows: počítač a v něm můj účet s desktopovou verzí ChatGPT / Claude a mými daty. ChatGPT / Claude je připojený k BoxMyBot přes MCP. Uvnitř BoxMyBot běží v izolaci Windows (AppContainer) virtuální počítač (QEMU) s Linuxem (Debian). Linux nabízí Python, shell, Git, ImageMagick, curl, jq a standardní linuxové nástroje; projektový uživatel v něm má projektovou složku a spouští příkazy, které pracují s projektovou složkou. Projektová složka vede přes firewall BoxMyBot k projektovým datům uvnitř mých dat a příkazy přes firewall na internet. Linux nabízí na vyžádání doplněk prohlížeč (Chromium). BoxMyBot vedle virtuálního počítače nabízí Git (GitHub) a kopírování na servery (SFTP, FTPS).](../media/isolation-layers-windows.cs.svg)

<a id="architecture-macos"></a>

### Mac

![Vrstvy izolace na Macu: počítač a v něm můj účet s desktopovou verzí ChatGPT / Claude a mými daty. ChatGPT / Claude je připojený k BoxMyBot přes MCP. Uvnitř BoxMyBot běží virtuální počítač (Virtualization.framework) s Linuxem (Debian). Linux nabízí Python, shell, Git, ImageMagick, curl, jq a standardní linuxové nástroje; projektový uživatel v něm má projektovou složku a spouští příkazy, které pracují s projektovou složkou. Projektová složka vede přes firewall BoxMyBot k projektovým datům uvnitř mých dat a příkazy přes firewall na internet. Linux nabízí na vyžádání doplněk prohlížeč (Chromium). BoxMyBot vedle virtuálního počítače nabízí Git (GitHub) a kopírování na servery (SFTP, FTPS).](../media/isolation-layers-macos.cs.svg)

<a id="architecture-linux"></a>

### Linux

![Vrstvy izolace v Linuxu: počítač a v něm můj účet s desktopovou verzí ChatGPT / Claude a mými daty. ChatGPT / Claude je připojený k BoxMyBot přes MCP. Uvnitř BoxMyBot běží v izolaci Linuxu (Landlock, seccomp) virtuální počítač (QEMU, KVM) s Linuxem (Debian). Linux nabízí Python, shell, Git, ImageMagick, curl, jq a standardní linuxové nástroje; projektový uživatel v něm má projektovou složku a spouští příkazy, které pracují s projektovou složkou. Projektová složka vede přes firewall BoxMyBot k projektovým datům uvnitř mých dat a příkazy přes firewall na internet. Linux nabízí na vyžádání doplněk prohlížeč (Chromium). BoxMyBot vedle virtuálního počítače nabízí Git (GitHub) a kopírování na servery (SFTP, FTPS).](../media/isolation-layers-linux.cs.svg)

<a id="install"></a>

## Instalace

Jestli váš počítač splňuje požadavky, nemusíte zjišťovat sami. Instalační
příkaz ho zkontroluje ještě předtím, než appku stáhne. Když něco nesplňuje,
vypíše co a zeptá se, zda pokračovat. Na nepodporovaném systému nebo procesoru
pokračovat nejde.

Když instalace selže, ukáže krok a kód chyby, například „krok download-package,
kód download-failed“. Opište je a pošlete nám je na podpora@naseapka.cz.

<a id="install-windows"></a>

### Instalace na Windows

Otevřete PowerShell a spusťte:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

Požadavky: Windows 10 (sestavení 17763 a novější) nebo 11 na x86-64,
Windows 11 na ARM; 8 GB paměti a 4 logické procesory.

Instalace nepotřebuje práva správce a appku najdete v nabídce Start.

Instalátor ani program nejsou digitálně podepsané, Windows proto může ukázat modré okno „Systém Windows ochránil váš počítač“. V tom případě klikněte na **Další informace** a pak na **Přesto spustit**. Pokud appku zablokuje funkce Smart App Control, výjimku pro jeden program v ní udělat nejde. Nevypínejte ji a napište nám na podpora@naseapka.cz.

**Windows 10** se podporují jen se zapnutými rozšířenými bezpečnostními
aktualizacemi (ESU) a nejdéle do 12. 10. 2027. Jak ESU zapnout, popisuje
[Microsoft](https://learn.microsoft.com/windows/whats-new/extended-security-updates).

<a id="install-macos"></a>

### Instalace na Macu

Otevřete Terminál a spusťte:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Požadavky: Mac s procesorem Apple, macOS 15 a novější; 8 GB paměti
a 4 logické procesory. Appka se nainstaluje do `~/Applications` bez hesla
správce.

Pokud macOS appku zablokuje, otevřete **Nastavení systému → Soukromí a zabezpečení**, najděte dole zprávu o této appce a klikněte na **Přesto otevřít**. Mac si může vyžádat heslo správce. Když to nepomůže, napište nám na podpora@naseapka.cz.

<a id="install-linux"></a>

### Instalace na Linuxu

Otevřete terminál a spusťte:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Požadavky: Linux na x86-64; 8 GB paměti a 4 logické procesory. Ověřujeme ho
na Ubuntu 26.04 LTS. Na jiných distribucích a verzích může fungovat také, ale
to nezaručujeme. Pokud ho chcete provozovat na jiném systému
nebo nám chcete pomoct s ověřením, dejte nám vědět. Appka se nainstaluje do `~/.local/lib/boxmybot/` bez
práv správce a objeví se v seznamu aplikací.

<a id="verify-package"></a>

### Ověření původu balíčku

GitHub ke každému balíčku zveřejňuje potvrzení, že vznikl z veřejného zdrojového
kódu appky. Stažený balíček ověříte nástrojem [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify <soubor> --repo NaseApka/app-naseapka-boxmybot
```

<a id="antivirus"></a>

### Když appku blokuje antivirus

Antivirus nevypínejte. Povolte v něm jen složku BoxMyBot, a to až po ověření, že
soubor je opravdu od nás. Postup vám poradí AI, které pošlete tento text. Údaje
v závorkách doplňte:

> Nainstaloval jsem program BoxMyBot od firmy NašeApka, verze (doplňte), do
> složky (doplňte). Můj antivirus (doplňte název) blokuje soubor (doplňte).
> Otisky SHA-256 všech souborů jsou v popisu vydání na
> https://github.com/NaseApka/app-naseapka-boxmybot/releases. Napiš mi krok
> za krokem, jak nejdřív ověřit, že soubor na mém disku má stejný otisk jako ve
> vydání mé verze. Teprve když souhlasí, poraď mi, jak v antiviru povolit jen
> složku BoxMyBot a jak výrobci antiviru nahlásit planý poplach. Antivirus
> nechci vypnout.

Složka je ve Windows `%LOCALAPPDATA%\Programs\boxmybot`, na Macu
`~/Applications/boxmybot.app` a na Linuxu `~/.local/lib/boxmybot/`.

<a id="uninstall"></a>

### Odinstalace

- **Windows:** Nastavení → Aplikace → Nainstalované aplikace (ve Windows 10
  **Aplikace a funkce**), najděte BoxMyBot a zvolte **Odinstalovat**.
- **Mac a Linux:** v Nastavení appky klikněte na **Odinstalovat BoxMyBot**. Na
  Macu nestačí přesunout appku do koše, v počítači by zůstala data i přihlašovací
  údaje.

Uložené přihlašovací údaje a tajemství se smažou vždy. Nastavení a data appky se
smažou, jen když to při odinstalaci zaškrtnete. Složky s vašimi projekty zůstanou
vždy.

Propojení s agentem si odeberte sami:

- **Anthropic (Claude):** v nastavení aplikace otevřete rozšíření a odeberte BoxMyBot.
- **OpenAI (ChatGPT/Codex):** v souboru `config.toml` (ve Windows
  `%USERPROFILE%\.codex\`, na Macu a Linuxu `~/.codex/`) smažte část `mcp_servers`, která patří BoxMyBot.

<a id="development"></a>

## Vývoj

Celá appka je napsaná pomocí AI. Lidé určují, co má umět, a kontrolují výsledek.

<a id="build"></a>

### Build

```sh
make dev          # dist/boxmybot-<verze>-x86_64-linux/, rychlý build
make windows-dev  # dist/boxmybot-<verze>-x86_64-windows/, rychlý build

# Pro vydání, na GitHubu v release.yml (lokálně se nespouští):
make linux     # dist/boxmybot-<verze>-x86_64-linux.tar.xz
make windows   # dist/boxmybot-<verze>-x86_64-windows.zip
               # a instalátor …-windows-setup.exe
```

Hotové binárky leží v `dist/` v kořeni repa (gitignorované). Verze je
`version` z `Cargo.toml`.

<a id="run-and-check"></a>

### Spuštění a kontroly

```sh
cargo run
make check                    # texty, formát, clippy, testy
python3 scripts/check_docs.py
python3 scripts/check_reqvis.py
```

<a id="license"></a>

## Licence

Appka je svobodný software pod licencí GNU GPL verze 3 nebo pozdější (GPL-3.0-or-later), úplné znění je v `LICENSE`.
