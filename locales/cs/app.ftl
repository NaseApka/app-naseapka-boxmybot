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
picker-opening = Otevírám…
root-default = Použít výchozí složku
root-change = Změnit
root-change-note = Data projektů z dosavadní složky zůstanou uložená. Po návratu k ní budou zase platit.
root-cancel = Zpět
root-retry = Zkusit znovu
root-open = Otevřít složku
root-open-failed = Složku nejde otevřít: { $reason }
root-label = Složka pro projekty:
root-lost = Složka pro projekty není dostupná, agent teď s projekty nemůže pracovat.
root-overlaps-app = Tuto složku nejde použít, protože jsou v ní i soubory BoxMyBot a agent by mohl změnit jejich nastavení. Vyberte samostatnou složku jen pro projekty.
root-network = Složku na síti nejde použít, protože v ní nefunguje koš ani sledování změn. Vyberte složku na tomto počítači.
root-not-folder = Tohle není složka. Vyberte složku na tomto počítači.
root-unavailable = Složka není dostupná ({ $reason }). Zkontrolujte, že existuje a že do ní máte přístup.

# Projekty
projects = Projekty
projects-empty = Zatím tu není žádný projekt. Projekt je podsložka této složky: založte ji v počítači, nebo o to požádejte agenta.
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
settings-repair = Opravit appku…
settings-autostart = Spouštět po přihlášení
settings-uninstall = Odinstalovat BoxMyBot

# Odinstalace z okna (Linux a macOS)
uninstall-title = Odinstalovat { $app }
uninstall-text = Appka se ukončí a odstraní z počítače. Uložené přihlašovací údaje a tajemství se smažou vždy.
uninstall-commands-run = Na pozadí běží příkazy agenta (například webový server). Odinstalací skončí.
uninstall-delete-data = Smazat i nastavení a Linux včetně všeho, co si v něm projekty uložily ({ $size })
uninstall-kept = Složky projektů a zálohy na GitHubu zůstanou.
uninstall-agents = Propojení v agentech si odeberte sami: v Claude rozšíření BoxMyBot, v Codexu část [mcp_servers.boxmybot] v souboru config.toml.
uninstall-trash = Samotné přesunutí appky do koše data ani přihlašovací údaje nesmaže.
uninstall-confirm = Odinstalovat
technical-detail = Technický detail
uninstall-left = BoxMyBot je odinstalovaný, něco ale v počítači zůstalo. Složky projektů jsou beze změny.
uninstall-left-passwords = Uložená hesla a tajemství se nepodařilo smazat, protože klíčenka systému neběží nebo je zamčená. Smažete je v aplikaci Hesla a klíče, jejich název začíná na boxmybot/.
uninstall-left-passwords-macos = Uložená hesla a tajemství se nepodařilo smazat, protože klíčenka systému není dostupná. Smažete je v aplikaci Klíčenka.
uninstall-left-other = Zůstalo: { $item }
uninstall-failed = Odinstalace se nepovedla: { $reason }
uninstall-ok = OK
uninstall-done = { $app } je odinstalovaný.
uninstall-data-kept = Nastavení a data zůstala, smažete je novou instalací a odinstalací se zaškrtnutím.
# Co dalšího po odinstalaci zůstalo, vlastní věta appky; prázdné = nic.
uninstall-done-note = Složky projektů zůstaly beze změny. Propojení v agentech odeberte v nich: v Claude rozšíření BoxMyBot, v Codexu část [mcp_servers.boxmybot] v souboru config.toml.
misplaced = Takto se BoxMyBot spustit nedá. Nainstalujte ho příkazem z návodu na stránce appky a spusťte ho ze složky Aplikace.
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
update-repair-unavailable = tuto verzi pro tento počítač už nejde stáhnout
repair-title = Opravit { $app }?
repair-text = Appka znovu stáhne a nainstaluje svou verzi. Nastavení a data zůstanou.
repair-confirm = Opravit
repair-failed = Oprava selhala: { $reason }
repair-needs-update = Opravit jde jen nejnovější verzi. Aktualizujte na verzi { $version }, tím se appka i opraví.
update-replace-failed = novou verzi nejde nainstalovat, zůstává předchozí: { $reason }

# Ikona a běh na pozadí
tray-open = Otevřít
tray-quit = Ukončit

# Nabídka okna na macOS
menu-about = O aplikaci { $app }
menu-hide = Skrýt { $app }
menu-hide-others = Skrýt ostatní
menu-show-all = Zobrazit vše
menu-close-window = Zavřít okno
menu-quit = Ukončit { $app }
tray-error = { $app } – něco nefunguje
tray-stopped = { $app } – práce zastavena
tray-stop-work = Zastavit práci
tray-resume = Pokračovat
stop-work = Zastavit práci
resume-work = Pokračovat
work-stopped = Práce je zastavená. Agenti nemohou nic dělat a Linux je vypnutý, dokud nestisknete Pokračovat.
work-stopped-nothing = Nic právě neběželo.
work-stopped-transfer = Přerušený přenos v projektu { $project }: { $command } (přeneseno souborů: { $files }, { $size }). Cíl může být neúplný.
work-stopped-push = Přerušené odesílání v projektu { $project }: { $command } (odesláno { $size }). Záloha může být neúplná.
work-stopped-command = Přerušeno v projektu { $project }: { $command } (běželo { $time })
ran-seconds = { $count } s
ran-minutes = { $count } min
tray-attention = { $app } – čeká na vás žádost
notice-still-running = Appka běží dál v oznamovací oblasti. Ukončíte ji z nabídky ikony.
notice-still-running-macos = Appka běží dál v horní liště. Ukončíte ji z nabídky ikony.
notice-still-running-linux = Appka běží dál na pozadí. Ukončíte ji tlačítkem Ukončit v okně nebo z nabídky ikony, pokud ji plocha zobrazuje.
window-quit = Ukončit
notice-window-failed = Okno se nepodařilo otevřít.
notice-project-request = { $request }. Povolíte, nebo zamítnete v okně BoxMyBot.
project-request-open = Agent { $client } žádá o přístup k projektu { $project }
project-request-create = Agent { $client } žádá o založení projektu { $project }
project-request-create-template = Agent { $client } žádá o založení projektu { $project } ze šablony { $template }
grants = Povolené projekty
grants-empty = Žádný agent zatím nemá povolený projekt. Agent o projekt požádá sám a vy ho povolíte tady v okně.
grant-line = { $project } – { $client }{ $count ->
    [1] { "" }
   *[other] , { $count } povolení
}, povoleno { $granted }, naposledy použito { $used }, vyprší za { $days ->
    [one] { $days } den
    [few] { $days } dny
   *[other] { $days } dní
}
grant-revoke = Odebrat
notice-domain-request = Agent v projektu { $project } žádá o přístup k adrese na internetu. Povolíte ho, nebo zamítnete v okně BoxMyBot.
core-lost = Appka na pozadí přestala běžet.
core-lost-advice = Klikněte na Spustit znovu; když se to opakuje, restartujte počítač.
core-restart = Spustit znovu
core-connection-failed = Spojení s appkou na pozadí selhalo: { $reason }
core-not-responding = Běžící appka neodpovídá: { $reason }
previous-version-still-running = Předchozí verze appky se do minuty neukončila. Ukončete ji a spusťte appku znovu.
core-still-running = Běžící appka se neukončila včas.
core-pipe-failed = Spojení pro okno nejde otevřít: { $reason }
core-icon-failed = Ikonu appky nejde zobrazit: { $reason }
window-already-open = Okno appky už je otevřené.
starting-title = BoxMyBot se spouští…
starting-step-check-data = Kontroluji data appky
starting-step-clean-up = Uklízím po přerušené práci
starting-step-services = Spouštím Linux a propojení s agentem
starting-antivirus = První spuštění po aktualizaci může trvat několik minut, protože antivirus kontroluje nové soubory. Nemusíte nic dělat.
starting-slow = Start trvá déle než obvykle. Nemusíte nic dělat.
starting-failed-title = BoxMyBot se nepodařilo spustit
starting-failed-text = Appka teď nefunguje a agent se k ní nepřipojí. Zavřete okno a spusťte BoxMyBot znovu.
starting-failed-detail = Technický detail
window-failed = Okno se nepodařilo otevřít: { $reason }
autostart-read-failed = Spouštění po přihlášení nejde zjistit: { $reason }
autostart-write-failed = Spouštění po přihlášení nejde změnit: { $reason }
notifications-cleanup-failed = Registraci odesílatele upozornění se nepodařilo smazat: { $reason }

# Příkazová řádka
cli-unknown-argument = Neznámý argument: { $argument }
cli-no-background = Běh na pozadí tahle appka na této platformě nemá.
cli-confirm-only = --confirm patří jen k --quit
cli-cleanup-only = --delete-data patří jen k --uninstall a --uninstall-cleanup, --report jen k --uninstall-cleanup

