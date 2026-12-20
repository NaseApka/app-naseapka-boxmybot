# Visão geral das funções

Tudo o que encontra no BoxMyBot, num só lugar: o que cada função faz, para que
serve e como se usa. Os detalhes estão nas instruções indicadas.

<a id="basics"></a>

## Base: projetos, agente e Linux

- **Pasta de projetos.** No primeiro arranque escolhe uma pasta; a
  predefinida é `BoxMyBot` na sua pasta pessoal. Cada subpasta é um
  **projeto**. O agente só trabalha com os ficheiros do projeto que permitir.
  A pasta pode ser mudada com o botão **Alterar** na janela principal e aberta
  com o botão **Abrir pasta**.
- **Ligação ao agente.** O Claude ou o ChatGPT/Codex ligam-se à app através
  da interface MCP. O botão **Ligar agente** na janela principal mostra o
  procedimento ([Ligação ao Claude e ao Codex](connecting-agents.md)). A lista
  **Agentes** mostra quem se ligou e quando foi a última vez.
- **Permissão do projeto.** Quando o agente quer trabalhar pela primeira vez
  com um projeto, aparece no topo da janela um pedido com os botões
  **Permitir** e **Recusar**. Os projetos permitidos estão na lista **Projetos
  permitidos**; o botão **Remover** retira o acesso ao agente. O agente também
  pode criar um projeto, sempre com a sua permissão.
- **Linux separado.** Os comandos do agente correm num pequeno Linux dentro
  da app, não no seu sistema. Inicia sozinho com o primeiro comando e
  desliga-se após algum tempo sem atividade. O estado aparece em cada projeto;
  o botão **Desligar o Linux** desliga-o de imediato. A janela mostra quanto
  espaço ocupa o disco do Linux.
- **O que o agente pode fazer através da app:** ler e editar ficheiros do
  projeto, procurar neles, executar comandos e programas em segundo plano,
  instalar programas no Linux, iniciar um servidor web e fazer uma captura da
  página, guardar alterações e versões, transferir ficheiros para servidores
  remotos. A descrição completa está na [Interface MCP](mcp-interface.md); o
  que a app não garante, em [O que a app faz e não faz](capabilities.md).

<a id="main-window"></a>

## Janela principal

- **Parar o trabalho** (botão vermelho no topo, também no menu do ícone):
  termina de imediato todos os comandos, transferências e envios para o
  GitHub e desliga o Linux. O agente não pode fazer nada até carregar em
  **Continuar**; isto vale também depois de reiniciar a app. A janela mostra o
  que foi interrompido. Com o trabalho parado, não é possível executar a
  verificação “tudo funciona”.
- **Pedidos do agente** no topo da janela: um projeto, um endereço na
  internet, ativar a cópia de segurança, um servidor remoto e definições de um
  modelo. Cada um pode ser permitido ou recusado.
- **Erros com conselhos**: quando algo deixa de funcionar (o Linux termina
  inesperadamente ou não responde, o mesmo erro repete-se), a janela avisa e
  propõe uma verificação.
- **Projetos**: em cada um vê se o agente está a trabalhar ou quando trabalhou
  pela última vez, o estado do Linux, os comandos em segundo plano e um aviso
  de cópia não enviada. Clicando no nome, abre o detalhe do projeto. Uma pasta
  em falta aparece a vermelho, com os botões **Escolher outra pasta…** e
  **Apagar dados**.
- **Modelos de projeto**: **Adicionar modelo…** (ou arrastar um zip para a
  janela), **Novo projeto a partir de modelo**, remover um modelo
  ([Modelos de projeto](project-templates.md)).
- **Verificar se tudo funciona**: testa passo a passo o Linux, os ficheiros,
  um comando, o servidor web, a internet, um endereço permitido e um não
  permitido, o seu navegador e a ligação ao agente. Em caso de erro, aconselha
  e oferece **Copiar** um texto para a IA. O mesmo pode ser executado com o
  comando `boxmybot --test`.
- **Cópia no GitHub**: ligar a conta GitHub, transferir projetos do GitHub
  (**Transferir projetos do GitHub**) e desligar.
