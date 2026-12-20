# TODO – UX test (stav 18. 12. 2026)

Poslední testované sestavení: BoxMyBot 0.1.0 ze 17. 12.: Linux 12:27 UTC (1366×768 a 1920×1080, i tmavý režim), Windows setup.exe 12:41 UTC (900×670, 1366×768, 1920×1080). Průchod změn a ověření U-38 až U-46, ne celý průchod; ne každý krok v obou velikostech. Sestavení Linux 15:41 UTC a Windows setup.exe 15:55 UTC: jen nepovedená instalace (instalace-a-start S7); U-47 až U-57 v něm znovu neprověřené.

## Vydání 0.1.0 (20. 12.)
- Pokyn vedoucího vydání: Mac se netestuje (nedostupný), plný průchod jen Windows a Linux; chybějící dmg nehlásit.
- Nový scénář web.md (obrázky, ikona, favicon, titulky, jazyky). Sestavený web v builds/site je zatím starý jednojazyčný; testovat až s kandidátem, kterého pošle vedoucí vydání.

## Osm jazyků (20. 12., build 0.0.3)
- Nový scénář jazyky.md. Linux 0.0.3, 1366×768: úvodní obrazovka v de, fr, pt (a pl spuštěno) i ja→en v pořádku (jazyky S1 část, S2).
- Zbývá: jazyky S1 (Nastavení, ikona, kontrola v každém jazyce, 800×600), S3 přepnutí v Nastavení, S4 instalátor a odinstalátor Windows (setup.exe 0.0.3) v češtině a jiném jazyce.

## Stav (19. 12. 2026, 08:40)
- Mac dmg 07:18 UTC (f9de4f44…) prošlý: šablony (4 neplatné zipy, licence, přidání 1.0.0), projekt ze šablony od agenta (žádost se šablonou, Nastavení ze šablony, soubory), Zastavit práci / Pokračovat, kontrola 9/9 včetně agenta, odinstalace s potvrzením a znovu instalace. U-65 až U-69 ověřené na Macu, žádný nový nález. Na Macu nainstalovaný dmg 07:18 (projekty mactest, macweb, uxmac50, agmac1, šablona 1.0.0).
- Mac: aktualizace na 1.1.0 (U-70 opraveno a ověřeno v dmg 07:47) a odebrání šablony prošly, agmac1 zůstal. Okno 1366×768 a zkratky s cmd se na pokyn člověka (19. 12.) netestují.
- Linux tar.xz 07:19: U-69 neověřen.
- Build 21:37–21:52 UTC: U-58, U-59 (Windows) a U-65 (Mac) ověřené. Šablony (sablony S3–S5) prošlé ve Windows, U-66 až U-68 ověřené v buildu 23:18 (Windows). U-48 až U-51 ověřené na Linuxu, Windows i Macu (U-58, U-59 se týkají jen instalátoru Windows). Mac: čistý start dmg 21:40 a kontrola 8/9 (agent nepřipojen). Zbývá: U-65 na Linuxu a instalace příkazem až po release; GitHub a vzdálený server až s účtem a serverem; čisté Ubuntu až s virtuálem (požadavek na platformu 509f7a2bdc4f).
- Windows virtuál: BoxMyBot 21:52 s projekty uxwin50, websablona, agentsablona; zipy šablon v Dokumentech.
- Linux 18:56 UTC: U-48, U-49, U-51 ověřené; U-50 ověřený i ve Windows (setup.exe 19:11 UTC, nainstalovaný ve virtuálu s projektem uxwin50). Changelog ab46b8c6: oprava U-65 – ověřit v dalším dmg (odinstalace na Macu i Linuxu).
- dmg 19:14 UTC (cb8fe575): U-62, U-63, U-64 ověřené. U-65 čeká na šablonu. Na Macu je nainstalovaný tento dmg (bez dat implementátora; jeho 0.1.1 je v ~/cml/boxmybot/impl-0.1.1-backup.app).
- Pokyn člověka: dnes jen macOS; nálezy poslat implementátorovi jednou zprávou.
- macOS (dmg 17:10 UTC, macOS 27.2.1): prošlé Nastavení, světlý a tmavý vzhled, náhled záznamů (U-61 ověřen), uložení záznamů (zrušené), návod Claude i Codex, Zastavit práci a Pokračovat, celá kontrola (9/9), O aplikaci, celá obrazovka, Ukončit z horní lišty (do 2 s, nic nezůstalo), spuštění z dmg (hláška). Nálezy U-62, U-63 a U-64 jsou odeslané. Úvodní obrazovka ověřena v izolovaném domově (~/cml/boxmybot/uxhome, smazán): obě volby, text pro AI s „macOS 27.2.1“, výběr složky, návod. S souhlasem člověka (18. 12.) ověřena i odinstalace z Nastavení (vše smazáno, projekty zůstaly; U-65 chybí potvrzení) a čistá instalace z dmg do ~/Applications. Implementátorova appka 0.1.1 je zálohovaná v ~/cml/boxmybot/impl-0.1.1-backup.app; data a propojení s Claude/Codexem jsou smazané. Ověřena i žádost agenta o projekt (pending, okno, Povolit) náhradním agentem. Changelog fefcbbdf slibuje opravu názvu (U-62), ověřit v dalším dmg.
- Na Macu neověřené: instalace příkazem na čistém Macu (instalační skript ve vydání není), příkaz agenta v Linuxu, okno 1366×768 (vm_window potřebuje System Events, appka nepodporuje skriptování oken, ve virtuálu chybí nástroj na tažení), klávesové zkratky s cmd (nástroj je neposílá ani Kalkulačce).
- Mac je vrácený do stavu před testem: běží implementátorova instance z `~/Applications/boxmybot.app`.

