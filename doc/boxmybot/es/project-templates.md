# Plantillas de proyectos

Una plantilla de proyecto es un comienzo de trabajo preparado: archivos y carpetas que aparecen en un proyecto nuevo. Con una plantilla puede crear tantos proyectos como quiera. Una plantilla tiene versiones. Un proyecto recuerda de qué plantilla y versión procede. Cuando sale una versión más reciente, la aplicación se la ofrece al proyecto y, con el consentimiento del usuario, el agente pasa el proyecto a ella.

La plantilla solo se añade en la ventana de la aplicación, desde un archivo (eligiendo o arrastrando el zip) o desde un enlace (pegando la dirección). El agente no puede añadir una plantilla ni subir su nueva versión. Antes de añadirla, la ventana muestra el nombre, la versión, el origen (un archivo, o el servidor del enlace) y el contenido de la plantilla como un árbol de carpetas y archivos con sus tamaños.

<a id="zip"></a>

## Qué contiene el zip

Una plantilla es un archivo `.zip` con los archivos y carpetas del proyecto. Su contenido aparece en el proyecto nuevo con la misma estructura que en el zip. La excepción son los dos archivos de descripción de la plantilla, `boxmybot-template.yaml` y `boxmybot-migration.md`. La aplicación los lee, pero no los copia al proyecto.

Para crear el zip, ponga los archivos del proyecto en una carpeta y comprima su **contenido** (no la carpeta misma). Ambos archivos de descripción deben estar en la raíz del zip.

<a id="manifest"></a>

## Descripción de la plantilla: identificador, nombre y versión

En la raíz del zip debe estar el archivo `boxmybot-template.yaml` en UTF-8:

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

- **`id`** es el identificador de la plantilla en forma de UUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, dígitos hexadecimales). Genérelo una vez al azar y no lo cambie entre versiones; así sabe la aplicación que se trata de la misma plantilla. Puede generarlo, por ejemplo, con el comando `uuidgen` (macOS, Linux), en PowerShell con `[guid]::NewGuid()` o en Python con `python3 -c "import uuid; print(uuid.uuid4())"`. Las mayúsculas y minúsculas no importan.
- **`name`** es el nombre de la plantilla, de 1 a 60 caracteres, tal como lo verán los usuarios. El nombre del archivo zip ya no importa. Dos plantillas distintas pueden tener el mismo nombre; la ventana muestra el nombre y la versión.
- **`version`** es el número de versión: de 1 a 4 números enteros no negativos separados por puntos (`2`, `2.3`, `2.3.1`). Las versiones se comparan numéricamente parte por parte y una parte que falta vale 0, así que `2.3` es lo mismo que `2.3.0` y `2.10` es más reciente que `2.9`. Ponga el número entre comillas para que YAML no lo lea como número decimal. Sin comillas, la aplicación rechaza esa versión; un número entero (`version: 2`) lo acepta.
- **`public_key`** es la clave pública del autor en formato OpenSSH, solo del tipo Ed25519 (la línea `ssh-ed25519 AAAA…` del archivo `.pub`; un comentario al final no importa). Por ella la aplicación sabe que las siguientes versiones vienen de usted (vea Firma de la versión).

<a id="migration"></a>

## Instrucciones para pasar a una nueva versión

En cada versión salvo la primera, añada a la raíz del zip el archivo `boxmybot-migration.md` (UTF-8). Contiene instrucciones para el agente sobre cómo pasar un proyecto de la versión **anterior** a **esta**. El zip de cada versión lleva solo las instrucciones de su propia versión. Cuando un proyecto se salta varias versiones, el agente recibe las instrucciones de todas las que faltan una tras otra, empezando por la más baja.

Escriba de forma concreta qué ha cambiado y qué debe hacer el agente, por ejemplo:

```markdown
Verze 1.1 přechází z Flasku na FastAPI.

- Přepiš routy z app.py do main.py ve stylu FastAPI.
- V requirements.txt nahraď flask za fastapi a uvicorn.
- Spouštěj aplikaci příkazem uvicorn main:app --host 0.0.0.0 --port 8000.
- Upravené soubory uživatele zachovej; když si nejsi jistý, zeptej se.
```

Las instrucciones no necesitan repetir la lista de archivos añadidos, modificados y eliminados. La aplicación se la da ella misma al agente y al usuario.

<a id="signature"></a>

## Firma de la versión

