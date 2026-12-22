# Textos da app (SPEC.md §Překlady). As chaves são estáveis, só muda o texto.

language-name = Português

# Janela
close = Fechar

# Pasta de projetos
root-title = Pasta para os seus projetos
root-intro = O agente vai trabalhar só com esta pasta. Cada subpasta é um projeto.
root-chosen = Pasta escolhida:
root-becomes-projects = Estas subpastas vão passar a ser projetos e o agente terá acesso a elas:
root-use = Usar esta pasta
root-choose = Escolher outra pasta
picker-opening = A abrir…
root-default = Usar a pasta predefinida
root-change = Alterar
root-change-note = Os dados dos projetos da pasta atual ficam guardados. Voltam a valer se regressar a ela.
root-cancel = Voltar
root-retry = Tentar novamente
root-open = Abrir pasta
root-open-failed = Não é possível abrir a pasta: { $reason }
root-label = Pasta de projetos:
root-lost = A pasta de projetos não está disponível; o agente não pode trabalhar com os projetos agora.
root-overlaps-app = Não é possível usar esta pasta, porque contém ficheiros do BoxMyBot e o agente poderia alterar as suas definições. Escolha uma pasta só para projetos.
root-network = Não é possível usar uma pasta de rede, porque nela não funcionam o lixo nem a deteção de alterações. Escolha uma pasta neste computador.
root-not-folder = Isto não é uma pasta. Escolha uma pasta neste computador.
root-unavailable = A pasta não está disponível ({ $reason }). Verifique se existe e se tem acesso a ela.

# Projetos
projects = Projetos
projects-empty = Ainda não há nenhum projeto. Um projeto é uma subpasta desta pasta: crie-a no computador ou peça ao agente.
projects-duplicate = { $path }: a pasta “{ $name }” aparece duas vezes (só difere em maiúsculas/minúsculas)

projects-not-full-path = { $path }: em vez de “{ $name }” tem de estar o caminho completo da pasta do projeto
project-attach-changed = As pastas mudaram entretanto. Escolha a pasta novamente.

# Sobre a app
about = Sobre a app
about-version = Versão { $version }
about-author = Criado por NašeApka
about-news = Novidades
about-no-news = Ainda sem alterações
change-new = Novidade
change-improvement = Melhoria
change-change = Alteração
change-fix = Correção

# Definições
settings = Definições
settings-theme = Aspeto:
theme-system = Do sistema
theme-light = Claro
theme-dark = Escuro
settings-language = Idioma:
language-system = Do sistema
settings-update-check = Procurar atualizações
settings-autostart = Iniciar ao entrar na sessão
settings-uninstall = Desinstalar o BoxMyBot

# Desinstalação a partir da janela (Linux e macOS)
uninstall-title = Desinstalar { $app }
uninstall-text = A app vai fechar e ser removida do computador. As credenciais e os segredos guardados são sempre apagados.
uninstall-commands-run = Há comandos do agente a correr em segundo plano (por exemplo, um servidor web). A desinstalação termina-os.
uninstall-delete-data = Apagar também as definições e o Linux, incluindo tudo o que os projetos lá guardaram ({ $size })
uninstall-kept = As pastas dos projetos e as cópias de segurança no GitHub ficam.
uninstall-agents = Remova a ligação nos agentes: no Claude a extensão BoxMyBot, no Codex a secção [mcp_servers.boxmybot] do ficheiro config.toml.
uninstall-trash = Mover só a app para o lixo não apaga os dados nem as credenciais.
uninstall-confirm = Desinstalar
technical-detail = Detalhe técnico
uninstall-left = O BoxMyBot foi desinstalado, mas ficou algo no computador. As pastas dos projetos não foram alteradas.
uninstall-left-passwords = Não foi possível apagar as palavras-passe e os segredos guardados, porque o porta-chaves do sistema não está a correr ou está bloqueado. Apague-os na app Palavras-passe e chaves; o nome começa por boxmybot/.
uninstall-left-passwords-macos = Não foi possível apagar as palavras-passe e os segredos guardados, porque o porta-chaves do sistema não está disponível. Apague-os na app Acesso a Porta-chaves.
uninstall-left-other = Ficou: { $item }
uninstall-failed = A desinstalação falhou: { $reason }
uninstall-ok = OK
uninstall-done = { $app } foi desinstalado.
uninstall-data-kept = As definições e os dados ficaram; apague-os com uma nova instalação e desinstalação com a opção marcada.
# O que mais ficou após a desinstalação, frase própria da app; vazio = nada.
uninstall-done-note = As pastas dos projetos não foram alteradas. Remova a ligação nos agentes: no Claude a extensão BoxMyBot, no Codex a secção [mcp_servers.boxmybot] do ficheiro config.toml.
misplaced = O BoxMyBot não pode ser iniciado assim. Instale-o com o comando das instruções na página da app e inicie-o a partir da pasta Aplicações.
uninstall-not-installed = A app não está instalada no local habitual.

# Atualizações
update-available = Está disponível a versão { $version }
update-install = Atualizar
update-download = Transferir
update-failed = A atualização falhou: { $reason }
update-checksum-mismatch = a soma de verificação não coincide (esperado { $expected }, transferido { $actual })
update-size-mismatch = o tamanho não coincide (esperado { $expected } B, transferido { $actual } B)
update-bad-signature = a assinatura da versão não coincide com a chave da NašeApka
update-wrong-app = a descrição da versão pertence a outra app ({ $app })
update-bad-package = a descrição da versão tem um pacote inválido { $name }
update-not-supported = neste sistema a app não se atualiza sozinha
update-installer-failed = não é possível iniciar o instalador: { $reason }
update-replace-failed = não é possível instalar a nova versão, mantém-se a anterior: { $reason }

# Ícone e execução em segundo plano
tray-open = Abrir
tray-quit = Sair

