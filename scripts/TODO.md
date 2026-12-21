## rc.2 (20. 12. 2026 večer)
- Hotové vše ze zprávy fe821260f89f včetně U-76 (server v Linuxu bez HW virtualizace startuje 24 s → limit 60 s; první start Chromia po instalaci > 30 s → 120 s). Ve Windows VM po čerstvé instalaci `--test` vše OK. dist 0.1.0 19:10–19:23. Čeká se na commit rc.2 od vedoucího vydání.
## Stav při přerušení (20. 12. 2026)
- 20. 12. odpoledne: `CHANGELOG.yaml` obnoven (přeložené záznamy se ztratily, znovu přeloženy AI) + záznam „Odinstalace ve Windows bez kroku navíc“; tlačítko Dokončit v odinstalátoru z vlastního textu `uninstaller-finish` (MUI_BUTTONTEXT_FINISH chybělo v portugalštině, build padal). `dist/` 0.1.0 přestavěné 16:58. Ve Windows VM neověřené: odinstalátor skončí na poslední stránce s Dokončit.
- Hotové: všechny doručené generace potvrzené (poslední spec-17cb4790, spec-69ef8d5d); `template.yaml` v56 (v54 jen značka, v55 appky se netýká, v56 „Co je nového“ v jazyce rozhraní převzato: `src/changelog.rs`, `i18n::current()`, `about_window`, `check_i18n.py`, `tests/test_check_i18n.py`); `CHANGELOG.yaml` má všech 105 záznamů v 8 jazycích (AI překlad, lidsky nezkontrolovaný) a nový záznam „„Co je nového“ ve vašem jazyce“; testy kritérií 15 a 17 (`ui.md`) ověřují i „Co je nového“; `make check` prošel 20. 12. dopoledne. `dist/` přestavěné 20. 12. 10:24 (0.1.0, Linux + Windows) se změnou changelogu; testy přidané potom chování nemění.
- Rozpracované: nic.
- Další krok: čekat na další generaci nebo zprávu. Otevřené body níže (lidská kontrola překladů včetně changelogu, Windows ověření jazyků instalátoru a okna, Mac) potřebují člověka nebo VM. Zpráva 29d863812f52/d49045d88ee9 vedoucímu vydání (request_commit nemám) čekala na schválení.

## Osm jazyků (spec-b4c12c19, spec-efd31d5d; 19. 12. 2026)
- Hotové: `locales/` a `doc/boxmybot/<jazyk>/` v 8 jazycích (překlad AI, lidsky nezkontrolovaný), `i18n` s `en` jako náhradním, volba jazyka v Nastavení jako rozbalovací seznam, web `/<jazyk>/` s přesměrováním, testy.
- Šablona v52/v53 převzatá (instalace v 8 jazycích, `locales/<jazyk>/install.ftl`). Ve Windows neověřené: instalátor a `install.ps1` v angličtině a jednom dalším jazyce (distribution krit. 17).
- Ruční kontrola (ui krit. 16, documentation krit. 9): každý jazyk v okně 800 × 600 a namátkou soubor dokumentace; přeložené popisky Windows/macOS/Ubuntu v `installation.md` a `separate-account.md` jsou odhadem.

