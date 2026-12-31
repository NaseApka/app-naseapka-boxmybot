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
