![BoxMyBot](../media/banner.png)

[🇬🇧 English](../../README.md) · [🇨🇿 Čeština](../cs/README.md) · [🇩🇪 Deutsch](../de/README.md) · [🇫🇷 Français](../fr/README.md) · 🇪🇸 **Español** · [🇵🇱 Polski](../pl/README.md) · [🇮🇹 Italiano](../it/README.md) · [🇵🇹 Português](../pt/README.md)

Instalación: [Windows](#install-windows) · [Mac](#install-macos) · [Linux](#install-linux) | [Web](https://boxmybot.com/es/)

**Un entorno unificado para personas que quieren trabajar con IA, pero no son programadores
ni administradores. Los chatbots ejecutan en él operaciones potencialmente peligrosas
separadas de tu ordenador y de tus datos, y solo llegan adonde tú les dejas.**

✅ Funciona con OpenAI (ChatGPT/Codex) y Anthropic (Claude), en sus versiones de escritorio<br>
✅ Funciona en Windows, Mac y Linux<br>
✅ Funciona incluso con un usuario normal, sin derechos de administrador<br>
✅ Intenta aplicar las buenas prácticas del desarrollo de software:<br>
&emsp;&ensp;• un entorno separado para cada proyecto<br>
&emsp;&ensp;• versiones en git<br>
&emsp;&ensp;• copias de seguridad en GitHub<br>
&emsp;&ensp;• contraseñas en el llavero del sistema<br>
✅ Tiene documentadas sus propiedades y sus limitaciones<br>
✅ No cambia sus principios con el tiempo y, si lo hace, te lo comunica con claridad<br>
✅ Tiene el código fuente abierto, así que puedes comprobar tú mismo cómo funciona

**¿Para qué sirve?**

BoxMyBot nació cuando quise impartir formación sobre desarrollo de páginas web y
necesitaba para ello 15 versiones distintas de las instrucciones, según el sistema
operativo y el proveedor de IA. Ahora basta con instalar un chatbot de escritorio y
arrancar BoxMyBot. Desde ese momento, toda la formación transcurre igual para todos
y no tengo que ir de ordenador en ordenador averiguando por qué a uno le funciona
algo y a otro no.

A los participantes el entorno les seguirá funcionando cuando termine la formación. Y cuando el
ordenador viejo deje de funcionar o necesiten pasarse a uno nuevo, podrán restaurar en él
sus proyectos y ajustes con bastante facilidad desde la copia de seguridad en GitHub.

**¿Para qué no sirve?**

❌ No es para usuarios avanzados, que tienen mejores opciones de sandboxing<br>
❌ No es para un sandbox con más rendimiento; para eso es mejor otra forma de virtualización<br>
❌ No vigila lo que hace el chatbot fuera de BoxMyBot<br>
❌ No protege contra ataques muy sofisticados<br>
❌ No protege los archivos de un proyecto; el chatbot puede sobrescribirlos y borrarlos<br>
❌ No te protege de las consecuencias de tus propias decisiones

**¿Qué hay previsto?**

🔜 Trabajo con vídeo (edición, subtítulos)<br>
🔜 Trabajo con fotos y gráficos<br>
🔜 Trabajo con documentos de Office (textos, hojas de cálculo, presentaciones)<br>
🔜 Conexión con el buzón de correo electrónico<br>
🔜 Conexión con herramientas de marketing (email marketing, redes sociales, visitas a la web)<br>
🔜 Tareas periódicas que se ejecutan solas<br>
🔜 Compatibilidad con más chatbots (por ejemplo, Google Gemini)<br>
🔜 Trabajo remoto: un chatbot web conectado a BoxMyBot en tu ordenador

---

- [Descripción](#description)
- [Arquitectura](#architecture)
    - [Windows](#architecture-windows)
    - [Mac](#architecture-macos)
    - [Linux](#architecture-linux)
- [Instalación](#install)
    - [Windows](#install-windows)
    - [Mac](#install-macos)
    - [Linux](#install-linux)
    - [Verificación del origen del paquete](#verify-package)
    - [Si el antivirus bloquea la aplicación](#antivirus)
    - [Desinstalación](#uninstall)
- [Desarrollo](#development)
    - [Build](#build)
    - [Ejecución y comprobaciones](#run-and-check)
- [Licencia](#license)

<a id="description"></a>

## Descripción

BoxMyBot permite usar la IA de forma segura para programar, procesar datos y
tareas parecidas. El chatbot, al que a partir de ahora llamamos agente, recibe solo las carpetas
que elijas y solo las direcciones de internet que le permitas. Para cualquier otra
tiene que pedir permiso. Ejecuta los comandos en un entorno aislado.

<a id="your-part"></a>

### Lo que se espera de ti

Para que BoxMyBot te ayude y tus datos estén a salvo, necesita esto de ti:

- **Pon en el proyecto copias, no los únicos originales, y guarda versiones
  de forma periódica (git).** La aplicación te ayuda a guardar versiones. Una
  versión guardada siempre se puede recuperar. Lo que crees después de la
  última versión guardada puedes perderlo si el agente lo sobrescribe o lo
  borra. Pero esto afecta solo a la carpeta a la que le diste acceso; el resto
  del ordenador no se toca.
- **Piensa bien adónde dejas entrar al agente.** La aplicación le da acceso solo a lo que
  elijas, así que elige con criterio. Si no estás seguro, pide
  consejo.
- **Ten en cuenta que BoxMyBot solo vigila lo que el agente hace a través de
  él.** Lo que puede hacer por otras vías se ajusta directamente en el agente.

<a id="responsibility"></a>

### Quién es responsable de qué

Si usas BoxMyBot según las instrucciones, la aplicación está diseñada para que el agente no
sobrepase por sí solo los límites que ella vigila. De las consecuencias de tus propias decisiones
eres responsable tú: por ejemplo, cuando permites al agente más direcciones de internet, lo dejas
trabajar fuera de la aplicación, le añades otras extensiones, trabajas con código ajeno o
ejecutas o abres algo que el agente haya creado.

BoxMyBot es un proyecto abierto que ponemos a disposición gratuitamente. Hacemos lo que podemos
para que funcione de forma fiable y segura, pero lo ofrecemos sin garantía. Los detalles
están en la [licencia](#license).

<a id="architecture"></a>

## Arquitectura

<a id="security-layers"></a>

### La seguridad es como un ogro… perdón, como una cebolla

<img src="../media/security-layers.png" alt="Ogro con el texto «Layers!»" width="224">

Una buena práctica consiste en montar la defensa contra los ataques en capas: cuando una falla,
la siguiente puede detener el ataque. Por eso BoxMyBot sigue estos principios:

- **Mantener las cosas separadas.** Los comandos del agente no se ejecutan directamente en tu
  ordenador, sino aparte, en una máquina virtual con Linux. Cada proyecto tiene en ella
  su propio usuario.
- **Lo que no está permitido, está prohibido.** El agente solo accede a los proyectos que le
  permitas, y los comandos solo a las direcciones de internet permitidas. Sin preguntar solo
  están disponibles los paquetes de Python y de Debian.
- **Dar solo los permisos imprescindibles.** La aplicación no necesita derechos de administrador.
  Puedes retirarle al agente el acceso a un proyecto en cualquier momento, y si pasan 7 días sin usarlo, caduca solo.
- **Mantener las contraseñas aparte.** Están en el llavero del sistema; en el Mac, en un archivo
  cifrado con una clave del Llavero. En el disco nunca están en forma legible.
- **Saber qué ha pasado.** La aplicación registra lo que hizo el agente y lo que le prohibió.
  Los registros se quedan en tu ordenador y no contienen contraseñas ni el contenido de los archivos.

<a id="architecture-windows"></a>

### Windows

![Capas de aislamiento en Windows: un equipo con mi cuenta, que contiene la aplicación de escritorio ChatGPT / Claude y mis datos. ChatGPT / Claude está conectado a BoxMyBot mediante MCP. Dentro de BoxMyBot, una máquina virtual (QEMU) con Linux (Debian) se ejecuta en el aislamiento de Windows (AppContainer). Linux ofrece Python, un shell, Git, ImageMagick, curl, jq y herramientas estándar de Linux; el usuario del proyecto tiene allí una carpeta del proyecto y ejecuta comandos que trabajan con ella. La carpeta del proyecto llega a los datos del proyecto dentro de mis datos a través del cortafuegos de BoxMyBot, y los comandos llegan a internet a través del cortafuegos. A petición, Linux ofrece un complemento de navegador (Chromium). Junto a la máquina virtual, BoxMyBot ofrece Git (GitHub) y copia a servidores (SFTP, FTPS).](../media/isolation-layers-windows.es.svg)

<a id="architecture-macos"></a>

### Mac

![Capas de aislamiento en Mac: un equipo con mi cuenta, que contiene la aplicación de escritorio ChatGPT / Claude y mis datos. ChatGPT / Claude está conectado a BoxMyBot mediante MCP. Dentro de BoxMyBot se ejecuta una máquina virtual (Virtualization.framework) con Linux (Debian). Linux ofrece Python, un shell, Git, ImageMagick, curl, jq y herramientas estándar de Linux; el usuario del proyecto tiene allí una carpeta del proyecto y ejecuta comandos que trabajan con ella. La carpeta del proyecto llega a los datos del proyecto dentro de mis datos a través del cortafuegos de BoxMyBot, y los comandos llegan a internet a través del cortafuegos. A petición, Linux ofrece un complemento de navegador (Chromium). Junto a la máquina virtual, BoxMyBot ofrece Git (GitHub) y copia a servidores (SFTP, FTPS).](../media/isolation-layers-macos.es.svg)

<a id="architecture-linux"></a>

### Linux

![Capas de aislamiento en Linux: un equipo con mi cuenta, que contiene la aplicación de escritorio ChatGPT / Claude y mis datos. ChatGPT / Claude está conectado a BoxMyBot mediante MCP. Dentro de BoxMyBot, una máquina virtual (QEMU, KVM) con Linux (Debian) se ejecuta en el aislamiento de Linux (Landlock, seccomp). Linux ofrece Python, un shell, Git, ImageMagick, curl, jq y herramientas estándar de Linux; el usuario del proyecto tiene allí una carpeta del proyecto y ejecuta comandos que trabajan con ella. La carpeta del proyecto llega a los datos del proyecto dentro de mis datos a través del cortafuegos de BoxMyBot, y los comandos llegan a internet a través del cortafuegos. A petición, Linux ofrece un complemento de navegador (Chromium). Junto a la máquina virtual, BoxMyBot ofrece Git (GitHub) y copia a servidores (SFTP, FTPS).](../media/isolation-layers-linux.es.svg)

<a id="install"></a>

## Instalación

No tienes que averiguar tú si tu ordenador cumple los requisitos. El comando de
instalación lo comprueba antes de descargar la aplicación. Si algo no los cumple,
indica qué es y pregunta si quieres continuar. En un sistema o procesador no
compatible no se puede continuar.

Si la instalación falla, muestra el paso y el código del error, por ejemplo
«paso download-package, código download-failed». Cópialos y envíanoslos a podpora@naseapka.cz.

<a id="install-windows"></a>

### Instalación en Windows

Abre PowerShell y ejecuta:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

Requisitos: Windows 10 (compilación 17763 o posterior) u 11 en x86-64,
Windows 11 en ARM; 8 GB de memoria y 4 procesadores lógicos.

La instalación no necesita derechos de administrador y la aplicación aparecerá en el menú Inicio.

Ni el instalador ni el programa están firmados digitalmente, por eso Windows puede mostrar la ventana azul «Windows protegió su PC». En ese caso, haz clic en **Más información** y luego en **Ejecutar de todas formas**. Si Smart App Control bloquea la aplicación, no permite hacer una excepción para un solo programa. No lo desactives y escríbenos a podpora@naseapka.cz.

**Windows 10** solo se admite con las actualizaciones de seguridad
extendidas (ESU) activadas y como máximo hasta el 12 de octubre de 2027. Cómo activar ESU lo explica
[Microsoft](https://learn.microsoft.com/windows/whats-new/extended-security-updates).

<a id="install-macos"></a>

### Instalación en Mac

Abre Terminal y ejecuta:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Requisitos: un Mac con procesador Apple, macOS 15 o posterior; 8 GB de memoria
y 4 procesadores lógicos. La aplicación se instala en `~/Applications` sin la contraseña
de administrador.

Si macOS bloquea la aplicación, abre **Ajustes del Sistema → Privacidad y seguridad**, busca abajo el mensaje sobre esta aplicación y haz clic en **Abrir de todos modos**. Es posible que el Mac te pida la contraseña de administrador. Si eso no ayuda, escríbenos a podpora@naseapka.cz.

<a id="install-linux"></a>

### Instalación en Linux

Abre un terminal y ejecuta:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Requisitos: Linux en x86-64; 8 GB de memoria y 4 procesadores lógicos. Lo verificamos
en Ubuntu 26.04 LTS. En otras distribuciones y versiones puede funcionar también, pero
no lo garantizamos. Si quieres usarlo en otro sistema
o quieres ayudarnos a verificarlo, avísanos. La aplicación se instala en `~/.local/lib/boxmybot/` sin
derechos de administrador y aparece en la lista de aplicaciones.

<a id="verify-package"></a>

### Verificación del origen del paquete

GitHub publica para cada paquete una confirmación de que se generó a partir del código
fuente público de la aplicación. Puedes verificar un paquete descargado con la herramienta [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify <archivo> --repo NaseApka/app-naseapka-boxmybot
```

<a id="antivirus"></a>

### Si el antivirus bloquea la aplicación

No desactives el antivirus. Permite en él solo la carpeta de BoxMyBot, y solo después de comprobar que
el archivo es realmente nuestro. Una IA te puede guiar en el proceso si le envías este texto. Los datos
entre paréntesis complétalos tú:

> He instalado el programa BoxMyBot de la empresa NašeApka, versión (completa), en la
> carpeta (completa). Mi antivirus (completa el nombre) bloquea el archivo (completa).
> Las huellas SHA-256 de todos los archivos están en la descripción de la versión en
> https://github.com/NaseApka/app-naseapka-boxmybot/releases. Escríbeme paso
> a paso cómo comprobar primero que el archivo de mi disco tiene la misma huella que en
> la versión correspondiente a la mía. Solo si coinciden, aconséjame cómo permitir en el antivirus solo la
> carpeta de BoxMyBot y cómo notificar al fabricante del antivirus una falsa alarma. No
> quiero desactivar el antivirus.

La carpeta es `%LOCALAPPDATA%\Programs\boxmybot` en Windows, `~/Applications/boxmybot.app`
en Mac y `~/.local/lib/boxmybot/` en Linux.

<a id="uninstall"></a>

### Desinstalación

- **Windows:** Configuración → Aplicaciones → Aplicaciones instaladas (en Windows 10
  **Aplicaciones y características**), busca BoxMyBot y elige **Desinstalar**.
- **Mac y Linux:** en los Ajustes de la aplicación, haz clic en **Desinstalar BoxMyBot**. En el Mac no basta con mover la aplicación a la papelera: en el ordenador
  se quedarían los datos y las credenciales de acceso.

Las credenciales de acceso y los secretos guardados se borran siempre. Los ajustes y los datos de la aplicación se
borran solo si lo marcas al desinstalar. Las carpetas con tus proyectos se conservan
siempre.

La conexión con el agente tendrás que quitarla tú mismo:

- **Anthropic (Claude):** en los ajustes de la aplicación abre las extensiones y elimina BoxMyBot.
- **OpenAI (ChatGPT/Codex):** en el archivo `config.toml` (en Windows
  `%USERPROFILE%\.codex\`, en Mac y Linux `~/.codex/`) borra la sección `mcp_servers` que pertenece a BoxMyBot.

<a id="development"></a>

## Desarrollo

Toda la aplicación está escrita con ayuda de la IA. Las personas determinan qué debe saber hacer y revisan el resultado.

<a id="build"></a>

### Build

```sh
make dev          # dist/boxmybot-<versión>-x86_64-linux/, build rápido
make windows-dev  # dist/boxmybot-<versión>-x86_64-windows/, build rápido

# Para una versión, en GitHub en release.yml (no en local):
make linux     # dist/boxmybot-<versión>-x86_64-linux.tar.xz
make windows   # dist/boxmybot-<versión>-x86_64-windows.zip
               # y el instalador …-windows-setup.exe
```

Los binarios ya compilados están en `dist/`, en la raíz del repositorio (ignorado por git). La versión es
`version` de `Cargo.toml`.

<a id="run-and-check"></a>

### Ejecución y comprobaciones

```sh
cargo run
make check                    # textos, formato, clippy, pruebas
python3 scripts/check_docs.py
python3 scripts/check_reqvis.py
```

<a id="license"></a>

## Licencia

La aplicación es software libre bajo la licencia GNU GPL versión 3 o posterior (GPL-3.0-or-later); el texto completo está en `LICENSE`.
