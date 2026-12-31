# Interface MCP

Descrição completa do que a app oferece ao agente através do MCP. As ferramentas
são usadas pelo próprio agente; o utilizador só lhe diz o que quer fazer. A
descrição é útil para formadores e para quem quer perceber o que o agente faz.

A app oferece só **ferramentas** (tools). Os outros dois tipos de oferta que o
MCP conhece não existem: nenhum **resource** (recursos) nem **prompt** (instruções
preparadas). Ao ligar-se, o agente recebe ainda as regras de trabalho, que
resumem este documento.

<a id="common-rules"></a>

## Regras comuns

**Pedido de projeto e token.** O agente só trabalha nos projetos que o
utilizador lhe permitiu na janela da app. No início do chat, pede o projeto com
a ferramenta `request_project` e, depois de permitido, recebe um **token**
(texto que começa por `bmb_`). Todas as chamadas, exceto `list_projects` e
`request_project`, têm o parâmetro obrigatório `token`; o token só vale para o
seu projeto. O agente guarda o token de cada projeto em separado; a app não
guarda nenhum projeto escolhido entre chamadas. O token deixa de valer quando o
utilizador remove a permissão na janela ou quando não é usado durante 7 dias.
Nesse caso, a chamada devolve `project_access_required` e o agente pede de novo.

**Paragem do trabalho.** A resposta `user_stopped` significa que o utilizador
parou todo o trabalho na app. O agente não repete a chamada e espera pelo
utilizador.

**Caminhos.** As ferramentas de ficheiros só trabalham na pasta do projeto. O
caminho escreve-se a partir dela, por exemplo `obrazky/logo.png`. O mesmo sítio
é também `~/project/obrazky/logo.png`. `read_file` lê ainda ficheiros temporários
de `~/tmp/`. Qualquer outro caminho dá erro.

**Locais no Linux.** Os comandos veem mais locais do que as ferramentas de
ficheiros:

| Local | Para que serve | Permanente |
|---|---|---|
| `~/project` | pasta do projeto, os mesmos ficheiros que no Windows | sim, é sua |
| `~` (pasta pessoal do projeto) | ferramentas e ambiente Python, o local combinado é `~/venv` | sobrevive a reinícios, mas conte com a possibilidade de desaparecer |
| `~/tmp` | ficheiros temporários, saídas completas de comandos em `~/tmp/output/`; fica na memória do Linux, no máximo 1 GB por projeto | não, desaparece ao desligar o Linux |

Quando a app recria vazia a pasta pessoal do projeto (por exemplo, depois de ser
apagada), a resposta traz `home_recreated: true` com uma dica. O agente deve
instalar de novo o ambiente (`~/venv`, pacotes). O indicador desaparece após o
primeiro `run_command` bem-sucedido.

**Ficheiros só de leitura.** Alguns ficheiros do projeto o agente lê, mas não
altera, porque os programas no computador executam comandos por si só com base
neles: `.claude`, `.mcp.json`, `.codex`, `.agents`, `.vscode`, `.idea`,
`.devcontainer` e, no git, `hooks`, `config`, `config.worktree` e `commondir`.
O mesmo vale para os comandos no Linux. Só o utilizador os pode alterar, fora
da app.

**Tamanho da resposta.** Uma resposta de texto tem no máximo 20 000 caracteres.
Uma mais longa é cortada pela app, que acrescenta `"truncated": true` e indica em
`how_to_continue` como obter o resto.

**Tempo.** Um comando pode durar no máximo 200 segundos; sem indicação, 120.
Trabalho mais longo deve correr em segundo plano.

**Arranque do Linux.** O Linux só arranca com o primeiro comando. A chamada
espera pelo arranque no máximo 30 segundos e depois é executada de imediato. Se
o arranque demorar mais (normalmente na primeira vez após a instalação, quando
o antivírus verifica os ficheiros), o agente recebe uma resposta que **não é um
erro** e repete logo a chamada:

```json
{"status": "linux_starting", "message": "Linux is still starting, this is not an error. Call the same tool again right away and keep retrying for at least 2 minutes."}
```

A chamada não foi executada; a repetição volta a esperar até 30 segundos.
Respondem assim as ferramentas de comandos e de leitura de `~/tmp`. As
ferramentas de ficheiros do projeto não precisam do Linux e respondem logo.

**Confirmação pelo utilizador.** Nesta versão, a app não lhe pergunta nada. O
próprio agente pode perguntar se pode usar uma ferramenta.

**Simultaneidade.** Vários agentes podem trabalhar ao mesmo tempo. A app executa
duas alterações ao mesmo ficheiro uma após a outra.

**Forma da resposta.** A resposta é um ou mais textos. Os exemplos abaixo
mostram-nos uns por baixo dos outros. Um erro é uma resposta com o indicador
`isError` e uma explicação em inglês.

<a id="common-errors"></a>

## Erros comuns

| Erro | Causa e passo seguinte |
|---|---|
| `project_access_required: …` | o token falta, é de outro projeto, foi removido ou expirou; pedir de novo com `request_project` |
| `project_closing: …` | o projeto está a ser fechado; esperar pelo utilizador e repetir a chamada |
| `the folder of project … was not found …` | a pasta de um projeto permitido desapareceu; o utilizador associa-a a outra pasta na janela |
| `the folder for projects is not chosen yet …` | ainda não foi escolhida uma pasta na janela da app; o utilizador escolhe-a |
| `the projects folder is not available: …` | a pasta de projetos desapareceu ou não está acessível; o utilizador resolve na janela |
| `the project folder cannot be opened: …` | a pasta do projeto não está acessível; verificar permissões |
| `project folder not found: …` | a pasta do projeto desapareceu; repô-la no lugar |
| `"…" is outside the project folder …`, `the path leads outside the project folder` | o caminho sai do projeto; usar um caminho a partir da pasta do projeto |
| `invalid name "…": …` | nome que o Windows não permite, por exemplo com dois pontos; escolher outro |
| `"…" already exists and differs only in letter case …` | existe o mesmo nome com maiúsculas/minúsculas diferentes; usar esse |
| `"…" is protected: …` | ficheiro só de leitura (ver acima); só o utilizador o pode alterar |
| `too many links in the path` | as ligações na pasta formam um ciclo; usar o caminho real |
| `the file is used by another program` | outro programa tem o ficheiro aberto; fechá-lo e repetir |
| `failed to deserialize parameters: …` | falta um parâmetro obrigatório ou há um desconhecido a mais; corrigir a chamada |
| `Linux cannot run: …` | o Linux não arrancou, a mensagem diz porquê; a chamada seguinte tenta de novo |
| `Linux ended unexpectedly …` | o Linux falhou; repetir a chamada, que o volta a iniciar |
| `too many projects run commands at once …` | há comandos a correr em demasiados projetos (no máximo 30); parar alguns |
| `BoxMyBot não está a correr …` | iniciar a app |
| `A ligação a BoxMyBot foi interrompida …` | a chamada pode ter sido executada; verificar primeiro o resultado |
| `A ferramenta falhou devido a um erro na app.` | erro da app; comunicá-lo à NašeApka |

Quando um ficheiro não existe ou não há acesso a ele, o agente recebe uma
mensagem do sistema, por exemplo `No such file or directory (os error 2)`. No
Windows o texto é diferente.

<a id="list-projects"></a>

## list_projects

Lista os nomes de todos os projetos e, para cada um, se o agente tem permissão.

Parâmetros: nenhum.

**Devolve:** `{"projects": [{"access": true, "name": "web"}, …]}`. Se não houver
nenhum projeto, uma frase com a sugestão de pedir um novo.

**Erros:** erros comuns sobre a pasta de projetos.

**Limitações:** um projeto é só uma pasta diretamente na pasta de projetos.
Ficheiros e ligações para outras pastas não são listados. Sem permissão, o
agente não fica a saber mais nada sobre os projetos além dos nomes.

<a id="request-project"></a>

## request_project

