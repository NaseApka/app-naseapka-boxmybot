# Pokyny člověka pro UX testy

Trvalé pokyny k postupu testování. Platí, dokud je člověk nezmění.

- Funkce se testuje primárně na Linuxu; Windows a macOS až sekundárně, po Linuxu (20. 12. 2026).
- Překlady a jazyky se testují hlavně v neslovanském jazyce, typicky v němčině, ne v další slovanské řeči (20. 12. 2026).
- Nálezy se posílají implementátorovi vždy jedním blokem až na konci testů (20. 12. 2026).
- Obrázek `security-layers.png` (snímek ze Shreka „LAYERS!“) na webu je trvalá výjimka – je v pořádku, nehlásit (21. 12. 2026).
- U dalšího kandidáta (rc) se ověřují jen opravy odeslaných nálezů, nic dalšího. Ostré vydání se dělá rovnou z kandidáta a samostatně se netestuje (21. 12. 2026).
- Windows virtuál má 6 GB paměti a je rychlý: změřeno 21. 12. – start appky do okna 2,1 s, triviální vm_run ~1,7 s, vm_screenshot <1 s. Pomalost netvrdit jako příčinu bez měření (21. 12. 2026).
- Verze 0.1.1 se netestuje (23. 12. 2026).
- Počítač pc-mamka se na testování nepoužívá. Počítač pc-tatka smí tester použít, když je to opravdu potřeba (skutečný hardware, WHPX, výkon); před každou změnou na něm pošle člověkovi přesný plán a čeká na výslovný souhlas (30. 12. 2026, mění zákaz z téhož dne).
- Nálezy (chyby) posílat implementátorovi automaticky bez čekání na schválení; ke schválení dávat jen hodně sporné (30. 12. 2026).
- Tajné hodnoty (tokeny, obnovovací kódy, hesla) se do ux/ nepíší, jen kde leží (30. 12. 2026).
- Scénáře se netvoří a nevracejí pro situace, kde se ruční test musí časově trefit do krátkého okna (kratšího než asi 10 s), např. odinstalace doplňku během běžícího snímku, přerušení odinstalace doplňku nebo přerušení aktualizace v přesné fázi výměny souborů či systémové části. Takové souběhy ověřují automatické testy implementátora; v UX scénářích zůstávají jen přerušení, která jdou spolehlivě zopakovat (např. kill uprostřed instalace trvající desítky sekund). Vyřazeno 31. 12. 2026: doplnky S4 k3 (snímek), doplnky S8 (odinstalace během snímku), samooprava S1 k3 (odinstalace), samooprava S3 (přesná fáze aktualizace) (31. 12. 2026).
