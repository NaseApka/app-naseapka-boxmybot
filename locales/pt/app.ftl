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
settings-repair = Reparar a app…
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
update-repair-unavailable = esta versão já não pode ser descarregada para este computador
repair-title = Reparar { $app }?
repair-text = A app vai descarregar e instalar novamente a sua versão. As definições e os dados mantêm-se.
repair-confirm = Reparar
repair-failed = A reparação falhou: { $reason }
repair-needs-update = Só é possível reparar a versão mais recente. Atualize para a versão { $version }, o que também repara a app.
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
starting-title = O BoxMyBot está a iniciar…
starting-step-check-data = A verificar os dados da app
starting-step-clean-up = A limpar após trabalho interrompido
starting-step-services = A iniciar o Linux e a ligação ao agente
starting-antivirus = O primeiro arranque após uma atualização pode demorar alguns minutos porque o antivírus verifica os ficheiros novos. Não precisa de fazer nada.
starting-slow = O arranque está a demorar mais do que o habitual. Não precisa de fazer nada.
starting-failed-title = Não foi possível iniciar o BoxMyBot
starting-failed-text = A app não está a funcionar e o agente não se consegue ligar. Feche a janela e inicie o BoxMyBot de novo.
starting-failed-detail = Detalhe técnico
window-failed = Não foi possível abrir a janela: { $reason }
autostart-read-failed = Não é possível verificar o início ao entrar na sessão: { $reason }
autostart-write-failed = Não é possível alterar o início ao entrar na sessão: { $reason }
notifications-cleanup-failed = Não foi possível apagar o registo do remetente de notificações: { $reason }

# Linha de comandos
cli-unknown-argument = Argumento desconhecido: { $argument }
cli-no-background = Esta app não tem execução em segundo plano nesta plataforma.
cli-confirm-only = --confirm só se usa com --quit
cli-cleanup-only = --delete-data só vai com --uninstall e --uninstall-cleanup, --report só com --uninstall-cleanup

# Ficheiros
lock-failed = Não é possível usar o bloqueio { $path }: { $reason }
home-not-found = Não foi possível determinar a pasta pessoal do utilizador.
directory-failed = Não foi possível criar a pasta { $path }: { $reason }
settings-invalid = As definições da app estão danificadas, por isso não iniciou. Corrija o ficheiro { $path }, ou apague-o e escolha de novo a pasta de projetos. Detalhes: { $reason }
settings-read-failed = Não é possível ler as definições { $path }: { $reason }
settings-write-failed = Não é possível guardar as definições { $path }: { $reason }
quit-confirm-title = Sair do { $app }?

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
agent-setup-codex-copy = Copie o bloco de definições
agent-setup-codex-copy-text = O bloco contém apenas a ligação ao BoxMyBot; as suas outras opções no ficheiro ficam como estão.
agent-setup-copy = Copiar
agent-setup-copied = Copiado
agent-setup-paste = Cole o texto no ficheiro de definições
agent-setup-paste-text = Abra o ficheiro (crie-o se não existir), cole o bloco no fim e guarde. A aplicação não escreve no ficheiro por si.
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
linux-disk-size = O disco do Linux ocupa { $size } no computador.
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
diag-done-ok-not-installed = Tudo funciona. Os complementos que não estão instalados não foram verificados; o passo indica porquê.
diag-done-partial = Tudo o essencial funciona, { $count ->
    [one] não foi possível verificar 1 passo
   *[other] não foi possível verificar { $count } passos
}. O motivo está junto ao passo; execute a verificação novamente.
diag-done-failed = Alguns passos falharam. Em cada um está indicado o que fazer.
diag-copy-ai = Copiar texto para a IA
diag-open-page = Abrir página de teste
diag-skipped = ignorado porque o passo “{ $step }” falhou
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
remote-perm-write = ler, enviar e apagar
remote-write-warning = A escrita significa que o agente pode enviar, substituir e apagar ficheiros no servidor. Sincronizar uma pasta também apaga no servidor os ficheiros que não estão no projeto, seja quem for que os criou.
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
templates-new-project = Novo projeto a partir de modelo
templates-new-name = Nome da pasta
templates-choose = Escolha um modelo
templates-create = Criar projeto
templates-refused = Não é possível adicionar o modelo. { $reason }
template-new-version-refused = Não é possível carregar a nova versão: { $reason }
template-bad-zip = O ficheiro não é um zip válido ou está danificado. Transfira-o novamente.
template-too-big = O modelo tem mais de 50 MB.
template-outside = O modelo contém um ficheiro fora da sua pasta ({ $name }). Um modelo assim não pode ser adicionado com segurança; peça ao autor que o corrija.
template-link = O modelo contém uma ligação para outro ficheiro ({ $name }); ligações não são permitidas em modelos.
template-file-too-big = O ficheiro { $name } no modelo tem mais de 100 MB.
template-unpacked-too-big = O modelo descompactado tem mais de 1 GB.
template-git = O modelo contém uma pasta .git, que não deve estar num modelo. Peça ao autor que o corrija.
template-gone = O modelo { $template } já não está adicionado, por isso não é possível criar o projeto a partir dele.
templates-protected = Estes ficheiros podem executar comandos no computador por si só. Marque só os que considera fiáveis; os outros não são criados no projeto:
templates-add-confirm = Adicionar modelo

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