# Soubory
lock-failed = Zámek { $path } nejde použít: { $reason }
home-not-found = Nepodařilo se zjistit domovský adresář uživatele.
directory-failed = Nepodařilo se založit adresář { $path }: { $reason }
settings-invalid = Nastavení appky je poškozené, proto se nespustila. Opravte soubor { $path }, nebo ho smažte a složku pro projekty vyberte znovu. Podrobnosti: { $reason }
settings-read-failed = Nastavení { $path } nejde přečíst: { $reason }
settings-write-failed = Nastavení { $path } nejde uložit: { $reason }
quit-confirm-title = Ukončit { $app }?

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

# Návod k propojení agentů
agent-setup-open = Propojit agenta
agent-setup-choice = Propojení s agentem
agent-setup-choice-text = Kterého agenta chcete propojit? Můžete oba.
agent-setup-terminal = Návod platí pro aplikaci Claude Desktop (chat i záložku Code) a pro ChatGPT/Codex. Claude Code v terminálu nepokrývá.
agent-setup-title = Propojení: { $agent }
agent-setup-next = Pokračovat
agent-setup-back = Zpět
agent-setup-skip = Přeskočit
agent-setup-done = Hotovo
agent-setup-step = { $number }. { $text }
agent-setup-author = NašeApka
agent-setup-extension = Práce agenta s vašimi projekty přes BoxMyBot: soubory, příkazy v odděleném Linuxu a prohlížeč.
agent-setup-claude-extension = Nainstalujte rozšíření
agent-setup-claude-extension-text = Appka uloží rozšíření boxmybot.mcpb do Stažených souborů a ukáže vám ho. Soubor neotevírejte, nainstalujte ho v Claude podle kroků níže.
agent-setup-save-extension = Uložit rozšíření
agent-setup-extension-saved = Uloženo: { $path }
agent-setup-install-settings = V Claude klikněte vlevo dole na své jméno a vyberte Settings.
agent-setup-install-extensions = Vyberte Desktop app, potom Extensions a Advanced settings.
agent-setup-install-file = Klikněte na Install extension, ve Stažených souborech vyberte boxmybot.mcpb a klikněte na Preview.
agent-setup-install-confirm = Klikněte na Install a v dalším okně potvrďte Install.
agent-setup-extension-not-shown = Rozšíření je uložené v { $path }, ale nepodařilo se ho ukázat ve složce. ({ $reason })
agent-setup-codex-copy = Zkopírujte blok nastavení
agent-setup-codex-copy-text = Blok obsahuje jen propojení s BoxMyBot; ostatní volby v souboru zůstanou, jak je máte.
agent-setup-copy = Zkopírovat
agent-setup-copied = Zkopírováno
agent-setup-paste = Vložte text do souboru nastavení
agent-setup-paste-text = Otevřete soubor (chybí-li, založte ho), vložte blok na jeho konec a uložte. Appka do souboru sama nezapisuje.
agent-setup-paste-notepad = Nabídne-li Poznámkový blok vytvoření souboru, zvolte Ano.
agent-setup-open-file = Otevřít soubor
agent-setup-file-missing = Soubor { $path } zatím neexistuje. Spusťte nejdřív agenta, nebo soubor založte v textovém editoru a vložte do něj zkopírovaný text.
agent-setup-restart = Restartujte agenta
agent-setup-restart-text = { $agent } úplně ukončete, i z ikony vedle hodin, a znovu ho spusťte. Pak ho požádejte: „Vypiš mi projekty v BoxMyBot.“
agent-setup-waiting = Čeká se na připojení
agent-setup-late = { $agent } se zatím nepřipojil. Zkontrolujte, že jste prošli všechny kroky, a agenta úplně ukončete a znovu spusťte.
agent-setup-again = Zkusit znovu
agent-setup-connected = Propojeno: { $agent }, naposledy { $when }
agent-setup-other = Připojil se { $agent } ({ $when }). Tohoto agenta appka nezná.
agent-setup-know = Co je dobré vědět
agent-setup-know-project = Na začátku chatu agent požádá o projekt. Žádost povolíte nebo zamítnete v okně BoxMyBot a povolení můžete kdykoli odebrat.
agent-setup-know-tools = Agent se může ptát, jestli smí použít nástroje BoxMyBot. Ty povolte.
agent-setup-know-outside = BoxMyBot hlídá jen to, co agent dělá přes něj. Co smí jinak, se nastavuje přímo v agentovi.
agent-setup-know-liability = Za následky toho, co agentovi sami povolíte, BoxMyBot neručí.
agent-setup-remove-claude = Propojení zrušíte v Claude: Settings, Desktop app, Extensions, BoxMyBot, Uninstall.
agent-setup-remove-codex = Propojení zrušíte smazáním části [mcp_servers.boxmybot] ze souboru nastavení.
instructions-title = Text do pokynů projektu v Claude nebo ChatGPT (nepovinné)
instructions-text = V tomto projektu pracuj přes BoxMyBot, projekt { $project }.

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
detail-init-git = Zapnout git
detail-no-git = Soubory tohoto projektu nejsou chráněné. Co agent přepíše nebo smaže, nejde v BoxMyBot vrátit. Do projektu dávejte kopie, ne jediné originály, a zapněte ukládání verzí.
detail-secrets = Tajemství
detail-secrets-warning = Agent může tato tajemství získat, protože je dostávají jeho příkazy. Ukládejte jen údaje s omezeným oprávněním, které jde snadno zneplatnit.
detail-secrets-empty = Projekt zatím nemá žádné tajemství.
detail-secrets-hint = Příkazy projektu dostanou tajemství jako proměnnou prostředí se stejným jménem. Po uložení se hodnota už nezobrazí, jde jen nahradit nebo smazat. Změna platí pro nově spuštěné příkazy.
secret-name = Jméno
secret-value = Hodnota
secret-save = Uložit tajemství
secret-replace = Nahradit
secret-delete = Smazat
secrets-unavailable = Úložiště hesel systému není dostupné, tajemství nejde uložit ani předat příkazům.
secrets-unavailable-linux = Úložiště hesel systému není dostupné, tajemství nejde uložit ani předat příkazům. Odemkněte klíčenku v aplikaci Hesla a klíče, případně se odhlaste a znovu přihlaste. Potom znovu otevřete tento projekt.
secrets-read-failed = Tajemství se nepodařilo načíst z úložiště hesel: { $reason }
detail-grants = Povolení agentů
detail-grants-empty = Žádný agent tento projekt povolený nemá.
antivirus-blocked = Linux se nespustil: systém nepustil část BoxMyBot ({ $component }). Nejspíš ji zablokoval antivirus.
installation-incomplete = Linux se nespustil: v instalaci BoxMyBot chybí { $component }. Instalace je neúplná, nainstalujte BoxMyBot znovu.
antivirus-copy = Zkopírovat text pro AI
antivirus-copied = Text je ve schránce. Vložte ho do Claude nebo jiného AI asistenta.
antivirus-unknown = systém žádný nehlásí
antivirus-sha-unknown = nepodařilo se zjistit, najdete ho v popisu vydání
antivirus-ai-text =
    Pomoz mi prosím s aplikací BoxMyBot od NašíApky. Systém nespustil jednu její součást, nejspíš ji zablokoval antivirus.

    Součást: { $component }
    Co systém hlásí: { $reason }
    Antivirus: { $antivirus }
    Složka aplikace: { $folder }
    Verze aplikace: { $version }
    Vydání na GitHubu: { $release }
    Zveřejněný otisk SHA-256 souboru: { $sha }

    Popiš mi krok za krokem:
    1. Jak ověřím, že soubor na disku má přesně tento zveřejněný otisk SHA-256 (pokud soubor chybí, jak ho obnovím přeinstalováním).
    2. Teprve když otisk sedí: jak v mém antiviru povolím jen složku aplikace BoxMyBot, nic dalšího.
    3. Jak výrobci antiviru nahlásím planý poplach.
    Antivirus nechci vypínat, prosím nevypínat ho ani dočasně.
missing-title = Složka projektu nenalezena
missing-text = Složka projektu { $project } zmizela. BoxMyBot nic nesmazal a práci agentů na projektu ukončil.
missing-path = Původní umístění: { $path }
missing-attach = Připojit k „{ $folder }“
missing-attach-other = Vybrat jinou složku…
missing-no-free = V kořenovém adresáři není žádná složka bez vlastních dat.
missing-deleted = Složku jsem smazal(a) – smazat data
missing-still-gone = Složka na původní cestě stále není. Vraťte ji tam, nebo zvolte jinou možnost.
missing-will-return = Vrátím složku na místo
missing-cancel-hint = Zrušit = rozhodnu později, varování se ukáže znovu.
missing-delete-confirm = Opravdu natrvalo smazat data projektu { $project }? Smažou se nastavení a povolení v BoxMyBot a domov a uživatel projektu v Linuxu. Záloha na GitHubu zůstane.
missing-delete-yes = Ano, smazat data
missing-delete-back = Zpět
missing-row = { $project } – složka nenalezena
missing-delete-data = Smazat data
linux-disk-size = Disk Linuxu zabírá v počítači { $size }.
detail-home-size = Místo v Linuxu: domov projektu zabírá { $size } (zjištěno { $when }).

