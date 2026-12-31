# Textes des scripts d'installation, de l'installateur et du désinstallateur pour Windows
# (SPEC.md §Langue de l'installation). Uniquement des messages sur une ligne avec des variables { $nom }.

## Scripts d'installation (install.sh, install.ps1)
install-failed = L'installation de { $app } a échoué : { $reason }
install-failed-at = L'installation de { $app } a échoué : { $reason } (étape { $step }, code { $code })
install-failed-unexpected = L'installation de { $app } a échoué (étape { $step }, code unexpected)
install-unknown-switch = option inconnue { $switch }
install-unknown-argument = argument inconnu { $argument }
install-cancelled = annulé
install-linux-processor = processeur { $processor }, pour Linux il n'existe qu'une version x86-64
install-mac-intel = Mac avec processeur Intel, { $app } a besoin d'Apple Silicon
install-macos-old = nécessite macOS { $required } ou plus récent (ici : { $found })
install-unsupported-system = le système { $system } n'est pas pris en charge ; pour Windows, utilisez install.ps1
install-windows-processor = le processeur { $processor } n'est pas pris en charge
install-unmet-linux = { $required } ou plus récent (ici : { $found })
install-unverified-linux = Attention : sous Linux, { $app } n'est testée que sur { $verified } (ici : { $found }). L'installation continue.
install-unmet-windows = Windows build { $required } ou plus récent (ici : { $found })
install-unmet-memory = au moins { $required } Mo de mémoire (ici : { $found } Mo)
install-unmet-cpus = au moins { $required } processeurs logiques (ici : { $found })
install-unmet-title = Cet ordinateur ne remplit pas les conditions de { $app } :
install-unmet-risk = Le programme risque de ne pas fonctionner correctement.
install-ask-terminal = Installer quand même ? [o/N]
# Réponses « oui » séparées par des espaces, en minuscules ; y et yes sont toujours acceptés.
install-yes-answers = o oui
install-unmet-no-terminal = impossible de demander sans terminal ; pour installer quand même, utilisez l'option { $switch }
install-missing-tool = le programme { $tool } est absent
install-missing-download-tool = ni curl ni wget n'est disponible
install-download-failed = impossible de télécharger { $address }
install-bad-signature = la signature de la description de version ne correspond pas à la clé de NašeApka
install-wrong-app = la description de version appartient à une autre appli
install-no-package = la version { $version } n'a pas de paquet { $package }
install-bad-path = chemin de paquet invalide { $path }
install-downloading = Téléchargement de { $app } { $version }…
install-bad-size = la taille du paquet ne correspond pas à la description de version
install-bad-checksum = la somme de contrôle du paquet ne correspond pas à la description de version
install-app-running = { $app } en cours d'exécution ne s'est pas fermée ; fermez-la et réessayez
install-unpack-failed = impossible de décompresser le paquet
install-attach-failed = impossible d'ouvrir l'image disque
install-copy-failed = impossible de copier l'appli
install-program-missing = { $app } est absente du paquet
install-replace-failed = impossible d'écrire la nouvelle version dans { $path }
install-register-failed = impossible d'ajouter l'appli à la liste des applications
install-done-linux = Terminé : { $app } { $version } est dans la liste des applications.
install-done-macos = Terminé : { $app } { $version } est dans le dossier Applications de votre dossier personnel.
install-record-failed = Le rapport d'échec n'a pas pu être enregistré.
install-no-installer = la version { $version } n'a pas d'installateur pour { $processor }
install-installer-exit = l'installateur s'est terminé avec le code { $number }
install-done-windows = Terminé : { $app } { $version } est dans le menu Démarrer.

## Installateur pour Windows (windows.nsi)
installer-report-contact = Envoyez à { $contact } : étape { $step }, code { $code }.
installer-report = Pour l'assistance : étape { $step }, code { $code }.
installer-retry-report-contact = Si cela ne suffit pas, envoyez à { $contact } : étape { $step }, code { $code }.
installer-not-finished = L'installation n'a pas été terminée
installer-arm-only = Cette version est réservée aux ordinateurs à processeur ARM. Téléchargez la version x86_64.
installer-needs-64bit = Le programme nécessite un ordinateur 64 bits.
installer-unmet-arm = processeur x86-64 (cet ordinateur a un ARM, le programme sera plus lent ou ne marchera pas)
installer-ask = Installer quand même ?
installer-kept-previous = Votre version précédente de { $app } est conservée.
installer-files-locked = Les fichiers de { $app } sont utilisés par un autre programme, par exemple un antivirus. Fermez les autres programmes et réessayez.
installer-unpacking = Décompression des fichiers, cela peut prendre quelques minutes…
installer-write-failed = Les fichiers n'ont pas pu être écrits. L'état précédent est conservé.

## Désinstallateur pour Windows (windows.nsi)
uninstaller-data-title = Données utilisateur
uninstaller-data-subtitle = Les données et réglages sont normalement conservés.
uninstaller-delete-data = Supprimer aussi mes données et réglages ({ $size })
uninstaller-size-unknown = taille impossible à déterminer
uninstaller-size-small = moins de 1 Ko
uninstaller-size-kb = { $whole } Ko
uninstaller-size-mb = { $whole },{ $tenths } Mo
uninstaller-size-gb = { $whole },{ $tenths } Go
uninstaller-cancelled = Désinstallation annulée, { $app } continue de fonctionner.
uninstaller-not-started = non lancé
uninstaller-exit-code = code { $number }
uninstaller-cleanup-failed = Le nettoyage avant la désinstallation a échoué : { $reason }
uninstaller-continue = Continuer la désinstallation ? Des éléments du programme peuvent rester sur l'ordinateur.
uninstaller-files-left = Certains fichiers sont encore utilisés par un programme en cours et sont restés dans :
uninstaller-data-left = Certaines données n'ont pas pu être supprimées. Elles sont restées dans :

## Désinstallateur de BoxMyBot (pages de l'appli dans windows.nsi)
uninstaller-data-note = Supprime les réglages et Linux, avec tout ce que les projets y ont enregistré. Les dossiers de projets avec vos fichiers restent.
uninstaller-done-title = { $app } est désinstallée
uninstaller-done-subtitle = Les dossiers de projets n'ont pas été modifiés.
uninstaller-done-agents = Retirez vous-même les connexions aux agents :
uninstaller-done-claude = Claude : Settings, Desktop app, Extensions, { $app }, Uninstall.
uninstaller-done-codex = Codex : dans le fichier { $file }, supprimez la section [mcp_servers.boxmybot].
uninstaller-done-guide = La marche à suivre figure aussi dans le guide à télécharger.
uninstaller-finish = Terminer
