# TODO – UX test (přerušeno 21. 12. 2026)

Trvalé pokyny člověka jsou v pokyny.md – číst před každým testem (hlavně: u dalšího RC jen ověřit opravy odeslaných nálezů, ostré vydání netestovat; Shrek obrázek nehlásit; Windows VM je rychlý).

## Hotovo
- Kandidát 0.1.0-rc.2: průchod Linux + Windows, výsledek poslán vedoucímu vydání (303687f84073). Nálezy U-71, U-72, U-74 až U-82, U-83, U-91 ověřené; U-82, U-83, U-91 člověk potvrdil a jsou smazané. U-84 trvalá výjimka.
- Odeslaných nálezů není žádný.

## Rozpracované
- Ve findings.md zůstávají nálezy ve stavu „ověřeno“ (U-47 až U-81) bez výslovného potvrzení člověkem ke smazání.
- Neprovedeno v rc.2 (na pokyn člověka už se netestuje): Windows instalace S5 zbytek, S7, záznamy S2, šablony S1, S2, S5, aktualizace/odebrání šablony, hlavní okno S5–S7, jazyky S2, žádosti agenta, web S5; Linux žádost se šablonou, Ablehnen, záznamy S2.
- Ve virtuálu Windows běží appka uživatele cml (po měření restartovaná, pruh „unerwartet beendet“ způsobil test). Windows uživatele cml jsou německy.

## Další krok
- Až přijde další kandidát: jen ověřit opravy případných odeslaných nálezů (teď žádné) a výsledek ohlásit app-release-lead. Linux spouštět s čistým jádrem (viz Pozor).
- Požádat člověka o potvrzení smazání „ověřeno“ nálezů U-47 až U-81.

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
- macOS: pokyn vedoucího vydání – Mac se pro 0.1.0 netestuje.

## Pozor
- Před každým startem appky na Linuxu zkontrolovat `pgrep -af boxmybot` a staré jádro (`boxmybot --background`) ukončit (`boxmybot --quit`) – přežívá ukončené sezení ui-shot a drží starou klíčenku (příčina U-82 podle implementátora).
- vm_run bez desktop=true běží jako SYSTEM: instalátor spouštět vždy s desktop=true. Dlouhé čekání v jednom vm_run zablokuje virtuál.
- Česká klávesnice ve VM komolí `vm_type` (`_` → `%`).
- ui-shot má správce oken, portál a odemčenou klíčenku; klíčenka je ale jen na jedno sezení. Nová verze ui-shot (necommitnutá v app-naseapka-aibox, 21. 12.) má `ui-shot --keep --keyring-dir <cesta>` – až bude v kontejneru, použít ji a ověřit trvání tajemství po restartu (U-82), pak uzavřít požadavek a6e0aea25bfd. 22. 12. už v kontejneru je; ověření trvání tajemství čeká na tok, který tajemství ukládá (GitHub/server – chybí testovací účet). Před klávesami `xdotool windowfocus`.
- Agenta jde nahradit skriptem přes `boxmybot-connect` (zprávy `initialize`, `tools/call`), bez Claude i Codexu.
- Náhradní agent musí po `initialize` poslat `notifications/initialized`, jinak ho okno neukáže jako připojeného.
- `vm_click` občas klik ztratí (moc rychlý), není to chyba appky. Klikat skriptem přes `vm_run desktop=true`: `SetCursorPos`, 300 ms, stisk, 90 ms, puštění. Velikost okna: `MoveWindow` na viditelné okno s názvem „BoxMyBot“ z `EnumWindows` (`MainWindowHandle` nefunguje).