# Diagnostika
diag-title = Kontrola, že vše funguje
diag-open = Zkontrolovat, že vše funguje
diag-progress = Krok { $step } z { $count }
diag-waiting = čeká
diag-again = Spustit znovu
diag-running = probíhá…
diag-ok = v pořádku
diag-done-ok = Vše funguje.
diag-done-ok-not-installed = Vše funguje. Doplňky, které nejsou nainstalované, se nekontrolovaly; u kroku je napsané proč.
diag-done-partial = Vše podstatné funguje, { $count ->
    [one] 1 krok se nepodařilo ověřit
    [few] { $count } kroky se nepodařilo ověřit
   *[other] { $count } kroků se nepodařilo ověřit
}. Důvod je u kroku; spusťte kontrolu znovu.
diag-done-failed = Některé kroky neprošly. U každého je napsané, co udělat.
diag-copy-ai = Zkopírovat text pro AI
diag-open-page = Otevřít zkušební stránku
diag-skipped = přeskočeno, protože neprošel krok „{ $step }“
diag-step-linux = Linux
diag-step-files = Soubory
diag-step-command = Příkaz
diag-step-web = Webový server
diag-step-internet = Internet
diag-step-allowed = Povolená doména
diag-step-denied = Nepovolená doména
diag-step-browser = Běžný prohlížeč
diag-step-agent = Agent
diag-advice-linux = Linux v BoxMyBot nenaběhl. Restartujte počítač a spusťte kontrolu znovu; když se to opakuje, zkopírujte text pro AI.
diag-advice-files = Linux nevidí soubory správně. Spusťte kontrolu znovu; když se to opakuje, zkopírujte text pro AI.
diag-advice-command = Příkaz v Linuxu nevrátil očekávaný výsledek. Spusťte kontrolu znovu; když se to opakuje, zkopírujte text pro AI.
diag-advice-web = Webový server v Linuxu nejde otevřít na tomto počítači. Zkontrolujte, zda jiný program neblokuje místní adresy, a spusťte kontrolu znovu.
diag-advice-built-in-browser = Webový server funguje, ale vestavěný prohlížeč BoxMyBot se nespustil nebo stránku nezobrazil, takže agent neuvidí, jak stránky vypadají. Použijte Zkopírovat text pro AI a nechte si poradit.
diag-advice-internet = Počítač není připojený k internetu. Zkontrolujte Wi-Fi nebo kabel a spusťte kontrolu znovu.
diag-advice-allowed = Internet funguje, ale spojení z Linuxu zablokovala appka. Zkopírujte text pro AI a pošlete ho podpoře.
diag-advice-denied = Appka pustila spojení na nepovolenou adresu. Zastavte práci agentů a kontaktujte podporu.
diag-advice-browser = Zkušební stránka se z prohlížeče neozvala. Klikněte na Otevřít zkušební stránku a nechte ji načíst.
diag-browser-waiting = Klikněte na Otevřít zkušební stránku; čeká se na prohlížeč.
diag-browser-not-clicked = neověřeno: na Otevřít zkušební stránku nikdo neklikl nebo se stránka do 30 s neozvala
diag-advice-agent = zatím nepropojeno – propojte Claude nebo Codex s BoxMyBot a spusťte kontrolu znovu
diag-work-stopped = Práce je zastavená, kontrolu spustíte po stisku Pokračovat.
diag-test-url = Otevřete v prohlížeči zkušební stránku (čeká se 60 s): { $url }

# Vzdálené servery
remote-empty = Projekt nemá žádný vzdálený server. Agent může server navrhnout, nebo ho přidejte sami.
remote-add = Přidat server
remote-edit = Upravit
remote-delete = Smazat
remote-test = Vyzkoušet připojení
remote-testing = Zkouším připojení…
remote-test-ok = Připojení funguje.
remote-waiting = čeká na potvrzení
remote-confirmed = potvrzený
remote-no-secret = chybí heslo nebo klíč
remote-name = Název
remote-protocol = Protokol
remote-host = Server
remote-port = Port
remote-user = Uživatel
remote-auth = Přihlášení
remote-auth-password = Heslo
remote-auth-key = Klíč
remote-password = Heslo
remote-password-keep = Heslo je uložené; vyplňte jen při změně.
remote-dir = Složka na serveru
remote-permission = Agent smí
remote-perm-read = jen číst
remote-perm-write = číst, nahrávat i mazat
remote-write-warning = Zápis znamená, že agent může na serveru nahrávat, přepisovat i mazat soubory. Srovnání složky smaže na serveru i soubory, které v projektu nejsou, bez ohledu na to, kdo je vytvořil.
remote-host-keys = Vložit otisky serveru ručně (SHA256:… nebo řádky known_hosts)
remote-host-keys-later = Otisk serveru vám BoxMyBot ukáže k potvrzení při prvním připojení.
remote-dir-hint = Agent se nedostane mimo tuto složku.
remote-error-name = Vyplňte název, nejvýš 60 znaků.
remote-error-host = Vyplňte adresu serveru, např. ftp.example.cz, bez cesty a mezer.
remote-error-user = Vyplňte uživatele.
remote-error-dir = Zadejte celou cestu začínající lomítkem, např. /www, bez „..“.
remote-error-host-keys = Otisky nejsou ve správném tvaru. Každý řádek má být SHA256:… nebo řádek known_hosts.
remote-new-key = Vytvořit klíč
remote-public-key = Veřejný klíč vložte na server (do ~/.ssh/authorized_keys):
remote-copy = Zkopírovat
remote-save = Uložit a potvrdit
remote-cancel = Zrušit
remote-trust = Potvrdit otisk { $fingerprint }
remote-advice-unreachable = Server je nedostupný. Zkontrolujte adresu a port.
remote-advice-host-key = Server se představil neznámým otiskem. Ověřte otisk u poskytovatele serveru a potvrďte ho.
remote-advice-host-key-changed = Otisk serveru se změnil! Ověřte u poskytovatele, že je změna v pořádku, a teprve pak ho potvrďte.
remote-advice-certificate = Server nemá platný certifikát pro tuto adresu. Přes nešifrované spojení appka nepřenáší.
remote-advice-login = Přihlášení se nepovedlo. Zkontrolujte jméno a heslo, u klíče vložte veřejný klíč na server.
remote-advice-missing-dir = Složka na serveru neexistuje. Zkontrolujte cestu.
remote-advice-permission = Ke složce chybí oprávnění. Ověřte práva u poskytovatele.
remote-advice-other = Připojení se nepovedlo. Důvod je uvedený pod radou.

# Šablony
templates-title = Šablony projektů
templates-empty = Zatím není přidaná žádná šablona. Šablona je soubor zip od autora kurzu nebo kolegy.
templates-add = Přidat šablonu…
templates-drop-hint = Soubor šablony můžete také přetáhnout do okna.
templates-remove = Odebrat
templates-new-project = Nový projekt ze šablony
templates-new-name = Název složky
templates-choose = Vyberte šablonu
templates-create = Založit projekt
templates-refused = Šablonu nejde přidat. { $reason }
template-new-version-refused = Novou verzi nejde nahrát: { $reason }
template-bad-zip = Soubor není platný zip nebo je poškozený. Stáhněte ho znovu.
template-too-big = Šablona je větší než 50 MB.
template-outside = Šablona obsahuje soubor mimo svou složku ({ $name }). Takovou šablonu nejde bezpečně přidat, požádejte autora o opravu.
template-link = Šablona obsahuje odkaz na jiný soubor ({ $name }), odkazy v šabloně nejsou povolené.
template-file-too-big = Soubor { $name } v šabloně je větší než 100 MB.
template-unpacked-too-big = Šablona má po rozbalení víc než 1 GB.
template-git = Šablona obsahuje složku .git, která do šablony nepatří. Požádejte autora o opravu.
template-gone = Šablona { $template } už není přidaná, projekt ze šablony proto nejde založit.
templates-protected = Tyto soubory mohou na počítači samy spouštět příkazy. Zaškrtněte jen ty, kterým věříte; ostatní se do projektu nevytvoří:
templates-add-confirm = Přidat šablonu

# Smazání a obnova
delete-project = Smazat projekt
delete-project-title = Smazat projekt { $name }?
delete-project-text = Složka projektu půjde do koše systému, odkud ji můžete obnovit (obnovená složka je nový projekt).
    Natrvalo se smaže: domov v Linuxu, tajemství, povolené adresy a zablokovaná spojení, vzdálené servery s hesly a klíči, nastavení a porty.
    Repozitář na GitHubu zůstane.
