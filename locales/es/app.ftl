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
window-failed = No se pudo abrir la ventana: { $reason }
autostart-read-failed = No se puede saber si se inicia al iniciar sesión: { $reason }
autostart-write-failed = No se puede cambiar el inicio al iniciar sesión: { $reason }
notifications-cleanup-failed = No se pudo borrar el registro del remitente de notificaciones: { $reason }

# Línea de comandos
cli-unknown-argument = Argumento desconocido: { $argument }
cli-no-background = Esta app no se ejecuta en segundo plano en esta plataforma.
cli-cleanup-only = --delete-data solo va con --uninstall y --uninstall-cleanup, --report solo con --uninstall-cleanup

# Archivos
lock-failed = No se puede usar el bloqueo { $path }: { $reason }
home-not-found = No se pudo determinar la carpeta personal del usuario.
directory-failed = No se pudo crear la carpeta { $path }: { $reason }
settings-invalid = Los ajustes de la app están dañados, por eso no se inició. Corrige el archivo { $path } o bórralo y vuelve a elegir la carpeta de proyectos. Detalles: { $reason }
settings-read-failed = No se pueden leer los ajustes { $path }: { $reason }
settings-write-failed = No se pueden guardar los ajustes { $path }: { $reason }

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
agent-setup-codex-copy = Copia la conexión
agent-setup-codex-copy-text = Tus opciones actuales en el texto se mantienen; solo se añade la conexión con BoxMyBot.
agent-setup-only-ours = No se puede leer el archivo { $path }, por eso aquí solo está la parte de BoxMyBot. ({ $reason })
agent-setup-copy = Copiar
agent-setup-copied = Copiado
agent-setup-paste = Pega el texto en el archivo de configuración
agent-setup-paste-text = Abre el archivo, selecciona todo el contenido ({ $keys }), pega en su lugar el texto copiado y guarda. La app no escribe en el archivo.
agent-setup-paste-part = Abre el archivo y añade la parte copiada. No borres el resto del archivo.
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
settings-ui-mode = Modo de la ventana:
ui-mode-beginner = principiante
ui-mode-advanced = avanzado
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
linux-disk-size = El disco de Linux ocupa { $size } en el equipo (medido { $when }).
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
diag-done-partial = Todo lo esencial funciona, { $count ->
    [one] 1 paso no se pudo comprobar
   *[other] { $count } pasos no se pudieron comprobar
}. El motivo está en el paso; vuelve a ejecutar la comprobación.
diag-done-failed = Algunos pasos fallaron. En cada uno se indica qué hacer.
diag-copy-ai = Copiar texto para la IA
diag-open-page = Abrir página de prueba
diag-skipped = omitido porque falló el paso { $step }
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
remote-title = Servidores remotos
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
remote-perm-write = leer y subir
remote-perm-delete = leer, subir y borrar
remote-write-warning = Al subir se sobrescribe el archivo con el mismo nombre en el servidor.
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
templates-prompt = Prompt inicial
templates-new-project = Nuevo proyecto desde plantilla
templates-new-name = Nombre de la carpeta
templates-choose = Elige una plantilla
templates-create = Crear proyecto
templates-refused = No se puede añadir la plantilla. { $reason }
template-bad-zip = El archivo no es un zip válido o está dañado. Vuelve a descargarlo.
template-too-big = La plantilla ocupa más de 50 MB.
template-not-template = El archivo no es una plantilla de BoxMyBot: le falta la descripción de plantilla boxmybot-template.yaml.
template-outside = La plantilla contiene un archivo fuera de su carpeta ({ $name }). Una plantilla así no se puede añadir con seguridad; pide al autor que la corrija.
template-link = La plantilla contiene un enlace a otro archivo ({ $name }); los enlaces no están permitidos en plantillas.
template-file-too-big = El archivo { $name } de la plantilla ocupa más de 100 MB.
template-unpacked-too-big = La plantilla ocupa más de 1 GB descomprimida.
template-git = La plantilla contiene una carpeta .git, que no debe estar en una plantilla. Pide al autor que la corrija.
template-missing-file = A la plantilla le falta el archivo { $name } al que hace referencia su descripción. Pide al autor que la corrija.
template-not-utf8 = El archivo { $name } de la plantilla no es texto en codificación UTF-8.
template-secret-value = La plantilla solo puede contener nombres de secretos, no contraseñas ni sus valores. Pide al autor de la plantilla que la corrija.
template-bad-manifest = La descripción de la plantilla (boxmybot-template.yaml) tiene errores; pide al autor que la corrija. Detalles: { $detail }
template-bad-id = El identificador de la plantilla (id) solo puede contener minúsculas a-z, números y guion.
template-older = Tienes añadida la versión { $added }; la versión { $version } no es más nueva y no se puede añadir.
template-gone = La plantilla { $template } ya no está añadida, así que no se puede crear el proyecto a partir de ella.
template-agree-first = Primero acepta la licencia.
templates-about = Autor { $author }, versión { $version }
templates-has-settings = La plantilla incluye ajustes del proyecto; los verás y confirmarás al crear el proyecto.
templates-protected = Estos archivos pueden ejecutar comandos por sí solos en el equipo. Marca solo los que sean de confianza; los demás no se crearán en el proyecto:
templates-license = Licencia de la plantilla
templates-agree = Acepto la licencia
templates-add-confirm = Añadir plantilla
templates-settings = Ajustes de la plantilla
templates-settings-hint = La plantilla sugiere estos ajustes del proyecto. Valen cuando los confirmes; desmarca lo que no quieras.
templates-item-network = Permitir la dirección o el conjunto { $item }
templates-item-server = Servidor remoto { $item } (la contraseña se añade en Servidores remotos)
templates-item-package = Instalar en Linux { $item }
templates-item-secret = Añade el secreto { $item }
templates-item-notes = Instrucciones para el agente: { $item }
templates-apply = Aplicar ajustes
template-settings-waiting = Pendiente de confirmar los ajustes de la plantilla
template-settings-request = El proyecto { $project } espera la confirmación de los ajustes de la plantilla
template-settings-show = Mostrar
templates-skip = No usar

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
template-first-state = Proyecto desde la plantilla { $name } { $version }

