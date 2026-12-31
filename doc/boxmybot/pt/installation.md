# Instalação e desinstalação

A app instala-se com um único comando. Primeiro verifica se o computador
cumpre os requisitos e só depois transfere a app. Não são precisos direitos de
administrador. Os comandos só funcionam depois da primeira versão da app.

<a id="install"></a>

## Instalação por sistema

- [Windows](#install-windows)
- [Mac](#install-macos)
- [Linux](#install-linux)

Se a instalação falhar: [o que fazer](#install-failed).

<a id="install-failed"></a>

## Quando a instalação falha

A mensagem no fim indica o passo e o código, por exemplo “passo download-package,
código download-failed”. A versão atual da app, se a tiver, mantém-se. Verifique
a ligação à internet e tente o comando novamente. Se não resultar, copie o passo
e o código, indique o seu sistema e envie-os para podpora@naseapka.cz.

<a id="install-windows"></a>

## Windows

<a id="windows-requirements"></a>

### Requisitos do computador com Windows

| Requisito | Como verificar |
|---|---|
| Windows 11, ou Windows 10 com a compilação 17763 ou mais recente | prima as teclas Windows + R, escreva `winver` e confirme |
| processador Intel ou AMD, não ARM | Definições → Sistema → Acerca de, linha **Tipo de sistema**: deve indicar “x64” |
| pelo menos 4 núcleos de processador | Gestor de Tarefas → Desempenho → CPU, linha **Núcleos** |
| pelo menos 8 GB de memória | Definições → Sistema → Acerca de, linha **RAM instalada** |

Não são precisos direitos de administrador.

<a id="windows-steps"></a>

### Passos no Windows

1. Abra o PowerShell: prima a tecla Windows, escreva `powershell`
   e confirme.
2. Cole este comando e confirme:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

3. Se o computador não cumprir algum requisito, o comando indica-o e pergunta
   se quer continuar. Num computador mais fraco, a app pode não funcionar bem.
4. O Windows pode mostrar a janela azul **O Windows protegeu o seu PC**,
   porque o programa não tem assinatura digital. Clique em **Mais informações**
   e depois em **Executar mesmo assim**.
5. A app abre-se sozinha após a instalação. Da próxima vez, encontra-a no menu
   Iniciar como **BoxMyBot**.

A mesma instalação é feita pelo ficheiro `boxmybot-0.3.2-x86_64-windows-setup.exe`
da versão da app.

<a id="first-start"></a>

### Primeiro arranque

1. O ecrã inicial dá-lhe as boas-vindas. Com o botão **Mostrar licença** lê a
   licença; com o botão **Continuar** aceita-a.
2. Escolha a pasta para os projetos:

   - A app sugere a pasta `BoxMyBot` na sua pasta pessoal. Mantenha-a ou
     escolha outra com o botão **Escolher outra pasta**.
   - Verifique a lista de subpastas. O agente terá acesso a todas, incluindo
     o direito de alterar e apagar ficheiros. Por isso, não escolha uma pasta
     com documentos privados.
   - Confirme com o botão **Usar esta pasta**.

A pasta não pode estar numa unidade de rede e não é possível usar toda a pasta
pessoal, porque a app tem lá as suas próprias definições.

Fechar a janela não termina a app. Continua a correr como ícone junto ao relógio
(por vezes escondido sob a seta) e sai-se dela com a opção **Sair** no menu do
ícone. Inicia sozinha ao entrar no Windows; pode desativar isto em
**Definições**.

<a id="antivirus"></a>

### Quando o antivírus impede a instalação ou o arranque

Não desligue o antivírus. Permita nele apenas o BoxMyBot. O agente pode
explicar-lhe como, se lhe enviar este texto com o nome do seu antivírus:

> Instalei o programa BoxMyBot da empresa NašeApka na pasta
> `%LOCALAPPDATA%\Programs\boxmybot`. O meu antivírus (indique o nome)
> está a bloqueá-lo. Explica-me passo a passo como permitir só este programa.
> Não quero desligar o antivírus.

<a id="windows-update"></a>

### Nova versão no Windows

A app avisa de uma nova versão na janela. Pode iniciar a instalação aí ou
voltar a usar o comando de instalação. Não desinstale antes a versão antiga.
Os comandos que o agente estava a executar são interrompidos. As definições,
os projetos e as pastas pessoais dos projetos no Linux mantêm-se. Se a nova
versão trouxer um Linux novo, os programas que o agente instalou desaparecem e
o agente volta a pedi-los; os complementos instalados são reinstalados pela
app automaticamente no primeiro arranque do Linux.

<a id="windows-uninstall"></a>

### Desinstalação no Windows

1. Abra Definições do Windows → Aplicações → Aplicações instaladas (no
   Windows 10 **Aplicações e funcionalidades**), encontre o BoxMyBot e escolha
   **Desinstalar**.
2. O desinstalador oferece a opção **Apagar também os meus dados e definições**
   e mostra quanto espaço ocupam. Sem a marcar, ficam para uma próxima instalação.
3. Remova a ligação no agente, ver
   [remover a ligação](connecting-agents.md#disconnect). A última página do
   desinstalador também mostra como.

| O quê | Sem marcar | Com a opção marcada |
|---|---|---|
| programa e início ao entrar na sessão | é apagado | é apagado |
| palavras-passe guardadas e registos de atividade | é apagado | é apagado |
| definições, Linux e pastas pessoais dos projetos | fica | é apagado |
| pasta com os seus projetos | fica | fica |
| ligação configurada no agente | fica | fica |

<a id="logs"></a>

### Registos de atividade

A app mantém no computador registos do que fez e do que falhou. Não os envia
para lado nenhum e apaga os antigos. Contêm horas, nomes dos programas
executados, endereços de servidores remotos e domínios. Não contêm palavras-passe,
conteúdo de ficheiros nem saída de comandos.

Se precisar de ajuda, abra na app **Definições → Registos**. Com o botão
**Ver conteúdo** vê o que os registos contêm e com o botão **Guardar em
ficheiro** guarda-os para o suporte ou para a sua IA. A desinstalação apaga
sempre os registos.

<a id="install-linux"></a>

## Linux

A app só é verificada e testada no **Ubuntu 26.04 LTS** com processador x86-64.
Pode funcionar noutras distribuições e versões de Linux, mas não o garantimos.
Se a quiser usar noutro sistema ou ajudar a verificá-la, avise-nos em
podpora@naseapka.cz.

<a id="linux-requirements"></a>

### Requisitos do computador com Linux

| Requisito | Como verificar |
|---|---|
| Ubuntu 26.04 LTS (noutros só com aviso, ver acima) | no terminal, o comando `cat /etc/os-release` |
| processador x86-64 | comando `uname -m`, deve mostrar `x86_64` |
| pelo menos 4 processadores lógicos | comando `nproc` |
| pelo menos 8 GB de memória | comando `free -h`, linha **Mem**, coluna **total** |

Não são precisos direitos de administrador.

<a id="linux-steps"></a>

### Passos no Linux

1. Abra o terminal (teclas Ctrl + Alt + T).
2. Cole este comando e confirme:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

3. Num sistema que não seja o Ubuntu 26.04 LTS, o comando só avisa que a app
   não está verificada nele e continua a instalação.
4. A app é instalada em `~/.local/lib/boxmybot/`, aparece na lista de
   aplicações como **BoxMyBot** e inicia-se.
   O [primeiro arranque](#first-start) é igual ao do Windows.

<a id="linux-update-and-uninstall"></a>

### Nova versão e desinstalação no Linux

A nova versão instala-se com o mesmo comando. Para desinstalar, use o botão
**Desinstalar o BoxMyBot** nas Definições da app. Apaga o programa, as
palavras-passe guardadas, os registos de atividade, a entrada na lista de
aplicações e o início ao entrar na sessão. No fim, uma janela confirma que
terminou e diz o que ficou; se não conseguir apagar algo, indica o quê.

<a id="install-macos"></a>

## Mac

A versão para Mac é publicada desde a primeira versão com o pacote `.dmg`. A
instalação por comando num Mac limpo ainda não foi testada.

<a id="macos-requirements"></a>

### Requisitos do Mac

Processador Apple (M1 ou mais recente), macOS 15 ou mais recente, 8 GB de
memória e 4 núcleos de processador. O processador, a memória e a versão do
sistema aparecem no menu Apple no canto superior esquerdo → **Acerca deste
Mac**. Num Mac com processador Intel ou com um macOS mais antigo, o sistema não
inicia a app e mostra a sua própria mensagem.

<a id="macos-steps"></a>

### Passos no Mac

1. Abrir o Terminal (Launchpad → Outros → Terminal) e colar este comando:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

2. O comando verifica o processador, a versão do macOS, a memória e a
   disponibilidade de virtualização, instala a app em `~/Applications` sem
   palavra-passe de administrador e inicia-a.
3. A app corre como ícone na barra superior. Clicar no ícone abre o menu;
   a opção **Abrir** abre a janela. No primeiro arranque, a app pede
   permissão para notificações.
4. O macOS não inicia a app se for aberta diretamente do `.dmg` transferido ou
   de outro local que não a pasta Aplicações; a app mostra uma mensagem a pedir
   que a instale com o comando.
5. A app instala sozinha a nova versão com um botão nas Definições, ou basta
   executar de novo o comando de instalação. Os dados e as ligações mantêm-se.
6. Desinstalar com o botão **Desinstalar o BoxMyBot** nas definições da app.
   Mover só para o lixo deixaria no computador os dados e as credenciais
   guardadas.
