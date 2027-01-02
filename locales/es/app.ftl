# Textos de la app (SPEC.md §Překlady). Las claves son estables; solo cambia la redacción.

language-name = Español

# Ventana
close = Cerrar

# Carpeta de proyectos
root-title = Carpeta para tus proyectos
root-intro = El agente solo trabajará con esta carpeta. Cada subcarpeta es un proyecto.
root-chosen = Carpeta elegida:
root-becomes-projects = Estas subcarpetas serán proyectos y el agente tendrá acceso a ellas:
root-use = Usar esta carpeta
root-choose = Elegir otra carpeta
picker-opening = Abriendo…
root-default = Usar la carpeta predeterminada
root-change = Cambiar
root-change-note = Los datos de los proyectos de la carpeta actual se conservan. Volverán a valer si vuelves a ella.
root-cancel = Atrás
root-retry = Reintentar
root-open = Abrir carpeta
root-open-failed = No se puede abrir la carpeta: { $reason }
root-label = Carpeta de proyectos:
root-lost = La carpeta de proyectos no está disponible; el agente no puede trabajar con los proyectos.
root-overlaps-app = No se puede usar esta carpeta porque contiene archivos de BoxMyBot y el agente podría cambiar su configuración. Elige una carpeta aparte solo para proyectos.
root-network = No se puede usar una carpeta de red porque en ella no funcionan la papelera ni la detección de cambios. Elige una carpeta de este equipo.
root-not-folder = Esto no es una carpeta. Elige una carpeta de este equipo.
root-unavailable = La carpeta no está disponible ({ $reason }). Comprueba que existe y que tienes acceso.

# Proyectos
projects = Proyectos
projects-empty = Aún no hay ningún proyecto. Un proyecto es una subcarpeta de esta carpeta: créala en el equipo o pídeselo al agente.
projects-duplicate = { $path }: la carpeta «{ $name }» aparece dos veces (solo cambian mayúsculas y minúsculas)

projects-not-full-path = { $path }: en lugar de «{ $name }» debe ir la ruta completa de la carpeta del proyecto
project-attach-changed = Las carpetas han cambiado entretanto. Vuelve a elegir la carpeta.

# Acerca de
about = Acerca de
about-version = Versión { $version }
about-author = Creado por NašeApka
about-news = Novedades
about-no-news = Aún no hay cambios
change-new = Novedad
change-improvement = Mejora
change-change = Cambio
change-fix = Corrección

# Ajustes
settings = Ajustes
settings-theme = Apariencia:
theme-system = Según el sistema
theme-light = Claro
theme-dark = Oscuro
settings-language = Idioma:
language-system = Según el sistema
settings-update-check = Buscar actualizaciones
settings-repair = Reparar la app…
settings-autostart = Iniciar al iniciar sesión
settings-uninstall = Desinstalar BoxMyBot

# Desinstalación desde la ventana (Linux y macOS)
uninstall-title = Desinstalar { $app }
uninstall-text = La app se cerrará y se quitará del equipo. Los datos de inicio de sesión y secretos guardados se borran siempre.
uninstall-commands-run = Hay comandos del agente en segundo plano (por ejemplo, un servidor web). Al desinstalar se detendrán.
uninstall-delete-data = Borrar también los ajustes y Linux con todo lo que guardaron los proyectos ({ $size })
uninstall-kept = Las carpetas de proyectos y las copias en GitHub se conservan.
uninstall-agents = Quita tú la conexión en los agentes: en Claude, la extensión BoxMyBot; en Codex, la sección [mcp_servers.boxmybot] del archivo config.toml.
uninstall-trash = Mover la app a la papelera no borra los datos ni los datos de inicio de sesión.
uninstall-confirm = Desinstalar
technical-detail = Detalle técnico
uninstall-left = BoxMyBot está desinstalado, pero algo quedó en el equipo. Las carpetas de proyectos no han cambiado.
uninstall-left-passwords = No se pudieron borrar las contraseñas y secretos guardados porque el llavero del sistema no está activo o está bloqueado. Bórralos en la aplicación Contraseñas y claves; su nombre empieza por boxmybot/.
uninstall-left-passwords-macos = No se pudieron borrar las contraseñas y secretos guardados porque el llavero del sistema no está disponible. Bórralos en la aplicación Acceso a Llaveros.
uninstall-left-other = Quedó: { $item }
uninstall-failed = La desinstalación falló: { $reason }
uninstall-ok = OK
uninstall-done = { $app } está desinstalado.
uninstall-data-kept = Los ajustes y datos se conservan; bórralos con una nueva instalación y desinstalando con la casilla marcada.
# Qué más quedó tras desinstalar, frase propia de la app; vacío = nada.
uninstall-done-note = Las carpetas de proyectos no han cambiado. Quita la conexión en los agentes: en Claude, la extensión BoxMyBot; en Codex, la sección [mcp_servers.boxmybot] del archivo config.toml.
misplaced = BoxMyBot no se puede iniciar así. Instálalo con el comando de las instrucciones de la página de la app e inícialo desde la carpeta Aplicaciones.
uninstall-not-installed = La app no está instalada en el lugar habitual.

# Actualizaciones
update-available = Está disponible la versión { $version }
update-install = Actualizar
update-download = Descargar
update-failed = La actualización falló: { $reason }
update-checksum-mismatch = la suma de comprobación no coincide (esperada { $expected }, descargada { $actual })
update-size-mismatch = el tamaño no coincide (esperado { $expected } B, descargado { $actual } B)
update-bad-signature = la firma de la versión no coincide con la clave de NašeApka
update-wrong-app = la descripción de la versión pertenece a otra app ({ $app })
update-bad-package = la descripción de la versión tiene un paquete no válido { $name }
update-not-supported = en este sistema la app no se actualiza sola
update-installer-failed = no se puede iniciar el instalador: { $reason }
update-repair-unavailable = esta versión ya no se puede descargar para este equipo
repair-title = ¿Reparar { $app }?
repair-text = La app volverá a descargar e instalar su versión. Los ajustes y los datos se conservan.
repair-confirm = Reparar
repair-failed = La reparación ha fallado: { $reason }
repair-needs-update = Solo se puede reparar la versión más reciente. Actualice a la versión { $version }; así también se repara la app.
update-replace-failed = no se puede instalar la nueva versión, se mantiene la anterior: { $reason }

# Icono y ejecución en segundo plano
tray-open = Abrir
tray-quit = Salir

# Menú de la ventana en macOS
menu-about = Acerca de { $app }
menu-hide = Ocultar { $app }
menu-hide-others = Ocultar otros
menu-show-all = Mostrar todo
menu-close-window = Cerrar ventana
menu-quit = Salir de { $app }
tray-error = { $app }: algo no funciona
tray-stopped = { $app }: trabajo detenido
tray-stop-work = Detener trabajo
tray-resume = Continuar
stop-work = Detener trabajo
resume-work = Continuar
work-stopped = El trabajo está detenido. Los agentes no pueden hacer nada y Linux está apagado hasta que pulses Continuar.
work-stopped-nothing = No había nada en marcha.
work-stopped-transfer = Transferencia interrumpida en el proyecto { $project }: { $command } (archivos transferidos: { $files }, { $size }). El destino puede estar incompleto.
work-stopped-push = Envío interrumpido en el proyecto { $project }: { $command } (enviado { $size }). La copia puede estar incompleta.
work-stopped-command = Interrumpido en el proyecto { $project }: { $command } (duró { $time })
ran-seconds = { $count } s
ran-minutes = { $count } min
tray-attention = { $app }: tienes una solicitud pendiente
notice-still-running = La app sigue funcionando en el área de notificación. Ciérrala desde el menú del icono.
notice-still-running-macos = La app sigue funcionando en la barra superior. Ciérrala desde el menú del icono.
notice-still-running-linux = La app sigue funcionando en segundo plano. Ciérrala con el botón Salir de la ventana o desde el menú del icono, si el escritorio lo muestra.
window-quit = Salir
notice-window-failed = No se pudo abrir la ventana.
notice-project-request = { $request }. Permítelo o recházalo en la ventana de BoxMyBot.
project-request-open = El agente { $client } pide acceso al proyecto { $project }
project-request-create = El agente { $client } pide crear el proyecto { $project }
project-request-create-template = El agente { $client } pide crear el proyecto { $project } a partir de la plantilla { $template }
grants = Proyectos permitidos
grants-empty = Ningún agente tiene aún un proyecto permitido. El agente pide el proyecto y tú lo permites aquí en la ventana.
grant-line = { $project } – { $client }{ $count ->
    [1] { "" }
   *[other] , { $count } permisos
}, permitido { $granted }, último uso { $used }, caduca en { $days ->
    [one] { $days } día
   *[other] { $days } días
}
grant-revoke = Quitar
notice-domain-request = El agente del proyecto { $project } pide acceso a una dirección de internet. Permítelo o recházalo en la ventana de BoxMyBot.
core-lost = La app en segundo plano dejó de funcionar.
core-lost-advice = Haz clic en Iniciar de nuevo; si se repite, reinicia el equipo.
core-restart = Iniciar de nuevo
core-connection-failed = Falló la conexión con la app en segundo plano: { $reason }
core-not-responding = La app en ejecución no responde: { $reason }
previous-version-still-running = La versión anterior de la app no se cerró en un minuto. Ciérrala y vuelve a iniciar la app.
core-still-running = La app en ejecución no se cerró a tiempo.
core-pipe-failed = No se puede abrir la conexión para la ventana: { $reason }
core-icon-failed = No se puede mostrar el icono de la app: { $reason }
window-already-open = La ventana de la app ya está abierta.
starting-title = BoxMyBot se está iniciando…
starting-step-check-data = Comprobando los datos de la app
starting-step-clean-up = Limpiando tras un trabajo interrumpido
starting-step-services = Iniciando Linux y la conexión con el agente
starting-antivirus = El primer inicio tras una actualización puede tardar varios minutos porque el antivirus revisa los archivos nuevos. No tiene que hacer nada.
starting-slow = El inicio tarda más de lo habitual. No tiene que hacer nada.
starting-failed-title = BoxMyBot no se pudo iniciar
starting-failed-text = La app no funciona ahora y el agente no puede conectarse. Cierre la ventana e inicie BoxMyBot de nuevo.
starting-failed-detail = Detalle técnico
window-failed = No se pudo abrir la ventana: { $reason }
autostart-read-failed = No se puede saber si se inicia al iniciar sesión: { $reason }
autostart-write-failed = No se puede cambiar el inicio al iniciar sesión: { $reason }
notifications-cleanup-failed = No se pudo borrar el registro del remitente de notificaciones: { $reason }

