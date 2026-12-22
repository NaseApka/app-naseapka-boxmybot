# TODO – vydání 0.1.0 (přerušeno 21. 12. 2026)

Podrobný stav je v NEXT.md; tady jen to, kde se navazuje.

## Hotové
- Rozsah 0.1.0 (minor) potvrzen: osm jazyků a obrázky a titulky na webu. Podklady jsou kompletní, brána je zavřená a Mac se netestuje.
- rc.1 = 84d9e69 (zastaven). rc.2 = 01b40d8 (bez pushe): opravy U-71, U-72 a U-74–U-81 ověřené, výsledek testera je zapsaný v NEXT.md.
- Pokyny člověka (21. 12.): U-84 (Shrek na webu) je trvalá výjimka. U dalšího kandidáta se ověřují jen opravy odeslaných nálezů, plný průchod se nedělá a vydává se rovnou z kandidáta.

## Rozpracované
- Opravy U-82, U-83 a U-91 jsou hotové a ověřené testerem v sestavení z 21. 12. 09:13, člověk je potvrdil. Commit rc.3 zatím nevznikl.

## Další krok
1. request_commit „Release candidate 0.1.0-rc.3“ (bez tagu, push: false) a hash zapsat do NEXT.md. Tester opravy už ověřil, další test se nedělá (pokyn člověka).
2. Doplnit poznámky k vydání o opravy z changelogu (tajemství, tlačítko Kopírovat, kontrola webového serveru, odinstalace) a ukázat člověku „připraveno vydat 0.1.0 z <rc.3>“ i s riziky: AI překlady nikdo nečetl, neověřené scénáře.
3. Na pokyn „vydej“ zavolat request_commit s tagem v0.1.0 a push: true, pak uzavřít podle kroku 9.
