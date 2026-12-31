# BoxMyBot — pojmy a souvislosti

Tenhle dokument vysvětluje, **co appka dělá a jakými pojmy o tom mluvíme**.
Není to návod k obsluze: rozhraní se časem mění, pojmy ne.

## K čemu appka je

BoxMyBot dovolí agentovi (např. Claude nebo ChatGPT/Codex) pracovat se
soubory v jedné složce počítače a spouštět příkazy v odděleném Linuxu.
Agentovi stačí povolit jen BoxMyBot; přístup k celému počítači nepotřebuje.

## Pojmy

- **Kořenový adresář** — jediná složka ve Windows, se kterou smí agent přes
  appku pracovat.
- **Projekt** — každá přímá podsložka kořenového adresáře. Soubory ležící
  přímo v kořenu a odkazy na jiné složky projekty nejsou.
- **Linux** — malý systém běžící v emulátoru, ve kterém se spouštějí příkazy
  agenta. Nemá vlastní síť ani přímý přístup na disk počítače.
- **Systémová část Linuxu** — programy Linuxu společné všem projektům:
  obraz z verze appky a nad ním balíčky, které si agent vyžádal, a doplňky.
  Nová verze appky s jiným obrazem ji vymění; domovy projektů zůstanou.
- **Doplněk** — sada programů, kterou appka do systémové části Linuxu
  nainstaluje až na žádost, s jejím souhlasem uživatele. Zatím jediný je
  Prohlížeč, ve kterém agent pořizuje snímky stránek projektu.
- **Rychlá virtualizace** — ve Windows funkce Windows Hypervisor Platform,
  se kterou Linux běží výrazně rychleji; bez ní běží v pomalém softwarovém
  režimu.
- **Domov projektu** — složka projektu v Linuxu pro nástroje a prostředí
  Pythonu. Není to složka projektu: při obnově prostředí se maže.
- **Uzavření projektu** — konec práce na projektu: ukončí jeho příkazy,
  prohlížeč, zpřístupněné servery a spojení s Linuxem. Soubory ani git
  nemění, nic neukládá ani neodesílá; agent si povolení k projektu ponechá
  a dalším požadavkem projekt znovu použije.
- **Profil prohlížeče** — uložená data prohlížeče (přihlášení ke službám,
  cookies) pod vlastním názvem. Patří k nastavení appky, ne k projektu: k
  projektu se připojuje a odpojuje, nejvýš jeden profil k jednomu projektu
  a jeden projekt k profilu. Data leží v Linuxu na jeho datovém disku,
  každý profil pod vlastním uživatelem Linuxu; příkazy projektů se k nim
  nedostanou. Režim pro agenta je „pouze prohlížení“ (výchozí) nebo „plné
  ovládání“. Projekt bez profilu používá prohlížeč s prázdným dočasným
  profilem, který po skončení zmizí.
- **Prohlížeč projektu** — Chromium v Linuxu v síti projektu. Běží buď jako
  jednorázový snímek stránky, jako ruční okno pro uživatele (v záložce jeho
  běžného prohlížeče), nebo jako prohlížeč, který ovládá agent nástroji
  `browser_*`. V Linuxu běží nejvýš jeden prohlížeč najednou. Dokud je
  ruční okno otevřené, agent prohlížeč projektu nedostane.
- **Povolená doména** — adresa na internetu, na kterou se smějí příkazy
  připojit. Několik zdrojů balíčků je povolených vždy, ostatní jsou
  **výjimky** jednotlivých projektů.
- **Zamítnutá doména** — doména, na kterou se příkaz pokusil připojit a appka
  mu to nedovolila.
- **Tajemství projektu** — pojmenovaná hodnota (např. heslo ke službě), kterou
  dostávají příkazy projektu. Agent zná jen její jméno a ve výstupu příkazů je
  nahrazená hvězdičkami.
- **Připojený agent** — agent, který se k appce aspoň jednou připojil. Připojit
  se smí jen programy, které na tomto počítači spustil přihlášený uživatel.