# Línea de comandos
cli-unknown-argument = Argumento desconocido: { $argument }
cli-no-background = Esta app no se ejecuta en segundo plano en esta plataforma.
cli-confirm-only = --confirm solo se usa con --quit
cli-cleanup-only = --delete-data solo va con --uninstall y --uninstall-cleanup, --report solo con --uninstall-cleanup

# Archivos
lock-failed = No se puede usar el bloqueo { $path }: { $reason }
home-not-found = No se pudo determinar la carpeta personal del usuario.
directory-failed = No se pudo crear la carpeta { $path }: { $reason }
settings-invalid = Los ajustes de la app están dañados, por eso no se inició. Corrige el archivo { $path } o bórralo y vuelve a elegir la carpeta de proyectos. Detalles: { $reason }
settings-read-failed = No se pueden leer los ajustes { $path }: { $reason }
settings-write-failed = No se pueden guardar los ajustes { $path }: { $reason }
quit-confirm-title = ¿Salir de { $app }?

# Secretos del proyecto
secret-invalid-name = El nombre solo puede contener mayúsculas sin acentos, números y guion bajo, y no puede empezar por un número.
secret-reserved-name = La app usa este nombre para configurar el entorno. Elige otro.
secret-too-short = El valor debe tener al menos 4 caracteres; uno más corto no se puede ocultar con seguridad en la salida.
secret-too-long = El valor es demasiado largo. Caben como máximo 2560 bytes (una letra con acento ocupa dos).
secret-invalid-value = El valor contiene un carácter no permitido.

# Servidor MCP local y conector
mcp-failed = No se puede iniciar el servidor MCP: { $reason }
mcp-tool-failed = La herramienta falló por un error de la app.
mcp-stop-timeout = las llamadas en curso no terminaron a tiempo
connector-not-running = { $app } no está en marcha. Iníciala y vuelve a intentarlo.
connector-interrupted = Se interrumpió la conexión con { $app }. La llamada puede haberse realizado; comprueba el resultado antes de repetir.
connector-unsupported = El conector { $connector } no sirve para esta versión de la app ({ $app }). Vuelve a preparar la conexión según las instrucciones de la ventana de la app.
connector-session-lost = La nueva versión de la app no continúa la sesión anterior. Reinicia el agente.

# Agentes conectados
agents = Agentes
agents-empty = Aún no se ha conectado ningún agente.
agent-seen = { $name }: última conexión { $when }
ago-now = ahora mismo
ago-minutes = hace { $count } min
ago-hours = hace { $count } h
ago-days = { $count ->
    [1] hace 1 día
   *[other] hace { $count } días
}

# Instrucciones para conectar agentes
agent-setup-open = Conectar agente
agent-setup-choice = Conexión con el agente
agent-setup-choice-text = ¿Qué agente quieres conectar? Puedes conectar los dos.
agent-setup-terminal = Las instrucciones valen para la aplicación Claude Desktop (chat y pestaña Code) y para ChatGPT/Codex. No cubren Claude Code en la terminal.
agent-setup-title = Conexión: { $agent }
agent-setup-next = Continuar
agent-setup-back = Atrás
agent-setup-skip = Omitir
agent-setup-done = Listo
agent-setup-step = { $number }. { $text }
agent-setup-author = NašeApka
agent-setup-extension = El agente trabaja con tus proyectos a través de BoxMyBot: archivos, comandos en un Linux aislado y navegador.
agent-setup-claude-extension = Instala la extensión
agent-setup-claude-extension-text = La app guarda la extensión boxmybot.mcpb en Descargas y te la muestra. No abras el archivo; instálalo en Claude con los pasos de abajo.
agent-setup-save-extension = Guardar extensión
agent-setup-extension-saved = Guardado: { $path }
agent-setup-install-settings = En Claude, haz clic abajo a la izquierda en tu nombre y elige Settings.
agent-setup-install-extensions = Elige Desktop app, luego Extensions y Advanced settings.
agent-setup-install-file = Haz clic en Install extension, elige boxmybot.mcpb en Descargas y haz clic en Preview.
agent-setup-install-confirm = Haz clic en Install y confirma Install en la siguiente ventana.
agent-setup-extension-not-shown = La extensión está guardada en { $path }, pero no se pudo mostrar en la carpeta. ({ $reason })
agent-setup-codex-copy = Copie el bloque de ajustes
agent-setup-codex-copy-text = El bloque contiene solo la conexión con BoxMyBot; sus demás opciones del archivo se quedan como están.
agent-setup-copy = Copiar
agent-setup-copied = Copiado
agent-setup-paste = Pega el texto en el archivo de configuración
agent-setup-paste-text = Abra el archivo (créelo si falta), pegue el bloque al final y guarde. La aplicación no escribe en el archivo por sí misma.
agent-setup-paste-notepad = Si el Bloc de notas ofrece crear el archivo, elige Sí.
agent-setup-open-file = Abrir archivo
agent-setup-file-missing = El archivo { $path } aún no existe. Inicia primero el agente o crea el archivo en un editor de texto y pega en él el texto copiado.
agent-setup-restart = Reinicia el agente
agent-setup-restart-text = Cierra { $agent } por completo, también desde el icono junto al reloj, y vuelve a iniciarlo. Después pídele: «Muéstrame los proyectos de BoxMyBot».
agent-setup-waiting = Esperando la conexión
agent-setup-late = { $agent } aún no se ha conectado. Comprueba que hiciste todos los pasos y cierra el agente por completo y vuelve a iniciarlo.
agent-setup-again = Reintentar
agent-setup-connected = Conectado: { $agent }, última vez { $when }
agent-setup-other = Se conectó { $agent } ({ $when }). La app no conoce este agente.
agent-setup-know = Conviene saber
agent-setup-know-project = Al empezar el chat, el agente pide un proyecto. Permites o rechazas la solicitud en la ventana de BoxMyBot y puedes quitar el permiso en cualquier momento.
agent-setup-know-tools = El agente puede preguntar si puede usar las herramientas de BoxMyBot. Permítelas.
agent-setup-know-outside = BoxMyBot solo vigila lo que el agente hace a través de él. Lo demás se configura directamente en el agente.
agent-setup-know-liability = BoxMyBot no responde de las consecuencias de lo que tú permitas al agente.
agent-setup-remove-claude = Quita la conexión en Claude: Settings, Desktop app, Extensions, BoxMyBot, Uninstall.
agent-setup-remove-codex = Quita la conexión borrando la sección [mcp_servers.boxmybot] del archivo de configuración.
instructions-title = Texto para las instrucciones del proyecto en Claude o ChatGPT (opcional)
instructions-text = En este proyecto trabaja a través de BoxMyBot, proyecto { $project }.

