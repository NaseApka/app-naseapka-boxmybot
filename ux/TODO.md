# TODO – UX test (stav 17. 12. 2026)

Poslední testované sestavení: BoxMyBot 0.1.0, Linux ze 17. 12. 08:16 UTC (jen odinstalace, 1366×768 a 1920×1080), Windows setup.exe ze 16. 12. 23:04 UTC (900×670, 1366×768 a 1920×1080), setup.exe ze 17. 12. 08:29 UTC jen instalace přes starší verzi, otevření okna a ukončení (900×670). Průchod změn (přejmenování), 17. 12. doplněná odinstalace se smazáním dat, čistá instalace a první spuštění ve Windows; ne celý průchod.

## Čeká na ostatní
- U-38 až U-46 odeslané implementátorovi 17. 12.; po novém sestavení ověřit.

## Virtuál
- Vedle BoxMyBot je nainstalovaná a běží i stará MCP Buddy, připojuje se k ní skutečný Claude. Povolení `web2` v ní zbyla po testu.
- BoxMyBot je čistě nainstalovaný, ukončený, agent nepropojený. Ve složce `BoxMyBot` zůstal zkušební projekt `uxweb` a ve Stažených souborech `boxmybot.mcpb`.

## Neprověřeno
- Odinstalace na Ubuntu s fungující klíčenkou (zmizí kopie spojky a `autostart_initialized`?) a se zamčenou.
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
- `vm_click` občas klik ztratí (moc rychlý), není to chyba appky. Klikat skriptem přes `vm_run desktop=true`: `SetCursorPos`, 300 ms, stisk, 90 ms, puštění. Velikost okna: `MoveWindow` na viditelné okno s názvem „BoxMyBot“ z `EnumWindows` (`MainWindowHandle` nefunguje).
