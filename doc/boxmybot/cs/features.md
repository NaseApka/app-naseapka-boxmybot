# Přehled funkcí

Všechno, co v BoxMyBot najdete, na jednom místě: co funkce umí, k čemu je
a jak se používá. Podrobnosti jsou v odkazovaných návodech.

<a id="basics"></a>

## Základ: projekty, agent a Linux

- **Složka pro projekty.** Při prvním spuštění vyberete jednu složku, výchozí
  je `BoxMyBot` ve vaší domovské složce. Každá její podsložka je **projekt**.
  Agent pracuje jen se soubory projektu, který mu povolíte. Složku jde změnit
  tlačítkem **Změnit** v hlavním okně, otevřít tlačítkem **Otevřít složku**.
- **Propojení s agentem.** Claude nebo ChatGPT/Codex se k appce připojí přes
  rozhraní MCP. Tlačítko **Propojit agenta** v hlavním okně ukáže postup
  ([Propojení s Claude a Codexem](connecting-agents.md)). Seznam **Agenti**
  ukazuje, kdo se připojil a kdy naposledy.
- **Povolení projektu.** Když agent poprvé chce pracovat s projektem, nahoře
  v okně se objeví žádost s tlačítky **Povolit** a **Zamítnout**. Povolené
  projekty jsou v seznamu **Povolené projekty**; tlačítkem **Odebrat** agentovi
  přístup vezmete. Agent si umí projekt i založit, vždy po vašem povolení.
- **Oddělený Linux.** Příkazy agenta běží v malém Linuxu uvnitř appky, ne ve
  vašem systému. Spustí se sám s prvním příkazem a po čase nečinnosti se
  vypne. Stav je vidět u každého projektu; tlačítko **Vypnout Linux** ho vypne
  hned. Okno ukazuje, kolik místa disk Linuxu zabírá.
- **Co agent přes appku umí:** číst a upravovat soubory projektu, hledat
  v nich, spouštět příkazy a programy na pozadí, instalovat programy do
  Linuxu, spustit webový server a udělat snímek stránky, ukládat změny
  a verze, přenášet soubory na vzdálené servery. Úplný popis je v [Rozhraní
  MCP](mcp-interface.md), co appka nezaručuje, v [Co appka umí a co
  ne](capabilities.md).

<a id="main-window"></a>

## Hlavní okno

- **Zastavit práci** (červené tlačítko nahoře, také v menu ikony): okamžitě
  ukončí všechny příkazy, přenosy i odesílání na GitHub a vypne Linux. Agent
  pak nic nesmí, dokud nestisknete **Pokračovat**; platí to i po restartu
  appky. Okno vypíše, co se přerušilo. Kontrolu „vše funguje“ při zastavené
  práci spustit nejde.
- **Žádosti agenta** nahoře v okně: o projekt, o adresu na internetu, o zapnutí
  zálohy, a o vzdálený server. Každou povolíte nebo
  zamítnete. Žádost o doplněk (například **Prohlížeč**) má tlačítka
  **Nainstalovat** a **Odmítnout** a po instalaci ukazuje průběh; odmítnutý
  doplněk už appka znovu nenabízí, nainstalovat ho jde v Nastavení.
- **Chyby s radou**: když něco přestane fungovat (Linux nečekaně skončí nebo
  neodpovídá, opakuje se stejná chyba), okno to řekne a nabídne kontrolu.
- **Projekty**: u každého je vidět, zda agent pracuje nebo kdy naposledy, stav
  Linuxu, běžící příkazy na pozadí a upozornění na neodeslanou zálohu.
  Kliknutím na název otevřete detail projektu. Chybějící složka je označená
  červeně s tlačítky **Vybrat jinou složku…** a **Smazat data**.
- **Šablony projektů**: **Přidat šablonu…** (nebo přetažení zipu do okna),
  **Nový projekt ze šablony**, odebrání šablony
  ([Šablony projektů](project-templates.md)).
- **Zkontrolovat, že vše funguje**: krok za krokem vyzkouší Linux, soubory,
  příkaz, webový server, internet, povolenou i nepovolenou adresu, váš
  prohlížeč a spojení s agentem. U chyby poradí a nabídne **Zkopírovat** text
  pro AI. Totéž jde spustit příkazem `boxmybot --test`. Když doplněk
  Prohlížeč není nainstalovaný, jeho ověření přeskočí.
- **Režim Linuxu** u velikosti disku Linuxu: „Linux běží s rychlou
  virtualizací“, nebo „Linux běží v pomalém softwarovém režimu“. Ve Windows je
  u pomalého režimu tlačítko **Zrychlit**: zapne funkci Windows Hypervisor
  Platform (Windows se zeptá na práva správce). Zrychlení začne platit po
  restartu Windows, který si naplánujete sami; appka počítač nerestartuje.
  Je-li virtualizace vypnutá v nastavení BIOS/UEFI počítače, appka to řekne.
- **Záloha na GitHub**: připojení účtu GitHub, stažení projektů z GitHubu
  (**Stáhnout projekty z GitHubu**) a odpojení.
- **Nastavení** a **O aplikaci** (verze a co je nového).

<a id="project-detail"></a>

## Detail projektu

