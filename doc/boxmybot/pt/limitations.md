# Limitações e problemas conhecidos

As funções que ainda não existem nesta versão estão na
[lista do que ainda não funciona](capabilities.md#not-working-yet). Aqui está
aquilo com que deve contar no que já funciona.

<a id="security"></a>

## Segurança

- **Quem obtiver a chave privada do autor de um modelo pode publicar uma versão
  que a app aceita como autêntica.** O autor protege a chave e, em caso de fuga, publica
  o modelo de novo com um novo identificador.
- **A app não distingue programas da sua conta.** Qualquer programa que
  inicie no computador com a sua conta consegue chegar aos projetos através
  dela. Não o permita a programas em que não confia: não os execute.
- **No Linux, os projetos permitidos só estão separados entre si pela conta
  de utilizador do Linux.** Se um comando explorasse um erro do Linux e
  obtivesse direitos de administrador, veria todos os projetos permitidos e as
  pastas pessoais de todos os projetos no Linux, mesmo dos não permitidos. Os
  projetos que não permitiu ao agente não chegam ao Linux. Não chegaria a mais
  nada no computador.
- **A app não protege os ficheiros do projeto contra alterações.** O que o
  agente substituir ou apagar não pode ser revertido no BoxMyBot, a não ser
  que esteja no histórico do git. Coloque no projeto cópias, não os únicos
  originais, e guarde o trabalho em versões.

<a id="computer-and-installation"></a>

## Computador e instalação

- **Windows 10 só com atualizações de segurança alargadas (ESU) e no máximo
  até 12/10/2027.** Sem elas, o Windows 10 não recebe correções de segurança.
- **Os pacotes para Windows, Mac e Linux não têm assinatura digital.** O
  sistema não mostra um editor verificado e pode avisar ou bloquear a app na
  instalação; no Windows 11, sobretudo a função Smart App Control. O
  procedimento está na [instalação](installation.md#install-windows).
- **O instalador não deteta um processador de dois núcleos com quatro
  threads.** Um computador assim não cumpre os requisitos, mas o aviso não
  aparece. Verifique o número de núcleos.
- **Macs com processador Intel e sistemas anteriores ao macOS 15 não são
  suportados.** O sistema recusa a app com uma mensagem própria.
- **No Mac, a app não vê a proibição de iniciar ao entrar na sessão nas
  Definições do Sistema.** O interruptor nas Definições da app mostra-se
  ativo, mesmo que a app não inicie ao entrar na sessão.
- **No Mac, a app não deteta que a nova versão falhou após uma atualização.**
  Só repõe a versão anterior se a substituição ou o arranque falharem logo.
  Se a nova versão falhar só depois de iniciar, instale a app novamente com o
  comando das instruções.
- Se desativar o arranque da app no Gestor de Tarefas, a janela da app não o
  mostra.
- A pasta de projetos não pode estar num disco de rede.
- O aspeto «Do sistema» é aplicado quando a aplicação arranca. Se
  mudar o modo claro ou escuro do sistema enquanto ela corre, a janela só muda
  depois de a aplicação voltar a arrancar.

<a id="speed"></a>

## Velocidade

- **Os comandos são mais lentos do que diretamente no computador**, porque
  correm num computador virtual.
- **Sem virtualização rápida, o Linux corre no modo de software lento**,
  várias vezes mais devagar. No Windows, acelera-o a funcionalidade Windows
  Hypervisor Platform (botão **Acelerar**, vale depois de reiniciar o
  Windows); se a virtualização estiver desativada nas definições BIOS/UEFI, é
  preciso ativá-la aí. No Ubuntu sem KVM, o Linux fica no modo lento.
  No Windows 10 a virtualização rápida não funciona no isolamento da aplicação e o Linux corre aí sempre no modo lento.
- **No Windows, ler ficheiros grandes do projeto é mais lento**: a partir do Linux, cerca de 9 vezes mais lento do que diretamente no Windows (cerca de 45 MB/s); escrever, cerca de 1,5 vezes mais lento. A conversão de vídeo não é travada por isso, decide o processador; as operações sem conversão sobre ficheiros grandes (copiar, cortar) são. `git status` num projeto com milhares de ficheiros demora vários segundos no Windows.
- **Escrever muitos ficheiros pequenos no projeto é lento**, dezenas de
  milissegundos por ficheiro. O agente tem instruções para manter pacotes
  transferidos e ficheiros auxiliares na pasta pessoal do projeto, onde isto
  não acontece.
- **O primeiro arranque do Linux após a instalação pode demorar mais**,
  quando o antivírus verifica os ficheiros novos.
- O Linux desliga-se após 30 minutos sem trabalho e o comando seguinte espera
  um pouco pelo arranque. Comandos em segundo plano impedem que se desligue.
- **No Linux funciona no máximo um navegador de cada vez** (captura, janela ou
  navegador do agente). Outro projeto espera por ele no máximo 30 s e depois
  recebe a resposta para tentar daqui a pouco.

<a id="agent-work"></a>

## Trabalho do agente

- **Os comandos só têm internet para endereços permitidos.** Sem perguntar,
  só os pacotes de Python (PyPI) e do Debian. O GitHub e o npm têm de ser
  permitidos. A app termina de imediato uma ligação a um endereço não
  permitido e o agente é informado do motivo.
- **Os endereços são permitidos no detalhe do projeto** (clicando no projeto
  na janela), confirmando um pedido do agente ou escrevendo no ficheiro
  `projects.yaml`. O protocolo, a porta e as ligações bloqueadas estão no detalhe do projeto ao expandir **Detalhes**.
- **Um site do Linux só é visível neste computador.** O agente
  disponibiliza-o no endereço `http://localhost:<número>/`; não abre num
  telemóvel nem noutro computador da rede. A disponibilização termina quando
  o Linux ou o servidor são desligados; o agente volta a disponibilizá-lo no
  mesmo endereço.
- **Na pasta do projeto não se podem criar ligações para ficheiros**
  (symlinks). O agente usa uma cópia. A app recusa uma ligação existente que
  aponte para fora do projeto.
- **Não pode haver dois ficheiros que só difiram em maiúsculas/minúsculas**,
  por exemplo `Obrazek.png` e `obrazek.png`.
- **O comando `git init` no projeto falha**, tal como clonar um repositório
  externo para dentro dele. O git é ativado por uma ferramenta da app.
- **O autor das versões guardadas é `BoxMyBot user`,** a não ser que o agente
  indique nome e e-mail no comando. Não podem ser definidos de forma
  permanente no projeto.
- **Programas que acompanham alterações de ficheiros podem não detetar um
  ficheiro novo, apagado ou com nome alterado**, quando a alteração foi feita
  no Windows. O agente deve então reiniciá-los. Alterações ao conteúdo de um
  ficheiro são detetadas em menos de um segundo.
- **Quando o Linux é desligado, os comandos em segundo plano e a sua saída
  perdem-se.**
- **Os programas que o agente instalou desaparecem após uma atualização da
  app com um Linux novo.** Sobrevivem ao reinício do Linux; depois da
  atualização, o agente volta a pedi-los. As pastas pessoais dos projetos
  mantêm-se.
- **O complemento Navegador é transferido da internet** e ocupa cerca de
  750 MB. Sem internet não é possível instalá-lo.
- A espera máxima por um comando é de 200 segundos. Trabalhos mais longos
  devem correr em segundo plano.
- A app deteta em menos de um minuto uma pasta com nome alterado ou movida
  como em falta e propõe associá-la à nova pasta. Quem recusar fica com a
  pasta renomeada como um novo projeto, com a pasta pessoal vazia.
- Os ficheiros em `~/tmp` desaparecem quando o Linux é desligado, incluindo
  as saídas completas dos comandos.

