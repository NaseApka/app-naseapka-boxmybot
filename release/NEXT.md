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

- 0.3.5-rc.1 · GitHub Release selhal (verze ve školicích docs); rc.2 selhal (hdiutil, copyleft.tsv); rc.3 · GitHub build OK, assety staženy, sha OK · test instalace: nález U-169 (blokující, Linux aktualizace)
- (původně rc.1:) · U-168 (Windows build v CI na ubuntu-26.04), B-34, verze 0.3.5 · další: kandidát z GitHubu v0.3.5-rc.1 → Windows instalace/aktualizace z 0.3.4/odinstalace + U-168; Linux 0.3.4 prošel, Linux z rc ověřit instalaci

- 0.3.5-rc.4 · lokální · U-169 (install.sh --quit --confirm, app_updating), U-170 (windows.nsi ukončení novou binárkou) · changelog: oprava „Aktualizace přes běžící appku projde“ · další: GitHub v0.3.5-rc.4 → test instalací Win+Linux

## Pokrytí
| scénář | výsledek | kandidát | poznámka |
|---|---|---|---|
| instalace-a-start/S1 | Linux: prošlo; Windows: prošlo (U-168 opraveno) | rc.3 | Linux install.sh 19 s; Windows až rc z GitHubu 0.3.5 (U-168) |
| instalace-a-start/S8 | Linux: prošlo (0.3.4); Windows: prošlo s výhradou (krok Webový server přeskočen, bez Prohlížeče) | rc.3 | Linux tar.xz 189 MB, kontrola 9/9 OK; Windows až 0.3.5 |
| aktualizace/S1 | Linux: nález U-169 (rc.3, blokující); Windows: nález U-170 (blokující, instalátor app-running po pádu 0.3.4) | rc.3 | dotaz na běžící příkaz ověřit při 0.3.4→0.3.5 |
| odinstalace/S1 | Windows: prošlo | rc.3 | jen Windows; na Linuxu prošla odinstalace/S3 kroky 1–2 |
