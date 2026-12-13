# Texty appky (SPEC.md §Překlady). Klíče jsou stabilní, mění se jen znění.

language-name = Čeština

# Okno
close = Zavřít

# Složka pro projekty
root-title = Složka pro vaše projekty
root-intro = Agent bude pracovat jen s touto složkou. Každá její podsložka je jeden projekt.
root-chosen = Vybraná složka:
root-becomes-projects = Tyto podsložky se stanou projekty a agent k nim získá přístup:
root-use = Použít tuto složku
root-choose = Vybrat jinou složku
root-change = Změnit
root-change-note = Data projektů z dosavadní složky zůstanou uložená. Po návratu k ní budou zase platit.
root-cancel = Zpět
root-retry = Zkusit znovu
root-open = Otevřít složku
root-open-failed = Složku nejde otevřít: { $reason }
root-label = Složka pro projekty:
root-lost = Složka pro projekty není dostupná, agent teď s projekty nemůže pracovat.
root-overlaps-app = Tuto složku nejde použít, protože jsou v ní i soubory MCP Buddy a agent by mohl změnit jejich nastavení. Vyberte samostatnou složku jen pro projekty.
root-network = Složku na síti nejde použít, protože v ní nefunguje koš ani sledování změn. Vyberte složku na tomto počítači.
root-not-folder = Tohle není složka. Vyberte složku na tomto počítači.
root-unavailable = Složka není dostupná ({ $reason }). Zkontrolujte, že existuje a že do ní máte přístup.

# Projekty
projects = Projekty
projects-empty = Zatím tu není žádný projekt. Projekt je podsložka této složky: založte ji ve Windows, nebo o to požádejte agenta.
projects-duplicate = { $path }: složka „{ $name }“ je uvedená dvakrát (liší se jen velikostí písmen)

projects-not-full-path = { $path }: místo „{ $name }“ musí být úplná cesta ke složce projektu
project-attach-changed = Složky se mezitím změnily. Vyberte složku znovu.

# O aplikaci
about = O aplikaci
about-version = Verze { $version }
about-author = Vytvořila NašeApka
about-news = Co je nového
about-no-news = Zatím žádné změny
change-new = Novinka
change-improvement = Vylepšení
change-change = Změna
change-fix = Oprava

# Nastavení
settings = Nastavení
settings-theme = Vzhled:
theme-system = Podle systému
theme-light = Světlý
theme-dark = Tmavý
settings-language = Jazyk:
language-system = Podle systému
settings-update-check = Kontrolovat aktualizace
settings-autostart = Spouštět po přihlášení
settings-uninstall = Odinstalovat…

# Odinstalace z okna (Linux a macOS)
uninstall-title = Odinstalovat { $app }
uninstall-text = Appka se ukončí a odstraní z počítače.
uninstall-delete-data = Smazat i moje data a nastavení
uninstall-confirm = Odinstalovat
uninstall-cancel = Zrušit
uninstall-failed = Odinstalace se nepovedla: { $reason }
uninstall-not-installed = Appka není nainstalovaná na obvyklém místě.

# Aktualizace
update-available = Je k dispozici verze { $version }
update-install = Aktualizovat
update-download = Stáhnout
update-failed = Aktualizace selhala: { $reason }
update-checksum-mismatch = kontrolní součet nesouhlasí (čekáno { $expected }, staženo { $actual })
update-size-mismatch = velikost nesouhlasí (čekáno { $expected } B, staženo { $actual } B)
update-bad-signature = podpis vydání nesouhlasí s klíčem NašíApky
update-wrong-app = popis vydání patří jiné appce ({ $app })
update-bad-package = popis vydání má neplatný balíček { $name }
update-not-supported = na tomhle systému se appka sama neaktualizuje
update-installer-failed = instalátor nejde spustit: { $reason }
update-replace-failed = novou verzi nejde nainstalovat, zůstává předchozí: { $reason }

