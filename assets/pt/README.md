![BoxMyBot](../media/banner.png)

[🇬🇧 English](../../README.md) · [🇨🇿 Čeština](../cs/README.md) · [🇩🇪 Deutsch](../de/README.md) · [🇫🇷 Français](../fr/README.md) · [🇪🇸 Español](../es/README.md) · [🇵🇱 Polski](../pl/README.md) · [🇮🇹 Italiano](../it/README.md) · 🇵🇹 **Português**

Instalação: [Windows](#install-windows) · [Mac](#install-macos) · [Linux](#install-linux) | [Site](https://boxmybot.com/pt/)

**Um ambiente único para quem quer trabalhar com IA, mas não é programador
nem administrador. Os chatbots usam-no para executar operações potencialmente
perigosas separadas do seu computador e dos seus dados, e só chegam aonde os deixar.**

✅ Funciona com OpenAI (ChatGPT/Codex) e Anthropic (Claude), nas versões para desktop<br>
✅ Funciona em Windows, Mac e Linux<br>
✅ Funciona mesmo com um utilizador normal, sem direitos de administrador<br>
✅ Procura aplicar as boas práticas de desenvolvimento de software:<br>
&emsp;&ensp;• um ambiente separado para cada projeto<br>
&emsp;&ensp;• versões no git<br>
&emsp;&ensp;• cópias de segurança no GitHub<br>
&emsp;&ensp;• palavras-passe no cofre de credenciais do sistema<br>
✅ Tem propriedades e limitações documentadas<br>
✅ Não muda os seus princípios com o tempo e, se mudar, avisa devidamente<br>
✅ Tem código-fonte aberto, por isso pode verificar por si como funciona

**Para que serve?**

O BoxMyBot nasceu quando quis dar formação em desenvolvimento de sites e precisei
para isso de 15 versões diferentes de instruções, para vários sistemas operativos
e fornecedores de IA. Agora basta instalar um chatbot para desktop e iniciar o
BoxMyBot. A partir daí, toda a formação decorre da mesma maneira para todos e não tenho
de andar de computador em computador a descobrir porque é que a um funciona e a outro não.

Para os participantes, o ambiente continua a funcionar depois de a formação terminar. E quando o computador
antigo deixar de servir ou tiverem de passar para um novo, conseguem restaurar
nele os projetos e as definições de forma relativamente simples a partir da cópia de segurança no GitHub.

**Para que não serve?**

❌ Não é adequado para utilizadores avançados, que têm opções de sandboxing melhores<br>
❌ Não é adequado para uma sandbox com mais desempenho; para isso, outra forma de virtualização é melhor<br>
❌ Não vigia o que o chatbot faz fora do BoxMyBot<br>
❌ Não protege contra ataques muito sofisticados<br>
❌ Não protege os ficheiros do projeto; o chatbot pode substituí-los ou apagá-los<br>
❌ Não protege das consequências das suas próprias decisões

**O que está planeado?**

🔜 Trabalho com vídeo (edição, legendas)<br>
🔜 Trabalho com fotografias e gráficos<br>
🔜 Trabalho com documentos Office (textos, folhas de cálculo, apresentações)<br>
🔜 Ligação a uma caixa de correio eletrónico<br>
🔜 Ligação a ferramentas de marketing (email marketing, redes sociais, visitas ao site)<br>
🔜 Tarefas periódicas que se executam sozinhas<br>
🔜 Suporte para mais chatbots (por exemplo, Google Gemini)<br>
🔜 Trabalho remoto: um chatbot web ligado ao BoxMyBot no seu computador

---

- [Descrição](#description)
- [Arquitetura](#architecture)
    - [Windows](#architecture-windows)
    - [Mac](#architecture-macos)
    - [Linux](#architecture-linux)
- [Instalação](#install)
    - [Windows](#install-windows)
    - [Mac](#install-macos)
    - [Linux](#install-linux)
    - [Verificação da origem do pacote](#verify-package)
    - [Quando o antivírus bloqueia a app](#antivirus)
    - [Desinstalação](#uninstall)
- [Desenvolvimento](#development)
    - [Build](#build)
    - [Execução e verificações](#run-and-check)
- [Licença](#license)

<a id="description"></a>

## Descrição

O BoxMyBot permite usar IA em segurança para programar, tratar dados e fazer
trabalho semelhante. O chatbot, a que daqui em diante chamamos agente, recebe apenas as pastas que escolher
e só os endereços da internet que permitir. Para qualquer outro, tem de pedir.
Executa os comandos num ambiente isolado.

<a id="your-part"></a>

### O que se espera de si

Para que o BoxMyBot o ajude e os seus dados fiquem seguros, precisa do seguinte da sua parte:

- **Ponha no projeto cópias, não os únicos originais, e vá guardando
  versões (git).** A app ajuda-o a guardar versões. Uma versão guardada pode
  sempre ser restaurada. O que criar depois da última versão guardada pode
  perder-se se o agente o substituir ou apagar. Isto aplica-se apenas à pasta
  a que lhe deu acesso; o resto do computador não é afetado.
- **Pense bem em que sítios deixa o agente entrar.** A app só lhe dá acesso
  ao que escolher, por isso escolha com cuidado. Se não tiver a certeza, peça
  aconselhamento.
- **Tenha em conta que o BoxMyBot só vigia o que o agente faz através dele.** O que
  o agente pode fazer fora disso define-se no próprio agente.

<a id="responsibility"></a>

### Quem é responsável pelo quê

Quando usa o BoxMyBot de acordo com as instruções, a app foi concebida para que o agente
não ultrapasse, por si só, os limites que ela vigia. Pelas consequências das suas próprias decisões é
responsável o utilizador: por exemplo, quando permite ao agente mais endereços da internet, o deixa
trabalhar fora da app, lhe adiciona outras extensões, trabalha com código de terceiros ou
executa ou abre algo que o agente criou.

O BoxMyBot é um projeto aberto que disponibilizamos gratuitamente. Fazemos o que podemos para
que funcione de forma fiável e segura, mas fornecemo-lo sem garantia. Os pormenores
estão na [licença](#license).

<a id="architecture"></a>

## Arquitetura

<a id="security-layers"></a>

### A segurança é como um ogre… perdão, como uma cebola

<img src="../media/security-layers.png" alt="Ogre com a inscrição «Layers!»" width="224">

A boa prática é montar a defesa contra ataques em camadas: quando uma falha,
outra pode travar o ataque. Por isso, o BoxMyBot segue estes princípios:

- **Manter as coisas separadas.** Os comandos do agente não correm diretamente no seu
  computador, mas à parte, numa máquina virtual com Linux. Cada projeto tem lá
  o seu próprio utilizador.
- **O que não é permitido é proibido.** O agente só chega aos projetos que lhe
  permitir, e os comandos só a endereços da internet permitidos. Sem pedir autorização, só
  estão disponíveis pacotes para Python e Debian.
- **Dar apenas os direitos estritamente necessários.** A app não precisa de direitos de administrador.
  Pode retirar ao agente o acesso a um projeto em qualquer momento, e ao fim de 7 dias sem uso expira sozinho.
- **Manter as palavras-passe à parte.** Ficam no cofre de credenciais do sistema; no Mac, num ficheiro
  cifrado com uma chave do Acesso às Chaves. Nunca estão no disco em forma legível.
- **Saber o que aconteceu.** A app regista o que o agente fez e o que lhe proibiu.
  Os registos ficam no seu computador e não contêm palavras-passe nem conteúdo de ficheiros.

<a id="architecture-windows"></a>

### Windows

![Camadas de isolamento no Windows: um computador com a minha conta, que contém a app para desktop ChatGPT / Claude e os meus dados. O ChatGPT / Claude está ligado ao BoxMyBot por MCP. Dentro do BoxMyBot, uma máquina virtual (QEMU) com Linux (Debian) corre no isolamento do Windows (AppContainer). O Linux oferece Python, uma shell, Git, ImageMagick, curl, jq e ferramentas padrão do Linux; o utilizador do projeto tem lá uma pasta do projeto e executa comandos que trabalham com ela. A pasta do projeto chega aos dados do projeto dentro dos meus dados através da firewall do BoxMyBot, e os comandos chegam à internet através da firewall. A pedido, o Linux oferece um complemento de navegador (Chromium). Ao lado da máquina virtual, o BoxMyBot oferece Git (GitHub) e cópia para servidores (SFTP, FTPS).](../media/isolation-layers-windows.pt.svg)

<a id="architecture-macos"></a>

### Mac

![Camadas de isolamento no Mac: um computador com a minha conta, que contém a app para desktop ChatGPT / Claude e os meus dados. O ChatGPT / Claude está ligado ao BoxMyBot por MCP. Dentro do BoxMyBot corre uma máquina virtual (Virtualization.framework) com Linux (Debian). O Linux oferece Python, uma shell, Git, ImageMagick, curl, jq e ferramentas padrão do Linux; o utilizador do projeto tem lá uma pasta do projeto e executa comandos que trabalham com ela. A pasta do projeto chega aos dados do projeto dentro dos meus dados através da firewall do BoxMyBot, e os comandos chegam à internet através da firewall. A pedido, o Linux oferece um complemento de navegador (Chromium). Ao lado da máquina virtual, o BoxMyBot oferece Git (GitHub) e cópia para servidores (SFTP, FTPS).](../media/isolation-layers-macos.pt.svg)

<a id="architecture-linux"></a>

### Linux

![Camadas de isolamento no Linux: um computador com a minha conta, que contém a app para desktop ChatGPT / Claude e os meus dados. O ChatGPT / Claude está ligado ao BoxMyBot por MCP. Dentro do BoxMyBot, uma máquina virtual (QEMU, KVM) com Linux (Debian) corre no isolamento do Linux (Landlock, seccomp). O Linux oferece Python, uma shell, Git, ImageMagick, curl, jq e ferramentas padrão do Linux; o utilizador do projeto tem lá uma pasta do projeto e executa comandos que trabalham com ela. A pasta do projeto chega aos dados do projeto dentro dos meus dados através da firewall do BoxMyBot, e os comandos chegam à internet através da firewall. A pedido, o Linux oferece um complemento de navegador (Chromium). Ao lado da máquina virtual, o BoxMyBot oferece Git (GitHub) e cópia para servidores (SFTP, FTPS).](../media/isolation-layers-linux.pt.svg)

<a id="install"></a>

## Instalação

Não precisa de descobrir sozinho se o seu computador cumpre os requisitos. O comando
de instalação verifica-o antes de descarregar a app. Se algo não cumprir,
indica o quê e pergunta se quer continuar. Num sistema ou processador não suportado
não é possível continuar.

Se a instalação falhar, mostra o passo e o código do erro, por exemplo «passo download-package,
código download-failed». Copie-os e envie-nos para podpora@naseapka.cz.

<a id="install-windows"></a>

### Instalação no Windows

Abra o PowerShell e execute:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

Requisitos: Windows 10 (compilação 17763 ou posterior) ou 11 em x86-64,
Windows 11 em ARM; 8 GB de memória e 4 processadores lógicos.

A instalação não precisa de direitos de administrador e a app fica no menu Iniciar.

Nem o instalador nem o programa estão assinados digitalmente, por isso o Windows pode mostrar a janela azul «O Windows protegeu o seu computador». Nesse caso, clique em **Mais informações** e depois em **Executar mesmo assim**. Se a app for bloqueada pelo Smart App Control, não é possível abrir uma exceção para um único programa. Não o desative e escreva-nos para podpora@naseapka.cz.

O **Windows 10** só é suportado com as atualizações de segurança alargadas
(ESU) ativadas e, no máximo, até 12/10/2027. Como ativar as ESU é explicado
pela [Microsoft](https://learn.microsoft.com/windows/whats-new/extended-security-updates).

<a id="install-macos"></a>

### Instalação no Mac

Abra o Terminal e execute:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Requisitos: Mac com processador Apple, macOS 15 ou posterior; 8 GB de memória
e 4 processadores lógicos. A app instala-se em `~/Applications` sem palavra-passe
de administrador.

Se o macOS bloquear a app, abra **Definições do Sistema → Privacidade e Segurança**, procure em baixo a mensagem sobre esta app e clique em **Abrir Mesmo Assim**. O Mac pode pedir a palavra-passe de administrador. Se isso não ajudar, escreva-nos para podpora@naseapka.cz.

<a id="install-linux"></a>

### Instalação no Linux

Abra um terminal e execute:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Requisitos: Linux em x86-64; 8 GB de memória e 4 processadores lógicos. Verificamo-lo
no Ubuntu 26.04 LTS. Noutras distribuições e versões pode funcionar também, mas
não o garantimos. Se o quiser usar noutro sistema
ou nos quiser ajudar com a verificação, diga-nos. A app instala-se em `~/.local/lib/boxmybot/` sem
direitos de administrador e aparece na lista de aplicações.

<a id="verify-package"></a>

### Verificação da origem do pacote

Para cada pacote, o GitHub publica uma atestação de que foi criado a partir do código-fonte
público da app. Pode verificar um pacote descarregado com a ferramenta [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify <ficheiro> --repo NaseApka/app-naseapka-boxmybot
```

<a id="antivirus"></a>

### Quando o antivírus bloqueia a app

Não desative o antivírus. Permita nele apenas a pasta do BoxMyBot, e só depois de verificar que
o ficheiro é mesmo nosso. Uma IA pode orientá-lo se lhe enviar este texto. Preencha
os dados entre parênteses:

> Instalei o programa BoxMyBot da empresa NašeApka, versão (preencher), na
> pasta (preencher). O meu antivírus (preencher o nome) está a bloquear o ficheiro (preencher).
> As impressões digitais SHA-256 de todos os ficheiros estão na descrição da versão em
> https://github.com/NaseApka/app-naseapka-boxmybot/releases. Diz-me passo a
> passo como verificar primeiro se o ficheiro no meu disco tem a mesma impressão digital que na versão
> correspondente à minha. Só se coincidir, aconselha-me como permitir no antivírus apenas a
> pasta do BoxMyBot e como comunicar ao fabricante do antivírus um falso positivo. Não
> quero desativar o antivírus.

A pasta é `%LOCALAPPDATA%\Programs\boxmybot` no Windows,
`~/Applications/boxmybot.app` no Mac e `~/.local/lib/boxmybot/` no Linux.

<a id="uninstall"></a>

### Desinstalação

- **Windows:** Definições → Aplicações → Aplicações instaladas (no Windows 10,
  **Aplicações e funcionalidades**), encontre o BoxMyBot e escolha **Desinstalar**.
- **Mac e Linux:** nas definições da app, clique em **Desinstalar BoxMyBot**.
  No Mac, não basta mover a app para o Lixo; no computador
  ficariam os dados e as credenciais.

As credenciais e os segredos guardados são sempre apagados. As definições e os dados da app
só são apagados se assinalar essa opção na desinstalação. As pastas com os seus projetos
ficam sempre.

Remova você mesmo a ligação ao agente:

- **Anthropic (Claude):** nas definições da aplicação, abra as extensões e remova o BoxMyBot.
- **OpenAI (ChatGPT/Codex):** no ficheiro `config.toml` (no Windows
  `%USERPROFILE%\.codex\`, no Mac e no Linux `~/.codex/`), apague a parte `mcp_servers` que pertence ao BoxMyBot.

<a id="development"></a>

## Desenvolvimento

A app inteira foi escrita com a ajuda de IA. As pessoas decidem o que ela deve fazer e verificam o resultado.

<a id="build"></a>

### Build

```sh
make dev          # dist/boxmybot-<versão>-x86_64-linux/, build rápido
make windows-dev  # dist/boxmybot-<versão>-x86_64-windows/, build rápido

# Para uma versão, no GitHub em release.yml (não localmente):
make linux     # dist/boxmybot-<versão>-x86_64-linux.tar.xz
make windows   # dist/boxmybot-<versão>-x86_64-windows.zip
               # e o instalador …-windows-setup.exe
```

Os binários prontos estão em `dist/`, na raiz do repositório (ignorado pelo git). A versão é
`version` de `Cargo.toml`.

<a id="run-and-check"></a>

### Execução e verificações

```sh
cargo run
make check                    # textos, formato, clippy, testes
python3 scripts/check_docs.py
python3 scripts/check_reqvis.py
```

<a id="license"></a>

## Licença

A app é software livre sob a licença GNU GPL versão 3 ou posterior (GPL-3.0-or-later); o texto completo está em `LICENSE`.
