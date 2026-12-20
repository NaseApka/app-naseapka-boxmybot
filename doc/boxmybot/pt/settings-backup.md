# Cópia das definições e palavras-passe

A cópia das definições guarda as definições da app, a lista de projetos e as
suas permissões num **repositório privado no seu GitHub**. As palavras-passe e
os segredos só são guardados nele cifrados com o código de recuperação. Num
computador novo, pode depois recuperar a app com tudo o que configurou.

Isto é diferente da cópia dos projetos: os ficheiros de cada projeto têm cópia
no seu próprio repositório (janela **Cópia no GitHub**).

<a id="what"></a>

## O que entra na cópia e o que não entra

| Entra na cópia | Não entra na cópia |
|---|---|
| definições da app e pasta de projetos | ficheiros dos projetos (têm cópia própria) |
| projetos: nome da pasta e ligação à sua cópia | acesso ao GitHub (volta a ligá-lo após a recuperação) |
| endereços e conjuntos de endereços permitidos na internet | ligação dos agentes, do Claude ou do Codex |
| servidores remotos, sem palavras-passe | nada do Linux dos projetos |
| modelos de projeto adicionados e aceitação das suas licenças | |
| nomes dos segredos dos projetos | |
| **só com código de recuperação:** palavras-passe e chaves dos servidores remotos e valores dos segredos dos projetos, cifrados | |

A app cria e gere o repositório sozinha; o agente não tem acesso a ele. Não
aparece entre os repositórios que se podem transferir como projeto. Após cada
alteração, a cópia é atualizada em 30 segundos. Se falhar (p. ex. sem
internet), as Definições mostram-no com a hora do último sucesso e a app volta
a tentar sozinha.

<a id="turn-on"></a>

## Ativar

1. Ligue o GitHub na janela **Cópia no GitHub**.
2. A app propõe uma vez a cópia das definições. Marque **Aceito a cópia das
   definições** e escolha **Ativar cópia**. Pode adiar com o botão
   **Agora não** e ativar a cópia mais tarde em **Definições → Cópia das
   definições**.

Assim entra na cópia tudo exceto palavras-passe e segredos. Para esses precisa
do código de recuperação.

<a id="code"></a>

## Código de recuperação

> **Atenção:** quem tiver o código de recuperação **e** acesso ao seu GitHub
> consegue ler as palavras-passe da cópia. Por isso, ative a verificação em
> dois passos no GitHub e no seu e-mail.

1. Em **Definições → Cópia das palavras-passe**, escolha **Criar código de
   recuperação**. O código tem 25 caracteres em cinco grupos, p. ex. `7K3QD-…`.
2. Guarde-o de uma ou das duas formas:
   - **Imprimir página**: a app guarda nas Transferências uma página com o
     código e um código QR e abre-a no navegador para imprimir;
   - **Abrir no e-mail**: prepara um e-mail com o código para enviar a si
     próprio (ou **Copiar texto da mensagem**, **Guardar a página com o código
     como ficheiro**). A app não envia nada.
3. Introduza o código de volta na janela (escreva-o a partir do papel ou cole-o
   do e-mail) e escolha **Confirmar**. Só então as palavras-passe começam a
   entrar na cópia.

O código só é criado no seu computador. A NašeApka não o conhece e não o pode
reenviar. Guarde-o fora do computador de que faz cópia, por exemplo impresso
em casa. A app não tem palavra-passe mestra; o código é a única chave das
palavras-passe da cópia.

Ao escrever o código, maiúsculas, espaços e hífenes não importam. Um erro num
carácter ou a troca de dois caracteres vizinhos são detetados pela app, que
indica em que grupo está.

<a id="lost-or-leaked"></a>

## Código perdido ou divulgado

Em **Definições → Cópia das palavras-passe**:

- **Substituir código perdido**: é criado um novo código, que guarda e confirma
  como o primeiro. As cópias seguintes ficam cifradas só com o novo código.
- **O código foi divulgado**: além disso, a janela enumera todas as
  palavras-passe e segredos que estiveram em qualquer cópia anterior. Altere-os:
  as cópias antigas ficam no histórico do repositório e o código antigo
  abre-as.

As cópias de outros computadores (ver abaixo) ficam cifradas com o código
antigo até voltar a fazer cópia a partir deles; a janela enumera-as. Outro
computador, após a mudança de código, deixa de fazer cópia das palavras-passe e
pede o novo código.

<a id="restore"></a>

## Recuperar num computador novo

1. Instale o BoxMyBot e ligue o GitHub na janela **Cópia no GitHub**.
2. A app propõe **Recuperar da cópia**. Se houver várias cópias, escolha de
   qual.
3. Introduza o código de recuperação: escreva-o, cole-o ou escolha **Carregar
   imagem com QR** e selecione uma foto da página impressa. Sem código, escolha
   **Continuar sem código**.
4. A app propõe a pasta de projetos que a cópia usava (**Usar esta pasta**),
   ou escolhe outra.

O que acontece:

- As definições da app são aplicadas.
- Os projetos com cópia no GitHub são transferidos. Uma pasta existente não é
  substituída. Os projetos sem cópia só são recuperados se a sua pasta estiver
  no computador; a janela enumera os restantes.
- Os endereços permitidos e os servidores remotos **não valem até os
  confirmar** no detalhe do projeto (todos de uma vez ou os selecionados).
- Com o código, as palavras-passe e os segredos são recuperados. **Sem código**
  (ou com um código errado), a janela enumera as palavras-passe e os segredos,
  que volta a introduzir manualmente no detalhe do projeto.
- Também são recuperados os modelos de projeto e a aceitação das suas licenças.

O computador recuperado passa a fazer cópia para a cópia a partir da qual foi
recuperado.

<a id="more"></a>

## Várias cópias e computadores

Por predefinição há uma cópia, **Cópia principal**, para a qual todos os seus
computadores fazem cópia. Vale sempre o estado do computador que fez cópia por
último; os estados antigos ficam no histórico do repositório.

Se quiser cada computador em separado, em **Definições → Cópia das definições**
escolha **Criar outra cópia**, introduza um nome (no máximo 60 caracteres,
diferente dos outros) e escolha **Criar**. Este computador passa a fazer cópia
para ela. Na lista **Fazer cópia para** pode mudar o computador para outra
cópia.

Ao ativar a cópia noutro computador quando já existe uma cópia, a app:

- com uma cópia, usa-a; com várias, pergunta qual;
- avisa que outro computador já fez cópia para ela e que as cópias se vão
  substituir; só a ativa depois de confirmar;
- para a cópia das palavras-passe pede o código de recuperação **existente**;
  não cria um novo.

<a id="turn-off"></a>

## Desativar e apagar o repositório

Em **Definições → Cópia das definições**, escolha **Desativar cópia**. A app
deixa de fazer cópia e esquece a chave das palavras-passe. O repositório no
GitHub fica, com o histórico, onde as palavras-passe continuam cifradas.

Para apagar o repositório no GitHub: abra o repositório `boxmybot-settings`
(eventualmente com número), **Settings** e, em baixo, **Danger zone → Delete
this repository**.

Desligar o GitHub suspende a cópia.