## Stav při přerušení (18. 12. 2026 odpoledne)
- Hotové: šablona v47 převzatá včetně opravy z 18. 12. večer (mazání staré verze až po převzetí zámku), `dist/` přestavěné po ní; (`template.yaml` v47), všechny doručené generace potvrzené; tajemství na Macu v `vault.bin` (`src/vault_file.rs`, testy, Nastavení nabídne smazání nečitelných, `doc/operations.md`); na Macu ověřeny krit. 2, 6, 8, aktualizace z `~/Applications`, Codex přes spojku, Chromium, místo na disku; `make check` prošel; `dist/` přestavěné (0.1.0, Linux `.tar.xz`, Windows zip + instalátor) 15:34.
- Mac (virtuál `macos`) od 18. 12. odpoledne funguje i s obrazovkou. Na Macu je nainstalovaná 0.1.1 (zkušební verze z `~/bmb2`), projekty `mactest`, `macweb`, účet `test2`.
- Nová ChatGPT (Chat, Work a Codex v jedné appce, `com.openai.codex`, ne „ChatGPT Classic“ `com.openai.chat`) je od 18. 12. v `/Applications` (26.1215.22330, ze zipu z Homebrew caska `chatgpt`; `persistent.oaistatic.com/sidekick/public/ChatGPT.dmg` je stará Classic). Codex CLI je uvnitř: `/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex`, `mcp list` vidí boxmybot.
- 18. 12. ověřeno v nové ChatGPT (Codex, přihlášený účet Jarka): chat bez textu v pokynech projektu sám našel BoxMyBot, požádal o `mactest`, po Povolit spustil `uname -a` v Linuxu; přístup k místní síti zamítnut, nevadí. Uspání Macu člověk zakázal (otázka d7cd5520d0d7), bod 4 „čas po uspání“ na Macu neověřujeme.
- 18. 12. ověřeno v Claude Desktop (účet Jarka): `open -a Claude ~/Downloads/boxmybot.mcpb` otevře rovnou instalaci (Install → Install), v chatu `request_project` na `macweb` a `cat /etc/alpine-release` → 3.25.1. Upozornění na Macu fungují (18. 12.): žádost přijde do Centra oznámení, klik otevře okno se žádostí. Bannery na tomto Macu nebyly vidět, protože „Allow notifications“ bylo u boxmybot vypnuté (dotaz systému dřív nikdo nezodpověděl; další žádost appky pak macOS odmítne chybou UNErrorDomain 1 = záznam `app/permission_failed`, není to chyba kódu). V Nastavení systému se appka jmenuje malým „boxmybot“ (CFBundleName ze šablony). V náhledu instalace `.mcpb` Claude nezobrazí „Made by“ a „Version“, i když je manifest má (u neověřených rozšíření; ne naše chyba); složka rozšíření je `local.mcpb.naeapka.boxmybot`.
- Krit. 10 v Claude chatu ověřeno 18. 12.: Zkopírovat dá do schránky „V tomto projektu pracuj přes BoxMyBot, projekt macweb.“, v projektu Claude s tímto pokynem běžný úkol (vytvořit hello.txt, verze jádra) – Claude sám požádal o macweb, soubor vznikl v `~/BoxMyBot/macweb`.
- Záložka Code v Claude ověřena 18. 12. (request_project na mactest, `cat /etc/os-release` → Alpine v3.25).
- Krit. 10 v Codexu ověřeno 18. 12.: projekt Codexu = složka `~/codexproj`, pokyny projektu = `AGENTS.md` s textem z appky; běžný úkol bez zmínky o BoxMyBotu → Codex sám požádal o macweb, `codex.txt` vznikl v `~/BoxMyBot/macweb`, ne ve složce Codexu.
- Krit. 5 ověřeno 18. 12. (odinstalace z Nastavení bez volby dat): neběží žádný proces appky ani Linux, v Klíčence 0 položek `boxmybot/`, `vault.bin`, `vault.lock`, `connector`, `logs` i LaunchAgent pryč, `.app` pryč z `~/Applications`; zůstaly `settings.yaml`, `state.yaml`, `linux` a složky projektů. Znovu nainstalovaná 0.1.1 (z `~/bmb2/dist`) data i povolení převzala. Upozornění macOS „boxmybot can run in the background“ je od LaunchAgentu.
- `MACOS := 1` od 18. 12. (Mac se vydává), doc upravené. `.dmg` s U-61 v `dist/` (SHA-256 362f65ec…2f07), na Macu `mac_dev.sh test` 455 + linux 11/11 prošlo, `make check` 499 prošlo. U-58/U-59 předané šabloně (d0bba5bea3ec).
- Zbývá na Macu: instalace příkazem (po vydání v0.1.0, případně napodobit místním serverem podle tests/test_install_script.py, až UX tester Mac uvolní). macOS 15 a uspání člověk 18. 12. netestuje. Nejdřív UX testy (rozhodl člověk 18. 12.).

