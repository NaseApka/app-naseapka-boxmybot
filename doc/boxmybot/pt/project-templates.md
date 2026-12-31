# Modelos de projetos

Um modelo de projeto é um início de trabalho já preparado: ficheiros e pastas que aparecem num novo projeto. A partir de um modelo pode criar quantos projetos quiser. Um modelo tem versões. Um projeto lembra-se de que modelo e de que versão nasceu. Quando sai uma versão mais recente, a aplicação propõe-na ao projeto e, com o consentimento do utilizador, o agente passa o projeto para ela.

O modelo só se adiciona na janela da aplicação, a partir de um ficheiro (escolhendo ou arrastando o zip) ou de uma ligação (colando o endereço). O agente não pode adicionar um modelo nem carregar a sua nova versão. Antes de adicionar, a janela mostra o nome, a versão, a origem (um ficheiro, ou o servidor da ligação) e o conteúdo do modelo como árvore de pastas e ficheiros com os tamanhos.

<a id="zip"></a>

## O que contém o zip

Um modelo é um ficheiro `.zip` com os ficheiros e pastas do projeto. O seu conteúdo aparece no novo projeto com a mesma estrutura que no zip. A exceção são os dois ficheiros de descrição do modelo, `boxmybot-template.yaml` e `boxmybot-migration.md`. A aplicação lê-os, mas não os copia para o projeto.

Para criar o zip, coloque os ficheiros do projeto numa pasta e comprima o seu **conteúdo** (não a própria pasta). Os dois ficheiros de descrição têm de estar na raiz do zip.

<a id="manifest"></a>

## Descrição do modelo: identificador, nome e versão

Na raiz do zip tem de estar o ficheiro `boxmybot-template.yaml` em UTF-8:

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

- **`id`** é o identificador do modelo na forma de UUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, dígitos hexadecimais). Gere-o uma vez ao acaso e não o altere entre versões; é por ele que a aplicação sabe que se trata do mesmo modelo. Pode gerá-lo, por exemplo, com o comando `uuidgen` (macOS, Linux), no PowerShell com `[guid]::NewGuid()` ou em Python com `python3 -c "import uuid; print(uuid.uuid4())"`. Maiúsculas e minúsculas não importam.
- **`name`** é o nome do modelo, de 1 a 60 caracteres, tal como os utilizadores o verão. O nome do ficheiro zip já não importa. Dois modelos diferentes podem ter o mesmo nome; a janela mostra o nome e a versão.
- **`version`** é o número da versão: de 1 a 4 números inteiros não negativos separados por pontos (`2`, `2.3`, `2.3.1`). As versões comparam-se numericamente parte a parte e uma parte em falta vale 0, por isso `2.3` é o mesmo que `2.3.0` e `2.10` é mais recente do que `2.9`. Coloque o número entre aspas para que o YAML não o leia como número decimal. Sem aspas, a aplicação recusa essa versão; um número inteiro (`version: 2`) é aceite.
- **`public_key`** é a chave pública do autor no formato OpenSSH, apenas do tipo Ed25519 (a linha `ssh-ed25519 AAAA…` do ficheiro `.pub`; um comentário no fim não faz mal). Por ela a aplicação reconhece que as versões seguintes vêm de si (ver Assinatura da versão).

<a id="migration"></a>

## Instruções para passar para uma nova versão

Em cada versão, exceto a primeira, junte à raiz do zip o ficheiro `boxmybot-migration.md` (UTF-8). Contém instruções para o agente sobre como passar um projeto da versão **anterior** para **esta**. O zip de cada versão traz apenas as instruções da sua própria versão. Quando um projeto salta várias versões, o agente recebe as instruções de todas as versões em falta uma a uma, a começar pela mais baixa.

Escreva concretamente o que mudou e o que o agente deve fazer, por exemplo:

```markdown
Verze 1.1 přechází z Flasku na FastAPI.

- Přepiš routy z app.py do main.py ve stylu FastAPI.
- V requirements.txt nahraď flask za fastapi a uvicorn.
- Spouštěj aplikaci příkazem uvicorn main:app --host 0.0.0.0 --port 8000.
- Upravené soubory uživatele zachovej; když si nejsi jistý, zeptej se.
```

As instruções não precisam de repetir a lista de ficheiros adicionados, alterados e removidos. A aplicação dá-a ela própria ao agente e ao utilizador.

<a id="signature"></a>

## Assinatura da versão

Cada versão exceto a primeira tem de estar assinada com a sua chave privada. Ao adicionar o modelo, a aplicação memoriza a `public_key` da versão com que adicionou o modelo e verifica cada versão seguinte em relação a ela. Assim reconhece que uma versão vem de si, mesmo que o utilizador a receba por uma ligação ou num ficheiro de outra pessoa.

**A chave cria-se uma única vez** com o comando (macOS, Linux e Windows com OpenSSH):

```
ssh-keygen -t ed25519 -f boxmybot-autor -C autor@example.cz
```

