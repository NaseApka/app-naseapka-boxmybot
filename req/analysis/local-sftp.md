# Kolik stojí TLS při přístupu ke složce projektu

25. 12. 2026 · Doplnění [prvního experimentu](direct-sftp.md) ke stavu `95bad83`. Jde o podklad k rozhodnutí. Schválené požadavky ani aplikace se tím nemění.

## Doporučení

**Pro místní složku projektu doporučuji přímé SFTP bez průběžného šifrování dat na vyhrazeném portu virtio-serial. Připojení a odpojení řídí stávající ověřené SSH.** Hostitel vybere složku a vynutí oprávnění přes stejný `ProjectFs` jako dosud. Během jednoho běhu VM patří datový port jedinému projektu a jedné konkrétní složce. Při změně složky nebo nejasném konci relace se port vyřadí do restartu VM.

**Podmínky nasazení.** Ověřit výhradní přístup k proudu, ukončení při zablokovaném výstupu a přínos proti produkčnímu klientu `russh`. Do té doby ponechat ve vydávané aplikaci SFTP přes SSH. Tuto cestu zachovat i pro případ, kdy není volný vyhrazený port nebo je potřeba chránit data po celou dobu přenosu. Při chybě párování připojení zastavit.

[Projekty R2–R6](../projects.md) a [sandbox R3, R7, R8](../sandbox.md) vyžadují izolaci a řízení přístupu aplikací. Pro tento vnitřní přenos výslovně nevyžadují šifrování. [Současná specifikace](../../spec/runtime.md#spojení-jádra-s-linuxem) předepisuje SFTP v projektovém SSH. Pro změnu by bylo potřeba upravit její body 3–8. Přenosy na [vzdálené servery](../remote.md) jsou samostatná věc.

## Výsledky se soubory

Mediány čtyř kol hlavní série `final`. Sloupce s časy jsou v ms. U percentilů uvádím medián příslušného percentilu ze čtyř kol. [CSV se všemi 32 měřeními obou sérií](local-sftp.csv) obsahuje i časy `stat` a čas CPU pomocného procesu v Linuxu v ticích.

| Přenos SFTP | Čtení MiB/s | Zápis MiB/s | Čtení 4 KiB p50 / p95 | Zápis 4 B s fsync p50 / p95 | Zápis 4 KiB v dávce, průměr | Vytvoření souboru |
|---|---:|---:|---:|---:|---:|---:|
| Projektové OpenSSH (`ssh`) | 5,24 | 4,61 | 7,83 / 21,14 | 24,89 / 54,17 | 2,21 | 44,88 |
| Pomocný proces s TLS (`tls`) | 9,42 | 6,64 | 7,05 / 22,70 | 29,11 / 61,11 | 2,27 | 42,31 |
| Stejný proces bez TLS (`relay`) | 9,29 | 7,83 | 5,08 / 18,84 | 19,61 / 56,94 | 2,60 | 32,93 |
| SSHFS přímo na portu (`direct`) | 18,51 | 9,88 | 3,22 / 11,94 | 11,13 / 30,85 | 2,75 | 22,58 |

- **Přínos vynechání TLS při zachování pomocného procesu.** Medián propustnosti čtení klesl o 1,4 %, zápis stoupl o 18 %. Čekání na náhodné čtení 4 KiB se v mediánu zkrátilo o 28 %. V předběžné sérii `perf` propustnost stoupla o 15 % a 47 %. Ze čtyř kol nelze určit stabilní příspěvek TLS k celkovému času.
- **Přínos přímého předání portu.** Proti variantě `relay` stoupla propustnost čtení o 99 % a zápisu o 26 %. V obou případech se souborová data přenášela bez TLS. Rozdíl zahrnuje roury, kopírování, čekání a plánování pomocného procesu. Podíl jednotlivých příčin není změřený.
- **Výjimka.** U 128 rozptýlených zápisů po 4 KiB s jediným závěrečným `fsync` vyšlo přímé SFTP na operaci o 24 % pomaleji než SSH. Totéž pořadí vyšlo v předběžné sérii. Pro průběžnou práci s databázemi, prostředí Pythonu, `node_modules` a pracovní soubory bych dál používal disk VM. Zdrojové soubory a hotové výsledky mohou zůstat přímo u uživatele.
- **Meze měření.** Referencí je OpenSSH. Aplikace má klienta `russh`. U SSH se navíc účastní `socat`, `cat` a `sshd`. Nelze tvrdit, že celý rozdíl způsobuje šifrování SSH nebo že stejného násobku dosáhne aplikace. Nativní disk ani celé zpracování videa se v tomto testu neměřily.

## Přenos z paměti do paměti

Druhé měření používá stejné koncové programy v Rustu a stejný typ portu. SFTP, SSHFS, disk i pomocné roury mezi SSHFS a procesem v Linuxu jsou vynechány. Po navázání spojení a zahřátí 1 MiB proběhla čtyři kola po 8 MiB v každém směru po 64 KiB, se střídáním pořadí variant. Příjemce ověřil všechny bajty a potvrdil přijetí. [Výsledky všech přenosů](local-stream.csv).

| Směr | Bez TLS, MiB/s | TLS 1.3, MiB/s | CPU procesu ve VM bez TLS / s TLS, ms na 8 MiB |
|---|---:|---:|---:|
| Hostitel → Linux | 89,64 | 35,56 | 89 / 225 |
| Linux → hostitel | 81,55 | 17,74 | 129 / 521 |

Zde byl proud bez TLS **2,52× a 4,60× rychlejší**. Naměřený čas CPU zahrnuje vlákna procesu uvnitř VM. Nezahrnuje CPU hostitele. Použilo se `TLS_AES_256_GCM_SHA384`. Rozdíl zahrnuje práci s [TLS záznamy, šifrování a ověřování integrity](https://www.rfc-editor.org/rfc/rfc8446#section-5), včetně kopírování a změn velikosti přenosů. Cenu samotné šifry pokus neodděluje. Tyto poměry nelze přenést na celý souborový systém ani na hardwarovou virtualizaci.

## Co chrání projekt

**Ověřený postup v laboratoři.** Hostitel poslal po ověřeném řídicím SSH pro každé připojení dvojici náhodných 128bitových značek. Správce v Linuxu otevřel určený port přístupný jen rootovi. Hostitel na něm zkontroloval první značku a vrátil druhou. Správce ji zkontroloval a po SSH potvrdil shodu. Teprve pak hostitel spustil SFTP server nad jím vybranou složkou a správce předal otevřený proud SSHFS pod účtem projektu. Ve variantách s pomocným procesem převzal port tento proces. SSHFS běželo bez `allow_other`.

**Mez ochrany.** Značky zachytí náhodnou záměnu při připojení. Po předání proudu nezajišťují utajení ani průběžnou kontrolu původu či integrity. Pokud by zůstal otevřený další konec proudu, mohl by obsah rušit nebo získat i po úspěšné kontrole. Samotné omezení nového otevření zařízení neodvolá [existující popisovač](https://man7.org/linux/man-pages/man2/open.2.html). Správce v Linuxu nemůže hostiteli zaručit, že jsou všechny staré kopie zavřené. Proto doporučuji vyhradit port jednomu projektu. Při opětovném připojení téhož projektu vyžadovat novou kontrolu a prokázaný konec předchozí relace. I při TLS zůstává root v kompromitovaném Linuxu uvnitř hranice popsané v sandbox/R8.

**Nevyjednatelné podmínky.** Podle [hranice důvěry](../../spec/runtime.md#hranice-důvěry) přicházejí z Linuxu nedůvěryhodná data. Projekt, otevřený kořen a platnost přístupu musí určit hostitel i při úmyslně chybném požadavku. Přiměřeně zjednodušit lze ochranu místního přenosu. [Kontroly cest, odkazů a chráněných souborů](../../spec/features/projects/files.md) musí zůstat plné. U všech čtyř variant selhal pokus přepsat `.mcp.json` i čtení značky jiným uživatelem. Uživatel projektu nemohl přímo otevřít zařízení pro přímé SFTP. Test nepokrývá všechna pravidla přístupu ani kompromitaci správce VM.

## Předání portu a odebrání přístupu

Ve třech nezávislých startech QEMU jsem záměrně zkusil přísnější scénář než doporučené vyhrazení portu. Ověřil jsem přechod A → B na témže portu.

1. Při chybné odpovědi na značku se server nespustil. Pokus připojit B během aktivního A správce odmítl.
2. A zapsal a synchronizoval `old`. Další zápis `mid` test zadržel před doručením celého požadavku serveru. Po nejméně 200 ms čekání dal hostitel pokyn k ukončení. Počkal na uvolnění `ProjectFs` a konec serverového procesu A. To trvalo 7,63 / 3,73 / 7,88 ms. Jde jen o tuto část odpojení.
3. Test zahodil zadržená data, ukončil SSHFS, ověřil odpojení a připojil B s jinými značkami a jiným linuxovým účtem. Původní proces A držel soubor otevřený. Zadržený zápis, další zápis stejným popisovačem po připojení B i obě volání `fsync` selhaly. A nepřečetl značku B. Obsah A zůstal `old` a B zapsal jen do své složky.

**Důležitý rozdíl.** Samostatný test v paměti zadržel naopak odpověď poté, co [SFTP server aplikace](../../src/sftp.rs) provedl zápis. Při zablokování `poll_write` i při zablokování `poll_flush` byl objekt `ProjectFs` stále živý 1 100 ms po signálu ukončení. Uvolnil se po obnovení výstupu. Obal `Ending` sleduje ukončení v `poll_read`. [Metoda end_project](../../src/linux.rs) odebere projekt z mapy, čeká na `project-stop` a pak zahodí spojení složky. Experiment potvrdil prodlevu při uvolnění objektu. Neprokázal další zápis po odebrání, přístup do B ani porušení sekundové lhůty pro zneplatnění tokenu.

**Doporučené doplnění [kritéria 12](../../spec/runtime.md#co-ověřit-prototypem-jako-první).** Rozlišit nedoručený požadavek a provedený zápis s nedoručeným potvrzením. Ve druhém případě připustit již provedenou změnu A. Při nejistém výsledku zápis automaticky neopakovat. Po zániku posledního povolení okamžitě zastavit příjem nových operací na hostiteli, probudit čekající čtení i výstup a vyčkat na dokončení obsluhy včetně rozpracovaných diskových operací. Port držet obsazený až do potvrzeného konce. Při časovém limitu jej vyřadit. Prověřit i současné připojování, pád správce, zbytky v rouře, změnu složky a [odebrání přístupu jednomu ze dvou agentů](../../spec/features/mcp/project-access.md#odebrání-a-vypršení) podle [mcp/R22](../mcp.md). V laboratoři měl každý SFTP server vlastní proces. Vydávaná aplikace potřebuje obdobné potvrzení dokončení uvnitř svého procesu.

## Jak měření zopakovat a podle čeho rozhodnout

- Ubuntu 26.04 x86-64, QEMU 10.2.1 s TCG, 2 virtuální CPU, 512 MiB RAM, bez síťové karty a bez sdílení disků. KVM nebylo dostupné. Minimální initramfs, jádro Ubuntu 7.0.0-48, SSHFS 3.7.3, OpenSSH 10.2p1, `russh-sftp 4.0.0`, `rustls 0.23.48`. Shoda pěti modulů s repozitářem ověřena kontrolními součty jako v [první laboratoři](direct-sftp.md). SFTP na hostiteli pod běžným uživatelem s Landlockem. Testovací klíče byly pouze pro tuto laboratoř. Bez MCP, sledování změn OS a celého řízení oprávnění.
- V každém kole jiné pořadí, každá varianta jednou na každé pozici. Jeden proud SSHFS, `default_permissions`, cache atributů a položek jednu sekundu. Po připojení 16 MiB po 256 KiB s konečným `fsync`, 128 rozptýlených čtení a 128 zápisů po 4 KiB, 64 malých souborů a jejich `stat`. Vyprázdnila se jen cache VM. V řídkém souboru 24 zápisů po 4 B s jednotlivým `fsync` nad 4 GiB a kontrola pozice 5 GiB + 37. Tím se ověřily velké offsety. Souvislý vícegigabajtový přenos by vyžadoval vlastní měření.
- Obě série prošly kontrolou konečného obsahu všech 16 MiB, malých souborů, délky a dotčených míst řídkých souborů na hostiteli. V předběžné sérii `perf` běželo ke konci také sestavení testu a po dokončení měření vypršel limit při vypínání VM. Po opravě ukončení spouštěče byla celá série zopakována jako `final`. Výsledky se neslučují.
- **Návrh měřítka pro další rozhodnutí.** Na stejném stroji a obrazu dodávaného Debianu porovnat s vydávaným klientem `russh`. Střídat pořadí, měřit dobu připojení, přenos 1 GiB oběma směry, p50 a p95 náhodného čtení a synchronního zápisu, čas `git add` a `git status` nad 5 000 soubory a odezvu krátkého příkazu při dlouhém přenosu. U videa změřit i čas celého převodu. Výsledky vést odděleně pro TCG, akcelerované Windows, Ubuntu s KVM a [macOS](../../spec/macos.md). Z těchto dat zatím nelze odvodit závazný limit pro všechny platformy.
- **Kapacita a provoz.** Ze 30 projektových portů vystačí při dvou na projekt nejvýš 15 dvojic. Vyhrazené nevyužité porty mohou kapacitu dál snížit. Omezit počet datových portů, držet rezervu pro SSH a při nedostatku použít běžné SFTP přes SSH. Po chybě párování zastavit daný pokus. Před nasazením prověřit dlouhé čekání přímo na portu, které u `sshd` popisuje specifikace. Bez opakovatelného přínosu pro práci v projektu bych druhý port nezaváděl.
