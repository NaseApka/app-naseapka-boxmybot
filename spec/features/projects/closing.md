# Uzavření projektu (`projects/R19`)

Spustí ho agent nástrojem `close_project` nebo uživatel tlačítkem **Uzavřít projekt** v detailu projektu. Postup:

1. Jádro přestane přijímat nová volání nástrojů projektu, která spouštějí příkazy nebo prohlížeč (vrací `project_closing`).
2. Ukončí příkazy projektu včetně příkazů na pozadí (`mcp/R15`) a prohlížeč projektu (ruční okno i relaci agenta).
3. Při zapnuté záloze uloží připojený profil do zálohy a profil odpojí (`features/browser/control.md` §Záloha profilu, `browser/R10`, `browser/R12`).
4. Zjistí stav gitu: neuložené změny a stavy neodeslané na GitHub (`github/R5`, `features/github/changes.md` §Odpověď). Nic neukládá ani neodesílá (`github/R9`).
5. Ukončí spojení projektu s Linuxem a odpojí `~/project` (`runtime.md` §Spojení jádra s Linuxem).

Odpověď `close_project` i hláška v detailu projektu vyjmenují, co se ukončilo, zda byl profil uložen a odpojen a neuložené či neodeslané změny s větou, že je appka neukládá ani neodesílá. Povolení agenta zůstává (`mcp/R22`) a další volání projekt hned znovu použije. Uzavření neběžícího projektu (Linux vypnutý nebo projekt v něm nepřipojený) Linux nespouští (`sandbox/R9`): jen odpojí profil a místo kroku 4 vrátí poslední známý stav gitu projektu (`git_view`, `features/github/changes.md`) s časem zjištění, označený „poslední známý stav z <čas>“, protože soubory se od té doby mohly změnit mimo Linux. Není-li žádný známý, vrátí „stav gitu nezjištěn“ (`git_status: unknown`) s větou, že se zjistí při příští práci v projektu.

## Akceptační kritéria

1. Po `close_project` neběží žádný proces projektu v Linuxu včetně příkazů na pozadí a prohlížeče, profil jde připojit k jinému projektu a odpověď uvádí neuložené a neodeslané změny; další volání s týmž tokenem projde (`projects/R19`).
2. Uzavření projektu při vypnutém Linuxu Linux nespustí, odpojí profil a vrátí poslední známý stav gitu s časem, bez něj „stav gitu nezjištěn“ (`projects/R19`, `sandbox/R9`).