# Menu da janela no macOS
menu-about = Sobre { $app }
menu-hide = Ocultar { $app }
menu-hide-others = Ocultar outros
menu-show-all = Mostrar tudo
menu-close-window = Fechar janela
menu-quit = Sair de { $app }
tray-error = { $app } – algo não funciona
tray-stopped = { $app } – trabalho parado
tray-stop-work = Parar o trabalho
tray-resume = Continuar
stop-work = Parar o trabalho
resume-work = Continuar
work-stopped = O trabalho está parado. Os agentes não podem fazer nada e o Linux está desligado até carregar em Continuar.
work-stopped-nothing = Não estava nada a correr.
work-stopped-transfer = Transferência interrompida no projeto { $project }: { $command } (ficheiros transferidos: { $files }, { $size }). O destino pode estar incompleto.
work-stopped-push = Envio interrompido no projeto { $project }: { $command } (enviado { $size }). A cópia de segurança pode estar incompleta.
work-stopped-command = Interrompido no projeto { $project }: { $command } (correu { $time })
ran-seconds = { $count } s
ran-minutes = { $count } min
tray-attention = { $app } – há um pedido à sua espera
notice-still-running = A app continua a correr na área de notificação. Para sair, use o menu do ícone.
notice-still-running-macos = A app continua a correr na barra superior. Para sair, use o menu do ícone.
notice-still-running-linux = A app continua a correr em segundo plano. Para sair, use o botão Sair na janela ou o menu do ícone, se o ambiente de trabalho o mostrar.
window-quit = Sair
notice-window-failed = Não foi possível abrir a janela.
notice-project-request = { $request }. Permita ou recuse na janela do BoxMyBot.
project-request-open = O agente { $client } pede acesso ao projeto { $project }
project-request-create = O agente { $client } pede para criar o projeto { $project }
project-request-create-template = O agente { $client } pede para criar o projeto { $project } a partir do modelo { $template }
grants = Projetos permitidos
grants-empty = Nenhum agente tem ainda um projeto permitido. O agente pede o projeto e o utilizador permite-o aqui na janela.
grant-line = { $project } – { $client }{ $count ->
    [1] { "" }
   *[other] , { $count } permissões
}, permitido { $granted }, último uso { $used }, expira dentro de { $days ->
    [one] { $days } dia
   *[other] { $days } dias
}
grant-revoke = Remover
notice-domain-request = O agente no projeto { $project } pede acesso a um endereço na internet. Permita ou recuse na janela do BoxMyBot.
core-lost = A app em segundo plano deixou de correr.
core-lost-advice = Clique em Iniciar novamente; se voltar a acontecer, reinicie o computador.
core-restart = Iniciar novamente
core-connection-failed = A ligação à app em segundo plano falhou: { $reason }
core-not-responding = A app em execução não responde: { $reason }
previous-version-still-running = A versão anterior da app não fechou em um minuto. Feche-a e inicie a app novamente.
core-still-running = A app em execução não fechou a tempo.
core-pipe-failed = Não é possível abrir a ligação para a janela: { $reason }
core-icon-failed = Não é possível mostrar o ícone da app: { $reason }
window-already-open = A janela da app já está aberta.
window-failed = Não foi possível abrir a janela: { $reason }
autostart-read-failed = Não é possível verificar o início ao entrar na sessão: { $reason }
autostart-write-failed = Não é possível alterar o início ao entrar na sessão: { $reason }
notifications-cleanup-failed = Não foi possível apagar o registo do remetente de notificações: { $reason }

# Linha de comandos
cli-unknown-argument = Argumento desconhecido: { $argument }
cli-no-background = Esta app não tem execução em segundo plano nesta plataforma.
cli-cleanup-only = --delete-data só vai com --uninstall e --uninstall-cleanup, --report só com --uninstall-cleanup

# Ficheiros
lock-failed = Não é possível usar o bloqueio { $path }: { $reason }
home-not-found = Não foi possível determinar a pasta pessoal do utilizador.
directory-failed = Não foi possível criar a pasta { $path }: { $reason }
settings-invalid = As definições da app estão danificadas, por isso não iniciou. Corrija o ficheiro { $path }, ou apague-o e escolha de novo a pasta de projetos. Detalhes: { $reason }
settings-read-failed = Não é possível ler as definições { $path }: { $reason }
settings-write-failed = Não é possível guardar as definições { $path }: { $reason }

# Segredos do projeto
secret-invalid-name = O nome só pode ter letras maiúsculas sem acentos, algarismos e sublinhado, e não pode começar por um algarismo.
secret-reserved-name = Este nome é usado pela app para configurar o ambiente. Escolha outro.
secret-too-short = O valor tem de ter pelo menos 4 caracteres; um mais curto não pode ser ocultado com segurança na saída.
secret-too-long = O valor é demasiado longo. Cabem no máximo 2560 bytes (uma letra acentuada ocupa dois).
secret-invalid-value = O valor contém um carácter não permitido.

# Servidor MCP local e conector
mcp-failed = Não é possível iniciar o servidor MCP: { $reason }
mcp-tool-failed = A ferramenta falhou devido a um erro na app.
mcp-stop-timeout = as chamadas em curso não terminaram a tempo
connector-not-running = { $app } não está a correr. Inicie-o e tente novamente.
connector-interrupted = A ligação a { $app } foi interrompida. A chamada pode ter sido executada; verifique o resultado antes de repetir.
connector-unsupported = O conector { $connector } não pode ser usado com esta versão da app ({ $app }). Prepare a ligação novamente seguindo as instruções na janela da app.
connector-session-lost = A nova versão da app não continua a sessão original. Reinicie o agente.

# Agentes ligados
agents = Agentes
agents-empty = Ainda nenhum agente se ligou.
agent-seen = { $name }: última ligação { $when }
ago-now = agora mesmo
ago-minutes = há { $count } min
ago-hours = há { $count } h
ago-days = { $count ->
    [1] há 1 dia
   *[other] há { $count } dias
}

# Instruções para ligar agentes
agent-setup-open = Ligar agente
agent-setup-choice = Ligação ao agente
agent-setup-choice-text = Que agente quer ligar? Pode ligar os dois.
agent-setup-terminal = As instruções valem para a app Claude Desktop (chat e separador Code) e para ChatGPT/Codex. Não cobrem o Claude Code no terminal.
agent-setup-title = Ligação: { $agent }
agent-setup-next = Continuar
agent-setup-back = Voltar
agent-setup-skip = Saltar
agent-setup-done = Concluído
agent-setup-step = { $number }. { $text }
agent-setup-author = NašeApka
agent-setup-extension = Trabalho do agente com os seus projetos através do BoxMyBot: ficheiros, comandos num Linux separado e navegador.
agent-setup-claude-extension = Instale a extensão
agent-setup-claude-extension-text = A app guarda a extensão boxmybot.mcpb nas Transferências e mostra-a. Não abra o ficheiro; instale-o no Claude seguindo os passos abaixo.
agent-setup-save-extension = Guardar extensão
agent-setup-extension-saved = Guardado: { $path }
agent-setup-install-settings = No Claude, clique no seu nome em baixo à esquerda e escolha Settings.
agent-setup-install-extensions = Escolha Desktop app, depois Extensions e Advanced settings.
agent-setup-install-file = Clique em Install extension, nas Transferências escolha boxmybot.mcpb e clique em Preview.
agent-setup-install-confirm = Clique em Install e, na janela seguinte, confirme Install.
agent-setup-extension-not-shown = A extensão está guardada em { $path }, mas não foi possível mostrá-la na pasta. ({ $reason })
agent-setup-codex-copy = Copie a ligação
agent-setup-codex-copy-text = As suas opções atuais no texto mantêm-se; só se acrescenta a ligação ao BoxMyBot.
agent-setup-only-ours = Não é possível ler o ficheiro { $path }, por isso aqui está só a parte do BoxMyBot. ({ $reason })
agent-setup-copy = Copiar
agent-setup-copied = Copiado
agent-setup-paste = Cole o texto no ficheiro de definições
agent-setup-paste-text = Abra o ficheiro, selecione todo o conteúdo ({ $keys }), cole o texto copiado no lugar dele e guarde. A app não escreve no ficheiro.
agent-setup-paste-part = Abra o ficheiro e acrescente-lhe a parte copiada. Não apague o resto do ficheiro.
agent-setup-paste-notepad = Se o Bloco de Notas propuser criar o ficheiro, escolha Sim.
agent-setup-open-file = Abrir ficheiro
agent-setup-file-missing = O ficheiro { $path } ainda não existe. Inicie primeiro o agente, ou crie o ficheiro num editor de texto e cole nele o texto copiado.
agent-setup-restart = Reinicie o agente
agent-setup-restart-text = Feche completamente o { $agent }, também no ícone junto ao relógio, e inicie-o novamente. Depois peça-lhe: “Lista os meus projetos no BoxMyBot.”
agent-setup-waiting = À espera da ligação
agent-setup-late = { $agent } ainda não se ligou. Verifique se fez todos os passos, feche completamente o agente e inicie-o novamente.
agent-setup-again = Tentar novamente
agent-setup-connected = Ligado: { $agent }, última vez { $when }
agent-setup-other = Ligou-se { $agent } ({ $when }). A app não conhece este agente.
agent-setup-know = Bom saber
agent-setup-know-project = No início do chat, o agente pede um projeto. Permite ou recusa o pedido na janela do BoxMyBot e pode remover a permissão a qualquer momento.
agent-setup-know-tools = O agente pode perguntar se pode usar as ferramentas do BoxMyBot. Permita-as.
agent-setup-know-outside = O BoxMyBot só controla o que o agente faz através dele. O que mais o agente pode fazer define-se no próprio agente.
agent-setup-know-liability = O BoxMyBot não é responsável pelas consequências do que permitir ao agente.
agent-setup-remove-claude = Para remover a ligação no Claude: Settings, Desktop app, Extensions, BoxMyBot, Uninstall.
agent-setup-remove-codex = Para remover a ligação, apague a secção [mcp_servers.boxmybot] do ficheiro de definições.
instructions-title = Texto para as instruções do projeto no Claude ou ChatGPT (opcional)
instructions-text = Neste projeto trabalha através do BoxMyBot, projeto { $project }.