- **Povolené adresy**: na které adresy na internetu smí projekt kromě
  výchozího seznamu. Adresu přidáte nebo odeberete; **sady adres** (např. GitHub
  nebo npm) přidáte jedním kliknutím. Po rozbalení **Podrobnosti** je i protokol, port a seznam zablokovaných spojení, které jde zaškrtnutím povolit.
- **Změny a verze**: agent pracuje v pojmenovaných změnách a ukládá stavy.
  Změnu **Přijmout**, **Odložit** nebo **Zahodit**, soubory **Vrátit
  k dřívějšímu stavu**, **Vytvořit verzi**. Projekt bez gitu má upozornění
  a tlačítko **Zapnout git**.
- **Záloha**: zapnutí a vypnutí zálohy projektu do soukromého repozitáře na
  GitHubu, čas poslední zálohy a soubory, které se nezálohují.
- **Vzdálené servery**: přidání serveru (SFTP nebo FTPS), potvrzení serveru
  navrženého agentem, **Vyzkoušet připojení**. Hesla zůstávají v počítači,
  agent je nevidí.
- **Zpřístupněné adresy**: weby, které agent spustil v Linuxu a zpřístupnil ve
  vašem prohlížeči, s tlačítky **Otevřít** a **Vypnout**.
- **Tajemství**: hesla a klíče, které dostávají příkazy agenta jako proměnné
  prostředí. Agent je může získat, proto ukládejte jen údaje s omezeným
  oprávněním.
- **Místo v Linuxu**: kolik zabírá domov projektu v Linuxu.
- **Povolení agentů**: kdo má k projektu přístup, s tlačítkem **Odebrat**.
- **Text do pokynů projektu**: nepovinný text pro Claude nebo Codex
  s tlačítkem Zkopírovat; agent pak sám ví, že má pracovat přes BoxMyBot.
- **Uzavřít projekt**: ukončí příkazy, prohlížeč a spojení projektu
  s Linuxem a ukáže, co se ukončilo a jaké změny zůstaly neuložené nebo
  neodeslané. Agent k projektu přístup neztratí.
- **Obnovit prostředí** (smaže domov projektu v Linuxu, soubory projektu
  zůstanou) a **Smazat projekt**.
- **Prohlížeč projektu**: připojení profilu prohlížeče z Nastavení (tlačítka
  **Připojit** a **Odpojit**) a **Otevřít prohlížeč**: prohlížeč projektu
  v záložce vašeho běžného prohlížeče. V něm se můžete přihlásit ke službám;
  agent pak pracuje s tímto přihlášením podle režimu profilu.

<a id="settings"></a>

## Nastavení

- **Vzhled** (světlý, tmavý, podle systému). Okno má jediný režim; technické podrobnosti jsou v příslušném oddílu po rozbalení **Podrobnosti**.
- **Spouštět po přihlášení**: zapnuté od instalace, aby se agent mohl
  připojit kdykoli.
- **Kontrolovat aktualizace.** Automatická instalace nové verze: **Zatím
  nefunguje**; novou verzi nainstalujete příkazem z
  [návodu](installation.md).
- **Doplňky**: seznam doplňků (zatím **Prohlížeč**) s popisem, stavem
  a místem, které nainstalovaný zabírá, a tlačítky **Nainstalovat**
  a **Odinstalovat**.
- **Zrychlení Linuxu** (jen Windows): stav funkce Windows Hypervisor Platform
  a tlačítko **Zrychlit**, když zapnutá není.
- **Paměť pro Linux**: nejvýš polovina paměti počítače, projeví se po příštím
  spuštění Linuxu.
- **Záloha nastavení** a **Záloha hesel**: nastavení, projekty a hesla na
  GitHub ([Záloha nastavení a hesel](settings-backup.md)).
- **Záznamy**: co appka dělala; **Prohlédnout obsah** a **Uložit do souboru**
  pro podporu nebo svou AI. Hesla ani obsah souborů v nich nejsou
  ([Instalace a odinstalace](installation.md)).
- Na Linuxu **Odinstalovat BoxMyBot**.
- **Profily prohlížeče**: profily s uloženými přihlášeními, jejich režim pro
  agenta (**Pouze prohlížení** nebo **Plné ovládání**), projekt, ke kterému
  jsou připojené, a stav zálohy. Profily se zálohují jen se zapnutou zálohou
  hesel; jinak jsou jen na tomto počítači.

<a id="tray"></a>

## Ikona v oznamovací oblasti

Appka běží na pozadí i se zavřeným oknem. Ikona ukazuje stav (vše v pořádku,
něco nefunguje, práce zastavena, čeká na vás žádost) a počet připojených
agentů. Menu: **Otevřít**, **Zastavit práci** / **Pokračovat**, **Vypnout
Linux**, **Ukončit**. Nová žádost, chyba nebo nová verze přijde jako
upozornění systému.

<a id="first-start"></a>

## Úvodní obrazovka

Při prvním spuštění appka ukáže uvítání a poznámku o licenci. Licenci si
přečtete tlačítkem **Zobrazit licenci**; tlačítkem **Pokračovat** s ní
souhlasíte a appka pokračuje výběrem složky pro projekty.
