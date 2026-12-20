# Dokumentace

## R1 · funkční · zákazník
Appka má ve složce `doc/boxmybot/` dokumentaci pro uživatele a pro toho, kdo je s appkou učí, ne pro vývojáře. Je exportovaná jako artefakt `doc_boxmybot` v `cml_metadata.yaml`. Splněno, když obsahuje vše podle [[R3]] až [[R10]], [[R12]] a [[R13]].

## R2 · kvalitativní · zákazník
Dokumentace ([[R1]]) popisuje jen to, co aktuální verze appky opravdu umí; co ještě neumí, je výslovně označené. Mění se spolu s chováním, které popisuje.

## R3 · funkční · zákazník
Dokumentace ([[R1]]) vysvětluje motivaci: jaký problém appka řeší (agent na běžném počítači, bezpečnost dat, oddělení od zbytku systému), pro koho je ([[audience/R1]]) a čím se práce s ní liší od agenta, který pracuje přímo v systému bez ní ([[purpose/R2]]).

## R4 · funkční · zákazník
Dokumentace ([[R1]]) popisuje, co appka dělá, na co se dá spolehnout (např. přístup jen k vybrané složce podle [[projects/R4]], příkazy v odděleném Linuxu podle [[sandbox/R7]]) a co nedělá nebo nezaručuje ([[non-goals/R1]], [[constraints/R4]]).

## R5 · funkční · zákazník
Dokumentace ([[R1]]) popisuje krok za krokem instalaci na každém podporovaném systému ([[platform/R1]]): požadavky na počítač ([[platform/R11]]), samotnou instalaci ([[platform/R2]]), varování při prvním spuštění ([[platform/R7]]) a odinstalaci ([[platform/R13]]).

## R6 · funkční · zákazník
Dokumentace ([[R1]]) popisuje, jak k appce připojit Claude a Codex: konfiguraci MCP ([[mcp/R3]]), text do pokynů projektu ([[mcp/R23]]) a ověření, že spojení funguje ([[mcp/R4]]).

## R7 · funkční · zákazník
Dokumentace ([[R1]]) úplně popisuje MCP rozhraní ([[mcp/R1]]): u každého nástroje, případně resource a promptu, co dělá, jeho parametry, co vrací, jaké chyby může vrátit a jaká omezení platí (velikost podle [[mcp/R13]], čas podle [[mcp/R14]], přístupné cesty podle [[mcp/R7]]). K tomu uvádí typické úlohy, které agent přes MCP zvládne, s příkladem volání a odpovědi. Splněno, když v popisu nechybí nic, co appka přes MCP nabízí.

## R8 · funkční · zákazník
Dokumentace ([[R1]]) uvádí omezení a známé problémy appky, včetně známých limitů pojmenovaných v ostatních požadavcích (např. [[sandbox/R8]], [[mcp/R5]]).

## R9 · funkční · zákazník
Dokumentace ([[R1]]) popisuje samostatný účet počítače, který nabízí úvodní obrazovka ([[ui/R11]]), na každém podporovaném systému: účet má být bez práv správce, nemá se v něm přihlašovat k vlastním cloudovým úložištím a účtům, heslo správce se nemá zadávat bez jasného důvodu a jak mezi účty přepínat. Řekne i to, co oddělení nechrání, např. sdílené složky, externí disky a služby běžící na počítači, a že agentní aplikaci i GitHub je v novém účtu potřeba nastavit znovu.

## R10 · funkční · zákazník
Dokumentace ([[R1]]) popisuje, jak vyrobit šablonu projektu ([[templates/R2]]): co musí zip obsahovat, jak zapsat název, popis, autora, verzi a licenci ([[templates/R3]]), nastavení projektu ([[templates/R6]]) a úvodní prompt pro agenta ([[templates/R7]]), a co appka odmítne. Obsahuje i úplný malý příklad šablony, který jde rovnou použít.

## R11 · funkční · zákazník
Na `https://boxmybot.com` ([[constraints/R7]]) je veřejný web appky na GitHub Pages z jejího veřejného repozitáře ([[constraints/R1]]). Úvodní stránka srozumitelně řekne, co appka dělá a pro koho je ([[R3]]), a pro každý podporovaný systém ukáže instalační příkaz s tlačítkem Zkopírovat ([[platform/R2]]). Dál web obsahuje celou dokumentaci ([[R1]]) a odkazy na zdrojový kód, licenci ([[constraints/R2]]) a vydání ([[platform/R14]]). Obsah vzniká ze stejných souborů jako dokumentace a po každém vydání se aktualizuje sám. Každá část webu i README v repozitáři má vlastní stálý odkaz s kotvou, aby šlo odkázat a skočit rovnou třeba na instalaci; úvodní stránka a README mají na začátku odkazy na své hlavní části. Web nic nesleduje a nepoužívá cookies. Splněno, když na něm uživatel bez znalosti GitHubu najde postup instalace pro svůj systém a popsaná verze odpovídá poslednímu vydání.

## R12 · funkční · zákazník
Dokumentace ([[R1]]) popisuje úplnou sadu funkcí appky: u každé funkce, kterou požadavky slibují uživateli, vysvětlí, co umí, k čemu slouží a jak se používá. Splněno, když v ní nechybí žádná funkce, kterou uživatel v appce najde.

## R13 · funkční · zákazník
Dokumentace ([[R1]]) popisuje zálohu nastavení a hesel ([[backup/R1]]): co se zálohuje a co ne ([[backup/R2]]), jak vytvořit a bezpečně uschovat obnovovací kód ([[backup/R3]]), co dělat při jeho ztrátě nebo úniku ([[backup/R4]]), jak vše obnovit na novém počítači i bez kódu ([[backup/R5]]), jak zálohu vypnout a repozitář smazat ([[backup/R6]]) a jak pracovat s více zálohami a počítači ([[backup/R7]]). Řekne i to, že kdo získá kód i přístup ke GitHubu, přečte zálohovaná hesla, a doporučí dvoufázové ověření.

## R14 · funkční · zákazník
Web ([[R11]]), README i celá dokumentace ([[R1]]) jsou v jazycích čeština, angličtina, němčina, francouzština, španělština, polština, italština a portugalština. Web se otevře v jazyce prohlížeče; když ho nepodporujeme, anglicky. Titulek úvodní stránky má tvar „BoxMyBot – <claim>“ s claimem v jazyce zobrazené stránky. Splněno, když každá část webu a README existuje ve všech osmi jazycích a odpovídá stejné verzi.
