# Instalace a první start

Platforma: Windows 11 (x86-64). Velikosti okna 1366×768 a 1920×1080.

## S1 Instalace bez práv správce
Pokrývá: platform/R2, platform/R11
1. Jako běžný uživatel spustím `…-windows-setup.exe`.
2. Projdu instalátorem.
3. Zopakuji instalaci přes běžící appku.

Očekávám: instalace neptá na heslo správce, appka je v nabídce Start s vlastní ikonou, instalace končí otevřením okna appky a trvá asi minutu (naměřeno 78 s až 2,5 min podle zatížení virtuálu).

## S2 Úvodní obrazovka – souhlas s licencí
Pokrývá: ui/R11, constraints/R2, non-goals/R4
1. Po instalaci se otevře okno. Přečtu text a zkusím okno zavřít bez Pokračovat, pak ho znovu otevřu z ikony.
2. Agent se zkusí připojit, dokud nepokračuji.
3. Kliknu Zobrazit licenci (i klávesnicí), dialog posunu a zavřu. Pak kliknu Pokračovat.

Očekávám: úvodní obrazovka je první; jen přivítání, co appka řeší a Pokračovat, žádná volba účtu ani zaškrtávací pole; u Pokračovat trvale „Pokračováním souhlasíte s licencí appky. Appka se poskytuje tak, jak je, bez záruky.“; licence se ukáže celá, nepřeložená, i bez internetu; po zavření okna se obrazovka ukáže znovu; agent dostane „BoxMyBot is waiting for the user to finish setup in its window.“, ikona je v `attention`, nevznikne složka ani Linux; po Pokračovat následuje první spuštění.

## S3 Souhlas přežije aktualizaci
Pokrývá: ui/R11, platform/R5
1. Na nainstalované 0.1.1 (s dřívější volbou účtu) nainstaluji kandidáta.
2. Odinstaluji se smazáním dat a nainstaluji znovu.

Očekávám: po aktualizaci se úvodní obrazovka neukáže a appka jde rovnou do hlavního okna; po nové instalaci bez dat se ukáže znovu.

## S3a Nabídka rychlé virtualizace (WHPX)
Spustit při: src/acceleration.rs, src/vm_isolation.rs, src/vm_process.rs, src/win32/, src/app.rs, src/linux.rs
Pokrývá: sandbox/R2, sandbox/R14, sandbox/R15, ui/R7
Platforma: Windows; varianta bez zapnuté Windows Hypervisor Platform a se zapnutou (po `vm_reset`).
1. V prvním spuštění po složce přijde krok zrychlení Linuxu. Kliknu Teď ne.
2. V hlavním okně a v diagnostice se podívám na režim Linuxu; v Nastavení kliknu Zapnout, potvrdím UAC (jednou ho odmítnu).
3. Restartuji virtuál, spustím appku a příkaz agenta.

Očekávám: nabídka vysvětlí, že bude potřeba restart a že jde zapnout i později v Nastavení; appka restart nespustí; odmítnuté UAC řekne srozumitelně a appka dál běží v softwarovém režimu; okno i diagnostika ukazují „pomalý softwarový režim“ s nabídkou zrychlení, po restartu rychlou virtualizaci bez dalšího zásahu; se zapnutou funkcí krok v prvním spuštění chybí; nejde-li zapnout (virtualizace vypnutá ve firmwaru), důvod a Pokračovat.

## S4 Výběr kořenové složky
Pokrývá: ui/R7, projects/R1, projects/R15
1. Na kroku složky vidím předvyplněno `%USERPROFILE%\BoxMyBot`.
2. Zkusím Vybrat jinou složku → domovskou složku.
3. Vyberu složku s podsložkami.
4. Nakonec potvrdím Použít výchozí.

Očekávám: složka vznikne až potvrzením; domovská složka je odmítnuta s vysvětlením proč; u složky s podsložkami appka před potvrzením vyjmenuje budoucí projekty.

## S5 Návod k propojení s agentem
Pokrývá: ui/R1, ui/R7, mcp/R2, mcp/R3, mcp/R4, mcp/R20
Výchozí stav (trvalé pravidlo, Jarek 1. 1. 2027): před testem ověřím a zajistím, že BoxMyBot MCP je odpojené a odebrané v Claude Desktop (rozšíření .mcpb odinstalované), v ChatGPT/Codex (v `config.toml` není blok `[mcp_servers.boxmybot]`) i v CLI (`claude mcp list`, `codex mcp list` bez boxmybot), aby se vždy ověřilo přidání od nuly. Po testu MCP zase odeberu, nebo se vrátím na snapshot. Postup: `priprava-virtualu.md`.
1. Po potvrzení složky se otevře Propojení s agentem. Vyberu Claude i ChatGPT/Codex a pokračuji.
2. U Claude kliknu Uložit rozšíření.
3. U ChatGPT/Codex kliknu Zkopírovat a Otevřít soubor: bez `config.toml`, s platným s vlastními volbami a s poškozeným.
4. Nechám návod 2 minuty bez připojení, pak agenta připojím.
5. Návod zavřu klávesou Esc a znovu otevřu tlačítkem Propojit agenta v hlavním okně.