# Ikona a běh na pozadí
tray-open = Otevřít
tray-quit = Ukončit
tray-error = { $app } – něco nefunguje
tray-stopped = { $app } – práce zastavena
tray-stop-work = Zastavit práci
tray-resume = Pokračovat
stop-work = Zastavit práci
resume-work = Pokračovat
work-stopped = Práce je zastavená. Agenti nemohou nic dělat a Linux je vypnutý, dokud nestisknete Pokračovat.
work-stopped-nothing = Žádný příkaz na pozadí neběžel.
work-stopped-command = Přerušeno v projektu { $project }: { $command } (běželo { $minutes } min)
tray-attention = { $app } – čeká na vás žádost
notice-still-running = Appka běží dál v oznamovací oblasti. Ukončíte ji z nabídky ikony.
notice-still-running-linux = Appka běží dál na pozadí. Ukončíte ji tlačítkem Ukončit v okně nebo z nabídky ikony, pokud ji plocha zobrazuje.
window-quit = Ukončit
notice-window-failed = Okno se nepodařilo otevřít.
notice-project-request = Agent { $client } žádá o přístup k projektu { $project }. Povolíte ho, nebo zamítnete v okně MCP Buddy.
project-request-open = Agent { $client } žádá o přístup k projektu { $project }
project-request-create = Agent { $client } žádá o založení projektu { $project }
grants = Povolené projekty
grants-empty = Žádný agent zatím nemá povolený projekt. Agent o projekt požádá sám a vy ho povolíte tady v okně.
grant-line = { $project } – { $client }, povoleno { $granted }, naposledy použito { $used }, vyprší za { $days ->
    [one] { $days } den
    [few] { $days } dny
   *[other] { $days } dní
}
grant-revoke = Odebrat
notice-domain-request = Agent v projektu { $project } žádá o přístup k adrese na internetu. Povolíte ho, nebo zamítnete v okně MCP Buddy.
core-lost = Appka na pozadí přestala běžet.
core-connection-failed = Spojení s appkou na pozadí selhalo: { $reason }
core-not-responding = Běžící appka neodpovídá: { $reason }
core-still-running = Běžící appka se neukončila včas.
core-pipe-failed = Spojení pro okno nejde otevřít: { $reason }
core-icon-failed = Ikonu v oznamovací oblasti nejde zobrazit: { $reason }
window-already-open = Okno appky už je otevřené.
window-failed = Okno se nepodařilo otevřít: { $reason }
autostart-read-failed = Spouštění po přihlášení nejde zjistit: { $reason }
autostart-write-failed = Spouštění po přihlášení nejde změnit: { $reason }

# Příkazová řádka
cli-unknown-argument = Neznámý argument: { $argument }
cli-no-background = Běh na pozadí tahle appka na této platformě nemá.
cli-cleanup-only = --delete-data patří jen k --uninstall a --uninstall-cleanup, --report jen k --uninstall-cleanup

# Soubory
lock-failed = Zámek { $path } nejde použít: { $reason }
home-not-found = Nepodařilo se zjistit domovský adresář uživatele.
directory-failed = Nepodařilo se založit adresář { $path }: { $reason }
settings-invalid = Nastavení appky je poškozené, proto se nespustila. Opravte soubor { $path }, nebo ho smažte a složku pro projekty vyberte znovu. Podrobnosti: { $reason }
settings-read-failed = Nastavení { $path } nejde přečíst: { $reason }
settings-write-failed = Nastavení { $path } nejde uložit: { $reason }

# Tajemství projektu
secret-invalid-name = Jméno smí obsahovat jen velká písmena bez diakritiky, číslice a podtržítko a nesmí začínat číslicí.
secret-reserved-name = Toto jméno používá appka pro nastavení prostředí. Zvolte jiné.
secret-too-short = Hodnota musí mít aspoň 4 znaky, kratší nejde ve výstupu bezpečně skrýt.
secret-too-long = Hodnota je příliš dlouhá. Vejde se nejvýš 2 560 bajtů (písmeno s diakritikou zabírá dva).
secret-invalid-value = Hodnota obsahuje nepovolený znak.

# Místní MCP server a spojka
mcp-failed = MCP server nejde spustit: { $reason }
mcp-tool-failed = Nástroj selhal kvůli chybě v appce.
mcp-stop-timeout = rozdělaná volání neskončila včas
connector-not-running = { $app } neběží. Spusťte ji a zkuste to znovu.
connector-interrupted = Spojení s { $app } se přerušilo. Volání mohlo proběhnout, před opakováním ověřte výsledek.
connector-unsupported = Spojka { $connector } je pro tuto verzi appky ({ $app }) nepoužitelná. Připravte propojení znovu podle návodu v okně appky.
connector-session-lost = Nová verze appky nepokračuje v původní relaci. Restartujte agenta.

# Připojení agenti
agents = Agenti
agents-empty = Zatím se žádný agent nepřipojil.
agent-seen = { $name }: naposledy se připojil { $when }
ago-now = právě teď
ago-minutes = před { $count } min
ago-hours = před { $count } h
ago-days = { $count ->
    [1] před 1 dnem
   *[other] před { $count } dny
}

