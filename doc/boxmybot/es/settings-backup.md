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
| ajustes de la app (apariencia, idioma, memoria para Linux, comprobación de nuevas versiones) | archivos de los proyectos (tienen su propia copia) |
| proyectos: nombre de la carpeta y vínculo con su copia | acceso a GitHub (después de restaurar lo vuelves a conectar) |
| direcciones y conjuntos de direcciones de internet permitidos | conexión de agentes, Claude ni Codex |
| servidores remotos, sin contraseñas | nada del Linux de los proyectos |
| plantillas de proyecto añadidas (última versión), en los proyectos su plantilla y la versión aplicada | |
| nombres de los secretos de los proyectos | |
| de cada equipo: su nombre, su carpeta para los proyectos y qué proyectos tiene | |
| **solo con código de recuperación:** contraseñas y claves de servidores remotos, valores de los secretos de los proyectos, enlaces de plantillas y perfiles del navegador, cifrados | |

La app crea y gestiona el repositorio ella misma; el agente no tiene acceso a él. No aparece
entre los repositorios que se pueden descargar como proyecto. Después de cada cambio la copia
se actualiza en 30 segundos. Ajustes muestra «Copia guardada» con la hora, «Pendiente de
enviar» o un error. Si el envío falla (por ejemplo, sin internet), la app lo vuelve a intentar
sola al cabo de 1, 5 y luego cada 30 minutos, y con cada cambio nuevo.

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
  en cualquier copia anterior y todos los perfiles del navegador que estuvieron en ella. Cambia las
  contraseñas y cierra la sesión de los servicios en los perfiles: las copias antiguas se quedan en el
  historial del repositorio y el código antiguo las abre.

La app vuelve a cifrar enseguida las contraseñas y los perfiles de la copia con el código nuevo. Tus otros
equipos dejan entonces de copiar contraseñas y perfiles y te piden el código nuevo en Ajustes; el resto de
la configuración la siguen sincronizando.

<a id="restore"></a>

## Restaurar en un equipo nuevo

1. Instala BoxMyBot, elige la carpeta para los proyectos y conecta GitHub en la ventana **Copia en GitHub**.
2. La app te ofrece **Restaurar desde la copia** con la lista de proyectos de la copia. Marca los que
   quieres descargar en este equipo; al principio están todos marcados.
3. Escribe el código de recuperación: cópialo a mano, pégalo o elige **Cargar imagen
   con QR** y selecciona una foto de la página impresa. Sin código, elige **Continuar sin
   código**.

Qué pasa:

- Se aplican los ajustes compartidos de la app y las plantillas de proyecto. La carpeta para los
  proyectos sigue siendo la que elegiste; los ajustes de otros equipos no se toman.
- Se descargan los proyectos marcados con copia en GitHub. Una carpeta existente no se sobrescribe.
  Los proyectos sin copia solo se conectan a una carpeta con el mismo nombre que ya esté en el equipo;
  los demás te los muestra la ventana.
- Los proyectos no marcados se quedan en la copia. Descárgalos más tarde con **Descargar proyecto de la
  copia** en la lista de proyectos.
- Las direcciones permitidas y los servidores remotos de los proyectos restaurados **no se aplican hasta
  que los confirmes** en el detalle del proyecto (todos a la vez o los que elijas).
- Con el código se restauran las contraseñas, los secretos y los perfiles del navegador (sin conectar a
  ningún proyecto; los servicios pueden pedirte que vuelvas a iniciar sesión). **Sin código** (o con un
  código incorrecto), la ventana te muestra las contraseñas y los secretos, que vuelves a escribir a mano
  en el detalle del proyecto, y los perfiles no se restauran.

Después, el equipo restaurado se suma a la copia como un equipo más (ver más abajo).

<a id="more"></a>

## Varios equipos

La copia tiene tres partes:

- **ajustes del equipo**: su nombre, su carpeta para los proyectos, qué proyectos tiene descargados y a qué
  proyectos están conectados los perfiles del navegador. Solo los escribe ese equipo; los demás muestran
  de ellos solo el nombre y la hora;
- **ajustes compartidos de la app**: ajustes de la app, plantillas y perfiles del navegador;
- **ajustes compartidos de los proyectos**: direcciones y conjuntos permitidos, servidores remotos, nombres
  y valores de los secretos, el vínculo con la copia del proyecto y la plantilla del proyecto con la versión aplicada. Así, un proyecto descargado en otro equipo recibe ofertas de las siguientes versiones de la plantilla. Un paso a una nueva versión en curso pertenece solo al equipo donde empezó.

Los ajustes compartidos son iguales en todos tus equipos. La app los lee al iniciarse, luego cada minuto y
antes de cada escritura, y los combina elemento por elemento: si añades una dirección en un equipo y una
plantilla en otro, se quedan las dos. Cuando el mismo elemento cambia en dos equipos, gana el cambio más
reciente y el otro equipo muestra un aviso, por ejemplo: «El elemento Apariencia se cambió en el ordenador
Notebook. Su valor (oscuro) se ha sobrescrito.» En contraseñas y secretos el valor no se muestra. Un
elemento eliminado no vuelve con el estado antiguo de otro equipo.

Una plantilla de un enlace se restaura sin código de recuperación solo con su zip; la ventana pide entonces volver a pegar el enlace.

Las direcciones permitidas y los servidores que llegan de otro equipo se aplican enseguida. La
sincronización nunca descarga ni elimina proyectos y no cambia la carpeta para los proyectos. Un proyecto
que no está en este equipo se queda en la copia para descargarlo.

Si activas la copia en otro equipo y ya existe una, la app la usa y combina con ella los ajustes del
equipo; en los elementos que ya están en la copia, gana la copia. Para la copia de contraseñas, la app
pide el código de recuperación **existente** y no crea uno nuevo. En **Ajustes → Copia de los ajustes**
ves todos los equipos que guardan en la copia y cuándo lo hicieron por última vez.

<a id="turn-off"></a>

## Desactivar y borrar el repositorio

En **Ajustes → Copia de los ajustes** elige **Desactivar copia**. La app deja de
hacer copia y olvida la llave de las contraseñas. El repositorio en GitHub se conserva con su historial,
en el que las contraseñas siguen cifradas.

El repositorio lo borras en GitHub: abre el repositorio `boxmybot-settings` (o
con un número), **Settings**, abajo **Danger zone → Delete this repository**.

Si desconectas GitHub, la copia se pausa.
