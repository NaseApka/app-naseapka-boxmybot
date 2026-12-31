# Co appka umí a co ne

<a id="what-it-does"></a>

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
- Agentovi spouští příkazy v odděleném Linuxu (Debian). Je v něm Python, uv (správa
  prostředí Pythonu), git, curl, ripgrep, jq, xmlstarlet, ImageMagick (převod,
  zmenšení a otočení obrázků včetně HEIC, JPEG, PNG a WebP), exiftool a běžné
  linuxové nástroje. Další program z Debianu si agent může doinstalovat.
- Spustí na požádání příkaz na pozadí, například webový server, a dovolí číst
  jeho výstup a zastavit ho.
- Založí v projektu git, aby šly ukládat verze. Změny a verze ukazuje
  i detail projektu.
- Otevře stránku serveru projektu v prohlížeči bez okna, udělá snímek pro
  počítač nebo mobil a zjistí chyby na stránce. Prohlížeč (Chromium) není
  součástí instalace: je to doplněk **Prohlížeč**, který appka nainstaluje,
  až ho agent poprvé potřebuje a vy to povolíte.
- Zálohuje projekty do soukromých repozitářů na vašem GitHubu, stáhne je na
  jiném počítači a zálohuje i nastavení appky.
- Když složka projektu zmizí (přejmenujete ji, přesunete nebo smažete), do
  minuty otevře varování. Přejmenovanou složku rovnou nabídne: data, domov
  v Linuxu i povolení agentů přejdou k ní. Můžete vybrat jinou složku, nebo
  potvrdit, že jste složku smazali, a appka smaže i data projektu.
- Ukazuje, kolik místa v počítači zabírá disk Linuxu a v detailu projektu jeho
  domov. Místo uvolněné v Linuxu vrací počítači nejpozději po jeho vypnutí.
- V detailu projektu si uložíte tajemství (heslo, klíč ke službě). Příkazy
  projektu ho dostanou jako proměnnou prostředí stejného jména, ve výstupu,
  který vidí agent, je jeho hodnota nahrazená `***`. Hodnota je jen ve
  Správci pověření Windows, ne v souborech appky ani ve složce projektu.
- Pracuje se soubory na vzdáleném serveru projektu (SFTP nebo FTPS se
  šifrováním): vypíše je, stáhne, nahraje a srovná složku. Server nastavíte
  v detailu projektu (agent ho může navrhnout bez hesla), zvolíte, co agent
  smí, a potvrdíte otisk serveru. Soubory, které na server nenahrála appka,
  srovnání nikdy nesmaže.
- V detailu projektu po potvrzení obnoví prostředí (smaže domov v Linuxu)
  nebo smaže projekt: složka jde do koše, data projektu v appce se smažou.
- Šablony projektů: přidáte soubor zip a založíte z něj projekt v okně nebo na žádost agenta. Projekt dostane obsah zipu a git; šablona se stejným názvem nahradí dosavadní.
- Agent ukládá rozdělanou práci jako změny, přijímá je, vrací se k dřívějšímu
  stavu a na váš pokyn vydává verze, vše jen na tomto počítači.
- Při prvním spuštění ukáže uvítání a poznámku o licenci; dokud nestisknete
  **Pokračovat**, žádný agent se nepřipojí.
- Tlačítkem „Zkontrolovat, že vše funguje“ (nebo `--test` z příkazové řádky)
  ověří Linux, soubory, příkazy, webový server, internet, povolené
  a nepovolené adresy, běžný prohlížeč a připojení agenta. U chyby řekne, co
  udělat, a nabídne text pro AI bez jmen, tajemství a obsahu souborů.
- Běží dál jako ikona vedle hodin, i když okno zavřete.

<a id="guarantees"></a>

## Na co se dá spolehnout

- **Agent se přes appku dostane jen do projektů, které mu povolíte.** Bez
  povolení zjistí jen jejich názvy. Cesta mimo složku projektu skončí chybou,
  i když vede přes odkaz na jinou složku.
- **Příkazy běží odděleně.** Linux nemá síťovou kartu a soubory počítače vidí
  jen ty, které mu appka podá: složky povolených projektů, ve kterých agent
  právě pracuje.
  Nejde-li oddělení zajistit, Linux se nespustí. Doplněk Prohlížeč běží také
  jen v Linuxu, v síti projektu a pod vlastním uživatelem, nikdy přímo
  v počítači.
- **Příkazy se dostanou jen na povolené adresy.** Bez ptaní jen na balíčky pro
  Python a pro Debian. Každou další adresu povolujete vy, a to pro jeden
  projekt: doménu, protokol (například `https` nebo `ssh`) a port. Agent o ni
  může požádat; povolit ji může jen člověk v okně appky. Do místní sítě
  a na tento počítač se příkazy nedostanou, ledaže adresu do místní sítě
  zadáte sami přesným jménem.
- **Agent nezmění soubory, podle kterých programy v počítači samy spouštějí
  příkazy.** Jde o nastavení agentů a editorů a o část nastavení gitu. Číst je
  smí. Přehled je v [rozhraní MCP](mcp-interface.md).
- **Tajemství agent přes appku nezíská,** ale jeho příkazy ho dostávají,
  takže si ho agent může záměrně vypsat jinak (například do souboru).
  Ukládejte jen údaje s omezeným oprávněním, které jde snadno zneplatnit.
- **Appka do nastavení Claude ani Codexu nezapisuje.**
- **Připojit se smí jen programy, které jste na tomto počítači spustili pod
  svým účtem.** Z internetu, z místní sítě ani z jiného účtu se připojit nejde.

<a id="not-working-yet"></a>

## Co zatím nefunguje

Tyto části jsou v plánu, v této verzi ale **zatím nefungují**:

- verze pro Ubuntu: je připravená, ale na skutečném počítači ještě nevyzkoušená.

<a id="not-guaranteed"></a>

## Co nedělá a nezaručuje

- **Nehlídá agenta mimo sebe.** Claude i Codex umějí číst soubory a spouštět
  příkazy i vlastní cestou. Co smí, se nastavuje přímo v agentovi.
  Totéž platí pro další rozšíření a MCP servery, které agentovi přidáte.
- **Nehlídá, co agent v projektu napíše.** Uvnitř projektu smí soubory měnit
  i mazat a appka je nezálohuje. Důležité složky zálohujte, nebo používejte git.
- **Neručí za soubory, které sami spustíte nebo otevřete.** Program vytvořený
  agentem nebo stažený odjinud běží po spuštění ve Windows už bez ochrany.
- **Nekontroluje správnost práce agenta.** Výsledek si vždy projděte.
- Nefunguje na Macích s procesorem Intel a v plánu to není.
- Balíčky pro Windows, Mac ani Linux nejsou digitálně podepsané, systém u nich
  neukáže ověřeného vydavatele.

<a id="responsibility"></a>

### Kdo za co odpovídá

Appka hlídá hranice popsané výš, pokud ji používáte podle návodu. Za následky
vlastních rozhodnutí odpovídáte vy: například když agentovi dovolíte pracovat
mimo appku, přidáte mu další rozšíření, pracujete s cizím kódem nebo spustíte, co
agent vytvořil.