- **Zpřístupněný server** — webový server spuštěný v Linuxu, který jde otevřít
  v prohlížeči na tomto počítači.
- **Záloha projektu** — vazba projektu na soukromý repozitář na GitHubu. Agent
  do něj odesílá uložené stavy a verze. Smazat nebo přepsat historii nemůže.
  Zálohu vypne jen uživatel a znovu ji zapne také jen on.
- **Vynechaný soubor** — chráněný soubor, který přišel z GitHubu a appka ho do
  složky nezapsala. Uživatel si ho v detailu projektu prohlédne a přidá sám.
- **Záloha nastavení** — soukromý repozitář s nastavením appky a seznamem
  projektů. Má tři vrstvy: **nastavení počítače** (název, složka projektů,
  stažené projekty, připojené profily prohlížeče) patří vždy jednomu počítači;
  **sdílené nastavení appky** (nastavení, šablony, profily prohlížeče)
  a **sdílené nastavení projektů** (výjimky sítě, vzdálené servery, tajemství)
  jsou stejné na všech počítačích uživatele.
- **Synchronizace** — sloučení sdíleného nastavení mezi počítači po
  položkách. Změny různých položek se zachovají všechny; u téže položky platí
  novější změna a počítač, jehož hodnota se přepsala, na to upozorní. Smazaná
  položka zůstane 90 dní jako záznam o smazání, aby ji starší stav jiného
  počítače nevrátil.
- **Chráněný soubor** — soubor, podle kterého programy ve Windows samy
  spouštějí příkazy (nastavení agentů a editorů, konfigurace gitu). Agent ho
  smí jen číst.

- **Chybějící projekt** — projekt, ke kterému má appka data, ale jeho složka
  zmizela nebo se přejmenovala.
- **Šablona projektu** — soubor zip se soubory a složkami, ze kterého vznikne
  nový projekt se stejným obsahem. Název šablony je název souboru; šablona
  se stejným názvem nahradí dosavadní. Projekt je od založení na šabloně
  nezávislý.
- **Vzdálený server** — server projektu dostupný přes SFTP nebo FTPS, na který
  smí agent podle oprávnění buď jen číst (`read`), nebo i nahrávat, přepisovat
  a mazat (`read_write`). Srovnání složky smaže na serveru vše, co ve zdroji
  není.

## Jak spolu věci souvisejí

Projekt je základ všeho ostatního: výjimky domén, tajemství, domov v Linuxu,
zpřístupněné servery i záloha patří vždy jednomu projektu a v jiném neplatí.
Společný všem projektům je Linux včetně systémové části a doplňků, výchozí
seznam domén, připojení agenti
a připojený účet GitHub.

Data projektu patří ke složce na konkrétním místě, ne k jejímu názvu.
Přejmenovaná složka je proto nový projekt bez tajemství a výjimek, dokud ji
uživatel nepřipojí k původním datům. Po změně kořenového adresáře zůstanou
data dosavadních projektů uložená a po návratu zase platí.

Trvalé a uživatelovy jsou soubory ve složce projektu. Domov v Linuxu přežije
restart i aktualizaci appky, ale při obnově prostředí nebo smazání projektu
zmizí.

Výjimka, jejíž jméno navrhl agent, nikdy nevede do místní sítě, ani když ji
uživatel potvrdil. Přístup k zařízení v místní síti povolí jen doména, kterou
uživatel zapíše sám.

## Samooprava

Rozpracovaná operace je instalace nebo odinstalace doplňku, instalace
balíčku pro agenta a výměna systémové části Linuxu. Appka si ji před
začátkem poznamená; když ji přeruší pád nebo výpadek proudu, při dalším
spuštění ji dokončí nebo vrátí a řekne, co udělala. Poškozená systémová část
se vytvoří znovu nad obrazem z instalace; domovy, profily prohlížeče a data
projektů jsou na jiném disku a nemění se. Co appka sama nespraví, nabídne
opravit u neúspěšného kroku diagnostiky (Opravit, potom Opravit appku)
a nakonec nahlásit podpoře e-mailem, který uživatel odešle sám.