request-title = O agente pede acesso a um endereço na internet
request-project = Projeto: { $project }
request-address = { $domain } · { $protocol } · porta { $port }
request-reason = O agente justificou assim:
request-wildcard = O asterisco permite todos os endereços terminados em .{ $base }, mas não o próprio { $base }.
request-risk-data = O agente pode enviar dados do projeto para o endereço permitido.
request-risk-ssh = Permitir transferir ficheiros por SSH permite também executar comandos nesse servidor, se o servidor o permitir.
request-risk-tcp = Noutra ligação TCP, a app não sabe o que é transferido.
request-risk-uploads = Qualquer pessoa pode carregar conteúdo nestes endereços; o agente pode transferir daqui tudo o que alguém lá colocou.
request-set = O endereço pertence ao conjunto { $set }: { $hosts }
request-allow = Permitir
request-deny = Recusar
request-allow-set = Permitir todo o conjunto { $set }
settings-ui-mode = Modo da janela:
ui-mode-beginner = principiante
ui-mode-advanced = avançado
detail-back = Voltar aos projetos
detail-file-invalid = O ficheiro projects.yaml tem um erro; vale a sua última versão correta: { $reason }
detail-published = Endereços disponibilizados
detail-published-none = O agente ainda não disponibilizou nenhum site.
detail-open-risk = A página foi criada pelo agente; os endereços permitidos não se aplicam a ela no seu navegador.
detail-open = Abrir
detail-unpublish = Desligar
detail-port-occupied = A porta fixa { $port } está ocupada por outro programa. O site está temporariamente noutro endereço.
detail-exceptions = Endereços permitidos além da lista predefinida
detail-exceptions-none = Ainda não há endereços permitidos.
detail-from-agent = sugerido pelo agente
detail-remove = Remover
detail-domain-hint = por exemplo example.com
detail-add = Adicionar
detail-domain-address = Introduza só o domínio: { $domain }
detail-domain-ip = Não é possível permitir um endereço numérico; introduza um nome, por exemplo example.com.
detail-domain-invalid = Domínio inválido. Introduza um nome como example.com ou *.example.com.
detail-wildcard-protocol = O asterisco só pode ser usado com os protocolos https e http.
detail-port-invalid = A porta tem de ser um número de 1 a 65535; no protocolo tcp é obrigatória.
detail-sets = Conjuntos de endereços
detail-set-newer = Nova versão do conjunto. Entram: { $added }. Saem: { $removed }.
detail-set-accept = Aceitar a nova versão
detail-blocked = Ligações bloqueadas (marque para permitir)
detail-blocked-none = Ainda não há ligações bloqueadas.
detail-blocked-allow = Permitir
detail-default-list = Lista predefinida (vale para todos os projetos)
detail-open-file = Abrir ficheiro de configuração
reason-not-allowed = o domínio não está permitido
reason-protocol-not-allowed = o domínio só está permitido para outro protocolo ou porta
reason-local-network = leva à rede local; só pode ser permitido indicando o nome exato
reason-this-computer = o endereço deste computador nunca está disponível
reason-address-without-name = ligação a um endereço sem nome
detail-init-git = Ativar o git
detail-no-git = Os ficheiros deste projeto não estão protegidos. O que o agente substituir ou apagar não pode ser revertido no BoxMyBot. Coloque no projeto cópias, não os únicos originais, e ative o registo de versões.
detail-secrets = Segredos
detail-secrets-warning = O agente pode obter estes segredos, porque os seus comandos os recebem. Guarde só dados com permissões limitadas, fáceis de invalidar.
detail-secrets-empty = O projeto ainda não tem nenhum segredo.
detail-secrets-hint = Os comandos do projeto recebem o segredo como variável de ambiente com o mesmo nome. Depois de guardado, o valor já não é mostrado; só pode ser substituído ou apagado. A alteração vale para comandos iniciados depois.
secret-name = Nome
secret-value = Valor
secret-save = Guardar segredo
secret-replace = Substituir
secret-delete = Apagar
secrets-unavailable = O armazenamento de palavras-passe do sistema não está disponível; não é possível guardar segredos nem passá-los aos comandos.
secrets-unavailable-linux = O armazenamento de palavras-passe do sistema não está disponível; não é possível guardar segredos nem passá-los aos comandos. Desbloqueie o porta-chaves na app Palavras-passe e chaves, ou termine a sessão e entre de novo. Depois abra novamente este projeto.
secrets-read-failed = Não foi possível ler os segredos do armazenamento de palavras-passe: { $reason }
detail-grants = Permissões dos agentes
detail-grants-empty = Nenhum agente tem este projeto permitido.
antivirus-blocked = O Linux não iniciou: o sistema bloqueou uma parte do BoxMyBot ({ $component }). Provavelmente foi o antivírus.
installation-incomplete = O Linux não iniciou: falta { $component } na instalação do BoxMyBot. A instalação está incompleta; instale o BoxMyBot novamente.
antivirus-copy = Copiar texto para a IA
antivirus-copied = O texto está na área de transferência. Cole-o no Claude ou noutro assistente de IA.
antivirus-unknown = o sistema não indica nenhum
antivirus-sha-unknown = não foi possível determinar; encontra-o na descrição da versão
antivirus-ai-text =
    Ajuda-me, por favor, com a aplicação BoxMyBot da NašeApka. O sistema não iniciou uma das suas partes; provavelmente foi bloqueada pelo antivírus.

    Parte: { $component }
    O que o sistema indica: { $reason }
    Antivírus: { $antivirus }
    Pasta da aplicação: { $folder }
    Versão da aplicação: { $version }
    Versão no GitHub: { $release }
    Impressão digital SHA-256 publicada do ficheiro: { $sha }

    Explica-me passo a passo:
    1. Como verifico que o ficheiro no disco tem exatamente esta impressão digital SHA-256 publicada (se o ficheiro faltar, como o recupero reinstalando).
    2. Só se a impressão digital coincidir: como permito no meu antivírus apenas a pasta da aplicação BoxMyBot, nada mais.
    3. Como comunico um falso positivo ao fabricante do antivírus.
    Não quero desligar o antivírus; por favor, não o desliguemos nem temporariamente.