Cada versión excepto la primera debe estar firmada con su clave privada. Al añadir la plantilla, la aplicación recuerda la `public_key` de la versión con la que añadió la plantilla y comprueba cada versión siguiente con ella. Así sabe que una versión viene de usted, aunque el usuario la reciba por un enlace o en un archivo de otra persona.

**La clave se crea una sola vez** con el comando (macOS, Linux y Windows con OpenSSH):

```
ssh-keygen -t ed25519 -f boxmybot-autor -C autor@example.cz
```

Se crean la clave privada `boxmybot-autor` y la clave pública `boxmybot-autor.pub`. Pegue el contenido del archivo `.pub` en `public_key` de `boxmybot-template.yaml`. No le dé la clave privada a nadie y no la ponga en la plantilla ni en un repositorio.

**Una versión se firma** con el script adjunto (abajo). Ponga los archivos de la versión en una carpeta, incluidos `boxmybot-template.yaml` y, si lo hay, `boxmybot-migration.md`, y ejecute:

```
python3 sign_template.py web-v-pythonu boxmybot-autor web-v-pythonu-1.1.zip
```

El script calcula una huella del contenido, la firma con el programa `ssh-keygen` y crea el zip junto con la firma `boxmybot-signature.sig`. Solo necesita Python 3 y OpenSSH. La firma cubre todos los archivos del zip, así que después de firmar no cambie nada; de lo contrario, la firma deja de ser válida.

**Cambio de clave.** Si quiere cambiar la clave, cree una nueva, ponga su `.pub` en `public_key` de la siguiente versión y firme esa versión todavía con la clave **actual**. La aplicación la acepta sin advertencia y desde entonces comprueba con la clave nueva.

**Qué ve el usuario.** La aplicación acepta sin advertencia una versión firmada con su clave. Una versión sin firma (la firma falta, no se puede leer o alguien cambió un archivo después de firmar) o firmada con otra clave no la acepta hasta que el usuario la acepte expresamente con el botón Aceptar de todos modos tras la advertencia roja «ATENCIÓN: la versión no tiene la firma del autor. Puede que no venga del autor de la plantilla.» o «ATENCIÓN: la versión está firmada con una clave distinta de la anterior. Puede que no venga del autor de la plantilla.» El agente no puede influir en las firmas ni en la aceptación.

**Si la clave se filtra**, cualquiera puede publicar una versión que la aplicación acepte como auténtica. Por eso proteja la clave. Si se filtra, publique la plantilla de nuevo con un `id` nuevo y una clave nueva y diga a los usuarios que añadan la plantilla nueva.

<a id="sign-script"></a>

### Script de firma

Guárdelo como `sign_template.py`:

```python
#!/usr/bin/env python3
"""Signs a version of a BoxMyBot template and builds its zip.

Usage: python3 sign_template.py <template folder> <private key> <output zip>
"""
import hashlib
import os
import subprocess
import sys
import tempfile
import unicodedata
import zipfile

SIGNATURE = "boxmybot-signature.sig"


def files(folder):
    found = {}
    for root, dirs, names in os.walk(folder):
        dirs[:] = [d for d in dirs if d != ".git"]
        for name in names:
            full = os.path.join(root, name)
            path = os.path.relpath(full, folder).replace(os.sep, "/")
            path = unicodedata.normalize("NFC", path)
            if path != SIGNATURE:
                found[path] = full
    return dict(sorted(found.items(), key=lambda item: item[0].encode("utf-8")))


def digest(found):
    lines = ["boxmybot-template-content-v1\n"]
    for path, full in found.items():
        with open(full, "rb") as f:
            lines.append(f"{hashlib.sha256(f.read()).hexdigest()}  {path}\n")
    return "".join(lines).encode("utf-8")


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    folder, key, output = sys.argv[1:]
    found = files(folder)
    with tempfile.TemporaryDirectory() as tmp:
        content = os.path.join(tmp, "content")
        with open(content, "wb") as f:
            f.write(digest(found))
        subprocess.run(["ssh-keygen", "-Y", "sign", "-f", key,
                        "-n", "boxmybot-template", content], check=True)
        with open(content + ".sig", "rb") as f:
            signature = f.read()
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as z:
        for path, full in found.items():
            z.write(full, path)
        z.writestr(SIGNATURE, signature)
    print(f"Done: {output}, {len(found)} files, signed")


if __name__ == "__main__":
    main()
```

<a id="new-version"></a>

## Nueva versión