# Pantalla de bienvenida
welcome-title = Te damos la bienvenida a BoxMyBot
welcome-text = BoxMyBot da al agente acceso solo a la carpeta de proyectos y ejecuta los comandos en un Linux aislado. Si quieres separar al máximo tus datos del agente, puedes usar BoxMyBot en una cuenta aparte del equipo: así el agente no verá nada de tu cuenta habitual, ni siquiera si la app tuviera un error. En esta cuenta es más cómodo; en una aparte, más seguro.
welcome-this-account = Acepto, continuar en esta cuenta
welcome-separate = Quiero una cuenta aparte
welcome-license = Al continuar aceptas la licencia de la app. La app se ofrece tal cual, sin garantía.
welcome-license-show = Ver licencia
welcome-license-title = Licencia
welcome-license-failed = No se puede mostrar la licencia porque su archivo falta en la instalación o no se puede leer. Sin él, la app está incompleta. Vuelve a instalar BoxMyBot.
welcome-continue = Continuar
welcome-separate-text = Copia este texto en Claude u otro asistente de IA. Te guiará para crear la cuenta e instalar BoxMyBot en ella. Después quita BoxMyBot de esta cuenta.
welcome-copy = Copiar
welcome-uninstall = Quitar BoxMyBot de esta cuenta
welcome-back = Atrás
welcome-in-powershell = en PowerShell
welcome-in-terminal = en la terminal
welcome-ai-text = Ayúdame, por favor, paso a paso en { $system } a:
    1. crear una nueva cuenta del equipo sin permisos de administrador, solo para trabajar con un agente de IA,
    2. cambiar a esa cuenta,
    3. instalar BoxMyBot { $where } con este comando:
    { $command }
    Explícalo de forma sencilla, no soy técnico.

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
settings-backup-updated = Última actualización: { $when }
settings-backup-failed = No se pudo actualizar la copia de los ajustes. La app lo volverá a intentar sola.
settings-backup-gone = Falta en GitHub el repositorio con la copia. La app no lo volverá a crear sin ti; desactiva la copia y actívala de nuevo.
settings-backup-retry = Reintentar
settings-backup-into = Copiar en
settings-backup-add = Crear otra copia
settings-backup-name = Nombre de la copia:
settings-backup-name-hint = La copia se crea en este repositorio junto a las demás. El nombre debe ser único, de 60 caracteres como máximo.
settings-backup-name-invalid = El nombre de la copia debe tener de 1 a 60 caracteres y no puede coincidir con otra copia.
settings-backup-create = Crear
settings-backup-choose = Hay varias copias en GitHub. Elige en cuál hará copia este equipo:
settings-backup-continue = Continuar
settings-backup-last-from = última copia { $when }, desde el equipo { $computer }
settings-backup-empty = aún vacía
settings-backup-other = Otro equipo ya hizo copia en { $name }. Las copias se sobrescribirán. Vale el estado del equipo que hizo la última copia.
settings-backup-turn-off = Desactivar copia
settings-backup-off-text = La copia se desactivará. El repositorio de GitHub se conserva con su historial; puedes borrarlo en GitHub, en sus ajustes (Settings → Danger zone).
settings-backup-main = Copia principal

# Restaurar desde la copia (backup/R5)
settings-backup-offer = Has conectado GitHub. ¿Hacer copia de los ajustes?
settings-backup-consent = Acepto la copia de los ajustes
restore-title = Restaurar desde la copia
restore-one = En GitHub está la copia { $name } ({ $when }).
restore-choose = Hay varias copias en GitHub. Elige desde cuál restaurar:
restore-start = Restaurar desde la copia
restore-done = La restauración desde la copia se completó.
restore-templates = Plantillas restauradas: { $count }
restore-downloads = Descargando proyectos con copia: { $count }. El progreso se ve más arriba.
restore-missing = Estos proyectos no tienen copia y su carpeta no está en el equipo, por eso no se restauraron:
restore-without-code = Las contraseñas y secretos no se restauraron sin el código de recuperación. Vuelve a introducirlos en el detalle del proyecto:
restore-secret = { $name } (proyecto { $project })
restore-offers-hint = Las direcciones permitidas y los servidores remotos de la copia valen cuando los confirmes en el detalle del proyecto.
restore-close = Listo
restore-root-title = Carpeta de proyectos de la copia
restore-root-text = La copia usaba la carpeta de proyectos { $folder }. ¿Usarla también en este equipo?
restore-root-use = Usar esta carpeta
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
passwords-leaked = Las copias antiguas siguen en el historial del repositorio. Por eso, cambia estas contraseñas:
passwords-others = Las contraseñas de las copias { $backups } están cifradas con el código antiguo hasta que vuelvas a hacer copia desde sus equipos con el nuevo código.
vault-keyring = El llavero del sistema no está activo o está bloqueado, así que no se pueden guardar ni leer contraseñas. Desbloquéalo en la aplicación Contraseñas y claves, o cierra sesión y vuelve a entrar, y vuelve a intentarlo. ({ $reason })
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
problem-repeated = En BoxMyBot se repite el mismo error y probablemente alguna parte no funciona. El diagnóstico mostrará qué hacer.
problem-diagnostics = Ejecutar diagnóstico
