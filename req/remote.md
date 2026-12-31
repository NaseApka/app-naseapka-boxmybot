# Soubory na vzdáleném serveru

## R1 · funkční · zákazník
Agent přes MCP ([[mcp/R1]]) pracuje se soubory na vzdáleném serveru, který uživatel projektu nastavil: vypíše je, stáhne, nahraje a srovná celou složku se složkou projektu nebo s verzí ([[github/R16]]). Přenos dělá appka sama mimo Linux, agent dostane jen výsledek. Při srovnání složky se přenášejí jen změněné soubory a přerušený přenos jde dokončit dalším pokusem.

## R2 · funkční · zákazník
Uživatel v detailu projektu ([[ui/R3]]) zadá jeden nebo víc vzdálených serverů: název, protokol, server, port, uživatele, heslo nebo klíč ([[R4]]) a složku, mimo kterou se agent nedostane. Agent smí předvyplnit všechno kromě hesla. Nastavení i každá změna platí až po potvrzení uživatelem. Hesla a klíče jsou v úložišti hesel systému ([[mcp/R18]]) a agent je nikdy nedostane.

## R3 · omezení · zákazník
Podporované je SFTP a FTPS v pasivním režimu s ověřeným certifikátem. Nešifrované FTP appka nikdy nepoužije.

## R4 · funkční · zákazník
K SFTP se jde přihlásit heslem nebo klíčem. Klíč vytvoří appka a veřejnou část dá uživateli zkopírovat. Neznámý otisk serveru přenos zastaví, dokud ho uživatel v okně nepotvrdí; agent to udělat nemůže. K jednomu serveru jde uložit víc otisků a vložit jich víc najednou.

## R5 · funkční · zákazník
U každého serveru uživatel zvolí, co agent smí: číst, nebo číst a zapisovat; výchozí je číst a zapisovat. Zápis zahrnuje nahrání, přepsání i smazání souborů, okno na to při nastavení upozorní. V povoleném rozsahu se appka na jednotlivé přenosy neptá. Se zápisem srovnání složky smaže na serveru i soubory, které v projektu nejsou, bez ohledu na to, kdo je vytvořil; jen se čtením nic nenahrává ani nemaže.

## R6 · funkční · zákazník
Tlačítko „Vyzkoušet připojení“ ověří přihlášení a přístup ke složce a rozliší aspoň špatné přihlašovací údaje, nedostupný server, neznámý otisk a chybějící složku. U každé chyby poradí, co dělat.

## R7 · omezení · zákazník
Vzdálený server i jeho přihlašovací údaje ([[R2]]) patří jednomu projektu ([[projects/R1]]). Přenos čte a zapisuje místní soubory jen ve složce téhož projektu; server ani soubory jiného projektu v něm použít nejde, ani když o to agent požádá. Odpověď agentovi vždy uvede projekt, server a složku, se kterými se pracovalo. Splněno, když v automatických testech selže každý pokus použít server jednoho projektu se soubory druhého.
