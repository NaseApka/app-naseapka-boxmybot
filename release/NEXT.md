# Rozpracovaná verze (vydaná: 0.3.4)
Brána: otevřená

## Mimo backlog

## Kandidáti
- Test vydané 0.3.4 z webu boxmybot.com (rozhodnutí člověka: zveřejněno před testem, chyba → 0.3.5): instalace-a-start S1, S8, aktualizace S1 (z 0.1.1), odinstalace S1 na Linuxu a Windows.

## Pokrytí
| scénář | výsledek | kandidát | poznámka |
|---|---|---|---|
| instalace-a-start/S1 | neprojito | – | vydaná 0.3.4, Linux a Windows; blokováno: virtuály testera nejdou spustit (chybí soubory pod /mnt/data na hostiteli, požadavek 1d6ce9f9c975) |
| instalace-a-start/S8 | neprojito | 0.3.4 | velikost prošla (Linux tar.xz 189 MB, Windows setup.exe 231 MB, zip 231 MB); instalace a kontrola z S8 zbývá |
| aktualizace/S1 | neprojito | – | vydaná 0.3.4, aktualizace z 0.1.1; blokováno: virtuály testera nejdou spustit (chybí soubory pod /mnt/data na hostiteli, požadavek 1d6ce9f9c975) |
| odinstalace/S1 | neprojito | – | vydaná 0.3.4; blokováno: virtuály testera nejdou spustit (chybí soubory pod /mnt/data na hostiteli, požadavek 1d6ce9f9c975) |
