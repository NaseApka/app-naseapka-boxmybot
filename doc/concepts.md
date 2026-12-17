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
- **Domov projektu** — složka projektu v Linuxu pro nástroje a prostředí
  Pythonu. Není to složka projektu: při obnově prostředí se maže.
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
  projektů. Může v něm být víc záloh, například pro každý počítač jedna.
  Každý počítač zálohuje do jedné z nich.
- **Chráněný soubor** — soubor, podle kterého programy ve Windows samy
  spouštějí příkazy (nastavení agentů a editorů, konfigurace gitu). Agent ho
  smí jen číst.

- **Chybějící projekt** — projekt, ke kterému má appka data, ale jeho složka
  zmizela nebo se přejmenovala.

## Jak spolu věci souvisejí

Projekt je základ všeho ostatního: výjimky domén, tajemství, domov v Linuxu,
zpřístupněné servery i záloha patří vždy jednomu projektu a v jiném neplatí.
Společný všem projektům je Linux, výchozí seznam domén, připojení agenti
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
