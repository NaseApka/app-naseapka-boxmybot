# Rozpracovaná verze (vydaná: 0.0.3, běh release.yml neověřen) · cílová: 0.1.0 (minor, potvrzeno 20. 12.)
Brána: zavřená (vydání 0.1.0)
Platformy testu: Windows, Linux (Ubuntu). Mac teď není dostupný, 0.1.0 se na něm netestuje a jeho chybějící dmg není důvod zastavit vydání (člověk, 20. 12. 2026). Až Mac bude, testovat.

## Mimo backlog
- Obrázky a titulky na webu: banner, ikona v hlavičce, favicon, obrázek vrstev a schémata izolace; titulek úvodní stránky „BoxMyBot – <claim>“ z `assets/cs/site.yaml`, ostatní „<nadpis> – BoxMyBot“ (`spec/features/app/website.md`, `documentation/R11`). Důvod: web funguje, ale je „ultra hnusný“ (člověk, 19. 12. 2026).
  Požadavky: [[documentation/R11]], [[documentation/R3]], [[documentation/R14]]
  Očekávání: na webu v každém jazyce je banner, ikona v hlavičce, favicon, obrázek vrstev a tři schémata izolace v jazyce stránky; titulky „BoxMyBot – <claim>“ a „<nadpis> – BoxMyBot“.
  Podklady: req ✓, spec ✓, changelog ✓ („Obrázky a názvy stránek na webu“), implementace ✓ (tests/test_site.py), scénář ✓ (ux/scenarios/web.md S1–S5)
- Lokalizace appky, instalace, webu, README a dokumentace do osmi jazyků (cs, en, de, fr, es, pl, it, pt); jazyk podle prohlížeče či systému, jinak angličtina (člověk, 19. 12. 2026).
  Požadavky: [[documentation/R14]], [[ui/R16]], úprava [[ui/R5]], [[platform/R18]] (instalace a instalátor)
  Očekávání: na systému v kterémkoli z osmi jazyků není v okně žádný cizojazyčný text; web a README existují ve všech osmi jazycích pro stejnou verzi a web se otevře v jazyce prohlížeče.
  Podklady: req ✓, spec ✓ (ui.md, website.md, documentation.md, distribution.md, diagnostics.md, macos.md), changelog ✓ („Osm jazyků“), scénář ✓ (ux/scenarios/jazyky.md S1–S4)

## Kandidáti
- Vydání 0.1.0 zahájeno 20. 12. 2026. Vyžádáno: implementátor (potvrdit implementaci obou položek, changelog k webu, Cargo.toml 0.1.0, balíčky vč. Mac dmg), UX tester (scénář k webu). Implementátor 20. 12.: implementace hotová, Cargo.toml 0.1.0, balíčky Windows a Linux v dist/, Mac dmg postaví CI. Překlady dělala AI, nikdo je nečetl.
- 0.1.0-rc.1: první request_commit 20. 12. vypršel u klienta, ale žádost dál visí ve workbenchi (nová nejde poslat). Commit zatím nevznikl, Cargo.toml v gitu je 0.0.3. Implementátor request_commit nemá.
- Člověk 20. 12.: nejdřív chtěl vydat bez kandidáta, pak rozhodl zpět: rc.1 a plný UX test (Windows, Linux). Původní žádost o rc.1 zamítnuta. Neověřeno: instalátor a okno ve Windows v jiných jazycích, kvalita AI překladů, Mac.

## Poznámky k vydání (návrh)
**Osm jazyků.** Okno, nabídka ikony, upozornění i kontrola, že vše funguje, jsou česky, anglicky, německy, francouzsky, španělsky, polsky, italsky a portugalsky. Jazyk se řídí systémem a jde změnit v Nastavení; když jazyk systému appka nemá, mluví anglicky. Instalace, instalátor pro Windows, dokumentace i web jsou ve stejných osmi jazycích.

**Obrázky a názvy stránek na webu.** Web boxmybot.com ukazuje úvodní obrázek, ikonu appky v záhlaví i na kartě prohlížeče a obrázky, jak vás appka chrání ve Windows, na Macu a v Linuxu. Stránky mají srozumitelné názvy, podle kterých je v prohlížeči snadno najdete.
- rc.1: nová žádost request_commit odeslána 20. 12. (push: false, bez tagu); člověk mezitím napsal „Nestačí nám to lokálně“ — nejasné, zda chce push.