# Ecrã inicial
welcome-title = Bem-vindo ao BoxMyBot
welcome-text = O BoxMyBot dá a um agente de IA acesso apenas à pasta dos projetos e executa os seus comandos num Linux separado. Assim o agente pode trabalhar sozinho sem chegar aos seus outros ficheiros nem ao resto do computador.
welcome-license = Ao continuar, aceita a licença da app. A app é fornecida tal como está, sem garantia.
welcome-license-show = Mostrar licença
welcome-license-title = Licença
welcome-license-failed = Não é possível mostrar a licença, porque o ficheiro falta na instalação ou não pode ser lido. Sem ele a app não está completa. Instale o BoxMyBot novamente.
welcome-continue = Continuar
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
settings-backup-failed = Não foi possível atualizar a cópia das definições. A app volta a tentar sozinha.
settings-backup-unreachable = Não é possível contactar o GitHub. Verifique a ligação à internet e tente novamente.
settings-backup-action-failed = Não foi possível concluir a ação. Tente novamente.
settings-backup-gone = O repositório da cópia no GitHub desapareceu. A app não o volta a criar sem si; desative e ative de novo a cópia.
settings-backup-retry = Tentar novamente
settings-backup-turn-off = Desativar cópia das definições
settings-backup-off-text = A cópia vai ser desativada. O repositório no GitHub fica, com o seu histórico; pode apagá-lo no GitHub nas definições dele (Settings → Danger zone).
# Recuperação a partir da cópia (backup/R5)
settings-backup-offer = Ligou o GitHub. Fazer cópia das definições?
settings-backup-consent = Aceito a cópia das definições
restore-title = Recuperar da cópia
restore-start = Recuperar da cópia
restore-done = A recuperação da cópia foi concluída.
restore-templates = Modelos recuperados: { $count }
restore-downloads = A transferir projetos com cópia: { $count }. O progresso está acima.
restore-missing = Estes projetos não têm cópia e a pasta não está no computador, por isso não foram recuperados:
restore-without-code = Sem o código de recuperação, as palavras-passe e os segredos não foram recuperados. Introduza-os de novo no detalhe do projeto:
restore-secret = { $name } (projeto { $project })
restore-offers-hint = Os endereços permitidos e os servidores remotos da cópia valem depois de os confirmar no detalhe do projeto.
restore-close = Concluído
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
passwords-code-first = O código está correto. A cópia das palavras-passe está ativada.
passwords-leaked = As cópias antigas ficam no histórico do repositório. Por isso, altere estas palavras-passe:
vault-keyring = O porta-chaves do sistema está bloqueado, não está a correr ou não tem um porta-chaves predefinido, por isso as palavras-passe não podem ser guardadas nem lidas. Desbloqueie-o na aplicação Palavras-passe e chaves, ou crie aí um novo porta-chaves e defina-o como predefinido; depois tente novamente.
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
problem-browser-out-of-memory = O Linux terminou o navegador integrado por falta de memória. O navegador precisa de pelo menos 1024 MB de memória para o Linux; aumente-a nas Definições (o Linux reinicia).
problem-open-settings = Abrir Definições
problem-repeated = O mesmo erro repete-se no BoxMyBot e alguma parte provavelmente não funciona. O diagnóstico mostra o que fazer.
repaired-system-disk = A parte de sistema do Linux estava danificada, por isso criei-a de novo. Os seus projetos e pastas pessoais ficaram sem alterações. Os suplementos estão a ser instalados de novo; os pacotes que o agente pediu, o agente voltará a pedi-los.
repaired-system-swap = A substituição da parte de sistema do Linux foi interrompida. Criei-a de novo; os seus projetos e pastas pessoais ficaram sem alterações e os suplementos estão a ser instalados de novo.
repaired-addon-install = A instalação de um suplemento foi interrompida. Desfiz as alterações incompletas; pode instalar o suplemento de novo.
repaired-addon-uninstall = A desinstalação de um suplemento foi interrompida. Desfiz as alterações incompletas; o suplemento continua instalado.
repaired-install-package = A instalação de um pacote para o agente foi interrompida. Desfiz as alterações incompletas; o agente pode voltar a pedir o pacote.
repaired-app-install = A instalação do BoxMyBot foi interrompida. O programa ficou numa versão completa e continua a funcionar.
problem-system-repair-failed = A parte de sistema do Linux está danificada e criá-la de novo não ajudou. Execute o diagnóstico e experimente Reparar.
problem-diagnostics = Executar diagnóstico