Pede ao utilizador acesso a um projeto ou, com `create: true`, a criação de um
novo. O utilizador vê o pedido na janela da app com o motivo do agente e decide
Permitir ou Recusar. A chamada espera pela decisão no máximo 60 s.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `name` | texto | sim | nome do projeto |
| `create` | sim/não | não | `true` cria um novo projeto; predefinido `false` |
| `template` | texto | não | `template_id` ou nome de um modelo de `list_templates` para o novo projeto (só com `create: true`) |
| `reason` | texto | não | porque é que o agente precisa do projeto, para o utilizador; no máximo 500 caracteres |

**Devolve:** `{"status": "granted", "project": "web", "token": "bmb_…", …}` após
a permissão; `{"status": "denied", …}` após a recusa; `{"status": "pending",
"request_id": 1, …}` quando o utilizador ainda não decidiu. Nesse caso, o
agente diz ao utilizador que veja a janela e chama a ferramenta de novo com os
mesmos parâmetros; assim continua o mesmo pedido.

**Erros:** `unknown project "…"; …see list_projects` — o projeto não existe.
`project "…" already exists; …` — com `create: true` para um nome existente.
`invalid name "…": …` — o Windows não permite o nome. `unknown template "…"` —
o modelo não está adicionado; `template needs create: true`.

**Limitações:** a pasta do novo projeto só é criada após a permissão. Um projeto
a partir de modelo recebe o conteúdo do zip do modelo, git e um primeiro
estado guardado. Após uma
recusa, a app rejeita durante 10 minutos, sem perguntar, novos pedidos do mesmo
agente para o mesmo projeto. Maiúsculas e minúsculas no nome não importam.

<a id="list-directory"></a>

## list_directory

Lista o conteúdo de uma pasta.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `path` | texto | não | pasta; sem indicação, a pasta do projeto |

**Devolve:** linhas com o tipo (`file` ficheiro, `dir` pasta, `link` ligação),
tamanho em bytes, hora da última alteração (UTC) e nome, separados por
tabulação. No fim, o número de itens `{"total": …}`.

**Erros:** comuns; uma pasta inexistente devolve uma mensagem do sistema.

**Limitações:** não lista o conteúdo das subpastas. A partir de 20 000
caracteres a lista é cortada e o agente deve usar `find_files`.

<a id="read-file"></a>

## read_file

Lê um ficheiro, parte das suas linhas ou só o fim.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `path` | texto | sim | ficheiro no projeto, ou `~/tmp/…` |
| `start_line` | número | não | primeira linha, a contar de 1 |
| `end_line` | número | não | última linha, inclusive |
| `tail_lines` | número | não | só este número de últimas linhas; não pode ser combinado com `start_line` nem `end_line` |

**Devolve:** o texto e, a seguir, o número da primeira linha devolvida e o
número de linhas do ficheiro, por exemplo `{"first_line": 1, "total_lines": 5}`.
Imagens PNG e JPEG até 5 MB são devolvidas como imagem. Para outros ficheiros,
só o tipo e o tamanho, por exemplo `binary file, 1024 bytes`.

**Erros:** `tail_lines cannot be combined …`, `start_line starts at 1`,
`end_line must not be before start_line` — corrigir os números das linhas. Além
disso, os comuns.

**Limitações:** o texto tem de estar em UTF-8; outros ficheiros são indicados
como binários. Texto mais longo é cortado em linhas inteiras. De `~/tmp` lê-se
no máximo os primeiros 20 MB do ficheiro.

<a id="write-file"></a>

## write_file

Cria um ficheiro ou substitui todo o seu conteúdo. Cria as pastas em falta.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `path` | texto | sim | ficheiro no projeto |
| `content` | texto | sim | todo o novo conteúdo |

**Devolve:** `Written … bytes.`

**Erros:** comuns, sobretudo ficheiro protegido, nome inválido e ficheiro aberto
por outro programa.

**Limitações:** o conteúdo anterior é substituído e a app não faz cópia dele.
Só escreve texto e só no projeto, não em `~/tmp`. O ficheiro é trocado de uma
vez, por isso nunca fica meio escrito.

<a id="edit-file"></a>

## edit_file

Substitui num ficheiro um trecho de texto por outro.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `path` | texto | sim | ficheiro no projeto |
| `old_text` | texto | sim | texto exato que aparece no ficheiro exatamente uma vez |
| `new_text` | texto | sim | texto que o substitui |

**Devolve:** `Edited.`

**Erros:** `old_text was not found …` — o trecho não está no ficheiro; ler o
ficheiro de novo. `old_text occurs … times …` — o trecho aparece várias vezes;
acrescentar texto à volta. `old_text must not be empty` e `the file is not UTF-8
text`. Em qualquer erro, o ficheiro fica inalterado.

**Limitações:** só ficheiros de texto em UTF-8. Os fins de linha do Windows são
mantidos.

<a id="search-text"></a>

## search_text

Procura texto nos ficheiros do projeto.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `pattern` | texto | sim | texto a procurar |
| `regex` | sim/não | não | `true`: `pattern` é uma expressão regular; predefinido `false` |
| `path` | texto | não | procurar só neste ficheiro ou pasta |
| `glob` | texto | não | procurar só em ficheiros que correspondem à máscara, por exemplo `*.html` |

**Devolve:** linhas no formato `ficheiro:linha:texto` e o número de resultados
`{"total": …}`.

**Erros:** `invalid regular expression: …`, `invalid file pattern: …` — corrigir
o pedido. Além disso, os comuns.

**Limitações:** distingue maiúsculas e minúsculas. Ignora a pasta `.git`,
ficheiros binários, ficheiros que não podem ser lidos e ligações. De uma linha
longa devolve os primeiros 500 caracteres.

<a id="find-files"></a>

## find_files

Procura ficheiros por uma máscara de caminho.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `pattern` | texto | sim | máscara; `*.html` procura só diretamente na pasta, `**/*.html` também nas subpastas |
| `path` | texto | não | procurar só nesta pasta |

**Devolve:** caminhos a partir da pasta do projeto, um por linha, e o número de
resultados `{"total": …}`.

**Erros:** `invalid file pattern: …` — corrigir a máscara. Além disso, os comuns.

**Limitações:** procura ficheiros, não pastas. Não segue ligações.

<a id="run-command"></a>

## run_command

Executa um comando no Linux na pasta `~/project` e espera que termine.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `command` | texto | sim | comando para bash |
| `timeout_seconds` | número | não | duração máxima em segundos, de 1 a 200; predefinido 120 |

**Devolve:** o código de saída e a duração, por exemplo
`{"duration_seconds": 0.9, "exit_code": 0}`, e em separado a saída normal
(`stdout`) e a saída de erros (`stderr`), se não estiverem vazias. Um código de
saída diferente de 0 significa que quem se queixa é o programa executado, não a
app. Se o tempo esgotar, a resposta tem `"timed_out": true` e a saída até esse
momento. Se a app bloqueou alguma ligação durante o comando, a resposta tem
`blocked_connections` com os mesmos dados que `list_blocked_connections` e uma
sugestão de como pedir o endereço. Se o Linux terminou o comando por falta de
memória, a resposta tem `"out_of_memory": true` e a sugestão de dar mais memória
ao Linux nas Definições.

O comando recebe os segredos do projeto como variáveis de ambiente (por exemplo
`$API_KEY`); cada ocorrência do seu valor na saída é substituída por `***`. O
mesmo vale para `start_background_command` e para a saída guardada em
`~/tmp/output/`.

**Erros:** `timeout_seconds must be 1 to 200 …`; `cannot read secrets of the
project: …`, quando não é possível ler o Gestor de Credenciais; além disso, os
erros comuns sobre o projeto e o Linux.

**Limitações:**

- internet só para endereços permitidos (predefinido: pacotes para Python e Debian),
- sem direitos de administrador e sem possibilidade de perguntar nada durante a execução,
- quando o tempo esgota, o comando termina com tudo o que iniciou,
- de uma saída longa chega o início e o fim; a completa, no máximo 10 MB, fica
  num ficheiro em `~/tmp/output/`, cujo caminho vem na resposta,
- o comando pode alterar e apagar ficheiros do projeto.

<a id="start-background-command"></a>

## start_background_command

Inicia um comando que continua a correr mesmo enquanto o agente faz outra coisa.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `command` | texto | sim | comando para bash |

**Devolve:** o identificador do comando, por exemplo `{"command_id": "c1"}`.

