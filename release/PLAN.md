# Plán (vedoucí vývoje)

## Cíl
Pokyn Jarka 1. 1. 2027 ~16:20: dotestovat instalace 0.3.4; při nálezech opravit (0.3.5, lokální kandidát sign:false); po dokončení STOP – dál nic, zbytek (push/podpis) dělá Jarek.
Doplněno: cílem je ostrý release patch verze 0.3.5 (o jednu vyšší), aby byl funkční balíček. Po lokálním RC: GitHub RC + instalace, pak vydání – push/tag podepisuje Jarek.
Vydaná 0.3.4. Dokončit test vydané 0.3.4; chyba → 0.3.5. Další verze 0.3.5 (zatím B-34). Nový cíl od Jarka zatím nezadán.

## Stav (1. 1. 2027) – Jarek AFK, zadal: dodělat testy 0.3.4 na virtuálech, Linux i Windows paralelně. Tester puštěn.
- Jarek obnovil práci: tester puštěn na 4 scénáře 0.3.4 (Win, pak Linux). Ostatní zatím nepouštět.
- Podrobnosti přerušení: release/TODO.md.

## Po obnovení pustit
1. rust-ux-tester: test vydané 0.3.4 – aktualizace S1 (z 0.1.1, ve windows11 už nainstalována), odinstalace S1, instalace-a-start S1 a S8 na Windows i Linuxu. Ve frontě má builds-81e3989d (posoudit, zda relevantní). Lokální dist/rc/v0.3.4 je useknutá – nepoužívat.
2. app-specification-editor: ve frontě req-f76868a7 – pustit (release_queue).
3. rust-desktop-implementer: čeká na spec (U-143–U-146 UI); B-34 hotová v pracovním stromu, commit až s kandidátem 0.3.5.
4. app-requirements-editor: draft „rozpracováno“ (Jarek) – nic nezadávat.
5. app-content-editor: nic; čeká kontrola překladů člověkem.

## Visící
- Požadavek na architekturu 43ca73490285 (github_fetch_release vyprší u velkého konceptu).
- Připomenout Jarkovi smazání testovacího tokenu GitHubu (boxmybot-ux-test).

## Pokyn Jarka (1. 1. 2027)
- Nález v testu 0.3.4 → opravná 0.3.5 (B-34 + opravy nálezů), připravit lokální commit kandidáta (sign: false). Push/tag/GitHub RC až s Jarkem (podpis).

## Stop od Jarka (1. 1. 2027 ~16:12)
- Nic nezadávat ani nepouštět, dokud Jarek neobnoví.
- Tester test 0.3.4 nezačal (zadání v ux/TODO.md); moje zprávy mu nedocházejí (soubor zprávy u něj chybí, požadavek architektury cd2972685f81). Po obnovení: Jarek vloží START testerovi přímo do terminálu.
- req-f76868a7 = jen TODO.md editora požadavků, žádná změna požadavků; po obnovení pustit spec editorovi, otázka Jarkovi zrušena.
- Hlášení po Stopu: všichni bez rozdělané práce. Tester: test nezačat, zadání v ux/TODO.md (jeho požadavek 2149cbe85eed). Obsah: náhled md-preview běží, čeká kontrola překladů. Spec, implementátor, req: nic.

## Nález 16:2x – U-168 (blokující)
- Vydaná 0.3.4 Windows z GitHub Release padá po startu (0xc0000005); lokální dist běží. Implementátor má nález, opravuje → 0.3.5. Linux test běží souběžně.

## Stop od Jarka (1. 1. 2027 po 16:28)
- Nic nezadávat/nepouštět/neschvalovat do obnovení. Rozdělané: implementátor U-168 + B-34 → 0.3.5; tester Win (U-168 nalezen, čistá instalace neověřena) + Linux souběžně. Hlášení členů doplnit.
- Hlášení: spec, obsah, req – nic rozdělaného (TODO beze změny). Čeká: implementátor, tester.
- Implementátor: U-168 nepotvrzeno, podezření profil release (thin LTO, strip, stable bez pinu) vs. lokální fast; zbývá lokální release build Win + zúžení; doc/TODO.md. Po obnovení mu říct: B-34 rozhodnuto – ponechat „unknown“ dle spec, nic neměnit.
- Tester: Win aktualizace/S1 a odinstalace/S1 = U-168; Win instalace-a-start S1,S8 neprojito; celý Linux neprojito. VM uvolněné. Po obnovení: Linux hned (nezávisí na U-168), Win až po opravě.
- windows11 nechat ve stavu po pádu U-168 (dumpy pro implementátora) – sdělit testerovi po obnovení.