delete-project-confirm = Smazat projekt
delete-project-trash-failed = Složku nejde přesunout do koše, nic se nesmazalo: { $reason }
delete-project-done = Projekt je smazaný, složka je v koši.
delete-project-unpushed = Poslední změny projektu ještě nejsou zálohované na GitHubu. Po smazání zůstanou jen ve složce v koši.
delete-project-maybe-unpushed = Poslední změny projektu možná ještě nejsou zálohované na GitHubu. Po smazání zůstanou jen ve složce v koši.
reset-env = Obnovit prostředí
reset-env-title = Obnovit prostředí projektu { $name }?
reset-env-text = Smaže se domov projektu v Linuxu: prostředí Pythonu, nainstalované nástroje projektu a dočasné soubory. Běžící příkazy a zpřístupněné servery projektu se ukončí. Složka projektu na počítači zůstane beze změny.
reset-env-confirm = Obnovit prostředí
reset-env-done = Prostředí projektu je obnovené; agent si ho při další práci připraví znovu.
cancel = Zrušit
diag-test-page = BoxMyBot: zkušební stránka funguje, okno můžete zavřít.

# Úvodní obrazovka
welcome-title = Vítejte v BoxMyBot
welcome-text = BoxMyBot dá AI agentovi přístup jen ke složce s projekty a jeho příkazy spouští v odděleném Linuxu. Agent tak může pracovat samostatně a k ostatním souborům ani do celého počítače se nedostane.
welcome-license = Pokračováním souhlasíte s licencí appky. Appka se poskytuje tak, jak je, bez záruky.
welcome-license-show = Zobrazit licenci
welcome-license-title = Licence
welcome-license-failed = Licenci nejde zobrazit, protože její soubor v instalaci chybí nebo nejde přečíst. Appka bez něj není celá. Nainstalujte BoxMyBot znovu.
welcome-continue = Pokračovat
# Stav práce na projektu
activity-idle = Agent nepracuje
activity-working = Pracuje { $client }
activity-last = { $client } naposledy { $ago }
activity-linux-running = Linux běží
activity-linux-starting = Linux se spouští
activity-linux-unused = Linux běží, tento projekt ho zatím nepoužívá
activity-linux-work-stopped = Linux je vypnutý, práce je zastavená
activity-linux-stopped = Linux je vypnutý, spustí se s dalším požadavkem agenta
activity-background = Příkazy na pozadí: { $count }
activity-connected = Připojení agenti: { $count }

# Linux v okně
tray-stop-linux = Vypnout Linux
settings-memory = Paměť pro Linux
settings-memory-mb = { $mb } MB
settings-memory-hint = Víc paměti pomůže náročným příkazům. Projeví se po příštím spuštění Linuxu. Nabízí se nejvýš polovina paměti počítače.
linux-title = Linux
linux-stop = Vypnout Linux
linux-stop-title = Vypnout Linux?
linux-stop-text = Na pozadí běží příkazy agenta (například webový server). Vypnutím Linuxu skončí a zpřístupněné adresy přestanou fungovat. Další požadavek agenta Linux zase spustí.
linux-stop-confirm = Vypnout Linux
quit-title = Ukončit BoxMyBot?
quit-text = Na pozadí běží příkazy agenta (například webový server). Ukončením BoxMyBot skončí a zpřístupněné adresy přestanou fungovat.
quit-confirm = Ukončit
secret-saving = Ukládám…
secret-save-failed = Tajemství { $name } se nepodařilo uložit ani smazat. { $reason } Kód chyby: { $code }
secret-deleting = Mažu…
secret-delete-title = Smazat tajemství?
secret-delete-text = Smazat tajemství { $name }? Hodnotu nepůjde obnovit, appka ji nikde jinde nemá.

## Záloha na GitHub (features/github/backup.md)
github-open = Záloha na GitHub
github-title = Záloha na GitHub
github-intro = Projekty můžete zálohovat do soukromých repozitářů na GitHubu, včetně všech uložených stavů a verzí. Nejdřív připojte svůj účet GitHub. Přihlásíte se v prohlížeči; heslo k GitHubu BoxMyBot neuvidí.
github-no-account = Ještě nemáte účet na GitHubu?
github-signup = Založit účet zdarma
github-connect = Připojit GitHub
github-starting = Připravuji přihlášení…
github-code-intro = Na stránce GitHubu zadejte tento kód a potvrďte přístup pro BoxMyBot:
github-copy-open = Zkopírovat kód a otevřít GitHub
github-copied = Kód je ve schránce, na stránce ho vložte.
github-waiting = Čekám na potvrzení na GitHubu…
github-denied = Přístup na GitHubu nebyl povolen. Můžete to zkusit znovu.
github-expired = Kód vypršel dřív, než jste přístup potvrdili. Zkuste to znovu.
github-try-again = Zkusit znovu
github-connected = Připojený účet GitHub: { $login }
github-connected-hint = Zálohu zapnete v detailu projektu.
github-disconnect = Odpojit GitHub
github-disconnect-confirm = Po odpojení se projekty přestanou odesílat na GitHub. Projekty ani repozitáře na GitHubu se nesmažou.
github-back = Zpět
github-disconnected = GitHub je odpojený. Přístup můžete zrušit i přímo na GitHubu:
github-revoke = Otevřít oprávnění aplikací na GitHubu

# Záloha projektu na GitHub (github/R3, github/R5, github/R9, github/R10)
backup-title = Záloha na GitHub
backup-last = Poslední záloha: { $when }
backup-never = Záloha je zapnutá, zatím se nic neodeslalo.
backup-repository = Repozitář: { $repository }
backup-turn-on = Zapnout zálohu
backup-turn-off = Vypnout zálohu
backup-off = Záloha je vypnutá. Agent ji sám znovu nezapne. Repozitář: { $repository }
backup-connect-first = Zálohu zapnete, až připojíte GitHub v okně Záloha na GitHub.
backup-not-connected = GitHub není připojený, změny se neodesílají. Připojte ho v okně Záloha na GitHub.
backup-unpushed = Poslední změny možná ještě nejsou zálohované. Požádejte agenta, ať je uloží a odešle.
backup-copy-message = Zkopírovat zprávu pro agenta
backup-agent-message = V projektu „{ $name }“ ulož prosím aktuální stav a odešli ho do zálohy na GitHub.
backup-confirm-title = Zapnout zálohu projektu { $name }?
backup-confirm-text = Projekt už má vlastní git. Na GitHub se odešle celá dosavadní historie včetně souborů, které jsou z projektu už smazané. Stávající napojení ani větve se nezmění.
backup-reading = Zjišťuji repozitáře projektu na GitHubu…
backup-where = Kam zálohovat:
backup-new-repository = Do nového soukromého repozitáře
backup-new-only = Záloha půjde do nového soukromého repozitáře.
backup-failed = Zálohu se nepodařilo zapnout nebo vypnout: { $reason }
backup-request-title = Agent žádá o zálohu projektu
backup-request-text = Agent chce zapnout zálohu projektu { $project } na GitHub. Projekt má vlastní git, proto rozhodujete vy.
backup-request-open = Otevřít a rozhodnout
notice-backup-request = Agent žádá o zálohu projektu { $project } na GitHub.
withheld-intro = Tyto soubory z GitHubu appka do složky nezapsala. Programy na počítači podle nich mohou samy spouštět příkazy. Přidejte je, jen když jim rozumíte.
withheld-show = Zobrazit
withheld-title = Soubor { $path } z GitHubu
withheld-warning = Programy na počítači (editor, agent) mohou podle tohoto souboru samy spouštět příkazy. Přidejte ho, jen když obsahu rozumíte a souhlasíte s ním.
withheld-add = Přidat soubor do projektu
withheld-read-failed = Soubor se nepodařilo načíst: { $reason }
withheld-binary = Binární soubor, { $size } bajtů. Obsah nejde zobrazit.
withheld-failed = Soubor se nepodařilo přidat: { $reason }
download-open = Stáhnout projekty z GitHubu
download-title = Stáhnout projekty z GitHubu
download-intro = Vyberte repozitáře. Každý se stáhne do nové složky v kořenové složce projektů, s celou historií a zapnutou zálohou. Existující složky se nemění.
download-reading = Načítám repozitáře z GitHubu…
download-read-failed = Repozitáře se nepodařilo načíst: { $reason }
download-search = Hledat:
download-none = Na účtu nejsou žádné repozitáře.
download-start = Stáhnout vybrané ({ $count })
download-progress = Stahování projektů
download-waiting = { $repository }: čeká
download-running = { $repository }: stahuje se…
download-done = { $repository }: staženo
download-exists = { $repository }: přeskočeno, složka tohoto názvu už existuje
download-failed = { $repository }: nepodařilo se ({ $reason })
github-token-missing = GitHub není připojený. Připojte ho znovu v okně Záloha na GitHub.
backup-missing = Projekt nemá zapnutou zálohu.