## Mac – stav 18. 12. (pronajatý Mac)
- 18. 12. odpoledne ověřeno na Macu: první nastavení v okně, propojení Codexu (text z appky do `~/.codex/config.toml`, `codex mcp list`, spojka: nástroje, `request_project`, `run_command` s tajemstvím, okno ukáže „Propojeno“), `.mcpb` se spojkou arm64, vracení místa na disku (1,5 GB hned zpět), čas v Linuxu, Chromium se sandboxem (`take_screenshot`, `get_page_status`), soket jádra 0700 bez TCP, aktualizace 0.1.0 → 0.1.1 z `~/Applications` bez dotazu Gatekeeperu.
- Opraveno šablonou v47 (převzato, `ipc::acquire_after_update` s testy): po aktualizaci nová verze čeká na starou; ověřeno na Macu.
- Tajemství na Macu v `vault.bin` (spec macos.md §Tajemství, `src/vault_file.rs`): ověřeno 18. 12. – okno i jádro vidí stejná tajemství, soubor bez čitelných hodnot, po aktualizaci 0.1.0 → 0.1.1 jediný dotaz Klíčenky (krit. 8; GitHub nepřipojený, token je ve stejném souboru). Krit. 5 (odinstalace smaže i `vault.bin`) na Macu znovu nevyzkoušené. Ve Windows/Linuxu beze změny. V Klíčence virtuálu zůstaly staré položky z dřívější verze (`mactest`).
- Krit. 6 ověřeno 18. 12.: účet `test2` (heslo `Test2-bmb-pass`, jen zkušební) se k soketu nedostane, spojka se nepřipojí. Klíčenka odemčená přes Always Allow pro verzi z `~/bmb`.
- Neověřeno dál: Claude Desktop, uspání, čistý Mac s macOS 15 a instalace příkazem (krit. 3, potřebuje vydání).
- Odpoledne 18. 12. přenesena verze se šablonou v46 (`~/bmb`), `mac_dev.sh` i `mac_dev.sh test` prošly (446 + tests/linux.rs 11/11), `--test` 7/7 (prohlížeč a agent bez člověka), `--quit` vrací 10 při běžícím jádru a 0 bez něj.
- Ověřeno na Macu: build `.app` + dmg (`sh scripts/mac_dev.sh`), `--test` 7/7, okno, ikona a menu v liště, unit testy, project_access, tests/linux.rs 11/11, test kritéria 1 (`macos_vz::tests`), zátěž v klidu (0,08 % s Linuxem, 0,03–0,08 % bez), paměť virtualizačního procesu 248 MB při 512 MB, pád jádra (Linux i Chromium skončí, okno nabídne Spustit znovu), odinstalace s daty (nic nezůstane, složka projektů ano).
- Opraveno: LSUIElement v Info.plist, mode soketu na Macu, jméno projektu „.“/„..“ na Macu, zaseknutí SFTP (buffer socketpair 1 MiB), limit otevřených souborů, testy s pravidly Windows/GNU jen mimo Mac, `mac_dev.sh test`.
- Neověřeno: propojení s Claude Desktop / Codexem (na Macu nejsou), aktualizace z `~/Applications` bez dotazu systému, čas po uspání, Klíčenka s uloženým tajemstvím (GitHub), čistý Mac s macOS 15.
- Kritérium 2 (`lo` a `gate0`, žádný soubor mimo projekt) testuje `tests/linux.rs` `projects_reach_only_allowed_addresses`, na Macu prošlo 18. 12.; prototyp (QEMU) čeká `gate0 lo`.

## Čeká na člověka nebo na jinou vrstvu
- `cml_metadata.yaml` ukazuje na zrušenou složku `doc/mcp-buddy/` (má být artefakt `doc_boxmybot`, `doc/boxmybot/`); požadavek na architekturu
  `749d82613c74` poslal editor požadavků.
- Jméno OAuth aplikace na GitHubu (vidí ho uživatel při připojení) a název repozitáře ověří člověk.

