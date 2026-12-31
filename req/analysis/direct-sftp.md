# Složka projektu v Linuxu – přímé SFTP a volitelná synchronizace

Analýza z 25. 12. 2026 ke stavu `e34816e`. Podklad pro rozhodnutí, bez změny schválených požadavků. Týká se připojení `~/project`. Vzdálené servery s FTPS a SFTP mají vlastní [požadavky](../remote.md).

## Doporučení

**Pro `~/project` doporučuji přímé SFTP přes vyhrazený port virtio-serial bez průběžného šifrování souborových dat.** Připojení a odpojení řídí ověřené SSH. Hostitel vybírá složku, ověřuje povolení a přes `ProjectFs` kontroluje každý přístup. SSHFS běží pod uživatelem projektu. Soubory zůstávají přímo na disku uživatele.

Po dobu běhu VM patří datový port jedinému projektu a jedné konkrétní složce. Při každém připojení obě strany přes řídicí SSH ověří přiřazení portu pomocí čerstvých značek. Tato kontrola zachytí náhodnou záměnu při připojení. Další obsah proudu nechrání. Při neshodě připojení zastavit. Při změně složky nebo nejasném konci relace port vyřadit do restartu VM. Pokud není volný vyhrazený port, použít stávající SFTP přes SSH.

