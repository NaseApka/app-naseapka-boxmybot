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
- 18:59 v0.3.5-rc.3 pushnut (e139c18). Čekám ci.finished.
- app_template-9d82efd7: v70 = naše oprava rc.3 (už v repu), v69 = Linux balíček na ubuntu-26.04, linux_min_os ≥ ubuntu 26.04 (uživatelé 24.04 nedostanou aktualizaci; changelog). Puštěno editoru požadavků jako kontext. Návrh: v69 až po vydání 0.3.5 (nerestartovat kandidáta) – rozhodnutí Jarek. Spec/obsah/impl zatím nepuštěno.
- B-41 (v69, Linux ≥ 26.04) zapsáno; znění R1/R11 od editora požadavků čeká na Jarka, po 0.3.5.
- 19:0x Jarek schválil znění R1/R11 (B-41); editor požadavků zapisuje, Stage Jarek. Spec/impl až po vydání 0.3.5.
- B-41 req zapsány (platform R1, R11), čeká Stage Jarkem.
- 19:24 Release v0.3.5-rc.3 prošel (run 53177017922), koncept existuje. github_fetch_release vypršel → tester stahuje přímo z konceptu. Tester zadán: Win aktualizace S1 (z 0.3.4), instalace S1,S8, odinstalace S1, U-168; Linux instalace S1, aktualizace S1.
- 19:3x Tester blokován: koncept nevidí (bez tokenu), dist/rc useknuté (fetch vypršel 2×). Čeká rozhodnutí Jarka: token pro testera vs. zveřejnit pre-release.

## Stop od Jarka (1. 1. 2027 ~19:3x)
- Nic nezadávat/nepouštět/neschvalovat, dokud Jarek VÝSLOVNĚ neobnoví (po obnovení hned zapsat „Obnoveno“ sem!).
- Stav: v0.3.5-rc.3 koncept na GitHubu, build OK (run 53177017922). Tester blokován – nemá assety (koncept neveřejný, dist/rc useknuté). Otevřená otázka Jarkovi: token jen pro čtení (doporučeno) vs. zveřejnit pre-release.
- Po obnovení: tester instalace Win (aktualizace S1 z 0.3.4, instalace S1,S8, odinstalace S1, U-168) + Linux (instalace S1, aktualizace S1) → připraveno vydat 0.3.5 → vydání (Jarek podpis).
- B-41 req zapsány, čeká Stage Jarkem; spec/impl po 0.3.5.
- Hlášení členů doplnit.
- Hlášení po Stopu (19:3x): všech 5 bez rozdělané práce. Req: B-41 čeká Stage Jarkem. Impl: hotovo (jeho zmínka o commitu rc.3 je zastaralá – rc.3 už pushnut a prošel); upstream 7bbfe5f513d8 splněn šablonou v70 → po obnovení mu říct, ať ho uzavře. Spec: nic. Obsah: nic, běží md-preview. Tester: test rc.3 nezačal (ux/TODO.md), čeká úplné assety.