Níže zbývající body (přepsáno 15. 12. 2026; drobnosti a body k ověření jsou převzaté ze starého seznamu bez nové kontroly v kódu).

## Linux na Macu (varianta B, rozhodl člověk 18. 12. 2026)
Hotové a ověřené tady (18. 12.): zámek `image-alpine-aarch64.lock`, obraz `aarch64` v `make prebuilt` (naběhne v `qemu-system-aarch64` za 5 s, klíče přes řídicí port), `src/macos/vz.rs` (konfigurace, kontrola bez sítě/vsock/sdílení, start, stav, stop), macOS větev `vm_process.rs` (řídké `data.img`/`swap.img`, porty jako sokety, klíče), Klíčenka (`apple-native-keyring-store`), Chromium `Mac_Arm` v `Helpers/` se seznamem souborů, `prepare.sh macos`, oprávnění `installer/entitlements/boxmybot.plist`, antivirus ze `systemextensionsctl`, `MACOS_MIN := 15.0`, `scripts/mac_dev.sh`. Vše jen přeložené (`make check-macos`), na Macu nespuštěné.
Na Macu (postup v `doc/development.md` §Verze pro Mac): nahrát zdroje i s `dist/prebuilt/vm-aarch64`, `sh scripts/mac_dev.sh`, pak `macos.md` §Co ověřit prototypem 1–8, krit. 1–6, `measure_idle.py`, odinstalace z Nastavení, `--test`. Test kritéria 1 (konfigurace se sítí neprojde) napsat jako test jen pro macOS.
(Zdroje `aarch64` v `release_sources.py` a hlavička `THIRD_PARTY.md` pro Linux hotové 18. 12., `make release-files` s nimi zatím neběžel.)
Virtuál `macos` zatím není nastavený (chybí ve `vms.yaml`); připraví člověk podle postupu „Den s Macem“.

## Web
- Člověk: DNS, Pages, prostředí `github-pages` (postup v `doc/development.md`); v Settings → Pages přepnout zdroj na **GitHub Actions**. Ruční kontrola po prvním vydání.

## Záznamy (`features/app/logging.md`), zbývá
- Windows: odhlášení ukončí jádro bez smazání `logs/running`, po novém přihlášení ve stejném běhu počítače falešný pád (zachytit konec relace).
- Události, které se ještě nezapisují: použití a přidání šablony (selhání už ano), selhání kroků diagnostiky, spojení na jádro od jiného uživatele. (Stažení z GitHubu a vytvoření repozitáře hotové 18. 12.)
- Test kritéria 1 a 2 pro každou část (hotový pro nástroje, soubory, start Linuxu, vytvoření repozitáře), kritérium 8 ve Windows.

## Nálezy UX testera (zpráva 49c3210e898c)
Hotové a ve Windows VM ověřené: U-28, U-29, U-31, U-8 (odezva), stav Linuxu u projektu. Jen testem nebo kódem: U-30 (chyba pod
tlačítkem), U-26 (kontrast), U-33, U-8 „Použít výchozí složku“, U-27 (klíčenka GNOME v kontejneru). U-25 hotové, zkoušené v kontejneru. Kritérium 10 v `connection.md` (text do pokynů v Claude i Codexu) ověřuje člověk.

Zpráva 2031bead6ad7: U-34, U-35, U-36 a U-27 (rada v okně) hotové.

Zpráva cf034fe1ff39: U-45 (ověřeno v kontejneru bez klíčenky; zamčená klíčenka jen na skutečném Ubuntu) a U-46 hotové.
Zpráva 3799b4a195d6: U-38 až U-44 hotové. Ve Windows VM ověřené U-40, U-42, U-43 a paměť v Nastavení; U-38, U-39, U-41 jen testem, U-44 jen kódem.
Spec k U-39 a k `remote_sync` s `version` je doplněná a kód jí odpovídá.

## Windows x86-64
- Ukončení s diskem Linuxu nad 1 GB: `qemu-img measure` ve Windows trvá přes 4 s, takže appka skončí až po 5 s limitu (data jsou v pořádku).