**Plantilla desde un archivo.** En la lista de plantillas, elija Subir nueva versión en la plantilla y seleccione el zip, o arrastre el zip a la lista de plantillas. La aplicación acepta la nueva versión solo si el zip tiene el mismo `id` y una `version` más alta que la última aceptada. Si no, la rechaza con el motivo («El archivo es otra plantilla», «La versión 1.0 no es más reciente que 1.1») y la plantilla queda sin cambios. Los controles del contenido son los mismos que al añadirla.

**Plantilla desde un enlace.** La nueva versión no se sube a ninguna parte. Basta con publicarla en el servidor (véase más abajo) y la aplicación la encuentra sola en la siguiente comprobación.

**Qué ve el usuario.** La aplicación busca una nueva versión cuando se permite a un agente un proyecto creado con la plantilla, cuando el usuario elige Buscar nueva versión en el detalle del proyecto y cuando lo pide el agente. Si la versión más reciente es más alta que la del proyecto, aparece una solicitud arriba en la ventana principal. Contiene el proyecto, la plantilla, el origen, la versión del proyecto, la nueva versión, las instrucciones de todas las versiones que faltan y la lista de archivos modificados. El usuario la confirma o la rechaza. Rechazarla no cambia nada y la solicitud vuelve a aparecer en la siguiente comprobación.

**Paso del proyecto.** Tras la confirmación, la aplicación guarda el estado actual del proyecto para poder volver a él, y el agente pasa el proyecto poco a poco, versión por versión. De cada archivo sabe si el usuario lo modificó desde la versión anterior. Sustituye un archivo sin modificar por la nueva versión y fusiona uno modificado de modo que no se pierdan los cambios del usuario; si no está seguro, pregunta. Un proyecto sin git no inicia el paso y la aplicación ofrece activar git. Un paso en curso sobrevive al reinicio de la aplicación.

Los proyectos creados antes con la plantilla nunca cambian sin la confirmación del usuario.

<a id="link"></a>

## Publicación en un enlace

En lugar de un archivo, puede publicar la plantilla en su propio servidor, por ejemplo para los participantes de un curso. El usuario pega un enlace `https://` en la aplicación y esta descarga sola las nuevas versiones. El enlace puede contener un token, como `https://curso.example.es/plantillas/web?token=…`. La aplicación lo guarda como una contraseña: no lo muestra (en la ventana solo se ve el servidor del enlace), no lo escribe en los registros y no lo pasa al agente ni a Linux. El enlace debe usar HTTPS con un certificado válido y solo puede redirigir de nuevo a `https://`.

**Lista de versiones.** Ante una petición `GET` al enlace, el servidor devuelve JSON (`Content-Type: application/json`, 1 MB como máximo):

```json
{
  "boxmybot_template_source": 1,
  "id": "b5c29f0e-a192-4e75-a416-8d7685c06619",
  "versions": [
    { "version": "1.0", "url": "1.0.zip", "sha256": "<64 šestnáctkových číslic>" },
    { "version": "1.1", "url": "https://kurz.example.cz/sablony/web/1.1.zip?token=…", "sha256": "<64 šestnáctkových číslic>" }
  ]
}
```

- `boxmybot_template_source` es la versión de esta interfaz, por ahora siempre `1`.
- `id` es el identificador de la plantilla de `boxmybot-template.yaml`.
- `versions` contiene todas las versiones que se pueden descargar. La más reciente es la que tiene la `version` más alta; el orden de la lista no importa.
- `url` es la dirección del zip de la versión, absoluta con `https://` o relativa al enlace. Puede llevar su propio token.
- `sha256` es la suma de comprobación del zip (por ejemplo `sha256sum 1.1.zip`, en PowerShell `Get-FileHash 1.1.zip`).

**Descarga de una versión.** La aplicación descarga el zip con una petición `GET` a su `url` y comprueba que coincide con `sha256` y que su `boxmybot-template.yaml` tiene el mismo `id` y la misma `version` que la entrada de la lista. Rechaza una versión defectuosa con el motivo. Espera cada respuesta 30 segundos como máximo.

**No borre las versiones anteriores.** Un proyecto que se ha saltado varias versiones necesita descargar todas las que faltan, porque cada una lleva sus propias instrucciones.

<a id="invalid-link"></a>

## Enlace no válido

Cuando un usuario deba perder la plantilla, por ejemplo tras darse de baja de un curso, responda tanto a la petición de la lista de versiones como a la del zip con el estado HTTP **401, 403, 404 o 410**. La aplicación le dice entonces al usuario: «No se puede actualizar la plantilla: el enlace ya no es válido, por ejemplo tras darse de baja de un curso. El proyecto ha quedado sin cambios.» y ofrece pegar un enlace nuevo.

