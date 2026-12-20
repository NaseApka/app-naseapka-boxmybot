# Modelos de projeto

Um modelo de projeto é um ponto de partida preparado: ficheiros do projeto e,
opcionalmente, licença, definições do projeto e instruções iniciais para o
agente. A partir de um modelo pode criar quantos projetos quiser. O projeto
criado é independente do modelo; alterações posteriores ao modelo não o afetam.

Os modelos só se adicionam na janela da app (escolhendo o ficheiro ou
arrastando-o). O agente não os pode adicionar nem aceitar a sua licença. Antes
de adicionar, a janela mostra o nome, a descrição, o autor, a versão, as
instruções iniciais e a licença.

<a id="zip"></a>

## O que contém o zip

O modelo é um único ficheiro `.zip`. Na sua raiz estão:

| Item | Obrigatório | Conteúdo |
|---|---|---|
| `boxmybot-template.yaml` | sim | descrição do modelo (abaixo) |
| `files/` | sim | ficheiros copiados para o novo projeto |
| ficheiro de licença, p. ex. `LICENSE` | não | texto da licença; fica fora de `files/` |
| ficheiro com instruções iniciais, p. ex. `PROMPT.md` | não | texto para o agente em Markdown |

<a id="manifest"></a>

## Descrição do modelo

O ficheiro `boxmybot-template.yaml` está no formato YAML:

| Campo | Obrigatório | Conteúdo |
|---|---|---|
| `id` | sim | identificador fixo com letras minúsculas sem acentos, algarismos e hífenes, p. ex. `web-firmy`; com ele a app reconhece versões seguintes do mesmo modelo |
| `name` | sim | nome que o utilizador vê |
| `description` | sim | descrição curta |
| `author` | sim | autor |
| `version` | sim | versão no formato `1.0.0` |
| `license` | não | caminho do ficheiro de licença no zip, p. ex. `LICENSE` |
| `prompt` | não | caminho do ficheiro com instruções iniciais, p. ex. `PROMPT.md` |
| `settings` | não | definições do projeto (abaixo) |

**Licença.** Se o modelo tiver licença, o utilizador tem de a aceitar antes de
adicionar, marcando “Aceito a licença”. A app guarda o texto e a data da
aceitação. No novo projeto, a licença fica no ficheiro `TEMPLATE-LICENSE`.

**Versão.** Um modelo com o mesmo `id` e versão superior substitui o anterior
na lista. A app recusa uma versão inferior ou igual. Se o texto da licença
mudar, é preciso aceitar de novo. Os projetos criados antes não mudam.

<a id="settings"></a>

## Definições do projeto

O campo `settings` pode conter:

| Item | Conteúdo |
|---|---|
| `network` | endereços da internet a que o projeto pode aceder, p. ex. `pypi.org`, ou nomes de conjuntos de endereços preparados, p. ex. `npm` |
| `remote_servers` | servidores remotos: `name`, `protocol` (`sftp` ou `ftps`), `host`, `port` (opcional), `username`, `auth` (`password` ou `key`), `remote_dir`, `permission` (`read`, `read_write` ou `read_write_delete`) |
| `packages` | programas para o Linux do projeto, nomes de pacotes do Alpine Linux |
| `secrets` | nomes de segredos com descrição (`name`, `description`) que o utilizador deve preencher; o valor não se escreve no modelo |
| `agent_notes` | instruções para o agente, acrescentadas às instruções iniciais |

As definições não valem automaticamente. Depois de criar o projeto, a janela
mostra-as item a item e o utilizador confirma-as com o botão **Usar
definições**; pode desmarcar itens individuais. Isto vale também quando o
projeto foi criado pelo agente. O projeto pode ser usado mesmo antes da
confirmação.

<a id="prompt"></a>

## Instruções iniciais para o agente

As instruções iniciais dizem ao agente como trabalhar com o projeto. O agente
pede-as no início do trabalho; num projeto criado a partir de modelo, a app
diz-lhe que existem. As instruções não lhe dão permissões adicionais.

<a id="refused"></a>

## O que a app recusa

A app não adiciona o modelo e diz porquê quando:

- o zip está danificado ou tem mais de 50 MB;
- a descrição `boxmybot-template.yaml` falta, não pode ser lida ou falta-lhe
  um campo obrigatório;
- algum caminho no zip leva para fora dele (contém `..` ou começa por `/`);
- o zip contém uma ligação (symlink);
- algum ficheiro descompactado tem mais de 100 MB ou todos juntos mais de 1 GB;
- em `files/` existe uma pasta `.git`;
- as definições contêm uma palavra-passe ou o valor de um segredo; só se
  indicam os nomes.

Os ficheiros que a app protege (por exemplo, a configuração do git) são
enumerados na janela antes de adicionar. Os não confirmados não são copiados
para o projeto.

<a id="example"></a>

## Exemplo

Um modelo pequeno para um site simples em Python. O zip `web-v-pythonu.zip` contém:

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

`LICENSE`: qualquer texto de licença, por exemplo a licença MIT.

Para criar o zip, coloque todos os itens numa pasta e comprima o **conteúdo**
da pasta (não a própria pasta), para que `boxmybot-template.yaml` fique na raiz do zip.
