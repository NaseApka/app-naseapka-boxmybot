# Lo que la app puede y no puede hacer

<a id="what-it-does"></a>

## Lo que hace

- La primera vez que la abres te ofrece elegir la carpeta de proyectos y te muestra de antemano qué
  subcarpetas se convertirán en proyectos. Puedes cambiar la carpeta más adelante.
- En la ventana muestra los proyectos y los agentes que se han conectado, con la hora de la última
  conexión.
- El agente trabaja solo en los proyectos que le permitas. Él mismo pide un proyecto (o crear uno
  nuevo) y tú permites o rechazas la solicitud en la ventana. Los permisos
  se ven en la ventana y puedes quitarlos cuando quieras; tras 7 días sin trabajo caducan solos.
- En un proyecto permitido, deja que el agente lea, escriba, edite y busque archivos.
- Con el botón **Detener trabajo** de la ventana o del menú del icono terminas al instante
  todo lo que hacen los agentes y apagas Linux. Después los agentes no pueden iniciar nada hasta
  que pulses **Continuar**.
- Ejecuta los comandos del agente en un Linux separado (Debian). Incluye Python, uv (gestión de
  entornos de Python), git, curl, ripgrep, jq, xmlstarlet, ImageMagick (convertir,
  reducir y girar imágenes, incluidas HEIC, JPEG, PNG y WebP), exiftool y las herramientas
  habituales de Linux. El agente puede instalar otros programas de Debian.
- Cuando se le pide, inicia un comando en segundo plano, por ejemplo un servidor web, y permite leer
  su salida y detenerlo.
- Crea git en el proyecto para poder guardar versiones. Los cambios y versiones también se ven
  en el detalle del proyecto.
- Abre la página del servidor del proyecto en un navegador sin ventana, hace
  una captura para computadora o móvil y detecta errores en la página. El navegador
  (Chromium) no forma parte de la instalación: es el complemento **Navegador**, que la
  app instala cuando el agente lo necesita por primera vez y tú lo permites.
- Hace copias de los proyectos en repositorios privados de tu GitHub, los descarga en
  otra computadora y también hace copia de los ajustes de la app.
- Si la carpeta de un proyecto desaparece (la renombras, la mueves o la borras), en menos de
  un minuto muestra un aviso. Si la renombraste, te la ofrece directamente: los datos, la carpeta personal
  en Linux y los permisos de los agentes pasan a ella. Puedes elegir otra carpeta o
  confirmar que la borraste, y la app borra también los datos del proyecto.
- Muestra cuánto espacio ocupa en la computadora el disco de Linux y, en el detalle del proyecto, su
  carpeta personal. El espacio liberado en Linux se devuelve a la computadora como tarde cuando se apaga.
- En el detalle del proyecto puedes guardar un secreto (contraseña, clave de un servicio). Los comandos
  del proyecto lo reciben como variable de entorno con el mismo nombre; en la salida
  que ve el agente, su valor se sustituye por `***`. El valor solo está en el
  Administrador de credenciales de Windows, no en los archivos de la app ni en la carpeta del proyecto.
- Trabaja con archivos en el servidor remoto del proyecto (SFTP o FTPS con
  cifrado): los lista, los descarga, los sube y sincroniza una carpeta. El servidor se configura
  en el detalle del proyecto (el agente puede proponerlo sin contraseña); eliges qué puede hacer el agente
  y confirmas la huella del servidor. La sincronización nunca borra archivos que no subió
  la app.
- En el detalle del proyecto, tras confirmar, restablece el entorno (borra la carpeta personal en Linux)
  o borra el proyecto: la carpeta va a la papelera y los datos del proyecto en la app se borran.
- Plantillas de proyectos: añades un archivo zip y creas con él un proyecto en la ventana o a petición del agente. El proyecto recibe el contenido del zip y git; una plantilla con el mismo nombre sustituye a la anterior.
- El agente guarda el trabajo en curso como cambios, los acepta, vuelve a un estado anterior
  y, cuando se lo indicas, publica versiones, todo solo en esta computadora.
