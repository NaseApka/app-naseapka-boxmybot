# Požadavky

Jediný zdroj pravdy appky. Soubor `<oblast>.md` drží položky jedné oblasti:

```
## R1 · scénář · zákazník
Text požadavku, odkazy [[R2]] nebo [[jina-oblast/R3]].
@schváleno: zákazník
```

Typ: `scénář`, `funkční`, `kvalitativní`, `omezení`, `rozhraní`.
Zdroj: `zákazník`, `konzultant`. Číslo se v souboru znovu nepoužije.
Formát hlídá `scripts/check_reqvis.py`.