# Záloha nastavení (backup/R1, backup/R6, backup/R7)
settings-backup-title = Záloha nastavení
settings-backup-connect = Zálohu nastavení zapnete, až připojíte GitHub v okně Záloha na GitHub.
settings-backup-working = Pracuji s GitHubem…
settings-backup-off = Záloha nastavení je vypnutá.
settings-backup-what = Appka založí soukromý repozitář na vašem GitHubu a uloží do něj seznam projektů, výjimky sítě a vzdálené servery. Hesla a tajemství se zálohují jen zašifrovaná obnovovacím kódem, až ho vytvoříte.
settings-backup-turn-on = Zapnout zálohu
settings-backup-not-now = Teď ne
settings-backup-on = Záloha nastavení je zapnutá.
settings-backup-failed = Zálohu nastavení se nepodařilo aktualizovat. Appka to zkusí znovu sama.
settings-backup-unreachable = GitHub není dostupný. Zkontrolujte připojení k internetu a zkuste to znovu.
settings-backup-action-failed = Akci se nepodařilo dokončit. Zkuste to znovu.
settings-backup-gone = Repozitář se zálohou na GitHubu chybí. Appka ho bez vás znovu nezaloží; zálohu vypněte a zapněte znovu.
settings-backup-retry = Zkusit znovu
settings-backup-turn-off = Vypnout zálohu nastavení
settings-backup-off-text = Záloha se vypne. Repozitář na GitHubu zůstane i se svou historií; smazat ho můžete na GitHubu v jeho nastavení (Settings → Danger zone).
# Obnova ze zálohy (backup/R5)
settings-backup-offer = Připojili jste GitHub. Zálohovat nastavení?
settings-backup-consent = Souhlasím se zálohou nastavení
restore-title = Obnovit ze zálohy
restore-start = Obnovit ze zálohy
restore-done = Obnova ze zálohy proběhla.
restore-templates = Obnovené šablony: { $count }
restore-downloads = Projekty se zálohou se stahují: { $count }. Průběh vidíte výš.
restore-missing = Tyto projekty nemají zálohu a jejich složka na počítači není, proto se neobnovily:
restore-without-code = Hesla a tajemství se bez obnovovacího kódu neobnovila. Zadejte je znovu v detailu projektu:
restore-secret = { $name } (projekt { $project })
restore-offers-hint = Povolené adresy a vzdálené servery ze zálohy platí, až je potvrdíte v detailu projektu.
restore-close = Hotovo
restore-offer-title = Povolení ze zálohy
restore-offer-text = Záloha obsahuje povolené adresy a vzdálené servery tohoto projektu. Platí, až je potvrdíte.
restore-offer-domains = Povolené adresy
restore-offer-set = sada { $set }
restore-offer-servers = Vzdálené servery
restore-offer-all = Potvrdit vše najednou
restore-offer-picked = Potvrdit vybrané

# Změny a verze v detailu (github/R14, github/R15, github/R16)
changes-title = Změny a verze
changes-no-git = Změny a verze se ukládají jen u projektu s gitem.
changes-init-git = Zapnout verze
changes-unknown = Stav změn se ukáže, až poběží Linux. Kvůli zobrazení se Linux nespouští.
changes-stale = Poslední známý stav ({ $when }); Linux teď neběží.
changes-error = Operace se nepodařila: { $reason }
changes-unusual = Git je v neobvyklém stavu: { $reason }
changes-current = Rozdělaná změna
changes-current-line = { $name } · založena { $date } · uložených stavů: { $states }
changes-none = Žádná změna není rozdělaná.
changes-accept = Přijmout
changes-postpone = Odložit
changes-discard = Zahodit
changes-conflict = Změnu nejde přijmout kvůli konfliktu. Hlavní větev se nezměnila. Konflikt je v souborech:
changes-conflict-message = V projektu „{ $name }“ nejde přijmout změnu „{ $change }“ kvůli konfliktu. Vyřeš prosím konflikt, ulož stav a změnu přijmi znovu.
changes-postponed = Odložené změny
changes-postponed-line = { $name } · odložena, založena { $date }
changes-resume = Pokračovat
changes-versions = Verze
changes-no-versions = Zatím žádná verze.
changes-version-line = Verze { $number } · { $date }
changes-unversioned = V hlavní větvi jsou přijaté změny bez verze.
changes-create-version = Vytvořit verzi
changes-files = Soubory projektu
changes-restore = Vrátit k dřívějšímu stavu
changes-restore-hint = Vrátí soubory k uloženému stavu rozdělané změny, k přijaté změně nebo k verzi. Současný stav se nejdřív uloží, takže se nic neztratí.
changes-kind-saved = uložený stav
changes-kind-accepted = přijatá změna
changes-kind-version = verze
changes-discard-title = Zahodit změnu?
changes-discard-text = Změna zmizí ze seznamu. Její uložené stavy zůstanou v historii gitu, takže jdou dohledat.
changes-restore-title = Vrátit soubory k dřívějšímu stavu?
changes-restore-text = Současný stav se nejdřív uloží. Soubory v .gitignore a chráněné soubory se nezmění.
changes-confirm = Pokračovat
backup-unpushed-sure = Poslední změny ještě nejsou zálohované. Požádejte agenta, ať je uloží a odešle.

# Obnovovací kód (backup/R3, backup/R4, backup/R5)
code-page-title = BoxMyBot – obnovovací kód zálohy
code-page-why = Tímto kódem obnovíte zálohovaná hesla a tajemství na novém počítači. Bez kódu je obnovit nejde; NašeApka ho nezná a nemůže ho poslat znovu.
code-page-how-title = Jak obnovit
code-page-how = Na novém počítači nainstalujte BoxMyBot, připojte GitHub v okně Záloha na GitHub a zvolte Obnovit ze zálohy. Až appka požádá o kód, opište ho, vložte, nebo načtěte obrázek s tímto QR.
code-page-keep = Kód uschovejte jinde než na tomto počítači, například vytištěný doma. Kdo získá kód i přístup k vašemu GitHubu, přečte zálohovaná hesla.
code-mail-body = Obnovovací kód zálohy BoxMyBot: { $code }
    Tímto kódem obnovíte zálohovaná hesla na novém počítači: v BoxMyBot připojte GitHub, zvolte Obnovit ze zálohy a zadejte kód. Bez kódu hesla obnovit nejde.
restore-code = Zadejte obnovovací kód (opište ho, vložte z e-mailu, nebo načtěte obrázek s QR):
restore-code-picture = Načíst obrázek s QR
restore-code-picture-failed = V obrázku se nepodařilo najít obnovovací kód. Zkuste ostřejší snímek, nebo kód opište.
restore-without-code-button = Pokračovat bez kódu
restore-secrets-done = Obnovená hesla a tajemství: { $count }
code-typo-group = V kódu je překlep, nejspíš ve skupině { $group }.
code-bad-character = Znak „{ $character }“ v obnovovacím kódu být nemůže.
code-typo = Kód má jinou délku nebo v něm je víc překlepů. Zkontrolujte ho prosím celý.
code-not-this = Kód je zapsaný správně, ale k této záloze nepatří. Nemáte novější kód?
code-none = Záloha zatím nemá obnovovací kód.

# Záloha hesel (backup/R2, backup/R3, backup/R4)
passwords-title = Záloha hesel
passwords-off = Hesla a tajemství se zatím nezálohují. Zálohu hesel zapnete obnovovacím kódem.
passwords-warning = Kdo získá obnovovací kód i přístup k vašemu GitHubu, přečte zálohovaná hesla. Doporučujeme zapnout dvoufázové ověření na GitHubu i u e-mailu.
passwords-create = Vytvořit obnovovací kód
passwords-existing = Záloha už má obnovovací kód z jiného počítače. Zadejte ho, nový se nevytváří:
passwords-code-intro = Obnovovací kód pro obnovu hesel. Uschovejte si ho, můžete použít oba způsoby:
passwords-print = Vytisknout stránku
passwords-mail = Otevřít v poště
passwords-copy = Zkopírovat text zprávy
passwords-save = Uložit stránku s kódem jako soubor
passwords-no-sending = Appka e-maily sama neposílá. Zprávu odešlete z poštovního programu.
passwords-saved = Stránka s kódem je uložená: { $path }
passwords-type-back = Zadejte kód z e-mailu nebo z papíru:
passwords-confirm = Potvrdit
passwords-wrong = Kód nesedí. Zkontrolujte, jestli jste nějaký znak nepřepsali. Záloha hesel zatím není zapnutá.
passwords-on = Hesla a tajemství se zálohují zašifrovaná obnovovacím kódem.
passwords-replace = Nahradit ztracený kód
passwords-leak = Kód unikl
passwords-code-new = Kód sedí. Záloha hesel je zapnutá s novým kódem; starý kód nové zálohy neotevře.
passwords-code-first = Kód sedí. Záloha hesel je zapnutá.
passwords-leaked = Starší zálohy zůstávají v historii repozitáře. Změňte proto tato hesla:
vault-keyring = Klíčenka systému je zamčená, neběží, nebo v ní chybí výchozí klíčenka, hesla proto nejde uložit ani přečíst. V aplikaci Hesla a klíče ji odemkněte, případně tam vytvořte novou klíčenku a nastavte ji jako výchozí; pak to zkuste znovu.
vault-unreadable = Uložená hesla a tajemství nejde přečíst (chybí klíč v Klíčence nebo je soubor poškozený). V Nastavení je můžete smazat a zadat znovu.
vault-delete = Smazat uložená hesla a tajemství
linux-slow = Linux běží v pomalejším softwarovém režimu, protože appka nemá přístup k virtualizaci procesoru (/dev/kvm). Příkazy agenta fungují stejně, jen trvají déle.
linux-slow-understood = Rozumím

