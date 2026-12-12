# TODO — rust-desktop-implementer (stav 2026-12-12)

Úplný seznam toho, co zbývá. Hotové věci tu nejsou; podrobnosti k hotovému v kódu, testech a `doc/mcp-buddy/`.

## Právě rozdělané
- Nové logo a ikony (z `.drop/2026-12-12-075349-*`): `assets/app.png` (výřez z banneru), lišta `normal`/`error`/`attention`,
  stav `attention` v jádru (přednost před `error`, `ui/R6`), banner v okně O aplikaci a v README. Nasadit do Windows VM a prohlédnout.
- Zkouška zpřístupnění webu (`publish_server`) s Jarkem ve Windows VM.

## 1. Síť (`features/network/*`) – dokončení
- Kritéria k ověření: 5 (ssh, sftp, lftp, git přes SSH na skutečný server), 7 (WebSocket hodinu bez provozu),
  8 (sto blokací bez dotazu – test na úrovni `Core`), 9 (ruční úprava `projects.yaml` – test), 12.
- Sada npm ověřit `npm install` (v obrazu není Node), sada GitHub i pro `ghcr.io`.
- `projects.yaml` s BOM z Poznámkového bloku.
- Smazání projektu: zrušit žádosti (`cancel_project`) a zpřístupnění (`unpublish_project`).
- Zpřístupnění: obsazený stálý port s názvem programu (`src/win32`), návrat z dočasné adresy na stálou,
  kritérium 1 (stejná adresa po aktualizaci) ve VM.
- Vestavěný prohlížeč: `take_screenshot`, `get_page_status` s `device`.
- Úklid: zbytky `proxy_policy`, které brána nepoužívá; `doc/operations.md` doplnit o bránu.

## 2. Okno a jádro
- Stav práce na projektu `ui/R13` (`ProjectActivity`, značka připojení na ikoně, „Připojení agenti: N“) – `spec-667552f1`.
- Úvodní obrazovka `ui/R11` (`account_choice`, `--separate-account`, `first_run_switches`).
- Návod k propojení agentů v okně (`.mcpb`, text pro Codex a Claude, kopie spojky).
- Chybějící projekty (Připojit, Smazat data), upozornění na riziko v detailu.
- Linux v okně: stav, chyba startu, „Vypnout Linux“ v nabídce ikony, potvrzení při běžících příkazech, paměť v Nastavení.
- Ukončení Linuxu do 4 s, `--test` s konzolí (`spec-7feb1c6b`).
- Konec projektu při zmizení složky / změně kořene, `pending_home_removals`, obnova prostředí.
- `cleanup::run` vždy (kopie spojky, `github_account`), připomenutí odebrání propojení v odinstalátoru.

## 3. Linux
- Tajemství do příkazů (`Command::secrets`, uložení jako bajty UTF-8), maskování i staré hodnoty.
- Šifrovaný swap, hláška při nedostatku paměti, čas po uspání, `install_package`, sledování změn z Windows.
- Obraz: ImageMagick (HEIC/JPEG/PNG/WebP), `exiftool`, `tools.yaml` pro `instructions` (`mcp/R16`); zamknout verze Alpine.
- Git: globální konfigurace jen pro `~/project`, autor `MCP Buddy user` (`github/R12`), pravidla o cizích repozitářích (`github/R13`).
- Rychlost souborů ve Windows (`ProjectFs::resolve`), počet procesorů emulátoru – změřit na skutečném počítači.
- Cesta k disku se znaky mimo kódovou stránku Windows.

## 4. Větší funkce ze specifikace (neimplementované)
- Změny, stavy a verze (`features/github/changes.md`, nástroje git).
- Vzdálené servery SFTP/FTPS (`features/remote/files.md`).
- Šablony projektů (`features/templates/templates.md`).
- Záloha nastavení s více zálohami (`features/backup/settings.md`, `backup/R7`, `spec-71321823`).
- Souběh Claude a Codexu ověřit (`mcp/R9`, kritérium 8).

## 5. Balíček a vydání
- Windows na ARM (obraz `aarch64`, QEMU pro `aarch64`).
- Archiv zdrojů GPL (`sources-<verze>.tar`, `package/release-files.sh`), `THIRD_PARTY.md` s licencemi.
- Návod ke stažení v `README.md` (`spec-7f0e3afa`).
- Člověk: veřejný repozitář, neměnná vydání, `RELEASE_SIGNING_KEY` v prostředí `release`; první vydání a ověření aktualizace.
- Mac a Ubuntu čekají na šablonu.

## 6. Ověřit ve Windows (člověk nebo VM)
- Windows 10, Defender, skutečný počítač, junction a 8.3 cesty, síťové cesty, paměť s otevřeným oknem.
- Postupy z `doc/mcp-buddy/` nikdo neprošel.
- Zkouška rychlosti s webem chovatele holubů (Claude i Codex) – po prohlížeči.

## Čeká na člověka
- Poslat editorovi požadavků doplnění `platform/R3` o podpisu QEMU? (ano/ne)
- Požadavek na architekturu `8ce33751d1a2` (spolehlivost `vm_put`).
- Generace `spec-*` od `spec-f8bb2c02` nepotvrzené, dokud z nich něco zbývá.

## Poznámky k prostředí
- Emulátor pro testy: `BUDDY_VM=$SCRATCH/vm` (kopie `dist/prebuilt/vm-x86_64` + alpinové QEMU přes ld-musl).
- Windows VM: instalátor `vm_put` bez `path`, zkopírovat na `C:` a porovnat SHA-256; text vkládat schránkou (česká klávesnice).
  Projekty v `C:\Users\jarek\buddy-test\projekty`. Claude po nové verzi potřebuje novou konverzaci.
- `cargo audit`/`cargo deny` nejsou v image.