missing-title = Pasta do projeto não encontrada
missing-text = A pasta do projeto { $project } desapareceu. O BoxMyBot não apagou nada e terminou o trabalho dos agentes no projeto.
missing-path = Localização original: { $path }
missing-attach = Associar a “{ $folder }”
missing-attach-other = Escolher outra pasta…
missing-no-free = Na pasta principal não há nenhuma pasta sem dados próprios.
missing-deleted = Apaguei a pasta – apagar os dados
missing-still-gone = A pasta continua a não estar no caminho original. Volte a colocá-la lá ou escolha outra opção.
missing-will-return = Vou repor a pasta no lugar
missing-cancel-hint = Cancelar = decido mais tarde, o aviso volta a aparecer.
missing-delete-confirm = Apagar definitivamente os dados do projeto { $project }? São apagadas as definições e permissões no BoxMyBot e a pasta pessoal e o utilizador do projeto no Linux. A cópia de segurança no GitHub fica.
missing-delete-yes = Sim, apagar os dados
missing-delete-back = Voltar
missing-row = { $project } – pasta não encontrada
missing-delete-data = Apagar dados
linux-disk-size = O disco do Linux ocupa { $size } no computador (verificado { $when }).
detail-home-size = Espaço no Linux: a pasta pessoal do projeto ocupa { $size } (verificado { $when }).

# Diagnóstico
diag-title = Verificar se tudo funciona
diag-open = Verificar se tudo funciona
diag-progress = Passo { $step } de { $count }
diag-waiting = à espera
diag-again = Executar novamente
diag-running = em curso…
diag-ok = ok
diag-done-ok = Tudo funciona.
diag-done-partial = Tudo o essencial funciona, { $count ->
    [one] não foi possível verificar 1 passo
   *[other] não foi possível verificar { $count } passos
}. O motivo está junto ao passo; execute a verificação novamente.
diag-done-failed = Alguns passos falharam. Em cada um está indicado o que fazer.
diag-copy-ai = Copiar texto para a IA
diag-open-page = Abrir página de teste
diag-skipped = ignorado, porque o passo { $step } falhou
diag-step-linux = Linux
diag-step-files = Ficheiros
diag-step-command = Comando
diag-step-web = Servidor web
diag-step-internet = Internet
diag-step-allowed = Domínio permitido
diag-step-denied = Domínio não permitido
diag-step-browser = Navegador habitual
diag-step-agent = Agente
diag-advice-linux = O Linux no BoxMyBot não arrancou. Reinicie o computador e execute a verificação novamente; se voltar a acontecer, copie o texto para a IA.
diag-advice-files = O Linux não vê os ficheiros corretamente. Execute a verificação novamente; se voltar a acontecer, copie o texto para a IA.
diag-advice-command = O comando no Linux não devolveu o resultado esperado. Execute a verificação novamente; se voltar a acontecer, copie o texto para a IA.
diag-advice-web = Não é possível abrir neste computador o servidor web do Linux. Verifique se outro programa bloqueia endereços locais e execute a verificação novamente.
diag-advice-built-in-browser = O servidor web funciona, mas o navegador integrado do BoxMyBot não iniciou ou não mostrou a página, por isso o agente não vai ver o aspeto das páginas. Use Copiar texto para a IA e peça ajuda.
diag-advice-internet = O computador não está ligado à internet. Verifique o Wi-Fi ou o cabo e execute a verificação novamente.
diag-advice-allowed = A internet funciona, mas a app bloqueou a ligação a partir do Linux. Copie o texto para a IA e envie-o ao suporte.
diag-advice-denied = A app deixou passar uma ligação para um endereço não permitido. Pare o trabalho dos agentes e contacte o suporte.
diag-advice-browser = A página de teste não respondeu a partir do navegador. Clique em Abrir página de teste e deixe-a carregar.
diag-browser-waiting = Clique em Abrir página de teste; à espera do navegador.
diag-browser-not-clicked = não verificado: ninguém clicou em Abrir página de teste ou a página não respondeu em 30 s
diag-advice-agent = ainda não ligado – ligue o Claude ou o Codex ao BoxMyBot e execute a verificação novamente
diag-work-stopped = O trabalho está parado; a verificação pode ser executada depois de carregar em Continuar.
diag-test-url = Abra no navegador a página de teste (espera de 60 s): { $url }

