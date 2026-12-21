# Rozpracovaná verze (vydaná: 0.0.3, běh release.yml neověřen) · cílová: 0.1.0 (minor, potvrzeno 20. 12.)
Brána: zavřená (vydání 0.1.0)
Platformy testu: Windows, Linux (Ubuntu). Mac teď není dostupný, 0.1.0 se na něm netestuje a jeho chybějící dmg není důvod zastavit vydání (člověk, 20. 12. 2026). Až Mac bude, testovat.

## Mimo backlog
- Obrázky a titulky na webu: banner, ikona v hlavičce, favicon, obrázek vrstev a schémata izolace; titulek úvodní stránky „BoxMyBot – <claim>“ z `assets/cs/site.yaml`, ostatní „<nadpis> – BoxMyBot“ (`spec/features/app/website.md`, `documentation/R11`). Důvod: web funguje, ale je „ultra hnusný“ (člověk, 19. 12. 2026).
  Požadavky: [[documentation/R11]], [[documentation/R3]], [[documentation/R14]]
  Očekávání: na webu v každém jazyce je banner, ikona v hlavičce, favicon, obrázek vrstev a tři schémata izolace v jazyce stránky; titulky „BoxMyBot – <claim>“ a „<nadpis> – BoxMyBot“.
  Podklady: req ✓, spec ✓, changelog ✓ („Obrázky a názvy stránek na webu“), implementace ✓ (tests/test_site.py), scénář ✓ (ux/scenarios/web.md S1–S5)
- Lokalizace appky, instalace, webu, README a dokumentace do osmi jazyků (cs, en, de, fr, es, pl, it, pt); jazyk podle prohlížeče či systému, jinak angličtina (člověk, 19. 12. 2026).
  Požadavky: [[documentation/R14]], [[ui/R16]], úprava [[ui/R5]], [[platform/R18]] (instalace a instalátor); [[ui/R16]] rozšířen o přepínač a o přeložené „Co je nového“ (U-73; CHANGELOG.yaml je nově vícejazyčný, šablona v56); [[ui/R16]] rozšířen o přepínač jazyka v Nastavení (req i spec doručeny 20. 12.)
  Očekávání: na systému v kterémkoli z osmi jazyků není v okně žádný cizojazyčný text; web a README existují ve všech osmi jazycích pro stejnou verzi a web se otevře v jazyce prohlížeče.
  Podklady: req ✓, spec ✓ (ui.md, website.md, documentation.md, distribution.md, diagnostics.md, macos.md), changelog ✓ („Osm jazyků“), scénář ✓ (ux/scenarios/jazyky.md S1–S4)