# Add-ons (features/app/addons.md)
addon-browser-name = Navegador
addon-browser-description = Chromium no Linux, no qual o agente faz uma captura de uma página do projeto e encontra os seus erros. Ocupa cerca de 750 MB.
addon-request = O agente { $client } no projeto { $project } precisa do complemento { $addon }
notice-addon-request = { $request }. Instale ou recuse na janela do BoxMyBot.
addon-install = Instalar
addon-deny = Recusar
addon-uninstall = Desinstalar
addon-retry = Tentar novamente
addon-install-again = Instalar novamente
addon-interrupted-turned-off = A instalação foi interrompida ao desligar o Linux.
addon-interrupted-restarted = A instalação foi interrompida por um reinício do Linux.
addon-interrupted-stopped-work = A instalação foi interrompida ao parar o trabalho.
addon-interrupted-app-ended = A instalação foi interrompida ao fechar a app.
addon-interrupted-crashed = A instalação foi interrompida por um encerramento inesperado do Linux.
addon-stop-interrupts = O complemento { $addon } está a ser instalado. Desligar interrompe a instalação e o complemento fica por instalar.
addon-installing-wait = A tratar disso. Aguarde um momento; o agente espera até o complemento estar pronto.
addon-done = Concluído
addon-stopped = O trabalho está parado; os complementos podem ser alterados depois de Retomar.
addon-state-not-installed = não instalado
addon-state-installing = a instalar
addon-state-uninstalling = a desinstalar
addon-state-installed = instalado
addon-state-installed-size = instalado, ocupa { $size }
addon-state-failed = falhou
addon-state-waiting = a aguardar o fim da instalação de { $addon }
addon-uninstall-failed = A desinstalação falhou: { $reason }
addon-uninstall-failed-disk-full = Não há espaço suficiente no disco.
addon-uninstall-failed-other = O sistema de pacotes recusou a desinstalação.
addon-failed-no-internet = A instalação falhou: o computador não está ligado à internet. Tente novamente quando estiver online.
addon-failed-repository-error = A instalação falhou: o repositório Debian não forneceu os pacotes. Tente novamente mais tarde.
addon-failed-disk-full = A instalação falhou: não há espaço suficiente no disco. Liberte espaço e tente novamente.
addon-failed-check-failed = O complemento foi instalado mas não funcionou, por isso foi removido. Tente novamente.
settings-addons = Complementos
diag-browser-not-installed = ignorado – o complemento Navegador não está instalado; instale-o nas Definições apenas se precisar
diag-addon-installing = O complemento { $addon } está a ser instalado agora; quando terminar, execute a verificação de novo.

