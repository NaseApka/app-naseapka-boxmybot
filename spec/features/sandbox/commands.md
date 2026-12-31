# Příkazy

## Spuštění (`mcp/R8`)

`bash -c <command>` pod uživatelem projektu v `~/project`, bez terminálu, s prázdným vstupem. Prostředí: běžné proměnné, `LANG=C.UTF-8`, síť přes bránu `netgate` bez proměnných proxy (`features/network/domains.md`), git (`features/github/backup.md`) a tajemství projektu. Výsledek nese zvlášť `stdout`, `stderr`, `exit_code`, dobu běhu a `blocked_connections` – spojení zablokovaná projektu během příkazu s doménou, portem, protokolem a důvodem (`network/R7`). Nenulový návratový kód není chyba nástroje.

## Časový limit (`mcp/R14`)

Výchozí 120 s, nejvýš 200 s (agenti mají vlastní limit volání). Po limitu se ukončí příkaz se všemi potomky, po 5 s násilně; výsledek má dosavadní výstup, `timed_out: true` a radu použít příkaz na pozadí. Zruší-li volání agent, platí totéž.

## Délka výstupu (`mcp/R13`)

Nevejde-li se výstup do odpovědi, vrátí se začátek a konec a celý (do 10 MB na proud) se uloží do `~/tmp/output/`; odpověď uvede cestu pro `read_file`.

## Na pozadí (`mcp/R15`)

Běží do skončení, zastavení nebo vypnutí Linuxu. Jádro drží posledních 5 MB výstupu; `offset` na už zahozenou část vrátí nejstarší dostupnou a řekne to. Skončený příkaz zůstane čitelný do vypnutí Linuxu, nejvýš 20 na projekt. Cizí `command_id` projekt nevidí.

## Maskování (`mcp/R19`)

Každý výskyt hodnoty tajemství projektu se ve výstupu nahradí `***` dřív, než ho jádro vrátí nebo uloží do `~/tmp/output/`; i když je hodnota rozdělená mezi dvě části výstupu nebo stojí na hranici oříznutí. U víceřádkové hodnoty se maskují i její řádky od 8 znaků. Platí i po změně hodnoty pro příkazy spuštěné se starou.

## Akceptační kritéria

1. `stdout`, `stderr` a návratový kód odpovídají skutečnosti i při souběhu deseti příkazů (`mcp/R8`, `mcp/R9`).
2. Po limitu nezůstane žádný potomek příkazu (`mcp/R14`).
3. Server spuštěný na pozadí běží mezi voláními a po zastavení uvolní port (`mcp/R15`).
4. `echo $SECRET` vrátí `***` v přímém výstupu, na pozadí i v uloženém souboru (`mcp/R19`).
5. Automatický test: po ukončení `sshfs` (resp. připojení složky) v Linuxu se další příkaz projektu nespustí, projekt se uzavře včetně příkazů na pozadí a složka se připojí znovu; nepovede-li se to, volání vrátí `project_folder_lost` a do prázdného `~/project` nic nezapíše (`sandbox/R17`, `projects/R19`).
