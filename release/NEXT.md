# Rozpracovaná verze (vydaná: 0.3.4)
Brána: otevřená

## B-34 Nahlásit problém na Linuxu neuvádí antivirus
Očekávání: Na Linuxu text pro AI z Diagnostiky už nemá prázdný název antiviru, uvádí „unknown“ (podle spec diagnostics.md §21, výjimka pro Linux ve spec není). Ve Windows se antivirus uvádí dál. U-163 je v ux/findings.md přetestovaný jako opravený.
Požadavky: –
Podklady: req ✓ (R10, beze změny), spec ✓ (diagnostics.md §21, beze změny), changelog ✓ (user_changelog-b53a2f7c), scénář –, implementace ✓ (necommitnuto, test empty_antivirus_report_is_unknown)

## Mimo issues
- U-168 oprava: Windows binárka z CI padala po startu (mingw-w64 11) → Windows joby release.yml na ubuntu-26.04; changelog ✓ (user_changelog-852618d6), ověří jen rc z GitHubu.

## Kandidáti
- 0.3.5-rc.5 · lokální · U-172, U-174 opraveny; U-173 nereprodukován (retest odinstalace s připojeným Claude Desktopem, kritérium s vedoucím); U-174 drobné zařazeno místo odložení (malá oprava, šetří kandidáta)
- Test vydané 0.3.4 z webu boxmybot.com (rozhodnutí člověka: zveřejněno před testem, chyba → 0.3.5): instalace-a-start S1, S8, aktualizace S1 (z 0.1.1), odinstalace S1 na Linuxu a Windows.

- 0.3.5-rc.1 · GitHub Release selhal (verze ve školicích docs); rc.2 selhal (hdiutil, copyleft.tsv); rc.3 · GitHub build OK, assety staženy, sha OK · test instalace: nález U-169 (blokující, Linux aktualizace)
- (původně rc.1:) · U-168 (Windows build v CI na ubuntu-26.04), B-34, verze 0.3.5 · další: kandidát z GitHubu v0.3.5-rc.1 → Windows instalace/aktualizace z 0.3.4/odinstalace + U-168; Linux 0.3.4 prošel, Linux z rc ověřit instalaci

- 0.3.5-rc.4 · lokální · U-169 (install.sh --quit --confirm, app_updating), U-170 (windows.nsi ukončení novou binárkou) · changelog: oprava „Aktualizace přes běžící appku projde“ · další: GitHub v0.3.5-rc.4 → test instalací Win+Linux

## Pokrytí
| scénář | výsledek | kandidát | poznámka |
|---|---|---|---|
| instalace-a-start/S1 | Linux: prošlo; Windows: prošlo | rc.4 | Win 79 s, bez správce; okno až ~1 min po instalátoru |
| instalace-a-start/S8 | Linux: prošlo (0.3.4); Windows: U-174 opraveno (lokální rc.5, cs; Linux en) | lokální rc.5 | na GitHub rc.5 jen zběžně |
| aktualizace/S1 | Linux: prošlo (U-169); Windows: prošlo (U-170) | rc.4 | 0.3.4 Win padá (U-168) → data ze starší verze neověřeno |
| odinstalace/S1 | Windows: nález U-172, U-173 (vážné) | rc.4 | jen Windows; na Linuxu prošla odinstalace/S3 kroky 1–2 |
| instalace-a-start/S5 | Linux: prošlo rc.4 (4 klienti: Claude Desktop, ChatGPT/Codex, Codex CLI, Claude Code CLI); Windows: prošlo rc.4 (4 klienti) | rc.4 | install.sh z lokálních kopií (release rc.4 na GitHubu 404 – koncept) |