# Záznamy o činnosti
logs-title = Záznamy
logs-text = Záznamy zůstávají v tomto počítači. Nikam se samy neodesílají a staré se mažou samy.
logs-preview = Prohlédnout obsah
logs-preview-title = Obsah záznamů
logs-contains = Záznamy neobsahují hesla, obsah souborů ani výstup příkazů. Obsahují časy, názvy spuštěných programů, adresy vzdálených serverů a domény.
logs-save = Uložit do souboru
logs-saved = Soubor je uložený. Můžete ho předat podpoře nebo své AI.
logs-disk-full = Na disku není dost místa. Uvolněte místo a zkuste to znovu.
logs-save-failed = Soubor nejde uložit. Vyberte jiné místo a zkuste to znovu. ({ $reason })
logs-read-failed = Záznamy nejde přečíst. Zkuste to znovu. ({ $reason })
logs-file-type = Záznamy BoxMyBot (*.jsonl)
logs-try-again = Zkusit znovu

# Nefunkční části appky
problem-core-crashed = BoxMyBot minule nečekaně skončil. Rozpracované příkazy agenta se přerušily, teď už zase běží. Když se to opakuje, spusťte diagnostiku.
problem-window-crashed = Okno BoxMyBot nečekaně skončilo. Agent mohl pracovat dál. Když se to opakuje, spusťte diagnostiku.
problem-linux-crashed = Linux nečekaně skončil a příkazy agenta se přerušily. Spustí se znovu s dalším požadavkem agenta. Když se to opakuje, spusťte diagnostiku.
problem-linux-not-responding = Linux už dvě minuty neodpovídá, příkazy agenta nejspíš stojí. Chvíli počkejte, nebo Linux vypněte; spustí se znovu s dalším požadavkem agenta.
problem-browser-crashed = Vestavěný prohlížeč nečekaně skončil, takže agent nedostal snímek stránky. Může to zkusit znovu. Když se to opakuje, spusťte diagnostiku.
problem-browser-out-of-memory = Linux ukončil vestavěný prohlížeč pro nedostatek paměti. Prohlížeč potřebuje aspoň 1024 MB paměti Linuxu; zvyšte ji v Nastavení (Linux se restartuje).
problem-open-settings = Otevřít Nastavení
problem-repeated = V BoxMyBot se opakuje stejná chyba a některá část nejspíš nefunguje. Diagnostika ukáže, co s tím.
repaired-system-disk = Systémová část Linuxu byla poškozená, proto jsem ji vytvořil znovu. Vaše projekty a domovy zůstaly beze změny. Doplňky se instalují znovu; balíčky, které si vyžádal agent, si agent vyžádá znovu.
repaired-system-swap = Výměna systémové části Linuxu byla přerušena. Vytvořil jsem ji znovu; vaše projekty a domovy zůstaly beze změny a doplňky se instalují znovu.
repaired-addon-install = Instalace doplňku byla přerušena. Rozpracované změny jsem vrátil, doplněk můžete nainstalovat znovu.
repaired-addon-uninstall = Odinstalace doplňku byla přerušena. Rozpracované změny jsem vrátil, doplněk zůstal nainstalovaný.
repaired-install-package = Instalace balíčku pro agenta byla přerušena. Rozpracované změny jsem vrátil; agent si balíček může vyžádat znovu.
repaired-app-install = Instalace BoxMyBot byla přerušena. Program zůstal v úplné verzi a běží dál.
problem-system-repair-failed = Systémová část Linuxu je poškozená a nepomohlo ani její nové vytvoření. Spusťte diagnostiku a zkuste Opravit.
problem-diagnostics = Spustit diagnostiku

# Add-ons (features/app/addons.md)
addon-browser-name = Prohlížeč
addon-browser-description = Chromium v Linuxu, ve kterém agent pořídí snímek stránky projektu a zjistí její chyby. Zabere asi 750 MB.
addon-request = Agent { $client } v projektu { $project } potřebuje doplněk { $addon }
notice-addon-request = { $request }. Nainstalujete, nebo odmítnete v okně BoxMyBot.
addon-install = Nainstalovat
addon-deny = Odmítnout
addon-uninstall = Odinstalovat
addon-retry = Zkusit znovu
addon-install-again = Nainstalovat znovu
addon-interrupted-turned-off = Instalaci přerušilo vypnutí Linuxu.
addon-interrupted-restarted = Instalaci přerušil restart Linuxu.
addon-interrupted-stopped-work = Instalaci přerušilo zastavení práce.
addon-interrupted-app-ended = Instalaci přerušilo ukončení appky.
addon-interrupted-crashed = Instalaci přerušilo neočekávané ukončení Linuxu.
addon-stop-interrupts = Probíhá instalace doplňku { $addon }. Vypnutí ji přeruší a doplněk zůstane nenainstalovaný.
addon-installing-wait = Pracuji na tom. Chvilku počkejte, agent počká, až bude doplněk připravený.
addon-done = Hotovo
addon-stopped = Práce je zastavená; doplňky půjde měnit po Pokračovat.
addon-state-not-installed = nenainstalovaný
addon-state-installing = instaluje se
addon-state-uninstalling = odinstalovává se
addon-state-installed = nainstalovaný
addon-state-installed-size = nainstalovaný, zabírá { $size }
addon-state-failed = selhalo
addon-state-waiting = čeká na dokončení instalace { $addon }
addon-uninstall-failed = Odinstalace se nezdařila: { $reason }
addon-uninstall-failed-disk-full = Na disku není dost místa.
addon-uninstall-failed-other = Systém balíčků odinstalaci odmítl.
addon-failed-no-internet = Instalace se nepovedla: počítač není připojený k internetu. Po připojení zkuste znovu.
addon-failed-repository-error = Instalace se nepovedla: repozitář Debianu balíčky nevydal. Zkuste to později znovu.
addon-failed-disk-full = Instalace se nepovedla: na disku není dost místa. Uvolněte místo a zkuste znovu.
addon-failed-check-failed = Doplněk se nainstaloval, ale nefungoval, a proto byl zase odebrán. Zkuste znovu.
settings-addons = Doplňky
diag-browser-not-installed = přeskočeno – doplněk Prohlížeč není nainstalovaný; nainstalujte ho v Nastavení, jen když ho potřebujete
diag-addon-installing = Doplněk { $addon } se právě instaluje; po dokončení spusťte kontrolu znovu.

