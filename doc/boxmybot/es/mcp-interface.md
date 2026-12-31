# Interfaz MCP

Descripción completa de lo que la app ofrece al agente a través de MCP. Las
herramientas las usa el agente por su cuenta; tú solo le dices qué quieres
hacer. Esta descripción sirve al instructor y a quien quiera entender qué hace
el agente.

La app ofrece solo **herramientas** (tools). Los otros dos tipos de oferta que
conoce MCP no los tiene: ni **resources** (recursos) ni **prompts**
(instrucciones preparadas). Además, al conectarse, envía al agente las reglas de
trabajo que resumen este documento.

<a id="common-rules"></a>

## Reglas comunes

**Solicitud de proyecto y token.** El agente trabaja solo en los proyectos que
el usuario le ha permitido en la ventana de la app. Al principio del chat pide
el proyecto con la herramienta `request_project` y, tras el permiso, recibe un
**token** (un texto que empieza por `bmb_`). Toda llamada, excepto
`list_projects` y `request_project`, tiene el parámetro obligatorio `token`; el
token vale solo para su proyecto. El agente recuerda el token de cada proyecto
por separado; la app no recuerda ningún proyecto seleccionado entre llamadas.
El token deja de valer cuando el usuario retira el permiso en la ventana o
cuando pasan 7 días sin usarlo. Entonces la llamada devuelve
`project_access_required` y el agente vuelve a pedirlo.

**Detener el trabajo.** La respuesta `user_stopped` significa que el usuario ha
detenido todo el trabajo en la app. El agente no repite la llamada y espera al
usuario.

**Rutas.** Las herramientas de archivos trabajan solo en la carpeta del
proyecto. La ruta se escribe desde ella, por ejemplo `obrazky/logo.png`. El
mismo lugar es también `~/project/obrazky/logo.png`. Además, `read_file` lee
archivos temporales de `~/tmp/`. Cualquier otra cosa termina en error.

**Lugares en Linux.** Los comandos ven más lugares que las herramientas de
archivos:

| Lugar | Para qué sirve | Permanente |
|---|---|---|
| `~/project` | carpeta del proyecto, los mismos archivos que en Windows | sí, es tuya |
| `~` (carpeta personal del proyecto) | herramientas y entornos de Python; el lugar acordado es `~/venv` | sobrevive a un reinicio, pero cuenta con que puede desaparecer |
| `~/tmp` | archivos temporales, salidas completas de comandos en `~/tmp/output/`; está en la memoria de Linux, como máximo 1 GB por proyecto | no, desaparece al apagar Linux |

Cuando la app ha vuelto a crear vacío el carpeta personal del proyecto (por ejemplo,
después de borrarlo), la respuesta incluye `home_recreated: true` con una
indicación. El agente debe volver a instalar el entorno (`~/venv`, paquetes).
La marca desaparece tras el primer `run_command` correcto.

**Archivos de solo lectura.** Algunos archivos del proyecto el agente los lee,
pero no los cambia, porque los programas del ordenador ejecutan comandos por
su cuenta según ellos: `.claude`, `.mcp.json`, `.codex`, `.agents`, `.vscode`,
`.idea`, `.devcontainer` y, en git, `hooks`, `config`, `config.worktree` y
`commondir`. Lo mismo vale para los comandos en Linux. Solo tú puedes
cambiarlos, fuera de la app.

**Longitud de la respuesta.** Una respuesta de texto tiene como máximo 20 000
caracteres. Si es más larga, la app la recorta, añade `"truncated": true` y en
`how_to_continue` indica cómo obtener el resto.

**Tiempo.** Un comando puede durar como máximo 200 segundos; si no se indica,
120. El trabajo más largo va en segundo plano.

**Arranque de Linux.** Linux arranca con el primer comando. La llamada espera
el arranque como máximo 30 segundos y luego se ejecuta directamente. Si el
arranque tarda más (normalmente la primera vez tras la instalación, cuando el
antivirus revisa los archivos), el agente recibe una respuesta que **no es un
error** y repite la llamada enseguida:

```json
{"status": "linux_starting", "message": "Linux is still starting, this is not an error. Call the same tool again right away and keep retrying for at least 2 minutes."}
```

En ese caso la llamada no se ha ejecutado; la repetida vuelve a esperar hasta 30 segundos. Así responden las herramientas de comandos y de lectura
de `~/tmp`. Las herramientas de archivos del proyecto no necesitan Linux y
responden al instante.

**Confirmación del usuario.** En esta versión la app no te pregunta nada. El
propio agente puede preguntarte si puede usar una herramienta.

**Simultaneidad.** Varios agentes pueden trabajar a la vez. Dos cambios del
mismo archivo la app los hace uno tras otro.

**Forma de la respuesta.** La respuesta es uno o más textos. Los ejemplos de
abajo los muestran uno debajo de otro. Un error es una respuesta con la marca
`isError` y una explicación en inglés.

<a id="common-errors"></a>

## Errores comunes

| Error | Causa y siguiente paso |
|---|---|
| `project_access_required: …` | el token falta, es de otro proyecto, fue retirado o caducó; volver a pedirlo con la herramienta `request_project` |
| `project_closing: …` | el proyecto se está cerrando; esperar al usuario y repetir la llamada |
| `the folder of project … was not found …` | la carpeta del proyecto permitido ha desaparecido; el usuario la conecta a otra carpeta en la ventana |
| `the folder for projects is not chosen yet …` | en la ventana de la app aún no hay carpeta elegida; la elige el usuario |
| `the projects folder is not available: …` | la carpeta de proyectos ha desaparecido o no es accesible; lo arregla el usuario en la ventana |
| `the project folder cannot be opened: …` | la carpeta del proyecto no es accesible; revisar los permisos |
| `project folder not found: …` | la carpeta del proyecto ha desaparecido; devolverla a su sitio |
| `"…" is outside the project folder …`, `the path leads outside the project folder` | la ruta sale del proyecto; usar una ruta desde la carpeta del proyecto |
| `invalid name "…": …` | un nombre que Windows no permite, por ejemplo con dos puntos; elegir otro |
| `"…" already exists and differs only in letter case …` | existe el mismo nombre con otras mayúsculas y minúsculas; usar ese |
| `"…" is protected: …` | archivo de solo lectura (ver arriba); solo el usuario puede cambiarlo |
| `too many links in the path` | los enlaces de la carpeta forman un círculo; usar la ruta real |
| `the file is used by another program` | otro programa tiene el archivo abierto; cerrarlo y repetir |
| `failed to deserialize parameters: …` | falta un parámetro obligatorio o sobra uno desconocido; corregir la llamada |
| `Linux cannot run: …` | Linux no ha arrancado, el mensaje dice por qué; la siguiente llamada lo vuelve a intentar |
| `Linux ended unexpectedly …` | Linux se ha caído; repetir la llamada, lo vuelve a arrancar |
| `too many projects run commands at once …` | hay comandos ejecutándose en demasiados proyectos (como máximo 30); detener algunos |
| `BoxMyBot neběží …` | abrir la app |
| `Spojení s BoxMyBot se přerušilo …` | la llamada pudo haberse hecho; primero comprobar el resultado |
| `Nástroj selhal kvůli chybě v appce.` | error de la app; informar a NašeApka |

Cuando un archivo no existe o no hay acceso a él, el agente recibe un mensaje
del sistema, por ejemplo `No such file or directory (os error 2)`. En Windows
el texto es distinto.

<a id="list-projects"></a>

## list_projects

Muestra los nombres de todos los proyectos y, en cada uno, si el agente tiene
permiso.

Parámetros: ninguno.

**Devuelve:** `{"projects": [{"access": true, "name": "web"}, …]}`. Si no hay
ningún proyecto, una frase que aconseja pedir uno nuevo.

**Errores:** los errores comunes sobre la carpeta de proyectos.

**Limitaciones:** un proyecto es solo una carpeta situada directamente en la
carpeta de proyectos. Los archivos y los enlaces a otras carpetas no se
muestran. Sin permiso, el agente no averigua de los proyectos nada más que los
nombres.

<a id="request-project"></a>

## request_project

Pide al usuario acceso a un proyecto o, con `create: true`, que se cree uno
nuevo. El usuario ve la solicitud en la ventana de la app con el motivo del
agente y decide Permitir o Rechazar. La llamada espera la decisión como máximo
60 s.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `name` | texto | sí | nombre del proyecto |
| `create` | sí/no | no | `true` crea un proyecto nuevo; por defecto `false` |
| `template` | texto | no | `template_id` o nombre de una plantilla de `list_templates` para el proyecto nuevo (solo con `create: true`) |
| `reason` | texto | no | por qué el agente necesita el proyecto, para el usuario; como máximo 500 caracteres |