request-title = El agente pide acceso a una dirección de internet
request-project = Proyecto: { $project }
request-address = { $domain } · { $protocol } · puerto { $port }
request-reason = El agente lo justificó así:
request-wildcard = El asterisco permite todas las direcciones que terminan en .{ $base }, pero no { $base } en sí.
request-risk-data = El agente puede enviar datos del proyecto a la dirección permitida.
request-risk-ssh = Permitir la transferencia de archivos por SSH también permite ejecutar comandos en ese servidor, si el servidor lo permite.
request-risk-tcp = En otra conexión TCP, la app no sabe qué se transmite.
request-risk-uploads = Cualquiera puede subir contenido a estas direcciones; el agente puede descargar de ahí cualquier cosa que alguien haya subido.
request-set = La dirección pertenece al conjunto { $set }: { $hosts }
request-allow = Permitir
request-deny = Rechazar
request-allow-set = Permitir todo el conjunto { $set }
detail-back = Volver a proyectos
detail-file-invalid = El archivo projects.yaml tiene un error; vale su última versión correcta: { $reason }
detail-published = Direcciones publicadas
detail-published-none = El agente aún no ha publicado ninguna web.
detail-open-risk = La página la creó el agente; las direcciones permitidas no se aplican a ella en tu navegador.
detail-open = Abrir
detail-unpublish = Desactivar
detail-port-occupied = El puerto fijo { $port } está ocupado por otro programa. La web está temporalmente en otra dirección.
detail-exceptions = Direcciones permitidas además de la lista predeterminada
detail-exceptions-none = Aún no hay direcciones permitidas.
detail-from-agent = sugerida por el agente
detail-remove = Quitar
detail-domain-hint = por ejemplo example.com
detail-add = Añadir
detail-domain-address = Escribe solo el dominio: { $domain }
detail-domain-ip = No se puede permitir una dirección numérica; escribe un nombre, por ejemplo example.com.
detail-domain-invalid = Dominio no válido. Escribe un nombre como example.com o *.example.com.
detail-wildcard-protocol = El asterisco solo se puede usar con los protocolos https y http.
detail-port-invalid = El puerto debe ser un número de 1 a 65535; con el protocolo tcp es obligatorio.
detail-sets = Conjuntos de direcciones
detail-set-newer = Nueva versión del conjunto. Se añade: { $added }. Se quita: { $removed }.
detail-set-accept = Aceptar la nueva versión
detail-blocked = Conexiones bloqueadas (marca para permitir)
detail-blocked-none = Aún no hay conexiones bloqueadas.
detail-blocked-allow = Permitir
detail-default-list = Lista predeterminada (vale para todos los proyectos)
detail-open-file = Abrir archivo de configuración
reason-not-allowed = el dominio no está permitido
reason-protocol-not-allowed = el dominio solo está permitido para otro protocolo o puerto
reason-local-network = lleva a la red local; solo se puede permitir escribiendo el nombre exacto
reason-this-computer = la dirección de este equipo nunca está disponible
reason-address-without-name = conexión a una dirección sin nombre
detail-init-git = Activar git
detail-no-git = Los archivos de este proyecto no están protegidos. Lo que el agente sobrescriba o borre no se puede recuperar en BoxMyBot. Pon en el proyecto copias, no los únicos originales, y activa el guardado de versiones.
detail-secrets = Secretos
detail-secrets-warning = El agente puede obtener estos secretos, porque los reciben sus comandos. Guarda solo datos con permisos limitados que se puedan anular fácilmente.
detail-secrets-empty = El proyecto aún no tiene ningún secreto.
detail-secrets-hint = Los comandos del proyecto reciben el secreto como variable de entorno con el mismo nombre. Una vez guardado, el valor no se vuelve a mostrar; solo se puede reemplazar o borrar. El cambio vale para los comandos que se inicien después.
secret-name = Nombre
secret-value = Valor
secret-save = Guardar secreto
secret-replace = Reemplazar
secret-delete = Borrar
secrets-unavailable = El almacén de contraseñas del sistema no está disponible; los secretos no se pueden guardar ni pasar a los comandos.
secrets-unavailable-linux = El almacén de contraseñas del sistema no está disponible; los secretos no se pueden guardar ni pasar a los comandos. Desbloquea el llavero en la aplicación Contraseñas y claves, o cierra sesión y vuelve a entrar. Después vuelve a abrir este proyecto.
secrets-read-failed = No se pudieron cargar los secretos del almacén de contraseñas: { $reason }
detail-grants = Permisos de los agentes
detail-grants-empty = Ningún agente tiene permitido este proyecto.
antivirus-blocked = Linux no se inició: el sistema bloqueó una parte de BoxMyBot ({ $component }). Probablemente la bloqueó el antivirus.
installation-incomplete = Linux no se inició: a la instalación de BoxMyBot le falta { $component }. La instalación está incompleta; vuelve a instalar BoxMyBot.
antivirus-copy = Copiar texto para la IA
antivirus-copied = El texto está en el portapapeles. Pégalo en Claude u otro asistente de IA.
antivirus-unknown = el sistema no indica ninguno
antivirus-sha-unknown = no se pudo determinar; está en la descripción de la versión
antivirus-ai-text =
    Ayúdame, por favor, con la aplicación BoxMyBot de NašeApka. El sistema no inició uno de sus componentes; probablemente lo bloqueó el antivirus.

    Componente: { $component }
    Qué indica el sistema: { $reason }
    Antivirus: { $antivirus }
    Carpeta de la aplicación: { $folder }
    Versión de la aplicación: { $version }
    Versión en GitHub: { $release }
    Huella SHA-256 publicada del archivo: { $sha }

    Explícame paso a paso:
    1. Cómo compruebo que el archivo del disco tiene exactamente esta huella SHA-256 publicada (si el archivo falta, cómo lo recupero reinstalando).
    2. Solo si la huella coincide: cómo permito en mi antivirus únicamente la carpeta de la aplicación BoxMyBot, nada más.
    3. Cómo informo al fabricante del antivirus de un falso positivo.
    No quiero desactivar el antivirus; por favor, no lo desactives ni siquiera temporalmente.
missing-title = No se encuentra la carpeta del proyecto
missing-text = La carpeta del proyecto { $project } ha desaparecido. BoxMyBot no borró nada y detuvo el trabajo de los agentes en el proyecto.
missing-path = Ubicación original: { $path }
missing-attach = Vincular a «{ $folder }»
missing-attach-other = Elegir otra carpeta…
missing-no-free = En la carpeta raíz no hay ninguna carpeta sin datos propios.
missing-deleted = Borré la carpeta: borrar los datos
missing-still-gone = La carpeta sigue sin estar en la ruta original. Devuélvela allí o elige otra opción.
missing-will-return = Devolveré la carpeta a su sitio
missing-cancel-hint = Cancelar = decido más tarde; el aviso volverá a aparecer.
missing-delete-confirm = ¿Borrar para siempre los datos del proyecto { $project }? Se borrarán los ajustes y permisos en BoxMyBot y la carpeta personal y el usuario del proyecto en Linux. La copia en GitHub se conserva.
missing-delete-yes = Sí, borrar los datos
missing-delete-back = Atrás
missing-row = { $project }: carpeta no encontrada
missing-delete-data = Borrar datos
linux-disk-size = El disco de Linux ocupa { $size } en el ordenador.
detail-home-size = Espacio en Linux: la carpeta personal del proyecto ocupa { $size } (medido { $when }).

# Diagnóstico
diag-title = Comprobar que todo funciona
diag-open = Comprobar que todo funciona
diag-progress = Paso { $step } de { $count }
diag-waiting = en espera
diag-again = Ejecutar de nuevo
diag-running = en curso…
diag-ok = correcto
diag-done-ok = Todo funciona.
diag-done-ok-not-installed = Todo funciona. Los complementos que no están instalados no se comprobaron; el paso indica por qué.
diag-done-partial = Todo lo esencial funciona, { $count ->
    [one] 1 paso no se pudo comprobar
   *[other] { $count } pasos no se pudieron comprobar
}. El motivo está en el paso; vuelve a ejecutar la comprobación.
diag-done-failed = Algunos pasos fallaron. En cada uno se indica qué hacer.
diag-copy-ai = Copiar texto para la IA
diag-open-page = Abrir página de prueba
diag-skipped = omitido porque falló el paso «{ $step }»
diag-step-linux = Linux
diag-step-files = Archivos
diag-step-command = Comando
diag-step-web = Servidor web
diag-step-internet = Internet
diag-step-allowed = Dominio permitido
diag-step-denied = Dominio no permitido
diag-step-browser = Navegador normal
diag-step-agent = Agente
diag-advice-linux = Linux no arrancó en BoxMyBot. Reinicia el equipo y vuelve a ejecutar la comprobación; si se repite, copia el texto para la IA.
diag-advice-files = Linux no ve bien los archivos. Vuelve a ejecutar la comprobación; si se repite, copia el texto para la IA.
diag-advice-command = Un comando en Linux no dio el resultado esperado. Vuelve a ejecutar la comprobación; si se repite, copia el texto para la IA.
diag-advice-web = El servidor web de Linux no se puede abrir en este equipo. Comprueba si otro programa bloquea las direcciones locales y vuelve a ejecutar la comprobación.
diag-advice-built-in-browser = El servidor web funciona, pero el navegador integrado de BoxMyBot no se inició o no mostró la página, así que el agente no verá cómo son las páginas. Usa Copiar texto para la IA y pide ayuda.
diag-advice-internet = El equipo no está conectado a internet. Revisa el wifi o el cable y vuelve a ejecutar la comprobación.
diag-advice-allowed = Internet funciona, pero la app bloqueó la conexión desde Linux. Copia el texto para la IA y envíalo al soporte.
diag-advice-denied = La app dejó pasar una conexión a una dirección no permitida. Detén el trabajo de los agentes y contacta con el soporte.
diag-advice-browser = La página de prueba no respondió desde el navegador. Haz clic en Abrir página de prueba y deja que cargue.
diag-browser-waiting = Haz clic en Abrir página de prueba; se espera al navegador.
diag-browser-not-clicked = sin comprobar: nadie hizo clic en Abrir página de prueba o la página no respondió en 30 s
diag-advice-agent = aún sin conectar: conecta Claude o Codex con BoxMyBot y vuelve a ejecutar la comprobación
diag-work-stopped = El trabajo está detenido; podrás ejecutar la comprobación tras pulsar Continuar.
diag-test-url = Abre en el navegador la página de prueba (se espera 60 s): { $url }

