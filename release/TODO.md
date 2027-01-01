# TODO – po vydání 0.3.4 (přerušeno 31. 12. večer)

## Hotové
- 0.3.4 vydána a zveřejněna člověkem (obsah plánované 0.3.0; 0.3.0–0.3.3 nevyšly kvůli buildu), Web prošel. Záznam v release/v0.3.4.md.
- Zprávy rozeslány (čekaly na schválení): editor požadavků (vydání skončilo, brána otevřená), editor backlogu (B-35 vyšla v 0.3.4), tester (test vydané 0.3.4).
- instalace-a-start S8 velikost prošla (Linux 189 MB, Windows setup.exe i zip 231 MB).

## Rozpracované
- Test vydané 0.3.4 z webu/GitHubu: instalace-a-start S1, S8 (instalace a kontrola), aktualizace S1 (z 0.1.1), odinstalace S1 na Linuxu a Windows. Blokováno: virtuály testera nejdou spustit (chybí soubory pod /mnt/data na hostiteli, požadavky testera 1d6ce9f9c975 a 5eaa9061b80e) – opravit musí člověk.
- Visící požadavek na architekturu 43ca73490285 (github_fetch_release vyprší u konceptu s ~2,1 GB zdrojových tarů).
- Doručené generace jsou všechny potvrzené (poslední backlog-1268d291, spec-6cf7158e, ux-87bb136d).

## Další krok
- Až člověk opraví virtuály: zkontrolovat group_status, nechat testera dokončit 4 scénáře, výsledky zapsat do NEXT.md §Pokrytí. Nález → člověku, oprava v 0.3.5.
- Připomenout člověku smazání testovacího tokenu GitHubu (SampleNaseApka, boxmybot-ux-test), pokud to ještě neudělal.

## Doplněno 1. 1. 2027 (zastaveno)
- B-34 (U-163) zařazena do NEXT.md; oprava u implementátora hotová v pracovním stromu, necommitnuto – commitnout až s kandidátem 0.3.5 po doběhnutí dávky.
- Implementátor čeká na spec editora (U-143–U-146 UI); otevřené U-116, U-117.
- req-f76868a7 už není ve frontě spec editora – po restartu ověřit, že ji zpracoval.
- Po restartu pustit: testera (až budou virtuály), spec editora dle stavu.
- Editor obsahu: zastaven čistě; čeká kontrola překladů de/fr/es/pl/it/pt rodilým mluvčím (člověk) a po příštím vydání kontrola webu (on).
- Editor požadavků: zastaven čistě, nic otevřeného.
- Tester (zpráva afd43b2dbf05): windows11 po resetu jde, testuje 0.3.4 z assetů stažených přímo z GitHub Release. Lokální dist/rc/v0.3.4 je useknutá (tar.xz 136/188,7 MB, setup.exe 137,8/230,6 MB, zip 140,6/230,8 MB) – důsledek vypršení github_fetch_release (požadavek 43ca73490285); nepoužívat, po opravě stáhnout znovu.
- Pozor: zpráva testera přišla po Stopu a píše „pokračuji“ – po restartu ověřit jeho stav a výsledky zapsat do NEXT.md §Pokrytí.
- Tester přerušen člověkem 1. 1. 15:37 (zpráva 5346fb681b82): ve windows11 nainstalována 0.1.1, nabízí aktualizaci na 0.3.4. Neprojito: aktualizace S1, odinstalace S1, instalace-a-start S1 a S8 (Windows i Linux). windows11 má nově 4 GB RAM místo 6 GB. Stav v ux/TODO.md. Po restartu pustit testera na tyto 4 scénáře.