# Speed of Linux in Windows (features/sandbox/linux.md)
acceleration-fast = O Linux funciona com virtualização rápida.
acceleration-slow = O Linux funciona no modo de software lento.
acceleration-slow-off = O Linux vai funcionar no modo de software lento.
acceleration-fast-off = O Linux vai funcionar com virtualização rápida.
acceleration-enable = Acelerar
acceleration-offer = O Linux pode funcionar muito mais depressa com a funcionalidade Windows Hypervisor Platform. O Windows pede direitos de administrador e depois será preciso reiniciar o computador, quando decidir.
acceleration-enabling = A ativar a aceleração; confirme a pergunta do Windows sobre direitos de administrador.
acceleration-restart = A aceleração começa depois de reiniciar o Windows. Até lá o Linux funciona no modo lento.
acceleration-firmware-off = A virtualização está desligada nas definições BIOS/UEFI do computador. Ligue-a aí; sem ela o Linux funciona mais devagar.
acceleration-failed = Não foi possível ativar a aceleração ({ $reason }). O Linux continua no modo lento.
acceleration-refused = O Windows não recebeu o consentimento do administrador, a aceleração não foi ativada. O Linux vai funcionar no modo lento; pode ativá-la mais tarde nas Definições.
acceleration-unusable = O Windows Hypervisor Platform está ativado, mas o Linux não o conseguiu usar porque não arrancou com ele. Por isso o Linux funciona no modo lento.
acceleration-on = O Windows Hypervisor Platform está ligado.
settings-acceleration = Aceleração do Linux
acceleration-turn-on = Ligar
acceleration-not-now = Agora não
acceleration-later = Também pode ligar mais tarde nas Definições.
details = Detalhes
template-empty = O modelo está vazio, não contém nenhum ficheiro.
templates-content = Conteúdo do modelo: { $files } ficheiros, { $size } no total. É assim que aparece num novo projeto:
templates-more = … e mais { $count } itens
agent-setup-codex-done = Já está configurado.
agent-setup-codex-show = Mostrar definições
agent-setup-codex-differs = O ficheiro { $path } tem uma ligação ao BoxMyBot, mas difere em: { $keys }. Substitua esta tabela pelo bloco corrigido abaixo.
agent-setup-codex-current = Agora no ficheiro:
agent-setup-codex-invalid = O ficheiro { $path } não é uma definição válida; o erro está na linha { $line }. Corrija-o e depois cole o bloco.
agent-setup-codex-unreadable = O ficheiro { $path } não pode ser lido ({ $reason }). Quando o puder abrir, cole lá o bloco.
agent-setup-paste-replace = Abra o ficheiro, substitua a tabela [mcp_servers.boxmybot] pelo bloco copiado e guarde. A aplicação não escreve no ficheiro por si.
detail-home-size-none = Espaço no Linux: o tamanho da pasta pessoal do projeto ainda não foi medido.
remote-row = Servidores remotos ({ $count })
remote-row-waiting = O agente propôs um servidor; aguarda a sua confirmação
remote-request = O agente propôs o servidor remoto { $server } no projeto { $project }; aguarda a sua confirmação.
remote-request-show = Mostrar

