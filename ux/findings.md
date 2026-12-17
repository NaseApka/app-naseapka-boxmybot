# Nálezy UX testů

Naposledy testované sestavení: BoxMyBot 0.1.0 ze 17. 12. 2026 (Linux 08:16 UTC, SHA-256 f335742f…); Windows ze 16. 12. 2026 (setup.exe 23:04 UTC, SHA-256 4ea4080b…), instalace i ze 17. 12. 2026 (setup.exe 08:29 UTC, SHA-256 328a5f7e…). Další volné id: U-47.

## U-38 Karta projektu opakuje „Pracuje Claude“
Stav: odeslaný
Kde: hlavní okno, karta projektu, a záhlaví detailu projektu; Linux 1366×768 a 1920×1080, Windows 900×670 a 1920×1080
Problém: Když Claude pracuje ve dvou konverzacích, karta ukáže „Pracuje Claude · Pracuje ChatGPT/Codex · Pracuje Claude“. Uživatel nepozná, proč je tam Claude dvakrát, a s další konverzací řádek roste. Povolené projekty už stejného agenta slučují, karta ne.
Návrh: Každého agenta vypsat jednou, podle stejného jména jako v Povolených projektech: „Pracuje Claude · Pracuje ChatGPT/Codex“.

## U-39 „Pracuje Claude“ zůstává i po odpojení agenta a odebrání povolení
Stav: odeslaný
Kde: hlavní okno, karta projektu, Windows 1920×1080; po samotném Odebrat i záhlaví detailu projektu, Linux 1366×768
Problém: Uživatel klikne u Claude na Odebrat a agenti se odpojí. Ikona už připojené agenty neukazuje a počet připojených zmizel, karta projektu ale ještě po víc než minutě tvrdí „Pracuje Claude · Pracuje ChatGPT/Codex · Pracuje Claude“. Vypadá to, že odebrání nezabralo. Spec (`ui.md` §Stav práce na projektu) říká, že agent pracuje, jen dokud je jeho spojení otevřené, a že se okno změní do 2 sekund.
Návrh: Po odpojení agenta hned přejít na „Claude naposledy před …“. Totéž po Odebrat, protože agent bez povolení na projektu nepracuje (tento případ spec neuvádí).

## U-40 Po zavřené kontrole appka tvrdí, že běží příkazy agenta
Stav: odeslaný
Kde: Kontrola, že vše funguje, a Ukončit v nabídce ikony; Windows, okno 900×670
Problém: Spustím kontrolu a u kroku Běžný prohlížeč ji zavřu, aniž kliknu na Otevřít zkušební stránku. Když pak po 80 sekundách dám Ukončit, appka varuje „Na pozadí běží příkazy agenta (například webový server)“, i když žádný agent nic nespustil. Uživatel se lekne a neví, co běží. Nejspíš zůstal běžet zkušební webový server kontroly; pak by se nevypínal ani nečinný Linux.
Návrh: Zavřením kontroly ukončit všechno, co spustila. Ukončit se pak ptá jen kvůli skutečným příkazům agenta.

## U-41 Upozornění neřekne, že agent chce založit nový projekt
Stav: odeslaný
Kde: systémové upozornění, Windows 1920×1080
Problém: Agent žádá o založení projektu. Okno píše „Agent Claude žádá o založení projektu uxweb“, upozornění ale „Agent Claude žádá o přístup k projektu uxweb“. Uživatel z upozornění čeká existující projekt, který nezná.
Návrh: V upozornění použít stejnou větu jako v okně.

## U-42 Odinstalace připomene odebrání propojení dvakrát
Stav: odeslaný
Kde: odinstalátor, Windows 1920×1080, dialog na konci odinstalace a hned po něm závěrečná stránka „BoxMyBot je odinstalovaný“
Problém: Uživatel potvrdí dialog „Propojení v agentech si odeberte sami“ a na další stránce čte totéž jinými slovy. Dialog má přesnou cestu (Settings, Desktop app, Extensions; celá cesta ke `config.toml`), stránka jen obecný popis. Neví, jestli jde o další krok, a přesný postup už po potvrzení dialogu nevidí.
Návrh: Dialog vypustit a přesný postup z něj dát na závěrečnou stránku.

## U-43 Volba smazat data neřekne, co se stane s projekty
Stav: odeslaný
Kde: odinstalátor, stránka Uživatelská data, Windows 1920×1080
Problém: U volby „Smazat i moje data a nastavení (15,3 MB)“ není napsané, co všechno se smaže. Uživatel si pod „moje data“ představí i své projekty, a volby se zbytečně bojí. Že složky projektů zůstaly, se dozví až po odinstalaci.
Návrh: Pod volbu dopsat: „Smaže nastavení a Linux včetně všeho, co si v něm projekty uložily. Složky projektů s vašimi soubory zůstanou.“

## U-44 Texty pro Windows mluví o Macu a Ubuntu
Stav: odeslaný
Kde: úvodní obrazovka, text pro samostatný účet (Windows 900×670); Propojení: ChatGPT/Codex, krok 2 (Windows 1366×768)
Problém: Uživatel ve Windows čte „v PowerShellu (na Macu a Ubuntu v terminálu)“ a „Ctrl + A, na Macu Cmd + A“. Appka přitom ví, na jakém systému běží, a poznámka navíc netechnika jen zdržuje.
Návrh: Zobrazit jen pokyn pro systém, na kterém appka běží.

## U-45 Nedokončená odinstalace na Ubuntu se uživateli neohlásí
Stav: odeslaný
Kde: Nastavení, Odinstalovat BoxMyBot; Linux 1366×768 a 1920×1080, klíčenka systému neběží (stejnou chybu appka hlásí i pro zamčenou, tu jsem nezkoušel)
Problém: Uživatel potvrdí Odinstalovat, okno hned zmizí a vypadá to, že je hotovo. Úklid ale skončil na chybě klíčenky, kterou appka vypsala jen do terminálu („Odinstalace se nepovedla: Klíčenka systému neběží nebo je zamčená…“). Uživatel se nedozví, že uložené přihlašovací údaje mohly v počítači zůstat, přestože dialog slíbil, že se smažou vždy. Bez volby smazat data zbyla i kopie spojky (`~/.local/share/boxmybot/connector/`) a v `state.yaml` `autostart_initialized: true`, takže po nové instalaci je „Spouštět po přihlášení“ vypnuté. Spec (`macos.md` §Odinstalace, platí i pro Ubuntu) říká: „Selže-li krok, zbytek se dokončí a okno řekne, co zbylo a kde.“
Návrh: Po chybě klíčenky dokončit ostatní kroky úklidu a před zavřením ukázat v okně, co zbylo a co s tím: „BoxMyBot je odinstalovaný, ale uložená hesla se nepodařilo smazat, protože je klíčenka zamčená. Smažete je v aplikaci Hesla a klíče.“

## U-46 „Domovy projektů“ v dialogu odinstalace
Stav: odeslaný
Kde: Nastavení, Odinstalovat BoxMyBot, Linux 1366×768 a 1920×1080
Problém: Volba zní „Smazat nastavení, Linux a domovy projektů (zabírá 15 MB)“. Netechnik neví, co je domov projektu, a snadno si ho splete se složkou projektu, která se nemaže.
Návrh: „Smazat i nastavení a Linux včetně všeho, co si v něm projekty uložily (15 MB)“. Stejná slova jako ve Windows podle U-43.
