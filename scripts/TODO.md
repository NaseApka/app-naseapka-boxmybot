# TODO — rust-desktop-implementer

## Čeká na člověka nebo na jinou vrstvu
- `cml_metadata.yaml` ukazuje na zrušenou složku `doc/mcp-buddy/` (má být artefakt `doc_boxmybot`, `doc/boxmybot/`); požadavek na architekturu
  `749d82613c74` poslal editor požadavků.
- Jméno OAuth aplikace na GitHubu (vidí ho uživatel při připojení) a název repozitáře ověří člověk.

Níže zbývající body (přepsáno 15. 12. 2026; drobnosti a body k ověření jsou převzaté ze starého seznamu bez nové kontroly v kódu).

## Nálezy UX testera (zpráva 49c3210e898c)
Hotové a ve Windows VM ověřené: U-28, U-29, U-31, U-8 (odezva), stav Linuxu u projektu. Jen testem nebo kódem: U-30 (chyba pod
tlačítkem), U-26 (kontrast), U-33, U-8 „Použít výchozí složku“, U-27 (klíčenka GNOME v kontejneru). U-25 hotové, zkoušené v kontejneru. Kritérium 10 v `connection.md` (text do pokynů v Claude i Codexu) ověřuje člověk.

Zpráva 2031bead6ad7: U-34, U-35, U-36 a U-27 (rada v okně) hotové.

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
- Konečný instalátor ze 17. 12. 2026 (VM má jen starší `C:\cml\setup.exe`, appka tam nainstalovaná není): úvodní obrazovka s licencí.
- Odinstalace se smazáním dat (s oknem bez smazání prošla 17. 12. 2026); `remote_sync` s `version` na skutečný server; přerušený přenos a push v okně po Zastavit práci; Claude a Codex zároveň ve dvou projektech; vzdálené servery; šablony; chat v Claude; přetažení
  `.mcpb`; studený start jádra u Codexu; smazaný `vm/kernel` → karta o antiviru; Zastavit práci do 5 s; `linux.md` krit. 7;
  `projects.md` krit. 10; síť krit. 5, 7, 8, 9, 12; stejná adresa webu po aktualizaci.
- S účtem Jarka: záloha na GitHub, push, stažení, záloha nastavení a hesel, obnova.

## Vydání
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
