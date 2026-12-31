# TODO – vydání 0.3.1 (opravná verze za 0.3.0, build selhal)
- 31. 12.: request_commit v0.3.1 (tag, push) vypršel po 600 s bez výsledku, na GitHubu nic nového. Čeká na člověka; nic neobcházet.
- Implementátor opravuje clippy items_after_test_module (src/templates_ui.rs) a nastavuje verzi 0.3.1. Testy znovu nepouštět.
- Pak krok 8 pro 0.3.1: release/v0.3.1.md = obsah v0.3.0.md (rozsah, Pokrytí, poznámky) s poznámkou, že jde o 0.3.0 s opravou buildu; NEXT.md zůstává prázdný s Brána: otevřená. request_commit tag v0.3.1, push. Hlídat build (2. a poslední opravná verze by byla 0.3.2, pak stop).
- Po buildu: github_fetch_release v0.3.1, testerovi instalace-a-start S1, S8, aktualizace S1 (z 0.1.1), odinstalace S1 na Linuxu a Windows. Projde → člověk zveřejní, počkat na Web; ohlásit app-requirements-editor a app-backlog-editor (B-35 vyšla v 0.3.1).
- Tag v0.3.0 na GitHubu zůstává bez vydání (jako dřív v0.1.0).
- Po vydání připomenout smazání testovacího tokenu GitHubu (SampleNaseApka, boxmybot-ux-test).