# Servidores remotos
remote-empty = El proyecto no tiene ningún servidor remoto. El agente puede sugerir uno o puedes añadirlo tú.
remote-add = Añadir servidor
remote-edit = Editar
remote-delete = Borrar
remote-test = Probar conexión
remote-testing = Probando conexión…
remote-test-ok = La conexión funciona.
remote-waiting = pendiente de confirmar
remote-confirmed = confirmado
remote-no-secret = falta la contraseña o la clave
remote-name = Nombre
remote-protocol = Protocolo
remote-host = Servidor
remote-port = Puerto
remote-user = Usuario
remote-auth = Inicio de sesión
remote-auth-password = Contraseña
remote-auth-key = Clave
remote-password = Contraseña
remote-password-keep = La contraseña está guardada; rellénala solo para cambiarla.
remote-dir = Carpeta en el servidor
remote-permission = El agente puede
remote-perm-read = solo leer
remote-perm-write = leer, subir y borrar
remote-write-warning = La escritura significa que el agente puede subir, sobrescribir y borrar archivos en el servidor. Sincronizar una carpeta también borra en el servidor los archivos que no están en el proyecto, sin importar quién los creó.
remote-host-keys = Pegar las huellas del servidor a mano (SHA256:… o líneas de known_hosts)
remote-host-keys-later = BoxMyBot te mostrará la huella del servidor para confirmarla en la primera conexión.
remote-dir-hint = El agente no podrá salir de esta carpeta.
remote-error-name = Escribe un nombre de 60 caracteres como máximo.
remote-error-host = Escribe la dirección del servidor, p. ej. ftp.example.cz, sin ruta ni espacios.
remote-error-user = Escribe el usuario.
remote-error-dir = Escribe la ruta completa empezando por barra, p. ej. /www, sin «..».
remote-error-host-keys = Las huellas no tienen el formato correcto. Cada línea debe ser SHA256:… o una línea de known_hosts.
remote-new-key = Crear clave
remote-public-key = Pon la clave pública en el servidor (en ~/.ssh/authorized_keys):
remote-copy = Copiar
remote-save = Guardar y confirmar
remote-cancel = Cancelar
remote-trust = Confirmar huella { $fingerprint }
remote-advice-unreachable = El servidor no está disponible. Comprueba la dirección y el puerto.
remote-advice-host-key = El servidor se presentó con una huella desconocida. Verifica la huella con el proveedor del servidor y confírmala.
remote-advice-host-key-changed = ¡La huella del servidor ha cambiado! Verifica con el proveedor que el cambio es correcto y solo entonces confírmala.
remote-advice-certificate = El servidor no tiene un certificado válido para esta dirección. La app no transfiere por conexiones sin cifrar.
remote-advice-login = El inicio de sesión falló. Comprueba el nombre y la contraseña; con clave, pon la clave pública en el servidor.
remote-advice-missing-dir = La carpeta no existe en el servidor. Comprueba la ruta.
remote-advice-permission = Faltan permisos para la carpeta. Verifica los permisos con el proveedor.
remote-advice-other = La conexión falló. El motivo aparece bajo este consejo.

# Plantillas
templates-title = Plantillas de proyectos
templates-empty = Aún no hay ninguna plantilla. Una plantilla es un archivo zip del autor de un curso o de un compañero.
templates-add = Añadir plantilla…
templates-drop-hint = También puedes arrastrar el archivo de la plantilla a la ventana.
templates-remove = Quitar
templates-new-project = Nuevo proyecto desde plantilla
templates-new-name = Nombre de la carpeta
templates-choose = Elige una plantilla
templates-create = Crear proyecto
templates-refused = No se puede añadir la plantilla. { $reason }
template-new-version-refused = No se puede subir la nueva versión: { $reason }
template-bad-zip = El archivo no es un zip válido o está dañado. Vuelve a descargarlo.
template-too-big = La plantilla ocupa más de 50 MB.
template-outside = La plantilla contiene un archivo fuera de su carpeta ({ $name }). Una plantilla así no se puede añadir con seguridad; pide al autor que la corrija.
template-link = La plantilla contiene un enlace a otro archivo ({ $name }); los enlaces no están permitidos en plantillas.
template-file-too-big = El archivo { $name } de la plantilla ocupa más de 100 MB.
template-unpacked-too-big = La plantilla ocupa más de 1 GB descomprimida.
template-git = La plantilla contiene una carpeta .git, que no debe estar en una plantilla. Pide al autor que la corrija.
template-gone = La plantilla { $template } ya no está añadida, así que no se puede crear el proyecto a partir de ella.
templates-protected = Estos archivos pueden ejecutar comandos por sí solos en el equipo. Marca solo los que sean de confianza; los demás no se crearán en el proyecto:
templates-add-confirm = Añadir plantilla

# Borrado y restauración
delete-project = Borrar proyecto
delete-project-title = ¿Borrar el proyecto { $name }?
delete-project-text = La carpeta del proyecto irá a la papelera del sistema, desde donde puedes recuperarla (la carpeta recuperada será un proyecto nuevo).
    Se borrará para siempre: la carpeta personal en Linux, los secretos, las direcciones permitidas y conexiones bloqueadas, los servidores remotos con sus contraseñas y claves, los ajustes y los puertos.
    El repositorio de GitHub se conserva.
delete-project-confirm = Borrar proyecto
delete-project-trash-failed = No se puede mover la carpeta a la papelera; no se borró nada: { $reason }
delete-project-done = El proyecto está borrado; la carpeta está en la papelera.
delete-project-unpushed = Los últimos cambios del proyecto aún no tienen copia en GitHub. Tras borrarlo, solo quedarán en la carpeta de la papelera.
delete-project-maybe-unpushed = Puede que los últimos cambios del proyecto aún no tengan copia en GitHub. Tras borrarlo, solo quedarán en la carpeta de la papelera.
reset-env = Restablecer entorno
reset-env-title = ¿Restablecer el entorno del proyecto { $name }?
reset-env-text = Se borrará la carpeta personal del proyecto en Linux: entorno de Python, herramientas instaladas del proyecto y archivos temporales. Se detendrán los comandos en marcha y los servidores publicados del proyecto. La carpeta del proyecto en el equipo no cambia.
reset-env-confirm = Restablecer entorno
reset-env-done = El entorno del proyecto está restablecido; el agente lo preparará de nuevo la próxima vez.
cancel = Cancelar
diag-test-page = BoxMyBot: la página de prueba funciona, puedes cerrar la ventana.

# Pantalla de bienvenida
welcome-title = Te damos la bienvenida a BoxMyBot
welcome-text = BoxMyBot da a un agente de IA acceso solo a la carpeta de proyectos y ejecuta sus comandos en un Linux aparte. Así el agente puede trabajar por su cuenta sin llegar a sus otros archivos ni al resto del equipo.
welcome-license = Al continuar aceptas la licencia de la app. La app se ofrece tal cual, sin garantía.
welcome-license-show = Ver licencia
welcome-license-title = Licencia
welcome-license-failed = No se puede mostrar la licencia porque su archivo falta en la instalación o no se puede leer. Sin él, la app está incompleta. Vuelve a instalar BoxMyBot.
welcome-continue = Continuar
# Estado del trabajo en el proyecto
activity-idle = El agente no está trabajando
activity-working = Trabajando: { $client }
activity-last = { $client }, última vez { $ago }
activity-linux-running = Linux está en marcha
activity-linux-starting = Linux se está iniciando
activity-linux-unused = Linux está en marcha; este proyecto aún no lo usa
activity-linux-work-stopped = Linux está apagado; el trabajo está detenido
activity-linux-stopped = Linux está apagado; se iniciará con la siguiente solicitud del agente
activity-background = Comandos en segundo plano: { $count }
activity-connected = Agentes conectados: { $count }

# Linux en la ventana
tray-stop-linux = Apagar Linux
settings-memory = Memoria para Linux
settings-memory-mb = { $mb } MB
settings-memory-hint = Más memoria ayuda a los comandos exigentes. Se aplica la próxima vez que se inicie Linux. Se ofrece como máximo la mitad de la memoria del equipo.
linux-title = Linux
linux-stop = Apagar Linux
linux-stop-title = ¿Apagar Linux?
linux-stop-text = Hay comandos del agente en segundo plano (por ejemplo, un servidor web). Al apagar Linux se detendrán y las direcciones publicadas dejarán de funcionar. La siguiente solicitud del agente volverá a iniciar Linux.
linux-stop-confirm = Apagar Linux
quit-title = ¿Salir de BoxMyBot?
quit-text = Hay comandos del agente en segundo plano (por ejemplo, un servidor web). Al salir de BoxMyBot se detendrán y las direcciones publicadas dejarán de funcionar.
quit-confirm = Salir
secret-saving = Guardando…
secret-save-failed = No se pudo guardar ni eliminar el secreto { $name }. { $reason } Código de error: { $code }
secret-deleting = Borrando…
secret-delete-title = ¿Borrar el secreto?
secret-delete-text = ¿Borrar el secreto { $name }? El valor no se podrá recuperar; la app no lo tiene en ningún otro sitio.

## Copia en GitHub (features/github/backup.md)
github-open = Copia en GitHub
github-title = Copia en GitHub
github-intro = Puedes hacer copia de los proyectos en repositorios privados de GitHub, con todos los estados y versiones guardados. Primero conecta tu cuenta de GitHub. Iniciarás sesión en el navegador; BoxMyBot no verá tu contraseña de GitHub.
github-no-account = ¿Aún no tienes cuenta de GitHub?
github-signup = Crear cuenta gratis
github-connect = Conectar GitHub
github-starting = Preparando el inicio de sesión…
github-code-intro = En la página de GitHub, escribe este código y confirma el acceso para BoxMyBot:
github-copy-open = Copiar código y abrir GitHub
github-copied = El código está en el portapapeles; pégalo en la página.
github-waiting = Esperando la confirmación en GitHub…
github-denied = No se permitió el acceso en GitHub. Puedes volver a intentarlo.
github-expired = El código caducó antes de que confirmaras el acceso. Vuelve a intentarlo.
github-try-again = Reintentar
github-connected = Cuenta de GitHub conectada: { $login }
github-connected-hint = La copia se activa en el detalle del proyecto.
github-disconnect = Desconectar GitHub
github-disconnect-confirm = Al desconectar, los proyectos dejarán de enviarse a GitHub. No se borran los proyectos ni los repositorios de GitHub.
github-back = Atrás
github-disconnected = GitHub está desconectado. También puedes revocar el acceso directamente en GitHub:
github-revoke = Abrir permisos de aplicaciones en GitHub

