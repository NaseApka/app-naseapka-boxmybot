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
| definições da app (aparência, idioma, memória para o Linux, verificação de novas versões) | ficheiros dos projetos (têm cópia própria) |
| projetos: nome da pasta e ligação à sua cópia | acesso ao GitHub (volta a ligá-lo após a recuperação) |
| endereços e conjuntos de endereços permitidos na internet | ligação dos agentes, do Claude ou do Codex |
| servidores remotos, sem palavras-passe | nada do Linux dos projetos |
| modelos de projeto adicionados (última versão), nos projetos o seu modelo e a versão aplicada | |
| nomes dos segredos dos projetos | |
| de cada computador: o seu nome, a sua pasta de projetos e que projetos tem | |
| **só com código de recuperação:** palavras-passe e chaves dos servidores remotos, valores dos segredos dos projetos, ligações dos modelos e perfis do navegador, cifrados | |

A app cria e gere o repositório sozinha; o agente não tem acesso a ele. Não aparece entre os
repositórios que se podem transferir como projeto. Após cada alteração a cópia é atualizada em
30 segundos. As Definições mostram «Guardado na cópia» com a hora, «À espera de envio» ou um
erro. Se o envio falhar (por exemplo, sem internet), a app tenta de novo sozinha após 1, 5 e
depois a cada 30 minutos, e a cada nova alteração.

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
  palavras-passe e segredos que estiveram em qualquer cópia anterior e todos os
  perfis do navegador que alguma vez lá estiveram. Altere as palavras-passe e
  termine a sessão dos serviços nos perfis: as cópias antigas ficam no
  histórico do repositório e o código antigo abre-as.

A app volta a cifrar de imediato as palavras-passe e os perfis da cópia com o
novo código. Os seus outros computadores deixam então de fazer cópia das
palavras-passe e dos perfis e pedem o novo código nas Definições; as restantes
definições continuam a sincronizar.

<a id="restore"></a>

## Recuperar num computador novo

1. Instale o BoxMyBot, escolha a pasta de projetos e ligue o GitHub na janela
   **Cópia no GitHub**.
2. A app propõe **Recuperar da cópia** com a lista de projetos da cópia.
   Assinale os que quer transferir para este computador; no início estão todos
   assinalados.
3. Introduza o código de recuperação: escreva-o, cole-o ou escolha **Carregar
   imagem com QR** e selecione uma foto da página impressa. Sem código, escolha
   **Continuar sem código**.

O que acontece:

- São aplicadas as definições partilhadas da app e os modelos de projeto. A
  pasta de projetos continua a ser a que escolheu; as definições de outros
  computadores não são aplicadas.
- Os projetos assinalados com cópia no GitHub são transferidos. Uma pasta
  existente não é substituída. Os projetos sem cópia só são ligados a uma pasta
  com o mesmo nome que já esteja no computador; a janela enumera os restantes.
- Os projetos não assinalados ficam na cópia. Transfira-os mais tarde com
  **Transferir projeto da cópia** na lista de projetos.
- Os endereços permitidos e os servidores remotos dos projetos recuperados **não
  valem até os confirmar** no detalhe do projeto (todos de uma vez ou os
  selecionados).
- Com o código são recuperados as palavras-passe, os segredos e os perfis do
  navegador (sem ligação a nenhum projeto; os serviços podem pedir nova
  autenticação). **Sem código** (ou com um código errado), a janela enumera as
  palavras-passe e os segredos a introduzir de novo à mão no detalhe do projeto,
  e os perfis não são recuperados.

Depois, o computador recuperado junta-se à cópia como mais um computador (ver
abaixo).

<a id="more"></a>

## Vários computadores

A cópia tem três partes:

- **definições do computador**: o nome do computador, a sua pasta de projetos,
  que projetos estão nele transferidos e a que projetos estão ligados os perfis
  do navegador. Só esse computador as escreve; os outros mostram delas só o nome
  e a hora;
- **definições partilhadas da app**: definições da app, modelos e perfis do
  navegador;
- **definições partilhadas dos projetos**: endereços e conjuntos permitidos,
  servidores remotos, nomes e valores dos segredos e a ligação à cópia do
  projeto, e o modelo do projeto com a versão aplicada. Assim, um projeto descarregado noutro computador recebe propostas das versões seguintes do modelo. Uma passagem para uma nova versão em curso pertence apenas ao computador onde começou.

As definições partilhadas são iguais em todos os seus computadores. A app lê-as
ao arrancar, depois a cada minuto e antes de cada escrita, e junta-as item a
item: se adicionar um endereço num computador e um modelo noutro, ficam os
dois. Quando o mesmo item muda em dois computadores, vale a alteração mais
recente e o outro computador mostra um aviso, por exemplo: «O item Aparência foi
alterado no computador Notebook. O seu valor (escuro) foi substituído.» Nas
palavras-passe e nos segredos o valor não é mostrado. Um item eliminado não
volta com o estado mais antigo de outro computador.

Um modelo de uma ligação é restaurado sem código de recuperação apenas com o seu zip; a janela pede então que cole de novo a ligação.

Os endereços permitidos e os servidores que chegam de outro computador valem de
imediato. A sincronização nunca transfere nem elimina projetos e não muda a
pasta de projetos. Um projeto que não está neste computador fica na cópia para
ser transferido.

Quando ativa a cópia noutro computador e já existe uma cópia, a app usa-a e
junta-lhe as definições do computador; nos itens que já estão na cópia, vale a
cópia. Para a cópia das palavras-passe, a app pede o código de recuperação
**existente** e não cria um novo. Em **Definições → Cópia das definições** vê
todos os computadores que guardam na cópia e quando o fizeram pela última vez.

<a id="turn-off"></a>

## Desativar e apagar o repositório

Em **Definições → Cópia das definições**, escolha **Desativar cópia**. A app
deixa de fazer cópia e esquece a chave das palavras-passe. O repositório no
GitHub fica, com o histórico, onde as palavras-passe continuam cifradas.

Para apagar o repositório no GitHub: abra o repositório `boxmybot-settings`
(eventualmente com número), **Settings** e, em baixo, **Danger zone → Delete
this repository**.

Desligar o GitHub suspende a cópia.