## Obnoveno Jarkem (1. 1. 2027 ~16:45)
- Implementátor: U-168 → 0.3.5 (+B-34 bez změny, „unknown“). Čekám hlášení s buildy.
- Tester: Linux 0.3.4 (aktualizace S1, odinstalace S1, instalace-a-start S1,S8). Windows až s buildem 0.3.5; windows11 neresetovat.
- Spec: fronta puštěna. Staré zprávy spec editora vyřídit (navrhl zamítnout 1bc93b56b2ce, 69496fab226e, 3bd322a2f509, 6715f99b2371, 421423379b0c; odeslat 2354642bcc93, 8393c2ad2d85, 4df2a76ccfa0) – ověřit v group_status.
- Editor požadavků: draft zařazeno ve worktree – posoudit diff, převzít jako další dávku po 0.3.5.
- Pak: lokální RC 0.3.5 → test Win (zasažené scénáře) → GitHub RC (Jarek podpis) → instalace → vydání.

## 17:1x U-168 opraveno implementátorem (stage hotov)
- Oprava jen v CI (release.yml: windows joby na ubuntu-26.04, mingw ≥13), version 0.3.5, CHANGELOG. Lokální dist nikdy nepadal → U-168 ověří jen rc z GitHubu.
- Postup: dokončit Linux 0.3.4 u testera → dotaz před RC → lokální RC 0.3.5-rc.1 (sign:false) → GitHub RC v0.3.5-rc.1 (Jarek podpis) → tester: Win i Linux instalace/aktualizace (0.3.4→0.3.5, ověří i dotaz na běžící příkaz)/odinstalace z dist/rc.
- Smoke test v CI: request_upstream šabloně c4ff0bfa78c1 (implementátor).
- 17:11 v0.3.5-rc.1 pushnut; čekám ci.finished → github_fetch_release do dist/rc/v0.3.5-rc.1/ → tester.

## Stop od Jarka (1. 1. 2027 po 17:11)
- Nic nezadávat/nepouštět/neschvalovat do obnovení.
- Stav: v0.3.5-rc.1 pushnut (2f871f9), CI běží/doběhne samo. Po obnovení: ověřit CI (github_runs), github_fetch_release v0.3.5-rc.1 → dist/rc/v0.3.5-rc.1/, tester: Windows instalace-a-start S1,S8, aktualizace S1 (z 0.3.4, dotaz na běžící příkaz), odinstalace S1 + U-168; Linux instalace z rc. Testerovi znovu zamítnout builds-7d109c62 (lokální dist).
- Nikdo neměl rozdělanou práci (implementátor hotov, tester čekal na rc). Hlášení členů doplnit.
- Hlášení po Stopu: všech 5 bez rozdělané práce. Tester: zbývá Win test rc.1 z GitHubu (ux/TODO.md), Linux zběžně; builds-7d109c62 nepouštět (zamítnout). Implementátor: čeká upstream c4ff0bfa78c1.

## Po restartu a aktualizaci (1. 1. 2027 17:4x)
- Stop trvá, dokud Jarek výslovně neobnoví.
- GitHub: Release v0.3.5-rc.1 (run 53163961047) stále in_progress od 16:11Z (podezřelé, možná visí). CI main (53163960819) selhal: tests/training_docs.rs version_is_the_version_of_the_app („cs: 0.3.5“) – verze ve školicích dokumentech neodpovídá 0.3.5 → po obnovení oprava (vlastník podkladů ověřit: obsah vs. implementátor), nový kandidát rc.2.
- Ve frontách generace architecture-5fcd6a01 a app_template-2ce585a0 u všech – po obnovení posoudit a pustit.
- Nová šablona (migrace v64–v68): v65/v66 rychlejší release.yml po částech, v67 ubuntu-26.04 (= naše oprava U-168 v šabloně), v68 windows-smoke (splňuje c4ff0bfa78c1), v64 profile.dev.package. Po obnovení: implementátorovi pustit architecture-5fcd6a01 + app_template-2ce585a0, migrace v64–v68 + oprava training_docs verze do 0.3.5 → rc.2. Ostatním členům generace pustit (jen procesní změny: backlog→ISSUES, pokyn jen od vedoucího).
- Zprávy po startu: spec (čeká na zadání, viz seznam zpráv), tester (čeká na Win test 0.3.5), obsah (čeká; kontrola překladů člověkem) – vyřízeno, nic nového.

