# Šablony

## S1 Přidání neplatné šablony
Pokrývá: templates/R2
1. Přidám jako šablonu obyčejný zip, který šablonou není.

Očekávám: odmítnutí s důvodem.

## S2 Nový projekt ze šablony bez šablon
Pokrývá: templates/R1
1. Kliknu Nový projekt ze šablony, když žádnou nemám.

Očekávám: vysvětlení, jak šablonu získat/přidat.

## S3 Neplatné zipy z `builds/templates`
Pokrývá: templates/R2, templates/R6
1. Postupně přidám `invalid-damaged`, `invalid-missing-manifest`, `invalid-password-in-settings`, `invalid-path-outside`.

Očekávám: každý odmítnutý s českým srozumitelným důvodem a radou, co dělat; u hesla, že šablona smí mít jen jména tajemství.

## S4 Přidání, licence, nová verze a odebrání
Pokrývá: templates/R2, templates/R3, templates/R5, templates/R7, templates/R8
1. Přidám `valid-web-v-pythonu-1.0.0.zip`: projdu náhled (název, popis, autor, verze, úvodní prompt, licence), zkusím Přidat bez souhlasu, pak se souhlasem.
2. Přidám 1.1.0 (stejná licence), pak znovu 1.0.0.
3. Šablonu odeberu.

Očekávám: bez souhlasu nejde přidat a okno řekne proč; 1.1.0 nahradí 1.0.0 bez nového souhlasu; starší verzi okno odmítne česky už v náhledu; po odebrání projekty ze šablony zůstanou.

## S5 Projekt ze šablony v okně i od agenta
Pokrývá: templates/R1, templates/R6, templates/R7
1. V okně založím projekt ze šablony, v detailu odškrtnu jednu položku nastavení a kliknu Použít nastavení.
2. Náhradní agent zavolá `list_templates`, `get_template_prompt` (podle šablony), `request_project` s `create` a `template`, `get_environment` a `run_command` (`git log`, `git tag`).

Očekávám: soubory, `TEMPLATE-LICENSE`, git s prvním stavem „Projekt ze šablony …“ bez značky; nastavení platí jen potvrzené položky; agent dostane prompt a `settings_pending`; uživatel v hlavním okně vidí, že nastavení projektu od agenta čeká na potvrzení, a žádost uvádí šablonu.
