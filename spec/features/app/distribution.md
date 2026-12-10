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

## Odinstalace

Úklid appky (`cleanup::run`) nad rámec šablony:

| Co | Kdy |
|---|---|
| profil AppContaineru | vždy |
| `autostart_initialized` v `state.yaml` | vždy, aby nová instalace spouštění po přihlášení zase zapnula |
| všechny položky appky v úložišti pověření (tokeny, tajemství, GitHub) | jen s volbou „Smazat i moje data“ |

Disky Linuxu maže s daty odinstalátor šablony. Kořenový adresář s projekty se nemaže nikdy. Nastavení agentů appka nemění (`mcp/R2`); odinstalace proto nechá propojení v Claude a Codexu a návod ke stažení popíše, jak ho odebrat.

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
5. Odinstalace bez smazání dat a nová instalace zachovají propojení, domovy i tajemství; se smazáním dat nezůstane žádná položka appky v úložišti pověření ani v místních datech.
6. Smazaný soubor QEMU vede k hlášce s textem pro AI, ne k obecné chybě (`platform/R10`).