# Servidores remotos
remote-title = Servidores remotos
remote-empty = O projeto não tem nenhum servidor remoto. O agente pode sugerir um servidor, ou pode adicioná-lo aqui.
remote-add = Adicionar servidor
remote-edit = Editar
remote-delete = Apagar
remote-test = Testar ligação
remote-testing = A testar a ligação…
remote-test-ok = A ligação funciona.
remote-waiting = à espera de confirmação
remote-confirmed = confirmado
remote-no-secret = falta a palavra-passe ou a chave
remote-name = Nome
remote-protocol = Protocolo
remote-host = Servidor
remote-port = Porta
remote-user = Utilizador
remote-auth = Autenticação
remote-auth-password = Palavra-passe
remote-auth-key = Chave
remote-password = Palavra-passe
remote-password-keep = A palavra-passe está guardada; preencha só para a alterar.
remote-dir = Pasta no servidor
remote-permission = O agente pode
remote-perm-read = só ler
remote-perm-write = ler e carregar
remote-perm-delete = ler, carregar e apagar
remote-write-warning = Carregar substitui um ficheiro com o mesmo nome no servidor.
remote-host-keys = Inserir manualmente as impressões digitais do servidor (SHA256:… ou linhas known_hosts)
remote-host-keys-later = O BoxMyBot mostra-lhe a impressão digital do servidor para confirmar na primeira ligação.
remote-dir-hint = O agente não consegue sair desta pasta.
remote-error-name = Preencha o nome, no máximo 60 caracteres.
remote-error-host = Preencha o endereço do servidor, p. ex. ftp.example.cz, sem caminho nem espaços.
remote-error-user = Preencha o utilizador.
remote-error-dir = Introduza o caminho completo a começar por barra, p. ex. /www, sem “..”.
remote-error-host-keys = As impressões digitais não estão no formato correto. Cada linha deve ser SHA256:… ou uma linha known_hosts.
remote-new-key = Criar chave
remote-public-key = Coloque a chave pública no servidor (em ~/.ssh/authorized_keys):
remote-copy = Copiar
remote-save = Guardar e confirmar
remote-cancel = Cancelar
remote-trust = Confirmar impressão digital { $fingerprint }
remote-advice-unreachable = O servidor não está acessível. Verifique o endereço e a porta.
remote-advice-host-key = O servidor apresentou uma impressão digital desconhecida. Verifique-a junto do fornecedor do servidor e confirme-a.
remote-advice-host-key-changed = A impressão digital do servidor mudou! Confirme com o fornecedor que a alteração está correta e só depois a confirme.
remote-advice-certificate = O servidor não tem um certificado válido para este endereço. A app não transfere por ligações não cifradas.
remote-advice-login = A autenticação falhou. Verifique o nome e a palavra-passe; com chave, coloque a chave pública no servidor.
remote-advice-missing-dir = A pasta no servidor não existe. Verifique o caminho.
remote-advice-permission = Faltam permissões para a pasta. Verifique os direitos junto do fornecedor.
remote-advice-other = A ligação falhou. O motivo está indicado por baixo do conselho.

# Modelos
templates-title = Modelos de projeto
templates-empty = Ainda não foi adicionado nenhum modelo. Um modelo é um ficheiro zip do autor de um curso ou de um colega.
templates-add = Adicionar modelo…
templates-drop-hint = Também pode arrastar o ficheiro do modelo para a janela.
templates-remove = Remover
templates-prompt = Prompt inicial
templates-new-project = Novo projeto a partir de modelo
templates-new-name = Nome da pasta
templates-choose = Escolha um modelo
templates-create = Criar projeto
templates-refused = Não é possível adicionar o modelo. { $reason }
template-bad-zip = O ficheiro não é um zip válido ou está danificado. Transfira-o novamente.
template-too-big = O modelo tem mais de 50 MB.
template-not-template = O ficheiro não é um modelo do BoxMyBot: falta-lhe a descrição do modelo boxmybot-template.yaml.
template-outside = O modelo contém um ficheiro fora da sua pasta ({ $name }). Um modelo assim não pode ser adicionado com segurança; peça ao autor que o corrija.
template-link = O modelo contém uma ligação para outro ficheiro ({ $name }); ligações não são permitidas em modelos.
template-file-too-big = O ficheiro { $name } no modelo tem mais de 100 MB.
template-unpacked-too-big = O modelo descompactado tem mais de 1 GB.
template-git = O modelo contém uma pasta .git, que não deve estar num modelo. Peça ao autor que o corrija.
template-missing-file = Falta no modelo o ficheiro { $name }, referido na sua descrição. Peça ao autor que o corrija.
template-not-utf8 = O ficheiro { $name } no modelo não é texto com codificação UTF-8.
template-secret-value = O modelo só pode conter nomes de segredos, não palavras-passe nem os seus valores. Peça ao autor do modelo que o corrija.
template-bad-manifest = A descrição do modelo (boxmybot-template.yaml) tem erros; peça ao autor que a corrija. Detalhes: { $detail }
template-bad-id = O identificador do modelo (id) só pode ter letras minúsculas a-z, algarismos e hífen.
template-older = Tem adicionada a versão { $added }; a versão { $version } não é mais recente e não pode ser adicionada.
template-gone = O modelo { $template } já não está adicionado, por isso não é possível criar o projeto a partir dele.
template-agree-first = Primeiro confirme que aceita a licença.
templates-about = Autor { $author }, versão { $version }
templates-has-settings = O modelo contém definições do projeto; ao criar o projeto vai vê-las e confirmá-las.
templates-protected = Estes ficheiros podem executar comandos no computador por si só. Marque só os que considera fiáveis; os outros não são criados no projeto:
templates-license = Licença do modelo
templates-agree = Aceito a licença
templates-add-confirm = Adicionar modelo
templates-settings = Definições do modelo
templates-settings-hint = O modelo sugere estas definições do projeto. Valem depois de as confirmar; desmarque os itens que não quer.
templates-item-network = Permitir o endereço ou conjunto { $item }
templates-item-server = Servidor remoto { $item } (a palavra-passe é preenchida em Servidores remotos)
templates-item-package = Instalar no Linux { $item }
templates-item-secret = Preencha o segredo { $item }
templates-item-notes = Instruções para o agente: { $item }
templates-apply = Usar definições
template-settings-waiting = À espera da confirmação das definições do modelo
template-settings-request = O projeto { $project } está à espera da confirmação das definições do modelo
template-settings-show = Mostrar
templates-skip = Não usar

# Eliminação e recuperação
delete-project = Apagar projeto
delete-project-title = Apagar o projeto { $name }?
delete-project-text = A pasta do projeto vai para o lixo do sistema, de onde a pode recuperar (a pasta recuperada é um novo projeto).
    É apagado definitivamente: pasta pessoal no Linux, segredos, endereços permitidos e ligações bloqueadas, servidores remotos com palavras-passe e chaves, definições e portas.
    O repositório no GitHub fica.
delete-project-confirm = Apagar projeto
delete-project-trash-failed = Não é possível mover a pasta para o lixo; nada foi apagado: { $reason }
delete-project-done = O projeto foi apagado; a pasta está no lixo.
delete-project-unpushed = As últimas alterações do projeto ainda não têm cópia de segurança no GitHub. Depois de apagar, ficam só na pasta no lixo.
delete-project-maybe-unpushed = As últimas alterações do projeto talvez ainda não tenham cópia de segurança no GitHub. Depois de apagar, ficam só na pasta no lixo.
reset-env = Repor ambiente
reset-env-title = Repor o ambiente do projeto { $name }?
reset-env-text = É apagada a pasta pessoal do projeto no Linux: ambiente Python, ferramentas instaladas do projeto e ficheiros temporários. Os comandos em execução e os servidores disponibilizados do projeto terminam. A pasta do projeto no computador não é alterada.
reset-env-confirm = Repor ambiente
reset-env-done = O ambiente do projeto foi reposto; o agente prepara-o de novo no próximo trabalho.
cancel = Cancelar
diag-test-page = BoxMyBot: a página de teste funciona, pode fechar a janela.
template-first-state = Projeto do modelo { $name } { $version }

