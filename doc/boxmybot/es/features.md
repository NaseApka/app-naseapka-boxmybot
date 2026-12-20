# Resumen de funciones

Todo lo que encuentras en BoxMyBot, en un solo lugar: qué hace cada función, para qué sirve
y cómo se usa. Los detalles están en las guías enlazadas.

<a id="basics"></a>

## Lo básico: proyectos, agente y Linux

- **Carpeta de proyectos.** La primera vez que abres la app eliges una carpeta; la predeterminada
  es `BoxMyBot` en tu carpeta personal. Cada subcarpeta suya es un **proyecto**.
  El agente trabaja solo con los archivos del proyecto que le permitas. Puedes cambiar la carpeta
  con el botón **Cambiar** de la ventana principal y abrirla con el botón **Abrir carpeta**.
- **Conexión con el agente.** Claude o ChatGPT/Codex se conectan a la app mediante
  la interfaz MCP. El botón **Conectar agente** de la ventana principal muestra los pasos
  ([Conexión con Claude y Codex](connecting-agents.md)). La lista **Agentes**
  muestra quién se conectó y cuándo fue la última vez.
- **Permiso para un proyecto.** Cuando el agente quiere trabajar por primera vez con un proyecto, arriba
  en la ventana aparece una solicitud con los botones **Permitir** y **Rechazar**. Los proyectos
  permitidos están en la lista **Proyectos permitidos**; con el botón **Quitar** le retiras
  el acceso al agente. El agente también puede crear un proyecto, siempre con tu permiso.
- **Linux separado.** Los comandos del agente se ejecutan en un pequeño Linux dentro de la app, no en
  tu sistema. Se inicia solo con el primer comando y se apaga tras un rato
  sin actividad. Su estado se ve en cada proyecto; el botón **Apagar Linux** lo apaga
  al instante. La ventana muestra cuánto espacio ocupa el disco de Linux.
- **Lo que el agente puede hacer a través de la app:** leer y editar los archivos del proyecto, buscar
  en ellos, ejecutar comandos y programas en segundo plano, instalar programas en
  Linux, iniciar un servidor web y hacer una captura de la página, guardar cambios
  y versiones, transferir archivos a servidores remotos. La descripción completa está en [Interfaz
  MCP](mcp-interface.md); lo que la app no garantiza, en [Lo que la app puede y no puede
  hacer](capabilities.md).

<a id="main-window"></a>

## Ventana principal

- **Detener trabajo** (botón rojo arriba, también en el menú del icono): termina
  al instante todos los comandos, transferencias y envíos a GitHub, y apaga Linux. El agente
  no puede hacer nada hasta que pulses **Continuar**; esto sigue valiendo aunque reinicies
  la app. La ventana muestra qué se interrumpió. Con el trabajo detenido no se puede iniciar
  la comprobación «todo funciona».
- **Solicitudes del agente** arriba en la ventana: de un proyecto, de una dirección de internet, de activar
  la copia, de un servidor remoto y de ajustes de una plantilla. Cada una la permites o
  la rechazas.
- **Errores con consejo**: cuando algo deja de funcionar (Linux termina de forma inesperada o
  no responde, se repite el mismo error), la ventana te lo dice y ofrece una comprobación.
- **Proyectos**: en cada uno se ve si el agente está trabajando o cuándo lo hizo por última vez, el estado de
  Linux, los comandos en segundo plano en marcha y un aviso si hay una copia sin enviar.
  Haz clic en el nombre para abrir el detalle del proyecto. Una carpeta que falta aparece marcada
  en rojo con los botones **Elegir otra carpeta…** y **Borrar datos**.
- **Plantillas de proyectos**: **Añadir plantilla…** (o arrastrar un zip a la ventana),
  **Nuevo proyecto desde plantilla**, quitar una plantilla
  ([Plantillas de proyectos](project-templates.md)).
- **Comprobar que todo funciona**: prueba paso a paso Linux, los archivos, un
  comando, el servidor web, internet, una dirección permitida y otra no permitida, tu
  navegador y la conexión con el agente. Si hay un error, te aconseja y ofrece **Copiar** el texto
  para la IA. Lo mismo se puede iniciar con el comando `boxmybot --test`.