# Speed of Linux in Windows (features/sandbox/linux.md)
acceleration-fast = Linux běží s rychlou virtualizací.
acceleration-slow = Linux běží v pomalém softwarovém režimu.
acceleration-slow-off = Linux poběží v pomalém softwarovém režimu.
acceleration-fast-off = Linux poběží s rychlou virtualizací.
acceleration-enable = Zrychlit
acceleration-offer = Linux může běžet výrazně rychleji s funkcí Windows Hypervisor Platform. Windows se zeptá na práva správce a po zapnutí bude potřeba restartovat počítač; restart si naplánujete sami.
acceleration-enabling = Zapínám zrychlení; potvrďte dotaz Windows na práva správce.
acceleration-restart = Zrychlení se zapne po restartu Windows. Do té doby Linux běží v pomalém režimu.
acceleration-firmware-off = Virtualizace je vypnutá v nastavení BIOS/UEFI počítače. Zapněte ji tam; bez ní Linux běží pomaleji.
acceleration-failed = Zrychlení se nepodařilo zapnout ({ $reason }). Linux dál běží v pomalém režimu.
acceleration-refused = Windows nedostal souhlas správce, zrychlení se nezapnulo. Linux poběží v pomalém režimu; zapnout to jde i později v Nastavení.
acceleration-unusable = Windows Hypervisor Platform je zapnutá, ale Linux ji nemohl použít, protože se s ní nespustil. Běží proto v pomalém režimu.
acceleration-on = Windows Hypervisor Platform je zapnutá.
settings-acceleration = Zrychlení Linuxu
acceleration-turn-on = Zapnout
acceleration-not-now = Teď ne
acceleration-later = Zapnout to jde i později v Nastavení.
details = Podrobnosti
template-empty = Šablona je prázdná, neobsahuje žádný soubor.
templates-content = Obsah šablony: souborů { $files }, celkem { $size }. Tak se objeví v novém projektu:
templates-more = … a další položky: { $count }
agent-setup-codex-done = Už je nastaveno.
agent-setup-codex-show = Zobrazit nastavení
agent-setup-codex-differs = V souboru { $path } je propojení s BoxMyBot, ale liší se v: { $keys }. Nahraďte tuto tabulku opraveným blokem níže.
agent-setup-codex-current = Nyní v souboru:
agent-setup-codex-invalid = Soubor { $path } není platné nastavení, chyba je na řádku { $line }. Opravte ho a pak do něj vložte blok.
agent-setup-codex-unreadable = Soubor { $path } nejde přečíst ({ $reason }). Až ho půjde otevřít, vložte do něj blok.
agent-setup-paste-replace = Otevřete soubor, nahraďte tabulku [mcp_servers.boxmybot] zkopírovaným blokem a uložte. Appka do souboru sama nezapisuje.
detail-home-size-none = Místo v Linuxu: zatím nezměřeno.
remote-row = Vzdálené servery ({ $count })
remote-row-waiting = Agent navrhl server, čeká na vaše potvrzení
remote-request = Agent navrhl v projektu { $project } vzdálený server { $server }; čeká na vaše potvrzení.
remote-request-show = Zobrazit

# Záloha nastavení ve vrstvách (backup/R7)
settings-backup-backed-up = Zálohováno { $when }.
settings-backup-pending = Čeká na odeslání.
settings-backup-code-changed = Na jiném počítači vznikl nový obnovovací kód. Hesla a profily prohlížeče se z tohoto počítače nezálohují, dokud nový kód nezadáte níže. Ostatní nastavení se synchronizuje dál.
settings-backup-computers = Počítače, které do zálohy zálohují:
settings-backup-computer = { $name }, naposledy { $when }
settings-backup-this-computer = (tento počítač)
backup-notice = Položka { $item } byla změněna na počítači { $computer }. Vaše hodnota { $value } byla přepsána.
backup-notice-secret = Položka { $item } byla změněna na počítači { $computer }. Vaše hodnota byla přepsána.
backup-notice-ok = Rozumím
backup-item-update-check = Kontrola nových verzí
backup-item-theme = Vzhled
backup-item-language = Jazyk
backup-item-vm-memory-mb = Paměť pro Linux
backup-item-template = šablona { $name }
backup-item-profile = profil prohlížeče { $name }
backup-item-secret = tajemství { $name } (projekt { $project })
backup-item-password = heslo serveru { $name } (projekt { $project })
backup-item-domain = povolená adresa { $name } (projekt { $project })
backup-item-set = sada adres { $name } (projekt { $project })
backup-item-server = vzdálený server { $name } (projekt { $project })
backup-value-deleted = (smazáno)
backup-value-default = (výchozí)
backup-value-present = (nastaveno)
passwords-leaked-profiles = Tyto profily prohlížeče byly v záloze. Odhlaste se v nich ze služeb (v prohlížeči profilu, případně na službě ukončete všechny relace):
restore-found = Na GitHubu je záloha nastavení. Tento počítač z ní převezme sdílené nastavení appky.
restore-projects = Vyberte projekty, které chcete stáhnout na tento počítač:
restore-projects-later = Nevybrané projekty zůstanou v záloze a stáhnete je později tlačítkem Stáhnout projekt ze zálohy v seznamu projektů.
restore-project-backup = { $name } (záloha na GitHubu { $repository })
restore-project-no-backup = { $name } (bez zálohy na GitHubu, připojí se jen existující složka stejného názvu)
later-download = Stáhnout projekt ze zálohy
later-none = Všechny projekty ze zálohy už na tomto počítači jsou.
later-start = Stáhnout vybrané

# Uzavření projektu (projects/R19)
close-project = Uzavřít projekt
close-project-running = Uzavírám projekt…
close-project-done = Projekt je uzavřený. Agent k němu má přístup dál a dalším požadavkem ho znovu použije.
close-project-done-no-agent = Projekt je uzavřený. Žádný agent k němu teď nemá povolení.
close-project-no-commands = Neběžel žádný příkaz.
close-project-commands = Ukončené příkazy ({ $count }): { $list }
close-project-published = Zpřístupněné servery na portech { $ports } skončily.
close-project-browser = Prohlížeč projektu se zavřel.
close-project-profile-saved = Profil prohlížeče „{ $name }“ je uložený do zálohy a odpojený.
close-project-profile-detached = Profil prohlížeče „{ $name }“ je odpojený, do zálohy se neuložil.
close-project-git = Neuložené soubory: { $unsaved }, stavy neodeslané na GitHub: { $unpushed }.
close-project-git-no-backup = Neuložené soubory: { $unsaved }. Záloha na GitHub není zapnutá.
close-project-no-git = Projekt nemá git.
close-project-git-unknown = Stav gitu se nepodařilo zjistit.
close-project-not-saved = BoxMyBot tyto změny neukládá ani neodesílá.
close-project-failed = Projekt se nepodařilo uzavřít: { $reason }

## Profily prohlížeče (browser/R10–R13)
profiles-title = Profily prohlížeče
profiles-empty = Zatím žádný profil. Profil uchová přihlášení ke službám pro prohlížeč projektu.
profiles-col-name = Profil
profiles-col-mode = Režim pro agenta
profiles-col-project = Připojen k projektu
profiles-col-backup = Záloha
profiles-not-attached = nepřipojený
profiles-local-only = Profily jsou jen na tomto počítači. Při ztrátě počítače se přihlášení v nich neobnoví.
profiles-backup-link = Správa zálohy na GitHubu
profiles-selected = Vybraný profil: { $name }
profiles-new = Nový profil
profiles-rename = Přejmenovat
profiles-rename-save = Uložit název
profiles-delete = Smazat
profiles-name = Název profilu
profiles-create = Vytvořit
profile-mode = Režim pro agenta
profile-mode-view-only = Pouze prohlížení
profile-mode-full-control = Plné ovládání
profile-mode-view-only-text = Pouze prohlížení: agent smí otevírat adresy a dělat snímky. Stránka sama může něco odeslat už při načtení.
profile-mode-full-control-text = Plné ovládání: agent smí i klikat a vyplňovat formuláře.
profile-backup-local-only = jen zde
profile-backup-done = zálohováno
profile-backup-done-at = zálohováno { $when }
profile-backup-pending = čeká na odeslání
profile-backup-too-large = příliš velký pro zálohu ({ $size })
profile-restored-notice = Profil { $name } je obnovený ze zálohy. Služby mohly přihlášení mezitím zneplatnit. Pokud ano, přihlaste se v profilu znovu.
profile-name-length = Název profilu musí mít 1 až { $max } znaků.
profile-name-taken = Profil s názvem { $name } už existuje.
profile-delete-attached = Profil { $name } nejde smazat, je připojený k projektu { $project }. Odpojte ho v detailu projektu, nebo projekt uzavřete.
profile-attached-elsewhere = Profil { $name } je připojený k projektu { $project }. Připojit ho sem nejde. Odpojte ho v projektu { $project }, nebo tam projekt uzavřete.
profile-project-has-one = K projektu už je připojený profil { $name }. Nejdřív ho odpojte.
profile-attach = Připojit
profile-detach = Odpojit
detail-browser = Prohlížeč projektu
detail-profile-choose = Profil prohlížeče:
detail-profile-none = Vyberte profil
detail-profile-name = Profil: { $name }
detail-profile-mode = Režim pro agenta: { $mode }
detail-profile-attached = Připojeno k tomuto projektu.
detail-profile-without = Projekt bez profilu používá prohlížeč bez uložených dat.
detail-profile-make-in-settings = Profil založíte v Nastavení, v oddílu Profily prohlížeče.
detail-browser-open = Otevřít prohlížeč
detail-browser-opens = Otevře se v záložce běžného prohlížeče.
detail-browser-addon-install = Nainstalovat doplněk Prohlížeč
detail-browser-addon-installing = Doplněk Prohlížeč se instaluje…
delete-project-profile-stays = Připojený profil prohlížeče { $name } zůstane v Nastavení a odpojí se.
delete-project-profile = Smazat i profil prohlížeče { $name }
browser-window-title = Prohlížeč projektu { $project }
browser-window-profile = Profil: { $name }
browser-window-no-profile = bez profilu, data se neukládají
browser-window-agent-not-using = Agent prohlížeč nepoužívá
browser-window-starting = Linux se spouští…
browser-window-preparing = Připravuji prohlížeč… Doplněk Prohlížeč se právě instaluje, okno se otevře po dokončení.
browser-window-failed = Prohlížeč se nepodařilo spustit:
browser-window-closed = Prohlížeč je zavřený. Otevřete ho znovu v detailu projektu.
close-project-git-last-known = Poslední známý stav z { $when } (soubory se od té doby mohly změnit):
close-project-git-not-known = Stav gitu nezjištěn. Zjistí se při příští práci v projektu.