- **Definições** e **Sobre a app** (versão e novidades).

<a id="project-detail"></a>

## Detalhe do projeto

- **Endereços permitidos**: a que endereços na internet o projeto pode
  aceder além da lista predefinida. Pode adicionar ou remover endereços; os
  **conjuntos de endereços** (p. ex. GitHub ou npm) adicionam-se com um
  clique. No modo avançado aparecem também o protocolo, a porta e a lista de
  ligações bloqueadas, que podem ser permitidas marcando-as.
- **Alterações e versões**: o agente trabalha em alterações com nome e guarda
  estados. Uma alteração pode ser **Aceitar**, **Adiar** ou **Descartar**; os
  ficheiros, **Voltar a um estado anterior**; e há **Criar versão**. Um projeto
  sem git mostra um aviso e o botão **Ativar o git**.
- **Cópia**: ativar e desativar a cópia de segurança do projeto num
  repositório privado no GitHub, hora da última cópia e ficheiros que não
  entram na cópia.
- **Servidores remotos**: adicionar um servidor (SFTP ou FTPS), confirmar um
  servidor sugerido pelo agente, **Testar ligação**. As palavras-passe ficam
  no computador; o agente não as vê.
- **Endereços disponibilizados**: sites que o agente iniciou no Linux e
  disponibilizou no seu navegador, com os botões **Abrir** e **Desligar**.
- **Segredos**: palavras-passe e chaves que os comandos do agente recebem
  como variáveis de ambiente. O agente pode obtê-los, por isso guarde só dados
  com permissões limitadas.
- **Espaço no Linux**: quanto ocupa a pasta pessoal do projeto no Linux.
- **Permissões dos agentes**: quem tem acesso ao projeto, com o botão
  **Remover**.
- **Texto para as instruções do projeto**: texto opcional para o Claude ou o
  Codex, com o botão Copiar; assim o agente sabe que deve trabalhar através
  do BoxMyBot.
- **Repor ambiente** (apaga a pasta pessoal do projeto no Linux; os ficheiros
  do projeto ficam) e **Apagar projeto**.

<a id="settings"></a>

## Definições

- **Aspeto** (claro, escuro, do sistema) e **Modo da janela**: principiante
  oculta detalhes técnicos, avançado mostra-os.
- **Iniciar ao entrar na sessão**: ativo desde a instalação, para o agente se
  poder ligar a qualquer momento.
- **Procurar atualizações.** Instalação automática da nova versão: **Ainda
  não funciona**; a nova versão instala-se com o comando das
  [instruções](installation.md).
- **Memória para o Linux**: no máximo metade da memória do computador; tem
  efeito no próximo arranque do Linux.
- **Cópia das definições** e **Cópia das palavras-passe**: definições,
  projetos e palavras-passe no GitHub ([Cópia das definições e das
  palavras-passe](settings-backup.md)).
- **Registos**: o que a app fez; **Ver conteúdo** e **Guardar em ficheiro**
  para o suporte ou a sua IA. Não contêm palavras-passe nem conteúdo de
  ficheiros ([Instalação e desinstalação](installation.md)).
- No Linux, **Desinstalar o BoxMyBot**.

<a id="tray"></a>

## Ícone na área de notificação

A app corre em segundo plano mesmo com a janela fechada. O ícone mostra o
estado (tudo bem, algo não funciona, trabalho parado, há um pedido à sua
espera) e o número de agentes ligados. Menu: **Abrir**, **Parar o trabalho** /
**Continuar**, **Desligar o Linux**, **Sair**. Um novo pedido, um erro ou uma
nova versão chegam como notificação do sistema.

<a id="first-start"></a>

## Ecrã inicial e conta separada

No primeiro arranque, a app pergunta se a quer usar nesta conta do computador
ou numa conta separada. Ao continuar, aceita a licença (**Mostrar
licença**). A opção **Quero uma conta separada** prepara um texto para a IA,
que o guia na criação da conta ([Conta separada do
computador](separate-account.md)).