## Stav po restartu (2027-01-01)
- rust-ux-tester: test instalace 0.3.5-rc.3 nezačatý, blokovaný. Artefakty v builds/rc/v0.3.5-rc.3 jsou useknuté (velikosti a sha nesedí s release.json) a koncept není veřejný. Až se pokračuje, je potřeba znovu stáhnout artefakty (github_fetch_release v0.3.5-rc.3) a pak zadat Win (aktualizace S1 z 0.3.4, instalace S1+S8, odinstalace S1 „Smazat i data“, ověření U-168) a Linux (instalace S1, aktualizace S1 z 0.3.4).
- app-requirements-editor: draft.kept, čeká se na odpověď (ask 488f9392).
- Obnoveno (Jarek přes app-dev-lead). Cíl v GOAL.md: 0.3.5 k vydání. Běží github_fetch_release v0.3.5-rc.3 (task kfb7abq07); po dokončení ověřit velikosti a sha proti release.json, pak zadat test testerovi.
- fetch rc.3 hotov (11 souborů v dist/rc/v0.3.5-rc.3). Sha nevidím (bez mountu dist) → ověřuje tester jako krok 0. Tester zadán: Win aktualizace S1, instalace S1,S8, odinstalace S1, U-168; Linux instalace S1, aktualizace S1.
- 20:2x Linux: sha OK, instalace S1 prošla, aktualizace S1 nález U-169 (blokující: install.sh zabije běžící appku, --quit vrací 10, exit 1). Windows běží. Hlášeno vedoucímu. Po Windows: oprava U-169 u implementátora → lokální rc.4 → GitHub rc.4 (Jarek).
- 20:3x Klid: tester idle bez hlášení z Windows → ask a532afcf. Fronty builds-* u testera a app_template-9d82efd7 (spec/obsah/impl) nechávám až po 0.3.5 (B-41/v69).
- 20:4x Windows: U-168 opraveno, instalace S1 prošla, S8 prošla s výhradou, aktualizace S1 z 0.3.4 nález U-170 (blokující, uživatelé 0.3.4 na Win nemají cestu na opravu). Rozpracováno: přeinstalace rc.3 s běžícím příkazem, odinstalace S1.
- 20:5x Test rc.3 hotov: U-169, U-170 blokující; U-171 drobné (název malými, na stránce neúspěšné instalace jen Storno) → návrh odložit, rozhodne Jarek přes vedoucího. Odinstalace Win prošla, přeinstalace rc.3 s běžícím příkazem prošla. Implementátor zadán U-169+U-170 → lokální rc.4 → GitHub rc.4 (Jarek) → retest: aktualizace S1 Win (z 0.3.4)+Linux, instalace S1 obě.
- U-171 odloženo Jarkem → B-42.
- 20:5x Na pokyn vedoucího: spec editorovi puštěno req-f76868a7 + app_template-9d82efd7, obsahu app_template-9d82efd7 (jen kontext, v69 nezapisovat). Implementátorovi app_template-9d82efd7 drž až po vydání 0.3.5 (v69 nesmí do kandidáta; v70 už v repu).
- Cíl změněn (GOAL.md): 0.3.5 ověřená na Win+Linux přes GitHub rc.4 (U-169, U-170), kompletní test instalací bez blokujícího → STOP a ohlásit (Jarek pak pronajme Mac). Vydání zatím ne.
- AI propojení: na VM žádný klient. rc.4 test doplnit o S5 (návod+soubory) + MCP propojení a jeden příkaz přes testerův skript (boxmybot-connect). Skutečné Claude/Codex: testovací účet (ne Jarkův) + snapshot VM – rozhodnutí Jarka přes vedoucího.
- 20:56 Jarek stageoval req B-41 (draft.queued). Brána obsazena dávkou 0.3.5 → take_draft až po dokončení cíle rc.4 (pak spec editor B-41, impl až po vydání 0.3.5, v69 nesmí do 0.3.5).
- Jarek: ano, klienti AI. Tester zadán: windows11 Claude Desktop + Codex, ubuntu Codex/Claude Code CLI; přihlášení Jarek → pak snapshot. rc.4 má přednost. Stihne-li, skutečné S5 do testu rc.4.
- ubuntu: Claude Code CLI + Codex CLI nainstalované, pokyny k přihlášení poslány vedoucímu pro Jarka; po přihlášení tester snapshot. Windows čeká (VM drží implementátor).
- 21:0x Generace architecture-c72e0bae (serialPoll jen web; role manažer/vedoucí) + app_template-02ec8d2d (GOAL.md artefakt): appky se věcně netýká. Puštěno req editorovi (kontext). Dál: spec + obsah, impl až po rc.4 testu (nerušit opravu), tester po impl.
- 21:2x Implementátor: U-169 (install.sh --quit --confirm, kódy 0/10 ok, 11 zrušit; core-updating pro agenty) + U-170 (windows.nsi: ukončení novou binárkou z .new i před Opakovat) hotové, make check ok, CHANGELOG oprava. Stage impl. Vedlejší nález: po 0.3.4→rc.3 na Win 'Data appky jsou ze starší verze' → zařadit do testu rc.4. U-170 přesně v testerově postupu (Opakovat po zabití jádra). Dotaz před RC: impl, tester. Pak lokální rc.4 → GitHub v0.3.5-rc.4 (Jarek).
- Implementátor: do rc.4 nic, windows11 uvolněn. Changelog potvrzen. Čeká odpověď testera (04cb8652).
- RC rc.4 odmítnut hubem: impl fronta (zamítl jsem app_template-9d82efd7/02ec8d2d a architecture-c72e0bae u impl – přijdou znovu po 0.3.5) + tester pracuje (AI klienti). Tester: do rc.4 nic. Po konci tahu testera → request_commit lokální rc.4.
- 21:2x ubuntu AI desktopy hotové (Claude Desktop beta – z docku možná nutno --ozone-platform=wayland; ChatGPT preview), Jarek se přihlašuje → snapshot po něm. RC rc.4 zase blokován (tester pracuje – Windows klienti). Zamítnuty testerovi builds-fda817a3 + changelog (pošlu s testem rc.4). Na konci tahu testera → request_commit rc.4.
- 21:2x Win: Claude Desktop (Store) hotov, ChatGPT/Codex se instaluje, pak CLI + panel. ubuntu: Codex CLI přihlášen, Claude CLI ne (bonus); MCP nikde; snapshot musí uložit Jarek v hubu (request_upstream dd573bc70c69 na vm_snapshot). ux/: S5 Výchozí stav + nový priprava-virtualu.md → stage testera po konci tahu. Pak RC rc.4.
- Jarek: ubuntu kompletně přihlášeno (desktopy + obě CLI), snapshot uloží Jarek spolu s Windows; žádný vm_reset na ubuntu. Test rc.4 rozšířit: S5 se skutečnými klienty na ubuntu (Claude Desktop, ChatGPT/Codex, Claude Code CLI, Codex CLI) a na windows11 totéž, od nuly bez MCP. Nálezy z beta/preview/CLI rc.4 neblokují. Po testu STOP a ohlásit.
- 21:4x windows11 hotový (panel ok, Claude přihlášen; ChatGPT, Codex CLI, Claude CLI čekají na Jarkovo přihlášení). Pokyny poslány vedoucímu. ux/ stagován (S5 + priprava-virtualu.md). RC rc.4 blokován (dev-lead + tester pracují) → zkusit znovu po jejich konci tahu.
- 21:5x request_commit lokální rc.4 (fa4a3546039e, sign:false) zadán. Pak GitHub v0.3.5-rc.4 (push, Jarek podpis) → fetch → test. ux-33f389d8 potvrzen. Pozor: Jarek možná přihlášen na Win jako VIRT-WIN\jarek, klienti jsou v účtu cml.
- 21:46 lokální rc.4 commitnut. Zadán GitHub v0.3.5-rc.4 (08bc4b96068c, push, Jarek podpis). Čekám commit.* → ci.finished → github_fetch_release → test.
- 21:56 v0.3.5-rc.4 pushnut (8eb6d84). Čekám ci.finished → github_fetch_release v0.3.5-rc.4 → tester.
- Jarek: před snapshotem odstranit BoxMyBot z obou VM (data i zbytky, AI klienty nechat). Zadáno testerovi spolu s Codex CLI. Test aktualizace z 0.3.4 pak instalací 0.3.4 z .drop/rel nad čistým snapshotem.
- GOAL: S5 se skutečnými klienty je jádro cíle, test dnes v noci (4 klienti × 2 VM, od nuly, až po Propojeno + 1 příkaz agenta; selhání zapsat a pokračovat).
- 22:0x VM čisté (BoxMyBot pryč, klienti+přihlášení zůstaly) → ohlášeno vedoucímu, Jarek ukládá snapshoty. Claude Code CLI na ubuntu dle testera nepřihlášen.

