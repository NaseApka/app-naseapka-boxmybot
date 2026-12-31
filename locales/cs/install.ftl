# Texty instalačních skriptů, instalátoru a odinstalátoru pro Windows
# (SPEC.md §Jazyk instalace). Jen jednořádkové zprávy s proměnnými { $název }.

## Instalační skripty (install.sh, install.ps1)
install-failed = Instalace { $app } selhala: { $reason }
install-failed-at = Instalace { $app } selhala: { $reason } (krok { $step }, kód { $code })
install-failed-unexpected = Instalace { $app } selhala (krok { $step }, kód unexpected)
install-unknown-switch = neznámý přepínač { $switch }
install-unknown-argument = neznámý argument { $argument }
install-cancelled = zrušeno
install-linux-processor = procesor { $processor }, pro Linux je jen verze pro x86-64
install-mac-intel = Mac s procesorem Intel, { $app } potřebuje Apple Silicon
install-macos-old = potřebuje macOS { $required } nebo novější (tady je { $found })
install-unsupported-system = systém { $system } není podporovaný; pro Windows je install.ps1
install-windows-processor = procesor { $processor } není podporovaný
install-unmet-linux = { $required } nebo novější (tady je { $found })
install-unverified-linux = Upozornění: { $app } je na Linuxu ověřená jen na { $verified } (tady je { $found }). Instalace pokračuje.
install-unmet-windows = Windows sestavení { $required } nebo novější (tady je { $found })
install-unmet-memory = paměť aspoň { $required } MB (tady je { $found } MB)
install-unmet-cpus = aspoň { $required } logické procesory (tady jsou { $found })
install-unmet-title = Tenhle počítač nesplňuje, co { $app } potřebuje:
install-unmet-risk = Program nemusí fungovat správně.
install-ask-terminal = Přesto nainstalovat? [a/N]
# Odpovědi „ano“ oddělené mezerou, malými písmeny; y a yes platí vždy.
install-yes-answers = a ano
install-unmet-no-terminal = bez terminálu se nedá zeptat; přesto nainstalujete s přepínačem { $switch }
install-missing-tool = chybí program { $tool }
install-missing-download-tool = chybí curl i wget
install-download-failed = nejde stáhnout { $address }
install-bad-signature = podpis popisu vydání nesouhlasí s klíčem NašíApky
install-wrong-app = popis vydání patří jiné appce
install-no-package = vydání { $version } nemá balíček { $package }
install-bad-path = neplatná cesta balíčku { $path }
install-downloading = Stahuji { $app } { $version }…
install-bad-size = velikost balíčku nesouhlasí s popisem vydání
install-bad-checksum = kontrolní součet balíčku nesouhlasí s popisem vydání
install-app-running = běžící { $app } se neukončil, ukončete ho a zkuste to znovu
install-unpack-failed = balíček nejde rozbalit
install-attach-failed = obraz disku nejde otevřít
install-copy-failed = appku nejde zkopírovat
install-program-missing = v balíčku chybí { $app }
install-replace-failed = novou verzi nejde zapsat do { $path }
install-register-failed = appku nejde přidat do seznamu aplikací
install-done-linux = Hotovo: { $app } { $version } je v seznamu aplikací.
install-done-macos = Hotovo: { $app } { $version } je ve složce Aplikace ve vašem domovském adresáři.
install-record-failed = Záznam o selhání se nepodařilo zapsat.
install-no-installer = vydání { $version } nemá instalátor pro { $processor }
install-installer-exit = instalátor skončil kódem { $number }
install-done-windows = Hotovo: { $app } { $version } je v nabídce Start.

## Instalátor pro Windows (windows.nsi)
installer-report-contact = Pošlete na { $contact }: krok { $step }, kód { $code }.
installer-report = Pro podporu: krok { $step }, kód { $code }.
installer-retry-report-contact = Nepomůže-li to, pošlete na { $contact }: krok { $step }, kód { $code }.
installer-not-finished = Instalace nebyla dokončena
installer-arm-only = Tahle verze je jen pro počítače s procesorem ARM. Stáhněte si verzi x86_64.
installer-needs-64bit = Program potřebuje 64bitový počítač.
installer-unmet-arm = procesor x86-64 (tenhle počítač má ARM, program poběží pomaleji nebo vůbec)
installer-ask = Přesto nainstalovat?
installer-kept-previous = Zůstala vám dosavadní verze { $app }.
installer-files-locked = Soubory { $app } používá jiný program, třeba antivirus. Zavřete ostatní programy a zkuste to znovu.
installer-unpacking = Rozbalují se soubory, může to trvat několik minut…
installer-write-failed = Soubory se nepodařilo zapsat. Zůstává předchozí stav.

## Odinstalátor pro Windows (windows.nsi)
uninstaller-data-title = Uživatelská data
uninstaller-data-subtitle = Data a nastavení se běžně ponechávají.
uninstaller-delete-data = Smazat i moje data a nastavení ({ $size })
uninstaller-size-unknown = velikost se nepodařilo zjistit
uninstaller-size-small = méně než 1 kB
uninstaller-size-kb = { $whole } kB
uninstaller-size-mb = { $whole },{ $tenths } MB
uninstaller-size-gb = { $whole },{ $tenths } GB
uninstaller-cancelled = Odinstalace zrušena, { $app } dál běží.
uninstaller-not-started = nespuštěno
uninstaller-exit-code = kód { $number }
uninstaller-cleanup-failed = Úklid před odinstalací se nepovedl: { $reason }
uninstaller-continue = Pokračovat v odinstalaci? Něco po programu může v počítači zůstat.
uninstaller-files-left = Některé soubory ještě používá běžící program a zůstaly v:
uninstaller-data-left = Některá data se nepodařilo smazat. Zůstala v:

## Odinstalátor BoxMyBot (stránky appky ve windows.nsi)
uninstaller-data-note = Smaže nastavení a Linux včetně všeho, co si v něm projekty uložily. Složky projektů s vašimi soubory zůstanou.
uninstaller-done-title = { $app } je odinstalovaný
uninstaller-done-subtitle = Složky projektů zůstaly beze změny.
uninstaller-done-agents = Propojení s agenty si odeberte sami:
uninstaller-done-claude = Claude: Settings, Desktop app, Extensions, { $app }, Uninstall.
uninstaller-done-codex = Codex: v souboru { $file } smažte část [mcp_servers.boxmybot].
uninstaller-done-guide = Postup je i v návodu ke stažení.
uninstaller-finish = Dokončit