# Ecrã inicial
welcome-title = Bem-vindo ao BoxMyBot
welcome-text = O BoxMyBot dá ao agente acesso só à pasta de projetos e executa os comandos num Linux separado. Quem quiser os seus dados o mais separados possível do agente pode usar o BoxMyBot numa conta própria do computador: assim o agente não vê nada da sua conta habitual, mesmo que haja um erro na app. Nesta conta é mais cómodo; numa conta separada é mais seguro.
welcome-this-account = Aceito, continuar nesta conta
welcome-separate = Quero uma conta separada
welcome-license = Ao continuar, aceita a licença da app. A app é fornecida tal como está, sem garantia.
welcome-license-show = Mostrar licença
welcome-license-title = Licença
welcome-license-failed = Não é possível mostrar a licença, porque o ficheiro falta na instalação ou não pode ser lido. Sem ele a app não está completa. Instale o BoxMyBot novamente.
welcome-continue = Continuar
welcome-separate-text = Copie este texto para o Claude ou outro assistente de IA. Vai guiá-lo na criação da conta e na instalação do BoxMyBot nela. Depois remova o BoxMyBot desta conta.
welcome-copy = Copiar
welcome-uninstall = Remover o BoxMyBot desta conta
welcome-back = Voltar
welcome-in-powershell = no PowerShell
welcome-in-terminal = no terminal
welcome-ai-text = Ajuda-me, por favor, passo a passo no sistema { $system } a:
    1. criar uma nova conta do computador sem direitos de administrador, só para trabalhar com um agente de IA,
    2. mudar para ela,
    3. { $where } instalar o BoxMyBot com este comando:
    { $command }
    Explica de forma simples, não sou técnico.

# Estado do trabalho no projeto
activity-idle = O agente não está a trabalhar
activity-working = A trabalhar: { $client }
activity-last = { $client } da última vez { $ago }
activity-linux-running = Linux a correr
activity-linux-starting = Linux a iniciar
activity-linux-unused = O Linux está a correr; este projeto ainda não o usa
activity-linux-work-stopped = O Linux está desligado; o trabalho está parado
activity-linux-stopped = O Linux está desligado; inicia com o próximo pedido do agente
activity-background = Comandos em segundo plano: { $count }
activity-connected = Agentes ligados: { $count }

# Linux na janela
tray-stop-linux = Desligar o Linux
settings-memory = Memória para o Linux
settings-memory-mb = { $mb } MB
settings-memory-hint = Mais memória ajuda comandos exigentes. Tem efeito no próximo arranque do Linux. Oferece-se no máximo metade da memória do computador.
linux-title = Linux
linux-stop = Desligar o Linux
linux-stop-title = Desligar o Linux?
linux-stop-text = Há comandos do agente a correr em segundo plano (por exemplo, um servidor web). Desligar o Linux termina-os e os endereços disponibilizados deixam de funcionar. O próximo pedido do agente volta a iniciar o Linux.
linux-stop-confirm = Desligar o Linux
quit-title = Sair do BoxMyBot?
quit-text = Há comandos do agente a correr em segundo plano (por exemplo, um servidor web). Sair do BoxMyBot termina-os e os endereços disponibilizados deixam de funcionar.
quit-confirm = Sair
secret-saving = A guardar…
secret-save-failed = Não foi possível guardar nem eliminar o segredo { $name }. { $reason } Código de erro: { $code }
secret-deleting = A apagar…
secret-delete-title = Apagar segredo?
secret-delete-text = Apagar o segredo { $name }? O valor não poderá ser recuperado; a app não o tem em mais lado nenhum.

## Cópia de segurança no GitHub (features/github/backup.md)
github-open = Cópia no GitHub
github-title = Cópia no GitHub
github-intro = Pode fazer cópia de segurança dos projetos em repositórios privados no GitHub, incluindo todos os estados e versões guardados. Primeiro ligue a sua conta GitHub. Inicia sessão no navegador; o BoxMyBot não vê a sua palavra-passe do GitHub.
github-no-account = Ainda não tem conta no GitHub?
github-signup = Criar conta grátis
github-connect = Ligar GitHub
github-starting = A preparar o início de sessão…
github-code-intro = Na página do GitHub, introduza este código e confirme o acesso para o BoxMyBot:
github-copy-open = Copiar código e abrir o GitHub
github-copied = O código está na área de transferência; cole-o na página.
github-waiting = À espera da confirmação no GitHub…
github-denied = O acesso não foi autorizado no GitHub. Pode tentar novamente.
github-expired = O código expirou antes de confirmar o acesso. Tente novamente.
github-try-again = Tentar novamente
github-connected = Conta GitHub ligada: { $login }
github-connected-hint = A cópia de segurança ativa-se no detalhe do projeto.
github-disconnect = Desligar GitHub
github-disconnect-confirm = Depois de desligar, os projetos deixam de ser enviados para o GitHub. Nem os projetos nem os repositórios no GitHub são apagados.
github-back = Voltar
github-disconnected = O GitHub está desligado. Também pode revogar o acesso diretamente no GitHub:
github-revoke = Abrir permissões de aplicações no GitHub

# Cópia de segurança do projeto no GitHub (github/R3, github/R5, github/R9, github/R10)
backup-title = Cópia no GitHub
backup-last = Última cópia: { $when }
backup-never = A cópia está ativa; ainda nada foi enviado.
backup-repository = Repositório: { $repository }
backup-turn-on = Ativar cópia
backup-turn-off = Desativar cópia
backup-off = A cópia está desativada. O agente não a volta a ativar sozinho. Repositório: { $repository }
backup-connect-first = A cópia pode ser ativada depois de ligar o GitHub na janela Cópia no GitHub.
backup-not-connected = O GitHub não está ligado; as alterações não são enviadas. Ligue-o na janela Cópia no GitHub.
backup-unpushed = As últimas alterações talvez ainda não tenham cópia. Peça ao agente que as guarde e envie.
backup-copy-message = Copiar mensagem para o agente
backup-agent-message = No projeto “{ $name }”, guarda por favor o estado atual e envia-o para a cópia de segurança no GitHub.
backup-confirm-title = Ativar a cópia do projeto { $name }?
backup-confirm-text = O projeto já tem git próprio. Será enviado para o GitHub todo o histórico, incluindo ficheiros já apagados do projeto. As ligações e ramos existentes não mudam.
backup-reading = A verificar os repositórios do projeto no GitHub…
backup-where = Para onde fazer a cópia:
backup-new-repository = Para um novo repositório privado
backup-new-only = A cópia vai para um novo repositório privado.
backup-failed = Não foi possível ativar ou desativar a cópia: { $reason }
backup-request-title = O agente pede cópia de segurança do projeto
backup-request-text = O agente quer ativar a cópia do projeto { $project } no GitHub. O projeto tem git próprio, por isso a decisão é sua.
backup-request-open = Abrir e decidir
notice-backup-request = O agente pede cópia de segurança do projeto { $project } no GitHub.
withheld-intro = A app não escreveu estes ficheiros do GitHub na pasta. Os programas no computador podem executar comandos por si só com base neles. Adicione-os só se os compreender.
withheld-show = Mostrar
withheld-title = Ficheiro { $path } do GitHub
withheld-warning = Os programas no computador (editor, agente) podem executar comandos por si só com base neste ficheiro. Adicione-o só se compreender e concordar com o conteúdo.
withheld-add = Adicionar ficheiro ao projeto
withheld-read-failed = Não foi possível ler o ficheiro: { $reason }
withheld-binary = Ficheiro binário, { $size } bytes. O conteúdo não pode ser mostrado.
withheld-failed = Não foi possível adicionar o ficheiro: { $reason }
download-open = Transferir projetos do GitHub
download-title = Transferir projetos do GitHub
download-intro = Escolha os repositórios. Cada um é transferido para uma nova pasta na pasta principal de projetos, com todo o histórico e a cópia ativa. As pastas existentes não mudam.
download-reading = A carregar repositórios do GitHub…
download-read-failed = Não foi possível carregar os repositórios: { $reason }
download-search = Procurar:
download-none = A conta não tem repositórios.
download-start = Transferir selecionados ({ $count })
download-progress = Transferência de projetos
download-waiting = { $repository }: à espera
download-running = { $repository }: a transferir…
download-done = { $repository }: transferido
download-exists = { $repository }: ignorado, já existe uma pasta com este nome
download-failed = { $repository }: falhou ({ $reason })
github-token-missing = O GitHub não está ligado. Ligue-o novamente na janela Cópia no GitHub.
backup-missing = O projeto não tem a cópia ativada.

