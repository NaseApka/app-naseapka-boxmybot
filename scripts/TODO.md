# TODO — rust-desktop-implementer (stav 2026-12-12)

Úplný seznam toho, co zbývá. Hotové věci tu nejsou; podrobnosti k hotovému v kódu, testech a `doc/mcp-buddy/`.

## Právě rozdělané
- Nové logo a ikony (z `.drop/2026-12-12-075349-*`): `assets/app.png` (výřez z banneru), lišta `normal`/`error`/`attention`,
  stav `attention` v jádru (přednost před `error`, `ui/R6`), banner v okně O aplikaci a v README. Nasadit do Windows VM a prohlédnout.
- Zkouška zpřístupnění webu (`publish_server`) s Jarkem ve Windows VM (přes spojku ověřeno 9:05: 200 na `localhost:6020`).
- Pád jádra po instalaci 12. 12. 9:01 (panika → 0x40000015, 1 s po startu), podruhé se nezopakoval. Přibyl `crash.log`
  v místních datech; při dalším pádu z něj zjistit místo. Okno, kterému spadlo jádro, se k novému nepřipojí a instalátor
  ho nechá běžet se starou chybou – navrhnout znovupřipojení (šablona?) a ukončení oken instalátorem.

## Generace `spec-3c6945ba` (povolení projektů, Zastavit práci) – rozpracovaná
Hotové: `ProjectGrant` a tokeny (`project_access`, `store`), `request_project` s čekáním 60 s, `pending`, 10 min ticha
po zamítnutí (`project_requests`), všechny nástroje s `token`, `list_projects` s `access`, vypršení po 7 dnech (při volání
a co hodinu), odebrání v okně ukončí projekt v Linuxu a zpřístupnění (`access.rs`, `Call::end_project`), smazání dat
projektu ruší povolení, karta žádosti a oddíl Povolené projekty v okně. Zastavit práci: `work_stopped` v `state.yaml`,
`user_stopped`, zamítnutí žádostí, vypnutí zpřístupnění a Linuxu, ikona `stopped`, menu Zastavit práci/Pokračovat, červené
tlačítko a přerušené příkazy v okně. Dokumentace (`mcp-interface`, `limitations`, `capabilities`, `connecting-agents`, README), changelog.
Zbývá:
- Tlačítko Zapnout git u upozornění „Bez gitu“ – až bude git v appce (`github/R12`).
- Zastavit práci: přerušit i běžící popředí příkazy (nejsou evidované; skončí s vypnutím Linuxu), přenosy a prohlížeč
  (zatím nejsou); položka menu má místo červeného textu červenou ikonku (Jarek odsouhlasil).
- Ověřit ve virtuálu hlášení antiviru (smazaný `vm/kernel` → karta s textem pro AI, `distribution.md` kritérium 9).
- Připojení projektu k jiné složce povolení přenáší samo (podle `project_id`) – test chybí.
- Ve Windows VM ověřit kritéria 2 (restart, odebrání do 1 s) a 11 z `ui.md` (do 5 s nic neběží).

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

## spec-ed873b7d (soulad složek a domovů, místo na disku)
Hotovo: `~/tmp` jako tmpfs 1 GB, `home_recreated`, mazání osiřelých uživatelů (při startu a každou minutu),
varování o chybějící složce s předvybranou přejmenovanou složkou (ověřeno ve virtuálu), velikosti domovů
a disku v okně, `fstrim` před vypnutím a zmenšení `data.qcow2` přes `qemu-img` po vypnutí.
Zbývá ověřit ve virtuálu: kritérium 7 v `features/sandbox/linux.md` (5 GB soubor, po vypnutí disk nejvýš
o 200 MB větší) a kritérium 10 v `projects.md` (Rozhodnout později a po restartu appky se varování ukáže znovu).
`get_environment` zatím neexistuje, příznak `home_recreated` nese jen odpověď nástroje.
