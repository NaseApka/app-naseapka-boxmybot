# BoxMyBot

Versión de la app: 0.1.0

BoxMyBot deja que un agente de inteligencia artificial, por ejemplo Claude o ChatGPT/Codex,
acceda solo a una carpeta de tu computadora. Los comandos del agente se ejecutan por separado en un pequeño Linux.

La documentación describe lo que la app hace de verdad en esta versión. Lo que está previsto, pero
todavía no se puede usar, está marcado como **Aún no funciona**.

> **Estado de esta versión:** la app está en desarrollo. No se ha probado por completo
> en una computadora real con Windows ni en un Mac limpio.

<a id="contents"></a>

## Dónde encontrar cada cosa

- [Resumen de funciones](features.md)
- [Lo que la app puede y no puede hacer](capabilities.md)
- [Instalación y desinstalación](installation.md)
- [Cuenta aparte en la computadora](separate-account.md)
- [Conexión con Claude y Codex](connecting-agents.md)
- [Plantillas de proyectos](project-templates.md)
- [Copia de los ajustes y contraseñas](settings-backup.md)
- [Interfaz MCP: todas las herramientas y tareas típicas](mcp-interface.md)
- [Limitaciones y problemas conocidos](limitations.md)

<a id="problem"></a>

## Qué problema resuelve la app

Un agente, por ejemplo Claude o Codex, es útil sobre todo cuando puede
trabajar con tus archivos y ejecutar programas. Pero en una computadora normal con Windows
o con Mac, eso significa darle acceso a toda la computadora: a documentos,
fotos, contraseñas guardadas en archivos y a los ajustes del sistema. Basta una instrucción
mal entendida para causar daños lejos de aquello en lo que estabas trabajando.

BoxMyBot le da al agente solo lo que necesita para trabajar: **una carpeta** que
tú eliges y **un pequeño Linux separado** en el que ejecuta comandos. El resto de la computadora
no lo ve a través de la app.

<a id="who-it-is-for"></a>

## Para quién es

Para cualquiera que quiera trabajar con un agente en sus propios archivos sin
abrirle toda la computadora. No necesitas ser programador ni saber Linux: los comandos
los ejecuta el agente. La app no está ligada a un curso concreto ni a un tipo de trabajo.

<a id="comparison"></a>

## En qué cambia el trabajo

| | Agente directamente en la computadora | Agente con BoxMyBot |
|---|---|---|
| Archivos | según sus ajustes, incluso toda la computadora | solo las subcarpetas de la carpeta que elegiste |
| Comandos | se ejecutan directamente en Windows o en el Mac | se ejecutan en un Linux separado |
| Herramientas como Python | se instalan en la computadora | ya están en Linux |
| Internet para los comandos | sin límites | solo direcciones permitidas |
| Velocidad | completa | los comandos son notablemente más lentos |

BoxMyBot vigila solo lo que el agente hace a través de él. Lo que puede hacer por otras vías se configura directamente
en el agente.

<a id="glossary"></a>

## Glosario

- **Agente**: programa de inteligencia artificial que realiza pasos por sí mismo: Claude,
  ChatGPT/Codex y similares.
- **MCP**: forma acordada en la que un agente usa otros programas. BoxMyBot es
  uno de esos programas y le ofrece sus herramientas al agente.
- **Herramienta**: una cosa que el agente puede pedirle a la app, por ejemplo leer
  un archivo.
- **Carpeta de proyectos**: la carpeta que eliges la primera vez que abres la app.
- **Proyecto**: cada carpeta que está directamente dentro de la carpeta de proyectos.
- **Linux**: pequeño sistema que funciona dentro de la app. En él el agente ejecuta comandos.
- **Carpeta personal del proyecto**: lugar en Linux para las cosas auxiliares del proyecto. Tus archivos
  no están ahí.
- **Comando en segundo plano**: comando que sigue ejecutándose aunque el agente haga otra cosa,
  por ejemplo un servidor web.
- **Git**: programa que guarda versiones de los archivos para que puedas volver atrás.