São criadas a chave privada `boxmybot-autor` e a chave pública `boxmybot-autor.pub`. Coloque o conteúdo do ficheiro `.pub` em `public_key` no `boxmybot-template.yaml`. Não dê a chave privada a ninguém e não a coloque no modelo nem num repositório.

**Uma versão assina-se** com o script anexo (abaixo). Coloque os ficheiros da versão numa pasta, incluindo `boxmybot-template.yaml` e, se existir, `boxmybot-migration.md`, e execute:

```
python3 sign_template.py web-v-pythonu boxmybot-autor web-v-pythonu-1.1.zip
```

O script calcula uma impressão digital do conteúdo, assina-a com o programa `ssh-keygen` e cria o zip juntamente com a assinatura `boxmybot-signature.sig`. Precisa apenas de Python 3 e OpenSSH. A assinatura abrange todos os ficheiros do zip, por isso depois de assinar não altere mais nada; caso contrário, a assinatura deixa de ser válida.

**Troca de chave.** Se quiser trocar a chave, crie uma nova, coloque o seu `.pub` em `public_key` da versão seguinte e assine essa versão ainda com a chave **atual**. A aplicação aceita-a sem aviso e a partir daí verifica com a nova chave.

**O que o utilizador vê.** A aplicação aceita sem aviso uma versão assinada com a sua chave. Uma versão sem assinatura (a assinatura falta, não pode ser lida ou alguém alterou um ficheiro depois de assinar) ou assinada com outra chave só é aceite quando o utilizador a aceitar expressamente com o botão Aceitar mesmo assim após o aviso vermelho «ATENÇÃO: a versão não tem a assinatura do autor. Pode não vir do autor do modelo.» ou «ATENÇÃO: a versão está assinada com uma chave diferente da anterior. Pode não vir do autor do modelo.» O agente não pode influenciar as assinaturas nem a aceitação.

**Se a chave for divulgada**, qualquer pessoa pode publicar uma versão que a aplicação aceita como autêntica. Por isso proteja a chave. Em caso de fuga, publique o modelo de novo com um novo `id` e uma nova chave e diga aos utilizadores para adicionarem o novo modelo.

<a id="sign-script"></a>

### Script de assinatura

Guarde-o como `sign_template.py`:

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

## Nova versão

**Modelo a partir de um ficheiro.** Na lista de modelos, escolha Carregar nova versão no modelo e selecione o zip, ou arraste o zip para a lista de modelos. A aplicação só aceita a nova versão se o zip tiver o mesmo `id` e uma `version` mais alta do que a última aceite. Caso contrário, recusa-a indicando o motivo («O ficheiro é outro modelo», «A versão 1.0 não é mais recente do que 1.1») e o modelo fica inalterado. As verificações do conteúdo são as mesmas da adição.

**Modelo a partir de uma ligação.** A nova versão não se carrega em lado nenhum. Basta publicá-la no servidor (ver abaixo) e a aplicação encontra-a sozinha na verificação seguinte.

**O que o utilizador vê.** A aplicação procura uma nova versão quando um projeto criado a partir do modelo é permitido a um agente, quando o utilizador escolhe Procurar nova versão no detalhe do projeto e quando o agente pergunta. Se a versão mais recente for mais alta do que a do projeto, aparece um pedido no topo da janela principal. Contém o projeto, o modelo, a origem, a versão do projeto, a nova versão, as instruções de todas as versões em falta e a lista de ficheiros alterados. O utilizador confirma-o ou recusa-o. Recusar não altera nada e o pedido volta a aparecer na verificação seguinte.

**Passagem do projeto.** Após a confirmação, a aplicação guarda o estado atual do projeto, para que se possa voltar a ele, e o agente passa o projeto gradualmente, versão a versão. Em cada ficheiro fica a saber se o utilizador o alterou desde a versão anterior. Substitui um ficheiro inalterado pela nova versão e funde um alterado de modo a não perder as alterações do utilizador; se não tiver a certeza, pergunta. Um projeto sem git não inicia a passagem e a aplicação propõe ativar o git. Uma passagem em curso sobrevive ao reinício da aplicação.

Os projetos criados antes a partir do modelo nunca mudam sem a confirmação do utilizador.

<a id="link"></a>

## Publicação numa ligação

Em vez de um ficheiro, pode publicar o modelo no seu próprio servidor, por exemplo para os participantes de um curso. O utilizador cola uma ligação `https://` na aplicação e esta descarrega sozinha as novas versões. A ligação pode conter um token, como `https://curso.example.pt/modelos/web?token=…`. A aplicação guarda-a como uma palavra-passe: não a mostra (na janela vê-se apenas o servidor da ligação), não a escreve nos registos e não a passa ao agente nem ao Linux. A ligação tem de usar HTTPS com um certificado válido e só pode redirecionar de novo para `https://`.

**Lista de versões.** A um pedido `GET` à ligação, o servidor devolve JSON (`Content-Type: application/json`, no máximo 1 MB):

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

