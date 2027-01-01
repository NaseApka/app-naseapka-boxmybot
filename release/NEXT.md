# Rozpracovaná verze (vydaná: 0.3.4)
Brána: otevřená

## B-34 Nahlásit problém na Linuxu neuvádí antivirus
Očekávání: Na Linuxu text pro AI z Diagnostiky už nemá prázdný název antiviru, uvádí „unknown“ (podle spec diagnostics.md §21, výjimka pro Linux ve spec není). Ve Windows se antivirus uvádí dál. U-163 je v ux/findings.md přetestovaný jako opravený.
Požadavky: –
Podklady: req ✓ (R10, beze změny), spec ✓ (diagnostics.md §21, beze změny), changelog ✓ (user_changelog-b53a2f7c), scénář –, implementace ✓ (necommitnuto, test empty_antivirus_report_is_unknown)

## Mimo issues
- U-168 oprava: Windows binárka z CI padala po startu (mingw-w64 11) → Windows joby release.yml na ubuntu-26.04; changelog ✓ (user_changelog-852618d6), ověří jen rc z GitHubu.

## Kandidáti
- Test vydané 0.3.4 z webu boxmybot.com (rozhodnutí člověka: zveřejněno před testem, chyba → 0.3.5): instalace-a-start S1, S8, aktualizace S1 (z 0.1.1), odinstalace S1 na Linuxu a Windows.

- 0.3.5-rc.1 · lokální, pak GitHub (tag v0.3.5-rc.1 pushnut 17:11, čeká CI) · U-168 (Windows build v CI na ubuntu-26.04), B-34, verze 0.3.5 · další: kandidát z GitHubu v0.3.5-rc.1 → Windows instalace/aktualizace z 0.3.4/odinstalace + U-168; Linux 0.3.4 prošel, Linux z rc ověřit instalaci

## Pokrytí
| scénář | výsledek | kandidát | poznámka |
|---|---|---|---|
| instalace-a-start/S1 | Linux: prošlo; Windows: neprojito | 0.3.4 | Linux install.sh 19 s; Windows až rc z GitHubu 0.3.5 (U-168) |
| instalace-a-start/S8 | Linux: prošlo; Windows: neprojito | 0.3.4 | Linux tar.xz 189 MB, kontrola 9/9 OK; Windows až 0.3.5 |
| aktualizace/S1 | Linux: prošlo (s výhradou); Windows: nález U-168 | 0.3.4 | dotaz na běžící příkaz ověřit při 0.3.4→0.3.5 |
| odinstalace/S1 | Windows: nález U-168 | 0.3.4 | jen Windows; na Linuxu prošla odinstalace/S3 kroky 1–2 |