# Záloha nastavení ve vrstvách (backup/R7)
settings-backup-backed-up = Guardado na cópia { $when }.
settings-backup-pending = À espera de envio.
settings-backup-code-changed = Foi criado um novo código de recuperação noutro computador. As palavras-passe e os perfis do navegador deste computador não são guardados até introduzir o novo código abaixo. As restantes definições continuam a sincronizar-se.
settings-backup-computers = Computadores que guardam na cópia:
settings-backup-computer = { $name }, da última vez { $when }
settings-backup-this-computer = (este computador)
backup-notice = O item { $item } foi alterado no computador { $computer }. O seu valor { $value } foi substituído.
backup-notice-secret = O item { $item } foi alterado no computador { $computer }. O seu valor foi substituído.
backup-notice-ok = Entendi
backup-item-update-check = Verificação de novas versões
backup-item-theme = Aparência
backup-item-language = Idioma
backup-item-vm-memory-mb = Memória para o Linux
backup-item-template = modelo { $name }
backup-item-profile = perfil do navegador { $name }
backup-item-secret = segredo { $name } (projeto { $project })
backup-item-password = palavra-passe do servidor { $name } (projeto { $project })
backup-item-domain = endereço permitido { $name } (projeto { $project })
backup-item-set = conjunto de endereços { $name } (projeto { $project })
backup-item-server = servidor remoto { $name } (projeto { $project })
backup-value-deleted = (eliminado)
backup-value-default = (predefinido)
backup-value-present = (definido)
passwords-leaked-profiles = Estes perfis do navegador estavam na cópia. Termine neles a sessão dos serviços (no navegador do perfil ou terminando todas as sessões no serviço):
restore-found = Há uma cópia das definições no GitHub. Este computador recebe dela as definições partilhadas da app.
restore-projects = Escolha os projetos a transferir para este computador:
restore-projects-later = Os projetos não escolhidos ficam na cópia; transfira-os mais tarde com Transferir projeto da cópia na lista de projetos.
restore-project-backup = { $name } (cópia no GitHub { $repository })
restore-project-no-backup = { $name } (sem cópia no GitHub, só é ligada uma pasta existente com o mesmo nome)
later-download = Transferir projeto da cópia
later-none = Todos os projetos da cópia já estão neste computador.
later-start = Transferir os selecionados

# Fecho de um projeto (projects/R19)
close-project = Fechar projeto
close-project-running = A fechar o projeto…
close-project-done = O projeto está fechado. O agente mantém o acesso e volta a usar o projeto no próximo pedido.
close-project-done-no-agent = O projeto está fechado. Nenhum agente tem agora permissão para ele.
close-project-no-commands = Não estava a correr nenhum comando.
close-project-commands = Comandos terminados ({ $count }): { $list }
close-project-published = Os servidores publicados nas portas { $ports } terminaram.
close-project-browser = O navegador do projeto fechou.
close-project-profile-saved = O perfil do navegador «{ $name }» está guardado na cópia de segurança e desligado.
close-project-profile-detached = O perfil do navegador «{ $name }» está desligado, mas não foi guardado na cópia de segurança.
close-project-git = Ficheiros por guardar: { $unsaved }, estados não enviados para o GitHub: { $unpushed }.
close-project-git-no-backup = Ficheiros por guardar: { $unsaved }. A cópia de segurança no GitHub não está ativada.
close-project-no-git = O projeto não tem git.
close-project-git-unknown = Não foi possível saber o estado do git.
close-project-not-saved = O BoxMyBot não guarda nem envia estas alterações.
close-project-failed = Não foi possível fechar o projeto: { $reason }