## Kandidáti
- 0.1.0-rc.1 · 84d9e69 (bez pushe) · plný průchod Windows + Linux: vyžádán 20. 12.
  Průběh: Linux hotový (jazyky S1, S2, hlavní okno), nálezy (schválené) U-71 (pl „O aplikaci“ česky), U-72 (web v dist/site starý, jen česky — kandidát novinku webu nenese); dále nové U-73 („Co je nového“ v O aplikaci jen česky — CHANGELOG nemá překlady, možná mezera ve spec), U-74 (zbytečný řádek o kontrole po Zastavit práci), U-75 (kostrbatá německá věta o záloze) — U-71 až U-75 schválené; U-76 (Windows: kontrola hlásí nefunkční webový server, selhání nezapíše do záznamů, schválený). U-73 opraveno a ověřeno v buildu 20. 12. 11:06 (Linux de). Windows běží. Nálezy jdou implementátorovi jedním blokem na konci (pokyn člověka).
  Člověk 20. 12.: průchod rc.1 zastaven, nálezy U-71, U-72, U-74–U-78 jdou implementátorovi hned; plný průchod až nad rc.2.
  Tester 20. 12.: U-71, U-72, U-74 až U-81 (nově U-79 počet agentů v sekci Povolené projekty, U-80 a U-81 německé formulace) odeslány implementátorovi (zpráva 6326a22ea580, čeká na schválení člověkem); výsledek rc.1 došel (7b2c93c58100): prošlo jazyky S1, S2, S4, instalace přes appku, hlavní okno S1–S3, S7, žádosti agenta S1–S2, detail, O aplikaci; neprovedeno web.md, jazyky S3, Linux šablony/výběr souboru/odinstalace, Windows instalace S2–S5, S7, S8, záznamy, šablony, hlavní okno S5–S7 → vše v plném průchodu rc.2. Spec doručena beze změny obsahu (jen TODO editora).
  Implementátor 20. 12. (a5373d8fcfd8): rc.2 připraveno kromě U-76 — přepínač jazyka, U-71, U-72 (dist/site 17:14, 8 jazyků), U-74, U-75, U-77–U-81 hotové; changelog v 8 jazycích (106 záznamů, AI, nekontrolováno) + „Odinstalace ve Windows bez kroku navíc“; make check (470), audit, check_docs, check_reqvis, make linux/windows OK; dist 17:18–17:36. U-76 otevřené: příčinu nedohledal (server na 8765 se do 15 s neukáže), selhání se už zapisuje. VM windows11 mimo provoz (ukončený guest-agent), čeká na člověka.
  Implementace přepínače jazyka v Nastavení (jazyky S3) se ještě dodělává (člověk, 20. 12.) → bude rc.2 s přetestem S3 a dotčených scénářů, před vydáním závěrečný plný průchod.
- 0.1.0-rc.2 · commit vyžádán 20. 12. (volání u klienta po 300 s vypršelo, žádost možná dál visí ve workbenchi; hash zatím není). Implementátor (4e40e55a7250): U-76 opraveno (limit serveru 60 s, první start prohlížeče 120 s, výstup serveru v hlášení, selhání do záznamů), ověřeno --test ve Windows VM; changelog „Kontrola webového serveru na pomalejších počítačích“; make check 470 OK. Obsahuje přepínač jazyka, U-71, U-72, U-74–U-81.
- Vydání 0.1.0 zahájeno 20. 12. 2026. Vyžádáno: implementátor (potvrdit implementaci obou položek, changelog k webu, Cargo.toml 0.1.0, balíčky vč. Mac dmg), UX tester (scénář k webu). Implementátor 20. 12.: implementace hotová, Cargo.toml 0.1.0, balíčky Windows a Linux v dist/, Mac dmg postaví CI. Překlady dělala AI, nikdo je nečetl.
- 0.1.0-rc.1: první request_commit 20. 12. vypršel u klienta, ale žádost dál visí ve workbenchi (nová nejde poslat). Commit zatím nevznikl, Cargo.toml v gitu je 0.0.3. Implementátor request_commit nemá.
- Člověk 20. 12.: nejdřív chtěl vydat bez kandidáta, pak rozhodl zpět: rc.1 a plný UX test (Windows, Linux). Původní žádost o rc.1 zamítnuta. Neověřeno: instalátor a okno ve Windows v jiných jazycích, kvalita AI překladů, Mac.

## Poznámky k vydání (návrh)
**Osm jazyků.** Okno, nabídka ikony, upozornění i kontrola, že vše funguje, jsou česky, anglicky, německy, francouzsky, španělsky, polsky, italsky a portugalsky. Jazyk se řídí systémem a jde změnit v Nastavení; když jazyk systému appka nemá, mluví anglicky. Instalace, instalátor pro Windows, dokumentace i web jsou ve stejných osmi jazycích.

**Obrázky a názvy stránek na webu.** Web boxmybot.com ukazuje úvodní obrázek, ikonu appky v záhlaví i na kartě prohlížeče a obrázky, jak vás appka chrání ve Windows, na Macu a v Linuxu. Stránky mají srozumitelné názvy, podle kterých je v prohlížeči snadno najdete.
