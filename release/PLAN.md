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