# Copia del proyecto en GitHub (github/R3, github/R5, github/R9, github/R10)
backup-title = Copia en GitHub
backup-last = Última copia: { $when }
backup-never = La copia está activada; aún no se ha enviado nada.
backup-repository = Repositorio: { $repository }
backup-turn-on = Activar copia
backup-turn-off = Desactivar copia
backup-off = La copia está desactivada. El agente no la volverá a activar por su cuenta. Repositorio: { $repository }
backup-connect-first = Podrás activar la copia cuando conectes GitHub en la ventana Copia en GitHub.
backup-not-connected = GitHub no está conectado; los cambios no se envían. Conéctalo en la ventana Copia en GitHub.
backup-unpushed = Puede que los últimos cambios aún no tengan copia. Pide al agente que los guarde y los envíe.
backup-copy-message = Copiar mensaje para el agente
backup-agent-message = En el proyecto «{ $name }», guarda por favor el estado actual y envíalo a la copia en GitHub.
backup-confirm-title = ¿Activar la copia del proyecto { $name }?
backup-confirm-text = El proyecto ya tiene su propio git. Se enviará a GitHub todo el historial, incluidos los archivos ya borrados del proyecto. Las conexiones y ramas existentes no cambian.
backup-reading = Buscando los repositorios del proyecto en GitHub…
backup-where = Dónde hacer la copia:
backup-new-repository = En un nuevo repositorio privado
backup-new-only = La copia irá a un nuevo repositorio privado.
backup-failed = No se pudo activar o desactivar la copia: { $reason }
backup-request-title = El agente pide la copia del proyecto
backup-request-text = El agente quiere activar la copia del proyecto { $project } en GitHub. El proyecto tiene su propio git, así que decides tú.
backup-request-open = Abrir y decidir
notice-backup-request = El agente pide la copia del proyecto { $project } en GitHub.
withheld-intro = La app no escribió en la carpeta estos archivos de GitHub. Los programas del equipo pueden ejecutar comandos por sí solos según ellos. Añádelos solo si los entiendes.
withheld-show = Mostrar
withheld-title = Archivo { $path } de GitHub
withheld-warning = Los programas del equipo (editor, agente) pueden ejecutar comandos por sí solos según este archivo. Añádelo solo si entiendes su contenido y estás de acuerdo.
withheld-add = Añadir archivo al proyecto
withheld-read-failed = No se pudo cargar el archivo: { $reason }
withheld-binary = Archivo binario, { $size } bytes. No se puede mostrar el contenido.
withheld-failed = No se pudo añadir el archivo: { $reason }
download-open = Descargar proyectos de GitHub
download-title = Descargar proyectos de GitHub
download-intro = Elige los repositorios. Cada uno se descarga en una carpeta nueva dentro de la carpeta raíz de proyectos, con todo el historial y la copia activada. Las carpetas existentes no cambian.
download-reading = Cargando repositorios de GitHub…
download-read-failed = No se pudieron cargar los repositorios: { $reason }
download-search = Buscar:
download-none = La cuenta no tiene repositorios.
download-start = Descargar seleccionados ({ $count })
download-progress = Descarga de proyectos
download-waiting = { $repository }: en espera
download-running = { $repository }: descargando…
download-done = { $repository }: descargado
download-exists = { $repository }: omitido, ya existe una carpeta con ese nombre
download-failed = { $repository }: falló ({ $reason })
github-token-missing = GitHub no está conectado. Vuelve a conectarlo en la ventana Copia en GitHub.
backup-missing = El proyecto no tiene la copia activada.

# Copia de los ajustes (backup/R1, backup/R6, backup/R7)
settings-backup-title = Copia de los ajustes
settings-backup-connect = Podrás activar la copia de los ajustes cuando conectes GitHub en la ventana Copia en GitHub.
settings-backup-working = Trabajando con GitHub…
settings-backup-off = La copia de los ajustes está desactivada.
settings-backup-what = La app crea un repositorio privado en tu GitHub y guarda en él la lista de proyectos, las excepciones de red y los servidores remotos. Las contraseñas y secretos solo se copian cifrados con el código de recuperación, cuando lo crees.
settings-backup-turn-on = Activar copia
settings-backup-not-now = Ahora no
settings-backup-on = La copia de los ajustes está activada.
settings-backup-failed = No se pudo actualizar la copia de los ajustes. La app lo volverá a intentar sola.
settings-backup-unreachable = No se puede acceder a GitHub. Compruebe la conexión a internet e inténtelo de nuevo.
settings-backup-action-failed = No se pudo completar la acción. Inténtelo de nuevo.
settings-backup-gone = Falta en GitHub el repositorio con la copia. La app no lo volverá a crear sin ti; desactiva la copia y actívala de nuevo.
settings-backup-retry = Reintentar
settings-backup-turn-off = Desactivar copia de la configuración
settings-backup-off-text = La copia se desactivará. El repositorio de GitHub se conserva con su historial; puedes borrarlo en GitHub, en sus ajustes (Settings → Danger zone).
# Restaurar desde la copia (backup/R5)
settings-backup-offer = Has conectado GitHub. ¿Hacer copia de los ajustes?
settings-backup-consent = Acepto la copia de los ajustes
restore-title = Restaurar desde la copia
restore-start = Restaurar desde la copia
restore-done = La restauración desde la copia se completó.
restore-templates = Plantillas restauradas: { $count }
restore-downloads = Descargando proyectos con copia: { $count }. El progreso se ve más arriba.
restore-missing = Estos proyectos no tienen copia y su carpeta no está en el equipo, por eso no se restauraron:
restore-without-code = Las contraseñas y secretos no se restauraron sin el código de recuperación. Vuelve a introducirlos en el detalle del proyecto:
restore-secret = { $name } (proyecto { $project })
restore-offers-hint = Las direcciones permitidas y los servidores remotos de la copia valen cuando los confirmes en el detalle del proyecto.
restore-close = Listo
restore-offer-title = Permisos de la copia
restore-offer-text = La copia contiene direcciones permitidas y servidores remotos de este proyecto. Valen cuando los confirmes.
restore-offer-domains = Direcciones permitidas
restore-offer-set = conjunto { $set }
restore-offer-servers = Servidores remotos
restore-offer-all = Confirmar todo a la vez
restore-offer-picked = Confirmar seleccionados

# Cambios y versiones en el detalle (github/R14, github/R15, github/R16)
changes-title = Cambios y versiones
changes-no-git = Los cambios y versiones solo se guardan en proyectos con git.
changes-init-git = Activar versiones
changes-unknown = El estado de los cambios se mostrará cuando Linux esté en marcha. Linux no se inicia solo para mostrarlo.
changes-stale = Último estado conocido ({ $when }); Linux no está en marcha.
changes-error = La operación falló: { $reason }
changes-unusual = Git está en un estado inusual: { $reason }
changes-current = Cambio en curso
changes-current-line = { $name } · creado { $date } · estados guardados: { $states }
changes-none = No hay ningún cambio en curso.
changes-accept = Aceptar
changes-postpone = Aplazar
changes-discard = Descartar
changes-conflict = No se puede aceptar el cambio por un conflicto. La rama principal no cambió. El conflicto está en los archivos:
changes-conflict-message = En el proyecto «{ $name }» no se puede aceptar el cambio «{ $change }» por un conflicto. Resuelve el conflicto, guarda el estado y vuelve a aceptar el cambio.
changes-postponed = Cambios aplazados
changes-postponed-line = { $name } · aplazado, creado { $date }
changes-resume = Continuar
changes-versions = Versiones
changes-no-versions = Aún no hay ninguna versión.
changes-version-line = Versión { $number } · { $date }
changes-unversioned = En la rama principal hay cambios aceptados sin versión.
changes-create-version = Crear versión
changes-files = Archivos del proyecto
changes-restore = Volver a un estado anterior
changes-restore-hint = Devuelve los archivos a un estado guardado del cambio en curso, a un cambio aceptado o a una versión. El estado actual se guarda antes, así que no se pierde nada.
changes-kind-saved = estado guardado
changes-kind-accepted = cambio aceptado
changes-kind-version = versión
changes-discard-title = ¿Descartar el cambio?
changes-discard-text = El cambio desaparecerá de la lista. Sus estados guardados quedan en el historial de git, así que se pueden encontrar.
changes-restore-title = ¿Volver los archivos a un estado anterior?
changes-restore-text = El estado actual se guarda antes. Los archivos de .gitignore y los archivos protegidos no cambian.
changes-confirm = Continuar
backup-unpushed-sure = Los últimos cambios aún no tienen copia. Pide al agente que los guarde y los envíe.

# Código de recuperación (backup/R3, backup/R4, backup/R5)
code-page-title = BoxMyBot: código de recuperación de la copia
code-page-why = Con este código restaurarás las contraseñas y secretos copiados en un equipo nuevo. Sin el código no se pueden restaurar; NašeApka no lo conoce y no puede volver a enviarlo.
code-page-how-title = Cómo restaurar
code-page-how = En el equipo nuevo, instala BoxMyBot, conecta GitHub en la ventana Copia en GitHub y elige Restaurar desde la copia. Cuando la app pida el código, cópialo a mano, pégalo o carga una imagen con este QR.
code-page-keep = Guarda el código fuera de este equipo, por ejemplo impreso en casa. Quien tenga el código y acceso a tu GitHub podrá leer las contraseñas copiadas.
code-mail-body = Código de recuperación de la copia de BoxMyBot: { $code }
    Con este código restaurarás las contraseñas copiadas en un equipo nuevo: en BoxMyBot conecta GitHub, elige Restaurar desde la copia e introduce el código. Sin el código no se pueden restaurar las contraseñas.