- `boxmybot_template_source` é a versão desta interface, por agora sempre `1`.
- `id` é o identificador do modelo em `boxmybot-template.yaml`.
- `versions` contém todas as versões que se podem descarregar. A mais recente é a que tem a `version` mais alta; a ordem na lista não importa.
- `url` é o endereço do zip da versão, absoluto com `https://` ou relativo à ligação. Pode levar o seu próprio token.
- `sha256` é a soma de verificação do zip (por exemplo `sha256sum 1.1.zip`, no PowerShell `Get-FileHash 1.1.zip`).

**Descarregar uma versão.** A aplicação descarrega o zip com um pedido `GET` ao seu `url` e verifica que corresponde a `sha256` e que o seu `boxmybot-template.yaml` tem o mesmo `id` e a mesma `version` que a entrada da lista. Recusa uma versão defeituosa indicando o motivo. Espera cada resposta no máximo 30 segundos.

**Não apague versões anteriores.** Um projeto que saltou várias versões precisa de descarregar todas as que faltam, porque cada uma traz as suas próprias instruções.

<a id="invalid-link"></a>

## Ligação inválida

Quando um utilizador deve perder o modelo, por exemplo depois de sair de um curso, responda ao pedido da lista de versões e ao do zip com o estado HTTP **401, 403, 404 ou 410**. A aplicação diz então ao utilizador: «Não é possível atualizar o modelo: a ligação já não é válida, por exemplo depois de sair de um curso. O projeto ficou inalterado.» e propõe colar uma nova ligação.

Qualquer outro erro, ou seja, outro estado HTTP, JSON inválido, tempo esgotado ou rede indisponível, significa que a fonte não está a responder neste momento. A aplicação tenta de novo na verificação seguinte e não altera o projeto.

Uma ligação inválida não estraga os projetos já passados para uma nova versão nem uma passagem em curso com versões já descarregadas.

Outras mensagens para um modelo a partir de uma ligação:

- **A ligação pertence a outro modelo**: a lista de versões tem outro `id` que o modelo. A aplicação comporta-se como com uma ligação inválida e pede a ligação do modelo certo.
- **O modelo não tem ligação guardada**: o modelo foi restaurado de uma cópia sem código de recuperação. A aplicação não procura novas versões até a ligação ser colada de novo.
- **Uma versão da fonte está defeituosa**: o zip não corresponde ao seu `sha256`, tem outro `id` ou `version`, ou não é válido. A aplicação indica o motivo, não altera o projeto e tenta de novo na verificação seguinte.

<a id="prompt"></a>

## Ficheiros recomendados

A aplicação não os exige nem os lê, mas num modelo são úteis:

| Ficheiro | Para quê |
|---|---|
| `AGENTS.md` | instruções para o agente: como trabalhar com o projeto, o que executar, a que prestar atenção; os agentes encontram-no e leem-no sozinhos no projeto |
| `LICENSE` | as condições em que se pode usar o modelo; a aplicação não verifica o seu cumprimento |

<a id="settings"></a>

## Definições do projeto

Um modelo não define endereços permitidos, servidores remotos nem segredos. Se o projeto precisar de acesso à internet, escreva em `AGENTS.md` que o agente o deve pedir. O utilizador vê o pedido na janela e decide.

<a id="refused"></a>

## O que a aplicação recusa

A aplicação não aceita o modelo nem a sua versão, e diz porquê, quando:

- o zip está danificado ou tem mais de 50 MB;
- na raiz do zip falta `boxmybot-template.yaml`, ou falta-lhe um `id`, `name`, `version` ou `public_key` válido;
- o zip não contém mais nada além dos ficheiros de descrição do modelo;
- um caminho no zip leva para fora dele (contém `..` ou começa por `/`);
- o zip contém uma ligação simbólica (symlink);
- um ficheiro tem mais de 100 MB descomprimido, ou todos juntos mais de 1 GB;
- o zip contém uma pasta `.git`;
- uma versão seguinte não tem uma assinatura válida da sua chave e o utilizador não a aceita após o aviso (ver Assinatura da versão);
- uma versão de uma ligação não corresponde ao seu `sha256`, ou tem outro `id` ou outra `version` que a entrada da lista de versões.

Os ficheiros que podem executar comandos sozinhos no computador (por exemplo as definições do editor na pasta `.vscode`) são enumerados pela janela antes da adição e antes da passagem para uma nova versão. Os não confirmados não são criados no projeto. Um ficheiro que o utilizador alterou não é substituído na passagem. O detalhe do projeto indica que a sua nova versão não foi adotada e o botão Comparar mostra a diferença.

<a id="example"></a>

## Exemplo

Um pequeno modelo para um site simples em Python, versão 1.0. O zip contém:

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

`LICENSE`: qualquer texto de licença, por exemplo a licença MIT.

A versão 1.1 do mesmo modelo tem em `boxmybot-template.yaml` apenas outro número (`version: "1.1"`) e, além disso, o ficheiro `boxmybot-migration.md` com instruções para passar um projeto da versão 1.0 (exemplo mais acima na secção Instruções para passar para uma nova versão, e está assinada com o script `sign_template.py`.
