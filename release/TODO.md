# TODO – vydání 0.3.2 (druhá a poslední opravná verze; 0.3.0 clippy, 0.3.1 prebuilt/msys2 zstd)
- Implementátor opravuje make prebuilt (package/vm/msys2.py unzstd) a nastavuje 0.3.2. Testy UX nepouštět.
- Pak release/v0.3.2.md = v0.3.1.md s poznámkou o opravě, request_commit tag v0.3.2 push, hlídat build. Selže-li i 0.3.2: zastavit, ohlásit člověku.
- Po buildu: github_fetch_release v0.3.2, testerovi instalace-a-start S1, S8, aktualizace S1 (z 0.1.1), odinstalace S1 na Linuxu a Windows. Projde → člověk zveřejní, počkat na Web; ohlásit app-requirements-editor a app-backlog-editor (B-35 vyšla v 0.3.2).
- Po vydání připomenout smazání testovacího tokenu GitHubu (SampleNaseApka, boxmybot-ux-test).
