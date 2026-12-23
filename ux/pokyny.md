# Pokyny člověka pro UX testy

Trvalé pokyny k postupu testování. Platí, dokud je člověk nezmění.

- Funkce se testuje primárně na Linuxu; Windows a macOS až sekundárně, po Linuxu (20. 12. 2026).
- Překlady a jazyky se testují hlavně v neslovanském jazyce, typicky v němčině, ne v další slovanské řeči (20. 12. 2026).
- Nálezy se posílají implementátorovi vždy jedním blokem až na konci testů (20. 12. 2026).
- Obrázek `security-layers.png` (snímek ze Shreka „LAYERS!“) na webu je trvalá výjimka – je v pořádku, nehlásit (21. 12. 2026).
- U dalšího kandidáta (rc) se ověřují jen opravy odeslaných nálezů, nic dalšího. Ostré vydání se dělá rovnou z kandidáta a samostatně se netestuje (21. 12. 2026).
- Windows virtuál má 6 GB paměti a je rychlý: změřeno 21. 12. – start appky do okna 2,1 s, triviální vm_run ~1,7 s, vm_screenshot <1 s. Pomalost netvrdit jako příčinu bez měření (21. 12. 2026).
- Verze 0.1.1 se netestuje (23. 12. 2026).