**Erros:** erros comuns sobre o projeto e o Linux. Um erro do próprio comando só
se nota na sua saída.

**Limitações:** corre até terminar, até o agente o parar ou até o Linux ser
desligado, por exemplo ao sair da app. Sem internet. Um site iniciado assim só
fica visível no seu navegador depois de `publish_server`.

<a id="read-background-output"></a>

## read_background_output

Lê a saída de um comando em segundo plano e diz se ainda está a correr.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `command_id` | texto | sim | identificador de `start_background_command` |
| `offset` | número | não | de onde ler: `next_offset` da resposta anterior; predefinido 0, ou seja, desde o início |

**Devolve:** o estado (`running` a correr, `ended` terminado), `next_offset` para
a leitura seguinte, depois de terminar `exit_code` (`null` se o comando foi
terminado) e a saída. A saída normal e a de erros vêm juntas.

**Erros:** `unknown command_id "…" …` — o identificador não pertence a este
projeto ou já foi esquecido. `no background command runs: Linux is turned off …`
— entretanto o Linux foi desligado; iniciar o comando de novo.

**Limitações:** a app guarda os últimos 5 MB de saída; se faltar a parte mais
antiga, a resposta tem `"older_part_lost": true`. Por projeto, lembra no máximo
20 comandos terminados; depois de desligar o Linux, nenhum.

<a id="stop-background-command"></a>

## stop_background_command

Para um comando em segundo plano e tudo o que ele iniciou.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `command_id` | texto | sim | identificador de `start_background_command` |

**Devolve:** `Stopped.`, mesmo que o comando já tenha terminado antes.

**Erros:** os mesmos que `read_background_output`.

**Limitações:** só para comandos do mesmo projeto.

<a id="request-domain"></a>

## request_domain

Pede ao utilizador que permita um endereço para o projeto. Só uma pessoa o pode
permitir, na janela da app.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `domain` | texto | sim | domínio, por exemplo `registry.npmjs.org`; `*.example.com` só com `https` e `http` |
| `protocol` | texto | sim | `https`, `http`, `ssh` (também SFTP), `ftps`, ou `tcp` para outra ligação |
| `port` | número | não | porta; predefinido 443 para `https`, 80 `http`, 22 `ssh`, 21 `ftps`; com `tcp` é obrigatória |
| `reason` | texto | sim | porque é que o projeto precisa disto, no máximo 500 caracteres; o utilizador vê-o como texto do agente |

**Devolve:** `{"status": "allowed"}`, `{"status": "denied"}`, ou, após 45
segundos sem decisão, `{"status": "pending"}` com a sugestão de chamar de novo
com os mesmos dados. Um endereço já permitido devolve `allowed` de imediato,
sem perguntar.

**Erros:** domínio inválido, asterisco com outro protocolo que não `https` e
`http`, `tcp` sem porta, motivo em falta ou demasiado longo; além disso, erros
sobre o projeto.

**Limitações:** a janela mostra o projeto, o endereço, o protocolo, a porta e o
motivo do agente. Se o endereço pertencer a um conjunto (GitHub, npm), oferece
também permitir todo o conjunto. A permissão vale para o projeto de forma
permanente, até a remover. Reiniciar a app cancela um pedido pendente. Um
endereço da rede local não pode ser permitido desta forma.

<a id="list-blocked-connections"></a>

## list_blocked_connections

Lista as ligações do projeto que a app bloqueou nas últimas 24 horas.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** a lista `blocked_connections` com o domínio (ou endereço), a porta,
o protocolo reconhecido (`unknown` se não foi possível reconhecê-lo), o motivo,
a sua explicação, o número e a hora da última tentativa. Motivos: `not_allowed`
(o domínio não está permitido), `protocol_not_allowed` (permitido só para outro
protocolo ou porta), `local_network`, `this_computer` e `address_without_name`.
Nos últimos três, um pedido não ajuda.

**Erros:** erros comuns sobre o projeto.

**Limitações:** uma ligação bloqueada nunca pergunta nada; o agente tem de pedir
a permissão por si através de `request_domain`.

<a id="publish-server"></a>

## publish_server

Disponibiliza neste computador um servidor que corre no Linux do projeto.
Devolve o endereço que pode abrir no navegador, ou que o agente abre no
navegador integrado da sua aplicação.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `port` | número | sim | porta em que o servidor escuta no Linux |

**Devolve:** o endereço e o número da porta neste computador, por exemplo
`{"port": 6020, "url": "http://localhost:6020/"}`. Se o número fixo do projeto
estiver ocupado por outro programa, o endereço é temporário e a resposta tem
`"temporary": true` com uma explicação.

**Erros:** `nothing listens on port … in the project …` — nada escuta na porta;
é preciso iniciar primeiro o servidor. Além disso, os erros comuns.

**Limitações:** o endereço só está acessível a partir deste computador, não de
outros dispositivos na rede. Cada projeto tem um número fixo a partir de 6020,
o mesmo após reinícios e atualizações da app; outro servidor simultâneo do
projeto recebe o número seguinte. A disponibilização termina quando o servidor
deixa de escutar ou o Linux é desligado; nesse caso, o agente disponibiliza-o
de novo e o endereço é o mesmo. A app nunca abre o navegador por si só.

<a id="take-screenshot"></a>

## take_screenshot

Abre uma página do servidor do projeto num navegador sem janela e guarda uma
captura PNG em `~/tmp/screenshots/`.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `port` | número | sim | porta do servidor do projeto no Linux |
| `path` | texto | não | caminho da página, predefinido `/` |
| `device` | texto | não | `desktop` (1280 × 800, predefinido), ou `mobile` (390 × 844, densidade 3, toque, navegador móvel) |
| `width` | número | não | largura da página em píxeis CSS, 320–3840; substitui `device` |
| `height` | número | não | altura da página em píxeis CSS, 240–2160; substitui `device` |
| `full_page` | sim/não | não | toda a altura da página, no máximo 16 000 px |

**Devolve:** o caminho da captura, a largura e a altura em píxeis. O agente vê a
captura com a ferramenta `read_file`. Se a página ainda estava a carregar após
30 s, a resposta tem `still_loading`. Uma página mais longa é cortada e é
indicado `cut_at_px`. As ligações bloqueadas estão em `blocked_connections`.

**Complemento Navegador.** O navegador (Chromium) não faz parte da instalação,
é um complemento. Se faltar, a app mostra na janela um pedido com os botões
Instalar e Recusar e a chamada espera no máximo 30 s. Se o complemento estiver
pronto até lá, a chamada é logo executada. Caso contrário, devolve um
resultado normal, não um erro:
`{"status": "addon_preparing", "message": …}`. O agente repete então a chamada
de imediato e continua a tentar durante pelo menos 5 minutos. O navegador
corre só no Linux, na rede do projeto e com um utilizador próprio, nunca
diretamente no computador.

**Erros:** valores não permitidos de `device`, `width`, `height` e `path`;
`addon_denied` quando o utilizador recusou a instalação do complemento (o
agente não repete e diz ao utilizador que o complemento pode ser instalado nas
Definições da app; a app não volta a propor um complemento recusado);
`addon_install_failed` com o motivo `no_internet` (sem internet),
`repository_error` (o repositório do Debian não entregou os pacotes),
`disk_full` (pouco espaço em disco) ou `check_failed` (o complemento não
funcionou após a instalação); erros comuns sobre o projeto e o Linux. Se o
servidor não estiver a correr, a resposta tem `navigation_error`.

