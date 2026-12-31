# Doplňky (Prohlížeč)

Platforma: Linux (Ubuntu 26.04, virtuál `ubuntu` kvůli internetu a KVM) a Windows. Agenta nahrazuje skript přes `boxmybot-connect`. Velikosti okna 1366×768 a 1920×1080.

## S1 Čerstvá instalace bez doplňků
Pokrývá: addons/R1, addons/R3
1. Po čisté instalaci otevřu Nastavení → Doplňky.

Očekávám: Prohlížeč je „nenainstalovaný“, s názvem a popisem v jazyce appky, tlačítko Nainstalovat; v balíčku ani v Linuxu není Chromium.

## S2 Agent potřebuje prohlížeč – instalace
Spustit při: src/addons.rs, src/addon_service.rs, src/browser*.rs, src/tools.rs, src/linux.rs, src/store.rs, package/vm/, package/image-debian.lock, src/repair.rs, src/background.rs, src/backend.rs, src/app.rs
Pokrývá: addons/R2, browser/R7, ui/R6
1. Agent zavolá `take_screenshot`; druhý agent v jiném projektu hned po něm.
2. Přečtu žádost nahoře v hlavním okně a kliknu Nainstalovat.
3. Agent volání opakuje, dokud nedostane snímek.

Očekávám: jedna žádost (druhé volání se připojí), text říká který agent, v kterém projektu, jaký doplněk a k čemu; ikona v `attention` a systémové upozornění; po Nainstalovat „Pracuji na tom. Chvilku počkejte…“, pak „Hotovo“; agent do 30 s dostane snímek nebo `addon_preparing` bez příznaku chyby; snímek stránky s českým textem má správnou diakritiku.

## S3 Odmítnutí – appka se znovu neptá
Pokrývá: addons/R2
1. Bez doplňku agent zavolá `take_screenshot`, kliknu Odmítnout.
2. Agent volá znovu, pak jiný projekt, pak po restartu appky.
3. V Nastavení doplněk nainstaluji a agent zavolá znovu.

Očekávám: po Odmítnout `addon_denied` s radou o Nastavení; každé další volání vrátí hned stejnou chybu bez nové žádosti, i v jiném projektu a po restartu; po instalaci z Nastavení snímek funguje.

## S4 Instalace a odinstalace v Nastavení
Spustit při: src/addons.rs, src/addon_service.rs, src/browser*.rs, src/linux_sizes.rs, src/linux.rs, src/store.rs, src/app.rs, package/vm/, package/image-debian.lock, src/repair.rs, src/backend.rs, src/profiles_ui.rs
Pokrývá: addons/R3, sandbox/R13
1. V Nastavení kliknu Nainstalovat; během instalace otevřu znovu Nastavení.
2. Po dokončení zkontroluji stav a velikost, vypnu Linux a zkontroluji, že velikost je vidět i tak.
3. Kliknu Odinstalovat a vypnu Linux.
4. Instalaci zkusím bez internetu a ve stavu Zastavit práci.

Očekávám: stavy instaluje se → nainstalovaný s velikostí; místo se vrátí po vypnutí Linuxu; bez internetu důvod a Zkusit znovu, agent `addon_install_failed`; ve stavu Zastavit práci tlačítka neaktivní s vysvětlením.

## S5 Diagnostika doplňků
Pokrývá: addons/R4, ui/R5
1. Spustím Zkontrolovat, že vše funguje bez doplňku a s ním.

Očekávám: bez doplňku krok Prohlížeč „přeskočeno – není nainstalovaný“ s radou; s ním ho ověří; doplněk ve stavu selhalo je chyba s radou nainstalovat znovu.

## S6 Linux na Debianu
Pokrývá: sandbox/R1, sandbox/R4, sandbox/R5
1. Agent spustí `cat /etc/os-release`, běžný příkaz a `install_package` běžného balíčku.

Očekávám: Linux je Debian; příkazy i instalace balíčku fungují jako dřív, rychlost srovnatelná s 0.1.1.

## S7 Balíčky agenta po restartu a po aktualizaci
Pokrývá: changelog 0.2.0 „Linux je teď Debian“, sandbox/R5
1. Agent nainstaluje balíček `install_package`, vypnu a zapnu Linux, agent ho spustí.
2. Aktualizuji BoxMyBot na novější sestavení a agent balíček spustí znovu.

Očekávám: po restartu Linuxu balíček zůstane; po aktualizaci agent dostane srozumitelnou chybu (balíček chybí) a po novém `install_package` funguje.

## S8 Prohlížeč skončí před snímkem
Pokrývá: changelog 0.2.0 „Srozumitelnější chyba vestavěného prohlížeče“, browser/R7
1. S nainstalovaným doplňkem agent zavolá `take_screenshot` stránky, která prohlížeč shodí.

Očekávám: agent dostane chybu s kódem, radou a posledními řádky výstupu prohlížeče, ne obecné „selhalo“; hlavní okno zůstane použitelné.

## S9 Linux nečekaně skončí během instalace doplňku
Spustit při: src/addons.rs, src/addon_service.rs, src/repair.rs, src/linux.rs, src/vm_process.rs, src/store.rs, package/vm/, package/image-debian.lock, src/main.rs, src/health.rs, src/background.rs
Pokrývá: changelog 0.3.0 „Pád Linuxu během instalace doplňku se už neukazuje jako chyba“, addons/R3
1. Spustím instalaci Prohlížeče a během ní násilně ukončím QEMU (Linux skončí).
2. Přečtu okno žádosti / Nastavení → Doplňky a kliknu Nainstalovat znovu.

Očekávám: okno říká, že instalaci přerušilo neočekávané ukončení Linuxu (ne chyba repozitáře), nabídne Nainstalovat znovu a druhá instalace doběhne.
