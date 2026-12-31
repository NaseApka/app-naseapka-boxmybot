# Odinstalace

## S1 Odinstalace bez smazání dat
Spustit při: installer/windows.nsi, src/cleanup.rs, src/uninstall_report.rs, src/installation.rs, src/cli.rs, src/main.rs, src/autostart.rs, src/tray.rs, src/vault.rs, src/store.rs, src/vm_process.rs, src/agent_setup.rs, src/events.rs
Pokrývá: platform/R13
1. Odinstaluji přes Nastavení Windows → Aplikace.

Očekávám: volba „Smazat i moje data a nastavení“ s velikostí dat; poslední stránka odinstalátoru vypadá jako ostatní kroky (žádný starý obrázek, changelog „Konec odinstalace bez starého obrázku“) a obsahuje připomenutí odebrat propojení v Claude a Codexu; neběží žádný proces; složky projektů zůstanou.

## S2 Odinstalace se smazáním dat
Spustit při: installer/windows.nsi, src/cleanup.rs, src/uninstall_report.rs, src/installation.rs, src/cli.rs, src/main.rs, src/autostart.rs, src/tray.rs, src/vault.rs, src/store.rs, src/vm_process.rs, src/agent_setup.rs, src/events.rs
Pokrývá: platform/R13
1. Spustím odinstalaci a zaškrtnu „Smazat i moje data a nastavení“.
2. Po dokončení appku znovu nainstaluji.

Očekávám: u volby je velikost dat a srozumitelně napsané, co se smaže a že složky projektů zůstanou; připomenutí o propojení v agentech přijde jednou; složky dat appky i program zmizí, složka projektů zůstane; nová instalace začne úvodní obrazovkou.

## S3 Odinstalace na Ubuntu z Nastavení
Spustit při: installer/install.sh, src/cleanup.rs, src/installation.rs, src/uninstall_report.rs, src/running_work.rs, src/closing.rs, src/linux.rs, src/vault.rs, src/app.rs, src/autostart.rs, src/tray.rs, src/vm_process.rs, src/agent_setup.rs, src/store.rs, src/main.rs
Pokrývá: platform/R13, changelog „Srozumitelnější odinstalace na Ubuntu“
1. Agent spustí příkaz na pozadí. Otevřu Nastavení a kliknu Odinstalovat BoxMyBot.
2. Přečtu dialog, zruším ho klávesou Esc, otevřu znovu a odinstaluji bez smazání dat.
3. Appku znovu nainstaluji, podívám se na projekty a Nastavení a odinstaluji ji se smazáním dat.

Očekávám: dialog ukáže velikost dat, varuje před běžícím příkazem (bez něj ne) a řekne, že složky projektů a zálohy zůstanou a propojení si odeberu sám; volba smazat data není zaškrtnutá; po odinstalaci neběží žádný proces a zmizí program, položka v seznamu aplikací, spouštění po přihlášení i kopie spojky; po nové instalaci jsou projekty zpět a „Spouštět po přihlášení“ je zapnuté; se smazáním dat zbude jen složka projektů.

## S4 Odinstalace na Ubuntu s nedostupnou klíčenkou
Spustit při: installer/install.sh, src/cleanup.rs, src/installation.rs, src/uninstall_report.rs, src/vault.rs, src/background.rs, src/main.rs, src/store.rs
Pokrývá: platform/R13
1. Klíčenka systému je zamčená nebo neběží. Odinstaluji appku z Nastavení.

Očekávám: ostatní úklid se dokončí a okno řekne, co zbylo a jak to smazat; nezůstanou ani záznamy o činnosti (`logs/`).
