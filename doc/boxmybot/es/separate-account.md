# Cuenta aparte en la computadora

BoxMyBot deja que el agente acceda solo a la carpeta de proyectos y ejecuta sus comandos
en un Linux separado. Si quieres separar tus datos del agente lo mejor posible, puedes
usar BoxMyBot en una **cuenta aparte en la computadora**. Así el agente no verá nada
de tu cuenta habitual, aunque la app tuviera algún fallo.

En la cuenta habitual el trabajo es más cómodo; en una aparte, más seguro. La opción aparece en la
pantalla de bienvenida la primera vez que abres la app: el botón **Quiero una cuenta aparte** muestra
un texto que copias en Claude o en otro asistente de IA. Este te guía para
crear la cuenta e instalar BoxMyBot en ella. Al final quitas BoxMyBot de la cuenta original
con el botón **Quitar BoxMyBot de esta cuenta**.

<a id="rules"></a>

## Reglas para la cuenta aparte

- **Cuenta sin permisos de administrador.** Crea una cuenta normal (estándar), no de administrador.
  BoxMyBot no necesita permisos de administrador.
- **No inicies sesión en tus cuentas desde ella.** No conectes OneDrive, iCloud,
  Google Drive ni otros almacenamientos en la nube, y no inicies sesión en el navegador
  en tu correo, tu banco o tus redes sociales. A lo que no está en la cuenta, el
  agente no puede llegar.
- **No escribas la contraseña de administrador sin un motivo claro.** Si en la cuenta
  aparte aparece una solicitud de contraseña de administrador y no sabes exactamente por qué, cancélala.
  Ni la instalación ni el trabajo normal con BoxMyBot la necesitan.
- **En la cuenta solo debe estar aquello en lo que trabaja el agente.** Copia en ella los archivos
  del proyecto; deja los originales en tu cuenta habitual.

<a id="setup-again"></a>

## Qué hay que volver a configurar en la cuenta nueva

Cada cuenta tiene sus propios ajustes. Por eso, en la cuenta aparte vuelves a:

- instalar y conectar la aplicación del agente, es decir, Claude o
  ChatGPT/Codex, e iniciar sesión en ella ([Conexión con Claude y
  Codex](connecting-agents.md));
- conectar GitHub, si quieres hacer copia de los proyectos.

<a id="windows"></a>

## Windows

**Crear la cuenta:** Configuración → Cuentas → Otros usuarios → Agregar cuenta. Puedes
crear una cuenta sin cuenta Microsoft (opción «No tengo la información de inicio de sesión de esta persona»
y luego «Agregar un usuario sin cuenta Microsoft»). Deja el tipo de cuenta en **Usuario
estándar**.

**Cambiar de cuenta:** menú Inicio → icono de la cuenta → nombre de la otra cuenta.
Los programas de la cuenta original siguen funcionando. Para volver, haz lo mismo.

<a id="macos"></a>

## Mac

**Crear la cuenta:** Ajustes del Sistema → Usuarios y grupos → Añadir usuario.
Deja el tipo de cuenta en **Estándar**. No inicies sesión en iCloud en la cuenta nueva.

**Cambiar de cuenta:** en Ajustes del Sistema → Centro de control activa
**Cambio rápido de usuario**; después eliges la cuenta en la barra de menús.

<a id="linux"></a>

## Linux (Ubuntu)

**Crear la cuenta:** Configuración → Sistema → Usuarios → Añadir usuario. Deja el tipo
de cuenta en **Estándar**, no Administrador.

**Cambiar de cuenta:** menú de la esquina superior derecha → botón de apagado → Cambiar de
usuario.

<a id="what-it-does-not-protect"></a>

## Lo que la separación no protege

Una cuenta aparte separa los archivos y los ajustes de cada cuenta. No protege:

- **las carpetas compartidas** accesibles para todas las cuentas, por ejemplo Público o Compartido;
- **los discos externos y memorias USB**, que normalmente son accesibles desde cualquier cuenta;
- **los servicios que funcionan en la computadora**, como una impresora compartida, una base de datos u otro
  programa que escuche en la red local;
- **los archivos que tú mismo copies a la cuenta.**