restore-code = Introduce el código de recuperación (escríbelo, pégalo desde el correo o carga una imagen con el QR):
restore-code-picture = Cargar imagen con QR
restore-code-picture-failed = No se encontró el código de recuperación en la imagen. Prueba con una foto más nítida o escribe el código.
restore-without-code-button = Continuar sin código
restore-secrets-done = Contraseñas y secretos restaurados: { $count }
code-typo-group = Hay una errata en el código, probablemente en el grupo { $group }.
code-bad-character = El carácter «{ $character }» no puede estar en el código de recuperación.
code-typo = El código tiene otra longitud o varias erratas. Revísalo entero, por favor.
code-not-this = El código está bien escrito, pero no pertenece a esta copia. ¿Tienes un código más reciente?
code-none = La copia aún no tiene código de recuperación.

# Copia de contraseñas (backup/R2, backup/R3, backup/R4)
passwords-title = Copia de contraseñas
passwords-off = Las contraseñas y secretos aún no se copian. La copia de contraseñas se activa con un código de recuperación.
passwords-warning = Quien tenga el código de recuperación y acceso a tu GitHub podrá leer las contraseñas copiadas. Recomendamos activar la verificación en dos pasos en GitHub y en el correo.
passwords-create = Crear código de recuperación
passwords-existing = La copia ya tiene un código de recuperación de otro equipo. Introdúcelo; no se crea uno nuevo:
passwords-code-intro = Código de recuperación para restaurar las contraseñas. Guárdalo; puedes usar las dos formas:
passwords-print = Imprimir página
passwords-mail = Abrir en el correo
passwords-copy = Copiar texto del mensaje
passwords-save = Guardar la página con el código como archivo
passwords-no-sending = La app no envía correos. Envía el mensaje desde tu programa de correo.
passwords-saved = La página con el código está guardada: { $path }
passwords-type-back = Escribe el código del correo o del papel:
passwords-confirm = Confirmar
passwords-wrong = El código no coincide. Comprueba que no te hayas equivocado en ningún carácter. La copia de contraseñas aún no está activada.
passwords-on = Las contraseñas y secretos se copian cifrados con el código de recuperación.
passwords-replace = Reemplazar código perdido
passwords-leak = El código se ha filtrado
passwords-code-new = El código coincide. La copia de contraseñas está activada con el nuevo código; el código antiguo no abre las copias nuevas.
passwords-code-first = El código coincide. La copia de contraseñas está activada.
passwords-leaked = Las copias antiguas siguen en el historial del repositorio. Por eso, cambia estas contraseñas:
vault-keyring = El llavero del sistema está bloqueado, no funciona o no tiene un llavero predeterminado, así que las contraseñas no se pueden guardar ni leer. Desbloquéelo en la aplicación Contraseñas y claves, o cree allí un llavero nuevo y establézcalo como predeterminado; después inténtelo de nuevo.
vault-unreadable = No se pueden leer las contraseñas y secretos guardados (falta la clave en el Llavero o el archivo está dañado). Puedes borrarlos en Ajustes y volver a introducirlos.
vault-delete = Borrar contraseñas y secretos guardados
linux-slow = Linux funciona en un modo de software más lento porque la app no tiene acceso a la virtualización del procesador (/dev/kvm). Los comandos del agente funcionan igual, solo tardan más.
linux-slow-understood = Entendido

# Registros de actividad
logs-title = Registros
logs-text = Los registros se quedan en este equipo. No se envían a ningún sitio y los antiguos se borran solos.
logs-preview = Ver contenido
logs-preview-title = Contenido de los registros
logs-contains = Los registros no contienen contraseñas, contenido de archivos ni salida de comandos. Contienen horas, nombres de programas ejecutados, direcciones de servidores remotos y dominios.
logs-save = Guardar en archivo
logs-saved = El archivo está guardado. Puedes pasarlo al soporte o a tu IA.
logs-disk-full = No hay suficiente espacio en el disco. Libera espacio y vuelve a intentarlo.
logs-save-failed = No se puede guardar el archivo. Elige otro lugar y vuelve a intentarlo. ({ $reason })
logs-read-failed = No se pueden leer los registros. Vuelve a intentarlo. ({ $reason })
logs-file-type = Registros de BoxMyBot (*.jsonl)
logs-try-again = Reintentar

# Partes de la app que fallan
problem-core-crashed = BoxMyBot se cerró inesperadamente la última vez. Los comandos del agente en curso se interrumpieron; ahora vuelve a funcionar. Si se repite, ejecuta el diagnóstico.
problem-window-crashed = La ventana de BoxMyBot se cerró inesperadamente. El agente pudo seguir trabajando. Si se repite, ejecuta el diagnóstico.
problem-linux-crashed = Linux se cerró inesperadamente y los comandos del agente se interrumpieron. Se iniciará de nuevo con la siguiente solicitud del agente. Si se repite, ejecuta el diagnóstico.
problem-linux-not-responding = Linux lleva dos minutos sin responder; los comandos del agente probablemente están parados. Espera un momento o apaga Linux; se iniciará de nuevo con la siguiente solicitud del agente.
problem-browser-crashed = El navegador integrado se cerró inesperadamente, así que el agente no recibió la captura de la página. Puede volver a intentarlo. Si se repite, ejecuta el diagnóstico.
problem-browser-out-of-memory = Linux cerró el navegador integrado por falta de memoria. El navegador necesita al menos 1024 MB de memoria para Linux; auméntala en Ajustes (Linux se reinicia).
problem-open-settings = Abrir Ajustes
problem-repeated = En BoxMyBot se repite el mismo error y probablemente alguna parte no funciona. El diagnóstico mostrará qué hacer.
repaired-system-disk = La parte del sistema de Linux estaba dañada, así que la he creado de nuevo. Sus proyectos y carpetas personales no han cambiado. Los complementos se están instalando de nuevo; los paquetes que pidió el agente, los volverá a pedir.
repaired-system-swap = La sustitución de la parte del sistema de Linux se interrumpió. La he creado de nuevo; sus proyectos y carpetas personales no han cambiado y los complementos se están instalando de nuevo.
repaired-addon-install = La instalación de un complemento se interrumpió. He deshecho los cambios a medias; puede volver a instalar el complemento.
repaired-addon-uninstall = La desinstalación de un complemento se interrumpió. He deshecho los cambios a medias; el complemento sigue instalado.
repaired-install-package = La instalación de un paquete para el agente se interrumpió. He deshecho los cambios a medias; el agente puede volver a pedir el paquete.
repaired-app-install = La instalación de BoxMyBot se interrumpió. El programa se ha quedado en una versión completa y sigue funcionando.
problem-system-repair-failed = La parte del sistema de Linux está dañada y crearla de nuevo no ha ayudado. Ejecute el diagnóstico y pruebe Reparar.
problem-diagnostics = Ejecutar diagnóstico

# Add-ons (features/app/addons.md)
addon-browser-name = Navegador
addon-browser-description = Chromium en Linux, en el que el agente hace una captura de una página del proyecto y encuentra sus errores. Ocupa unos 750 MB.
addon-request = El agente { $client } en el proyecto { $project } necesita el complemento { $addon }
notice-addon-request = { $request }. Instálelo o rechácelo en la ventana de BoxMyBot.
addon-install = Instalar
addon-deny = Rechazar
addon-uninstall = Desinstalar
addon-retry = Reintentar
addon-install-again = Instalar de nuevo
addon-interrupted-turned-off = La instalación se interrumpió al apagar Linux.
addon-interrupted-restarted = La instalación se interrumpió por un reinicio de Linux.
addon-interrupted-stopped-work = La instalación se interrumpió al detener el trabajo.
addon-interrupted-app-ended = La instalación se interrumpió al cerrar la app.
addon-interrupted-crashed = La instalación se interrumpió porque Linux terminó inesperadamente.
addon-stop-interrupts = Se está instalando el complemento { $addon }. Apagar lo interrumpe y el complemento queda sin instalar.
addon-installing-wait = Trabajando en ello. Espere un momento; el agente espera hasta que el complemento esté listo.
addon-done = Listo
addon-stopped = El trabajo está detenido; los complementos se podrán cambiar después de Reanudar.
addon-state-not-installed = no instalado
addon-state-installing = instalando
addon-state-uninstalling = desinstalando
addon-state-installed = instalado
addon-state-installed-size = instalado, ocupa { $size }
addon-state-failed = falló
addon-state-waiting = esperando a que termine la instalación de { $addon }
addon-uninstall-failed = La desinstalación no se ha completado: { $reason }
addon-uninstall-failed-disk-full = No hay suficiente espacio en el disco.
addon-uninstall-failed-other = El sistema de paquetes ha rechazado la desinstalación.
addon-failed-no-internet = La instalación falló: el equipo no está conectado a internet. Vuelva a intentarlo cuando tenga conexión.
addon-failed-repository-error = La instalación falló: el repositorio de Debian no entregó los paquetes. Vuelva a intentarlo más tarde.
addon-failed-disk-full = La instalación falló: no hay suficiente espacio en el disco. Libere espacio y vuelva a intentarlo.
addon-failed-check-failed = El complemento se instaló pero no funcionó, así que se volvió a quitar. Vuelva a intentarlo.
settings-addons = Complementos
diag-browser-not-installed = omitido: el complemento Navegador no está instalado; instálelo en Ajustes solo si lo necesita
diag-addon-installing = El complemento { $addon } se está instalando ahora; vuelva a ejecutar la comprobación cuando termine.