- **Copia en GitHub**: conectar una cuenta de GitHub, descargar proyectos de GitHub
  (**Descargar proyectos de GitHub**) y desconectar.
- **Ajustes** y **Acerca de** (versión y novedades).

<a id="project-detail"></a>

## Detalle del proyecto

- **Direcciones permitidas**: a qué direcciones de internet puede acceder el proyecto además de la
  lista predeterminada. Puedes añadir o quitar direcciones; los **Conjuntos de direcciones** (p. ej. GitHub
  o npm) los añades con un clic. En el modo avanzado también ves
  el protocolo, el puerto y la lista de conexiones bloqueadas, que puedes permitir
  marcándolas.
- **Cambios y versiones**: el agente trabaja en cambios con nombre y guarda estados.
  Un cambio se puede **Aceptar**, **Aplazar** o **Descartar**; los archivos se pueden **Volver a un estado anterior**,
  y puedes **Crear versión**. Un proyecto sin git muestra un aviso
  y el botón **Activar git**.
- **Copia en GitHub**: activar y desactivar la copia del proyecto en un repositorio privado de
  GitHub, la hora de la última copia y los archivos que no se copian.
- **Servidores remotos**: añadir un servidor (SFTP o FTPS), confirmar un servidor
  propuesto por el agente, **Probar conexión**. Las contraseñas se quedan en la computadora;
  el agente no las ve.
- **Direcciones publicadas**: webs que el agente inició en Linux y abrió en
  tu navegador, con los botones **Abrir** y **Desactivar**.
- **Secretos**: contraseñas y claves que reciben los comandos del agente como variables
  de entorno. El agente puede obtenerlas, así que guarda solo datos con permisos
  limitados.
- **Espacio en Linux**: cuánto ocupa la carpeta personal del proyecto en Linux.
- **Permisos de los agentes**: quién tiene acceso al proyecto, con el botón **Quitar**.
- **Texto para las instrucciones del proyecto**: texto opcional para Claude o Codex
  con el botón Copiar; así el agente sabe por sí mismo que debe trabajar a través de BoxMyBot.
- **Restablecer entorno** (borra la carpeta personal del proyecto en Linux; los archivos del proyecto
  se conservan) y **Borrar proyecto**.

<a id="settings"></a>

## Ajustes

- **Apariencia** (claro, oscuro, según el sistema) y **Modo de la ventana**: el de principiante
  oculta los detalles técnicos y el avanzado los muestra.
- **Iniciar al iniciar sesión**: activado desde la instalación, para que el agente pueda
  conectarse en cualquier momento.
- **Buscar actualizaciones.** Instalación automática de una nueva versión: **Aún no funciona**;
  la nueva versión se instala con el comando de la
  [guía](installation.md).
- **Memoria para Linux**: como máximo la mitad de la memoria de la computadora; se aplica la próxima vez
  que se inicie Linux.
- **Copia de los ajustes** y **Copia de contraseñas**: ajustes, proyectos y contraseñas en
  GitHub ([Copia de los ajustes y contraseñas](settings-backup.md)).
- **Registros**: lo que hizo la app; **Ver contenido** y **Guardar en archivo**
  para soporte o para tu IA. No contienen contraseñas ni el contenido de los archivos
  ([Instalación y desinstalación](installation.md)).
- En Linux, **Desinstalar BoxMyBot**.

<a id="tray"></a>

## Icono en el área de notificación

La app sigue funcionando en segundo plano aunque cierres la ventana. El icono muestra el estado (todo bien,
algo no funciona, trabajo detenido, una solicitud te espera) y el número de agentes
conectados. Menú: **Abrir**, **Detener trabajo** / **Continuar**, **Apagar
Linux**, **Salir**. Una solicitud nueva, un error o una versión nueva llegan como
notificación del sistema.

<a id="first-start"></a>

## Pantalla de bienvenida y cuenta aparte

La primera vez que abres la app, te pregunta si quieres usarla en esta cuenta de la
computadora o en una aparte. Al continuar aceptas la licencia
(**Ver licencia**). La opción **Quiero una cuenta aparte** prepara un texto para la IA,
que te guía para crear la cuenta ([Cuenta aparte en la
computadora](separate-account.md)).