## Changelog 18. 12. (generace 272189c6, a4271975)
- Scénáře upravené: zastavit-praci S4, odinstalace S1, zadosti-agenta „Dva příkazy naráz“, instalace-a-start S8.
- Changelog 1c5a379f: instalace-a-start S7 krok 6 (znovuspuštění dosavadní verze po zrušené či nepovedené instalaci ve Windows, U-59). Projít je v příštím sestavení. Balíčky v `builds` jsou zatím ze 17. 12. a změny ještě neobsahují.

## Čeká na ostatní
- Linux 17. 12. 22:06 UTC: tar.gz je neúplný (U-60, odeslaný implementátorovi), proto neotestovaný. Binárka v adresáři vedle už má texty oprav U-51 a U-55, Windows setup.exe z 20:29 UTC je nemá. Ověření U-47 až U-59 začít, až přijdou úplné balíčky.
- U-47 až U-59 odeslané implementátorovi 17. 12.; v dalším sestavení je ověřit (U-58 a U-59: instalace-a-start S7).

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
- macOS: virtuál běží (18. 12.), ale v `builds` chybí dmg; implementátor požádán o sestavení.

## Pozor
- vm_run bez desktop=true běží jako SYSTEM: instalátor spouštět vždy s desktop=true. Dlouhé čekání v jednom vm_run zablokuje virtuál.
- Česká klávesnice ve VM komolí `vm_type` (`_` → `%`).
- Linux v kontejneru nemá správce oken: před klávesami zavolat `xdotool windowfocus`.
- Agenta jde nahradit skriptem přes `boxmybot-connect` (zprávy `initialize`, `tools/call`), bez Claude i Codexu.
- Náhradní agent musí po `initialize` poslat `notifications/initialized`, jinak ho okno neukáže jako připojeného.
- `vm_click` občas klik ztratí (moc rychlý), není to chyba appky. Klikat skriptem přes `vm_run desktop=true`: `SetCursorPos`, 300 ms, stisk, 90 ms, puštění. Velikost okna: `MoveWindow` na viditelné okno s názvem „BoxMyBot“ z `EnumWindows` (`MainWindowHandle` nefunguje).
