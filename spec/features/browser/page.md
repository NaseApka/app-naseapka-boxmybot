# Snímek a stav stránky

Prohlížeč je doplněk `browser` (`browser/R7`, `features/app/addons.md`): Chromium z balíčku Debianu `chromium` nainstalované do Linuxu až na žádost. Běží **uvnitř Linuxu**, ne na počítači uživatele (`browser/R1`), bez okna (`--headless`). Bez nainstalovaného doplňku `take_screenshot` ani `get_page_status` nic nespustí a postupují podle `features/app/addons.md` §Žádost agenta. Pro každé volání se spustí nový proces s prázdným dočasným profilem a hned po výsledku skončí včetně profilu (`browser/R5`); připojený profil projektu se pro tyto dva nástroje nepoužívá. V Linuxu běží nejvýš jeden prohlížeč a během ručního okna vracejí `browser/in_use_by_user` (`features/browser/control.md` §Jeden prohlížeč v Linuxu, §Ruční okno). Profily, ruční okno a ovládání agentem popisuje `features/browser/control.md`.

## Spuštění a izolace (`browser/R1`, `browser/R6`, `sandbox/R3`, `network/R14`)

Obsah stránky je nedůvěryhodný.

- **Kdo a kde.** Jádro spouští Chromium řídicím spojením (`runtime.md` §Spojení jádra s Linuxem) pevně daným skriptem obrazu `browser-run`. Ten ho pustí v síťovém jmenném prostoru zvoleného projektu pod samostatným uživatelem Linuxu `bmb-browser` bez práv roota, ne pod uživatelem projektu. Domov projektu a `~/project` mají práva jen pro uživatele projektu, takže prohlížeč soubory projektu nečte ani nemění; agent se k procesu prohlížeče nedostane (jiný uživatel). Profil, cache a dočasné soubory jsou v novém adresáři na `tmpfs` vlastněném `bmb-browser` (`TMPDIR`, `HOME` a `XDG_*` ukazují do něj), který skript po konci smaže.
- **Síť.** V síťovém prostoru projektu platí pro každý proces kromě loopbacku pravidla brány `netgate` (`features/network/domains.md` §Cesta do internetu), i pro `bmb-browser`. Veškerý provoz prohlížeče, stránka, obrázky, skripty i WebSockety, proto jde jen přes kontrolu v jádru se stejnými povoleními projektu jako příkazy, bez nastavení proxy a bez výjimek. `localhost` je loopback síťového prostoru projektu, takže dosáhne jen na servery tohoto projektu; servery jiných projektů a tento počítač jsou z Linuxu nedosažitelné (`sandbox/R3`). Zablokované spojení se zapíše mezi zamítnutá u tohoto projektu (`network/R10`). Chromium má navíc vypnuté QUIC, DNS přes HTTPS, WebRTC mimo proxy, stahování a rozšíření; místní soubory (`file://`) neotevře.
- **Vlastní ochrana Chromia** (`browser/R6`). Chromium běží s plným vlastním sandboxem (jmenné prostory uživatele a seccomp-bpf), nikdy s `--no-sandbox` ani `--disable-namespace-sandbox`. Jádro Linuxu v obrazu má povolené neprivilegované jmenné prostory uživatele, které sandbox potřebuje (`features/sandbox/linux.md` §Obraz). Nespustí-li se sandbox, Chromium skončí a agent dostane chybu `browser/sandbox_unavailable` (§Předčasné ukončení Chromia).
- **Ovládání.** DevTools protokol jde rourou (`--remote-debugging-pipe`): `browser-run` napojí popisovače 3 a 4 Chromia na vstup a výstup kanálu SSH, ze kterého ho jádro spustilo. Chromium nenaslouchá na žádném portu; agent ani stránka k ovládacímu kanálu přístup nemají.
- **Výsledek.** PNG dostane jádro přes DevTools a zapíše ho spojením projektu jako uživatel projektu do `~/tmp/screenshots/` (`browser/R2`). Jádro výsledek z Linuxu kontroluje jako ostatní nedůvěryhodná data (`runtime.md` §Hranice důvěry): PNG musí mít platnou hlavičku a rozměry v mezích níže.
- **Konec.** Po výsledku, chybě, překročení času i Zastavit práci (`ui/R14`) jádro zavře kanál a `browser-run` ukončí celou skupinu procesů Chromia (vlastní cgroup) a smaže profil; skončí-li nečekaně spojení s jádrem, totéž udělá sám. Vypnutím Linuxu skončí vše (`browser/R5`).