## Ubuntu (`spec/ubuntu.md`)
- Hotovo: klíčenka, výběr složky přes portál, balíček s `vm/` a Chromiem, QEMU z Alpine se zámkem, izolace (`vm_isolation.rs`),
  hláška o softwarovém režimu, archiv zdrojů. Z balíčku v kontejneru prošly v `--test` kroky Linux, Soubory, Příkaz.
- Nevyzkoušeno: KVM (v kontejneru není), sandbox Chromia pod AppArmorem, skutečná plocha (ikona, portál, upozornění), odinstalace,
  instalační skript s tímto balíčkem. Zkoušky na čistém Ubuntu 26.04 dělá člověk (`ubuntu.md` §Co ověřit prototypem).

## Mac, Windows na ARM
- Mac (`spec/macos.md`): virtualizace, Klíčenka, obraz `aarch64`; `MACOS := 0`. Nejdřív prototyp na fyzickém Macu (člověk).
- Windows na ARM: obraz a QEMU pro `aarch64`, `WINDOWS_ARCHS`.

## Ověřit ve Windows VM
- Úvodní obrazovka s licencí a okno Záznamy (ve VM je od 17. 12. 2026 nainstalovaná verze se šablonou v42, projekty `uxweb`, `uxnovy`).
- Odinstalace se smazáním dat (s oknem bez smazání prošla 17. 12. 2026); `remote_sync` s `version` na skutečný server; přerušený přenos a push v okně po Zastavit práci; Claude a Codex zároveň ve dvou projektech; vzdálené servery; šablony; chat v Claude; přetažení
  `.mcpb`; studený start jádra u Codexu; smazaný `vm/kernel` → karta o antiviru; Zastavit práci do 5 s; `linux.md` krit. 7;
  `projects.md` krit. 10; síť krit. 5, 7, 8, 9, 12; stejná adresa webu po aktualizaci.
- S účtem Jarka: záloha na GitHub, push, stažení, záloha nastavení a hesel, obnova.

## Ručně před vydáním (člověk, zpráva e107934e6f8d; výsledky poslat `app-requirements-editor`)
1. Čistý Windows 10 a 11 s výchozím Defenderem: instalace příkazem z návodu, první start, Zkontrolovat, že vše funguje. Na Windows 11 se Smart App Control
   **zapnutým** (ne ve vyhodnocovacím režimu, ten je v naší VM): nezablokuje instalátor, `boxmybot.exe`, `qemu-system-x86_64.exe`, `chrome.exe`?
2. Claude (chat i záložka Code) a ChatGPT/Codex: text z detailu projektu vložit do pokynů projektu, začít nový chat s běžným úkolem. Požádá agent sám
   o správný projekt a pracuje přes BoxMyBot? Po aktualizaci appky zopakovat bez nového propojení.
3. Připojení z druhého účtu Windows ke spuštěné appce musí selhat (účet SYSTEM odmítnut 17. 12. 2026).
4. Vývojový server Vite v projektu: soubor nový, smazaný a přejmenovaný v počítači se projeví do 1 s (ověřeny jen události, ne Vite).
5. Mac s procesorem Apple: instalace příkazem a vše z `spec/macos.md` §Co ověřit prototypem.

## Vydání
- Po prvním vydání celý instalační příkaz z návodu ve Windows a na Macu: vypíše „Hotovo“ a vrátí příkazovou řádku, i když appka běží;
  bez sítě ukáže krok a kód a appka záznam po startu převezme.
- Při prvním vydání ověřit cestu šablony v40 (žádné vydání jí neprošlo): `gh attestation verify` u každého balíčku
  (distribution krit. 12) a ruční zveřejnění konceptu podle `doc/development.md`.
- Před vydáním: `make update-locks` a postup z `doc/operations.md`. Zdroje jsou ve třech archivech, každý pod 2 GiB.
- `make release-files` potřebuje zdroje z archivu Alpine; pár hodin po vydání balíčku tam ještě nemusí být a původní adresy
  blokuje firewall kontejneru. Pak příkaz zopakovat (16. 12. 2026 prošel celý).
