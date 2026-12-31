# Textos dos scripts de instalação, do instalador e do desinstalador para Windows
# (SPEC.md §Idioma da instalação). Apenas mensagens de uma linha com variáveis { $nome }.

## Scripts de instalação (install.sh, install.ps1)
install-failed = A instalação de { $app } falhou: { $reason }
install-failed-at = A instalação de { $app } falhou: { $reason } (passo { $step }, código { $code })
install-failed-unexpected = A instalação de { $app } falhou (passo { $step }, código unexpected)
install-unknown-switch = opção desconhecida { $switch }
install-unknown-argument = argumento desconhecido { $argument }
install-cancelled = cancelado
install-linux-processor = processador { $processor }, para Linux só existe a versão x86-64
install-mac-intel = Mac com processador Intel, { $app } precisa de Apple Silicon
install-macos-old = precisa do macOS { $required } ou posterior (aqui é { $found })
install-unsupported-system = o sistema { $system } não é suportado; para Windows existe install.ps1
install-windows-processor = o processador { $processor } não é suportado
install-unmet-linux = { $required } ou posterior (aqui é { $found })
install-unverified-linux = Aviso: no Linux, { $app } só foi testada em { $verified } (aqui é { $found }). A instalação continua.
install-unmet-windows = Windows compilação { $required } ou posterior (aqui é { $found })
install-unmet-memory = pelo menos { $required } MB de memória (aqui há { $found } MB)
install-unmet-cpus = pelo menos { $required } processadores lógicos (aqui há { $found })
install-unmet-title = Este computador não cumpre o que { $app } precisa:
install-unmet-risk = O programa pode não funcionar corretamente.
install-ask-terminal = Instalar mesmo assim? [s/N]
# Respostas «sim» separadas por espaços, em minúsculas; y e yes valem sempre.
install-yes-answers = s sim
install-unmet-no-terminal = sem terminal não é possível perguntar; para instalar mesmo assim, use a opção { $switch }
install-missing-tool = falta o programa { $tool }
install-missing-download-tool = não há curl nem wget
install-download-failed = não é possível transferir { $address }
install-bad-signature = a assinatura da descrição da versão não corresponde à chave da NašeApka
install-wrong-app = a descrição da versão pertence a outra app
install-no-package = a versão { $version } não tem o pacote { $package }
install-bad-path = caminho de pacote inválido { $path }
install-downloading = A transferir { $app } { $version }…
install-bad-size = o tamanho do pacote não corresponde à descrição da versão
install-bad-checksum = a soma de verificação do pacote não corresponde à descrição da versão
install-app-running = { $app } em execução não fechou; feche-a e tente novamente
install-unpack-failed = não é possível extrair o pacote
install-attach-failed = não é possível abrir a imagem de disco
install-copy-failed = não é possível copiar a app
install-program-missing = falta { $app } no pacote
install-replace-failed = não é possível gravar a nova versão em { $path }
install-register-failed = não é possível adicionar a app à lista de aplicações
install-done-linux = Concluído: { $app } { $version } está na lista de aplicações.
install-done-macos = Concluído: { $app } { $version } está na pasta Aplicações da sua pasta pessoal.
install-record-failed = Não foi possível gravar o registo da falha.
install-no-installer = a versão { $version } não tem instalador para { $processor }
install-installer-exit = o instalador terminou com o código { $number }
install-done-windows = Concluído: { $app } { $version } está no menu Iniciar.

## Instalador para Windows (windows.nsi)
installer-report-contact = Envie para { $contact }: passo { $step }, código { $code }.
installer-report = Para o suporte: passo { $step }, código { $code }.
installer-retry-report-contact = Se não resultar, envie para { $contact }: passo { $step }, código { $code }.
installer-not-finished = A instalação não foi concluída
installer-arm-only = Esta versão é só para computadores com processador ARM. Transfira a versão x86_64.
installer-needs-64bit = O programa precisa de um computador de 64 bits.
installer-unmet-arm = processador x86-64 (este computador tem ARM, o programa vai ser mais lento ou não funcionar)
installer-ask = Instalar mesmo assim?
installer-kept-previous = Mantém-se a versão anterior de { $app }.
installer-files-locked = Os ficheiros de { $app } estão a ser usados por outro programa, por exemplo um antivírus. Feche os outros programas e tente novamente.
installer-unpacking = A extrair ficheiros, pode demorar alguns minutos…
installer-write-failed = Não foi possível gravar os ficheiros. Mantém-se o estado anterior.

## Desinstalador para Windows (windows.nsi)
uninstaller-data-title = Dados do utilizador
uninstaller-data-subtitle = Os dados e as definições normalmente são mantidos.
uninstaller-delete-data = Apagar também os meus dados e definições ({ $size })
uninstaller-size-unknown = não foi possível determinar o tamanho
uninstaller-size-small = menos de 1 kB
uninstaller-size-kb = { $whole } kB
uninstaller-size-mb = { $whole },{ $tenths } MB
uninstaller-size-gb = { $whole },{ $tenths } GB
uninstaller-cancelled = Desinstalação cancelada, o { $app } continua em execução.
uninstaller-not-started = não iniciado
uninstaller-exit-code = código { $number }
uninstaller-cleanup-failed = A limpeza antes da desinstalação falhou: { $reason }
uninstaller-continue = Continuar a desinstalação? Algo do programa pode ficar no computador.
uninstaller-files-left = Alguns ficheiros ainda estão a ser usados por um programa em execução e ficaram em:
uninstaller-data-left = Não foi possível apagar alguns dados. Ficaram em:

## Desinstalador do BoxMyBot (páginas da app em windows.nsi)
uninstaller-data-note = Apaga as definições e o Linux, incluindo tudo o que os projetos lá guardaram. As pastas dos projetos com os seus ficheiros ficam.
uninstaller-done-title = { $app } foi desinstalada
uninstaller-done-subtitle = As pastas dos projetos ficaram sem alterações.
uninstaller-done-agents = Remova as ligações aos agentes manualmente:
uninstaller-done-claude = Claude: Settings, Desktop app, Extensions, { $app }, Uninstall.
uninstaller-done-codex = Codex: no ficheiro { $file }, apague a secção [mcp_servers.boxmybot].
uninstaller-done-guide = Os passos também estão no guia para transferir.
uninstaller-finish = Concluir
