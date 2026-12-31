# Stav 30. 12. 2026

## Hotové v pracovní kopii (necommitnuto – commituje app-release-lead)
- ui/R17 + U-144: okno hned při startu (src/starting.rs, src/starting_ui.rs, WindowSpawned v background.rs, kroky v main.rs, 8 jazyků, CHANGELOG, doc/operations.md); ui-shot ověřen (průběh, antivirus po 30 s, přechod na běžný obsah). Zpoždění pro test: BOXMYBOT_DEV_START_DELAY_MS (jen debug).
- U-143: přerušená opakovaná instalace doplňku se při dalším startu Linuxu zopakuje (repair::interrupted_addon_installs, addon_service::due_again) + unit testy.
- make check, audit, check_docs, check_reqvis, make dev OK (30. 12. odpoledne).
- rc.8 opravy (U-130..U-142, unsafe-io, purge, actor "app"); U-146 purge jen z ADDED.
- Fronta a selhání odinstalace doplňků (Shown::Waiting/UninstallFailed, AK 11, AK 12).
- Migrace šablony v61–v63 (resume.rs, put_in_place, swap-installation, Opravit appku, test_interrupted_install.py), template.yaml v63.
- Samooprava repair/R1–R4: src/repair.rs, project_health.rs, report_problem.rs; Opravit/Opravit appku/Nahlásit problém v diagnostice, oprava projektu v detailu, informační položky v okně; system-apt repair + dpkg --audit; CHANGELOG, doc/operations.md §Samooprava, doc/concepts.md.
- make check, check-macos, cargo audit, check_docs, check_reqvis OK.

## Rozpracováno
- Zápis bez vyprazdňování (addons.md AK 9) hotový: QMP + -blockdev v vm_process.rs, addon_service writes_without_flush, test tests/linux.rs addon_installation_writes_the_system_part_without_flushing prošel (TCG, 667 s), make check/audit/check_docs/check_reqvis/make dev OK. Neověřeno: Windows (QMP přes uds_windows v AppContainer), čas ≤300 s.
- Obraz přestavěný, make dev hotový (dist/boxmybot-0.3.0-x86_64-linux).
- Generace spec-6943086c..90b4be7a jsou potvrzené (hromadně s spec-a4e788f4), ale body níže z nich ještě nejsou hotové.

## Hotovo pro rc.10 (30. 12., necommitnuto, ohlášeno vedoucímu id 0b00d7deaa74)
- tests/repair.rs AK1+AK2, U-147, U-148, U-149, U-151, U-152, U-154, dist/templates; všechny kontroly OK.

## rc.11 (31. 12. noc, necommitnuto, ohlášeno vedoucímu)
- U-155 hotové; U-145 změřeno, závěr v doc/development.md §Doba instalace doplňku; čeká na spec editora (referenční stroj AK 9, zpráva 4b617b6ab531). Kontroly + make dev + make windows-dev OK.

## rc.12 (31. 12., necommitnuto, ohlášeno vedoucímu 1119ba1130df, testerovi 1e9a895cbeb2)
- U-156/157/158 hotové; tests/repair.rs „file system“ prošel (881 s, REPAIR_TEST_DAMAGE, BOXMYBOT_VM ze scripts/test_vm.sh).
- AK 13 integračně prošel (the_browser_installed_again…, 462 s); neověřeno jen take_screenshot → addon_preparing integračně.

## rc.13 (31. 12., necommitnuto, ohlášeno vedoucímu i testerovi)
- U-159, U-160, spec-01f6760d (--test před souhlasem → kód 1) hotové; kontroly, make dev, make windows-dev OK; ohlášeno vedoucímu.

## Zbývá
3. (AK1/AK2 viz výše.) Kontrola .venv hotová (repair::check_homes, Call::broken_venvs, project_health::homes_broken). ui-shot stavů dělá tester.
4. (U-144 vyřešen přes ui/R17; časové značky startu do logu jen pokud je spec chce.)
5. Hotovo 30. 12. večer: make check, audit, check_docs, check_reqvis, make dev, make windows-dev OK; rc.9 ohlášeno (pořadí: samooprava, U-143, R17/U-144, U-146, QMP – vše kromě bodu 3 hotové).
6. Odpověď testerovi (U-143..146; předání rozpracovaného a cesty „Spustit při“ odeslány 30. 12., id 6f7cd6949f73) a app-release-lead (rc.9) po bodech výše.

## Čeká
- Odpovědi spec editora: U-145 (05cfee5b2328), U-146 UI (b674ba0f81a6), U-143 (4041aafc48a5), U-144 (3cb97779619c).
- Neověřeno: Windows (make windows-dev), výpadek ve Windows/Macu, Opravit appku živě.
- Stále otevřené U-116, U-117.

## Trvalé poznámky
- Po každém vm_* (i jen čtení stavu) hned vm_release; ubuntu používá tester.
- Pokyn člověka: při dalších instrukcích primárně aktualizovat dokumentaci (doc/).
- pc-mamka a pc-tatka teď nepoužívat (pokyn 30. 12.).
- Testovací klíče v scripts/template-fixture-keys/ jsou jen pro testy.
- Neověřeno: šablona z odkazu proti skutečnému serveru, Windows ARM, macOS.

## Při restartu (30. 12.)
- Nový obraz x86_64 (system-apt repair + dpkg --audit) je přestavěný a zkopírovaný do dist/prebuilt/vm-x86_64 (zkontrolovat, že má všech 10 souborů; zdroj ve scratchpadu může po restartu chybět, pak přestavět: `sh package/vm/build.sh ~/.cache/cargo-target/vm-image <výstup>`).

## rc.14 (31. 12., necommitnuto, ohlášeno vedoucímu i testerovi)
- U-161, U-162 hotové (unit testy), kontroly + make dev + make windows-dev OK.
- U-157 hotové (spec-79dda20e), integrační testy header + system.qcow2 OK; ohlášeno.

## Další vydání (po 0.3.0)
- U-163: na Linuxu je ve zprávě pro podporu a v textu pro AI „antivirus“ bez hodnoty. Odloženo rozhodnutím člověka (zpráva od lead 13ea65770939). Oprava: v `diagnostics_run.rs` převést prázdný `reported_antivirus()` na `None`, aby se vypsalo „unknown“. K tomu unit test a záznam v changelogu.

## rc.16 (31. 12., necommitnuto, ohlášeno vedoucímu c99eb2a69fda a testerovi 7f12f3576163)
- U-164/B-35 (spec-2176b74f, AK 14 + purge nechá závislosti zůstávajících balíčků), U-165, U-166, U-167 hotové; obraz x86_64 přestavěný (image-packages, system-apt install-addon); kontroly, AK 14, regrese Prohlížeče, make dev, make windows-dev OK.
- Neověřeno: Windows živě, aarch64 obraz, U-166 souběh živě.