- Člověk: veřejný repozitář, neměnná vydání, `RELEASE_SIGNING_KEY`; skutečný počítač a Windows 10, postupy z `doc/boxmybot/`.

## Poznámky k prostředí
- Kontrolovat návratový kód, ne grep. Bez `BOXMYBOT_VM` testy v `tests/linux.rs` nic nezkouší a projdou.
- Emulátor: `sh scripts/test_vm.sh <složka>`. Instalátor do VM: `vm_put` bez `path`, zkopírovat na `C:`, porovnat SHA-256.
- Instalace `/S` přes `vm_run` (SYSTEM) spustí okno bez plochy → panika wgpu; instalovat z plochy.
- VM: vedle BoxMyBot je tam dál i stará zkušební appka s propojením agentů; BoxMyBot s agenty propojený není.
- VM: propojení agentů zůstalo (Claude rozšířením, Codex kopií spojky), záloha nastavení v `C:\cml\agentbak`;
  projekt `demo2` má zkušební soubory; hesla a tajemství smazala zkušební odinstalace.

## Čeká na odpověď (18. 12. 2026)
- Editor specifikace (6baa4eb18a2c): xz pro balíček Linuxu (−68 MB), rozhoduje šablona.
- Šablona: U-58, U-59 (hláška instalátoru, spuštění staré verze po zrušení; požadavek 6b553705c046), U-60 a `strip` (3cbba5d02f1b). U-60 je v Makefile appky už opravené.

## Zbývá ověřit
- U-47 (obrazovka Samostatný účet ve Windows): v kódu verze systému zjišťovaná jednou ve vlákně; ve VM neprohlédnuté (vyžaduje první spuštění).
- U-54 na skutečném Ubuntu (v kódu `PRETTY_NAME`, test).
- U-50: zámek v `project-git` (flock) prošel `tests/linux.rs`; souběh dvou prvních příkazů ve Windows nezopakován.
- `scripts/measure_idle.py` nikdy celý nespuštěný; ve Windows měřeno `C:\cml\idle.ps1`. Limit s Linuxem je teď 3 %. Chybí Ubuntu s KVM, Mac, Windows ARM.
- `check_package_size.py` proti skutečnému předchozímu vydání (žádné ještě není).
- Doba instalace ve Windows VM 3–4 min (pomalý disk virtuálu), dřívější hodnota neznámá.

- `features.md` krit. 6 (každý prvek okna dohledatelný) a `settings-backup.md` ověří člověk při ruční kontrole před vydáním; postupy zálohy hesel podle návodu nikdo neprošel.

## Nálezy UX testera na Macu (zprávy a6924976cc7d, ac5c9d34b71e)
- Šablona v48–v50 převzatá 18. 12. (`template.yaml` v50): U-58/U-59 (instalátor), U-64 (spojka), U-62/U-63 (název, česká nabídka okna, hláška z dmg s ikonou, šablonová ikona v liště ze `assets/media/tray/macos/`). Zobrazovaný název bere Makefile z `DISPLAY_NAME` (v appce je `APP_NAME` technické id). `make check` a `make check-macos` prošly.
- Na Macu ověřeno 18. 12. večer (dmg v `dist/`, SHA-256 cb8fe575…f86a): česká nabídka okna se „Zavřít okno“, jednobarevná ikona v liště, hláška z dmg s názvem a ikonou BoxMyBot. Zbývá: ikona na světlé liště (Mac má tmavou), U-64 v živém agentovi, ve Windows VM závěrečná stránka instalátoru při zamčeném souboru (U-58/U-59).
- U-65 (odinstalace na Macu bez potvrzení) → šablona (požadavek 18. 12.). Na Macu tester odinstaloval appku s daty: je tam 0.1.0 z dmg, propojení s Claude/Codexem a tajemství smazané; záloha 0.1.1 v `~/cml/boxmybot/impl-0.1.1-backup.app`.
