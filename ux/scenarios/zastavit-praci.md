# Zastavit práci

## S1 Zastavení z okna
Pokrývá: ui/R14
1. V hlavním okně stisknu Zastavit práci.
2. Zkontroluji okno a ikonu, pak stisknu Pokračovat.

Očekávám: bez potvrzení; okno ukáže, co bylo přerušeno (i „nic“); tlačítko se změní na Pokračovat; ikona „práce zastavena“; po Pokračovat se vše vrátí.

## S2 Zastavení z menu ikony a po restartu
Pokrývá: ui/R14, ui/R6
1. Z menu ikony zvolím Zastavit práci.
2. Ukončím appku a spustím z nabídky Start.

Očekávám: stav zastaveno trvá i po restartu, dokud nestisknu Pokračovat.

## S3 Zastavení běžícího příkazu
Pokrývá: ui/R14, changelog „Zastavit práci ukončí i přenosy“
1. Agent spustí dlouhý příkaz na popředí a další na pozadí. Stisknu Zastavit práci.

Očekávám: do 5 sekund nic neběží, agent dostane odpověď hned; okno ukáže projekt, začátek příkazu a jak dlouho běžel. Přerušený přenos na server a na GitHub jen s testovacím serverem a účtem.

## S4 Kontrola při zastavené práci
Pokrývá: ui/R14, ui/R5, changelog „Kontrola po zastavení práce“
1. Stisknu Zastavit práci a pak zkusím Zkontrolovat, že vše funguje (z okna i menu ikony, myší i klávesnicí).
2. Stisknu Pokračovat a kontrolu spustím znovu.

Očekávám: při zastavené práci kontrolu nejde spustit a okno srozumitelně řekne proč a že pomůže Pokračovat; Linux se nespustí; po Pokračovat kontrola normálně proběhne.
