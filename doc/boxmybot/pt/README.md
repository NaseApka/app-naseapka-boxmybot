# BoxMyBot

Versão da app: 0.1.1

O BoxMyBot deixa um agente de inteligência artificial, por exemplo o Claude ou o
ChatGPT/Codex, aceder só a uma pasta do seu computador. Os comandos do agente
correm à parte, num pequeno Linux.

A documentação descreve o que a app faz realmente nesta versão. O que está
planeado, mas ainda não pode ser usado, está marcado com **Ainda não funciona**.

> **Estado desta versão:** a app está em desenvolvimento. Não foi testada por
> completo num computador real com Windows nem num Mac limpo.

<a id="contents"></a>

## Onde encontrar o quê

- [Visão geral das funções](features.md)
- [O que a app faz e não faz](capabilities.md)
- [Instalação e desinstalação](installation.md)
- [Conta separada do computador](separate-account.md)
- [Ligação ao Claude e ao Codex](connecting-agents.md)
- [Modelos de projeto](project-templates.md)
- [Cópia das definições e das palavras-passe](settings-backup.md)
- [Interface MCP: todas as ferramentas e tarefas típicas](mcp-interface.md)
- [Limitações e problemas conhecidos](limitations.md)

<a id="problem"></a>

## Que problema a app resolve

Um agente, como o Claude ou o Codex, é útil sobretudo quando pode trabalhar
com os seus ficheiros e executar programas. Num computador comum com Windows
ou Mac, isso significa dar-lhe acesso ao computador inteiro: documentos,
fotos, palavras-passe em ficheiros e definições do sistema. Basta uma
instrução mal entendida para causar danos longe daquilo em que estava a
trabalhar.

O BoxMyBot dá ao agente só o que ele precisa para trabalhar: **uma pasta**
escolhida por si e **um pequeno Linux separado**, onde executa comandos. O
resto do computador não é visível através da app.

<a id="who-it-is-for"></a>

## Para quem é

Para quem quer trabalhar com um agente nos seus próprios ficheiros sem lhe
abrir o computador inteiro. Não precisa de ser programador nem de conhecer
Linux; quem executa os comandos é o agente. A app não está ligada a um curso
nem a um tipo de trabalho.

<a id="comparison"></a>

## O que muda no trabalho

| | Agente diretamente no computador | Agente com BoxMyBot |
|---|---|---|
| Ficheiros | conforme a configuração, até o computador inteiro | só as subpastas da pasta que escolheu |
| Comandos | correm diretamente no Windows ou no Mac | correm num Linux separado |
| Ferramentas como Python | instalam-se no computador | já estão no Linux |
| Internet para comandos | sem limites | só endereços permitidos |
| Velocidade | total | os comandos são visivelmente mais lentos |

O BoxMyBot só controla o que o agente faz através dele. O que mais o agente
pode fazer define-se no próprio agente.

<a id="glossary"></a>

## Glossário

- **Agente** — programa de inteligência artificial que executa passos por si:
  Claude, ChatGPT/Codex e semelhantes.
- **MCP** — forma combinada de um agente usar outros programas. O BoxMyBot é
  um desses programas e oferece as suas ferramentas ao agente.
- **Ferramenta** — uma coisa que o agente pode pedir à app, por exemplo ler um
  ficheiro.
- **Pasta de projetos** — a pasta que escolhe no primeiro arranque.
- **Projeto** — cada pasta diretamente dentro da pasta de projetos.
- **Linux** — pequeno sistema que corre dentro da app. O agente executa nele
  os comandos.
- **Pasta pessoal do projeto** — espaço no Linux para coisas auxiliares do
  projeto. Os seus ficheiros não estão lá.
- **Comando em segundo plano** — comando que continua a correr enquanto o
  agente faz outra coisa, por exemplo um servidor web.
- **Git** — programa que guarda versões dos ficheiros, para poder voltar atrás.
