# O que a app faz e não faz

<a id="what-it-does"></a>

## O que faz

- No primeiro arranque, propõe escolher a pasta de projetos e mostra antes
  que subpastas vão passar a ser projetos. A pasta pode ser alterada depois.
- Na janela, lista os projetos e os agentes que se ligaram, com a hora da
  última ligação.
- O agente só trabalha nos projetos que permitir. Pede ele próprio o projeto
  (ou a criação de um novo) e o utilizador permite ou recusa o pedido na
  janela. As permissões aparecem na janela e podem ser removidas a qualquer
  momento; ao fim de 7 dias sem trabalho expiram sozinhas.
- Num projeto permitido, deixa o agente ler, escrever, editar e procurar
  ficheiros.
- O botão **Parar o trabalho** na janela ou no menu do ícone termina de
  imediato tudo o que os agentes estão a fazer e desliga o Linux. Os agentes
  não iniciam nada até carregar em **Continuar**.
- Executa os comandos do agente num Linux separado (Debian). Inclui Python, uv (gestão
  de ambientes Python), git, curl, ripgrep, jq, xmlstarlet, ImageMagick
  (converter, reduzir e rodar imagens, incluindo HEIC, JPEG, PNG e WebP),
  exiftool e as ferramentas habituais de Linux. O agente pode instalar mais
  programas do Debian.
- Inicia a pedido um comando em segundo plano, por exemplo um servidor web, e
  permite ler a sua saída e pará-lo.
- Ativa o git no projeto para guardar versões. As alterações e versões também
  aparecem no detalhe do projeto.
- Abre a página do servidor do projeto num navegador sem janela, faz uma
  captura para computador ou telemóvel e deteta erros na página. O navegador
  (Chromium) não faz parte da instalação: é o complemento **Navegador**, que a
  app instala quando o agente precisar dele pela primeira vez e o permitir.
- Faz cópia de segurança dos projetos em repositórios privados no seu GitHub,
  transfere-os noutro computador e faz também cópia das definições da app.
- Se a pasta de um projeto desaparecer (mudança de nome, mudança de sítio ou
  eliminação), mostra um aviso em menos de um minuto. Propõe logo a pasta com
  o novo nome: os dados, a pasta pessoal no Linux e as permissões dos agentes
  passam para ela. Pode escolher outra pasta ou confirmar que apagou a pasta, e
  a app apaga também os dados do projeto.
- Mostra quanto espaço ocupa no computador o disco do Linux e, no detalhe do
  projeto, a sua pasta pessoal. O espaço libertado no Linux é devolvido ao
  computador, no máximo quando o Linux é desligado.
- No detalhe do projeto pode guardar segredos (palavra-passe, chave de um
  serviço). Os comandos do projeto recebem-nos como variável de ambiente com o
  mesmo nome; na saída que o agente vê, o valor é substituído por `***`. O
  valor fica só no Gestor de Credenciais do Windows, não nos ficheiros da app
  nem na pasta do projeto.
- Trabalha com ficheiros num servidor remoto do projeto (SFTP ou FTPS com
  cifra): lista, transfere, carrega e sincroniza pastas. O servidor
  configura-se no detalhe do projeto (o agente pode sugeri-lo sem
  palavra-passe); escolhe o que o agente pode fazer e confirma a impressão
  digital do servidor. A sincronização nunca apaga ficheiros que não tenham
  sido carregados pela app.
- No detalhe do projeto, após confirmação, repõe o ambiente (apaga a pasta
  pessoal no Linux) ou apaga o projeto: a pasta vai para o lixo e os dados do
  projeto na app são apagados.
- Modelos de projeto: adiciona um ficheiro zip e cria a partir dele um projeto na janela ou a pedido do agente. O projeto recebe o conteúdo do zip e git; um modelo com o mesmo nome substitui o anterior.
- O agente guarda o trabalho em curso como alterações, aceita-as, volta a
  estados anteriores e, quando lhe pedir, cria versões, tudo só neste
  computador.