# Speed of Linux in Windows (features/sandbox/linux.md)
acceleration-fast = Linux funciona con virtualización rápida.
acceleration-slow = Linux funciona en el modo de software lento.
acceleration-slow-off = Linux funcionará en el modo de software lento.
acceleration-fast-off = Linux funcionará con virtualización rápida.
acceleration-enable = Acelerar
acceleration-offer = Linux puede funcionar mucho más rápido con la función Windows Hypervisor Platform. Windows pedirá derechos de administrador y después hará falta reiniciar el equipo, cuando usted decida.
acceleration-enabling = Activando la aceleración; confirme la pregunta de Windows sobre derechos de administrador.
acceleration-restart = La aceleración empezará tras reiniciar Windows. Hasta entonces Linux funciona en el modo lento.
acceleration-firmware-off = La virtualización está desactivada en la configuración BIOS/UEFI del equipo. Actívela allí; sin ella Linux funciona más lento.
acceleration-failed = No se pudo activar la aceleración ({ $reason }). Linux sigue en el modo lento.
acceleration-refused = Windows no recibió el consentimiento del administrador, la aceleración no se activó. Linux funcionará en modo lento; puede activarla más tarde en Ajustes.
acceleration-unusable = Windows Hypervisor Platform está activada, pero Linux no pudo usarla porque no arrancó con ella. Por eso Linux funciona en el modo lento.
acceleration-on = Windows Hypervisor Platform está activada.
settings-acceleration = Aceleración de Linux
acceleration-turn-on = Activar
acceleration-not-now = Ahora no
acceleration-later = También puede activarlo más tarde en Ajustes.
details = Detalles
template-empty = La plantilla está vacía, no contiene ningún archivo.
templates-content = Contenido de la plantilla: { $files } archivos, { $size } en total. Así aparecerá en un proyecto nuevo:
templates-more = … y { $count } elementos más
agent-setup-codex-done = Ya está configurado.
agent-setup-codex-show = Mostrar ajustes
agent-setup-codex-differs = El archivo { $path } tiene una conexión con BoxMyBot, pero difiere en: { $keys }. Sustituya esta tabla por el bloque corregido de abajo.
agent-setup-codex-current = Ahora en el archivo:
agent-setup-codex-invalid = El archivo { $path } no es una configuración válida; el error está en la línea { $line }. Corríjalo y después pegue en él el bloque.
agent-setup-codex-unreadable = El archivo { $path } no se puede leer ({ $reason }). Cuando se pueda abrir, pegue en él el bloque.
agent-setup-paste-replace = Abra el archivo, sustituya la tabla [mcp_servers.boxmybot] por el bloque copiado y guarde. La aplicación no escribe en el archivo por sí misma.
detail-home-size-none = Espacio en Linux: el tamaño de la carpeta personal del proyecto aún no se ha medido.
remote-row = Servidores remotos ({ $count })
remote-row-waiting = El agente propuso un servidor; espera su confirmación
remote-request = El agente propuso el servidor remoto { $server } en el proyecto { $project }; espera su confirmación.
remote-request-show = Mostrar

# Záloha nastavení ve vrstvách (backup/R7)
settings-backup-backed-up = Copia guardada { $when }.
settings-backup-pending = Pendiente de enviar.
settings-backup-code-changed = Se ha creado un nuevo código de recuperación en otro ordenador. Las contraseñas y los perfiles del navegador de este ordenador no se guardan hasta que introduzca el nuevo código abajo. El resto de la configuración se sigue sincronizando.
settings-backup-computers = Ordenadores que guardan en la copia:
settings-backup-computer = { $name }, la última vez { $when }
settings-backup-this-computer = (este ordenador)
backup-notice = El elemento { $item } se cambió en el ordenador { $computer }. Su valor { $value } se ha sobrescrito.
backup-notice-secret = El elemento { $item } se cambió en el ordenador { $computer }. Su valor se ha sobrescrito.
backup-notice-ok = Entendido
backup-item-update-check = Comprobación de nuevas versiones
backup-item-theme = Apariencia
backup-item-language = Idioma
backup-item-vm-memory-mb = Memoria para Linux
backup-item-template = plantilla { $name }
backup-item-profile = perfil del navegador { $name }
backup-item-secret = secreto { $name } (proyecto { $project })
backup-item-password = contraseña del servidor { $name } (proyecto { $project })
backup-item-domain = dirección permitida { $name } (proyecto { $project })
backup-item-set = conjunto de direcciones { $name } (proyecto { $project })
backup-item-server = servidor remoto { $name } (proyecto { $project })
backup-value-deleted = (eliminado)
backup-value-default = (predeterminado)
backup-value-present = (definido)
passwords-leaked-profiles = Estos perfiles del navegador estaban en la copia. Cierre en ellos la sesión de los servicios (en el navegador del perfil o terminando todas las sesiones en el servicio):
restore-found = Hay una copia de la configuración en GitHub. Este ordenador toma de ella la configuración compartida de la aplicación.
restore-projects = Elija los proyectos que quiere descargar en este ordenador:
restore-projects-later = Los proyectos no elegidos se quedan en la copia; descárguelos más tarde con Descargar proyecto de la copia en la lista de proyectos.
restore-project-backup = { $name } (copia en GitHub { $repository })
restore-project-no-backup = { $name } (sin copia en GitHub, solo se conecta una carpeta existente con el mismo nombre)
later-download = Descargar proyecto de la copia
later-none = Todos los proyectos de la copia ya están en este ordenador.
later-start = Descargar los seleccionados

# Cierre de un proyecto (projects/R19)
close-project = Cerrar proyecto
close-project-running = Cerrando el proyecto…
close-project-done = El proyecto está cerrado. El agente conserva el acceso y vuelve a usar el proyecto con su próxima petición.
close-project-done-no-agent = El proyecto está cerrado. Ahora ningún agente tiene permiso para él.
close-project-no-commands = No se estaba ejecutando ningún comando.
close-project-commands = Comandos terminados ({ $count }): { $list }
close-project-published = Los servidores publicados en los puertos { $ports } han terminado.
close-project-browser = El navegador del proyecto se ha cerrado.
close-project-profile-saved = El perfil de navegador «{ $name }» está guardado en la copia de seguridad y desconectado.
close-project-profile-detached = El perfil de navegador «{ $name }» está desconectado, pero no se ha guardado en la copia de seguridad.
close-project-git = Archivos sin guardar: { $unsaved }, estados sin enviar a GitHub: { $unpushed }.
close-project-git-no-backup = Archivos sin guardar: { $unsaved }. La copia de seguridad en GitHub no está activada.
close-project-no-git = El proyecto no tiene git.
close-project-git-unknown = No se ha podido averiguar el estado de git.
close-project-not-saved = BoxMyBot no guarda ni envía estos cambios.
close-project-failed = No se ha podido cerrar el proyecto: { $reason }

## Perfiles del navegador (browser/R10–R13)
profiles-title = Perfiles del navegador
profiles-empty = Todavía no hay ningún perfil. Un perfil guarda los inicios de sesión en servicios para el navegador de un proyecto.
profiles-col-name = Perfil
profiles-col-mode = Modo para el agente
profiles-col-project = Conectado al proyecto
profiles-col-backup = Copia de seguridad
profiles-not-attached = sin conectar
profiles-local-only = Los perfiles solo están en este ordenador. Si se pierde el ordenador, sus inicios de sesión no se recuperarán.
profiles-backup-link = Gestión de la copia de seguridad en GitHub
profiles-selected = Perfil seleccionado: { $name }
profiles-new = Nuevo perfil
profiles-rename = Cambiar nombre
profiles-rename-save = Guardar nombre
profiles-delete = Eliminar
profiles-name = Nombre del perfil
profiles-create = Crear
profile-mode = Modo para el agente
profile-mode-view-only = Solo ver
profile-mode-full-control = Control total
profile-mode-view-only-text = Solo ver: el agente puede abrir direcciones y hacer capturas. La propia página puede enviar algo ya al cargarse.
profile-mode-full-control-text = Control total: el agente también puede hacer clic y rellenar formularios.
profile-backup-local-only = solo aquí
profile-backup-done = con copia
profile-backup-done-at = con copia { $when }
profile-backup-pending = pendiente de envío
profile-backup-too-large = demasiado grande para la copia ({ $size })
profile-restored-notice = El perfil { $name } se ha recuperado de la copia de seguridad. Puede que los servicios hayan invalidado los inicios de sesión entretanto. Si es así, vuelva a iniciar sesión en el perfil.
profile-name-length = El nombre del perfil debe tener de 1 a { $max } caracteres.
profile-name-taken = Ya existe un perfil llamado { $name }.
profile-delete-attached = El perfil { $name } no se puede eliminar, está conectado al proyecto { $project }. Desconéctelo en el detalle del proyecto o cierre el proyecto.
profile-attached-elsewhere = El perfil { $name } está conectado al proyecto { $project }. No se puede conectar aquí. Desconéctelo en el proyecto { $project } o cierre allí el proyecto.
profile-project-has-one = El perfil { $name } ya está conectado al proyecto. Desconéctelo primero.
profile-attach = Conectar
profile-detach = Desconectar
detail-browser = Navegador del proyecto
detail-profile-choose = Perfil del navegador:
detail-profile-none = Elija un perfil
detail-profile-name = Perfil: { $name }
detail-profile-mode = Modo para el agente: { $mode }
detail-profile-attached = Conectado a este proyecto.
detail-profile-without = Un proyecto sin perfil usa un navegador sin datos guardados.
detail-profile-make-in-settings = Cree un perfil en Ajustes, en la sección Perfiles del navegador.
detail-browser-open = Abrir navegador
detail-browser-opens = Se abre en una pestaña de su navegador habitual.
detail-browser-addon-install = Instalar el complemento Navegador
detail-browser-addon-installing = Se está instalando el complemento Navegador…
delete-project-profile-stays = El perfil del navegador conectado { $name } se queda en Ajustes y se desconecta.
delete-project-profile = Eliminar también el perfil del navegador { $name }
browser-window-title = Navegador del proyecto { $project }
browser-window-profile = Perfil: { $name }
browser-window-no-profile = sin perfil, los datos no se guardan
browser-window-agent-not-using = El agente no usa el navegador
browser-window-starting = Linux se está iniciando…
browser-window-preparing = Preparando el navegador… Se está instalando el complemento Navegador; la ventana se abrirá al terminar.
browser-window-failed = No se pudo iniciar el navegador:
browser-window-closed = El navegador está cerrado. Vuelva a abrirlo en el detalle del proyecto.
close-project-git-last-known = Último estado conocido de { $when } (los archivos pueden haber cambiado desde entonces):
close-project-git-not-known = Estado de git sin averiguar. Se averiguará en el próximo trabajo en el proyecto.

