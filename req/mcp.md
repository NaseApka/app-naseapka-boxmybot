# Rozhraní MCP

## R1 · rozhraní · zákazník
Appka je MCP server. Agent pracuje jen v projektech ([[projects/R1]]), které mu povolil uživatel ([[R6]]); každé volání kromě výpisu projektů, žádosti o projekt, výpisu šablon ([[templates/R1]]) nese token povolení jednoho projektu a provede se v něm. Jiný projekt agent tokenem zvolit nemůže.

## R2 · omezení · zákazník
Appka nic nezapisuje do nastavení agentních systémů (Claude, ChatGPT); propojení provede uživatel sám podle návodu ([[R3]]).

## R3 · funkční · zákazník
V okně appky ([[ui/R1]]) dostane uživatel návod k propojení s agentem: pro aplikaci Claude Desktop (chat i záložku Code) soubor `.mcpb`, pro ChatGPT/Codex jen blok nastavení appky s tlačítkem Zkopírovat a postup, kam ho do souboru vložit; appka nastavení agenta jen přečte ([[R2]]), a je-li v něm už správně, okno řekne „Už je nastaveno“, při chybě ukáže jen dotčený blok k opravě. Návod uživatele připraví na to, že se agent může ptát na povolení nástrojů appky, a řekne, co odpovědět. Propojení s Claude Code v terminálu návod nepokrývá. Návod pokrývá Claude Desktop a ChatGPT/Codex na každém podporovaném systému ([[platform/R1]]), na Ubuntu jejich verze pro Linux. Uživatel může propojit jednoho z agentů nebo oba zároveň; oba pak s appkou pracují souběžně ([[R9]]).

## R4 · funkční · zákazník
Appka ověří a uživateli ukáže, že se agent skutečně připojil.

## R5 · kvalitativní · zákazník
Appka přijímá agenty jen z tohoto počítače a jen od programů spuštěných přihlášeným uživatelem počítače; po síti, z webové stránky, z Linuxu ([[sandbox/R1]]) ani z jiného účtu na počítači se připojit nejde. Programy téhož uživatele appka mezi sebou nerozlišuje, je to známý limit.

## R6 · funkční · zákazník
Agent přes MCP vypíše názvy projektů a požádá o otevření projektu nebo o založení nového (vznikne nová podsložka). Appka zobrazí dotaz s názvem projektu a volbami Povolit / Zamítnout; po povolení dostane agent náhodný token, který vydá appka ([[R22]]). Agent může mít povolených víc projektů, každý se samostatným povolením a vlastním tokenem, třeba při převodu obsahu z jednoho projektu do druhého. Návod k propojení ([[R3]]) a popis nástrojů agentovi řeknou, že má o projekt požádat na začátku chatu, token si pamatovat pro každý projekt zvlášť a posílat ho s každým voláním.

## R7 · funkční · zákazník
Agent ve zvoleném projektu čte soubor, zapíše soubor, upraví část souboru a vypíše obsah složky; vše jen uvnitř složky projektu ([[projects/R4]]) a dočasné složky ([[projects/R5]]).

## R8 · funkční · zákazník
Agent spustí příkaz v Linuxu pod uživatelem zvoleného projektu ([[projects/R2]]) ve složce `~/project` ([[projects/R5]]) a dostane zvlášť standardní výstup, chybový výstup a návratový kód.

## R9 · kvalitativní · zákazník
Appka obslouží souběžně více agentů, každého ve svém projektu, aniž by se navzájem ovlivnili.

## R10 · funkční · zákazník
Čtení souboru ([[R7]]) umí vrátit jen zvolený rozsah řádků nebo konec souboru.

## R11 · funkční · zákazník
Agent vyhledá text nebo regulární výraz v souborech projektu a dostane výsledky ve tvaru soubor, řádek, text; a vyhledá soubory podle masky (např. `**/*.html`).

## R12 · funkční · zákazník
Úprava části souboru ([[R7]]) nahradí agentem zadaný úsek textu jiným, bez posílání celého souboru; neexistuje-li úsek v souboru přesně jednou, úprava selže a soubor zůstane beze změny.

## R13 · kvalitativní · konzultant
Odpovědi MCP mají omezenou délku; delší výstup (např. příkazu [[R8]]) se ořízne a agent dostane informaci o oříznutí a jak získat zbytek.

## R14 · funkční · konzultant
Příkaz ([[R8]]) má časový limit; po jeho překročení appka příkaz ukončí a agent dostane dosavadní výstup a informaci, že vypršel čas.

## R15 · funkční · konzultant
Agent může spustit příkaz na pozadí (např. vývojový webový server pro [[browser/R1]]), později si přečíst jeho dosavadní výstup a ukončit ho.

