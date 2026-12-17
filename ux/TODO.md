# TODO – UX test (stav 17. 12. 2026)

Poslední testované sestavení: BoxMyBot 0.1.0 ze 17. 12.: Linux 12:27 UTC (1366×768 a 1920×1080, i tmavý režim), Windows setup.exe 12:41 UTC (900×670, 1366×768, 1920×1080). Průchod změn a ověření U-38 až U-46, ne celý průchod; ne každý krok v obou velikostech. Sestavení Linux 15:41 UTC a Windows setup.exe 15:55 UTC: jen nepovedená instalace (instalace-a-start S7); U-47 až U-57 v něm znovu neprověřené.

## Čeká na ostatní
- V panelu čeká na člověka schválení nálezů U-47 až U-57 a v druhé otázce U-58 a U-59. Schválené poslat `rust-desktop-implementer` a označit `odeslaný`.
- U-38 až U-46 jsou ověřené; až to člověk potvrdí, smazat je z `findings.md`.

## Virtuál
- Vedle BoxMyBot je nainstalovaná a běží i stará MCP Buddy, připojuje se k ní skutečný Claude. Povolení `web2` v ní zbyla po testu.
- BoxMyBot (setup.exe ze 17. 12. 15:55 UTC) je nainstalovaný a běží, ve složce `BoxMyBot` zůstaly zkušební projekty `uxnovy` a `uxweb`, ve Stažených souborech `boxmybot.mcpb`.

## Neprověřeno
- Selhání instalačního příkazu (`install.ps1`, `install.sh`): skripty nejsou v sestaveních a stahují z vydání, které ještě není. Nepodařená tichá aktualizace z appky. Převzetí záznamu na Linuxu ověřené jen s ručně vytvořeným souborem.
- Neúplně stažený instalátor spuštěný ručně ukáže anglické „NSIS Error“ bez kroku a kódu. Návod vede přes příkaz, který stažení ověřuje, proto ne nález.
- Odinstalace na Ubuntu s fungující a se zamčenou klíčenkou.
- Zastavení běžícího přenosu na server a odesílání na GitHub, nahrání vybrané verze na server, upozornění při smazání zálohovaného projektu (chybí testovací server a účet).
- Uložení záznamů: v kontejneru bez portálu tlačítko nic neudělá ani neřekne, ověřit na skutečném Ubuntu; zaznamy S2 (plný disk, chybějící právo). Hlášení opakované stejné chyby. Datum změn kolem půlnoci. Nabídka paměti na počítači s méně než 8 GB.
- Samotná doba ukončení na Linuxu (nový changelog slibuje pod sekundu); ve Windows skončila do 2 s po kliknutí.
- Odinstalace staré MCP Buddy vedle BoxMyBot. MCP Buddy jednou skončila půl minuty po startu BoxMyBot, příčina neznámá; při další instalaci 17. 12. (08:29 UTC) se to neopakovalo, minutu po startu běžely obě.
- Popisek ikony ve Windows s počtem připojených agentů (ve virtuálu se po najetí myší neukázal).
- „Otevírám…“ u výběru souboru šablony.
- Na čistém Ubuntu 26.04: ukládání tajemství do klíčenky, vestavěný prohlížeč, ikona, výběr složky, uložení rozšíření do Stažených souborů a instalace příkazem `install.sh`. Kontejner nemá D-Bus, portál, klíčenku ani internet a zakazuje sandbox prohlížeče.
- Nový návod se skutečným Claude a Codexem (text do pokynů projektu); ve Windows ověřené jen zobrazení návodu.
- Pád hned po startu (neobjevil se, cíleně nevyvolaný).

## Blokované
- GitHub S2–S5: chybí testovací účet a projekt. Šablony: chybí testovací zip. Vzdálený server: chybí testovací server.
- macOS: virtuál není nastavený.

## Pozor
- vm_run bez desktop=true běží jako SYSTEM: instalátor spouštět vždy s desktop=true. Dlouhé čekání v jednom vm_run zablokuje virtuál.
- Česká klávesnice ve VM komolí `vm_type` (`_` → `%`).
- Linux v kontejneru nemá správce oken: před klávesami zavolat `xdotool windowfocus`.
- Agenta jde nahradit skriptem přes `boxmybot-connect` (zprávy `initialize`, `tools/call`), bez Claude i Codexu.
- Náhradní agent musí po `initialize` poslat `notifications/initialized`, jinak ho okno neukáže jako připojeného.
- `vm_click` občas klik ztratí (moc rychlý), není to chyba appky. Klikat skriptem přes `vm_run desktop=true`: `SetCursorPos`, 300 ms, stisk, 90 ms, puštění. Velikost okna: `MoveWindow` na viditelné okno s názvem „BoxMyBot“ z `EnumWindows` (`MainWindowHandle` nefunguje).
