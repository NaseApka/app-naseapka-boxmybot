# Ligação ao Claude e ao Codex

As instruções estão na própria app: na janela principal, carregue em **Ligar
agente**. No primeiro arranque abrem-se sozinhas, logo depois de escolher a
pasta de projetos.

O BoxMyBot só controla o que o agente faz através dele. O que mais o agente
pode fazer define-se no próprio agente.

<a id="project-access"></a>

## Permissão do projeto

No início do chat, o agente pede o projeto com que quer trabalhar, ou a
criação de um novo. Na janela do BoxMyBot aparece o pedido com a justificação
e o utilizador permite-o ou recusa-o. As permissões estão na janela, na secção
**Projetos permitidos**, e podem ser removidas a qualquer momento.

O agente pode também perguntar se pode usar as próprias ferramentas do
BoxMyBot; permita-as.

<a id="claude"></a>

## Claude

Vale para a app Claude Desktop, para o chat e para o separador Code. As
instruções não cobrem o Claude Code no terminal.

1. Carregue em **Ligar agente**, escolha Claude e continue.
2. Carregue em **Guardar extensão**. A app guarda `boxmybot.mcpb` nas
   Transferências e mostra-o. Não abra o ficheiro; instale-o no Claude:
   em baixo à esquerda clique no seu nome, depois **Settings**, **Desktop app**,
   **Extensions**, **Advanced settings**, **Install extension**, escolha o
   ficheiro, clique em **Preview**, **Install** e confirme de novo **Install**.
3. Feche completamente o Claude e inicie-o novamente.

Uma extensão preparada num sistema não funciona noutro.

<a id="codex"></a>

## ChatGPT/Codex

1. Carregue em **Ligar agente**, escolha ChatGPT/Codex e continue.
2. Prima **Copiar** e depois **Abrir ficheiro**. Cole o bloco copiado no fim
   do ficheiro e guarde; se o ficheiro não existir, o Bloco de Notas oferece-se
   para o criar, escolha **Sim**. O bloco contém apenas a ligação ao BoxMyBot;
   as outras opções ficam. A aplicação não escreve no ficheiro por si.
3. Feche completamente o Codex e inicie-o novamente.

O ficheiro de definições é `%USERPROFILE%\.codex\config.toml`; no Mac e no
Linux, `~/.codex/config.toml`.

A aplicação apenas lê o ficheiro. Se a ligação já estiver correta, a janela diz
**Já está configurado**. Se for diferente, a janela mostra só a tabela
`[mcp_servers.boxmybot]` com as diferenças assinaladas e um bloco corrigido para a
substituir. Se o ficheiro não for válido, a janela mostra a linha do erro.

<a id="tool-approval"></a>

## Permitir ferramentas

O agente pode perguntar se pode usar uma ferramenta do BoxMyBot. É normal;
permita as ferramentas do BoxMyBot.

<a id="project-instructions"></a>

## Texto para as instruções do projeto (opcional)

No detalhe do projeto, na janela do BoxMyBot, há um texto curto “Neste projeto
trabalha através do BoxMyBot, projeto …” com o botão **Copiar**. Se o colar
nas instruções do projeto no Claude ou no ChatGPT, num novo chat sugere ao
agente que peça o projeto e trabalhe através da app. O texto só aconselha, não
obriga a nada e não substitui a permissão do projeto. A app funciona sem ele.

<a id="check-connection"></a>

## Verificar a ligação

A janela das instruções mostra sozinha **Ligado** assim que o agente responde.
Também pode testar assim:

1. O BoxMyBot tem de estar a correr; o ícone está junto ao relógio.
2. Peça ao agente: “Lista os meus projetos no BoxMyBot.”
3. Responde com a lista dos seus projetos. Na janela da app, na secção
   **Agentes**, aparece o nome dele e a hora da última ligação.

O primeiro comando demora mais, porque a app ainda está a iniciar o Linux,
normalmente 10 a 25 segundos. Da primeira vez após a instalação pode demorar
mais de meio minuto, porque o antivírus verifica os ficheiros novos; o agente
recebe então a mensagem de que o Linux ainda está a iniciar e repete o
comando. Não é um erro.

<a id="troubleshooting"></a>

## Se o agente não se ligar

| O que vê | O que fazer |
|---|---|
| O agente diz “BoxMyBot não está a correr” | inicie o BoxMyBot a partir do menu Iniciar e tente novamente |
| O agente não sabe nada do BoxMyBot | feche completamente o agente, também no ícone junto ao relógio, e inicie-o novamente; depois verifique a ligação nas definições dele |
| “A ligação a BoxMyBot foi interrompida” | o último passo pode ter sido executado; peça ao agente que verifique primeiro o resultado |
| “O conector … não pode ser usado com esta versão da app …” | prepare a ligação novamente para a nova versão da app |
| “A nova versão da app não continua a sessão original” | reinicie o agente |
| O agente não vê nenhum projeto | na janela da app, verifique a pasta de projetos; um projeto é uma subpasta direta dela |

<a id="disconnect"></a>

## Remover a ligação

- **Claude:** nas definições da app, abra as extensões e remova o BoxMyBot.
- **Codex:** no ficheiro `config.toml`, apague a secção `mcp_servers` que
  pertence ao BoxMyBot.