# Cópia das definições (backup/R1, backup/R6, backup/R7)
settings-backup-title = Cópia das definições
settings-backup-connect = A cópia das definições pode ser ativada depois de ligar o GitHub na janela Cópia no GitHub.
settings-backup-working = A trabalhar com o GitHub…
settings-backup-off = A cópia das definições está desativada.
settings-backup-what = A app cria um repositório privado no seu GitHub e guarda nele a lista de projetos, as exceções de rede e os servidores remotos. As palavras-passe e os segredos só entram na cópia cifrados com o código de recuperação, depois de o criar.
settings-backup-turn-on = Ativar cópia
settings-backup-not-now = Agora não
settings-backup-on = A cópia das definições está ativa.
settings-backup-updated = Última atualização: { $when }
settings-backup-failed = Não foi possível atualizar a cópia das definições. A app volta a tentar sozinha.
settings-backup-gone = O repositório da cópia no GitHub desapareceu. A app não o volta a criar sem si; desative e ative de novo a cópia.
settings-backup-retry = Tentar novamente
settings-backup-into = Fazer cópia para
settings-backup-add = Criar outra cópia
settings-backup-name = Nome da cópia:
settings-backup-name-hint = A cópia é criada neste repositório, ao lado das outras. O nome tem de ser único, no máximo 60 caracteres.
settings-backup-name-invalid = O nome da cópia tem de ter de 1 a 60 caracteres e não pode ser igual ao de outra cópia.
settings-backup-create = Criar
settings-backup-choose = Há várias cópias no GitHub. Escolha para qual este computador vai fazer cópia:
settings-backup-continue = Continuar
settings-backup-last-from = última cópia { $when }, do computador { $computer }
settings-backup-empty = ainda vazia
settings-backup-other = Outro computador já fez cópia para { $name }. As cópias vão substituir-se. Vale o estado do computador que fez cópia por último.
settings-backup-turn-off = Desativar cópia
settings-backup-off-text = A cópia vai ser desativada. O repositório no GitHub fica, com o seu histórico; pode apagá-lo no GitHub nas definições dele (Settings → Danger zone).
settings-backup-main = Cópia principal

# Recuperação a partir da cópia (backup/R5)
settings-backup-offer = Ligou o GitHub. Fazer cópia das definições?
settings-backup-consent = Aceito a cópia das definições
restore-title = Recuperar da cópia
restore-one = No GitHub existe a cópia { $name } ({ $when }).
restore-choose = Há várias cópias no GitHub. Escolha de qual recuperar:
restore-start = Recuperar da cópia
restore-done = A recuperação da cópia foi concluída.
restore-templates = Modelos recuperados: { $count }
restore-downloads = A transferir projetos com cópia: { $count }. O progresso está acima.
restore-missing = Estes projetos não têm cópia e a pasta não está no computador, por isso não foram recuperados:
restore-without-code = Sem o código de recuperação, as palavras-passe e os segredos não foram recuperados. Introduza-os de novo no detalhe do projeto:
restore-secret = { $name } (projeto { $project })
restore-offers-hint = Os endereços permitidos e os servidores remotos da cópia valem depois de os confirmar no detalhe do projeto.
restore-close = Concluído
restore-root-title = Pasta de projetos da cópia
restore-root-text = A cópia usava a pasta de projetos { $folder }. Usá-la também neste computador?
restore-root-use = Usar esta pasta
restore-offer-title = Permissões da cópia
restore-offer-text = A cópia contém endereços permitidos e servidores remotos deste projeto. Valem depois de os confirmar.
restore-offer-domains = Endereços permitidos
restore-offer-set = conjunto { $set }
restore-offer-servers = Servidores remotos
restore-offer-all = Confirmar tudo de uma vez
restore-offer-picked = Confirmar selecionados

# Alterações e versões no detalhe (github/R14, github/R15, github/R16)
changes-title = Alterações e versões
changes-no-git = As alterações e versões só são guardadas em projetos com git.
changes-init-git = Ativar versões
changes-unknown = O estado das alterações aparece quando o Linux estiver a correr. O Linux não é iniciado só para mostrar isto.
changes-stale = Último estado conhecido ({ $when }); o Linux não está a correr.
changes-error = A operação falhou: { $reason }
changes-unusual = O git está num estado invulgar: { $reason }
changes-current = Alteração em curso
changes-current-line = { $name } · criada { $date } · estados guardados: { $states }
changes-none = Não há nenhuma alteração em curso.
changes-accept = Aceitar
changes-postpone = Adiar
changes-discard = Descartar
changes-conflict = Não é possível aceitar a alteração devido a um conflito. O ramo principal não mudou. O conflito está nos ficheiros:
changes-conflict-message = No projeto “{ $name }” não é possível aceitar a alteração “{ $change }” devido a um conflito. Resolve o conflito, guarda o estado e aceita de novo a alteração, por favor.
changes-postponed = Alterações adiadas
changes-postponed-line = { $name } · adiada, criada { $date }
changes-resume = Continuar
changes-versions = Versões
changes-no-versions = Ainda não há versões.
changes-version-line = Versão { $number } · { $date }
changes-unversioned = O ramo principal tem alterações aceites sem versão.
changes-create-version = Criar versão
changes-files = Ficheiros do projeto
changes-restore = Voltar a um estado anterior
changes-restore-hint = Repõe os ficheiros num estado guardado da alteração em curso, numa alteração aceite ou numa versão. O estado atual é guardado primeiro, por isso nada se perde.
changes-kind-saved = estado guardado
changes-kind-accepted = alteração aceite
changes-kind-version = versão
changes-discard-title = Descartar a alteração?
changes-discard-text = A alteração desaparece da lista. Os seus estados guardados ficam no histórico do git, por isso podem ser encontrados.
changes-restore-title = Repor os ficheiros num estado anterior?
changes-restore-text = O estado atual é guardado primeiro. Os ficheiros em .gitignore e os ficheiros protegidos não mudam.
changes-confirm = Continuar
backup-unpushed-sure = As últimas alterações ainda não têm cópia. Peça ao agente que as guarde e envie.

