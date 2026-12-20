# Copia de los ajustes y contraseñas

La copia de los ajustes guarda los ajustes de la app, la lista de proyectos y sus permisos en un
**repositorio privado en tu GitHub**. Las contraseñas y los secretos solo se
guardan ahí cifrados con el código de recuperación. Así, en un equipo nuevo puedes restaurar la app
con todo lo que configuraste en ella.

Es algo distinto de la copia de los proyectos: los archivos de cada proyecto se copian en
su propio repositorio (ventana **Copia en GitHub**).

<a id="what"></a>

## Qué se copia y qué no

| Se copia | No se copia |
|---|---|
| ajustes de la app y carpeta para los proyectos | archivos de los proyectos (tienen su propia copia) |
| proyectos: nombre de la carpeta y vínculo con su copia | acceso a GitHub (después de restaurar lo vuelves a conectar) |
| direcciones y conjuntos de direcciones de internet permitidos | conexión de agentes, Claude ni Codex |
| servidores remotos, sin contraseñas | nada del Linux de los proyectos |
| plantillas de proyecto añadidas y aceptaciones de sus licencias | |
| nombres de los secretos de los proyectos | |
| **solo con código de recuperación:** contraseñas y claves de servidores remotos y valores de los secretos de los proyectos, cifrados | |

La app crea y gestiona el repositorio por sí sola; el agente no tiene acceso a él. No aparece
entre los repositorios que puedes descargar como proyecto. Después de cada cambio, la copia se
actualiza en menos de 30 segundos. Si no se consigue (por ejemplo, sin internet), Ajustes
lo muestra con la hora del último éxito y la app lo vuelve a intentar sola.

<a id="turn-on"></a>

## Activación

1. Conecta GitHub en la ventana **Copia en GitHub**.
2. La app te ofrece una vez la copia de los ajustes. Marca **Acepto la copia de los
   ajustes** y elige **Activar copia**. Puedes dejar la oferta para más tarde con el botón
   **Ahora no** y activar la copia después en **Ajustes → Copia de los ajustes**.

Así se copia todo excepto las contraseñas y los secretos. Para ellos necesitas el código de recuperación.

<a id="code"></a>

## Código de recuperación

> **Atención:** quien consiga el código de recuperación **y** acceso a tu GitHub, puede leer
> las contraseñas copiadas. Por eso, activa la verificación en dos pasos en GitHub y en tu
> correo electrónico.

1. En **Ajustes → Copia de contraseñas** elige **Crear código de recuperación**. El código tiene
   25 caracteres en cinco grupos, por ejemplo `7K3QD-…`.
2. Guárdalo de una de estas formas o de las dos:
   - **Imprimir página**: la app guarda en Descargas una página con el código
     y un código QR y la abre en el navegador para imprimirla;
   - **Abrir en el correo**: prepara un correo con el código que te envías a ti mismo
     (o **Copiar texto del mensaje**, **Guardar la página con el código como archivo**).
     La app no envía nada por sí sola.
3. Vuelve a escribir el código en la ventana (cópialo del papel o pégalo del correo)
   y elige **Confirmar**. Solo entonces empiezan a copiarse las contraseñas.

El código se crea solo en tu equipo. NašeApka no lo conoce y no te lo puede volver a enviar.
Guárdalo en otro sitio que no sea el equipo del que haces la copia, por ejemplo impreso
en casa. La app no tiene contraseña maestra; el código es la única llave de las contraseñas copiadas.

Cuando copies el código a mano, no importan las mayúsculas, los espacios ni los guiones.
Si te equivocas en un carácter o cambias el orden de dos caracteres seguidos, la app lo detecta y te dice en
qué grupo está.

<a id="lost-or-leaked"></a>

## Código perdido o filtrado

En **Ajustes → Copia de contraseñas**:

- **Reemplazar código perdido**: se crea un código nuevo que guardas y confirmas
  igual que el primero. Las copias siguientes se cifran ya solo con el código nuevo.
- **El código se ha filtrado**: además, la ventana muestra todas las contraseñas y secretos que estaban
  en cualquier copia anterior. Cámbialos: las copias antiguas se quedan en el historial del
  repositorio y el código antiguo las abre.

Las copias de otros equipos (ver más abajo) siguen cifradas con el código antiguo hasta que
vuelvas a hacer copia desde ellos; la ventana te las muestra. Después del cambio de código, el otro equipo
deja de copiar las contraseñas y te pide el código nuevo.

<a id="restore"></a>

## Restaurar en un equipo nuevo

1. Instala BoxMyBot y conecta GitHub en la ventana **Copia en GitHub**.
2. La app te ofrece **Restaurar desde la copia**. Si hay varias copias, elige de cuál.
3. Escribe el código de recuperación: cópialo a mano, pégalo o elige **Cargar imagen
   con QR** y selecciona una foto de la página impresa. Sin código, elige **Continuar sin
   código**.
4. La app te propone la carpeta para los proyectos que usaba la copia
   (**Usar esta carpeta**), o puedes elegir otra.

Qué pasa:

- Se aplican los ajustes de la app.
- Se descargan los proyectos con copia en GitHub. Una carpeta existente no se sobrescribe.
  Los proyectos sin copia solo se restauran si su carpeta está en el equipo;
  los demás te los muestra la ventana.
- Las direcciones permitidas y los servidores remotos **no se aplican hasta que los confirmes**
  en el detalle del proyecto (todos a la vez o los que elijas).
- Con el código se restauran las contraseñas y los secretos. **Sin código** (o con un código incorrecto),
  la ventana te muestra las contraseñas y los secretos, que vuelves a escribir a mano en el detalle del
  proyecto.
- También se restauran las plantillas de proyecto y las aceptaciones de sus licencias.

Después, el equipo restaurado hace copia en la misma copia desde la que se restauró.

<a id="more"></a>

## Varias copias y equipos

Por defecto hay una sola copia, **Copia principal**, en la que hacen copia todos tus
equipos. Vale siempre el estado del equipo que hizo la última copia; los estados anteriores
se quedan en el historial del repositorio.

Si quieres tener cada equipo por separado, en **Ajustes → Copia de los ajustes** elige
**Crear otra copia**, escribe un nombre (como máximo 60 caracteres, distinto de los demás)
y elige **Crear**. A partir de entonces, este equipo hace copia en ella. En la lista **Copiar
en** puedes cambiar el equipo a otra copia.

Si activas la copia en otro equipo y ya existe una copia, la app:

- si hay una sola copia, la usa; si hay varias, te pregunta cuál;
- te avisa de que otro equipo ya hizo copia en ella y de que las copias se
  sobrescribirán; solo la activa cuando lo confirmas;
- para la copia de contraseñas pide el código de recuperación **actual**; no crea uno nuevo.

<a id="turn-off"></a>

## Desactivar y borrar el repositorio

En **Ajustes → Copia de los ajustes** elige **Desactivar copia**. La app deja de
hacer copia y olvida la llave de las contraseñas. El repositorio en GitHub se conserva con su historial,
en el que las contraseñas siguen cifradas.

El repositorio lo borras en GitHub: abre el repositorio `boxmybot-settings` (o
con un número), **Settings**, abajo **Danger zone → Delete this repository**.

Si desconectas GitHub, la copia se pausa.