## Perfis do navegador (browser/R10–R13)
profiles-title = Perfis do navegador
profiles-empty = Ainda não há nenhum perfil. Um perfil guarda as sessões iniciadas em serviços para o navegador de um projeto.
profiles-col-name = Perfil
profiles-col-mode = Modo para o agente
profiles-col-project = Ligado ao projeto
profiles-col-backup = Cópia de segurança
profiles-not-attached = não ligado
profiles-local-only = Os perfis estão só neste computador. Se o computador se perder, as sessões neles não serão recuperadas.
profiles-backup-link = Gestão da cópia de segurança no GitHub
profiles-selected = Perfil selecionado: { $name }
profiles-new = Novo perfil
profiles-rename = Mudar o nome
profiles-rename-save = Guardar o nome
profiles-delete = Eliminar
profiles-name = Nome do perfil
profiles-create = Criar
profile-mode = Modo para o agente
profile-mode-view-only = Só visualizar
profile-mode-full-control = Controlo total
profile-mode-view-only-text = Só visualizar: o agente pode abrir endereços e fazer capturas. A própria página pode enviar algo logo ao carregar.
profile-mode-full-control-text = Controlo total: o agente também pode clicar e preencher formulários.
profile-backup-local-only = só aqui
profile-backup-done = com cópia
profile-backup-done-at = com cópia { $when }
profile-backup-pending = à espera de envio
profile-backup-too-large = demasiado grande para a cópia ({ $size })
profile-restored-notice = O perfil { $name } foi recuperado da cópia de segurança. Os serviços podem ter invalidado as sessões entretanto. Se for o caso, inicie sessão novamente no perfil.
profile-name-length = O nome do perfil deve ter de 1 a { $max } caracteres.
profile-name-taken = Já existe um perfil chamado { $name }.
profile-delete-attached = O perfil { $name } não pode ser eliminado, está ligado ao projeto { $project }. Desligue-o no detalhe do projeto ou feche o projeto.
profile-attached-elsewhere = O perfil { $name } está ligado ao projeto { $project }. Não pode ser ligado aqui. Desligue-o no projeto { $project } ou feche lá o projeto.
profile-project-has-one = O perfil { $name } já está ligado ao projeto. Desligue-o primeiro.
profile-attach = Ligar
profile-detach = Desligar
detail-browser = Navegador do projeto
detail-profile-choose = Perfil do navegador:
detail-profile-none = Escolha um perfil
detail-profile-name = Perfil: { $name }
detail-profile-mode = Modo para o agente: { $mode }
detail-profile-attached = Ligado a este projeto.
detail-profile-without = Um projeto sem perfil usa um navegador sem dados guardados.
detail-profile-make-in-settings = Crie um perfil em Definições, na secção Perfis do navegador.
detail-browser-open = Abrir o navegador
detail-browser-opens = Abre-se num separador do seu navegador habitual.
detail-browser-addon-install = Instalar o complemento Navegador
detail-browser-addon-installing = O complemento Navegador está a ser instalado…
delete-project-profile-stays = O perfil do navegador ligado { $name } fica nas Definições e é desligado.
delete-project-profile = Eliminar também o perfil do navegador { $name }
browser-window-title = Navegador do projeto { $project }
browser-window-profile = Perfil: { $name }
browser-window-no-profile = sem perfil, os dados não são guardados
browser-window-agent-not-using = O agente não está a usar o navegador
browser-window-starting = O Linux está a iniciar…
browser-window-preparing = A preparar o navegador… O complemento Navegador está a ser instalado; a janela abre quando terminar.
browser-window-failed = Não foi possível iniciar o navegador:
browser-window-closed = O navegador está fechado. Abra-o novamente no detalhe do projeto.
close-project-git-last-known = Último estado conhecido de { $when } (os ficheiros podem ter mudado desde então):
close-project-git-not-known = Estado do git não apurado. Será apurado no próximo trabalho no projeto.