**Limitações:** a página só chega aos servidores deste projeto (endereço
`localhost`) e aos domínios permitidos no projeto; outro projeto, outra porta do
computador, ficheiros locais e transferências não funcionam. Em cada chamada é iniciado um novo navegador com o perfil ligado ao projeto, ou sem perfil com um perfil temporário vazio, que termina após o resultado. No Linux funciona no máximo um navegador de cada vez ([ferramentas do navegador](#browser-tools)).

<a id="get-page-status"></a>

## get_page_status

Abre uma página do servidor do projeto num navegador sem janela e descreve o que
aconteceu nela. Não faz captura.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `port` | número | sim | porta do servidor do projeto no Linux |
| `path` | texto | não | caminho da página, predefinido `/` |
| `device` | texto | não | `desktop` (predefinido), ou `mobile` |
| `width` | número | não | largura da página; substitui `device` |
| `height` | número | não | altura da página; substitui `device` |

**Devolve:** o estado HTTP, o título, erros e avisos da consola, exceções não
tratadas e Promises rejeitadas com origem e linha, pedidos falhados
(`failed_requests`) e ligações bloqueadas (`blocked_connections`).

**Complemento Navegador:** tal como em `take_screenshot`, incluindo o
resultado `addon_preparing`.

**Erros:** os mesmos que em `take_screenshot`, incluindo `addon_denied`
e `addon_install_failed`.

**Limitações:** as mesmas que em `take_screenshot`.

<a id="browser-tools"></a>

## browser_open, browser_snapshot e outras ferramentas do navegador

Um navegador do projeto que fica aberto entre chamadas. Usa o perfil do
navegador que o utilizador ligou ao projeto no seu detalhe e o seu modo para o
agente. Sem perfil funciona com um perfil temporário vazio e o agente tem
controlo total. Todas as ferramentas têm `token` e precisam do complemento
Navegador como `take_screenshot`.

| Ferramenta | Outros parâmetros | Modo | O que faz |
|---|---|---|---|
| `browser_open` | `url` | visualizar | abre um endereço `http` ou `https` (`localhost:<port>` é um servidor do projeto) e devolve o mesmo que `browser_snapshot` |
| `browser_snapshot` | – | visualizar | endereço, título e texto da página; ligações e controlos têm referências `e<N>` |
| `browser_screenshot` | `full_page` | visualizar | captura da página em `~/tmp/screenshots/` |
| `browser_page_status` | – | visualizar | endereço e título da página e ligações bloqueadas |
| `browser_back` | – | visualizar | voltar no histórico |
| `browser_click` | `ref` | controlo total | clica no elemento `e<N>` do último `browser_snapshot` |
| `browser_fill` | `ref`, `value`, `submit` | controlo total | limpa o campo e escreve o texto; `submit: true` prime depois Enter |
| `browser_select` | `ref`, `option` | controlo total | escolhe um item de uma lista pelo valor ou texto |
| `browser_download` | `ref` | controlo total | transfere um ficheiro de uma ligação para `~/tmp/downloads/`, no máximo 1 GB e 5 minutos; devolve o caminho e o tamanho |
| `browser_close` | – | – | fecha o navegador |

**Modo:** em «só visualizar» as ferramentas de controlo total devolvem
`browser/view_only` e a página não recebe nenhuma entrada. O controlo total é
ligado pelo utilizador nas Definições, no perfil. Nem a simples abertura de
uma página garante que nada muda num serviço.

**Erros:** `browser/stale_ref` (a página mudou desde o último
`browser_snapshot`; chame-o de novo), `browser/in_use_by_user` (o utilizador
está a usar o navegador do projeto na sua janela), `browser/out_of_memory` (o Linux não tem memória suficiente para o navegador; o utilizador aumenta-a para pelo menos 1024 MB nas Definições), `browser/busy` (outro
projeto usa o navegador; tente daqui a pouco; se a sessão do navegador deste projeto estiver a correr, `take_screenshot` e `get_page_status` devolvem `browser/busy` de imediato – faça a captura na sessão com `browser_screenshot`, ou termine-a com `browser_close`), `browser/bad_url` (um esquema
diferente de `http` e `https`), erros de transferência com o tamanho e os
erros comuns.

**Limitações:** os endereços são limitados apenas pelas regras de rede do
projeto; um domínio não permitido termina numa ligação bloqueada. Após 10
minutos sem chamadas o navegador fecha-se. No Linux funciona no máximo um
navegador de cada vez.

<a id="browser-open"></a>

## browser_open

Abre um endereço no navegador do projeto. Veja [ferramentas do navegador](#browser-tools).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `url` | texto | sim | um endereço `http` ou `https`; `localhost:<port>` é um servidor do projeto |

**Devolve:** endereço, título e texto da página com referências como `browser_snapshot`, e as ligações bloqueadas.

**Erros:** `browser/bad_url` para um esquema diferente de `http` e `https`; de resto como as outras ferramentas do navegador.

**Limitações:** Um domínio não permitido termina numa ligação bloqueada. Nem a abertura de uma página garante que nada muda num serviço.

<a id="browser-snapshot"></a>

## browser_snapshot

Descreve a página atual do navegador do projeto. Veja [ferramentas do navegador](#browser-tools).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** endereço, título e texto da página da árvore de acessibilidade; ligações e controlos têm referências `e<N>`.

**Erros:** `browser/in_use_by_user`, `browser/busy` e os erros comuns.

**Limitações:** As referências só valem até a página mudar.

<a id="browser-screenshot"></a>

## browser_screenshot

Guarda uma captura da página atual em `~/tmp/screenshots/`. Veja [ferramentas do navegador](#browser-tools).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `full_page` | sim/não | não | toda a altura da página, no máximo 16 000 px |

**Devolve:** caminho da captura, largura e altura; o agente vê-a com `read_file`.

**Erros:** `browser/in_use_by_user`, `browser/busy` e os erros comuns.

**Limitações:** Uma página mais longa é cortada nos 16 000 px, com `cut_at_px`.

<a id="browser-page-status"></a>

## browser_page_status

Diz em que página está o navegador do projeto. Veja [ferramentas do navegador](#browser-tools).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** endereço e título da página e ligações bloqueadas desde a última chamada.

**Erros:** `browser/in_use_by_user`, `browser/busy` e os erros comuns.

**Limitações:** Não volta a carregar a página.

<a id="browser-back"></a>

## browser_back

Volta uma página atrás no histórico do navegador do projeto. Veja [ferramentas do navegador](#browser-tools).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** endereço e título da página anterior.

**Erros:** `browser/in_use_by_user`, `browser/busy` e os erros comuns.

**Limitações:** Sem página anterior devolve `browser/no_history`.

<a id="browser-click"></a>

## browser_click

Clica no centro de um elemento do último `browser_snapshot`. Veja [ferramentas do navegador](#browser-tools).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `ref` | texto | sim | a referência `e<N>` de um elemento do último `browser_snapshot` |

**Devolve:** endereço e título da página depois do clique.

**Erros:** `browser/view_only` no modo só visualizar, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` e os erros comuns.

**Limitações:** Precisa de controlo total no perfil do projeto; sem perfil o agente tem-no sempre.

<a id="browser-fill"></a>

## browser_fill

Preenche um campo do último `browser_snapshot`. Veja [ferramentas do navegador](#browser-tools).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `ref` | texto | sim | a referência `e<N>` de um elemento do último `browser_snapshot` |
| `value` | texto | sim | o texto escrito no campo; antes o campo é limpo |
| `submit` | sim/não | não | prime Enter depois |

**Devolve:** endereço e título da página depois.

**Erros:** `browser/view_only` no modo só visualizar, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` e os erros comuns.

**Limitações:** Precisa de controlo total no perfil do projeto; sem perfil o agente tem-no sempre.

<a id="browser-select"></a>

## browser_select

Escolhe um item de uma lista do último `browser_snapshot`. Veja [ferramentas do navegador](#browser-tools).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `ref` | texto | sim | a referência `e<N>` de um elemento do último `browser_snapshot` |
| `option` | texto | sim | o valor ou o texto visível de um item da lista |

**Devolve:** endereço e título da página depois.

**Erros:** `browser/view_only` no modo só visualizar, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` e os erros comuns; `browser/no_option` quando a lista não tem esse item.

**Limitações:** Precisa de controlo total no perfil do projeto; sem perfil o agente tem-no sempre.

<a id="browser-download"></a>

## browser_download

Clica numa ligação e espera pela transferência de um ficheiro. Veja [ferramentas do navegador](#browser-tools).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `ref` | texto | sim | a referência `e<N>` de um elemento do último `browser_snapshot` |

**Devolve:** caminho do ficheiro em `~/tmp/downloads/` e o seu tamanho.

**Erros:** `browser/view_only` no modo só visualizar, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` e os erros comuns; um erro com o tamanho quando o ficheiro não cabe em `~/tmp`, tem mais de 1 GB ou não se transfere em 5 minutos.

**Limitações:** Precisa de controlo total no perfil do projeto; sem perfil o agente tem-no sempre.

<a id="browser-close"></a>

## browser_close

Fecha o navegador do projeto aberto pelas ferramentas do navegador. Veja [ferramentas do navegador](#browser-tools).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** `closed`: se o navegador estava a funcionar.

**Erros:** os erros comuns do projeto.

**Limitações:** Os dados de um navegador sem perfil desaparecem; um perfil ligado é guardado com a cópia ligada.

<a id="init-git"></a>

## init_git

Cria git no projeto, para que seja possível guardar versões dos ficheiros.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** `created`, ou `already_exists` quando o projeto já tem git. Nesse
caso nada muda.

**Erros:** comuns.

**Limitações:** não guarda nenhuma versão nem envia nada; a versão é guardada
pelo agente com o comando `git commit`. Cria o ramo `main` e o ficheiro
`.gitignore`, se faltar. Este exclui das versões palavras-passe, chaves, pacotes
transferidos e ficheiros temporários. O comando `git init` falha no projeto, por
isso existe esta ferramenta.

<a id="enable-backup"></a>

## enable_backup

Ativa a cópia de segurança do projeto para um novo repositório privado no GitHub
do utilizador.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** `enabled`, ou `already_enabled` quando a cópia já está ativa. Nesse
caso nada muda. Se o projeto tiver git próprio ou se o utilizador tiver
desativado a cópia, decide o utilizador na janela: a ferramenta espera no máximo
45 s e devolve `enabled`, `denied`, ou `pending` com a sugestão de a chamar mais
tarde (o pedido fica na janela).

**Erros:** o GitHub não está ligado (o utilizador liga-o na janela Cópia no
GitHub); erro do GitHub. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** precisa do Linux. Se o projeto não tiver git, cria-o com o ramo
`main` e o `.gitignore` predefinido, guarda o primeiro estado e envia-o. Cada
`git push` seguinte do projeto vai para a cópia; reescrever o histórico, apagar
ramos e alterar etiquetas é recusado. O token do GitHub nunca está no Linux.

<a id="close-project"></a>

## close_project

Fecha o projeto, por exemplo quando o utilizador diz «por hoje acabámos».
Termina os seus comandos, incluindo os em segundo plano, o navegador, os
servidores disponibilizados e a ligação ao Linux, e desliga a pasta do
projeto. Não guarda nem envia nada.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto obtido com `request_project` |

**Devolve:** `status: "closed"`, os comandos terminados (`ended_commands`),
as portas dos servidores disponibilizados terminados
(`ended_published_servers`), se o navegador fechou (`browser_ended`), o que
aconteceu ao perfil do navegador (`profile`) e o estado do git (`git`:
ficheiros por guardar `unsaved_files` e estados não enviados para o GitHub
`unpushed_states`). Se existirem, `git.note` indica que a aplicação não os
guarda nem os envia.

**Erros:** erros comuns do projeto; `project_closing` enquanto o projeto
está a ser fechado.

**Limites:** não inicia o Linux. Guarde antes da chamada o trabalho que
quer manter. A autorização mantém-se: a chamada seguinte com o mesmo token
volta a usar o projeto. Se o projeto não estiver em execução, o estado do
git é o último conhecido pela janela.

O último estado conhecido do git tem a hora em que foi apurado (`last_known_at`); se não houver nenhum, a resposta tem `git_status: "unknown"` e o estado é apurado no próximo trabalho no projeto. O Linux não arranca para fechar, o perfil é apenas desligado.

<a id="get-environment"></a>

## get_environment

Descreve o ambiente do projeto. Não espera pelo arranque do Linux.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** caminhos (`paths`: projeto, pasta pessoal, `~/tmp`) e quais são
permanentes; versão do Python (`python`), ou `not_known_yet` quando o Linux não
está a correr; domínios permitidos (`allowed_domains`: predefinidos, exceções do
projeto, conjuntos); nomes dos segredos (`secret_names`, nunca os valores);
pacotes instalados (`installed_packages`); ferramentas pré-instaladas da imagem
com versão e descrição (`tools`); comandos em segundo plano em execução;
servidores disponibilizados; estado da cópia; `home_recreated` quando a pasta
pessoal foi recriada vazia.

Devolve também o modelo do projeto (`template`) com a versão aplicada e o mesmo estado que `check_template_update`; nada num projeto sem modelo.

**Erros:** erros comuns sobre o projeto.

**Limitações:** o estado da cópia (`backup`) indica se está ativa, o
repositório, o repositório remoto no git, a hora do último envio e se o
utilizador a desativou.

<a id="install-package"></a>

## install_package

Instala um pacote do Debian (por exemplo `ffmpeg`) a partir do repositório
oficial do Debian na parte de sistema do Linux. O pacote é comum a todos os
projetos.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `name` | texto | sim | nome do pacote do Debian: minúsculas, algarismos e `+ _ . -`, a começar por letra ou algarismo; sem opções, versões nem endereços |

**Devolve:** `{"installed": "ffmpeg"}`; um pacote já instalado também é
sucesso.

**Erros:** recusa nomes com opções, endereços ou outros caracteres; `Linux refused
…` quando o pacote não existe. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** um pacote instalado sobrevive ao reinício do Linux. Após uma
atualização da app que traga um Linux novo, a parte de sistema é substituída
e os pacotes de `install_package` desaparecem; o agente volta a instalá-los.
As pastas pessoais dos projetos mantêm-se.

<a id="get-git-status"></a>

## get_git_status

Indica em que estado estão as alterações e as versões do projeto.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** o resultado da operação e `project_git_status`: ramo principal, alteração em curso (nome, ramo, data, número de estados guardados), alterações adiadas, número de ficheiros não guardados e de estados não enviados, última versão, se o ramo principal tem alterações aceites sem versão, e `next_steps` com a recomendação do que fazer a seguir.

**Erros:** um projeto sem git é recusado com a sugestão de chamar `init_git`; uma fusão em curso ou um `HEAD` desligado é recusado com a descrição de como concluir. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** só lê; precisa do Linux; a data no nome da alteração segue a hora do Linux (UTC). Nada é enviado para o GitHub automaticamente; com a cópia ativa, o agente envia os estados com o comando `git push`.

<a id="start-change"></a>

## start_change

Cria uma alteração (ramo `change/<datum>-<název>`) e muda para ela. Antes, guarda e adia a alteração em curso; as modificações não guardadas do ramo principal passam para a nova alteração.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `name` | texto | sim | nome compreensível da alteração |

**Devolve:** `{"started": "change/…"}` e o resultado da operação e `project_git_status`: ramo principal, alteração em curso (nome, ramo, data, número de estados guardados), alterações adiadas, número de ficheiros não guardados e de estados não enviados, última versão, se o ramo principal tem alterações aceites sem versão, e `next_steps` com a recomendação do que fazer a seguir.

**Erros:** um projeto sem git é recusado com a sugestão de chamar `init_git`; uma fusão em curso ou um `HEAD` desligado é recusado com a descrição de como concluir. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** precisa do Linux; a data no nome da alteração segue a hora do Linux (UTC). Nada é enviado para o GitHub automaticamente; com a cópia ativa, o agente envia os estados com o comando `git push`.

<a id="save-state"></a>

## save_state

Guarda o estado da alteração em curso (todas as modificações) com uma descrição compreensível.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `message` | texto | sim | o que o estado contém |
| `change_name` | texto | não | se não houver alteração em curso, cria-a primeiro |

**Devolve:** `{"saved": true}`, ou `false` com o motivo quando não havia nada para guardar; e o resultado da operação e `project_git_status`: ramo principal, alteração em curso (nome, ramo, data, número de estados guardados), alterações adiadas, número de ficheiros não guardados e de estados não enviados, última versão, se o ramo principal tem alterações aceites sem versão, e `next_steps` com a recomendação do que fazer a seguir.

**Erros:** sem alteração em curso e sem `change_name`, erro com a sugestão de criar a alteração; um projeto sem git é recusado com a sugestão de chamar `init_git`; uma fusão em curso ou um `HEAD` desligado é recusado com a descrição de como concluir. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** precisa do Linux; a data no nome da alteração segue a hora do Linux (UTC). Nada é enviado para o GitHub automaticamente; com a cópia ativa, o agente envia os estados com o comando `git push`.

<a id="show-diff"></a>

## show_diff

Mostra as diferenças em relação ao ramo principal, ou a um estado guardado ou versão indicados. As modificações não guardadas aparecem em separado.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `against` | texto | não | estado guardado (commit), `main` ou `v<N>` |
| `include_content` | sim/não | não | também o conteúdo das diferenças, não só os ficheiros |

**Devolve:** listas de ficheiros com o número de linhas acrescentadas e removidas (`saved_differences`, `unsaved_differences`, `new_unsaved_files`), opcionalmente `content`; e o resultado da operação e `project_git_status`: ramo principal, alteração em curso (nome, ramo, data, número de estados guardados), alterações adiadas, número de ficheiros não guardados e de estados não enviados, última versão, se o ramo principal tem alterações aceites sem versão, e `next_steps` com a recomendação do que fazer a seguir.

**Erros:** um projeto sem git é recusado com a sugestão de chamar `init_git`; uma fusão em curso ou um `HEAD` desligado é recusado com a descrição de como concluir. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** um conteúdo longo é cortado conforme o tamanho da resposta; precisa do Linux; a data no nome da alteração segue a hora do Linux (UTC). Nada é enviado para o GitHub automaticamente; com a cópia ativa, o agente envia os estados com o comando `git push`.

<a id="postpone-change"></a>

## postpone_change

Guarda a alteração em curso e muda para o ramo principal.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** o resultado da operação e `project_git_status`: ramo principal, alteração em curso (nome, ramo, data, número de estados guardados), alterações adiadas, número de ficheiros não guardados e de estados não enviados, última versão, se o ramo principal tem alterações aceites sem versão, e `next_steps` com a recomendação do que fazer a seguir.

**Erros:** sem alteração em curso, erro; um projeto sem git é recusado com a sugestão de chamar `init_git`; uma fusão em curso ou um `HEAD` desligado é recusado com a descrição de como concluir. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** precisa do Linux; a data no nome da alteração segue a hora do Linux (UTC). Nada é enviado para o GitHub automaticamente; com a cópia ativa, o agente envia os estados com o comando `git push`.

<a id="resume-change"></a>

## resume_change

Guarda e adia a alteração em curso e muda para a alteração adiada escolhida.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `change` | texto | sim | nome ou ramo da alteração de `get_git_status` |

**Devolve:** o resultado da operação e `project_git_status`: ramo principal, alteração em curso (nome, ramo, data, número de estados guardados), alterações adiadas, número de ficheiros não guardados e de estados não enviados, última versão, se o ramo principal tem alterações aceites sem versão, e `next_steps` com a recomendação do que fazer a seguir.

**Erros:** alteração desconhecida; um projeto sem git é recusado com a sugestão de chamar `init_git`; uma fusão em curso ou um `HEAD` desligado é recusado com a descrição de como concluir. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** precisa do Linux; a data no nome da alteração segue a hora do Linux (UTC). Nada é enviado para o GitHub automaticamente; com a cópia ativa, o agente envia os estados com o comando `git push`.

<a id="accept-change"></a>

## accept_change

Guarda a alteração em curso e aceita-a no ramo principal (fusão com a mensagem `Accept change: <název>`).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** o resultado da operação e `project_git_status`: ramo principal, alteração em curso (nome, ramo, data, número de estados guardados), alterações adiadas, número de ficheiros não guardados e de estados não enviados, última versão, se o ramo principal tem alterações aceites sem versão, e `next_steps` com a recomendação do que fazer a seguir. Em caso de conflito, `accepted: false`, `conflict_files` e o procedimento; o ramo principal e a alteração ficam inalterados.

**Erros:** sem alteração em curso, erro; um projeto sem git é recusado com a sugestão de chamar `init_git`; uma fusão em curso ou um `HEAD` desligado é recusado com a descrição de como concluir. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** precisa do Linux; a data no nome da alteração segue a hora do Linux (UTC). Nada é enviado para o GitHub automaticamente; com a cópia ativa, o agente envia os estados com o comando `git push`.

<a id="discard-change"></a>

## discard_change

Descarta uma alteração. Os seus estados guardados ficam no histórico no ramo `discarded/<název>`.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `change` | texto | sim | nome ou ramo da alteração |

**Devolve:** `discarded` e `kept_in`; e o resultado da operação e `project_git_status`: ramo principal, alteração em curso (nome, ramo, data, número de estados guardados), alterações adiadas, número de ficheiros não guardados e de estados não enviados, última versão, se o ramo principal tem alterações aceites sem versão, e `next_steps` com a recomendação do que fazer a seguir.

**Erros:** alteração desconhecida; um projeto sem git é recusado com a sugestão de chamar `init_git`; uma fusão em curso ou um `HEAD` desligado é recusado com a descrição de como concluir. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** precisa do Linux; a data no nome da alteração segue a hora do Linux (UTC). Nada é enviado para o GitHub automaticamente; com a cópia ativa, o agente envia os estados com o comando `git push`.

<a id="restore-state"></a>

## restore_state

Repõe os ficheiros do projeto num estado guardado, no ramo principal ou numa versão, como um novo estado guardado; o histórico não é reescrito e a reposição pode ser desfeita.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `target` | texto | sim | estado guardado (commit), `main` ou `v<N>` |

**Devolve:** `restored_to` e, eventualmente, `protected_files_unchanged` com os ficheiros que não mudaram por estarem protegidos; e o resultado da operação e `project_git_status`: ramo principal, alteração em curso (nome, ramo, data, número de estados guardados), alterações adiadas, número de ficheiros não guardados e de estados não enviados, última versão, se o ramo principal tem alterações aceites sem versão, e `next_steps` com a recomendação do que fazer a seguir.

**Erros:** destino desconhecido; um projeto sem git é recusado com a sugestão de chamar `init_git`; uma fusão em curso ou um `HEAD` desligado é recusado com a descrição de como concluir. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** os ficheiros excluídos em `.gitignore` e os ficheiros protegidos não mudam; precisa do Linux; a data no nome da alteração segue a hora do Linux (UTC). Nada é enviado para o GitHub automaticamente; com a cópia ativa, o agente envia os estados com o comando `git push`.

<a id="create-version"></a>

## create_version

Publica uma versão: a etiqueta `v<N>` no último estado do ramo principal. O agente só a chama por indicação do utilizador.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** `{"created": "v3"}`, ou `false` com o motivo quando o último estado já é uma versão; e o resultado da operação e `project_git_status`: ramo principal, alteração em curso (nome, ramo, data, número de estados guardados), alterações adiadas, número de ficheiros não guardados e de estados não enviados, última versão, se o ramo principal tem alterações aceites sem versão, e `next_steps` com a recomendação do que fazer a seguir.

**Erros:** um projeto sem git é recusado com a sugestão de chamar `init_git`; uma fusão em curso ou um `HEAD` desligado é recusado com a descrição de como concluir. Além disso, erros comuns sobre o projeto e o Linux.

**Limitações:** precisa do Linux; a data no nome da alteração segue a hora do Linux (UTC). Nada é enviado para o GitHub automaticamente; com a cópia ativa, o agente envia os estados com o comando `git push`.

<a id="remote-list"></a>

## remote_list

Lista os ficheiros no servidor remoto do projeto.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `server` | texto | sim | nome do servidor remoto do projeto |
| `path` | texto | não | pasta relativa à pasta do servidor; vazia é a pasta do servidor |
| `recursive` | sim/não | não | todos os ficheiros abaixo dela, com caminhos |

**Devolve:** o projeto, o servidor, a pasta no servidor (`remote_dir`) e a pasta local (`local_dir`) e `entries` com nome, tipo, tamanho e hora de alteração.

**Erros:** `unknown_server` quando o projeto não tem um servidor com esse nome (não é possível usar o servidor de outro projeto); servidor à espera de confirmação pelo utilizador; `unknown_host_key` com a impressão digital, que só o utilizador confirma na janela; servidor inacessível, autenticação recusada, certificado FTPS inválido; caminho fora da pasta do servidor ou do projeto; permissões insuficientes no servidor. Além disso, erros comuns sobre o projeto.

**Limitações:** a transferência é feita pela app fora do Linux, diretamente a partir da rede do computador; as regras de endereços permitidos do Linux não se aplicam, o alcance é definido só pelo servidor configurado. O agente nunca recebe a palavra-passe nem a chave.

<a id="remote-download"></a>

## remote_download

Transfere um ficheiro do servidor remoto para a pasta do projeto.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `server` | texto | sim | nome do servidor remoto do projeto |
| `remote_path` | texto | sim | ficheiro relativo à pasta do servidor |
| `local_path` | texto | sim | ficheiro na pasta do projeto |

**Devolve:** o projeto, o servidor, a pasta no servidor (`remote_dir`) e a pasta local (`local_dir`), o número de ficheiros e de bytes.

**Erros:** `unknown_server` quando o projeto não tem um servidor com esse nome (não é possível usar o servidor de outro projeto); servidor à espera de confirmação pelo utilizador; `unknown_host_key` com a impressão digital, que só o utilizador confirma na janela; servidor inacessível, autenticação recusada, certificado FTPS inválido; caminho fora da pasta do servidor ou do projeto; permissões insuficientes no servidor. Além disso, erros comuns sobre o projeto.

**Limitações:** não é possível escrever ficheiros protegidos do projeto; a transferência é feita pela app fora do Linux, diretamente a partir da rede do computador; as regras de endereços permitidos do Linux não se aplicam, o alcance é definido só pelo servidor configurado. O agente nunca recebe a palavra-passe nem a chave.

<a id="remote-upload"></a>

## remote_upload

Carrega um ficheiro do projeto para o servidor remoto; substitui um ficheiro existente.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `server` | texto | sim | nome do servidor remoto do projeto |
| `local_path` | texto | sim | ficheiro na pasta do projeto |
| `remote_path` | texto | sim | ficheiro relativo à pasta do servidor |

**Devolve:** o projeto, o servidor, a pasta no servidor (`remote_dir`) e a pasta local (`local_dir`), o número de ficheiros e de bytes.

**Erros:** `unknown_server` quando o projeto não tem um servidor com esse nome (não é possível usar o servidor de outro projeto); servidor à espera de confirmação pelo utilizador; `unknown_host_key` com a impressão digital, que só o utilizador confirma na janela; servidor inacessível, autenticação recusada, certificado FTPS inválido; caminho fora da pasta do servidor ou do projeto; permissões insuficientes no servidor. Além disso, erros comuns sobre o projeto.

**Limitações:** só com um servidor com permissão de ler e carregar; o ficheiro é carregado com um nome temporário e só é renomeado quando está completo; a transferência é feita pela app fora do Linux, diretamente a partir da rede do computador; as regras de endereços permitidos do Linux não se aplicam, o alcance é definido só pelo servidor configurado. O agente nunca recebe a palavra-passe nem a chave.

<a id="remote-sync"></a>

## remote_sync

Sincroniza uma pasta no servidor com uma pasta do projeto: carrega só os ficheiros alterados (pelo tamanho e hora de alteração).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `server` | texto | sim | nome do servidor remoto do projeto |
| `local_dir` | texto | não | pasta do projeto; vazia é o projeto inteiro |
| `version` | texto | não | versão `v<N>` em vez de `local_dir`; a pasta do projeto não muda, precisa do Linux |
| `remote_dir` | texto | não | pasta relativa à pasta do servidor |
| `dry_run` | sim/não | não | só dizer o que aconteceria |

**Devolve:** o projeto, o servidor, a pasta no servidor (`remote_dir`) e a pasta local (`local_dir`) e `result`: carregados, número de ignorados, apagados (ficheiros e pastas vazias), erros e bytes.

**Erros:** `unknown_server` quando o projeto não tem um servidor com esse nome (não é possível usar o servidor de outro projeto); servidor à espera de confirmação pelo utilizador; `unknown_host_key` com a impressão digital, que só o utilizador confirma na janela; servidor inacessível, autenticação recusada, certificado FTPS inválido; caminho fora da pasta do servidor ou do projeto; permissões insuficientes no servidor. Além disso, erros comuns sobre o projeto.

**Limitações:** só com um servidor com permissão de ler e carregar (`read_write`); com `read` termina com `permission_denied` antes de transferir o que quer que seja; depois de carregar, apaga na pasta de destino do servidor todos os ficheiros e pastas vazias que não estão na origem, seja quem for que os criou; `dry_run` apenas os lista; uma sincronização interrompida é concluída pela chamada seguinte; `local_dir` e `version` em simultâneo dão erro; com `version`, quando o tamanho é igual decide o conteúdo do ficheiro; a transferência é feita pela app fora do Linux, diretamente a partir da rede do computador; as regras de endereços permitidos do Linux não se aplicam, o alcance é definido só pelo servidor configurado. O agente nunca recebe a palavra-passe nem a chave.

<a id="remote-delete"></a>

## remote_delete

Apaga um ficheiro no servidor remoto.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `server` | texto | sim | nome do servidor remoto do projeto |
| `remote_path` | texto | sim | ficheiro relativo à pasta do servidor |

**Devolve:** o projeto, o servidor, a pasta no servidor (`remote_dir`) e a pasta local (`local_dir`) e `deleted: true`.

**Erros:** `unknown_server` quando o projeto não tem um servidor com esse nome (não é possível usar o servidor de outro projeto); servidor à espera de confirmação pelo utilizador; `unknown_host_key` com a impressão digital, que só o utilizador confirma na janela; servidor inacessível, autenticação recusada, certificado FTPS inválido; caminho fora da pasta do servidor ou do projeto; permissões insuficientes no servidor. Além disso, erros comuns sobre o projeto.

**Limitações:** só com um servidor com a permissão `read_write`; a transferência é feita pela app fora do Linux, diretamente a partir da rede do computador; as regras de endereços permitidos do Linux não se aplicam, o alcance é definido só pelo servidor configurado. O agente nunca recebe a palavra-passe nem a chave.

<a id="propose-remote-server"></a>

## propose_remote_server

Sugere um servidor remoto para o projeto, sem palavra-passe. O utilizador preenche na janela a palavra-passe ou a chave e confirma o servidor; até lá não pode ser usado.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `name` | texto | sim | nome do servidor no projeto |
| `protocol` | texto | sim | `sftp` ou `ftps` |
| `host` | texto | sim | domínio ou endereço |
| `port` | número | não | predefinido 22 (SFTP), 21 (FTPS) |
| `username` | texto | sim | utilizador no servidor |
| `auth` | texto | não | `password` (predefinido) ou `key` (só SFTP) |
| `remote_dir` | texto | sim | pasta absoluta no servidor, da qual o agente não consegue sair |
| `permission` | texto | não | `read` ou `read_write` (predefinido; carregar, substituir e apagar) |

**Devolve:** `{"status": "pending"}` com a sugestão de pedir confirmação ao utilizador.

**Erros:** dados inválidos (pasta relativa, chave com FTPS, nome vazio). Além disso, erros comuns sobre o projeto.

**Limitações:** sugerir de novo um servidor com o mesmo nome altera-o e exige nova confirmação.

<a id="list-templates"></a>

## list_templates

Lista os modelos de projeto que o utilizador adicionou na janela.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| – | | | |

**Devolve:** `templates` com `template_id`, nome, última versão, origem (`file` ou `url`; nunca a própria ligação), tamanho em bytes e momento em que foi adicionado.

**Erros:** nenhum em especial.

**Limitações:** só o utilizador adiciona modelos, na janela; o agente não os pode adicionar.

<a id="check-template-update"></a>

## check_template_update

Verifica se o modelo do projeto tem uma versão mais recente. Num modelo de uma ligação, a aplicação descarrega a lista de versões; num modelo de um ficheiro, compara as versões aceites.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** o estado (`status`):

| Estado | Significado e passo seguinte |
|---|---|
| `up_to_date` | o projeto tem a versão mais recente |
| `awaiting_user` | uma nova versão aguarda a confirmação do utilizador na janela; o agente ainda não recebe o conteúdo das alterações, aguardar o utilizador |
| `migration_pending` | o utilizador confirmou, há uma versão pendente para aplicar; continuar com `get_template_update` |
| `invalid_link` | a ligação do modelo já não é válida; o projeto não muda, o utilizador cola uma nova ligação |
| `unavailable` | a origem do modelo não está a responder agora; tentar mais tarde |
| `no_template` | o projeto não foi criado a partir de um modelo |
| `template_removed` | o utilizador removeu o modelo da lista; não haverá mais versões |

**Erros:** erros comuns sobre o projeto.

**Limitações:** a verificação também corre sozinha sempre que o projeto é permitido. O agente nunca recebe a ligação do modelo.

<a id="get-template-update"></a>

## get_template_update

Devolve a versão do modelo pendente para aplicar. Só funciona após a confirmação do utilizador (estado `migration_pending`).

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |

**Devolve:** o modelo, a versão aplicada, a versão pendente, as suas instruções (`boxmybot-migration.md`) e os ficheiros alterados entre a versão anterior e esta, cada um com um tipo:

| Tipo | O que fazer |
|---|---|
| `added` | novo no modelo; criá-lo |
| `removed` | retirado do modelo; removê-lo, a menos que as instruções ou o utilizador queiram outra coisa |
| `unchanged_by_user` | o utilizador não o alterou desde a versão anterior; substituí-lo pelo novo conteúdo |
| `changed_by_user` | o utilizador alterou-o ou falta; fundi-lo sem perder as suas alterações e, em caso de dúvida, perguntar ao utilizador |
| `protected` | ficheiro protegido (por exemplo `.vscode`); a aplicação escreve-o ela própria após `complete_template_version`, apenas se o utilizador o confirmou |

**Erros:** erros comuns sobre o projeto; nada a aplicar até o utilizador confirmar.

**Limitações:** as versões aplicam-se uma a uma, sempre a pendente mais baixa.

<a id="read-template-file"></a>

## read_template_file

Lê um ficheiro de uma versão guardada do modelo, por exemplo para o fundir com o ficheiro do utilizador.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `version` | texto | sim | versão do modelo, também a anterior (aplicada) |
| `path` | texto | sim | caminho do ficheiro no modelo |

**Devolve:** o conteúdo do ficheiro com as mesmas regras que `read_file`.

**Erros:** erros comuns sobre o projeto; versão ou caminho desconhecidos.

**Limitações:** apenas versões guardadas do modelo do projeto; não devolve os ficheiros de descrição do modelo nem ficheiros fora do modelo.

<a id="complete-template-version"></a>

## complete_template_version

Indica que a versão pendente está aplicada.

| Parâmetro | Tipo | Obrigatório | Significado |
|---|---|---|---|
| `token` | texto | sim | token do projeto de `request_project` |
| `version` | texto | sim | a versão pendente |

**Devolve:** a nova versão aplicada e o que falta. A aplicação escreve os ficheiros protegidos confirmados desta versão; um ficheiro que o utilizador alterou fica inalterado e o utilizador vê a diferença no detalhe do projeto.

**Erros:** erros comuns sobre o projeto; só se pode indicar a versão pendente; o erro diz qual é.

**Limitações:** depois da última versão, o modelo do projeto está atualizado. Uma aplicação em curso sobrevive ao reinício da aplicação e à retirada da permissão.

<a id="get-template-prompt"></a>

## get_template_prompt (removido)

Esta ferramenta já não existe. Um modelo é apenas um zip com os ficheiros do projeto; as
instruções para o agente estão normalmente no ficheiro `AGENTS.md` do projeto.

<a id="typical-tasks"></a>

## Tarefas típicas

Os exemplos vêm de uma execução real da app com o projeto `web`. Em cada
chamada está o nome da ferramenta e os parâmetros e, por baixo, a resposta.

<a id="task-environment"></a>

### Conhecer o ambiente

Ainda não há uma ferramenta própria para isto; o agente pergunta com um comando.

```text
list_projects {}

{"projects":[{"access":false,"name":"web"}]}
```

```text
request_project {"name": "web", "reason": "Upravím úvodní stránku webu."}

{"how_to_use":"pass this token as `token` in every call for this project; …","project":"web","status":"granted","token":"bmb_…"}
```

```text
run_command {"token": "bmb_…", "command": "python3 --version; uv --version; git --version"}

{"duration_seconds": 1.3, "exit_code": 0}
stdout:
Python 3.13.5
uv 0.14.0
git version 2.47.3
```

No primeiro comando, a resposta só chega depois do arranque do Linux,
normalmente ao fim de 10 a 25 segundos.

<a id="task-edit-file"></a>

### Ler e editar um ficheiro

```text
read_file {"token": "bmb_…", "path": "index.html"}

<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
{"first_line": 1, "total_lines": 5}
```

```text
edit_file {"token": "bmb_…", "path": "index.html",
           "old_text": "<h1>Vítejte</h1>", "new_text": "<h1>Vítejte v kavárně</h1>"}

Edited.
```

Se o trecho não estiver no ficheiro, nada muda e o agente recebe um erro:

```text
old_text was not found, the file is unchanged; read the file and copy the exact text
```

<a id="task-python"></a>

### Script em Python

O projeto tem a tabela `ceny.csv`. O agente escreve um script e executa-o:

```text
write_file {"token": "bmb_…", "path": "prumer.py",
            "content": "import csv\n\nwith open(\"ceny.csv\", encoding=\"utf-8\") as f:\n    ceny = [int(r[\"cena\"]) for r in csv.DictReader(f)]\nprint(\"Průměrná cena:\", sum(ceny) / len(ceny))\n"}

Written 163 bytes.
```

```text
run_command {"token": "bmb_…", "command": "python3 prumer.py"}

{"duration_seconds": 0.9, "exit_code": 0}
stdout:
Průměrná cena: 67.0
```

Um pacote para Python é transferido sem perguntar; os endereços do PyPI estão na
lista predefinida:

```text
run_command {"token": "bmb_…", "command": "uv venv ~/venv && uv pip install --python ~/venv requests"}
```

<a id="task-internet"></a>

### Pedido de acesso à internet

Um comando que precisa de um endereço não permitido termina com erro e a
resposta de `run_command` tem `blocked_connections` com o domínio, a porta, o
protocolo e o motivo. O agente chama então `request_domain` com um motivo. Na
janela da app aparece no topo o pedido com os botões Permitir e Recusar e chega
uma notificação do sistema. Depois da permissão, o agente repete o comando.

<a id="task-web-server"></a>

### Servidor web em segundo plano

```text
start_background_command {"token": "bmb_…", "command": "python3 -u -m http.server 8000"}

{"command_id": "c1"}
```

```text
run_command {"token": "bmb_…", "command": "sleep 10; curl -s http://localhost:8000/"}

{"duration_seconds": 10.7, "exit_code": 0}
stdout:
<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
```

```text
read_background_output {"token": "bmb_…", "command_id": "c1"}

{"next_offset": 121, "status": "running"}
Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...
127.0.0.1 - - [11/Dec/2026 12:20:59] "GET / HTTP/1.1" 200 -
```

```text
stop_background_command {"token": "bmb_…", "command_id": "c1"}

Stopped.
```

O agente vê o aspeto da página com a ferramenta `take_screenshot` e os erros
nela com a ferramenta `get_page_status`. Na primeira vez, a app propõe instalar
o complemento Navegador.

<a id="task-save-version"></a>

### Guardar uma versão

```text
init_git {"token": "bmb_…"}

created
```

O agente indica o nome e o e-mail do autor diretamente no comando; caso
contrário, o autor será `BoxMyBot user`:

```text
run_command {"token": "bmb_…",
             "command": "git add -A && git -c user.name='Jana' -c user.email='jana@example.com' commit -q -m 'První verze webu' && git log --oneline"}

{"duration_seconds": 2.9, "exit_code": 0}
stdout:
a7ceae6 První verze webu
```

Sem a cópia de segurança ativa, a versão fica guardada só na pasta do projeto;
com a cópia, o agente envia-a com o comando `git push`.