# Data in an older format (features/app/distribution.md §Aktualizace)
format-outdated-title = Los datos de la aplicación son de una versión anterior
format-outdated-text = Esta versión de BoxMyBot no lee datos guardados por una versión anterior o distinta (el primero: { $path }), por eso no se inicia con ellos.
format-outdated-safe = Empezar de nuevo mueve los datos de la aplicación a una carpeta backup-<hora> junto a ellos y la aplicación empieza desde cero. No se borra nada y las carpetas de los proyectos no cambian.
format-start-over = Empezar de nuevo
format-close = Cerrar
format-start-over-failed = No se pudieron mover los datos, no ha cambiado nada: { $reason }
format-start-over-kept = El BoxMyBot en ejecución sigue funcionando, los datos no se han movido.

browser-memory-low = El navegador necesita al menos 1024 MB de memoria para Linux. Con menos, Linux lo cierra.
browser-memory-raise = Aumentar la memoria de Linux a 1024 MB
browser-memory-raise-confirm = Linux se reinicia y los comandos en curso de los proyectos terminan. Puede cambiar la memoria más tarde en Ajustes.
browser-memory-raise-commands = Terminarán los comandos en segundo plano de estos proyectos:
browser-memory-raise-continue = Aumentar y reiniciar
browser-window-ended = El navegador en Linux se cerró. Ábralo de nuevo en el detalle del proyecto.
diag-advice-browser-memory = Linux cerró el navegador integrado de BoxMyBot por falta de memoria. Aumente la memoria de Linux en Ajustes (al menos 1024 MB) y vuelva a ejecutar la comprobación.
diag-advice-addon-failed = La instalación del complemento Navegador falló, así que no se intentó la captura. Instala el complemento de nuevo en Ajustes › Complementos (Reintentar).

notice-template-request = El proyecto { $project } puede recibir una nueva versión de la plantilla { $template }. Decida en la ventana de BoxMyBot.
backup-item-template-link = Enlace de la plantilla { $name }
backup-item-project-template = Plantilla del proyecto { $project }
template-link-invalid = No se puede actualizar la plantilla: el enlace ya no es válido, por ejemplo tras darse de baja de un curso. El proyecto no ha cambiado.
template-source-unavailable = El origen de la plantilla no responde ahora. La aplicación lo intentará de nuevo en la próxima comprobación.
template-version-bad = La versión { $version } del origen es defectuosa: { $reason }.
template-link-not-https = El enlace debe empezar por https:// y contener la dirección de un servidor.
template-sha-mismatch = el zip no coincide con la suma sha256 de la lista de versiones.
template-record-mismatch = boxmybot-template.yaml del zip tiene otro id u otra version que la lista de versiones.
template-no-git = El proyecto no tiene git, así que no se puede incorporar la nueva versión de la plantilla. Active git y confirme de nuevo.
template-status-removed = La plantilla se quitó de la lista; el proyecto no recibirá más versiones.
template-saved-state = Antes de incorporar la plantilla { $name } { $version }
template-save-failed = No se pudo guardar el estado del proyecto, la incorporación no empezó: { $reason }
template-already-added = La plantilla { $name } ya está en la lista.
template-other = El archivo es otra plantilla.
template-link-other = El enlace pertenece a otra plantilla. Pegue el enlace a la plantilla { $name }.
template-not-newer = La versión { $new } no es más reciente que { $old }.
template-manifest-bad = El archivo boxmybot-template.yaml de la plantilla no es YAML válido en UTF-8. Pida al autor que lo corrija.
template-manifest-id = A boxmybot-template.yaml le falta un id válido con forma de UUID. Pida al autor que lo corrija.
template-manifest-name = A boxmybot-template.yaml le falta name, o tiene más de 60 caracteres. Pida al autor que lo corrija.
template-manifest-version = A boxmybot-template.yaml le falta una version válida (por ejemplo "1.0" entre comillas). Pida al autor que lo corrija.
template-manifest-key = A boxmybot-template.yaml le falta un public_key válido (la clave pública ssh-ed25519 del autor). Pida al autor que lo corrija.
template-signature-unsigned-warning = ATENCIÓN: la versión no tiene la firma del autor. Puede que no venga del autor de la plantilla.
template-signature-other-key-warning = ATENCIÓN: la versión está firmada con una clave distinta de la anterior. Puede que no venga del autor de la plantilla.
template-signature-author = firmada por el autor
template-signature-unsigned = sin firma
template-signature-other-key = firmada con otra clave
template-signature-result = Firma de la versión { $version }: { $result }
template-signature-version-warning = Versión { $version }: { $warning }
template-signature-accept-anyway = Aceptar de todos modos
template-signature-needs-user = La versión no tiene la firma del autor; solo Aceptar de todos modos la acepta.
template-no-manifest = En la raíz del zip falta boxmybot-template.yaml con el identificador, el nombre y la versión de la plantilla. Pida al autor que lo corrija.
templates-origin-file = desde un archivo
templates-origin-link = desde el enlace { $host }
templates-version = versión { $version }
templates-about = { $origin }, { $size }, añadida el { $date }
templates-new-version = Subir una versión nueva…
templates-new-version-confirm = Subir la versión nueva
templates-link-missing = La plantilla no tiene un enlace guardado. Péguelo de nuevo.
templates-paste-link = Pegar un enlace nuevo
templates-save-link = Guardar el enlace
templates-link-label = Plantilla desde un enlace:
templates-link-reading = Leyendo el enlace…
templates-link-add = Añadir desde el enlace…
template-request-title = Nueva versión de la plantilla { $template } para el proyecto { $project }
template-request-versions = El proyecto tiene la versión { $applied }, la nueva es { $newest } ({ $origin }). Versiones por incorporar: { $missing }.
template-request-changes = Mostrar los cambios
template-request-version = Versión { $version }
template-request-no-instructions = Sin instrucciones de migración.
template-request-added = Archivos añadidos: { $files }
template-request-changed = Archivos cambiados: { $files }
template-request-removed = Archivos quitados: { $files }
template-request-protected = Estos archivos pueden ejecutar comandos por sí solos en el equipo: { $files }
template-request-protected-confirm = Confío en ellos, tomarlos de la plantilla
template-request-confirm = Confirmar
templates-preview-about = Versión { $version } { $origin }
templates-updates = Nueva versión de la plantilla { $name }, hasta ahora { $version }.
template-detail-title = Plantilla
template-detail-applied = { $name }, versión incorporada { $version }
template-detail-check = Buscar una versión nueva
template-detail-migrating = Incorporación en curso: incorporadas { $done } de { $total }, versiones pendientes: { $versions }. El estado del proyecto antes de la incorporación está guardado y puede volver a él.
template-detail-waiting = Una versión nueva espera confirmación.
template-detail-up-to-date = La plantilla está al día.
template-detail-kept = Ha cambiado { $path }, por eso la aplicación no tomó su nueva versión { $version }.
template-detail-compare = Comparar
template-compare-about = − archivo actual, + versión { $version } de la plantilla
template-first-state = Proyecto a partir de la plantilla { $name } { $version }
missing-row-downloading = { $project } – descargando de la copia de seguridad
changes-linux-restarted = Linux se ha reiniciado mientras tanto. Inténtelo de nuevo.
diag-repair = Reparar
repair-app = Reparar la app…
report-problem = Informar de un problema
report-text = Envíe el mensaje al soporte desde su propio programa de correo; BoxMyBot no envía nada por sí mismo. El mensaje no contiene contraseñas ni contenido de archivos.
report-attach = Adjuntar el archivo de registros
report-mail = Abrir correo
report-copy = Copiar texto
report-no-mail = No se puede abrir el programa de correo. Copie el texto y envíelo a podpora@naseapka.cz; guarde el archivo de registros con Guardar en archivo.
report-attach-sentence = Adjunte, por favor, el archivo { $file } que BoxMyBot guardó en { $folder }.
project-broken = Los comandos del proyecto no se pueden iniciar: falta un intérprete o el entorno de Python está roto.
repair-project-title = ¿Reparar el entorno del proyecto { $name }?
repair-project-text = Se eliminará la carpeta personal del proyecto (bibliotecas instaladas, cachés, historial de comandos). Los archivos de la carpeta del proyecto se conservan.