request-title = Agent žádá o přístup k adrese na internetu
request-project = Projekt: { $project }
request-address = { $domain } · { $protocol } · port { $port }
request-reason = Agent to zdůvodnil takto:
request-wildcard = Hvězdička povolí všechny adresy končící na .{ $base }, ale ne { $base } samotnou.
request-risk-data = Na povolenou adresu může agent odeslat data z projektu.
request-risk-ssh = Povolení přenosu souborů přes SSH dovolí i spouštět příkazy na tom serveru, pokud je server dovolí.
request-risk-tcp = U jiného spojení TCP appka nepozná, co se jím přenáší.
request-risk-uploads = Na tyto adresy může nahrávat obsah kdokoli; agent odtud může stáhnout cokoli, co tam někdo nahrál.
request-set = Adresa patří do sady { $set }: { $hosts }
request-allow = Povolit
request-deny = Zamítnout
request-allow-set = Povolit celou sadu { $set }
settings-ui-mode = Režim okna:
ui-mode-beginner = začátečnický
ui-mode-advanced = pokročilý
detail-back = Zpět na projekty
detail-file-invalid = Soubor projects.yaml má chybu, platí jeho poslední správná verze: { $reason }
detail-published = Zpřístupněné adresy
detail-published-none = Agent zatím nezpřístupnil žádný web.
detail-open-risk = Stránku vytvořil agent; povolené adresy se na ni ve vašem prohlížeči nevztahují.
detail-open = Otevřít
detail-unpublish = Vypnout
detail-port-occupied = Stálý port { $port } je obsazený jiným programem. Web je dočasně na jiné adrese.
detail-exceptions = Povolené adresy nad výchozí seznam
detail-exceptions-none = Zatím žádné povolené adresy.
detail-from-agent = navrhl agent
detail-remove = Odebrat
detail-domain-hint = například example.com
detail-add = Přidat
detail-domain-address = Zadejte jen doménu: { $domain }
detail-domain-ip = Adresu číslem povolit nejde, zadejte jméno, například example.com.
detail-domain-invalid = Neplatná doména. Zadejte jméno jako example.com nebo *.example.com.
detail-wildcard-protocol = Hvězdičku jde použít jen u protokolů https a http.
detail-port-invalid = Port musí být číslo 1 až 65535; u protokolu tcp je povinný.
detail-sets = Sady adres
detail-set-newer = Nová verze sady. Přibude: { $added }. Ubude: { $removed }.
detail-set-accept = Přijmout novou verzi
detail-blocked = Zablokovaná spojení (zaškrtnutím povolit)
detail-blocked-none = Zatím žádná zablokovaná spojení.
detail-blocked-allow = Povolit
detail-default-list = Výchozí seznam (platí pro všechny projekty)
detail-open-file = Otevřít konfigurační soubor
reason-not-allowed = doména není povolená
reason-protocol-not-allowed = doména je povolená jen pro jiný protokol nebo port
reason-local-network = vede do místní sítě; povolit jde jen zadáním přesného jména
reason-this-computer = adresa tohoto počítače není dostupná nikdy
reason-address-without-name = spojení na adresu bez jména
detail-no-git = Soubory tohoto projektu nejsou chráněné. Co agent přepíše nebo smaže, nejde v MCP Buddy vrátit. Do projektu dávejte kopie, ne jediné originály, a zapněte ukládání verzí.
detail-grants = Povolení agentů
detail-grants-empty = Žádný agent tento projekt povolený nemá.
antivirus-blocked = Linux se nespustil: systém nepustil část MCP Buddy ({ $component }). Nejspíš ji zablokoval antivirus.
antivirus-copy = Zkopírovat text pro AI
antivirus-copied = Text je ve schránce. Vložte ho do Claude nebo jiného AI asistenta.
antivirus-unknown = systém žádný nehlásí
antivirus-sha-unknown = nepodařilo se zjistit, najdete ho v popisu vydání
antivirus-ai-text =
    Pomoz mi prosím s aplikací MCP Buddy od NašíApky. Systém nespustil jednu její součást, nejspíš ji zablokoval antivirus.

    Součást: { $component }
    Co systém hlásí: { $reason }
    Antivirus: { $antivirus }
    Složka aplikace: { $folder }
    Verze aplikace: { $version }
    Vydání na GitHubu: { $release }
    Zveřejněný otisk SHA-256 souboru: { $sha }

    Popiš mi krok za krokem:
    1. Jak ověřím, že soubor na disku má přesně tento zveřejněný otisk SHA-256 (pokud soubor chybí, jak ho obnovím přeinstalováním).
    2. Teprve když otisk sedí: jak v mém antiviru povolím jen složku aplikace MCP Buddy, nic dalšího.
    3. Jak výrobci antiviru nahlásím planý poplach.
    Antivirus nechci vypínat, prosím nevypínat ho ani dočasně.
missing-title = Složka projektu nenalezena
missing-text = Složka projektu { $project } zmizela. MCP Buddy nic nesmazal a práci agentů na projektu ukončil.
missing-path = Původní umístění: { $path }
missing-attach-new = Připojit k nové složce { $folder }
missing-attach-other = Vybrat jinou složku…
missing-no-free = V kořenovém adresáři není žádná složka bez vlastních dat.
missing-deleted = Složku jsem smazal(a)
missing-continue = Pokračovat
missing-will-return = Vrátím složku na místo
missing-later = Rozhodnout později
missing-delete-confirm = Opravdu natrvalo smazat data projektu { $project }? Smažou se nastavení a povolení v MCP Buddy a domov a uživatel projektu v Linuxu. Záloha na GitHubu zůstane.
missing-delete-yes = Ano, smazat data
missing-delete-back = Zpět
missing-row = { $project } – složka nenalezena
missing-delete-data = Smazat data
linux-disk-size = Disk Linuxu zabírá v počítači { $size } (zjištěno { $when }).
detail-home-size = Místo v Linuxu: domov projektu zabírá { $size } (zjištěno { $when }).
