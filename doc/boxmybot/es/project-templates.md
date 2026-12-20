# Plantillas de proyecto

Una plantilla de proyecto es un punto de partida listo para trabajar: los archivos del proyecto y, si los hay,
la licencia, los ajustes del proyecto y las instrucciones iniciales para el agente. Con una plantilla puedes
crear tantos proyectos como quieras. Un proyecto creado es independiente de la plantilla:
los cambios posteriores en la plantilla no le afectan.

Solo puedes añadir una plantilla en la ventana de la app (eligiendo el archivo o arrastrándolo). El agente no puede
añadirla ni aceptar su licencia. Antes de añadirla, la ventana muestra
el nombre, la descripción, el autor, la versión, las instrucciones iniciales y la licencia.

<a id="zip"></a>

## Qué contiene el zip

Una plantilla es un solo archivo `.zip`. En su raíz hay:

| Elemento | Obligatorio | Contenido |
|---|---|---|
| `boxmybot-template.yaml` | sí | descripción de la plantilla (ver abajo) |
| `files/` | sí | archivos que se copian al proyecto nuevo |
| archivo de licencia, por ejemplo `LICENSE` | no | texto de la licencia; está fuera de `files/` |
| archivo con instrucciones iniciales, por ejemplo `PROMPT.md` | no | texto para el agente en Markdown |

<a id="manifest"></a>

## Descripción de la plantilla

El archivo `boxmybot-template.yaml` está en formato YAML:

| Campo | Obligatorio | Contenido |
|---|---|---|
| `id` | sí | identificador fijo de letras minúsculas sin tildes, números y guiones, por ejemplo `web-firmy`; con él la app reconoce las siguientes versiones de la misma plantilla |
| `name` | sí | nombre que verá el usuario |
| `description` | sí | descripción breve |
| `author` | sí | autor |
| `version` | sí | versión en formato `1.0.0` |
| `license` | no | ruta al archivo de licencia dentro del zip, por ejemplo `LICENSE` |
| `prompt` | no | ruta al archivo con las instrucciones iniciales, por ejemplo `PROMPT.md` |
| `settings` | no | ajustes del proyecto (ver abajo) |

**Licencia.** Si la plantilla tiene licencia, el usuario debe aceptarla antes de añadirla
marcando «Acepto la licencia». La app guarda el texto y la fecha de aceptación.
En el proyecto nuevo, la licencia está en el archivo `TEMPLATE-LICENSE`.

**Versión.** Una plantilla con el mismo `id` y una versión mayor sustituye en la lista a la anterior.
La app rechaza una versión menor o igual. Si cambia el texto de la licencia, hace falta
una nueva aceptación. Los proyectos creados antes no cambian.

<a id="settings"></a>

## Ajustes del proyecto

El campo `settings` puede contener:

| Elemento | Contenido |
|---|---|
| `network` | direcciones de internet a las que puede acceder el proyecto, por ejemplo `pypi.org`, o nombres de conjuntos de direcciones predefinidos, por ejemplo `npm` |
| `remote_servers` | servidores remotos: `name`, `protocol` (`sftp` o `ftps`), `host`, `port` (opcional), `username`, `auth` (`password` o `key`), `remote_dir`, `permission` (`read`, `read_write` o `read_write_delete`) |
| `packages` | programas para el Linux del proyecto, nombres de paquetes de Alpine Linux |
| `secrets` | nombres de secretos con descripción (`name`, `description`) que el usuario debe completar; el valor no se escribe en la plantilla |
| `agent_notes` | instrucciones para el agente; se añaden a las instrucciones iniciales |

Los ajustes no se aplican solos. Después de crear el proyecto, la ventana los muestra elemento por elemento
y el usuario los confirma con el botón **Aplicar ajustes**; puede desmarcar
elementos sueltos. Esto vale también cuando el proyecto lo creó el agente. Puedes usar el proyecto
incluso antes de confirmarlos.

<a id="prompt"></a>

## Instrucciones iniciales para el agente

Las instrucciones iniciales le dicen al agente cómo trabajar con el proyecto. El agente las pide
al empezar a trabajar; en un proyecto creado a partir de una plantilla, la app le dice que existen. Las instrucciones
no le dan ningún permiso adicional.

<a id="refused"></a>

## Qué rechaza la app

La app no añade la plantilla y te dice por qué si:

- el zip está dañado o pesa más de 50 MB;
- falta la descripción `boxmybot-template.yaml`, no se puede leer o le falta
  un campo obligatorio;
- alguna ruta del zip apunta fuera de él (contiene `..` o empieza por `/`);
- el zip contiene un enlace (symlink);
- algún archivo ocupa más de 100 MB una vez descomprimido o todos juntos más de 1 GB;
- en `files/` hay una carpeta `.git`;
- los ajustes contienen una contraseña o el valor de un secreto; solo se indican los nombres.

Los archivos que la app protege (por ejemplo, los ajustes de git) los muestra la ventana antes
de añadir la plantilla. Los que no confirmes no se copian al proyecto.

<a id="example"></a>

## Ejemplo

Una plantilla pequeña para una web sencilla en Python. El zip `web-v-pythonu.zip` contiene:

```
boxmybot-template.yaml
LICENSE
PROMPT.md
files/app.py
files/requirements.txt
```

`boxmybot-template.yaml`:

```yaml
id: web-v-pythonu
name: Jednoduchý web v Pythonu
description: Webová stránka s Flaskem, kterou agent spustí a ukáže.
author: Jana Nováková
version: 1.0.0
license: LICENSE
prompt: PROMPT.md
settings:
  network:
    - pypi.org
    - files.pythonhosted.org
  packages:
    - py3-pip
  secrets:
    - name: CONTACT_EMAIL
      description: E-mail, na který mají chodit zprávy z formuláře
  agent_notes: Odpovídej česky a změny ukazuj snímkem stránky.
```

`PROMPT.md`:

```markdown
Projekt je jednoduchý web ve Flasku. Nejdřív nainstaluj závislosti
z requirements.txt, spusť app.py na pozadí a pošli snímek stránky.
```

`files/app.py`:

```python
from flask import Flask

app = Flask(__name__)


@app.route("/")
def home():
    return "<h1>Ahoj z BoxMyBot</h1>"


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)
```

`files/requirements.txt`:

```
flask
```

`LICENSE`: cualquier texto de licencia, por ejemplo la licencia MIT.

Para crear el zip, pon todos los elementos en una carpeta y comprime el **contenido**
de la carpeta (no la carpeta en sí), para que `boxmybot-template.yaml` quede en la raíz del zip.