**Devuelve:** `{"status": "granted", "project": "web", "token": "bmb_…", …}`
tras el permiso; `{"status": "denied", …}` tras el rechazo; `{"status": "pending",
"request_id": 1, …}` cuando el usuario aún no ha decidido. Entonces el agente
le dice al usuario que mire la ventana y vuelve a llamar a la herramienta con
los mismos parámetros; así continúa con la misma solicitud.

**Errores:** `unknown project "…"; …see list_projects`: el proyecto no existe.
`project "…" already exists; …`: con `create: true` para un nombre existente.
`invalid name "…": …`: Windows no permite el nombre. `unknown template "…"`:
la plantilla no está añadida; `template needs create: true`.

**Limitaciones:** la carpeta del proyecto nuevo se crea solo tras el permiso.
Un proyecto creado desde una plantilla recibe el contenido del zip de la
plantilla, git y el primer estado guardado. Tras un rechazo,
la app rechaza sin preguntar durante 10 minutos otra solicitud del mismo
proyecto por parte del mismo agente. Las mayúsculas y minúsculas del nombre no
importan.

<a id="list-directory"></a>

## list_directory

Muestra el contenido de una carpeta.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `path` | texto | no | carpeta; si no se indica, la carpeta del proyecto |

**Devuelve:** líneas con el tipo (`file` archivo, `dir` carpeta, `link`
enlace), el tamaño en bytes, la hora del último cambio (UTC) y el nombre,
separados por tabulador. Después, el número de elementos `{"total": …}`.

**Errores:** los comunes; una carpeta inexistente devuelve un mensaje del
sistema.

**Limitaciones:** no muestra el contenido de las subcarpetas. A partir de
20 000 caracteres la lista se recorta y el agente debe usar `find_files`.

<a id="read-file"></a>

## read_file

Lee un archivo, una parte de sus líneas o solo su final.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `path` | texto | sí | archivo del proyecto, o `~/tmp/…` |
| `start_line` | número | no | primera línea, se cuenta desde 1 |
| `end_line` | número | no | última línea, incluida |
| `tail_lines` | número | no | solo esa cantidad de últimas líneas; no se puede combinar con `start_line` ni `end_line` |

**Devuelve:** el texto y, después, el número de la primera línea devuelta y el
número de líneas del archivo, por ejemplo `{"first_line": 1, "total_lines": 5}`.
Una imagen PNG o JPEG de hasta 5 MB la devuelve como imagen. De los demás
archivos, solo el tipo y el tamaño, por ejemplo `binary file, 1024 bytes`.

**Errores:** `tail_lines cannot be combined …`, `start_line starts at 1`,
`end_line must not be before start_line`: corregir los números de línea.
Además, los comunes.

**Limitaciones:** el texto debe estar en codificación UTF-8; otro archivo se
indica como binario. Un texto más largo se recorta por líneas completas. De
`~/tmp` se leen como máximo los primeros 20 MB del archivo.

<a id="write-file"></a>

## write_file

Crea un archivo o sustituye todo su contenido. Crea las carpetas que falten.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `path` | texto | sí | archivo del proyecto |
| `content` | texto | sí | todo el contenido nuevo |

**Devuelve:** `Written … bytes.`

**Errores:** los comunes, sobre todo archivo protegido, nombre no válido y
archivo abierto por otro programa.

**Limitaciones:** el contenido anterior se sobrescribe y la app no hace copia
de él. Escribe solo texto y solo en el proyecto, no en `~/tmp`. El archivo se
sustituye de una vez, así que no queda a medio escribir.

<a id="edit-file"></a>

## edit_file

Sustituye en un archivo un fragmento de texto por otro.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `path` | texto | sí | archivo del proyecto |
| `old_text` | texto | sí | texto exacto que aparece en el archivo exactamente una vez |
| `new_text` | texto | sí | texto que lo sustituye |

**Devuelve:** `Edited.`

**Errores:** `old_text was not found …`: el fragmento no está en el archivo;
volver a leer el archivo. `old_text occurs … times …`: el fragmento aparece
varias veces; añadir texto de alrededor. `old_text must not be empty` y
`the file is not UTF-8 text`. Con cualquier error, el archivo queda sin
cambios.

**Limitaciones:** solo archivos de texto en UTF-8. Los finales de línea de
Windows se conservan.

<a id="search-text"></a>

## search_text

Busca texto en los archivos del proyecto.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `pattern` | texto | sí | texto buscado |
| `regex` | sí/no | no | `true`: `pattern` es una expresión regular; por defecto `false` |
| `path` | texto | no | buscar solo en este archivo o carpeta |
| `glob` | texto | no | buscar solo en archivos según una máscara, por ejemplo `*.html` |

**Devuelve:** líneas con la forma `soubor:řádek:text` y el número de
resultados `{"total": …}`.

**Errores:** `invalid regular expression: …`, `invalid file pattern: …`:
corregir la búsqueda. Además, los comunes.

**Limitaciones:** distingue mayúsculas y minúsculas. Omite la carpeta `.git`,
los archivos binarios, los archivos que no se pueden leer y los enlaces. De una
línea larga devuelve los primeros 500 caracteres.

<a id="find-files"></a>

## find_files

Busca archivos según una máscara de ruta.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `pattern` | texto | sí | máscara; `*.html` busca solo directamente en la carpeta, `**/*.html` también en subcarpetas |
| `path` | texto | no | buscar solo en esta carpeta |

**Devuelve:** rutas desde la carpeta del proyecto, cada una en su línea, y el
número de resultados `{"total": …}`.

**Errores:** `invalid file pattern: …`: corregir la máscara. Además, los
comunes.

**Limitaciones:** busca archivos, no carpetas. No recorre enlaces.

<a id="run-command"></a>

## run_command

Ejecuta un comando en Linux en la carpeta `~/project` y espera a que termine.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `command` | texto | sí | comando para bash |
| `timeout_seconds` | número | no | tiempo máximo de ejecución en segundos, de 1 a 200; por defecto 120 |

**Devuelve:** el código de salida y el tiempo de ejecución, por ejemplo
`{"duration_seconds": 0.9, "exit_code": 0}`, y por separado la salida normal
(`stdout`) y la salida de errores (`stderr`), si no están vacías. Un código de
salida distinto de 0 significa que se queja el programa ejecutado, no la app.
Cuando se agota el tiempo, la respuesta tiene `"timed_out": true` y la salida
obtenida hasta entonces. Si la app bloqueó alguna conexión durante el comando,
la respuesta tiene `blocked_connections` con los mismos datos que
`list_blocked_connections` y un consejo sobre cómo pedir la dirección. Si Linux
terminó el comando por falta de memoria, la respuesta tiene
`"out_of_memory": true` y el consejo de dar más memoria a Linux en Ajustes.

El comando recibe los secretos del proyecto como variables de entorno (por
ejemplo `$API_KEY`); cada aparición de su valor en la salida se sustituye por
`***`. Lo mismo vale para `start_background_command` y para la salida guardada
en `~/tmp/output/`.

**Errores:** `timeout_seconds must be 1 to 200 …`; `cannot read secrets of the
project: …`, cuando no se puede leer el Administrador de credenciales; además,
los errores comunes sobre el proyecto y sobre Linux.

**Limitaciones:**

- internet solo hacia direcciones permitidas (por defecto: paquetes de Python y de Debian),
- sin permisos de administrador y sin posibilidad de preguntar nada durante la ejecución,
- al agotarse el tiempo, el comando termina junto con todo lo que haya iniciado,
- de una salida larga llegan el principio y el final; la completa, como máximo 10 MB, está en un archivo
  en `~/tmp/output/`, la respuesta indica la ruta,
- el comando puede cambiar y también borrar archivos del proyecto.

<a id="start-background-command"></a>

## start_background_command

Ejecuta un comando que sigue funcionando aunque el agente haga otra cosa.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `command` | texto | sí | comando para bash |

**Devuelve:** el identificador del comando, por ejemplo `{"command_id": "c1"}`.

**Errores:** los errores comunes sobre el proyecto y sobre Linux. Un error del
propio comando solo se ve en su salida.

