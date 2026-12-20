# Conta separada do computador

O BoxMyBot deixa o agente aceder só à pasta de projetos e executa os seus
comandos num Linux separado. Quem quiser os seus dados o mais separados
possível do agente pode usar o BoxMyBot numa **conta separada do
computador**. Assim o agente não vê nada da sua conta habitual, mesmo que haja
um erro na app.

Na conta habitual o trabalho é mais cómodo; numa conta separada é mais seguro.
A escolha aparece no ecrã inicial no primeiro arranque: o botão **Quero uma
conta separada** mostra um texto para copiar para o Claude ou outro
assistente de IA. Este guia-o na criação da conta e na instalação do BoxMyBot
nela. Por fim, remova o BoxMyBot da conta original com o botão **Remover o
BoxMyBot desta conta**.

<a id="rules"></a>

## Regras para a conta separada

- **Conta sem direitos de administrador.** Crie uma conta comum (padrão), não
  de administrador. O BoxMyBot não precisa de direitos de administrador.
- **Não inicie sessão nas suas contas.** Não ligue o OneDrive, o iCloud, o
  Google Drive nem outro armazenamento na nuvem e não entre, no navegador, no
  seu e-mail, banco ou redes sociais. O agente não chega ao que não está na
  conta.
- **Não introduza a palavra-passe de administrador sem um motivo claro.** Se
  na conta separada aparecer um pedido da palavra-passe de administrador e não
  souber exatamente porquê, cancele-o. Nem a instalação nem o trabalho
  habitual com o BoxMyBot precisam dela.
- **Na conta só deve estar aquilo em que o agente trabalha.** Copie para lá os
  ficheiros do projeto; deixe os originais na sua conta habitual.

<a id="setup-again"></a>

## O que é preciso configurar de novo na nova conta

Cada conta tem as suas próprias definições. Na conta separada, volta a:

- instalar e ligar a app do agente, ou seja, o Claude ou o ChatGPT/Codex, e
  iniciar sessão nela ([Ligação ao Claude e ao Codex](connecting-agents.md));
- ligar o GitHub, se quiser fazer cópia de segurança dos projetos.

<a id="windows"></a>

## Windows

**Criar a conta:** Definições → Contas → Outros utilizadores → Adicionar
conta. Pode criar uma conta sem conta Microsoft (opção “Não tenho as
informações de início de sessão desta pessoa” e depois “Adicionar um
utilizador sem uma conta Microsoft”). Deixe o tipo de conta como
**Utilizador padrão**.

**Mudar de conta:** menu Iniciar → ícone da conta → nome da outra conta. Os
programas da conta original continuam a correr. Volta da mesma forma.

<a id="macos"></a>

## Mac

**Criar a conta:** Definições do Sistema → Utilizadores e grupos → Adicionar
utilizador. Deixe o tipo de conta como **Padrão**. Não inicie sessão no
iCloud na nova conta.

**Mudar de conta:** em Definições do Sistema → Centro de controlo, ative a
**Mudança rápida de utilizador**; depois escolha a conta na barra de menus.

<a id="linux"></a>

## Linux (Ubuntu)

**Criar a conta:** Definições → Sistema → Utilizadores → Adicionar
utilizador. Deixe o tipo de conta como **Padrão**, não Administrador.

**Mudar de conta:** menu no canto superior direito → botão de energia → Mudar
de utilizador.

<a id="what-it-does-not-protect"></a>

## O que a separação não protege

Uma conta separada separa os ficheiros e as definições de cada conta. Não
protege:

- **pastas partilhadas** acessíveis a todas as contas, por exemplo Público ou
  Partilhado;
- **discos externos e pens USB**, normalmente acessíveis a partir de qualquer
  conta;
- **serviços que correm no computador**, como uma impressora partilhada, uma
  base de dados ou outro programa que escuta na rede local;
- **ficheiros que o próprio utilizador copia para a conta.**