# Data in an older format (features/app/distribution.md §Aktualizace)
format-outdated-title = Os dados da aplicação são de uma versão anterior
format-outdated-text = Esta versão do BoxMyBot não lê dados guardados por uma versão anterior ou diferente (o primeiro: { $path }), por isso não arranca sobre eles.
format-outdated-safe = Começar de novo move os dados da aplicação para uma pasta backup-<hora> ao lado deles e a aplicação começa do zero. Nada é apagado e as pastas dos projetos ficam inalteradas.
format-start-over = Começar de novo
format-close = Fechar
format-start-over-failed = Não foi possível mover os dados, nada foi alterado: { $reason }
format-start-over-kept = O BoxMyBot em execução continua ativo, os dados não foram movidos.

browser-memory-low = O navegador precisa de pelo menos 1024 MB de memória para o Linux. Com menos, o Linux encerra-o.
browser-memory-raise = Aumentar a memória do Linux para 1024 MB
browser-memory-raise-confirm = O Linux reinicia e os comandos em execução dos projetos terminam. Pode alterar a memória mais tarde nas Definições.
browser-memory-raise-commands = Os comandos em segundo plano destes projetos vão terminar:
browser-memory-raise-continue = Aumentar e reiniciar
browser-window-ended = O navegador no Linux terminou. Abra-o novamente no detalhe do projeto.
diag-advice-browser-memory = O Linux encerrou o navegador integrado do BoxMyBot por falta de memória. Aumente a memória do Linux nas Definições (pelo menos 1024 MB) e execute a verificação novamente.
diag-advice-addon-failed = A instalação do complemento Navegador falhou, por isso não se tentou a captura. Instale o complemento novamente em Definições › Complementos (Tentar novamente).

