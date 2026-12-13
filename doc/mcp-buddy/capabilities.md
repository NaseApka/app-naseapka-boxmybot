# Co appka umí a co ne

## Co dělá

- Při prvním spuštění nabídne výběr složky pro projekty a předem ukáže, které
  podsložky se stanou projekty. Složku jde později změnit.
- V okně vypíše projekty a agenty, kteří se připojili, i s časem posledního
  připojení.
- Agent pracuje jen v projektech, které mu povolíte. O projekt (i o založení
  nového) požádá sám a vy žádost v okně povolíte, nebo zamítnete. Povolení
  vidíte v okně a kdykoli ho odeberete; po 7 dnech bez práce vyprší samo.
- V povoleném projektu dovolí agentovi číst, psát, upravovat a hledat soubory.
- Tlačítkem **Zastavit práci** v okně nebo v nabídce ikony okamžitě ukončíte
  všechno, co agenti dělají, a vypnete Linux. Agenti pak nic nespustí, dokud
  nestisknete **Pokračovat**.
- Agentovi spouští příkazy v odděleném Linuxu. Je v něm Python, uv (správa
  prostředí Pythonu), git, curl, ripgrep, jq, xmlstarlet a běžné linuxové
  nástroje.
- Spustí na požádání příkaz na pozadí, například webový server, a dovolí číst
  jeho výstup a zastavit ho.
- Založí v projektu git, aby šly ukládat verze.
- Když složka projektu zmizí (přejmenujete ji, přesunete nebo smažete), do
  minuty otevře varování. Přejmenovanou složku rovnou nabídne: data, domov
  v Linuxu i povolení agentů přejdou k ní. Můžete vybrat jinou složku, nebo
  potvrdit, že jste složku smazali, a appka smaže i data projektu.
- Ukazuje, kolik místa v počítači zabírá disk Linuxu a v detailu projektu jeho
  domov. Místo uvolněné v Linuxu vrací počítači nejpozději po jeho vypnutí.
- Běží dál jako ikona vedle hodin, i když okno zavřete.

## Na co se dá spolehnout

- **Agent se přes appku dostane jen do projektů, které mu povolíte.** Bez
  povolení zjistí jen jejich názvy. Cesta mimo složku projektu skončí chybou,
  i když vede přes odkaz na jinou složku.
- **Příkazy běží odděleně.** Linux nemá síťovou kartu a soubory počítače vidí
  jen ty, které mu appka podá: složky povolených projektů, ve kterých agent
  právě pracuje.
  Nejde-li oddělení zajistit, Linux se nespustí.
- **Příkazy se dostanou jen na povolené adresy.** Bez ptaní jen na balíčky pro
  Python a Alpine Linux. Každou další adresu povolujete vy, a to pro jeden
  projekt: doménu, protokol (například `https` nebo `ssh`) a port. Agent o ni
  může požádat; povolit ji může jen člověk v okně appky. Do místní sítě
  a na tento počítač se příkazy nedostanou, ledaže adresu do místní sítě
  zadáte sami přesným jménem.
- **Agent nezmění soubory, podle kterých programy v počítači samy spouštějí
  příkazy.** Jde o nastavení agentů a editorů a o část nastavení gitu. Číst je
  smí. Přehled je v [rozhraní MCP](mcp-interface.md).
- **Appka do nastavení Claude ani Codexu nezapisuje.**
- **Připojit se smí jen programy, které jste na tomto počítači spustili pod
  svým účtem.** Z internetu, z místní sítě ani z jiného účtu se připojit nejde.

## Co zatím nefunguje

Tyto části jsou v plánu, v této verzi ale **zatím nefungují**:

- verze pro Mac,
- návod k propojení v okně appky,
- tajemství projektu: hesla a klíče, které dostanou příkazy, ale agent neuvidí
  jejich hodnotu,
- snímek stránky a zjištění chyb na stránce,
- záloha projektu na GitHub,
- smazání projektu a vrácení prostředí do výchozího stavu,
- stav Linuxu v okně a jeho ruční vypnutí,
- změny a verze projektu a vzdálené servery (SFTP, FTPS).

## Co nedělá a nezaručuje

- **Nehlídá agenta mimo sebe.** Claude i Codex umějí číst soubory a spouštět
  příkazy i vlastní cestou. Tu appka neomezí, musíte ji vypnout v agentovi.
  Totéž platí pro další rozšíření a MCP servery, které agentovi přidáte.
- **Nehlídá, co agent v projektu napíše.** Uvnitř projektu smí soubory měnit
  i mazat a appka je nezálohuje. Důležité složky zálohujte, nebo používejte git.
- **Neručí za soubory, které sami spustíte nebo otevřete.** Program vytvořený
  agentem nebo stažený odjinud běží po spuštění ve Windows už bez ochrany.
- **Nekontroluje správnost práce agenta.** Výsledek si vždy projděte.
- Nefunguje na Linuxu ani na Macích s procesorem Intel a v plánu to není.
- Verze pro Windows není digitálně podepsaná.

### Kdo za co odpovídá

Appka hlídá hranice popsané výš, pokud ji používáte podle návodu. Za následky
vlastních rozhodnutí odpovídáte vy: například když vynecháte doporučené omezení
agenta, přidáte mu další rozšíření, pracujete s cizím kódem nebo spustíte, co
agent vytvořil.