Cualquier otro error, es decir, otro estado HTTP, un JSON no válido, un tiempo de espera agotado o una red no disponible, significa que la fuente no responde en este momento. La aplicación lo vuelve a intentar en la siguiente comprobación y no cambia el proyecto.

Un enlace no válido no estropea los proyectos ya pasados a una nueva versión ni un paso en curso con versiones ya descargadas.

Otros mensajes para una plantilla desde un enlace:

- **El enlace pertenece a otra plantilla**: la lista de versiones tiene otro `id` que la plantilla. La aplicación actúa como con un enlace no válido y pide el enlace de la plantilla correcta.
- **La plantilla no tiene enlace guardado**: la plantilla se restauró de una copia sin código de recuperación. La aplicación no busca versiones nuevas hasta que se vuelva a pegar el enlace.
- **Una versión de la fuente es defectuosa**: el zip no coincide con su `sha256`, tiene otro `id` o `version`, o no es válido. La aplicación indica el motivo, no cambia el proyecto y lo vuelve a intentar en la siguiente comprobación.

<a id="prompt"></a>

## Archivos recomendados

La aplicación no los exige ni los lee, pero en una plantilla son útiles:

| Archivo | Para qué |
|---|---|
| `AGENTS.md` | instrucciones para el agente: cómo trabajar con el proyecto, qué ejecutar, a qué prestar atención; los agentes lo encuentran y leen solos en el proyecto |
| `LICENSE` | las condiciones en que se puede usar la plantilla; la aplicación no comprueba que se cumplan |

<a id="settings"></a>

## Ajustes del proyecto

Una plantilla no fija direcciones permitidas, servidores remotos ni secretos. Si el proyecto necesita acceso a internet, escriba en `AGENTS.md` que el agente debe pedirlo. El usuario ve la solicitud en la ventana y decide.

<a id="refused"></a>

## Qué rechaza la aplicación

La aplicación no acepta la plantilla ni su versión, e indica el motivo, cuando:

- el zip está dañado o supera los 50 MB;
- en la raíz del zip falta `boxmybot-template.yaml`, o le falta un `id`, `name`, `version` o `public_key` válido;
- el zip no contiene nada más que los archivos de descripción de la plantilla;
- una ruta del zip lleva fuera de él (contiene `..` o empieza por `/`);
- el zip contiene un enlace (symlink);
- un archivo supera los 100 MB descomprimido, o todos juntos 1 GB;
- el zip contiene una carpeta `.git`;
- una versión siguiente no tiene una firma válida de su clave y el usuario no la acepta tras la advertencia (vea Firma de la versión);
- una versión de un enlace no coincide con su `sha256`, o tiene otro `id` u otra `version` que la entrada de la lista de versiones.

Los archivos que pueden ejecutar comandos por sí solos en el ordenador (por ejemplo, los ajustes del editor en la carpeta `.vscode`) los enumera la ventana antes de añadir la plantilla y antes del paso a una nueva versión. Los no confirmados no se crean en el proyecto. Un archivo que el usuario modificó no se sobrescribe en el paso. El detalle del proyecto indica que su nueva versión no se adoptó y el botón Comparar muestra la diferencia.

<a id="example"></a>

## Ejemplo

Una pequeña plantilla para una web sencilla en Python, versión 1.0. El zip contiene:

```
boxmybot-template.yaml
AGENTS.md
LICENSE
app.py
requirements.txt
```

`boxmybot-template.yaml`:

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

`AGENTS.md`:

```markdown
Projekt je jednoduchý web ve Flasku. Nejdřív nainstaluj závislosti
z requirements.txt, spusť app.py na pozadí a pošli snímek stránky.
Odpovídej česky.
```

`app.py`:

```python
from flask import Flask

app = Flask(__name__)


@app.route("/")
def home():
    return "<h1>Ahoj z BoxMyBot</h1>"


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)
```

`requirements.txt`:

```
flask
```

`LICENSE`: cualquier texto de licencia, por ejemplo la licencia MIT.

La versión 1.1 de la misma plantilla solo tiene otro número en `boxmybot-template.yaml` (`version: "1.1"`) y, además, el archivo `boxmybot-migration.md` con instrucciones para pasar un proyecto desde la versión 1.0 (ejemplo más arriba, en la sección Instrucciones para pasar a una nueva versión, y está firmada con el script `sign_template.py`.
