# Detail projektu

## S1 Otevření detailu
Pokrývá: ui/R2, ui/R3, ui/R13
1. V seznamu kliknu na projekt.
2. Porovnám s `vis/projects/detail`.

Očekávám: záhlaví se stavem agenta a Linuxu, karty Povolené adresy, Změny a verze, Místo v Linuxu, Vzdálené servery, Zpřístupněné servery, Tajemství (s trvalým textem o riziku), Záloha, Povolení agentů, upozornění „Soubory tohoto projektu nejsou chráněné…“ s Zapnout git, Obnovit prostředí, Smazat projekt; Zastavit práci nahoře; cesta zpět na přehled.

## S2 Povolené adresy v začátečnickém režimu
Pokrývá: ui/R3, ui/R12, network/R5, network/R18, constraints/R4
1. Přidám adresu `example.com`, pak ji odeberu.
2. Přidám a odeberu sadu (GitHub, npm).
3. Rozbalím výchozí seznam.

Očekávám: bez protokolu a portu; u domény krátká věta o riziku odeslání dat; sada jedním kliknutím s náhledem adres; výchozí seznam jen pro čtení.

## S3 Povolené adresy v pokročilém režimu
Pokrývá: ui/R3, ui/R12, network/R10, network/R15
1. V Nastavení přepnu pokročilý režim.
2. Přidám adresu s protokolem SSH a jiným TCP.

Očekávám: protokol předvyplní port; u SSH/TCP věta o riziku; seznam zablokovaných spojení se zaškrtávátky; přepnutí zpět nic nezmění.

## S4 Tajemství
Pokrývá: projects/R9, projects/R10, projects/R11, sandbox/commands (maskování)
1. V detailu projektu otevřu kartu Tajemství a přidám tajemství `API_KEY` s hodnotou `uxtest-12345678`.
2. Zkontroluju ve Správci pověření Windows (`cmdkey /list`), že tam hodnota je, a že ve složce projektu žádný soubor s hodnotou nevznikl.
3. Hodnotu nahradím jinou, pak tajemství smažu (i klávesnicí, Esc v potvrzení).
4. Zkusím neplatné jméno (mezera, diakritika) a prázdnou hodnotu.

Očekávám: hodnota se nikde v okně nezobrazuje, vidím jen jméno; pole pro hodnotu je skryté jako heslo; trvalý text, že agent tajemství může získat, a doporučení ukládat jen snadno zneplatnitelné údaje s omezeným oprávněním; neplatné vstupy srozumitelná chyba u pole; smazání s potvrzením a záznam zmizí i ze Správce pověření. Předání proměnnou prostředí a maskování `***` ve výstupu agenta ověřuju jen tehdy, když mám k dispozici připojeného agenta.

## S5 Zapnout git
Pokrývá: projects/R18, github/R12
1. Kliknu Zapnout git.

Očekávám: upozornění zmizí, objeví se Změny a verze.

## S6 Obnovit prostředí a Smazat projekt
Pokrývá: projects/R7, projects/R8
1. Kliknu Obnovit prostředí → potvrzovací dialog → Zrušit (Esc).
2. Kliknu Smazat projekt → potvrdím.

Očekávám: modální dialogy uvnitř okna, srozumitelně říkají, co se smaže a co ne; složka skončí v Koši.

## S7 Text do pokynů projektu
Pokrývá: mcp/R23
1. V detailu projektu kliknu u „Text do pokynů projektu v Claude nebo ChatGPT (nepovinné)“ na Zkopírovat a text vložím jinam.

Očekávám: text obsahuje aktuální název projektu, tlačítko potvrdí zkopírování; nepoužiji-li ho, appka nic nepřipomíná.

## S8 Změna souboru se projeví v Linuxu
Pokrývá: projects/R12, changelog „Změny souborů se projeví hned“
1. Agent spustí na pozadí program, který sleduje změny souborů (`inotifywait -m` nebo vývojový server).
2. Soubor změním v počítači, pak ho změní agent.

Očekávám: program obě změny zaznamená do sekundy.
