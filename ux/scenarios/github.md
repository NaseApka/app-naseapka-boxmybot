# Záloha na GitHub

Součást každého plného průchodu. Testuje se ve virtuálu `ubuntu` (kontejner nemá internet) testovacím účtem z nástroje `test_account` (id `github`, účet SampleNaseApka). Čerstvý virtuál nemá klíčenku „Login“: před připojením ji založ (systémové okno „Zvolte heslo pro novou klíčenku“), dokud není vyřešen U-122. Na konci průchodu účet odpoj (S3) a v GitHubu smaž testovací repozitáře, které appka založila.

## S1 Otevření a zavření dialogu
Pokrývá: github/R2, ui/R1
1. V hlavním okně kliknu na Záloha na GitHub.
2. Zavřu dialog tlačítkem Zavřít, podruhé klávesou Esc.

Očekávám: modální dialog uprostřed okna, zbytek ztmavne; text říká, co připojení dá, že se přihlásím v prohlížeči a heslo appka nevidí; odkaz na založení účtu; tlačítko Připojit GitHub. Text neslibuje nic, co appka zatím neumí. Esc i Zavřít dialog zavřou a fokus se vrátí na tlačítko Záloha na GitHub.

## S2 Připojení účtu
Pokrývá: github/R2, github/R7
1. Kliknu na Připojit GitHub, v prohlížeči zadám zobrazený krátký kód a povolím přístup.

Očekávám: appka ukáže kód čitelně s možností zkopírovat, otevře prohlížeč, po povolení sama zjistí výsledek a ukáže připojený účet. Neptá se na heslo. Testovací účet: nástroj `test_account` (id `github`); testuje se ve virtuálu `ubuntu` (internet). Čerstvý virtuál nemá klíčenku „Login“ – viz U-122.
Výsledek 0.3.0 (26. 12.): prošlo; kód se kopíruje, připojený účet SampleNaseApka. Nálezy U-121, U-122, U-123.

## S3 Odpojení účtu
Pokrývá: github/R2
1. U připojeného účtu kliknu na Odpojit.

Očekávám: potvrzení s jasným důsledkem, po odpojení dialog znovu nabídne Připojit GitHub.

## S4 Záloha nastavení v Nastavení
Pokrývá: backup/R5
1. Bez připojeného GitHubu otevřu Nastavení.

Očekávám: sekce Záloha nastavení řekne, že se zapne po připojení GitHubu. Po připojení (vyžaduje testovací účet) zapnutí, obnovovací kód k tisku/e-mailu, Obnovit ze zálohy na novém počítači.
Výsledek 0.3.0 (26. 12.): zapnutí zálohy a obnovovací kód prošly; obnova na novém počítači neprovedena. Nález U-124.

## S5 Záloha projektu, stažení repozitářů, změny a verze
Pokrývá: github/R3, github/R5, github/R6, github/R9
1. Agent (skript přes `boxmybot-connect`) založí projekt, zapne git a vydá verzi; v detailu projektu zapnu zálohu na GitHub.
2. Změním soubor, agent uloží změnu; sleduji stav zálohy.
3. Na druhém počítači (Windows nebo čistý Ubuntu) dám Stáhnout projekty z GitHubu.

Očekávám: appka založí soukromý repozitář, stav ukáže „zálohováno“ s časem; po změně se odešle sama; stažení nabídne repozitáře účtu a projekt se objeví i s verzemi.

## Změna a verze bez GitHubu
Pokrývá: changelog „Rychlejší změny a verze“
1. Agent zapne git, založí změnu, uloží ji, přijme a vydá verzi.
2. Otevřu detail projektu, oddíl Změny a verze.

Očekávám: stav se ukáže bez chybové hlášky, je tu nová verze s datem.
