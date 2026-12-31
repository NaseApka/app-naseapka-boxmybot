# Conexión con Claude y Codex

La guía está en la propia app: en la ventana principal pulsa **Conectar agente**. La
primera vez que abres la app se abre sola, justo después de elegir la carpeta de proyectos.

BoxMyBot vigila solo lo que el agente hace a través de él. Lo que puede hacer por otras vías se configura
directamente en el agente.

<a id="project-access"></a>

## Permiso para un proyecto

Al empezar el chat, el agente pide el proyecto con el que quieres trabajar o
crear uno nuevo. En la ventana de BoxMyBot aparece la solicitud con su motivo
y tú la permites o la rechazas. Encontrarás los permisos en la ventana, en la sección
**Proyectos permitidos**, y puedes quitarlos cuando quieras.

El agente también puede pedirte permiso para usar las propias herramientas de BoxMyBot; permítelas.

<a id="claude"></a>

## Claude

Vale para la aplicación Claude Desktop, tanto para el chat como para la pestaña Code. Esta guía no cubre
Claude Code en la terminal.

1. Pulsa **Conectar agente**, elige Claude y continúa.
2. Pulsa **Guardar extensión**. La app guarda `boxmybot.mcpb` en Descargas
   y te lo muestra. No abras el archivo; instálalo en Claude:
   abajo a la izquierda haz clic en tu nombre, luego **Settings**, **Desktop app**,
   **Extensions**, **Advanced settings**, **Install extension**, elige el archivo,
   haz clic en **Preview**, **Install** y vuelve a confirmar con **Install**.
3. Cierra Claude por completo y vuelve a iniciarlo.

Una extensión preparada en un sistema no funciona en otro.

<a id="codex"></a>

## ChatGPT/Codex

1. Pulsa **Conectar agente**, elige ChatGPT/Codex y continúa.
2. Pulse **Copiar** y después **Abrir archivo**. Pegue el bloque copiado al
   final del archivo y guarde; si falta el archivo, el Bloc de notas ofrece
   crearlo, elija **Sí**. El bloque contiene solo la conexión con BoxMyBot; sus
   demás opciones se quedan. La aplicación no escribe en el archivo por sí misma.
3. Cierra Codex por completo y vuelve a iniciarlo.

El archivo de ajustes es `%USERPROFILE%\.codex\config.toml`; en Mac y Linux,
`~/.codex/config.toml`.

La aplicación solo lee el archivo. Si la conexión ya está bien, la ventana dice
**Ya está configurado**. Si difiere, la ventana muestra solo la tabla
`[mcp_servers.boxmybot]` con las diferencias marcadas y un bloque corregido para
sustituirla. Si el archivo no es válido, la ventana muestra la línea del error.

<a id="tool-approval"></a>

## Permitir herramientas

El agente puede preguntarte si puede usar una herramienta de BoxMyBot. Es normal;
permite las herramientas de BoxMyBot.

<a id="project-instructions"></a>

## Texto para las instrucciones del proyecto (opcional)

En el detalle del proyecto, en la ventana de BoxMyBot, hay un texto corto «En este proyecto trabaja a través de
BoxMyBot, proyecto …» con el botón **Copiar**. Si lo pegas en las instrucciones
del proyecto en Claude o ChatGPT, en un chat nuevo le indicará al agente que pida el proyecto
por sí mismo y trabaje a través de la app. El texto solo aconseja, no obliga a nada y no sustituye
el permiso del proyecto. La app funciona también sin él.

<a id="check-connection"></a>

## Comprobar la conexión

La ventana de la guía muestra sola **Conectado** en cuanto el agente responde. También
puedes probarlo así:

1. BoxMyBot debe estar en marcha; su icono está junto al reloj.
2. Pídele al agente: «Muéstrame los proyectos de BoxMyBot».
3. Responde con la lista de tus proyectos. En la ventana de la app, en la sección **Agentes**, aparece
   su nombre y la hora de la última conexión.

El primer comando tarda más porque la app todavía está iniciando Linux, normalmente de 10 a 25
segundos. La primera vez tras la instalación puede tardar más de medio minuto, porque el antivirus
revisa los archivos nuevos; el agente recibe entonces un mensaje de que Linux todavía se está
iniciando y repite el comando. No es un error.

<a id="troubleshooting"></a>

## Si el agente no se conecta

| Lo que ves | Qué hacer |
|---|---|
| El agente dice «BoxMyBot no está en marcha» | inicia BoxMyBot desde el menú Inicio y vuelve a intentarlo |
| El agente no sabe nada de BoxMyBot | cierra el agente por completo, también desde el icono junto al reloj, y vuelve a iniciarlo; después revisa la conexión en sus ajustes |
| «Se interrumpió la conexión con BoxMyBot» | el último paso puede haberse realizado; deja que el agente compruebe primero el resultado |
| «El conector … no sirve para esta versión de la app …» | vuelve a preparar la conexión para la nueva versión de la app |
| «La nueva versión de la app no continúa la sesión anterior» | reinicia el agente |
| El agente no ve ningún proyecto | en la ventana de la app revisa la carpeta de proyectos; un proyecto es una subcarpeta directa de ella |

<a id="disconnect"></a>

## Quitar la conexión

- **Claude:** en los ajustes de la aplicación abre las extensiones y quita BoxMyBot.
- **Codex:** en el archivo `config.toml` borra la parte `mcp_servers` que corresponde
  a BoxMyBot.