## Stop od Jarka (1. 1. 2027 ~22:0x)
- Nic nezadávat/nepouštět/neschvalovat do obnovení.
- Stav: v0.3.5-rc.4 pushnut (8eb6d84), Release běh 53198482214 a CI 53198482508 běžely. VM čisté (jen AI klienti), snapshoty ukládá Jarek. Claude Code CLI na ubuntu možná nepřihlášen.
- Po obnovení: ověřit výsledek Release rc.4 → github_fetch_release v0.3.5-rc.4 → tester: sha; Win aktualizace S1 z 0.3.4 (U-170 přesně původním postupem vč. Opakovat po zabití jádra; sledovat „Data appky jsou ze starší verze“), instalace S1, S8, odinstalace S1; Linux instalace S1, aktualizace S1 (U-169); S5 se 4 klienty na obou VM od nuly až po Propojeno + 1 příkaz. Pak STOP a ohlásit vedoucímu.
- Generace k vrácení po 0.3.5: app_template-9d82efd7 (v69), 02ec8d2d, architecture-c72e0bae, fa8e0ff8 u implementátora (zamítnuté, přijdou znovu); req B-41 draft k převzetí.
- Hlášení členů doplnit.
- Hlášení po Stopu: všech 5 bez rozdělané práce, VM uvolněné. Req: B-41 čeká Stage Jarkem. Spec/obsah: B-41 až po 0.3.5. Impl: hotovo, zbývá ověření U-170 na rc.4, upstream 764c9ca01258 uzavřít po převzetí šablonou; (jeho zmínka 'U-171 čeká na Jarka' je zastaralá – odloženo B-42). Tester: retest U-169/U-170 na rc.4 (ux/TODO.md) + S5 se 4 klienty.
- Během Stopu: app_template-2041cd85 = v71 (install.sh --quit --confirm, = naše oprava U-169 v šabloně; migrace: převzít šablonový install.sh + testy). Nepouštím. Po 0.3.5 spolu s v69; impl pak uzavře upstream 764c9ca01258 bod 1.