- La primera vez que la abres, muestra una bienvenida y una nota sobre la licencia; hasta
  que pulses **Continuar**, ningún agente se conecta.
- Con el botón «Comprobar que todo funciona» (o `--test` desde la línea de comandos)
  verifica Linux, los archivos, los comandos, el servidor web, internet, las direcciones permitidas
  y no permitidas, el navegador normal y la conexión del agente. Si hay un error, te dice qué
  hacer y ofrece un texto para la IA sin nombres, secretos ni contenido de archivos.
- Sigue funcionando como icono junto al reloj aunque cierres la ventana.

<a id="guarantees"></a>

## En qué puedes confiar

- **A través de la app, el agente solo llega a los proyectos que le permitas.** Sin
  permiso, solo puede saber sus nombres. Una ruta fuera de la carpeta del proyecto termina en error,
  aunque pase por un enlace a otra carpeta.
- **Los comandos se ejecutan por separado.** Linux no tiene tarjeta de red y de los archivos de la computadora solo ve
  los que le da la app: las carpetas de los proyectos permitidos en los que el agente
  está trabajando en ese momento.
  Si no se puede garantizar la separación, Linux no se inicia. El complemento Navegador
  también funciona solo en Linux, en la red del proyecto y con su propio usuario, nunca
  directamente en la computadora.
- **Los comandos solo llegan a direcciones permitidas.** Sin preguntar, solo a los paquetes de
  Python y de Debian. Cada dirección adicional la permites tú, y para un solo
  proyecto: el dominio, el protocolo (por ejemplo `https` o `ssh`) y el puerto. El agente
  puede pedirla, pero solo una persona puede permitirla en la ventana de la app. Los comandos no llegan a la red local
  ni a esta computadora, salvo que tú mismo indiques una dirección de la red local con su nombre exacto.
- **El agente no cambia los archivos según los cuales los programas de la computadora ejecutan
  comandos por sí solos.** Se trata de los ajustes de agentes y editores y de parte de los ajustes de git. Puede
  leerlos. El resumen está en la [interfaz MCP](mcp-interface.md).
- **El agente no obtiene los secretos a través de la app,** pero sus comandos sí los reciben,
  así que el agente podría mostrarlos a propósito de otra forma (por ejemplo en un archivo).
  Guarda solo datos con permisos limitados que se puedan invalidar fácilmente.
- **La app no escribe en los ajustes de Claude ni de Codex.**
- **Solo pueden conectarse los programas que iniciaste en esta computadora con
  tu cuenta.** No es posible conectarse desde internet, desde la red local ni desde otra cuenta.

<a id="not-working-yet"></a>

## Lo que aún no funciona

Estas partes están previstas, pero en esta versión **aún no funcionan**:

- versión para Ubuntu: está preparada, pero todavía no se ha probado en una computadora real.

<a id="not-guaranteed"></a>

## Lo que no hace ni garantiza

- **No vigila al agente fuera de sí misma.** Claude y Codex pueden leer archivos y ejecutar
  comandos también por su cuenta. Lo que pueden hacer se configura directamente en el agente.
  Lo mismo vale para otras extensiones y servidores MCP que le añadas al agente.
- **No vigila lo que el agente escribe en el proyecto.** Dentro del proyecto puede cambiar
  y borrar archivos, y la app no hace copia de ellos. Haz copia de las carpetas importantes o usa git.
- **No responde por los archivos que tú mismo ejecutes o abras.** Un programa creado por el
  agente o descargado de otro lugar, una vez ejecutado en Windows, ya funciona sin protección.
- **No comprueba si el trabajo del agente es correcto.** Revisa siempre el resultado.
- No funciona en Macs con procesador Intel y no está previsto.
- Los paquetes para Windows, Mac y Linux no tienen firma digital; el sistema no
  muestra un editor verificado.

<a id="responsibility"></a>

### Quién responde de qué

La app vigila los límites descritos arriba si la usas según la guía. De las consecuencias
de tus propias decisiones respondes tú: por ejemplo, si permites que el agente trabaje
fuera de la app, le añades otras extensiones, trabajas con código ajeno o ejecutas lo que
creó el agente.
