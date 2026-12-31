# Rychlé soubory projektu v Linuxu

Black box z pohledu uživatele a agenta (agenta nahrazuje skript přes `boxmybot-connect`). Přesné srovnání rychlosti s 0.1.1 dělá před vydáním skript implementátora (`scripts/measure_project_files.py`, výsledek v popisu vydání). Tady se ověřuje to, co uživatel pozná: že práce se soubory je svižná a že projekty zůstávají oddělené. Linux v kontejneru (TCG/KVM podle prostředí), Windows v obou režimech virtualizace, pokud je to dostupné. Velikost okna 1366×768 a 1920×1080.

## S1 Velký soubor a hodně malých souborů
Spustit při: src/data_port.rs, src/pumped_port.rs, src/project_fs.rs, src/file_watch.rs, src/folder_watch.rs, src/vm_link.rs, src/git_changes.rs, src/git_relay*.rs, package/qemu-*.lock, src/sftp.rs, package/vm/, src/linux.rs
Pokrývá: sandbox/R17, sandbox/R3
1. Do složky projektu dám soubor 1 GiB a podsložku s 5 000 malými soubory v repozitáři gitu.
2. Agent v projektu spustí `sha256sum` velkého souboru, zapíše jeho kopii do `~/project` a spustí `git status`.
3. Během kopírování pošle agent krátký příkaz (`echo ok`).

Očekávám: všechno doběhne bez chyby, kontrolní součet sedí s hostitelem, kopie se objeví ve složce na počítači; krátký příkaz odpoví do 1 s i během přenosu; `git status` nad 5 000 soubory trvá řádově sekundy, ne desítky sekund. Změřené časy zapíšu do závěru běhu (orientačně, srovnání s 0.1.1 je v popisu vydání).

## S2 Změna ze strany uživatele je hned vidět v Linuxu a naopak
Pokrývá: sandbox/R17, projects/R3
1. Upravím soubor ve složce projektu v editoru na počítači.
2. Agent ho hned přečte; pak agent zapíše nový soubor.

Očekávám: agent vidí moji změnu hned, nový soubor od agenta se objeví ve složce na počítači bez zpoždění a se správným obsahem (UTF-8, české znaky).

## S3 Oddělení projektů při přepínání a odpojování
Pokrývá: sandbox/R18, sandbox/R3, projects/R17
1. Dva projekty A a B, každý s vlastním agentem (dva skripty). Agent A zapisuje ve smyčce soubory do `~/project`.
2. Během zápisu uzavřu projekt A tlačítkem, pak ho agent znovu použije; přejmenuji složku projektu B a připojím ji zpět; zastavím práci a Linux se znovu spustí.
3. Simulace pádu připojení: agent ukončí vlastní proces připojení (`pkill -9 sshfs`) a pošle další příkaz.
4. Agent B vypíše `~/project` a hledá soubory z A (`find / -name 'a-*' 2>/dev/null`).

Očekávám: soubory A jsou jen ve složce A, nikdy ve složce B ani v Linuxu projektu B; přerušený zápis buď selže s chybou, nebo zůstane celý ve složce A; po obnovení projekt A normálně funguje; po pádu připojení se `~/project` sám obnoví, nebo agent dostane srozumitelnou chybu.

## S4 Místo v Linuxu
Pokrývá: sandbox/R13
1. Otevřu hlavní okno a detail projektu, Linux běží; pak Linux vypnu a otevřu detail znovu.

Očekávám: hlavní okno vždy ukazuje velikost disku Linuxu; velikost domova projektu se ukáže při otevřeném detailu, když Linux běží; otevření detailu Linux nespouští (ikona i diagnostika to potvrdí).