Očekávám: `boxmybot.mcpb` je ve Stažených souborech a ukáže se ve složce, návod zůstane na místě a ukáže cestu; návod Claude neobsahuje žádný soubor nastavení ani omezení agenta; text pro Codex zachová dosavadní volby a přidá jen `[mcp_servers.boxmybot]`; soubor nastavení appka nezmění; u poškozeného souboru nabídne jen vlastní část a řekne to; chyby jsou hned pod tlačítkem; bez připojení po 2 minutách poradí, po připojení ukáže „Propojeno“ se jménem; krok jde přeskočit.

## S6 Ikona v oznamovací oblasti
Pokrývá: ui/R6, ui/R8, ui/R9
1. Po prvním spuštění zavřu okno.
2. Podívám se do lišty, otevřu menu ikony.

Očekávám: ikona je vidět přímo v liště (ne pod šipkou); popisek „BoxMyBot“; popisek i menu s připojeným agentem ukazují „Připojení agenti: N“ a ikona má zelenou značku; menu má Otevřít, Zastavit práci (červeně), Ukončit (s běžícím příkazem na pozadí se zeptá); Vypnout Linux jen když běží; po zavření okna neběží proces okna ani emulátor.

## S7 Nepovedená instalace a aktualizace
Spustit při: installer/, src/installation.rs, src/update.rs, src/resume.rs, src/antivirus.rs, src/main.rs, src/ipc.rs, src/background.rs, src/backend.rs, src/app.rs
Pokrývá: logging/R1, platform/R2
1. S běžící appkou zamknu jeden soubor v její instalační složce a spustím instalátor.
2. V hlášce kliknu Zrušit, podívám se na závěrečnou stránku a Podrobnosti a instalátor zavřu.
3. Spustím appku a v záznamech najdu selhání.
4. Instalaci zopakuji, v hlášce soubor uvolním a kliknu Opakovat.
5. Před startem appky poškodím `install-failure.txt` v cache.
6. Ve Windows spustím instalaci nové verze přes aktualizaci z appky a v instalátoru kliknu Zrušit; podruhé ji nechám selhat (zamčený soubor, Zrušit v hlášce).

Očekávám: hláška (asi za 45 s) řekne česky příčinu, co dělat, krok, kód a kam je poslat; dosavadní verze zůstane a znovu se spustí; v záznamech je jedno `install_failed` se správným krokem, kódem a časem; Opakovat instalaci dokončí a appku otevře; poškozený soubor start nezastaví; po zrušené i nepovedené instalaci nové verze ve Windows se dosavadní verze sama znovu spustí (U-59).

## S8 Velikost balíčků
Spustit při: package/, installer/, Makefile, Cargo.toml, Cargo.lock, .github/workflows/
Pokrývá: changelog „Menší balíčky“
1. Porovnám velikost balíčků ke stažení s předchozím sestavením, nainstaluji a projdu Zkontrolovat, že vše funguje (krok prohlížeče a snímek stránky).

Očekávám: balíčky jsou znatelně menší (předchozí: Linux tar.gz 373 MB, Windows setup.exe 401 MB, zip 513 MB); snímek stránky a prohlížeč fungují i s českým textem.

## S9 Instalace a první start na Macu
Spustit při: src/macos/, src/macos.rs, package/macos, installer/Info.plist, installer/entitlements, src/vm_process.rs, Makefile, src/main.rs, Cargo.toml
Pokrývá: platform/R1, platform/R2, platform/R11, changelog „Verze pro Mac“
Platforma: macOS 15 a novější na procesoru Apple (virtuál `macos`), okno 1366×768 a 1920×1080 v bodech.
1. Z `…-aarch64-macos.dmg` nainstaluji appku jako běžný uživatel bez hesla správce a spustím ji.
2. Projdu úvodní obrazovku (obě volby, licenci i klávesnicí), výběr složky a návod k propojení s Claude a Codexem.
3. Projdu Nastavení, náhled a uložení záznamů, Zastavit práci a Pokračovat, Zkontrolovat, že vše funguje, a Ukončit (`cmd+q`).
4. Zkontroluji, pod jakým názvem appku ukazuje macOS: Dock, panel nabídek, oznámení o činnosti na pozadí a položky přihlášení.

Očekávám: všechno jako ve Windows a na Linuxu (stejné funkce, bezpečnostní pravidla i texty), návody ukazují jen postup pro Mac, klávesové zkratky jsou macovské (`cmd`), appka se všude jmenuje „BoxMyBot“, okno respektuje světlý i tmavý vzhled systému.
