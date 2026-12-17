# Záloha na GitHub

## S1 Otevření a zavření dialogu
Pokrývá: github/R2, ui/R1
1. V hlavním okně kliknu na Záloha na GitHub.
2. Zavřu dialog tlačítkem Zavřít, podruhé klávesou Esc.

Očekávám: modální dialog uprostřed okna, zbytek ztmavne; text říká, co připojení dá, že se přihlásím v prohlížeči a heslo appka nevidí; odkaz na založení účtu; tlačítko Připojit GitHub. Text neslibuje nic, co appka zatím neumí. Esc i Zavřít dialog zavřou a fokus se vrátí na tlačítko Záloha na GitHub.

## S2 Připojení účtu
Pokrývá: github/R2, github/R7
1. Kliknu na Připojit GitHub, v prohlížeči zadám zobrazený krátký kód a povolím přístup.

Očekávám: appka ukáže kód čitelně s možností zkopírovat, otevře prohlížeč, po povolení sama zjistí výsledek a ukáže připojený účet. Neptá se na heslo. Nevyžaduje testovací účet GitHub → bez něj se neprovádí (test nesmí nic odesílat ven).

## S3 Odpojení účtu
Pokrývá: github/R2
1. U připojeného účtu kliknu na Odpojit.

Očekávám: potvrzení s jasným důsledkem, po odpojení dialog znovu nabídne Připojit GitHub.

## S4 Záloha nastavení v Nastavení
Pokrývá: backup/R5
1. Bez připojeného GitHubu otevřu Nastavení.

Očekávám: sekce Záloha nastavení řekne, že se zapne po připojení GitHubu. Po připojení (vyžaduje testovací účet) zapnutí, obnovovací kód k tisku/e-mailu, Obnovit ze zálohy na novém počítači.

## S5 Záloha projektu, stažení repozitářů, změny a verze
Pokrývá: github/R3, github/R5, github/R6, github/R9
Vyžaduje testovací účet GitHub a projekt → zatím neprovedeno.

## Změna a verze bez GitHubu
Pokrývá: changelog „Rychlejší změny a verze“
1. Agent zapne git, založí změnu, uloží ji, přijme a vydá verzi.
2. Otevřu detail projektu, oddíl Změny a verze.

Očekávám: stav se ukáže bez chybové hlášky, je tu nová verze s datem.