# Data in an older format (features/app/distribution.md §Aktualizace)
format-outdated-title = Data appky jsou ze starší verze
format-outdated-text = Tato verze BoxMyBot nečte data uložená starší nebo jinou verzí (první z nich: { $path }), proto se nad nimi nespustí.
format-outdated-safe = Začít znovu přesune data appky do složky backup-<čas> vedle nich a appka začne čistě. Nic se nesmaže a složky projektů zůstanou beze změny.
format-start-over = Začít znovu
format-close = Zavřít
format-start-over-failed = Data se nepodařilo přesunout, nic se nezměnilo: { $reason }
format-start-over-kept = Běžící BoxMyBot zůstal zapnutý, data se nepřesunula.

browser-memory-low = Prohlížeč potřebuje aspoň 1024 MB paměti Linuxu. Při menší paměti ho Linux ukončí.
browser-memory-raise = Zvýšit paměť Linuxu na 1024 MB
browser-memory-raise-confirm = Linux se restartuje a běžící příkazy projektů skončí. Paměť se dá později změnit v Nastavení.
browser-memory-raise-commands = Skončí příkazy na pozadí v těchto projektech:
browser-memory-raise-continue = Zvýšit a restartovat
browser-window-ended = Prohlížeč v Linuxu skončil. Otevřete ho znovu v detailu projektu.
diag-advice-browser-memory = Vestavěný prohlížeč BoxMyBot ukončil Linux pro nedostatek paměti. Zvyšte paměť Linuxu v Nastavení (aspoň 1024 MB) a spusťte kontrolu znovu.
diag-advice-addon-failed = Instalace doplňku Prohlížeč selhala, proto se snímek stránky nezkoušel. Nainstalujte doplněk znovu v Nastavení › Doplňky (Zkusit znovu).

notice-template-request = Projekt { $project } může dostat novou verzi šablony { $template }. Rozhodněte v okně BoxMyBot.
backup-item-template-link = Odkaz šablony { $name }
backup-item-project-template = Šablona projektu { $project }
template-link-invalid = Šablonu nejde aktualizovat: odkaz už neplatí, například po odhlášení z kurzu. Projekt zůstal beze změny.
template-source-unavailable = Zdroj šablony teď neodpovídá. Appka to zkusí znovu při další kontrole.
template-version-bad = Verze { $version } ze zdroje je vadná: { $reason }.
template-link-not-https = Odkaz musí začínat https:// a obsahovat adresu serveru.
template-sha-mismatch = zip neodpovídá kontrolnímu součtu sha256 ze seznamu verzí.
template-record-mismatch = boxmybot-template.yaml v zipu má jiné id nebo version než seznam verzí.
template-no-git = Projekt nemá git, a proto novou verzi šablony nejde zapracovat. Zapněte git a potvrďte znovu.
template-status-removed = Šablona byla odebrána ze seznamu, další verze projekt nedostane.
template-saved-state = Před zapracováním šablony { $name } { $version }
template-save-failed = Stav projektu se nepodařilo uložit, zapracování nezačalo: { $reason }
template-already-added = Šablona { $name } už v seznamu je.
template-other = Soubor je jiná šablona.
template-link-other = Odkaz patří jiné šabloně. Vložte odkaz na šablonu { $name }.
template-not-newer = Verze { $new } není novější než { $old }.
template-manifest-bad = Soubor boxmybot-template.yaml v šabloně není platný YAML v UTF-8. Požádejte autora o opravu.
template-manifest-id = V boxmybot-template.yaml chybí platné id ve tvaru UUID. Požádejte autora o opravu.
template-manifest-name = V boxmybot-template.yaml chybí name, nebo je delší než 60 znaků. Požádejte autora o opravu.
template-manifest-version = V boxmybot-template.yaml chybí platná version (například "1.0" v uvozovkách). Požádejte autora o opravu.
template-manifest-key = V boxmybot-template.yaml chybí platný public_key (veřejný klíč autora ssh-ed25519). Požádejte autora o opravu.
template-signature-unsigned-warning = POZOR: verze nemá podpis autora. Nemusí pocházet od autora šablony.
template-signature-other-key-warning = POZOR: verze je podepsaná jiným klíčem, než dosud. Nemusí pocházet od autora šablony.
template-signature-author = podepsaná autorem
template-signature-unsigned = bez podpisu
template-signature-other-key = podepsaná jiným klíčem
template-signature-result = Podpis verze { $version }: { $result }
template-signature-version-warning = Verze { $version }: { $warning }
template-signature-accept-anyway = Přesto přijmout
template-signature-needs-user = Verze nemá podpis autora; přijmout ji lze jen tlačítkem Přesto přijmout.
template-no-manifest = V kořeni zipu chybí soubor boxmybot-template.yaml s identifikátorem, názvem a verzí šablony. Požádejte autora o opravu.
templates-origin-file = ze souboru
templates-origin-link = z odkazu { $host }
templates-version = verze { $version }
templates-about = { $origin }, { $size }, přidána { $date }
templates-new-version = Nahrát novou verzi…
templates-new-version-confirm = Nahrát novou verzi
templates-link-missing = Šablona nemá uložený odkaz. Vložte ho znovu.
templates-paste-link = Vložit nový odkaz
templates-save-link = Uložit odkaz
templates-link-label = Šablona z odkazu:
templates-link-reading = Načítám odkaz…
templates-link-add = Přidat z odkazu…
template-request-title = Nová verze šablony { $template } pro projekt { $project }
template-request-versions = Projekt má verzi { $applied }, nová je { $newest } ({ $origin }). Zapracují se verze: { $missing }.
template-request-changes = Zobrazit změny
template-request-version = Verze { $version }
template-request-no-instructions = Bez pokynů k převodu.
template-request-added = Přidané soubory: { $files }
template-request-changed = Změněné soubory: { $files }
template-request-removed = Odebrané soubory: { $files }
template-request-protected = Tyto soubory mohou na počítači samy spouštět příkazy: { $files }
template-request-protected-confirm = Věřím jim, převzít je ze šablony
template-request-confirm = Potvrdit
templates-preview-about = Verze { $version } { $origin }
templates-updates = Nová verze šablony { $name }, dosud { $version }.
template-detail-title = Šablona
template-detail-applied = { $name }, zapracovaná verze { $version }
template-detail-check = Zkontrolovat novou verzi
template-detail-migrating = Rozpracované zapracování: zapracováno { $done } z { $total }, zbývají verze: { $versions }. Stav projektu před zapracováním je uložený a jde se k němu vrátit.
template-detail-waiting = Nová verze čeká na potvrzení.
template-detail-up-to-date = Šablona je aktuální.
template-detail-kept = Soubor { $path } jste změnili, appka proto jeho novou verzi { $version } nepřevzala.
template-detail-compare = Porovnat
template-compare-about = − současný soubor, + verze { $version } ze šablony
template-first-state = Projekt ze šablony { $name } { $version }
missing-row-downloading = { $project } – stahuje se ze zálohy
changes-linux-restarted = Linux se mezitím spustil znovu. Zkuste to prosím ještě jednou.
diag-repair = Opravit
repair-app = Opravit appku…
report-problem = Nahlásit problém
report-text = Zprávu pro podporu odešlete ze svého poštovního programu; BoxMyBot sám nic neodesílá. Zpráva neobsahuje hesla ani obsah souborů.
report-attach = Přiložit soubor záznamů
report-mail = Otevřít e-mail
report-copy = Zkopírovat text
report-no-mail = Poštovní program nejde otevřít. Zkopírujte text a pošlete ho na podpora@naseapka.cz; soubor záznamů uložíte tlačítkem Uložit do souboru.
report-attach-sentence = Přiložte prosím soubor { $file }, který BoxMyBot uložil do { $folder }.
project-broken = Příkazy projektu se nedaří spustit: chybí interpret nebo je rozbité prostředí Pythonu.
repair-project-title = Opravit prostředí projektu { $name }?
repair-project-text = Smaže se domov projektu (nainstalované knihovny, mezipaměti, historie příkazů). Soubory ve složce projektu zůstanou.