notice-template-request = O projeto { $project } pode receber uma nova versão do modelo { $template }. Decida na janela do BoxMyBot.
backup-item-template-link = Ligação do modelo { $name }
backup-item-project-template = Modelo do projeto { $project }
template-link-invalid = Não é possível atualizar o modelo: a ligação já não é válida, por exemplo depois de sair de um curso. O projeto ficou sem alterações.
template-source-unavailable = A origem do modelo não está a responder agora. A aplicação tenta novamente na próxima verificação.
template-version-bad = A versão { $version } da origem tem defeito: { $reason }.
template-link-not-https = A ligação tem de começar por https:// e conter o endereço de um servidor.
template-sha-mismatch = o zip não corresponde à soma sha256 da lista de versões.
template-record-mismatch = boxmybot-template.yaml no zip tem outro id ou version do que a lista de versões.
template-no-git = O projeto não tem git, por isso a nova versão do modelo não pode ser aplicada. Ative o git e confirme novamente.
template-status-removed = O modelo foi removido da lista; o projeto não recebe mais versões.
template-saved-state = Antes de aplicar o modelo { $name } { $version }
template-save-failed = Não foi possível guardar o estado do projeto, a aplicação não começou: { $reason }
template-already-added = O modelo { $name } já está na lista.
template-other = O ficheiro é outro modelo.
template-link-other = A ligação pertence a outro modelo. Cole a ligação para o modelo { $name }.
template-not-newer = A versão { $new } não é mais recente do que { $old }.
template-manifest-bad = O ficheiro boxmybot-template.yaml do modelo não é YAML válido em UTF-8. Peça ao autor que o corrija.
template-manifest-id = Falta em boxmybot-template.yaml um id válido em formato UUID. Peça ao autor que o corrija.
template-manifest-name = Falta name em boxmybot-template.yaml, ou tem mais de 60 caracteres. Peça ao autor que o corrija.
template-manifest-version = Falta em boxmybot-template.yaml uma version válida (por exemplo "1.0" entre aspas). Peça ao autor que o corrija.
template-manifest-key = Falta em boxmybot-template.yaml um public_key válido (a chave pública ssh-ed25519 do autor). Peça ao autor que o corrija.
template-signature-unsigned-warning = ATENÇÃO: a versão não tem a assinatura do autor. Pode não vir do autor do modelo.
template-signature-other-key-warning = ATENÇÃO: a versão está assinada com uma chave diferente da anterior. Pode não vir do autor do modelo.
template-signature-author = assinada pelo autor
template-signature-unsigned = sem assinatura
template-signature-other-key = assinada com outra chave
template-signature-result = Assinatura da versão { $version }: { $result }
template-signature-version-warning = Versão { $version }: { $warning }
template-signature-accept-anyway = Aceitar mesmo assim
template-signature-needs-user = A versão não tem a assinatura do autor; só Aceitar mesmo assim a aceita.
template-no-manifest = Na raiz do zip falta boxmybot-template.yaml com o identificador, o nome e a versão do modelo. Peça ao autor que o corrija.
templates-origin-file = de um ficheiro
templates-origin-link = da ligação { $host }
templates-version = versão { $version }
templates-about = { $origin }, { $size }, adicionado em { $date }
templates-new-version = Carregar uma nova versão…
templates-new-version-confirm = Carregar a nova versão
templates-link-missing = O modelo não tem uma ligação guardada. Cole-a novamente.
templates-paste-link = Colar uma nova ligação
templates-save-link = Guardar a ligação
templates-link-label = Modelo de uma ligação:
templates-link-reading = A ler a ligação…
templates-link-add = Adicionar da ligação…
template-request-title = Nova versão do modelo { $template } para o projeto { $project }
template-request-versions = O projeto tem a versão { $applied }, a nova é { $newest } ({ $origin }). Versões a aplicar: { $missing }.
template-request-changes = Mostrar as alterações
template-request-version = Versão { $version }
template-request-no-instructions = Sem instruções de migração.
template-request-added = Ficheiros adicionados: { $files }
template-request-changed = Ficheiros alterados: { $files }
template-request-removed = Ficheiros removidos: { $files }
template-request-protected = Estes ficheiros podem executar comandos sozinhos no computador: { $files }
template-request-protected-confirm = Confio neles, usar os do modelo
template-request-confirm = Confirmar
templates-preview-about = Versão { $version } { $origin }
templates-updates = Nova versão do modelo { $name }, até agora { $version }.
template-detail-title = Modelo
template-detail-applied = { $name }, versão aplicada { $version }
template-detail-check = Procurar uma nova versão
template-detail-migrating = Aplicação em curso: aplicadas { $done } de { $total }, versões restantes: { $versions }. O estado do projeto antes da aplicação está guardado e pode voltar a ele.
template-detail-waiting = Uma nova versão aguarda confirmação.
template-detail-up-to-date = O modelo está atualizado.
template-detail-kept = Alterou { $path }, por isso a aplicação não usou a sua nova versão { $version }.
template-detail-compare = Comparar
template-compare-about = − ficheiro atual, + versão { $version } do modelo
template-first-state = Projeto a partir do modelo { $name } { $version }
missing-row-downloading = { $project } – a transferir da cópia de segurança
changes-linux-restarted = O Linux foi reiniciado entretanto. Tente novamente.
diag-repair = Reparar
repair-app = Reparar a app…
report-problem = Comunicar um problema
report-text = Envie a mensagem ao suporte a partir do seu programa de correio; o BoxMyBot não envia nada sozinho. A mensagem não contém palavras-passe nem conteúdo de ficheiros.
report-attach = Anexar o ficheiro de registos
report-mail = Abrir e-mail
report-copy = Copiar texto
report-no-mail = Não é possível abrir o programa de correio. Copie o texto e envie-o para podpora@naseapka.cz; guarde o ficheiro de registos com Guardar em ficheiro.
report-attach-sentence = Anexe, por favor, o ficheiro { $file } que o BoxMyBot guardou em { $folder }.
project-broken = Os comandos do projeto não arrancam: falta um interpretador ou o ambiente Python está danificado.
repair-project-title = Reparar o ambiente do projeto { $name }?
repair-project-text = A pasta pessoal do projeto será eliminada (bibliotecas instaladas, caches, histórico de comandos). Os ficheiros na pasta do projeto mantêm-se.
