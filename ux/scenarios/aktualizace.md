# Aktualizace a ukončení

Platforma: Linux (Ubuntu 26.04) a Windows. Výchozí stav: nainstalovaná předchozí verze s projektem, nainstalovaným Prohlížečem a balíčkem od agenta. Převzetí dat a nastavení ze starší verze se neověřuje (FACTS.md: produkční verze zatím není, starý stav lze zahodit); ověřuje se jen, že aktualizace proběhne, appka se spustí a nespadne kvůli starým datům.

## S1 Ukončení před aktualizací a potvrzení běžící práce
Pokrývá: platform/R4, platform/R19
1. Agent spustí příkaz na pozadí a druhý agent je připojený. Spustím aktualizaci (z appky; ve Windows i ručně spuštěným instalátorem).
2. V dotazu kliknu Zrušit; pak aktualizaci spustím znovu a potvrdím.
3. Během aktualizace agent volá nástroj.

Očekávám: appka řekne, že běží příkaz na pozadí, a zeptá se, jestli skončit; Zrušit nechá vše beze změny (příkaz běží dál); po potvrzení se příkaz ukončí, Linux vypne a ve chvíli změny souborů neběží žádný proces appky, QEMU ani prohlížeče; agent dostane `app_updating` s radou zkusit za chvíli, ne obecnou chybu; bez běžícího příkazu se appka neptá.

## S2 Výměna systémové části Linuxu
Spustit při: src/update.rs, src/installation.rs, src/repair.rs, src/linux.rs, src/vm_process.rs, src/store.rs, src/tools.rs, src/browser*.rs, installer/, package/vm/, package/image-debian.lock, src/main.rs, src/addons.rs, src/addon_service.rs, src/resume.rs, src/health.rs
Pokrývá: sandbox/R16, addons/R2
1. Po aktualizaci agent zavolá `take_screenshot` a spustí program z balíčku, který si dřív nainstaloval.
2. V Nastavení se podívám na stav Prohlížeče během prvního startu Linuxu.

Očekávám: Prohlížeč se doinstaluje sám bez dotazu („instaluje se“ → nainstalovaný), snímek funguje; balíček od agenta v systému není a agent si o něj řekne znovu; domov projektu je beze změny; propojení agenta funguje bez nového propojení.

## S3 Ukončení před odinstalací
Pokrývá: platform/R13, platform/R19, changelog „Potvrzení běžící práce před instalací“
1. Agent spustí příkaz na pozadí. Odinstaluji (Windows odinstalátor, Ubuntu Nastavení), jednou Zrušit, podruhé potvrdím.

Očekávám: jako S1; po odinstalaci neběží žádný proces appky, QEMU ani Chromia.

## S4 Chromium na Ubuntu 26.04
Pokrývá: browser/R7, addons/R1
Platforma: virtuál `ubuntu` (čistý, s internetem a KVM).
1. Nainstaluji Prohlížeč, agent udělá snímek stránky s českým textem a stav stránky; zopakuji bez KVM, pokud jde.

Očekávám: snímek i stav stránky fungují, text má diakritiku; paměť celé appky během snímku do 1 GB.
