# TODO – vydání 0.1.0 (přerušeno 20. 12. 2026)

Podrobný stav je v NEXT.md; tady jen to, kde se navazuje.

## Hotové
- Rozsah 0.1.0 potvrzen (minor): lokalizace do 8 jazyků (vč. přepínače v Nastavení a přeloženého „Co je nového“) a obrázky a titulky na webu. Podklady (req, spec, changelog, scénáře jazyky.md, web.md) jsou kompletní.
- Brána zavřená, editor požadavků informován. Mac se netestuje (pokyn člověka).
- Kandidát 0.1.0-rc.1 = 84d9e69 (lokálně, bez pushe).

## Rozpracované
- Průchod rc.1 zastaven. Tester poslal U-71, U-72, U-74–U-81 implementátorovi (6326a22ea580) (čeká na schválení člověkem); výsledek rc.1 mi došel a je v NEXT.md.
- Implementátor dodělává přepínač jazyka v Nastavení a má opravit nálezy a znovu sestavit web do dist/site (U-72).

## Další krok
1. VM windows11 znovu běží (člověk). Implementátor požádán dořešit U-76; po jeho hlášení rc.2 (i bez U-76, když příčinu nenajde).
2. request_commit „Release candidate 0.1.0-rc.2“, bez tagu, push: false; hash zapsat do NEXT.md.
3. Poslat testerovi plný průchod rc.2 na Windows a Linuxu, včetně web.md a jazyky S3.
4. Otevřené riziko pro člověka před vydáním: AI překlady nikdo nečetl (U-75 je první nález kvality).