# Código de recuperação (backup/R3, backup/R4, backup/R5)
code-page-title = BoxMyBot – código de recuperação da cópia
code-page-why = Com este código recupera as palavras-passe e os segredos da cópia num computador novo. Sem o código não é possível recuperá-los; a NašeApka não o conhece e não o pode reenviar.
code-page-how-title = Como recuperar
code-page-how = No computador novo, instale o BoxMyBot, ligue o GitHub na janela Cópia no GitHub e escolha Recuperar da cópia. Quando a app pedir o código, escreva-o, cole-o ou carregue uma imagem com este QR.
code-page-keep = Guarde o código fora deste computador, por exemplo impresso em casa. Quem tiver o código e acesso ao seu GitHub consegue ler as palavras-passe da cópia.
code-mail-body = Código de recuperação da cópia do BoxMyBot: { $code }
    Com este código recupera as palavras-passe da cópia num computador novo: no BoxMyBot, ligue o GitHub, escolha Recuperar da cópia e introduza o código. Sem o código não é possível recuperar as palavras-passe.
restore-code = Introduza o código de recuperação (escreva-o, cole-o do e-mail ou carregue uma imagem com o QR):
restore-code-picture = Carregar imagem com QR
restore-code-picture-failed = Não foi possível encontrar o código de recuperação na imagem. Tente uma imagem mais nítida ou escreva o código.
restore-without-code-button = Continuar sem código
restore-secrets-done = Palavras-passe e segredos recuperados: { $count }
code-typo-group = Há um erro no código, provavelmente no grupo { $group }.
code-bad-character = O carácter “{ $character }” não pode estar no código de recuperação.
code-typo = O código tem outro comprimento ou mais de um erro. Verifique-o todo, por favor.
code-not-this = O código está bem escrito, mas não pertence a esta cópia. Tem um código mais recente?
code-none = A cópia ainda não tem código de recuperação.

# Cópia das palavras-passe (backup/R2, backup/R3, backup/R4)
passwords-title = Cópia das palavras-passe
passwords-off = As palavras-passe e os segredos ainda não entram na cópia. A cópia das palavras-passe ativa-se com um código de recuperação.
passwords-warning = Quem tiver o código de recuperação e acesso ao seu GitHub consegue ler as palavras-passe da cópia. Recomendamos ativar a verificação em dois passos no GitHub e no e-mail.
passwords-create = Criar código de recuperação
passwords-existing = A cópia já tem um código de recuperação de outro computador. Introduza-o; não é criado um novo:
passwords-code-intro = Código para recuperar as palavras-passe. Guarde-o; pode usar as duas formas:
passwords-print = Imprimir página
passwords-mail = Abrir no e-mail
passwords-copy = Copiar texto da mensagem
passwords-save = Guardar a página com o código como ficheiro
passwords-no-sending = A app não envia e-mails. Envie a mensagem a partir do seu programa de e-mail.
passwords-saved = A página com o código foi guardada: { $path }
passwords-type-back = Introduza o código do e-mail ou do papel:
passwords-confirm = Confirmar
passwords-wrong = O código não coincide. Verifique se trocou algum carácter. A cópia das palavras-passe ainda não está ativa.
passwords-on = As palavras-passe e os segredos entram na cópia cifrados com o código de recuperação.
passwords-replace = Substituir código perdido
passwords-leak = O código foi divulgado
passwords-code-new = O código coincide. A cópia das palavras-passe está ativa com o novo código; o código antigo não abre as novas cópias.
passwords-leaked = As cópias antigas ficam no histórico do repositório. Por isso, altere estas palavras-passe:
passwords-others = As palavras-passe nas cópias { $backups } estão cifradas com o código antigo até voltar a fazer cópia nesses computadores com o novo código.
vault-keyring = O porta-chaves do sistema não está a correr ou está bloqueado, por isso não é possível guardar nem ler palavras-passe. Desbloqueie-o na app Palavras-passe e chaves, ou termine a sessão e entre de novo, e tente novamente. ({ $reason })
vault-unreadable = Não é possível ler as palavras-passe e os segredos guardados (falta a chave no Porta-chaves ou o ficheiro está danificado). Pode apagá-los nas Definições e introduzi-los de novo.
vault-delete = Apagar palavras-passe e segredos guardados
linux-slow = O Linux está a correr num modo de software mais lento, porque a app não tem acesso à virtualização do processador (/dev/kvm). Os comandos do agente funcionam igual, só demoram mais.
linux-slow-understood = Entendido

# Registos de atividade
logs-title = Registos
logs-text = Os registos ficam neste computador. Não são enviados para lado nenhum e os antigos são apagados automaticamente.
logs-preview = Ver conteúdo
logs-preview-title = Conteúdo dos registos
logs-contains = Os registos não contêm palavras-passe, conteúdo de ficheiros nem saída de comandos. Contêm horas, nomes dos programas executados, endereços de servidores remotos e domínios.
logs-save = Guardar em ficheiro
logs-saved = O ficheiro foi guardado. Pode entregá-lo ao suporte ou à sua IA.
logs-disk-full = Não há espaço suficiente no disco. Liberte espaço e tente novamente.
logs-save-failed = Não é possível guardar o ficheiro. Escolha outro local e tente novamente. ({ $reason })
logs-read-failed = Não é possível ler os registos. Tente novamente. ({ $reason })
logs-file-type = Registos do BoxMyBot (*.jsonl)
logs-try-again = Tentar novamente

# Partes da app que não funcionam
problem-core-crashed = O BoxMyBot terminou inesperadamente da última vez. Os comandos do agente em curso foram interrompidos; agora já está a correr de novo. Se voltar a acontecer, execute o diagnóstico.
problem-window-crashed = A janela do BoxMyBot fechou inesperadamente. O agente pode ter continuado a trabalhar. Se voltar a acontecer, execute o diagnóstico.
problem-linux-crashed = O Linux terminou inesperadamente e os comandos do agente foram interrompidos. Volta a iniciar com o próximo pedido do agente. Se voltar a acontecer, execute o diagnóstico.
problem-linux-not-responding = O Linux não responde há dois minutos; os comandos do agente provavelmente estão parados. Aguarde um pouco ou desligue o Linux; volta a iniciar com o próximo pedido do agente.
problem-browser-crashed = O navegador integrado terminou inesperadamente, por isso o agente não recebeu a captura da página. Pode tentar novamente. Se voltar a acontecer, execute o diagnóstico.
problem-repeated = O mesmo erro repete-se no BoxMyBot e alguma parte provavelmente não funciona. O diagnóstico mostra o que fazer.
problem-diagnostics = Executar diagnóstico