## Obnoveno (nový běh, app-dev-lead, 2027-01-01 ~22:2x)
- Cíl: 0.3.5 ověřená na Win+Linux (rc.4), test instalací vč. S5; po Win+Linux STOP a ohlásit vedoucímu. Mac ne.
- Release rc.4 prošel (run 53198482214), CI OK. Běží github_fetch_release v0.3.5-rc.4 (task kvr2n4ej7).
- Req worktree: nic rozdělaného (B-41 draft je už zařazený – take_draft až po cíli).
- Tester čeká na snapshoty VM (Jarek) – ověřit u vedoucího před zadáním testu.
- fetch rc.4 hotov (11 souborů v dist/rc/v0.3.5-rc.4). Test zadat po potvrzení snapshotů (otázka vedoucímu 64ebd31fd0f4).
- Jarek potvrdil snapshoty. Tester zadán na plný test rc.4 (Win+Linux+S5). Po hlášení: Pokrytí, triáž, STOP a hlášení vedoucímu (rozhodnutí souhrnně).
- 22:4x Kontrola: tester pracuje (test rc.4, VM ubuntu+windows11), ostatní idle bez práce. Souhrn 'co od Jarka' poslán: nic, jen windows11 zapnutý. Fronty (šablona v69/v71, arch, req-f76868a7 u spec, builds-* u testera) drž až po 0.3.5.
- Linux rc.4 hotov: sha OK, aktualizace S1 (U-169 ověřeno), instalace S1, S5 4 klienti – vše prošlo, 0 nálezů. Tester pokračuje Windows.
- 23:0x Win: aktualizace S1 0.3.4→rc.4 prošla (0.3.4 padá U-168, jádro neběží → Opakovat po zabití jádra ověřuje rc.4→rc.4); S5 Win prošlo. Zbývá instalace S1, S8, odinstalace S1 (~30–45 min).
- 23:24 Nálezy Win rc.4: U-172 vážné (odinstalátor bez volby smazat data), U-173 vážné (pád QEMU při odinstalaci) → implementátor opravuje → rc.5 (lokální, pak GitHub rc.5 – podpis Jarek ráno). U-174 drobné → návrh odložit (souhrn ráno Jarkovi). Tester dokončuje S1, S8.
- Změna: U-174 taky do rc.5 (malá, implementátor doporučil; šetří kandidáta). Ráno Jarkovi zmínit se změnou triáže.
- 23:3x Tester hotov Win+Linux rc.4. Zbývá: U-172, U-173, U-174 (impl → rc.5). STOP a hlášení vedoucímu.
- Vedoucí: cíl otevřený do rc.5 bez vážného. U-174 v rc.5. Podpis GitHub rc.5 vyžádat u vedoucího (zpráva commitu, tag v0.3.5-rc.5, push). Po retestu Win (odinstalace S1, S8, instalace S1) ohlásit. ux-6766a434 (nálezy U-172–174, úklid TODO) potvrzeno.
- 23:4x Impl: U-174 a U-172 opraveny (+testy, U-172 ověřen na windows11). U-173 nereprodukován 3× → podmínky od testera (zadáno). make check + buildy ~20–30 min.
- 23:5x Impl hotov U-172, U-174 (+CHANGELOG, make check ok, dist 0.3.5 linux/windows). U-173 neopraven – zkouší repro dle testera s CI instalátorem rc.4, limit 30 min; pak stage impl → dotaz před RC → lokální rc.5. Retest rc.5: odinstalace S1 (se/bez smazání dat + U-173), S8, instalace S1. Vedlejší nález (softwarový režim) → vedoucí do ISSUES.
- 00:1x U-173 nereprodukován 4× → rc.5 bez opravy, retest odinstalace s připojeným Claude Desktopem + WER (návrh vedoucímu). Stage impl hotov. Dotaz před RC rc.5: impl 32bd5c93, tester 207106cf. Pak request_commit lokální rc.5 sign:false → žádost o podpis vedoucímu.
- 00:0x Dotaz před RC: impl i tester nic. Fronty vyčištěny (šablona 2041cd85 zamítnuta u všech, přijde po 0.3.5; changelog testerovi zamítnut – dostane s retestem). request_commit rc.5 čeká, až tester dokončí tah.
- 00:0x request_commit lokální rc.5 (8285236790f6) zadán; čekám commit.* → žádost o podpis vedoucímu.
- 00:05 lokální rc.5 commitnut (ab41cd1). Žádost o podpis GitHub v0.3.5-rc.5 poslána vedoucímu (Jarek ráno). Pak ci.finished → fetch → tester retest Win (instalace S1, odinstalace S1 ± data + U-173 s Claude Desktop, S8). Bez Jarka teď nic dalšího.
- 00:1x Vedoucí zavolá request_commit GitHub rc.5 ráno s Jarkem; do té doby nepushovat. Tester zadán předběžně: U-174 (S8) na lokálním buildu rc.5 Win+Linux.
- 00:2x U-174 lokální rc.5 Linux: opraveno. Windows neprojito (na windows11 zbyl odinstalátor implementátora) → dotaz impl, pak tester reset + S8. Pozn.: ubuntu výchozí prohlížeč chatgpt.desktop (vada prostředí VM).
- 00:3x U-174 ověřeno na lokálním rc.5 Win (cs) + Linux (en). VM na snapshotech. Bez Jarka nic dalšího; ráno vedoucí request_commit GitHub rc.5.