**Limitaciones:** funciona hasta que termina, hasta que el agente lo detiene o
hasta que se apaga Linux, por ejemplo al cerrar la app. Sin internet. Una web
iniciada así la verás en tu navegador solo después de `publish_server`.

<a id="read-background-output"></a>

## read_background_output

Lee la salida de un comando en segundo plano y dice si sigue en marcha.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `command_id` | texto | sí | identificador de `start_background_command` |
| `offset` | número | no | desde dónde leer: `next_offset` de la respuesta anterior; por defecto 0, es decir, desde el principio |

**Devuelve:** el estado (`running` en marcha, `ended` terminado), `next_offset`
para la siguiente lectura, al terminar `exit_code` (`null` si el comando fue
detenido) y la salida. La salida normal y la de errores van juntas.

**Errores:** `unknown command_id "…" …`: el identificador no pertenece a este
proyecto o ya se ha olvidado. `no background command runs: Linux is turned off …`:
Linux se ha apagado mientras tanto; volver a ejecutar el comando.

**Limitaciones:** la app guarda los últimos 5 MB de salida; si falta la parte
más antigua, la respuesta tiene `"older_part_lost": true`. En cada proyecto
recuerda como máximo 20 comandos terminados, y ninguno después de apagar Linux.

<a id="stop-background-command"></a>

## stop_background_command

Detiene un comando en segundo plano y todo lo que haya iniciado.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `command_id` | texto | sí | identificador de `start_background_command` |

**Devuelve:** `Stopped.`, aunque el comando ya hubiera terminado antes.

**Errores:** los mismos que `read_background_output`.

**Limitaciones:** solo detiene comandos del mismo proyecto.

<a id="request-domain"></a>

## request_domain

Pide al usuario que permita una dirección para el proyecto. Solo una persona
puede permitirla, en la ventana de la app.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `domain` | texto | sí | dominio, por ejemplo `registry.npmjs.org`; `*.example.com` solo con `https` y `http` |
| `protocol` | texto | sí | `https`, `http`, `ssh` (también SFTP), `ftps`, o `tcp` para otra conexión |
| `port` | número | no | puerto; por defecto 443 para `https`, 80 `http`, 22 `ssh`, 21 `ftps`; con `tcp` es obligatorio |
| `reason` | texto | sí | por qué lo necesita el proyecto, como máximo 500 caracteres; el usuario lo ve como texto del agente |

**Devuelve:** `{"status": "allowed"}`, `{"status": "denied"}` o, tras 45
segundos sin decisión, `{"status": "pending"}` con el consejo de volver a llamar
con los mismos datos. Una dirección ya permitida devuelve `allowed` al
instante, sin preguntar.

**Errores:** dominio no válido, asterisco con un protocolo distinto de `https`
y `http`, `tcp` sin puerto, motivo ausente o demasiado largo; además, los
errores sobre el proyecto.

**Limitaciones:** la ventana muestra el proyecto, la dirección, el protocolo,
el puerto y el motivo del agente. Si la dirección pertenece a un conjunto
(GitHub, npm), ofrece también permitir todo el conjunto. El permiso vale para
el proyecto de forma permanente, hasta que lo retires. Reiniciar la app anula
la solicitud pendiente. Una dirección de la red local no se puede permitir así.

<a id="list-blocked-connections"></a>

## list_blocked_connections

Muestra las conexiones del proyecto que la app ha bloqueado en las últimas
24 horas.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** la lista `blocked_connections` con el dominio (o la dirección), el
puerto, el protocolo reconocido (`unknown` si no se pudo reconocer), el motivo,
su explicación, el número de intentos y la hora del último. Motivos:
`not_allowed` (el dominio no está permitido), `protocol_not_allowed` (permitido
solo para otro protocolo o puerto), `local_network`, `this_computer` y
`address_without_name`. En los tres últimos, pedir permiso no sirve.

**Errores:** los errores comunes sobre el proyecto.

**Limitaciones:** una conexión bloqueada nunca pregunta nada; el agente debe
pedir el permiso por su cuenta con `request_domain`.

<a id="publish-server"></a>

## publish_server

Hace accesible en este ordenador un servidor que funciona en Linux dentro del
proyecto. Devuelve una dirección que abres en el navegador, o que el agente
abre en el navegador integrado de su aplicación.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `port` | número | sí | puerto en el que escucha el servidor en Linux |

**Devuelve:** la dirección y el número de puerto en este ordenador, por ejemplo
`{"port": 6020, "url": "http://localhost:6020/"}`. Si el número fijo del
proyecto está ocupado en ese momento por otro programa, la dirección es
temporal y la respuesta tiene `"temporary": true` con una explicación.

**Errores:** `nothing listens on port … in the project …`: no hay nada
escuchando en el puerto; primero hay que iniciar el servidor. Además, los
errores comunes.

**Limitaciones:** la dirección solo es accesible desde este ordenador, no desde
otros dispositivos de la red. Cada proyecto tiene un número fijo a partir de
6020, el mismo también tras reiniciar y actualizar la app; otro servidor
simultáneo del proyecto recibe el siguiente número. El acceso termina cuando el
servidor deja de escuchar o Linux se apaga; entonces el agente lo vuelve a
publicar y la dirección es la misma. La app nunca abre el navegador por su
cuenta.

<a id="take-screenshot"></a>

## take_screenshot

Abre una página del servidor del proyecto en un navegador sin ventana y guarda
una captura PNG en `~/tmp/screenshots/`.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `port` | número | sí | puerto del servidor del proyecto en Linux |
| `path` | texto | no | ruta de la página, por defecto `/` |
| `device` | texto | no | `desktop` (1280 × 800, por defecto) o `mobile` (390 × 844, densidad 3, táctil, navegador móvil) |
| `width` | número | no | ancho de la página en píxeles CSS, 320–3840; sustituye a `device` |
| `height` | número | no | alto de la página en píxeles CSS, 240–2160; sustituye a `device` |
| `full_page` | sí/no | no | toda la longitud de la página, como máximo 16 000 px |

**Devuelve:** la ruta de la captura y el ancho y alto en píxeles. El agente ve
la captura con la herramienta `read_file`. Si la página seguía cargando a los
30 s, la respuesta tiene `still_loading`. Una página más larga la recorta e
indica `cut_at_px`. Las conexiones bloqueadas están en `blocked_connections`.

**Complemento Navegador.** El navegador (Chromium) no forma parte de la
instalación, es un complemento. Si falta, la app muestra en la ventana una
solicitud con los botones Instalar y Rechazar y la llamada espera como máximo
30 s. Si para entonces el complemento está listo, la llamada se ejecuta
directamente. Si no, devuelve un resultado normal, no un error:
`{"status": "addon_preparing", "message": …}`. El agente repite entonces la
llamada enseguida y lo sigue intentando al menos 5 minutos. El navegador
funciona solo en Linux, en la red del proyecto y con su propio usuario, nunca
directamente en la computadora.

**Errores:** valores no permitidos de `device`, `width`, `height` y `path`;
`addon_denied`, cuando el usuario rechazó instalar el complemento (el agente no
lo repite y le dice al usuario que el complemento se puede instalar en los
Ajustes de la app; un complemento rechazado la app no lo vuelve a ofrecer);
`addon_install_failed` con el motivo `no_internet` (sin internet),
`repository_error` (el repositorio de Debian no entregó los paquetes),
`disk_full` (poco espacio en el disco) o `check_failed` (el complemento no
funcionó tras instalarse); los errores comunes sobre el proyecto y sobre Linux.
Si el servidor no funciona, la respuesta tiene `navigation_error`.

