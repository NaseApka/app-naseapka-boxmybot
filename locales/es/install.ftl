# Textos de los scripts de instalación, del instalador y del desinstalador para Windows
# (SPEC.md §Idioma de la instalación). Solo mensajes de una línea con variables { $nombre }.

## Scripts de instalación (install.sh, install.ps1)
install-failed = La instalación de { $app } ha fallado: { $reason }
install-failed-at = La instalación de { $app } ha fallado: { $reason } (paso { $step }, código { $code })
install-failed-unexpected = La instalación de { $app } ha fallado (paso { $step }, código unexpected)
install-unknown-switch = opción desconocida { $switch }
install-unknown-argument = argumento desconocido { $argument }
install-cancelled = cancelado
install-linux-processor = procesador { $processor }, para Linux solo hay versión para x86-64
install-mac-intel = Mac con procesador Intel, { $app } necesita Apple Silicon
install-macos-old = necesita macOS { $required } o posterior (aquí hay { $found })
install-unsupported-system = el sistema { $system } no es compatible; para Windows está install.ps1
install-windows-processor = el procesador { $processor } no es compatible
install-unmet-linux = { $required } o posterior (aquí hay { $found })
install-unverified-linux = Aviso: en Linux, { $app } solo está probada en { $verified } (aquí hay { $found }). La instalación continúa.
install-unmet-windows = Windows compilación { $required } o posterior (aquí hay { $found })
install-unmet-memory = al menos { $required } MB de memoria (aquí hay { $found } MB)
install-unmet-cpus = al menos { $required } procesadores lógicos (aquí hay { $found })
install-unmet-title = Este equipo no cumple lo que necesita { $app }:
install-unmet-risk = Puede que el programa no funcione bien.
install-ask-terminal = ¿Instalar de todos modos? [s/N]
# Respuestas «sí» separadas por espacios, en minúsculas; y y yes valen siempre.
install-yes-answers = s si sí
install-unmet-no-terminal = sin terminal no se puede preguntar; para instalar de todos modos usa la opción { $switch }
install-missing-tool = falta el programa { $tool }
install-missing-download-tool = no hay ni curl ni wget
install-download-failed = no se puede descargar { $address }
install-bad-signature = la firma de la descripción de la versión no coincide con la clave de NašeApka
install-wrong-app = la descripción de la versión es de otra app
install-no-package = la versión { $version } no tiene el paquete { $package }
install-bad-path = ruta de paquete no válida { $path }
install-downloading = Descargando { $app } { $version }…
install-bad-size = el tamaño del paquete no coincide con la descripción de la versión
install-bad-checksum = la suma de comprobación del paquete no coincide con la descripción de la versión
install-app-running = { $app } en ejecución no se ha cerrado; ciérrala y vuelve a intentarlo
install-unpack-failed = no se puede descomprimir el paquete
install-attach-failed = no se puede abrir la imagen de disco
install-copy-failed = no se puede copiar la app
install-program-missing = falta { $app } en el paquete
install-replace-failed = no se puede escribir la nueva versión en { $path }
install-register-failed = no se puede añadir la app a la lista de aplicaciones
install-done-linux = Listo: { $app } { $version } está en la lista de aplicaciones.
install-done-macos = Listo: { $app } { $version } está en la carpeta Aplicaciones de tu carpeta personal.
install-record-failed = No se ha podido guardar el registro del fallo.
install-no-installer = la versión { $version } no tiene instalador para { $processor }
install-installer-exit = el instalador terminó con el código { $number }
install-done-windows = Listo: { $app } { $version } está en el menú Inicio.

## Instalador para Windows (windows.nsi)
installer-report-contact = Envía a { $contact }: paso { $step }, código { $code }.
installer-report = Para soporte: paso { $step }, código { $code }.
installer-retry-report-contact = Si no sirve, envía a { $contact }: paso { $step }, código { $code }.
installer-not-finished = La instalación no se ha completado
installer-arm-only = Esta versión es solo para equipos con procesador ARM. Descarga la versión x86_64.
installer-needs-64bit = El programa necesita un equipo de 64 bits.
installer-unmet-arm = procesador x86-64 (este equipo tiene ARM, el programa irá más lento o no funcionará)
installer-ask = ¿Instalar de todos modos?
installer-kept-previous = Conservas la versión anterior de { $app }.
installer-files-locked = Otro programa, por ejemplo un antivirus, está usando los archivos de { $app }. Cierra los demás programas y vuelve a intentarlo.
installer-unpacking = Descomprimiendo archivos, puede tardar unos minutos…
installer-write-failed = No se han podido escribir los archivos. Se mantiene el estado anterior.

## Desinstalador para Windows (windows.nsi)
uninstaller-data-title = Datos de usuario
uninstaller-data-subtitle = Los datos y ajustes normalmente se conservan.
uninstaller-delete-data = Borrar también mis datos y ajustes ({ $size })
uninstaller-size-unknown = no se ha podido averiguar el tamaño
uninstaller-size-small = menos de 1 kB
uninstaller-size-kb = { $whole } kB
uninstaller-size-mb = { $whole },{ $tenths } MB
uninstaller-size-gb = { $whole },{ $tenths } GB
uninstaller-cancelled = Desinstalación cancelada, { $app } sigue en ejecución.
uninstaller-not-started = no iniciado
uninstaller-exit-code = código { $number }
uninstaller-cleanup-failed = La limpieza antes de desinstalar ha fallado: { $reason }
uninstaller-continue = ¿Continuar con la desinstalación? Algo del programa puede quedar en el equipo.
uninstaller-files-left = Algunos archivos los sigue usando un programa en ejecución y se han quedado en:
uninstaller-data-left = Algunos datos no se han podido borrar. Se han quedado en:

## Desinstalador de BoxMyBot (páginas de la app en windows.nsi)
uninstaller-data-note = Borra los ajustes y Linux con todo lo que guardaron los proyectos. Las carpetas de proyectos con tus archivos se conservan.
uninstaller-done-title = { $app } se ha desinstalado
uninstaller-done-subtitle = Las carpetas de proyectos no han cambiado.
uninstaller-done-agents = Quita tú las conexiones con los agentes:
uninstaller-done-claude = Claude: Settings, Desktop app, Extensions, { $app }, Uninstall.
uninstaller-done-codex = Codex: en el archivo { $file }, borra la sección [mcp_servers.boxmybot].
uninstaller-done-guide = Los pasos también están en la guía descargable.
uninstaller-finish = Terminar
