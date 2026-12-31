# Soubory projektu

Rozdíly na Macu jsou v `macos.md` §Soubory projektu.

## Jediná cesta k souborům

Nástroje MCP i SFTP server pro Linux používají v jádře **tutéž vrstvu přístupu**, otevřenou nad adresářem jednoho projektu. Pravidla níže proto platí stejně pro agenta i pro příkazy a píšou se a testují jednou. Vrstva pracuje relativně k otevřenému adresáři projektu, nikdy nespojuje cestu jako text.

V Linuxu složku připojí `sshfs` (režim `passive`, spuštěný jádrem přes SSH) jako `~/project`: vlastník je uživatel projektu, mezipaměť názvů a atributů nejvýš 1 s. SFTP relace vidí jen svůj projekt (`projects/R3`, `projects/R4`).

## Pravidla

- **Odkazy** (`projects/R14`): existující symlink nebo junction se následuje, jen když skutečný cíl leží v témže projektu; kontrola nesmí jít obejít řetězem ani výměnou odkazu během přístupu. Cloudové zástupné soubory (OneDrive) odkazy nejsou.
- **Nový symlink** ve složce projektu vytvořit nejde, SFTP server vrátí chybu „nepodporováno“. V domově a `~/tmp` odkazy fungují. Spravovaná konfigurace gitu má `core.symlinks=false`, takže odkaz z repozitáře se uloží jako textový soubor.
- **Pevné odkazy** se nevytvářejí (chyba „nepodporováno“); obešly by ochranu chráněných cest. Nástroje místo nich kopírují.
- **Velikost písmen** (`projects/R13`): vytvoření nebo přejmenování na název lišící se od existujícího jen velikostí písmen selže s uvedením existujícího názvu. Samotná změna velikosti písmen téhož souboru je povolená.
- **Názvy neplatné ve Windows** (`<>:"|?*\`, rezervovaná jména, tečka nebo mezera na konci) se odmítnou. Dvojtečka tím vylučuje i alternativní datové proudy.
- **Práva:** soubory i složky se v Linuxu ukazují s právy 755, takže skripty jdou spustit. `chmod` a změna vlastníka uspějí bez účinku; git má proto `core.fileMode=false`. Čísla inode se po každém připojení mění, proto má git v projektu i `core.checkStat=minimal` (`features/github/backup.md`).
- Přejmenování nahradí existující cíl atomicky, pokud ho Windows nedrží otevřený; jinak skončí chybou „soubor používá jiný program“.

## Chráněné cesty (`projects/R16`)

Agent je smí číst, ne vytvořit, změnit, přejmenovat ani smazat. Porovnává se skutečný název bez ohledu na velikost písmen (tedy i přes krátký název 8.3), v kterékoli hloubce projektu:

- složka nebo soubor `.claude`, `.mcp.json`, `.codex`, `.agents`, `.vscode`, `.idea`, `.devcontainer` a vše v nich;
- v každém `.git`: `hooks`, `config`, `config.worktree`, `commondir` a totéž v `modules/**` a `worktrees/**`; soubor `.git` (odkaz na jinou složku gitu);
- složka gitu pod jiným názvem: `config` a `hooks` ve složce, která obsahuje `HEAD`, `objects` a `refs`; stejně tak doplnění těchto položek vedle existujícího `config`.

Odmítne se i přejmenování nebo smazání složky, která chráněnou cestu obsahuje, a přejmenování, kterým by vznikla. Chyba řekne, která cesta je chráněná a že ji může změnit jen uživatel mimo appku. Seznam je v kódu na jednom místě a vychází s novou verzí appky.

Založit repozitář ve složce projektu proto z Linuxu nejde: `git init`, `git clone` i `git submodule add` a `update --init` do ní skončí chybou. Git v projektu zakládá jádro na žádost agenta nebo při zapnutí zálohy (`features/github/backup.md`), případně uživatel sám. V domově a `~/tmp` tyto příkazy fungují (`github/R13`).

## Změny provedené na počítači (`projects/R12`)

Dokud projekt používá Linux, jádro sleduje jeho složku (oznámení od systému, ne opakované procházení).

- **Změněný soubor:** jádro spojením projektu, pod jeho uživatelem, vyvolá v Linuxu událost nad tímto souborem: `chmod` (bez účinku na soubor) a otevřením pro zápis bez vytvoření a bez zápisu. Programy sledující soubory dostanou událost do 1 s. Vlastní změny z Linuxu se takto nevracejí.
- **Hromadná změna nebo přetečení fronty systému:** jádro složku jednou projde a porovná, nic se neztratí.
- **Nový, smazaný a přejmenovaný soubor:** při výpisu je v Linuxu vidět do 1 s. Jádro navíc stejným způsobem (spojením projektu, pod jeho uživatelem) provede `chmod` bez účinku na jeho nadřazené složce (u přejmenování mezi složkami na obou), takže ji Vite znovu vypíše. Výpis po tomto dotyku už musí vracet nový stav, ne mezipaměť `sshfs`. Jiné sledující programy změnu samy zaznamenat nemusejí. Je to známý limit: patří do `doc/operations.md` a agent má pokyn program restartovat (`features/mcp/interface.md`).

Řídicí spojení k vyvolání událostí použít nejde: `~/project` je připojené jen v prostředí projektu a jen pro jeho uživatele, root z řídicího spojení ho nevidí. Názvy souborů se předávají jako data, nikdy jako část příkazu pro shell. Vyvolání události není příkaz agenta, do běžících příkazů ani do činnosti, která brání vypnutí Linuxu, se nepočítá.

## Akceptační kritéria

1. Každý pokus o čtení i zápis mimo projekt selže: `..`, absolutní cesta, odkaz, řetěz odkazů, junction, odkaz vyměněný během přístupu; z MCP i z Linuxu (`projects/R4`, `projects/R14`, `success-criteria/R2`). `ln -s` ve složce projektu skončí chybou, v domově projde.
2. Každý zápis do chráněné cesty selže, i s jinou velikostí písmen, krátkým názvem, přes přejmenování nadřazené složky, odkaz a holý repozitář; čtení projde (`projects/R16`).
3. `README.md` vedle `readme.md` nevznikne a původní obsah zůstane (`projects/R13`).
4. Uložení souboru na počítači zaznamená `inotifywait` i vývojový server v Linuxu do 1 s; 10 000 změn najednou se zaznamená všech (`projects/R12`). Soubor vytvořený, smazaný a přejmenovaný na počítači je do 1 s vidět ve výpisu a zaznamená ho Vite; po restartu jiného sledujícího programu odpovídá stav skutečnosti.
5. Appka po použití projektu v jeho složce nezanechá žádný vlastní soubor kromě gitu a `.gitignore`, pokud se git zakládal (`projects/R15`).
