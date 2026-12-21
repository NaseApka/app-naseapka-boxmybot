# Limitações e problemas conhecidos

As funções que ainda não existem nesta versão estão na
[lista do que ainda não funciona](capabilities.md#not-working-yet). Aqui está
aquilo com que deve contar no que já funciona.

<a id="security"></a>

## Segurança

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

<a id="speed"></a>

## Velocidade

- **Os comandos são mais lentos do que diretamente no computador**, porque o
  Linux corre num emulador por software.
- **Escrever muitos ficheiros pequenos no projeto é lento**, dezenas de
  milissegundos por ficheiro. O agente tem instruções para manter pacotes
  transferidos e ficheiros auxiliares na pasta pessoal do projeto, onde isto
  não acontece.
- **O primeiro arranque do Linux após a instalação pode demorar mais**,
  quando o antivírus verifica os ficheiros novos.
- O Linux desliga-se após 30 minutos sem trabalho e o comando seguinte espera
  um pouco pelo arranque. Comandos em segundo plano impedem que se desligue.

<a id="agent-work"></a>

## Trabalho do agente

- **Os comandos só têm internet para endereços permitidos.** Sem perguntar,
  só os pacotes de Python (PyPI) e Alpine Linux. O GitHub e o npm têm de ser
  permitidos. A app termina de imediato uma ligação a um endereço não
  permitido e o agente é informado do motivo.
- **Os endereços são permitidos no detalhe do projeto** (clicando no projeto
  na janela), confirmando um pedido do agente ou escrevendo no ficheiro
  `projects.yaml`. O protocolo, a porta e as ligações bloqueadas só aparecem no
  modo avançado da janela (Definições).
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
- A espera máxima por um comando é de 200 segundos. Trabalhos mais longos
  devem correr em segundo plano.
- A app deteta em menos de um minuto uma pasta com nome alterado ou movida
  como em falta e propõe associá-la à nova pasta. Quem recusar fica com a
  pasta renomeada como um novo projeto, com a pasta pessoal vazia.
- Os ficheiros em `~/tmp` desaparecem quando o Linux é desligado, incluindo
  as saídas completas dos comandos.

