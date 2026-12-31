# Instalación y desinstalación

La app se instala con un solo comando. Primero comprueba si tu equipo
cumple los requisitos y solo después descarga la app. No necesitas permisos de administrador.
Los comandos funcionan a partir de la primera publicación de la app.

<a id="install"></a>

## Instalación según el sistema

- [Windows](#install-windows)
- [Mac](#install-macos)
- [Linux](#install-linux)

Si la instalación falla: [qué hacer](#install-failed).

<a id="install-failed"></a>

## Si la instalación falla

El mensaje final indica el paso y el código, por ejemplo «paso download-package, código
download-failed». Si ya tenías una versión de la app, se conserva. Revisa tu
conexión a internet y vuelve a ejecutar el comando. Si no se soluciona, copia el paso y el código,
añade tu sistema y envíalos a podpora@naseapka.cz.

<a id="install-windows"></a>

## Windows

<a id="windows-requirements"></a>

### Qué necesita un equipo con Windows

| Requisito | Cómo comprobarlo |
|---|---|
| Windows 11, o Windows 10 con compilación 17763 o posterior | pulsa las teclas Windows + R, escribe `winver` y confirma |
| procesador Intel o AMD, no ARM | Configuración → Sistema → Información, línea **Tipo de sistema**: debe decir «x64» |
| al menos 4 núcleos de procesador | Administrador de tareas → Rendimiento → CPU, línea **Núcleos** |
| al menos 8 GB de memoria | Configuración → Sistema → Información, línea **RAM instalada** |

No necesitas permisos de administrador.

<a id="windows-steps"></a>

### Pasos en Windows

1. Abre PowerShell: pulsa la tecla Windows, escribe `powershell`
   y confirma.
2. Pega este comando y confírmalo:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

3. Si tu equipo no cumple algún requisito, el comando te lo dice y te pregunta
   si quieres continuar. En un equipo menos potente la app puede no funcionar bien.
4. Windows puede mostrar una ventana azul **Windows protegió su PC**,
   porque el programa no tiene firma digital. Haz clic en **Más información**
   y luego en **Ejecutar de todas formas**.
5. Después de instalarse, la app se abre sola. La próxima vez la encontrarás en el menú Inicio como
   **BoxMyBot**.

El archivo `boxmybot-0.3.4-x86_64-windows-setup.exe`
de la publicación de la app hace la misma instalación.

<a id="first-start"></a>

### Primer inicio

1. La pantalla de bienvenida te recibe. Con el botón **Ver licencia** lees la
   licencia; con el botón **Continuar** la aceptas.
2. Elige la carpeta para los proyectos:

   - La app te propone la carpeta `BoxMyBot` dentro de tu carpeta de usuario. Déjala o
     elige otra con el botón **Elegir otra carpeta**.
   - Revisa la lista de subcarpetas. El agente tendrá acceso a todas, incluido el permiso
     para cambiar y borrar archivos. Por eso, no elijas una carpeta con documentos privados.
   - Confirma con el botón **Usar esta carpeta**.

La carpeta no puede estar en una unidad de red y no se puede usar toda la carpeta de usuario,
porque ahí la app guarda sus propios ajustes.

Al cerrar la ventana, la app no se cierra. Sigue funcionando como un icono junto al reloj (a veces escondido
bajo la flecha) y la cierras con la opción **Salir** del menú del icono. Se inicia sola al
entrar en Windows; puedes desactivarlo en **Ajustes**.

<a id="antivirus"></a>

### Si el antivirus bloquea la instalación o el inicio

No desactives el antivirus. Permite en él solo BoxMyBot. Un agente te puede explicar cómo hacerlo:
envíale este texto y añade el nombre de tu antivirus:

> He instalado el programa BoxMyBot de la empresa NašeApka en la carpeta
> `%LOCALAPPDATA%\Programs\boxmybot`. Mi antivirus (añade el nombre)
> lo bloquea. Explícame paso a paso cómo permitir solo este programa.
> No quiero desactivar el antivirus.

<a id="windows-update"></a>

### Nueva versión en Windows

La app te avisa de una nueva versión en su ventana. Puedes instalarla desde ahí o volviendo a ejecutar
el comando de instalación. No desinstales antes la versión anterior. Los comandos que
el agente esté ejecutando en ese momento se interrumpen. Los ajustes, los proyectos y las carpetas personales de los proyectos
en Linux se conservan. Si la nueva versión trae un Linux nuevo, los programas que instaló
el agente desaparecen y el agente los vuelve a pedir; los complementos instalados la app
los vuelve a instalar sola al primer arranque de Linux.

<a id="windows-uninstall"></a>

### Desinstalación en Windows

1. Abre Configuración de Windows → Aplicaciones → Aplicaciones instaladas (en
   Windows 10 **Aplicaciones y características**), busca BoxMyBot y elige
   **Desinstalar**.
2. El desinstalador te ofrece la opción **Borrar también mis datos y ajustes** y te muestra
   cuánto espacio ocupan. Si no la marcas, se conservan para la próxima instalación.
3. La conexión en el agente la tienes que quitar tú, consulta
   [quitar la conexión](connecting-agents.md#disconnect). La última página del desinstalador
   también te muestra cómo.

| Qué | Sin marcar | Marcada |
|---|---|---|
| programa e inicio al entrar en la sesión | se borra | se borra |
| contraseñas guardadas y registros de actividad | se borra | se borra |
| ajustes, Linux y carpetas personales de los proyectos | se conserva | se borra |
| carpeta con tus proyectos | se conserva | se conserva |
| conexión configurada en el agente | se conserva | se conserva |

<a id="logs"></a>

### Registros de actividad

La app guarda en tu equipo registros de lo que ha hecho y de lo que ha fallado. No los envía
a ningún sitio por sí sola y borra los antiguos. Contienen horas, nombres de los programas ejecutados, direcciones
de servidores remotos y dominios. No contienen contraseñas, contenido de archivos ni la salida de los comandos.

Si necesitas ayuda, abre en la app **Ajustes → Registros**. Con el botón
**Ver contenido** ves lo que hay en los registros y con el botón **Guardar en
archivo** los guardas para el soporte o para tu IA. Al desinstalar, los registros se borran siempre.

<a id="install-linux"></a>

## Linux

La app solo se verifica y se prueba en **Ubuntu 26.04 LTS** con procesador x86-64.
Puede funcionar en otras distribuciones y versiones de Linux, pero no lo garantizamos.
Si quieres usarla en otro sistema o ayudar a verificarla, escríbenos
a podpora@naseapka.cz.

<a id="linux-requirements"></a>

### Qué necesita un equipo con Linux

| Requisito | Cómo comprobarlo |
|---|---|
| Ubuntu 26.04 LTS (en otros, solo con aviso, ver arriba) | en la terminal, el comando `cat /etc/os-release` |
| procesador x86-64 | el comando `uname -m` debe mostrar `x86_64` |
| al menos 4 procesadores lógicos | el comando `nproc` |
| al menos 8 GB de memoria | el comando `free -h`, línea **Mem**, columna **total** |

No necesitas permisos de administrador.

<a id="linux-steps"></a>

### Pasos en Linux

1. Abre una terminal (teclas Ctrl + Alt + T).
2. Pega este comando y confírmalo:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

3. En un sistema que no sea Ubuntu 26.04 LTS, el comando solo avisa de que la app
   no está verificada ahí y sigue con la instalación.
4. La app se instala en `~/.local/lib/boxmybot/`, aparece en la lista de
   aplicaciones como **BoxMyBot** y se inicia.
   El [primer inicio](#first-start) es igual que en Windows.

<a id="linux-update-and-uninstall"></a>

### Nueva versión y desinstalación en Linux

Una nueva versión se instala con el mismo comando. Para desinstalar, usa el botón
**Desinstalar BoxMyBot** en los Ajustes de la app. Borra el programa, las contraseñas guardadas,
los registros de actividad, la entrada en la lista de aplicaciones y el inicio al entrar en la sesión. Al
final, una ventanita confirma que ha terminado y te dice qué se ha conservado; si algo no se
puede borrar, te lo indica.

<a id="install-macos"></a>

## Mac

La versión para Mac se publica a partir de la primera versión con paquete `.dmg`. La instalación con el comando
en un Mac recién configurado aún no se ha probado.

<a id="macos-requirements"></a>

### Qué necesita un Mac

Procesador Apple (M1 o posterior), macOS 15 o posterior, 8 GB de memoria y 4 núcleos
de procesador. El procesador, la memoria y la versión del sistema los ves en el menú Apple, en la esquina superior
izquierda → **Acerca de este Mac**. En un Mac con procesador Intel o con un macOS más antiguo, el sistema
no inicia la app y muestra su propio mensaje.

<a id="macos-steps"></a>

### Pasos en Mac

1. Abre Terminal (Launchpad → Otros → Terminal) y pega este comando:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

2. El comando comprueba el procesador, la versión de macOS, la memoria y si hay virtualización disponible,
   instala la app en `~/Applications` sin contraseña de administrador y la inicia.
3. La app funciona como un icono en la barra superior. Al hacer clic en el icono se abre un menú;
   la opción **Abrir** abre la ventana. En el primer inicio, la app te pide
   permiso para mostrar notificaciones.
4. Si inicias la app directamente desde el `.dmg` descargado o desde cualquier lugar que no sea la carpeta
   Aplicaciones, macOS no la abre; la app muestra un mensaje que te pide instalarla
   con el comando.
5. La app instala sola una nueva versión con un botón en Ajustes, o basta con volver a
   ejecutar el comando de instalación. Los datos y las conexiones se conservan.
6. Para desinstalar, usa el botón **Desinstalar BoxMyBot** en los ajustes de la app. Si solo
   la mueves a la papelera, los datos y las credenciales guardadas se quedan en el equipo.
