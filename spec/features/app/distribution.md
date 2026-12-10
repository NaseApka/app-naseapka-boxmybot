# Instalace, aktualizace a vydání

Appka zapíná volitelné schopnosti šablony: instalátor pro Windows (`platform/R2`), ikonu v oznamovací oblasti (`ui/R6`). Automatickou aktualizaci (`platform/R4`) zatím nezapíná, viz §Aktualizace. Linuxový balíček ze šablony slouží jen vývoji a testům, nevydává se (`platform/R1`).

## Balíček

K balíčku ze šablony přibývá spojka, QEMU, obraz Linuxu, Chromium, texty licencí všech cizích součástí včetně knihoven v Rustu (`constraints/R5`) a `THIRD_PARTY.md`. Ten u QEMU uvádí verzi, adresu převzatého sestavení a odkaz na oficiální zdrojový kód na GitHubu (`platform/R6`). Cizí části stahuje `package/prepare.sh` v pevné verzi s ověřením SHA-256; obraz Linuxu vzniká tamtéž z balíčků Alpine. Vše běží v CI soukromého repozitáře (`constraints/R1`). Staví se jen `x86_64` (`platform/R1`).

`LICENSE` je výchozí licence NašíApky ze šablony (`constraints/R2`).

Knihovny přeložené do programů appky nesmějí být pod GPL, LGPL ani jinou licencí, která by vyžadovala zveřejnit kód appky. Hlídá to automatická kontrola licencí v CI (např. `cargo deny`) podle výslovného seznamu povolených licencí. Samostatné programy pod GPL (QEMU, programy v obrazu Linuxu) smí být v balíčku vedle (`constraints/R5`).

## Požadavky na počítač (`platform/R11`)

Windows 10 (sestavení 17763 a novější) nebo 11, x86-64, 8 GB paměti, 4 jádra. V instalátoru šablony: `MIN_BUILD` 17763, `MIN_RAM_MB` 7000 (část počítačů s 8 GB hlásí méně), `MIN_CPUS` 4. Instalátor nesplněné vyjmenuje a nechá uživatele rozhodnout, zda pokračovat. Počítá logické procesory, takže dvoujádrový procesor se čtyřmi vlákny neohlásí (známý limit, patří do `doc/operations.md`).

## Aktualizace (`platform/R4`, `platform/R5`)

**Zdroj aktualizací je otevřený.** Repozitář je soukromý (`constraints/R1`) a aktualizace ze šablony umí číst jen vydání z veřejného. Dokud není určeno jinak, featura `auto-update` zůstává vypnutá, do appky se nedává žádný přístup k repozitáři a novější verze se instaluje instalátorem přes starou. Převod a zachování dat níže platí i pro ruční instalaci a implementuje se hned; text o potvrzení čeká na zdroj.

Nad rámec šablony: potvrzení upozorní na běžící příkazy na pozadí; Linux a Chromium se ukončí podle `runtime.md` §Ukončení. Po spuštění nové verze se propojení agentů obnoví. Formát `settings.yaml`, `projects.yaml`, `state.yaml` a datového disku nová verze převede; před převodem souborů uloží jejich kopii. Při neúspěchu převodu se appka nespustí nad poškozenými daty a chybu vysvětlí.

## Odinstalace (`platform/R13`)

Úklid appky (`cleanup::run`) nad rámec šablony provede **vždy**, bez ohledu na volbu „Smazat i moje data a nastavení“:

- smaže všechny položky appky v úložišti pověření: připojení GitHubu, tajemství projektů. Hledá je podle společné předpony názvu, ne podle `state.yaml`, aby nezbyly ani při poškozeném stavu;
- ukončí procesy spuštěné přesně z kopie spojky pro Codex (i z přejmenované staré) a kopii smaže;
- smaže profil AppContaineru;
- v `state.yaml`, pokud zůstává, vymaže `github_account` a `autostart_initialized` (nová instalace tak spouštění po přihlášení zase zapne). Poškozený nebo chybějící soubor úklidu nebrání.

Nastavení, disky Linuxu a domovy maže odinstalátor šablony jen s volbou a ukazuje jejich velikost. Složky projektů ani repozitáře na GitHubu se nemažou nikdy. Po nové instalaci se zachovanými daty fungují domovy, výjimky i nastavení; agenta, GitHub a tajemství uživatel zadá znovu.

Nastavení agentů appka nemění (`mcp/R2`). Odinstalátor proto na konci připomene, že propojení v Claude (rozšíření MCP Buddy) a Codexu (část `mcp_servers` v `config.toml`) si uživatel odebere sám; postup je i v návodu ke stažení. Bezpečné nastavení agentů doporučí ponechat.

## Podpis a SmartScreen (`platform/R3`, `platform/R7`)

Appka i instalátor jsou nepodepsané. Postup „Další informace“ → „Přesto spustit“ s obrázkem je v návodu ke stažení.

## Antivirus (`platform/R9`, `platform/R10`)

Pravděpodobná příčina je antivirus, když Windows spuštění součásti odmítne jako škodlivé nebo zakázané, nebo nainstalovaná součást chybí či se liší. Okno pak řekne, co se nespustilo, a nabídne Zkopírovat text pro AI: součást, antivirus hlášený Windows, umístění appky a žádost o postup, jak povolit jen MCP Buddy; výslovně nechce antivirus vypnout. Obecná verze je v návodu ke stažení. Kontrola s Defenderem ve výchozím nastavení je povinný bod seznamu před vydáním.

## Návod ke stažení

Obsah: kde vzít instalátor, k čemu appka je, požadavky na počítač, návod ke SmartScreenu s obrázkem, obecný text pro AI k antiviru, hranice odpovědnosti (`constraints/R4`). Umístění viz `TODO.md` (otevřené).

## Ruční kontrola před vydáním

Čistý Windows 10 a 11 pod běžným uživatelem, zapnutý Defender: instalace, první spuštění, propojení, první příkaz, snímek stránky, aktualizace z předchozí verze, odinstalace; měření paměti podle `platform/R8`. Před prvním školením navíc příprava se třemi lidmi do 30 minut (`success-criteria/R4`).

## Akceptační kritéria

1. Instalace a spuštění bez práv správce na obou systémech (`platform/R2`).
2. Po instalaci nové verze přes starou nastavení, výjimky, propojení, domovy i tajemství zůstanou (`platform/R5`). Jedno potvrzení v appce se ověří, až bude určen zdroj aktualizací (`platform/R4`).
3. Na počítači s 8 GB a 4 jádry platí limity paměti (`platform/R8`).
4. Aktualizace i odinstalace projdou při běžícím Linuxu a připojeném agentovi (`platform/R4`).
5. Po odinstalaci, s volbou i bez ní, není v úložišti pověření žádná položka appky, neběží žádný její proces včetně spojky pro Codex a neexistuje její spouštění po přihlášení (`platform/R13`).
6. Odinstalace bez smazání dat a nová instalace zachovají nastavení a domovy; se smazáním dat nezůstane nic v adresářích appky. Složky projektů jsou v obou případech beze změny (`platform/R13`).
7. Smazaný soubor QEMU vede k hlášce s textem pro AI, ne k obecné chybě (`platform/R10`).