## R16 · funkční · konzultant
Appka agentovi přes MCP sdělí pravidla prostředí: trvalé a uživatelovy jsou jen soubory v `~/project` ([[projects/R5]]); domov se smaže při obnově prostředí ([[projects/R7]]) nebo smazání projektu ([[projects/R8]]); `~/tmp` je na dočasné soubory; odkazy (symlinky) jdou vytvářet jen mimo `~/project` ([[projects/R14]]). Git ve složce projektu zakládá appka, ne příkaz `git init` ([[github/R12]]). Po vytvoření, smazání nebo přejmenování souboru agent restartuje sledující programy, které to samy nezaznamenají ([[projects/R12]]). Pravidla zahrnují i zacházení s tajemstvími: agent zná jen jejich jména, hodnoty dostávají příkazy jako proměnné prostředí ([[projects/R10]]) a ve výstupu jsou zamaskované ([[R19]]). Pravidla jsou v úvodních instrukcích serveru i v popisu nástrojů, které zapisují nebo spouštějí příkazy. Appka agentovi hned po připojení řekne i to, jaké nástroje jsou v Linuxu předinstalované a k čemu slouží ([[sandbox/R4]]), včetně zmenšení a převodu obrázků včetně HEIC, a že o další balíček může požádat ([[sandbox/R5]]). Před uzavřením projektu ([[projects/R19]]) má agent rozpracovanou práci uložit. Závislosti, databáze a mezivýsledky ukládá do domova projektu, hotové výsledky pro uživatele do `~/project` ([[projects/R20]]). Seznam vždy odpovídá skutečnému obsahu Linuxu v dané verzi appky.
@schváleno: zákazník

## R17 · funkční · konzultant
Agent si pro zvolený projekt vyžádá informace o prostředí: cesty (projekt, domov, tmp), co z nich je trvalé ([[R16]]), dostupné verze Pythonu ([[sandbox/R6]]) a povolené domény ([[network/R5]]) a jména tajemství projektu bez hodnot ([[projects/R9]]).
@schváleno: zákazník

## R18 · omezení · konzultant
Tajemství appky (např. přístupové tokeny) chrání appka úložištěm hesel systému (Správce pověření ve Windows, Klíčenka na Macu, klíčenka GNOME na Ubuntu): drží je přímo v něm, nebo v souboru zašifrovaném klíčem, který je jen v něm. V čitelné podobě nikdy na disku nejsou.

## R19 · funkční · konzultant
Pokud se hodnota tajemství ([[projects/R9]]) objeví ve výstupu příkazu, appka ji před předáním agentovi nahradí `***`. Jde o ochranu proti nechtěnému úniku, ne proti záměrnému ([[projects/R11]]).

## R20 · omezení · zákazník
Appka hlídá jen to, co agent dělá přes ni. Co smí agent vlastní cestou, určuje jeho výrobce a uživatel; appka to nenastavuje, neomezuje ani k tomu nedává doporučené nastavení. Návod k propojení ([[R3]]) to řekne jednou srozumitelnou větou.

## R21 · funkční · zákazník
Práci se změnami a verzemi ([[github/R15]], [[github/R16]]) zvládne agent přes nástroje MCP, aniž by skládal příkazy `git`: zjistí stav projektu (rozdělaná a odložené změny, neuložené a neodeslané úpravy, poslední verze), změnu založí, uloží její stav, ukáže rozdíly, odloží ji, vrátí se k ní, přijme ji nebo zahodí a vrátí projekt k dřívějšímu stavu ([[github/R14]]). Každá odpověď řekne, jaký je teď stav a co má smysl udělat dál; u konfliktu vyjmenuje dotčené soubory a postup řešení. Nástroj, který by mohl přepsat neuloženou práci, ji nejdřív uloží. Běžné příkazy `git` fungují dál ([[github/R4]]).

## R22 · funkční · zákazník
Token ([[R6]]) platí jen pro svůj projekt a zanikne po 7 dnech, kdy s ním agent nevolal; restart appky ani počítače ho nezruší. Neplatný nebo chybějící token vrátí agentovi srozumitelnou odpověď, že má o projekt požádat znovu. Okno appky ukáže každého agenta u povoleného projektu jednou, i když má v projektu povolených víc konverzací. Uživatel mu může přístup k projektu kdykoli odebrat; tím přestanou platit tokeny všech jeho konverzací v tomto projektu. Přístup jiného agenta ani přístup k jiným projektům se tím nezmění. Splněno, když v automatických testech selže každé volání s tokenem jiného projektu, s odebraným nebo prošlým tokenem nebo bez tokenu, a když po odebrání přístupu selžou všechny konverzace daného agenta v projektu, zatímco druhý agent pracuje dál.

## R23 · funkční · zákazník
Uživatel může agentovi jednou pro celý projekt říct, že v něm má se soubory a příkazy pracovat přes appku. Detail projektu k tomu nabídne krátký text s názvem projektu a tlačítkem Zkopírovat, který uživatel vloží do pokynů projektu v Claude nebo ChatGPT. Je to nabídka, ne podmínka: appka funguje i bez ní, nepřipomíná ji a nezobrazuje kvůli ní žádný dotaz. Text agentovi jen radí, nic nevynucuje. Splněno, když agent v novém chatu s tímto textem sám požádá o správný projekt ([[R6]]) a pracuje přes appku, aniž by mu to uživatel připomněl.
