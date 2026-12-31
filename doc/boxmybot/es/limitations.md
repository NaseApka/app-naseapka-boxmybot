# Limitaciones y problemas conocidos

Las funciones que todavía no están en esta versión se enumeran en el
[resumen de lo que aún no funciona](capabilities.md#not-working-yet). Aquí tienes
lo que debes tener en cuenta en lo que sí funciona.

<a id="security"></a>

## Seguridad

- **Quien consiga la clave privada del autor de una plantilla puede publicar una versión
  que la app acepte como auténtica.** El autor protege la clave y, si se filtra, publica
  la plantilla de nuevo con un identificador nuevo.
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
- El aspecto «Según el sistema» se toma al iniciar la aplicación. Si cambia
  el modo claro u oscuro del sistema mientras se ejecuta, la ventana solo
  cambia después de volver a iniciar la aplicación.

<a id="speed"></a>

## Velocidad

- **Los comandos son más lentos que directamente en la computadora**, porque se ejecutan
  en una máquina virtual.
- **Sin virtualización rápida, Linux funciona en el modo de software lento**, varias veces
  más lento. En Windows lo acelera la función Windows Hypervisor Platform (botón
  **Acelerar**, se aplica tras reiniciar Windows); si la virtualización está desactivada
  en la configuración BIOS/UEFI, hay que activarla allí. En Ubuntu sin KVM, Linux sigue
  en el modo lento.
  En Windows 10 la virtualización rápida no funciona en el aislamiento de la app y Linux siempre se ejecuta allí en el modo lento.
- **En Windows leer archivos grandes del proyecto es más lento**: desde Linux, unas 9 veces más lento que directamente en Windows (unos 45 MB/s); escribir, unas 1,5 veces más lento. La conversión de vídeo no se frena por ello, decide el procesador; las operaciones sin conversión sobre archivos grandes (copiar, cortar) sí. `git status` en un proyecto con miles de archivos tarda varios segundos en Windows.
- **Escribir muchos archivos pequeños en el proyecto es lento**: decenas de milisegundos por
  archivo. El agente tiene la instrucción de guardar los paquetes descargados y los archivos auxiliares en la carpeta personal
  del proyecto, donde esto no ocurre.
- **El primer inicio de Linux tras la instalación puede tardar más**, cuando el antivirus
  revisa los archivos nuevos.
- Linux se apaga tras 30 minutos sin trabajo y el siguiente comando espera un poco a que
  arranque. Los comandos en segundo plano impiden que se apague.
- **En Linux funciona como mucho un navegador a la vez** (captura, ventana o
  navegador del agente). Otro proyecto lo espera como mucho 30 s y luego recibe
  la respuesta de intentarlo dentro de un rato.

<a id="agent-work"></a>

## Trabajo del agente

- **Los comandos solo tienen internet hacia direcciones permitidas.** Sin preguntar, solo los paquetes de
  Python (PyPI) y de Debian. GitHub y npm hay que permitirlos. La app corta al instante
  una conexión a una dirección no permitida y el agente se entera, con el motivo.
- **Las direcciones se permiten en el detalle del proyecto** (haciendo clic en el proyecto en la ventana), confirmando
  la solicitud del agente o escribiéndolas en el archivo `projects.yaml`. El protocolo, el puerto y las conexiones bloqueadas están en el detalle del proyecto al desplegar **Detalles**.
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
- **Los programas que instaló el agente desaparecen tras una actualización de la app
  que trae un Linux nuevo.** Sobreviven a un reinicio de Linux; tras la actualización
  el agente los vuelve a pedir. Las carpetas personales de los proyectos se conservan.
- **El complemento Navegador se descarga de internet** y ocupa unos 750 MB. Sin
  internet no se puede instalar.
- La espera máxima para un comando es de 200 segundos. El trabajo más largo debe ir en segundo plano.
- La app detecta en menos de un minuto una carpeta renombrada o movida como carpeta que falta
  y ofrece vincularla a la nueva carpeta. Si rechazas, la carpeta renombrada
  se convierte en un proyecto nuevo con la carpeta personal vacía.
- Los archivos de `~/tmp` desaparecen al apagarse Linux, incluidas las salidas completas de los comandos.