## Obnoveno Jarkem (1. 1. 2027 ~17:5x) – cíl: patch 0.3.5 se změnami šablony a novým buildem
- Implementátor: migrace v64–v68 + oprava training_docs verze → make check, make dev/windows-dev. Čekám hlášení.
- Tester: builds-7d109c62 zamítnut; čeká na rc.2 z GitHubu.
- Další: stage implementátora → dotaz před RC → lokální RC 0.3.5-rc.2 → GitHub RC v0.3.5-rc.2 (Jarek podpis) → tester instalace Win+Linux → vydání (Jarek).
- Ostatním členům architecture/app_template generace zatím nepuštěny (jen proces) – pustit v klidu po rc.2.
- Změna pořadí (Jarek): nejdřív req → spec → impl. Implementátor přerušen (migrace nezačínat). Draft editora požadavků převzat: obsahuje jen smazání req/TODO.md (stage jen Jarek). Spec editorovi puštěna fronta (req-f76868a7 + arch + šablona) – posoudit dopad do spec/. Po jeho Stage pustit implementátora se stejným zadáním (migrace v64–v68 + training_docs).
- Spec: beze změny (bez Stage). Implementátor puštěn s plným zadáním. Spec editor pošle otevřené body → ISSUES.md, smaže spec/TODO.md.
- Spec body zapsány jako B-39 (k protřídění po 0.3.5).
- Pravidlo (Jarek, platí hned): generace zvenku pouštět zleva doprava – req (kontext) → spec + obsah → implementátor až po Stage spec → tester až po Stage impl. Tento běh: implementátor ji dostal předčasně (než se pravidlo zavedlo, spec beze změny); req + obsah puštěno 17:4x; spec stagován.
- Obsah + req: beze změny, generace potvrzeny. Obsah body → B-40 (bod 3 po vydání 0.3.5). Stage obsahu (smazaný assets/TODO.md) až po implementaci.
- 17:5x Implementátor hotov + stage: v64 (profile.dev.package, testy 24 s), v65/v66 beze změny, v67 ubuntu-26.04, v68 windows-smoke, doc README/installation 0.3.4→0.3.5 (8 jazyků), zbus kvůli RUSTSEC-2026-0752. make check 717 ok. Buildy dist/boxmybot-0.3.5-x86_64-{linux,windows}. CHANGELOG beze změny.
- Dotaz před RC rc.2 položen: implementátor, obsah (+stage_draft assets/TODO.md), spec. Pak request_commit lokální rc.2 → GitHub rc.2 (Jarek) → tester instalace. Testerovi pustit arch/šablonu po stage impl (jen kontext).
- Dotaz před RC: všichni nic. Obsah draft převzat. RC odmítnut kvůli frontám: impl assets-c8ab7d82 puštěno (potvrdit), tester builds-b07b2f2c zamítnut. Po konci tahu implementátora → request_commit rc.2 sign:false.
- 17:55 request_commit lokální rc.2 (1747f0ce0e67) zadán; čekám commit.*. Pak GitHub rc.2 s tagem v0.3.5-rc.2, push (Jarek podpis).
- make check po locku prošel (717). Čekám commit.* rc.2.

## Stop od Jarka (1. 1. 2027 ~18:00)
- Nic nezadávat/nepouštět/neschvalovat do obnovení.
- Stav: dávka 0.3.5 hotová (impl + make check 717 ok, spec/obsah/req beze změny). Lokální RC rc.2 zadán (request_commit 1747f0ce0e67, sign:false) – výsledek commit.* zatím nepřišel; po obnovení ověřit, zda commit vznikl, jinak zadat znovu.
- Po obnovení: GitHub RC (tag v0.3.5-rc.2, push, Jarek podpis) → ci.finished → github_fetch_release → tester: Win instalace-a-start S1,S8, aktualizace S1 (z 0.3.4, dotaz na běžící příkaz), odinstalace S1 + U-168; Linux instalace z rc. Ověřit nové úlohy windows-smoke a ubuntu-26.04. Zrušit/ignorovat visící Release běh rc.1 (53163961047).
- Hlášení členů doplnit.
- Hlášení po Stopu: všech 5 bez rozdělané práce, nic k úklidu. Tester: Win test 0.3.5 čeká na rc z GitHubu (ux/TODO.md) + úklid testovacích repo. Implementátor: jen ověření windows-smoke/ubuntu-26.04 v rc.2.

## Restart session (1. 1. 2027 po 18:16)
- Stop od ~18:00 trvá, obnovení od Jarka nepřišlo → nic nezadávám. Výsledek commit.* pro rc.2 (1747f0ce0e67) zatím neznám; ověřit po obnovení.
- 18:2x Jarek: Stop zrušen, pokračuje se. Zadán request_commit GitHub RC v0.3.5-rc.2 (push, podpis Jarek). Pak ci.finished → github_fetch_release → tester instalace Win+Linux.
- 18:21 v0.3.5-rc.2 pushnut (commit.done). Čekám ci.finished.
- 18:52 Release v0.3.5-rc.2 selhal (run 53172500031): macOS hdiutil "Resource busy" + release-files chybí dist/prebuilt/vm-x86_64/copyleft.tsv. CI main OK. Implementátor opravuje build → lokální commit → GitHub rc.3 (Jarek podpis).
- 19:0x Implementátor opravil release.yml (download-artifact po jménech) + Makefile retry hdiutil; make check OK; request_upstream šabloně. Zadán lokální rc.3 (1a2ea6633213, sign:false). Jarek away → GitHub v0.3.5-rc.3 až po jeho návratu (podpis).
- 18:56 lokální rc.3 commitnut. Čeká: Jarek → GitHub v0.3.5-rc.3 (push, podpis).
- 18:58 zadán GitHub v0.3.5-rc.3 (9a1f382c362f, push, podpis Jarek).
