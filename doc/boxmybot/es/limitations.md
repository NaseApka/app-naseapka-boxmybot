# Limitaciones y problemas conocidos

Las funciones que todavía no están en esta versión se enumeran en el
[resumen de lo que aún no funciona](capabilities.md#not-working-yet). Aquí tienes
lo que debes tener en cuenta en lo que sí funciona.

<a id="security"></a>

## Seguridad

- **La app no distingue entre los programas de tu cuenta.** Cualquier programa que inicies en la computadora
  con tu cuenta puede llegar a los proyectos a través de ella. A los programas en los que
  no confías no se lo permitas: simplemente no los ejecutes.
- **En Linux, los proyectos permitidos solo están separados entre sí por la cuenta de usuario de Linux.**
  Si un comando aprovechara un fallo de Linux y obtuviera permisos de administrador, vería todos los
  proyectos permitidos y las carpetas personales de todos los proyectos en Linux, incluso de los no permitidos. Los proyectos que no
  le has permitido al agente no llegan a Linux. No podría llegar a nada más de la computadora.
- **La app no protege los archivos del proyecto antes de un cambio.** Lo que el agente sobrescriba o borre
  no se puede recuperar en BoxMyBot, salvo que esté en el historial de git. Pon en el proyecto
  copias, no los únicos originales, y guarda tu trabajo en versiones.

<a id="computer-and-installation"></a>

## Computadora e instalación

- **Windows 10 solo con actualizaciones de seguridad extendidas (ESU)
  y como máximo hasta el 12. 10. 2027.** Sin ellas, Windows 10 no recibe correcciones
  de seguridad.
- **Los paquetes para Windows, Mac y Linux no tienen firma digital.** El sistema
  no muestra un editor verificado y puede avisar durante la instalación o
  bloquear la app; en Windows 11, sobre todo la función Smart App Control. Los pasos están en la [instalación](installation.md#install-windows).
- **El instalador no detecta un procesador de dos núcleos con cuatro hilos.** Una computadora así
  no cumple los requisitos, pero no aparece ningún aviso. Comprueba tú mismo el número de núcleos.
- **No se admiten los Macs con procesador Intel ni sistemas anteriores a macOS 15.**
  El sistema rechaza la app en ellos con su propio mensaje.
- **En Mac, la app no ve si en Ajustes del Sistema está prohibido iniciarla al iniciar sesión.**
  El interruptor en los Ajustes de la app muestra entonces activado, aunque la app no se inicie
  al iniciar sesión.
- **En Mac, la app no detecta si la nueva versión falla después de actualizarse.** Vuelve a la
  versión anterior solo si el cambio o el inicio fallan de inmediato. Si la
  nueva versión falla más tarde, vuelve a instalar la app con el comando de la guía.
- Si desactivas el inicio de la app en el Administrador de tareas, la ventana de la app no lo muestra.
- La carpeta de proyectos no puede estar en un disco de red.

<a id="speed"></a>

## Velocidad

- **Los comandos son más lentos que directamente en la computadora**, porque Linux se ejecuta
  en un emulador por software.
- **Escribir muchos archivos pequeños en el proyecto es lento**: decenas de milisegundos por
  archivo. El agente tiene la instrucción de guardar los paquetes descargados y los archivos auxiliares en la carpeta personal
  del proyecto, donde esto no ocurre.
- **El primer inicio de Linux tras la instalación puede tardar más**, cuando el antivirus
  revisa los archivos nuevos.
- Linux se apaga tras 30 minutos sin trabajo y el siguiente comando espera un poco a que
  arranque. Los comandos en segundo plano impiden que se apague.

<a id="agent-work"></a>

## Trabajo del agente

- **Los comandos solo tienen internet hacia direcciones permitidas.** Sin preguntar, solo los paquetes de
  Python (PyPI) y Alpine Linux. GitHub y npm hay que permitirlos. La app corta al instante
  una conexión a una dirección no permitida y el agente se entera, con el motivo.
- **Las direcciones se permiten en el detalle del proyecto** (haciendo clic en el proyecto en la ventana), confirmando
  la solicitud del agente o escribiéndolas en el archivo `projects.yaml`. El protocolo, el puerto
  y las conexiones bloqueadas solo se muestran en el modo avanzado de la ventana (Ajustes).
- **Una web de Linux solo se ve en esta computadora.** El agente la publica en la dirección
  `http://localhost:<číslo>/`; no se abre desde el teléfono ni desde otra computadora de la red.
  La publicación termina al apagarse Linux o el servidor; después el agente la vuelve a publicar
  en la misma dirección.
- **En la carpeta del proyecto no se pueden crear enlaces a archivos** (symlinks). El agente
  usa una copia. La app rechaza un enlace existente que lleve fuera del proyecto.
- **No puede haber dos archivos que solo se diferencien en mayúsculas y minúsculas**, por ejemplo
  `Obrazek.png` y `obrazek.png`.
- **El comando `git init` falla en el proyecto**, igual que descargar en él un repositorio
  ajeno. Git lo crea una herramienta de la app.
- **El autor de las versiones guardadas es `BoxMyBot user`,** salvo que el agente indique un nombre
  y un correo en el comando. No se pueden configurar de forma permanente en el proyecto.
- **Los programas que vigilan cambios en archivos pueden no detectar un archivo nuevo, borrado o
  renombrado**, si el cambio se hizo en Windows. El agente debe reiniciarlos
  entonces. Los cambios en el contenido de un archivo los detectan en menos de un segundo.
- **Al apagarse Linux se pierden los comandos en segundo plano y su salida.**
- La espera máxima para un comando es de 200 segundos. El trabajo más largo debe ir en segundo plano.
- La app detecta en menos de un minuto una carpeta renombrada o movida como carpeta que falta
  y ofrece vincularla a la nueva carpeta. Si rechazas, la carpeta renombrada
  se convierte en un proyecto nuevo con la carpeta personal vacía.
- Los archivos de `~/tmp` desaparecen al apagarse Linux, incluidas las salidas completas de los comandos.