## Nástroje

- Adresu určuje `port` v projektu a `path` (výchozí `/`); jinou stránku otevřít nejde. Server nemusí být zpřístupněný.
- Šířku stránky volí agent parametrem `device` u `take_screenshot` i `get_page_status` (`browser/R4`): `desktop` (výchozí, 1280 × 800) a `mobile` (390 × 844, hustota pixelů 3, dotykové ovládání a identifikace mobilního prohlížeče). `width` a `height` volbu přepíšou, rozsah 320–3840 × 240–2160.
- Čeká se na načtení a 500 ms klidu sítě, nejvýš 30 s; potom se použije aktuální stav a výsledek uvede, že se stránka ještě načítala.
- `take_screenshot`: viditelná část, nebo celá délka (`full_page`, do 16 000 px; delší se ořízne a výsledek to řekne) (`browser/R4`). PNG se uloží do `~/tmp/screenshots/`; odpověď obsahuje jen cestu a rozměry (`browser/R2`).
- `get_page_status`: stav HTTP, titulek, chyby a varování konzole, neošetřené výjimky a odmítnuté Promise se zdrojem a řádkem, neúspěšné požadavky a zablokované domény, jako text (`browser/R3`).
- `read_file` u obrázku z těchto nástrojů vrátí obrázek, aby ho agent mohl vidět (`browser/R2`); platí pro PNG a JPEG do 5 MB.

## Předčasné ukončení Chromia

Skončí-li Chromium dřív, než vrátí výsledek, `take_screenshot` i `get_page_status` vrátí agentovi srozumitelnou chybu s kódem:

- obecně `browser/exited_early` s návratovým kódem nebo signálem;
- u rozpoznaného stavu přesnější kód s radou; zatím `browser/sandbox_unavailable`, když stderr Chromia obsahuje „No usable sandbox“ (`browser/R6`). Další rozpoznané stavy přibývají jen se zápisem sem.

Chyba vrácená agentovi obsahuje navíc posledních nejvýš 20 řádků, nejvýš 4 KB, stderr Chromia z tohoto spuštění. Chromium běží v Linuxu, takže stderr neobsahuje cesty ani jméno uživatele počítače; tajemství se maskují podle `features/sandbox/commands.md` §Maskování. Agent tak u neznámé chyby hned vidí, co se stalo, a podpora se to dozví od uživatele z rozhovoru. Do záznamu se tento text nezapisuje: událost `browser/process_ended` nese jen kód příčiny (`cause`), návratový kód a signál (`features/app/logging.md` §Co se nezapisuje).

## Akceptační kritéria

1. Snímek ukazuje obsah vytvořený JavaScriptem (`browser/R1`).
2. Stránka s chybou skriptu ji vrátí v `get_page_status` bez pořízení snímku (`browser/R3`).
3. Po volání, i neúspěšném, neběží proces Chromia a nezůstane profil (`browser/R5`).
4. Stránka s pravidlem CSS pro úzkou obrazovku ho na `mobile` použije, na `desktop` ne; totéž hlásí `get_page_status` (`browser/R4`).
5. Stránka nenačte nepovolenou doménu (obrázek, skript, WebSocket, přesměrování ani přímou IP adresu), server jiného projektu, port tohoto počítače ani `file://`; zablokovaná doména je v seznamu zablokovaných spojení tohoto projektu; povolená doména se načte (`browser/R1`, `network/R14`, `success-criteria/R2`).
6. Automatický test: Chromium, které skončí hned po startu, dá agentovi kód `browser/exited_early` s návratovým kódem a koncem stderr; záznam obsahuje `browser/process_ended` s kódem příčiny a návratovým kódem, ale žádný text stderr (`logging/R2`).
7. Automatický test: stderr s „No usable sandbox“ vrátí kód `browser/sandbox_unavailable` s radou.
8. Automatický test v Linuxu: proces prohlížeče běží jako `bmb-browser` se zapnutým sandboxem Chromia (procesy stránek v jiném jmenném prostoru uživatele a se seccomp), nepřečte soubor v domově ani v `~/project` projektu a žádný jeho proces nenaslouchá na síťovém portu (`browser/R6`, `sandbox/R3`).
9. Bez nainstalovaného doplňku `take_screenshot` i `get_page_status` postupují podle `features/app/addons.md` §Žádost agenta a Chromium nespustí (`browser/R7`).