- No primeiro arranque mostra as boas-vindas e uma nota sobre a licença; até
  carregar em **Continuar**, nenhum agente se liga.
- O botão “Verificar se tudo funciona” (ou `--test` na linha de comandos)
  verifica o Linux, os ficheiros, os comandos, o servidor web, a internet, os
  endereços permitidos e não permitidos, o navegador habitual e a ligação do
  agente. Em caso de erro, diz o que fazer e oferece um texto para a IA sem
  nomes, segredos nem conteúdo de ficheiros.
- Continua a correr como ícone junto ao relógio, mesmo depois de fechar a
  janela.

<a id="guarantees"></a>

## Com o que pode contar

- **Através da app, o agente só chega aos projetos que permitir.** Sem
  permissão, só fica a saber os nomes. Um caminho para fora da pasta do
  projeto dá erro, mesmo que passe por uma ligação para outra pasta.
- **Os comandos correm à parte.** O Linux não tem placa de rede e só vê os
  ficheiros do computador que a app lhe entrega: as pastas dos projetos
  permitidos em que o agente está a trabalhar.
  Se a separação não puder ser garantida, o Linux não inicia. O complemento
  Navegador também corre só no Linux, na rede do projeto e com um utilizador
  próprio, nunca diretamente no computador.
- **Os comandos só chegam a endereços permitidos.** Sem perguntar, só aos
  pacotes de Python e do Debian. Cada endereço adicional é permitido por si,
  para um projeto: domínio, protocolo (por exemplo `https` ou `ssh`) e porta.
  O agente pode pedi-lo; só uma pessoa na janela da app o pode permitir. Os
  comandos não chegam à rede local nem a este computador, a menos que indique
  um endereço da rede local pelo nome exato.
- **O agente não altera ficheiros com base nos quais os programas do
  computador executam comandos por si.** Trata-se de definições de agentes e
  editores e de parte das definições do git. Pode lê-los. A lista está na
  [interface MCP](mcp-interface.md).
- **O agente não obtém os segredos através da app,** mas os seus comandos
  recebem-nos, por isso o agente pode mostrá-los de propósito de outra forma
  (por exemplo, num ficheiro). Guarde só dados com permissões limitadas,
  fáceis de invalidar.
- **A app não escreve nas definições do Claude nem do Codex.**
- **Só se podem ligar programas que iniciou neste computador com a sua
  conta.** Não é possível ligar-se a partir da internet, da rede local nem de
  outra conta.

<a id="not-working-yet"></a>

## O que ainda não funciona

Estas partes estão planeadas, mas nesta versão **ainda não funcionam**:

- versão para Ubuntu: está preparada, mas ainda não foi testada num computador real.

<a id="not-guaranteed"></a>

## O que não faz nem garante

- **Não controla o agente fora de si.** O Claude e o Codex conseguem ler
  ficheiros e executar comandos também por conta própria. O que podem fazer
  define-se no próprio agente.
  O mesmo vale para outras extensões e servidores MCP que acrescente ao agente.
- **Não controla o que o agente escreve no projeto.** Dentro do projeto, o
  agente pode alterar e apagar ficheiros e a app não faz cópia deles. Faça
  cópia das pastas importantes ou use git.
- **Não se responsabiliza por ficheiros que o utilizador executa ou abre.** Um
  programa criado pelo agente ou obtido noutro lado corre no Windows, depois
  de iniciado, já sem proteção.
- **Não verifica se o trabalho do agente está correto.** Reveja sempre o
  resultado.
- Não funciona em Macs com processador Intel e isso não está planeado.
- Os pacotes para Windows, Mac e Linux não têm assinatura digital; o sistema
  não mostra um editor verificado.

<a id="responsibility"></a>

### Quem responde pelo quê

A app protege os limites descritos acima, se a usar conforme as instruções.
Pelas consequências das suas próprias decisões responde o utilizador: por
exemplo, se deixar o agente trabalhar fora da app, lhe acrescentar outras
extensões, trabalhar com código de terceiros ou executar o que o agente criou.
