# Samostatný účet počítače

BoxMyBot pustí agenta jen ke složce s projekty a jeho příkazy spouští
v odděleném Linuxu. Kdo chce mít svá data od agenta oddělená co nejlépe, může
BoxMyBot používat v **samostatném účtu počítače**. Agent pak neuvidí nic
z vašeho běžného účtu, ani kdyby se v appce našla chyba.

V běžném účtu je práce pohodlnější, v samostatném bezpečnější. Volbu nabízí
úvodní obrazovka při prvním spuštění: tlačítko **Chci samostatný účet** ukáže
text, který zkopírujete do Claude nebo jiného AI asistenta. Ten vás provede
založením účtu a instalací BoxMyBot v něm. Nakonec BoxMyBot z původního účtu
odeberete tlačítkem **Odebrat BoxMyBot z tohoto účtu**.

<a id="rules"></a>

## Pravidla pro samostatný účet

- **Účet bez práv správce.** Založte běžný (standardní) účet, ne správce.
  BoxMyBot práva správce nepotřebuje.
- **Nepřihlašujte se v něm ke svým účtům.** Nepřipojujte OneDrive, iCloud,
  Google Disk ani jiná cloudová úložiště a nepřihlašujte se v prohlížeči
  ke svému e-mailu, bance nebo sociálním sítím. Co v účtu není, k tomu se
  agent nedostane.
- **Heslo správce nezadávejte bez jasného důvodu.** Když se v samostatném
  účtu objeví žádost o heslo správce a nevíte přesně proč, zrušte ji.
  Instalace ani běžná práce s BoxMyBot ho nepotřebují.
- **Do účtu patří jen to, na čem agent pracuje.** Soubory projektu si do
  něj zkopírujte; originály nechte ve svém běžném účtu.

<a id="setup-again"></a>

## Co je v novém účtu potřeba nastavit znovu

Každý účet má vlastní nastavení. V samostatném účtu proto znovu:

- nainstalujete a propojíte agentní aplikaci, tedy Claude nebo
  ChatGPT/Codex, a přihlásíte se do ní ([Propojení s Claude a
  Codexem](connecting-agents.md));
- připojíte GitHub, chcete-li zálohovat projekty.

<a id="windows"></a>

## Windows

**Založení účtu:** Nastavení → Účty → Ostatní uživatelé → Přidat účet. Můžete
založit účet bez účtu Microsoft (volba „Nemám přihlašovací údaje této osoby“
a potom „Přidat uživatele bez účtu Microsoft“). Typ účtu nechte **Standardní
uživatel**.

**Přepínání mezi účty:** nabídka Start → ikona účtu → jméno druhého účtu.
Programy v původním účtu přitom běží dál. Zpět se vrátíte stejně.

<a id="macos"></a>

## Mac

**Založení účtu:** Nastavení systému → Uživatelé a skupiny → Přidat uživatele.
Typ účtu nechte **Standardní**. K iCloudu se v novém účtu nepřihlašujte.

**Přepínání mezi účty:** v Nastavení systému → Ovládací centrum zapněte
**Rychlé přepínání uživatelů**; pak účet vyberete z řádku nabídek.

<a id="linux"></a>

## Linux (Ubuntu)

**Založení účtu:** Nastavení → Systém → Uživatelé → Přidat uživatele. Typ
účtu nechte **Standardní**, ne Správce.

**Přepínání mezi účty:** nabídka v pravém horním rohu → vypínač → Přepnout
uživatele.

<a id="what-it-does-not-protect"></a>

## Co oddělení nechrání

Samostatný účet odděluje soubory a nastavení jednotlivých účtů. Nechrání:

- **sdílené složky** dostupné všem účtům, například Veřejné nebo Sdílené;
- **externí disky a flash disky**, které jsou obvykle přístupné z každého účtu;
- **služby běžící na počítači**, třeba sdílenou tiskárnu, databázi nebo jiný
  program, který naslouchá v místní síti;
- **soubory, které do účtu sami zkopírujete.**