**Proč tato volba.** Ve [druhém experimentu](local-sftp.md#výsledky-se-soubory) přímé SFTP četlo 3,53× a zapisovalo 2,14× rychleji než laboratorní OpenSSH. Čekání na náhodné čtení 4 KiB kleslo ze 7,83 na 3,22 ms. U dávkových zápisů po 4 KiB bylo o 24 % pomalejší. Samotné vynechání TLS při zachování pomocného procesu přineslo podstatně menší rozdíl.

**Před nasazením** ověřit [ukončení při zablokovaném výstupu](local-sftp.md#předání-portu-a-odebrání-přístupu), výhradní přístup k portu a [přínos proti klientu `russh` v dodávaném Debianu](local-sftp.md#jak-měření-zopakovat-a-podle-čeho-rozhodnout). Do té doby zůstává ve vydávané aplikaci SFTP přes SSH.

## Druhý režim – synchronizace složek po vzoru Dropboxu

Vedle přímého přístupu navrhuji nabídnout **průběžnou synchronizaci vybrané složky z Linuxu na počítač uživatele**. Program pracuje rychlostí místního disku VM. BoxMyBot na pozadí přenáší hotové změny. Uživatel vidí, co už má na svém disku a co ještě čeká. Jde o zatím nevyzkoušený návrh. Měření níže se týkají přímého přístupu.

| Způsob práce | Kde se soubory upravují | Kdy je má uživatel na počítači |
|---|---|---|
| Přímé SFTP v `~/project` | Na počítači uživatele. Ke stejným souborům přistupuje i Linux. | Průběžně při zápisu. Vhodné pro zdrojové soubory, které upravuje také uživatel. |
| Jednosměrná synchronizace vybrané složky | Jen v Linuxu. Kopie na počítači slouží ke čtení. | Po dokončení přenosu jednotlivých výsledků. Vhodné třeba pro postupně dokončovaná videa. |
| Pracovní data bez synchronizace | Jen v Linuxu. | Zůstávají ve VM. Patří sem `.venv`, `node_modules`, cache a mezivýsledky. |

Například při zpracování videa může program číst originál z `~/project`, stříhat a renderovat na disku Linuxu a hotový soubor přesunout do sledované složky `~/hotovo`. Appka ho přenese do uživatelem vybrané podsložky projektu, třeba `~/project/vystupy`. Další video může program zpracovávat už během přenosu prvního. Při každém přepisu několika bajtů rozpracovaného videa se tak nemusí přenášet celý soubor.

### Co doporučuji pro první verzi

- **Jeden směr a jeden zdroj změn.** Uživatel vybere dvojici složek v rámci jednoho projektu. Výchozí cíl je prázdný. Appka i pokyny pro agenta označí cílovou složku jako výstup. Změny na počítači se do zdroje ve VM nevracejí. Pro běžnou práci z obou stran zůstává přímé SFTP se [sledováním změn podle projects/R12](../projects.md).
- **Předání hotového souboru.** Program zapisuje mimo sledovanou složku a po uzavření soubor do ní přesune. Appka přenese změnu přes stávající SFTP a [kontroly přístupu k souborům](../../spec/features/projects/files.md). Na počítači zapíše dočasný soubor a po dokončení ho zveřejní atomickým přejmenováním. Dokud přenos neskončí, zůstane dostupná dosavadní úplná verze.
- **Konflikty a mazání.** Pokud uživatel mezitím cílový soubor upravil nebo smazal, appka přenos daného souboru pozastaví, zachová práci obou stran a upozorní na konflikt. Při smazání ve VM bych v první verzi kopii na počítači ponechal. Přejmenování ve VM tak může na počítači zanechat i původní soubor. Obousměrné slučování změn a zrcadlení mazání bych řešil až podle skutečné potřeby.
- **Dokončení a obnova.** Uživatel i agent mají poznat, zda přenos běží, skončil, nebo vyžaduje zásah. Při [uzavření projektu podle projects/R19](../projects.md) appka dokončí čekající přenosy nebo uvede, které výsledky zůstaly pouze ve VM. Po pádu porovná stav složek s posledním úspěšným přenosem. Po zániku posledního povolení přenosy zastaví. Pokračovat smí jen s platným povolením a po ověření původního cíle.

**Profily prohlížeče mají vlastní režim.** Aktivní profil zůstává na disku Linuxu. Po ukončení prohlížeče appka může pořídit konzistentní snímek profilu včetně přihlášení. Podle [browser/R10–R12](../browser.md) se při zapnuté záloze profil ukládá po každém zavření prohlížeče, při odpojení profilu a při uzavření projektu. Appka jej zašifruje podle [backup/R1–R2](../backup.md) a uloží do soukromého servisního repozitáře na GitHubu. Běžná výstupní složka projektu by profil ani přihlašovací údaje obsahovat neměla. Bez zapnuté zálohy zůstává profil na tomto počítači.

**Co ověřit v prototypu.** Porovnat čas od začátku zpracování videa do dostupnosti úplného výsledku na počítači s přímým zápisem přes SFTP. Zvlášť měřit dobu práce ve VM, dobu čekání na poslední přenos a místo navíc na obou discích. Vyzkoušet přerušení uprostřed přenosu, plný disk, souběžnou změnu cíle i zdroje, odebrání přístupu a restart. Žádný z těchto případů nesmí vydat částečný soubor za hotový.

## První experiment

V prvním měření níže varianta `direct` ještě neměla kontrolu přiřazení portu. Proto jsem tehdy pro další pokus doporučil vzájemně ověřené TLS 1.3. [Druhý experiment](local-sftp.md) doplnil řízení přímého přenosu přes SSH a samostatně změřil režii pomocného procesu.

### Co se změnilo v experimentu

[Současná specifikace spojení](../../spec/runtime.md#spojení-jádra-s-linuxem) už používá virtio-serial. Řídicí port 1 obsluhuje správu Linuxu. Na každém z portů 2 až 31 může jedno SSH spojení přenášet příkazy, tunely a SFTP projektu. Při oddělení souborů zůstane SSH potřeba pro příkazy a tunely. Experiment vyčlenil pro soubory další proud bajtů a ponechal standardní SFTP.

V [dosavadním měření v repozitáři](../../src/vm_speed.rs) používá `Way::Direct` vždy dosud nepoužitý port. Funkce `direct` spouští SSHFS z řídicího spojení s `allow_other`. Tato volba rozšiřuje přístup k připojené složce i na jiné uživatele podle dalších práv [FUSE](https://man7.org/linux/man-pages/man8/mount.fuse3.8.html). Tento pokus sám o sobě neověřuje bezpečné opakované přidělení portu.

V novém pokusu běželo SSHFS vždy jako uživatel projektu s `default_permissions`, bez `allow_other`. Hostitel předem zvolil právě jednu složku pro každou relaci. Použil jsem shodné kopie [SFTP serveru](../../src/sftp.rs), [ProjectFs](../../src/project_fs.rs), [pravidel názvů](../../src/projects.rs), [chráněných cest](../../src/protected.rs) a evidence `Known` z [folder_watch](../../src/folder_watch.rs). Okolní aplikaci zastoupil malý spouštěč. Zaznamenával odmítnutí, nespouštěl sledování OS, MCP ani správu povolení.

| Varianta v datech | Cesta k SFTP serveru na hostiteli |
|---|---|
| `ssh` | SSHFS passive, OpenSSH sshd v Linuxu, virtio-serial, socat a klient OpenSSH na hostiteli |
| `direct` | SSHFS passive čte a zapisuje přímo na samostatném portu. Kontrola výkonu bez ověření protistrany |
| `tls` | SSHFS passive komunikuje rourami s pomocným procesem v Linuxu. Ten přenáší SFTP přes vzájemně ověřené TLS na samostatném portu |

V sérii A používal pomocný proces standardní vstup a výstup Tokia. V sérii B pracoval přímo s neblokujícím popisovačem portu přes `AsyncFd`. Obě série měly vlastní běh virtuálu a vlastní kontroly SSH i přímého SFTP. Pomocný proces v Linuxu měl v testu práva roota, SSHFS a testovací příkazy běžely pod běžným uživatelem. Na hostiteli nebyla potřeba práva správce.

## Výsledky

[Všech 18 měření v CSV](direct-sftp.csv). Každý řádek tabulky uvádí mediány tří kol. U percentilů jde o medián tří příslušných percentilů. Časy jsou v ms. Čtení a zápis v MiB/s jsou sekvenční.

| Série a přenos | Čtení MiB/s | Zápis MiB/s | Čtení 4 KiB p50 / p95 | Zápis 4 KiB v dávce | Zápis 4 B s fsync p50 / p95 | Vytvoření souboru |
|---|---:|---:|---:|---:|---:|---:|
| A · SSH | 6,05 | 6,46 | 6,37 / 20,29 | 1,07 | 14,46 / 36,07 | 34,76 |
| A · přímo | 23,40 | 16,45 | 2,43 / 3,22 | 1,14 | 15,77 / 20,02 | 10,08 |
| A · TLS | 4,69 | 5,79 | 5,79 / 17,68 | 1,27 | 14,10 / 35,51 | 26,98 |
| B · SSH | 5,18 | 5,01 | 6,88 / 20,02 | 1,98 | 15,72 / 35,62 | 43,56 |
| B · přímo | 33,23 | 15,15 | 2,22 / 8,31 | 1,65 | 7,67 / 15,95 | 16,13 |
| B · TLS s neblokujícím portem | 11,87 | 10,05 | 4,46 / 21,23 | 1,65 | 11,19 / 17,79 | 27,37 |

**Vyhodnocení.** V sérii B mělo TLS ve všech třech kolech vyšší sekvenční propustnost než SSH. U čtení 4 KiB byl p95 s TLS o 1,21 ms delší. Vytvoření souboru s TLS trvalo v jednotlivých kolech 27,37, 19,61 a 51,22 ms. U zápisů s častým fsync ani při tvorbě mnoha souborů nelze slíbit stálý násobek zrychlení. V sérii A bylo TLS při sekvenčním přenosu dokonce pomalejší než SSH. Mezi sériemi se měnila i rychlost kontrolních variant. Výsledky nedovolují připsat celý rozdíl jedné změně kódu ani šifrování.

**Podmínky.** Hostitel Ubuntu 26.04 x86-64, QEMU 10.2.1 s TCG, 2 virtuální CPU a 512 MiB RAM. KVM nebylo k dispozici. Hostovaný Linux měl jádro Ubuntu 7.0.0-48, minimální initramfs, SSHFS 3.7.3, FUSE 3.18.2 a OpenSSH 10.2p1. Hostitelský server používal `russh-sftp 4.0.0`, `cap-std 4.0.3`, `rustls 0.23.48` a `tokio-rustls 0.26.6`. QEMU nemělo síťovou kartu ani export adresáře. Servery na hostiteli měly omezení Landlock. Test neověřoval celou izolaci vydávaného QEMU.

**Postup.** Pořadí tří přenosů rotovalo. Každé kolo zahrnovalo 16 MiB po blocích 256 KiB se synchronizací po zápisu, 128 rozptýlených čtení a 128 zápisů po 4 KiB s jediným závěrečným fsync pro dávku, vytvoření 64 jednobajtových souborů a jejich stat. Před čtením vyprázdnil cache pouze init virtuálu. Cache hostitele zůstala. Zvlášť proběhlo 24 čtyřbajtových zápisů s jednotlivými fsync nad 4 GiB v řídkém souboru a kontrola přepisu na pozici 5 GiB + 37. Po vypnutí hostitel ověřil celý 16MiB soubor, malé soubory, délku a dotčená místa řídkého souboru. Obě série prošly. Jde o čas souborových operací po připojení, bez startu a ověření relace.

## Co bylo ověřeno při odpojení

1. **Vazba na složku.** Všechny varianty přečetly správnou značku svého projektu. Druhý linuxový uživatel značku nepřečetl. Pokus uživatele projektu přepsat `.mcp.json` odmítl hostitelský server a obsah po testu souhlasil. Uživatel projektu neměl přímá práva ke klíči pomocného procesu ani k zařízení portu TLS.
2. **Totožnost.** V samostatném testu nad paměťovým proudem se spojily dvojice A–A a B–B. Dvojice A–B i B–A odmítly obě strany, i když certifikáty vydala stejná testovací autorita. Každá strana navíc porovnávala přesný certifikát očekávaný pro danou relaci. Test používal TLS 1.3 bez obnovení relace a bez časných dat. Odůvodnění vypnutí 0-RTT uvádí [RFC 8446 §8](https://www.rfc-editor.org/rfc/rfc8446#section-8). Klientský certifikát ověřoval [WebPkiClientVerifier](https://docs.rs/rustls/latest/rustls/server/struct.WebPkiClientVerifier.html).
3. **Otevřený soubor.** V paměťovém testu s přímým i TLS proudem se po zrušení kanálu `serve_until` uvolnil poslední odkaz na testovací `ProjectFs`. Nový zápis a vyprázdnění bufferu přes starý SFTP popisovač skončily chybou uzavřené relace. Obsah zůstal původní.
4. **Opětovné použití portu.** V šesti samostatných startech QEMU, třikrát v každé variantě TLS, uživatel A otevřel soubor, zapsal data a nechal ho otevřený. Hostitel ukončil server A a počkal na jeho konec. Init ukončil pomocný proces, ověřil odpojení v seznamu připojených svazků a na stejném portu vznikla nová relace s jiným certifikátem, složkou a uživatelem B. Starý proces A zůstal pro kontrolu záměrně živý. Jeho zápis i fsync selhaly ve všech šesti případech s `ENOTCONN`. Uživatel A nepřečetl značku B, zápis B prošel a kontrola na hostiteli potvrdila, že se složky nepromíchaly.

Při předběžném pokusu se SSHFS odpojilo samo a následné bezpodmínečné `umount` vrátilo chybu. Opravený test ověřuje skutečný stav připojení. Samotné [odpojení s MNT_DETACH](https://man7.org/linux/man-pages/man2/umount.2.html) nevypovídá o uzavření všech popisovačů. Proto test kontroluje i starý zápis a stav dat na hostiteli.

## Rizika při opakovaném přidělování portu ve variantě s TLS

| Situace | Dopad | Doporučení |
|---|---|---|
| Po havárii zbudou v proudu data staré relace nebo se přihlásí původní proces | Samotný port neurčuje původ požadavku. Chybné přiřazení může zasáhnout jiný projekt. | Projekt, konkrétní otevřenou složku i očekávaný certifikát určí hostitel před připojením. Před ověřením nesmí vzniknout SFTP relace. Po chybě ověření port uzavřít pro daný pokus. Nepřepínat automaticky na neověřené SFTP. |
| Během odpojování vázne zápis, odpověď nebo ukončení procesu v Linuxu | Starý server může držet soubory nebo odpovědět do další relace. | Na hostiteli zastavit přijímání práce při ztrátě posledního povolení. Oddělit zastavení vstupu od potvrzení dokončení obsluhy a uzavření souborů. Do té doby port nepřidělit. Při nejistotě ho vyřadit. |
| Uživatel odebere povolení jednomu agentovi, další má stále platné povolení | Předčasné odpojení přeruší práci druhého agenta. | Rozlišit token volání a životnost připojení projektu. Odebrat dotčená oprávnění ihned, projekt odpojit až po zániku posledního povolení. Při připojení projektu k jiné složce založit novou souborovou relaci i při stejném `project_id`. |
| Linux získá práva roota | Může číst klíče a data aktuálně povolených projektů uvnitř VM. | Zachovat hranici [sandbox/R8](../sandbox.md). Hostitel sám rozhoduje, které projekty vůbec nabízí. Klientský certifikát nesmí udělit přístup k projektu bez povolení. |
| Druhý port pro každý projekt vyčerpá kapacitu | Při 30 projektových portech zbude místo pro 15 dvojic. Častější odpojování může zrušit naměřenou výhodu. | Před změnou určit politiku přidělování. Pokud není volný ověřený druhý kanál, ponechat standardní SFTP přes SSH. Zohlednit i [konfiguraci macOS](../../spec/macos.md). |

**Zvlášť ověřit i u dnešního SSH.** V [`src/linux.rs`](../../src/linux.rs) metoda `end_project` odstraní položku z mapy, vyčká na `project-stop` a potom uvolní `slot.folder`. V [`src/sftp.rs`](../../src/sftp.rs) obal `Ending` kontroluje ukončení v `poll_read`. Zápis a flush předává proudu bez této kontroly. Z těchto míst nelze doložit, že při zablokovaném výstupu nebo souběžném přidělení portu už všechny staré operace skončily. Jde o scénář pro regresní test. V experimentu se záměna dat neprojevila. Laboratorní server měl vlastní proces a test čekal na jeho konec, což je silnější podmínka než pouhé odeslání signálu.

## Co zbývá před případnou změnou specifikace

- [Spojení jádra s Linuxem](../../spec/runtime.md#spojení-jádra-s-linuxem) a [měření](../../src/vm_speed.rs) – na stejném obrazu Debianu porovnat SFTP přes vestavěný klient `russh` s přímým SFTP řízeným přes SSH včetně času připojení, CPU, paměti, `git add`, `git status`, krátkého příkazu při dlouhém přenosu a nečinnosti. Zopakovat na Windows s TCG i akcelerací, Ubuntu s KVM a macOS s Virtualization.framework. Ověřit dlouhodobý běh při přímém čekání na port, se kterým už měla specifikace problém u sshd.
- [Odebrání a vypršení](../../spec/features/mcp/project-access.md#odebrání-a-vypršení) – ověřit limit jedné sekundy od odebrání v okně, více agentů, souběžné připojování, odpojení během velké odpovědi a pádu pomocného procesu, nedokončená data v rouře, restart VM a změnu složky podle [projects/R17](../projects.md). Šest čistých předání nepokrývá tyto situace.
- [Soubory projektu](../../spec/features/projects/files.md) – zachovat společné vynucení práv pro MCP i Linux včetně odkazů, chráněných cest a kolizí názvů. Zopakovat akceptační testy včetně Vite a sledování změn do jedné sekundy. Krátká kontrola `.mcp.json` ověřila jen část pravidel.
- **Klíče při případném nasazení varianty s TLS.** Laboratoř předem vložila testovací klíče do dočasného initramfs a používala dvojice A a B opakovaně mezi nezávislými testy. Pro vydání by bylo nutné předat čerstvé údaje pro každé připojení přes existující ověřené řídicí SSH, uchovat je pouze v paměti, omezit životnost pomocného procesu a zachovat izolaci [sandbox/R3, R7 a R8](../sandbox.md). Zásady projektu i [platnost tokenu](../mcp.md) zůstávají na hostiteli.

Pokud se přínos při běžné práci s projektem proti skutečnému klientu appky nepotvrdí, ponechal bych současné SSH. Odpadne druhý port i správa další relace. Žádná z měřených variant nepotřebovala vlastní souborový protokol.