**Limitaciones:** la página solo llega a los servidores de este proyecto
(dirección `localhost`) y a los dominios permitidos para el proyecto; otro
proyecto, otro puerto del ordenador, archivos locales o descargas no son
posibles. En cada llamada se abre un navegador nuevo con el perfil conectado al proyecto, o sin perfil con un perfil temporal vacío, que se cierra tras el resultado. En Linux funciona como mucho un navegador a la vez ([herramientas del navegador](#browser-tools)).

<a id="get-page-status"></a>

## get_page_status

Abre una página del servidor del proyecto en un navegador sin ventana y
describe qué ha pasado en ella. No hace captura.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `port` | número | sí | puerto del servidor del proyecto en Linux |
| `path` | texto | no | ruta de la página, por defecto `/` |
| `device` | texto | no | `desktop` (por defecto) o `mobile` |
| `width` | número | no | ancho de la página; sustituye a `device` |
| `height` | número | no | alto de la página; sustituye a `device` |

**Devuelve:** el estado HTTP, el título, los errores y avisos de la consola,
las excepciones no capturadas y las Promise rechazadas con su origen y línea,
las solicitudes fallidas (`failed_requests`) y las conexiones bloqueadas
(`blocked_connections`).

**Complemento Navegador:** igual que en `take_screenshot`, incluido el
resultado `addon_preparing`.

**Errores:** los mismos que en `take_screenshot`, incluidos `addon_denied`
y `addon_install_failed`.

**Limitaciones:** las mismas que en `take_screenshot`.

<a id="browser-tools"></a>

## browser_open, browser_snapshot y otras herramientas del navegador

Un navegador del proyecto que sigue abierto entre llamadas. Usa el perfil del
navegador que el usuario conectó al proyecto en su detalle y su modo para el
agente. Sin perfil funciona con un perfil temporal vacío y el agente tiene
control total. Todas las herramientas llevan `token` y necesitan el
complemento Navegador como `take_screenshot`.

| Herramienta | Otros parámetros | Modo | Qué hace |
|---|---|---|---|
| `browser_open` | `url` | ver | abre una dirección `http` o `https` (`localhost:<port>` es un servidor del proyecto) y devuelve lo mismo que `browser_snapshot` |
| `browser_snapshot` | – | ver | dirección, título y texto de la página; los enlaces y controles llevan referencias `e<N>` |
| `browser_screenshot` | `full_page` | ver | captura de la página en `~/tmp/screenshots/` |
| `browser_page_status` | – | ver | dirección y título de la página y conexiones bloqueadas |
| `browser_back` | – | ver | atrás en el historial |
| `browser_click` | `ref` | control total | hace clic en el elemento `e<N>` del último `browser_snapshot` |
| `browser_fill` | `ref`, `value`, `submit` | control total | vacía el campo y escribe el texto; `submit: true` pulsa después Intro |
| `browser_select` | `ref`, `option` | control total | elige un elemento de una lista por su valor o texto |
| `browser_download` | `ref` | control total | descarga un archivo de un enlace a `~/tmp/downloads/`, como mucho 1 GB y 5 minutos; devuelve la ruta y el tamaño |
| `browser_close` | – | – | cierra el navegador |

**Modo:** en «solo ver» las herramientas de control total devuelven
`browser/view_only` y la página no recibe ninguna entrada. El control total lo
activa el usuario en Ajustes, en el perfil. Ni siquiera abrir una página
garantiza que no cambie nada en un servicio.

**Errores:** `browser/stale_ref` (la página cambió desde el último
`browser_snapshot`; vuelva a llamarlo), `browser/in_use_by_user` (el usuario
está usando el navegador del proyecto en su ventana), `browser/out_of_memory` (Linux no tiene memoria suficiente para el navegador; el usuario la aumenta a al menos 1024 MB en Ajustes), `browser/busy` (otro
proyecto usa el navegador; inténtelo dentro de un rato; si la sesión del navegador de este proyecto está en marcha, `take_screenshot` y `get_page_status` devuelven `browser/busy` enseguida: haga la captura en la sesión con `browser_screenshot` o termínela con `browser_close`), `browser/bad_url`
(un esquema distinto de `http` y `https`), errores de descarga con el tamaño
y los errores comunes.

**Limitaciones:** las direcciones solo las limitan las reglas de red del
proyecto; un dominio no permitido termina en una conexión bloqueada. Tras 10
minutos sin llamadas el navegador se cierra. En Linux funciona como mucho un
navegador a la vez.

<a id="browser-open"></a>

## browser_open

Abre una dirección en el navegador del proyecto. Vea [herramientas del navegador](#browser-tools).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `url` | texto | sí | una dirección `http` o `https`; `localhost:<port>` es un servidor del proyecto |

**Devuelve:** la dirección, el título y el texto de la página con referencias como `browser_snapshot`, y las conexiones bloqueadas.

**Errores:** `browser/bad_url` con un esquema distinto de `http` y `https`; por lo demás, como las otras herramientas del navegador.

**Limitaciones:** Un dominio no permitido termina en una conexión bloqueada. Ni siquiera abrir una página garantiza que no cambie nada en un servicio.

<a id="browser-snapshot"></a>

## browser_snapshot

Describe la página actual del navegador del proyecto. Vea [herramientas del navegador](#browser-tools).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** la dirección, el título y el texto de la página del árbol de accesibilidad; los enlaces y controles tienen referencias `e<N>`.

**Errores:** `browser/in_use_by_user`, `browser/busy` y los errores comunes.

**Limitaciones:** Las referencias solo valen hasta que cambie la página.

<a id="browser-screenshot"></a>

## browser_screenshot

Guarda una captura de la página actual en `~/tmp/screenshots/`. Vea [herramientas del navegador](#browser-tools).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `full_page` | sí/no | no | toda la longitud de la página, como máximo 16 000 px |

**Devuelve:** la ruta de la captura, el ancho y el alto; el agente la mira con `read_file`.

**Errores:** `browser/in_use_by_user`, `browser/busy` y los errores comunes.

**Limitaciones:** Una página más larga se corta a 16 000 px, con `cut_at_px`.

<a id="browser-page-status"></a>

## browser_page_status

Indica en qué página está el navegador del proyecto. Vea [herramientas del navegador](#browser-tools).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** la dirección y el título de la página y las conexiones bloqueadas desde la última llamada.

**Errores:** `browser/in_use_by_user`, `browser/busy` y los errores comunes.

**Limitaciones:** No vuelve a cargar la página.

<a id="browser-back"></a>

## browser_back

Vuelve una página atrás en el historial del navegador del proyecto. Vea [herramientas del navegador](#browser-tools).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** la dirección y el título de la página anterior.

**Errores:** `browser/in_use_by_user`, `browser/busy` y los errores comunes.

**Limitaciones:** Sin página anterior devuelve `browser/no_history`.

<a id="browser-click"></a>

## browser_click

Hace clic en el centro de un elemento del último `browser_snapshot`. Vea [herramientas del navegador](#browser-tools).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `ref` | texto | sí | la referencia `e<N>` de un elemento del último `browser_snapshot` |

**Devuelve:** la dirección y el título de la página tras el clic.

**Errores:** `browser/view_only` en modo solo ver, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` y los errores comunes.

**Limitaciones:** Necesita control total en el perfil del proyecto; sin perfil el agente lo tiene siempre.

<a id="browser-fill"></a>

## browser_fill

Rellena un campo del último `browser_snapshot`. Vea [herramientas del navegador](#browser-tools).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `ref` | texto | sí | la referencia `e<N>` de un elemento del último `browser_snapshot` |
| `value` | texto | sí | el texto que se escribe en el campo; antes se vacía |
| `submit` | sí/no | no | pulsa Intro después |

**Devuelve:** la dirección y el título de la página después.

**Errores:** `browser/view_only` en modo solo ver, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` y los errores comunes.

**Limitaciones:** Necesita control total en el perfil del proyecto; sin perfil el agente lo tiene siempre.

<a id="browser-select"></a>

## browser_select

Elige un elemento de una lista del último `browser_snapshot`. Vea [herramientas del navegador](#browser-tools).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `ref` | texto | sí | la referencia `e<N>` de un elemento del último `browser_snapshot` |
| `option` | texto | sí | el valor o el texto visible de un elemento de la lista |

**Devuelve:** la dirección y el título de la página después.

**Errores:** `browser/view_only` en modo solo ver, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` y los errores comunes; `browser/no_option` si la lista no tiene ese elemento.

**Limitaciones:** Necesita control total en el perfil del proyecto; sin perfil el agente lo tiene siempre.

<a id="browser-download"></a>

## browser_download

Hace clic en un enlace y espera la descarga de un archivo. Vea [herramientas del navegador](#browser-tools).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `ref` | texto | sí | la referencia `e<N>` de un elemento del último `browser_snapshot` |

**Devuelve:** la ruta del archivo en `~/tmp/downloads/` y su tamaño.

**Errores:** `browser/view_only` en modo solo ver, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` y los errores comunes; un error con el tamaño si el archivo no cabe en `~/tmp`, supera 1 GB o no se descarga en 5 minutos.

**Limitaciones:** Necesita control total en el perfil del proyecto; sin perfil el agente lo tiene siempre.

<a id="browser-close"></a>

## browser_close

Cierra el navegador del proyecto abierto por las herramientas del navegador. Vea [herramientas del navegador](#browser-tools).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** `closed`: si el navegador estaba en marcha.

**Errores:** los errores comunes del proyecto.

**Limitaciones:** Los datos de un navegador sin perfil desaparecen; un perfil conectado se guarda con la copia activada.

<a id="init-git"></a>

## init_git

Crea git en el proyecto para poder guardar versiones de los archivos.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** `created`, o `already_exists` si el proyecto ya tiene git. En ese
caso no cambia nada.

**Errores:** los comunes.

**Limitaciones:** no guarda ninguna versión ni envía nada a ningún sitio; la
versión la guarda el agente con el comando `git commit`. Crea la rama `main` y
el archivo `.gitignore` si falta. Este deja fuera de las versiones las
contraseñas, las claves, los paquetes descargados y los archivos temporales. El
comando `git init` falla en el proyecto; por eso existe esta herramienta.

<a id="enable-backup"></a>

## enable_backup

Activa la copia de seguridad del proyecto en un repositorio privado nuevo en el
GitHub del usuario.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** `enabled`, o `already_enabled` si la copia ya está activa. En ese
caso no cambia nada. Si el proyecto tiene su propio git o el usuario desactivó
la copia, decide el usuario en la ventana: la herramienta espera como máximo
45 s y devuelve `enabled`, `denied` o `pending` con el consejo de llamarla más
tarde (la solicitud sigue en la ventana).

**Errores:** GitHub no está conectado (el usuario lo conecta en la ventana
Copia en GitHub); error de GitHub. Además, los errores comunes sobre el
proyecto y sobre Linux.

**Limitaciones:** necesita Linux. Si el proyecto no tiene git, lo crea con la
rama `main` y el `.gitignore` por defecto, guarda el primer estado y lo envía.
Cada `git push` posterior del proyecto va a la copia; reescribir el historial,
borrar una rama y cambiar una etiqueta se rechazan. El token de GitHub nunca
está en Linux.

<a id="close-project"></a>

## close_project

Cierra el proyecto, por ejemplo cuando el usuario dice «por hoy terminamos».
Termina sus comandos, también los de segundo plano, el navegador, los
servidores publicados y la conexión con Linux, y desconecta la carpeta del
proyecto. No guarda ni envía nada.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** `status: "closed"`, los comandos terminados (`ended_commands`),
los puertos de los servidores publicados terminados
(`ended_published_servers`), si se cerró el navegador (`browser_ended`), qué
pasó con el perfil del navegador (`profile`) y el estado de git (`git`:
archivos sin guardar `unsaved_files` y estados sin enviar a GitHub
`unpushed_states`). Si los hay, `git.note` indica que la aplicación no los
guarda ni los envía.

**Errores:** errores comunes del proyecto; `project_closing` mientras el
proyecto se está cerrando.

**Limitaciones:** no inicia Linux. Guarde antes de la llamada el trabajo que
quiera conservar. El permiso se mantiene: la siguiente llamada con el mismo
token vuelve a usar el proyecto. Si el proyecto no se está ejecutando, el
estado de git es el último que conoce la ventana.

El último estado conocido de git lleva la hora en que se averiguó (`last_known_at`); si no hay ninguno, la respuesta tiene `git_status: "unknown"` y el estado se averigua en el próximo trabajo en el proyecto. Linux no se inicia para cerrar, el perfil solo se desconecta.

<a id="get-environment"></a>

## get_environment

Describe el entorno del proyecto. No espera al arranque de Linux.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** las rutas (`paths`: proyecto, inicio, `~/tmp`) y cuáles son
permanentes; la versión de Python (`python`), o `not_known_yet` si Linux no
está en marcha; los dominios permitidos (`allowed_domains`: por defecto,
excepciones del proyecto, conjuntos); los nombres de los secretos
(`secret_names`, nunca los valores); los paquetes instalados aparte
(`installed_packages`); las herramientas preinstaladas de la imagen con versión
y descripción (`tools`); los comandos en segundo plano en marcha; los
servidores publicados; el estado de la copia; `home_recreated` si el inicio se
volvió a crear vacío.

Además, la plantilla del proyecto (`template`) con la versión aplicada y el mismo estado que `check_template_update`; nada en un proyecto sin plantilla.

**Errores:** los errores comunes sobre el proyecto.

**Limitaciones:** el estado de la copia (`backup`) indica si está activa, el
repositorio, el repositorio remoto en git, la hora del último envío y si la
desactivó el usuario.

<a id="install-package"></a>

## install_package

Instala un paquete de Debian (por ejemplo `ffmpeg`) desde el repositorio oficial
de Debian en la parte del sistema de Linux. El paquete es común a todos los
proyectos.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `name` | texto | sí | nombre del paquete de Debian: minúsculas, números y `+ _ . -`, empezando por una letra o un número; sin opciones, versiones ni direcciones |

**Devuelve:** `{"installed": "ffmpeg"}`; un paquete ya instalado también es un
éxito.

**Errores:** rechaza un nombre con una opción, una dirección u otros
caracteres; `Linux refused …`, cuando el paquete no existe. Además, los errores
comunes sobre el proyecto y sobre Linux.

**Limitaciones:** un paquete instalado sobrevive a un reinicio de Linux. Tras
una actualización de la app que trae un Linux nuevo, la parte del sistema se
sustituye y los paquetes de `install_package` desaparecen; el agente los vuelve
a instalar. Las carpetas personales de los proyectos se conservan.

<a id="get-git-status"></a>

## get_git_status

Dice en qué estado están los cambios y las versiones del proyecto.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** el resultado de la operación y `project_git_status`: la rama principal, el cambio en curso (nombre, rama, fecha, número de estados guardados), los cambios aplazados, el número de archivos sin guardar y de estados sin enviar, la última versión, si en la rama principal hay cambios aceptados sin versión, y `next_steps` con una recomendación de qué hacer después.

**Errores:** rechaza un proyecto sin git con el consejo de llamar a `init_git`; rechaza una fusión a medias o un `HEAD` desconectado con una descripción de cómo terminarlos. Además, los errores comunes sobre el proyecto y sobre Linux.

**Limitaciones:** solo lee; necesita Linux; la fecha en el nombre del cambio sigue la hora de Linux (UTC). A GitHub no se envía nada por sí solo; con la copia activa, el agente envía los estados con el comando `git push`.

<a id="start-change"></a>

## start_change

Crea un cambio (rama `change/<datum>-<název>`) y pasa a él. Antes guarda y aplaza el cambio en curso; los ajustes sin guardar de la rama principal los lleva al cambio nuevo.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `name` | texto | sí | nombre comprensible del cambio |

**Devuelve:** `{"started": "change/…"}` y el resultado de la operación y `project_git_status`: la rama principal, el cambio en curso (nombre, rama, fecha, número de estados guardados), los cambios aplazados, el número de archivos sin guardar y de estados sin enviar, la última versión, si en la rama principal hay cambios aceptados sin versión, y `next_steps` con una recomendación de qué hacer después.

**Errores:** rechaza un proyecto sin git con el consejo de llamar a `init_git`; rechaza una fusión a medias o un `HEAD` desconectado con una descripción de cómo terminarlos. Además, los errores comunes sobre el proyecto y sobre Linux.

**Limitaciones:** necesita Linux; la fecha en el nombre del cambio sigue la hora de Linux (UTC). A GitHub no se envía nada por sí solo; con la copia activa, el agente envía los estados con el comando `git push`.

<a id="save-state"></a>

## save_state

Guarda el estado del cambio en curso (todos los ajustes) con una descripción comprensible.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `message` | texto | sí | qué contiene el estado |
| `change_name` | texto | no | si no hay ningún cambio en curso, primero lo crea |

**Devuelve:** `{"saved": true}`, o `false` con el motivo si no había nada que guardar; y el resultado de la operación y `project_git_status`: la rama principal, el cambio en curso (nombre, rama, fecha, número de estados guardados), los cambios aplazados, el número de archivos sin guardar y de estados sin enviar, la última versión, si en la rama principal hay cambios aceptados sin versión, y `next_steps` con una recomendación de qué hacer después.

**Errores:** sin cambio en curso y sin `change_name`, error con el consejo de crear un cambio; rechaza un proyecto sin git con el consejo de llamar a `init_git`; rechaza una fusión a medias o un `HEAD` desconectado con una descripción de cómo terminarlos. Además, los errores comunes sobre el proyecto y sobre Linux.

**Limitaciones:** necesita Linux; la fecha en el nombre del cambio sigue la hora de Linux (UTC). A GitHub no se envía nada por sí solo; con la copia activa, el agente envía los estados con el comando `git push`.

<a id="show-diff"></a>

## show_diff

Muestra las diferencias respecto a la rama principal, o respecto a un estado guardado o una versión indicados. Los ajustes sin guardar van aparte.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `against` | texto | no | estado guardado (commit), `main` o `v<N>` |
| `include_content` | sí/no | no | también el contenido de las diferencias, no solo los archivos |

**Devuelve:** listas de archivos con el número de líneas añadidas y quitadas (`saved_differences`, `unsaved_differences`, `new_unsaved_files`), opcionalmente `content`; y el resultado de la operación y `project_git_status`: la rama principal, el cambio en curso (nombre, rama, fecha, número de estados guardados), los cambios aplazados, el número de archivos sin guardar y de estados sin enviar, la última versión, si en la rama principal hay cambios aceptados sin versión, y `next_steps` con una recomendación de qué hacer después.

**Errores:** rechaza un proyecto sin git con el consejo de llamar a `init_git`; rechaza una fusión a medias o un `HEAD` desconectado con una descripción de cómo terminarlos. Además, los errores comunes sobre el proyecto y sobre Linux.

**Limitaciones:** un contenido largo se recorta según la longitud de la respuesta; necesita Linux; la fecha en el nombre del cambio sigue la hora de Linux (UTC). A GitHub no se envía nada por sí solo; con la copia activa, el agente envía los estados con el comando `git push`.

<a id="postpone-change"></a>

## postpone_change

Guarda el cambio en curso y pasa a la rama principal.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** el resultado de la operación y `project_git_status`: la rama principal, el cambio en curso (nombre, rama, fecha, número de estados guardados), los cambios aplazados, el número de archivos sin guardar y de estados sin enviar, la última versión, si en la rama principal hay cambios aceptados sin versión, y `next_steps` con una recomendación de qué hacer después.

**Errores:** sin cambio en curso, error; rechaza un proyecto sin git con el consejo de llamar a `init_git`; rechaza una fusión a medias o un `HEAD` desconectado con una descripción de cómo terminarlos. Además, los errores comunes sobre el proyecto y sobre Linux.

**Limitaciones:** necesita Linux; la fecha en el nombre del cambio sigue la hora de Linux (UTC). A GitHub no se envía nada por sí solo; con la copia activa, el agente envía los estados con el comando `git push`.

<a id="resume-change"></a>

## resume_change

Guarda y aplaza el cambio en curso y pasa al cambio aplazado elegido.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `change` | texto | sí | nombre o rama del cambio de `get_git_status` |

**Devuelve:** el resultado de la operación y `project_git_status`: la rama principal, el cambio en curso (nombre, rama, fecha, número de estados guardados), los cambios aplazados, el número de archivos sin guardar y de estados sin enviar, la última versión, si en la rama principal hay cambios aceptados sin versión, y `next_steps` con una recomendación de qué hacer después.

**Errores:** cambio desconocido; rechaza un proyecto sin git con el consejo de llamar a `init_git`; rechaza una fusión a medias o un `HEAD` desconectado con una descripción de cómo terminarlos. Además, los errores comunes sobre el proyecto y sobre Linux.

**Limitaciones:** necesita Linux; la fecha en el nombre del cambio sigue la hora de Linux (UTC). A GitHub no se envía nada por sí solo; con la copia activa, el agente envía los estados con el comando `git push`.

<a id="accept-change"></a>

## accept_change

Guarda el cambio en curso y lo acepta en la rama principal (fusión con el mensaje `Accept change: <název>`).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** el resultado de la operación y `project_git_status`: la rama principal, el cambio en curso (nombre, rama, fecha, número de estados guardados), los cambios aplazados, el número de archivos sin guardar y de estados sin enviar, la última versión, si en la rama principal hay cambios aceptados sin versión, y `next_steps` con una recomendación de qué hacer después. Si hay conflicto, `accepted: false`, `conflict_files` y los pasos a seguir; la rama principal y el cambio quedan sin modificar.

**Errores:** sin cambio en curso, error; rechaza un proyecto sin git con el consejo de llamar a `init_git`; rechaza una fusión a medias o un `HEAD` desconectado con una descripción de cómo terminarlos. Además, los errores comunes sobre el proyecto y sobre Linux.

**Limitaciones:** necesita Linux; la fecha en el nombre del cambio sigue la hora de Linux (UTC). A GitHub no se envía nada por sí solo; con la copia activa, el agente envía los estados con el comando `git push`.

<a id="discard-change"></a>

## discard_change

Descarta un cambio. Sus estados guardados quedan en el historial en la rama `discarded/<název>`.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `change` | texto | sí | nombre o rama del cambio |

**Devuelve:** `discarded` y `kept_in`; y el resultado de la operación y `project_git_status`: la rama principal, el cambio en curso (nombre, rama, fecha, número de estados guardados), los cambios aplazados, el número de archivos sin guardar y de estados sin enviar, la última versión, si en la rama principal hay cambios aceptados sin versión, y `next_steps` con una recomendación de qué hacer después.

**Errores:** cambio desconocido; rechaza un proyecto sin git con el consejo de llamar a `init_git`; rechaza una fusión a medias o un `HEAD` desconectado con una descripción de cómo terminarlos. Además, los errores comunes sobre el proyecto y sobre Linux.

**Limitaciones:** necesita Linux; la fecha en el nombre del cambio sigue la hora de Linux (UTC). A GitHub no se envía nada por sí solo; con la copia activa, el agente envía los estados con el comando `git push`.

<a id="restore-state"></a>

## restore_state

Devuelve los archivos del proyecto a un estado guardado, a la rama principal o a una versión, como un nuevo estado guardado; el historial no se reescribe y la vuelta atrás se puede deshacer.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `target` | texto | sí | estado guardado (commit), `main` o `v<N>` |

**Devuelve:** `restored_to` y, si procede, `protected_files_unchanged` con los archivos que no han cambiado porque están protegidos; y el resultado de la operación y `project_git_status`: la rama principal, el cambio en curso (nombre, rama, fecha, número de estados guardados), los cambios aplazados, el número de archivos sin guardar y de estados sin enviar, la última versión, si en la rama principal hay cambios aceptados sin versión, y `next_steps` con una recomendación de qué hacer después.

**Errores:** destino desconocido; rechaza un proyecto sin git con el consejo de llamar a `init_git`; rechaza una fusión a medias o un `HEAD` desconectado con una descripción de cómo terminarlos. Además, los errores comunes sobre el proyecto y sobre Linux.

**Limitaciones:** los archivos excluidos en `.gitignore` y los archivos protegidos no cambian; necesita Linux; la fecha en el nombre del cambio sigue la hora de Linux (UTC). A GitHub no se envía nada por sí solo; con la copia activa, el agente envía los estados con el comando `git push`.

<a id="create-version"></a>

## create_version

Publica una versión: la etiqueta `v<N>` en el último estado de la rama principal. El agente solo la llama cuando el usuario se lo indica.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** `{"created": "v3"}`, o `false` con el motivo si el último estado ya es una versión; y el resultado de la operación y `project_git_status`: la rama principal, el cambio en curso (nombre, rama, fecha, número de estados guardados), los cambios aplazados, el número de archivos sin guardar y de estados sin enviar, la última versión, si en la rama principal hay cambios aceptados sin versión, y `next_steps` con una recomendación de qué hacer después.

**Errores:** rechaza un proyecto sin git con el consejo de llamar a `init_git`; rechaza una fusión a medias o un `HEAD` desconectado con una descripción de cómo terminarlos. Además, los errores comunes sobre el proyecto y sobre Linux.

**Limitaciones:** necesita Linux; la fecha en el nombre del cambio sigue la hora de Linux (UTC). A GitHub no se envía nada por sí solo; con la copia activa, el agente envía los estados con el comando `git push`.

<a id="remote-list"></a>

## remote_list

Muestra los archivos del servidor remoto del proyecto.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `server` | texto | sí | nombre del servidor remoto del proyecto |
| `path` | texto | no | carpeta relativa a la carpeta del servidor; vacía es la carpeta del servidor |
| `recursive` | sí/no | no | todos los archivos que hay debajo, con sus rutas |

**Devuelve:** el proyecto, el servidor, la carpeta en el servidor (`remote_dir`) y la carpeta local (`local_dir`), y `entries` con nombre, tipo, tamaño y hora del cambio.

**Errores:** `unknown_server`, cuando el proyecto no tiene un servidor con ese nombre (no se puede usar el servidor de otro proyecto); servidor pendiente de confirmación del usuario; `unknown_host_key` con la huella, que solo el usuario confirma en la ventana; servidor no disponible, inicio de sesión rechazado, certificado FTPS no válido; ruta fuera de la carpeta del servidor o del proyecto; permiso insuficiente en el servidor. Además, los errores comunes sobre el proyecto.

**Limitaciones:** la transferencia la hace la app fuera de Linux, directamente desde la red del ordenador; las reglas de direcciones permitidas de Linux no se aplican a ella, el alcance lo define solo el servidor configurado. El agente nunca recibe la contraseña ni la clave.

<a id="remote-download"></a>

## remote_download

Descarga un archivo del servidor remoto a la carpeta del proyecto.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `server` | texto | sí | nombre del servidor remoto del proyecto |
| `remote_path` | texto | sí | archivo relativo a la carpeta del servidor |
| `local_path` | texto | sí | archivo en la carpeta del proyecto |

**Devuelve:** el proyecto, el servidor, la carpeta en el servidor (`remote_dir`) y la carpeta local (`local_dir`), el número de archivos y de bytes.

**Errores:** `unknown_server`, cuando el proyecto no tiene un servidor con ese nombre (no se puede usar el servidor de otro proyecto); servidor pendiente de confirmación del usuario; `unknown_host_key` con la huella, que solo el usuario confirma en la ventana; servidor no disponible, inicio de sesión rechazado, certificado FTPS no válido; ruta fuera de la carpeta del servidor o del proyecto; permiso insuficiente en el servidor. Además, los errores comunes sobre el proyecto.

**Limitaciones:** no se pueden escribir archivos protegidos del proyecto; la transferencia la hace la app fuera de Linux, directamente desde la red del ordenador; las reglas de direcciones permitidas de Linux no se aplican a ella, el alcance lo define solo el servidor configurado. El agente nunca recibe la contraseña ni la clave.

<a id="remote-upload"></a>

## remote_upload

Sube un archivo del proyecto al servidor remoto; sobrescribe el archivo existente.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `server` | texto | sí | nombre del servidor remoto del proyecto |
| `local_path` | texto | sí | archivo en la carpeta del proyecto |
| `remote_path` | texto | sí | archivo relativo a la carpeta del servidor |

**Devuelve:** el proyecto, el servidor, la carpeta en el servidor (`remote_dir`) y la carpeta local (`local_dir`), el número de archivos y de bytes.

**Errores:** `unknown_server`, cuando el proyecto no tiene un servidor con ese nombre (no se puede usar el servidor de otro proyecto); servidor pendiente de confirmación del usuario; `unknown_host_key` con la huella, que solo el usuario confirma en la ventana; servidor no disponible, inicio de sesión rechazado, certificado FTPS no válido; ruta fuera de la carpeta del servidor o del proyecto; permiso insuficiente en el servidor. Además, los errores comunes sobre el proyecto.

**Limitaciones:** solo con un servidor con permiso de lectura y subida; el archivo se sube con un nombre temporal y se renombra solo cuando está completo; la transferencia la hace la app fuera de Linux, directamente desde la red del ordenador; las reglas de direcciones permitidas de Linux no se aplican a ella, el alcance lo define solo el servidor configurado. El agente nunca recibe la contraseña ni la clave.

<a id="remote-sync"></a>

## remote_sync

Sincroniza una carpeta del servidor con una carpeta del proyecto: sube solo los archivos cambiados (según el tamaño y la hora del cambio).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `server` | texto | sí | nombre del servidor remoto del proyecto |
| `local_dir` | texto | no | carpeta del proyecto; vacía es todo el proyecto |
| `version` | texto | no | versión `v<N>` en lugar de `local_dir`; la carpeta del proyecto no cambia, necesita Linux |
| `remote_dir` | texto | no | carpeta relativa a la carpeta del servidor |
| `dry_run` | sí/no | no | solo decir qué pasaría |

**Devuelve:** el proyecto, el servidor, la carpeta en el servidor (`remote_dir`) y la carpeta local (`local_dir`), y `result`: los subidos, el número de omitidos, los borrados (archivos y carpetas vacías), errores y bytes.

**Errores:** `unknown_server`, cuando el proyecto no tiene un servidor con ese nombre (no se puede usar el servidor de otro proyecto); servidor pendiente de confirmación del usuario; `unknown_host_key` con la huella, que solo el usuario confirma en la ventana; servidor no disponible, inicio de sesión rechazado, certificado FTPS no válido; ruta fuera de la carpeta del servidor o del proyecto; permiso insuficiente en el servidor. Además, los errores comunes sobre el proyecto.

**Limitaciones:** solo con un servidor con permiso de leer y subir (`read_write`); con `read` termina con `permission_denied` antes de transferir nada; tras subir, borra en la carpeta de destino del servidor todos los archivos y carpetas vacías que no están en el origen, sin importar quién los creó; `dry_run` solo los enumera; una sincronización interrumpida la termina la siguiente llamada; `local_dir` y `version` a la vez son un error; con `version`, si el tamaño del archivo es el mismo, decide su contenido; la transferencia la hace la app fuera de Linux, directamente desde la red del ordenador; las reglas de direcciones permitidas de Linux no se aplican a ella, el alcance lo define solo el servidor configurado. El agente nunca recibe la contraseña ni la clave.

<a id="remote-delete"></a>

## remote_delete

Borra un archivo del servidor remoto.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `server` | texto | sí | nombre del servidor remoto del proyecto |
| `remote_path` | texto | sí | archivo relativo a la carpeta del servidor |

**Devuelve:** el proyecto, el servidor, la carpeta en el servidor (`remote_dir`) y la carpeta local (`local_dir`), y `deleted: true`.

**Errores:** `unknown_server`, cuando el proyecto no tiene un servidor con ese nombre (no se puede usar el servidor de otro proyecto); servidor pendiente de confirmación del usuario; `unknown_host_key` con la huella, que solo el usuario confirma en la ventana; servidor no disponible, inicio de sesión rechazado, certificado FTPS no válido; ruta fuera de la carpeta del servidor o del proyecto; permiso insuficiente en el servidor. Además, los errores comunes sobre el proyecto.

**Limitaciones:** solo con un servidor con el permiso `read_write`; la transferencia la hace la app fuera de Linux, directamente desde la red del ordenador; las reglas de direcciones permitidas de Linux no se aplican a ella, el alcance lo define solo el servidor configurado. El agente nunca recibe la contraseña ni la clave.

<a id="propose-remote-server"></a>

## propose_remote_server

Propone un servidor remoto para el proyecto, sin contraseña. El usuario completa en la ventana la contraseña o la clave y confirma el servidor; hasta entonces no se puede usar.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `name` | texto | sí | nombre del servidor en el proyecto |
| `protocol` | texto | sí | `sftp` o `ftps` |
| `host` | texto | sí | dominio o dirección |
| `port` | número | no | por defecto 22 (SFTP), 21 (FTPS) |
| `username` | texto | sí | usuario en el servidor |
| `auth` | texto | no | `password` (por defecto) o `key` (solo SFTP) |
| `remote_dir` | texto | sí | carpeta absoluta en el servidor, fuera de la cual el agente no puede llegar |
| `permission` | texto | no | `read` o `read_write` (por defecto; subir, sobrescribir y borrar) |

**Devuelve:** `{"status": "pending"}` con el consejo de pedir al usuario que lo confirme.

**Errores:** datos no válidos (carpeta relativa, clave con FTPS, nombre vacío). Además, los errores comunes sobre el proyecto.

**Limitaciones:** volver a proponer un servidor con el mismo nombre lo cambia y requiere una nueva confirmación.

<a id="list-templates"></a>

## list_templates

Muestra las plantillas de proyecto que el usuario ha añadido en la ventana.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| – | | | |

**Devuelve:** `templates` con `template_id`, nombre, última versión, origen (`file` o `url`; nunca el enlace en sí), tamaño en bytes y momento en que se añadió.

**Errores:** ninguno especial.

**Limitaciones:** solo el usuario añade plantillas, en la ventana; el agente no puede añadirlas.

<a id="check-template-update"></a>

## check_template_update

Comprueba si la plantilla del proyecto tiene una versión más reciente. En una plantilla de un enlace, la aplicación descarga la lista de versiones; en una de un archivo, compara las versiones aceptadas.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** el estado (`status`):

| Estado | Significado y siguiente paso |
|---|---|
| `up_to_date` | el proyecto tiene la versión más reciente |
| `awaiting_user` | una nueva versión espera la confirmación del usuario en la ventana; el agente aún no recibe el contenido de los cambios, esperar al usuario |
| `migration_pending` | el usuario ha confirmado, hay una versión pendiente de aplicar; continuar con `get_template_update` |
| `invalid_link` | el enlace de la plantilla ya no es válido; el proyecto no cambia, el usuario pega un enlace nuevo |
| `unavailable` | el origen de la plantilla no responde ahora; intentarlo más tarde |
| `no_template` | el proyecto no se creó con una plantilla |
| `template_removed` | el usuario quitó la plantilla de la lista; no habrá más versiones |

**Errores:** los errores comunes sobre el proyecto.

**Limitaciones:** la comprobación también se hace sola cada vez que se permite el proyecto. El agente nunca recibe el enlace de la plantilla.

<a id="get-template-update"></a>

## get_template_update

Devuelve la versión de la plantilla pendiente de aplicar. Solo funciona tras la confirmación del usuario (estado `migration_pending`).

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |

**Devuelve:** la plantilla, la versión aplicada, la versión pendiente, sus instrucciones (`boxmybot-migration.md`) y los archivos que cambiaron entre la versión anterior y esta, cada uno con un tipo:

| Tipo | Qué hacer |
|---|---|
| `added` | nuevo en la plantilla; crearlo |
| `removed` | eliminado de la plantilla; quitarlo, salvo que las instrucciones o el usuario quieran otra cosa |
| `unchanged_by_user` | el usuario no lo ha cambiado desde la versión anterior; sustituirlo por el contenido nuevo |
| `changed_by_user` | el usuario lo cambió o falta; fusionarlo sin perder sus cambios y, si hay dudas, preguntar al usuario |
| `protected` | archivo protegido (por ejemplo `.vscode`); lo escribe la aplicación tras `complete_template_version`, solo si el usuario lo confirmó |

**Errores:** los errores comunes sobre el proyecto; nada que aplicar hasta que el usuario confirme.

**Limitaciones:** las versiones se aplican una tras otra, siempre la pendiente más baja.

<a id="read-template-file"></a>

## read_template_file

Lee un archivo de una versión guardada de la plantilla, por ejemplo para fusionarlo con el archivo del usuario.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `version` | texto | sí | versión de la plantilla, también la anterior (aplicada) |
| `path` | texto | sí | ruta del archivo en la plantilla |

**Devuelve:** el contenido del archivo con las mismas reglas que `read_file`.

**Errores:** los errores comunes sobre el proyecto; versión o ruta desconocidas.

**Limitaciones:** solo versiones guardadas de la plantilla del proyecto; no devuelve los archivos de descripción de la plantilla ni archivos fuera de ella.

<a id="complete-template-version"></a>

## complete_template_version

Informa de que la versión pendiente está aplicada.

| Parámetro | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `token` | texto | sí | token del proyecto de `request_project` |
| `version` | texto | sí | la versión pendiente |

**Devuelve:** la nueva versión aplicada y lo que queda. La aplicación escribe los archivos protegidos confirmados de esta versión; un archivo que el usuario cambió queda sin cambios y el usuario ve la diferencia en el detalle del proyecto.

**Errores:** los errores comunes sobre el proyecto; solo se puede informar de la versión pendiente; el error indica cuál es.

**Limitaciones:** tras la última versión, la plantilla del proyecto está al día. Una aplicación en curso sobrevive al reinicio de la aplicación y a la retirada del permiso.

<a id="get-template-prompt"></a>

## get_template_prompt (eliminado)

Esta herramienta ya no existe. Una plantilla es solo un zip con los archivos del proyecto; las
instrucciones para el agente suelen estar en el archivo `AGENTS.md` del proyecto.

<a id="typical-tasks"></a>

## Tareas habituales

Los ejemplos son de una ejecución real de la app con el proyecto `web`. En cada
llamada aparecen el nombre de la herramienta y los parámetros; debajo, la
respuesta.

<a id="task-environment"></a>

### Conocer el entorno

Todavía no hay una herramienta propia para esto; el agente lo pregunta con un
comando.

```text
list_projects {}

{"projects":[{"access":false,"name":"web"}]}
```

```text
request_project {"name": "web", "reason": "Upravím úvodní stránku webu."}

{"how_to_use":"pass this token as `token` in every call for this project; …","project":"web","status":"granted","token":"bmb_…"}
```

```text
run_command {"token": "bmb_…", "command": "python3 --version; uv --version; git --version"}

{"duration_seconds": 1.3, "exit_code": 0}
stdout:
Python 3.13.5
uv 0.14.0
git version 2.47.3
```

En el primer comando, la respuesta llega solo después del arranque de Linux,
normalmente en 10 a 25 segundos.

<a id="task-edit-file"></a>

### Leer y modificar un archivo

```text
read_file {"token": "bmb_…", "path": "index.html"}

<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
{"first_line": 1, "total_lines": 5}
```

```text
edit_file {"token": "bmb_…", "path": "index.html",
           "old_text": "<h1>Vítejte</h1>", "new_text": "<h1>Vítejte v kavárně</h1>"}

Edited.
```

Si el fragmento no está en el archivo, no cambia nada y el agente recibe un
error:

```text
old_text was not found, the file is unchanged; read the file and copy the exact text
```

<a id="task-python"></a>

### Script en Python

En el proyecto hay una tabla `ceny.csv`. El agente escribe un script y lo
ejecuta:

```text
write_file {"token": "bmb_…", "path": "prumer.py",
            "content": "import csv\n\nwith open(\"ceny.csv\", encoding=\"utf-8\") as f:\n    ceny = [int(r[\"cena\"]) for r in csv.DictReader(f)]\nprint(\"Průměrná cena:\", sum(ceny) / len(ceny))\n"}

Written 163 bytes.
```

```text
run_command {"token": "bmb_…", "command": "python3 prumer.py"}

{"duration_seconds": 0.9, "exit_code": 0}
stdout:
Průměrná cena: 67.0
```

Un paquete de Python se descarga sin preguntar; las direcciones de PyPI están
en la lista por defecto:

```text
run_command {"token": "bmb_…", "command": "uv venv ~/venv && uv pip install --python ~/venv requests"}
```

<a id="task-internet"></a>

### Pedir acceso a internet

Un comando que necesita una dirección no permitida termina con error, y la
respuesta de `run_command` tiene `blocked_connections` con el dominio, el
puerto, el protocolo y el motivo. Entonces el agente llama a `request_domain`
con un motivo. En la ventana de la app aparece arriba la solicitud con los
botones Permitir y Rechazar, y llega un aviso del sistema. Tras el permiso, el
agente repite el comando.

<a id="task-web-server"></a>

### Servidor web en segundo plano

```text
start_background_command {"token": "bmb_…", "command": "python3 -u -m http.server 8000"}

{"command_id": "c1"}
```

```text
run_command {"token": "bmb_…", "command": "sleep 10; curl -s http://localhost:8000/"}

{"duration_seconds": 10.7, "exit_code": 0}
stdout:
<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
```

```text
read_background_output {"token": "bmb_…", "command_id": "c1"}

{"next_offset": 121, "status": "running"}
Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...
127.0.0.1 - - [11/Dec/2026 12:20:59] "GET / HTTP/1.1" 200 -
```

```text
stop_background_command {"token": "bmb_…", "command_id": "c1"}

Stopped.
```

Cómo se ve la página lo averigua el agente con la herramienta
`take_screenshot`, y los errores que tiene, con la herramienta
`get_page_status`. La primera vez, la app ofrece instalar para ello el
complemento Navegador.

<a id="task-save-version"></a>

### Guardar una versión

```text
init_git {"token": "bmb_…"}

created
```

El nombre y el correo electrónico del autor los indica el agente directamente
en el comando; si no, el autor será `BoxMyBot user`:

```text
run_command {"token": "bmb_…",
             "command": "git add -A && git -c user.name='Jana' -c user.email='jana@example.com' commit -q -m 'První verze webu' && git log --oneline"}

{"duration_seconds": 2.9, "exit_code": 0}
stdout:
a7ceae6 První verze webu
```

Sin la copia de seguridad activa, la versión solo se guarda en la carpeta del proyecto; con la copia, el agente la envía con el comando `git push`.
