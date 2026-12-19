# Šablony projektů

## Formát zipu (`templates/R2`, `templates/R3`, `templates/R6`, `templates/R7`)

Šablona je zip s manifestem `boxmybot-template.yaml` v kořeni a složkou `files/` se soubory projektu.

| Pole manifestu | Povinné | Obsah |
|---|---|---|
| `id` | ano | stálý identifikátor `[a-z0-9-]+`, podle něj se poznají verze |
| `name`, `description`, `author` | ano | text |
| `version` | ano | semver |
| `license` | ne | cesta k souboru licence v zipu (`LICENSE` mimo `files/`) |
| `prompt` | ne | cesta k Markdownu s úvodním promptem |
| `settings` | ne | §Nastavení projektu |

Odmítne se s důvodem: poškozený zip, zip nad 50 MB (`templates/R2`), chybějící nebo neplatný manifest, cesty mimo zip (`..`, absolutní), odkazy, soubor nad 100 MB nebo celkem nad 1 GB po rozbalení, `.git` ve `files/`, hesla nebo hodnoty tajemství v nastavení (jen jména).

## Přidání (`templates/R2`, `templates/R3`, `templates/R5`)

Jen v okně (výběr souboru nebo přetažení); MCP nástroj pro přidání neexistuje. Před přidáním okno ukáže název, popis, autora, verzi, úvodní prompt a licenci.

- S licencí je přidání až po zaškrtnutí „Souhlasím s licencí“. Uloží se znění licence a datum souhlasu. Splnění podmínek appka neověřuje.
- Soubory chráněné podle `projects/R16` okno vyjmenuje jako u `github/R11`; nepotvrzené se při zakládání projektu nevytvoří.
- Šablona se uloží do dat appky (`templates/<id>/<version>.zip`) a do `templates.yaml` (`entities.md` §ProjectTemplate).
- Stejné `id` a vyšší verze nahradí v seznamu starší; nižší nebo stejnou okno odmítne. Liší-li se znění licence, je potřeba nový souhlas. Dosavadní projekty se nemění.

## Založení projektu (`templates/R1`, `templates/R6`)

V okně (Nový projekt → ze šablony) nebo nástrojem `request_project` s `create: true` a `template` (`id`), po povolení uživatelem. Postup:

1. Založí se složka projektu (stejná pravidla jako `request_project` s `create: true`), zkopírují se `files/` a licence šablony jako `TEMPLATE-LICENSE` (je-li).
2. Jádro založí git jako `init_git` (`github/R12`) a uloží první stav (commit v hlavní větvi, bez značky verze) s popisem „Projekt ze šablony <název> <verze>“ (`github/R16`).
3. Má-li šablona nastavení, okno ho ukáže po položkách s tlačítkem „Použít nastavení“ (jedním kliknutím) a možností položky odškrtnout. Platí až po potvrzení, i když projekt založil agent; agent dostane `settings_pending` a projekt jde používat i před potvrzením. Dokud nastavení čeká, je v hlavním okně mezi čekajícími žádostmi řádek „Projekt <název> čeká na potvrzení nastavení ze šablony“ s tlačítkem Zobrazit, které otevře detail projektu u nastavení, a řádek projektu nese tutéž značku (`ui.md` §Hlavní okno). Povolí-li uživatel v okně žádost agenta o založení projektu ze šablony s nastavením, okno hned otevře detail projektu u nastavení (`templates/R6`).
4. Projekt je dál na šabloně nezávislý; vazba se drží jen pro úvodní prompt (`template_id`, `template_version` v `state.yaml`).

### Nastavení projektu (`templates/R6`)

`settings` v manifestu: `network` (adresy ve formátu výjimek a názvy sad, `network/R5`), `remote_servers` (bez hesel, `remote/R2`), `packages` (balíčky Alpine, instalují se jako `sandbox/R5`), `secrets` (jména s popisem; detail projektu je nabídne doplnit), `agent_notes` (pokyny pro agenta, přidají se k úvodnímu promptu). Potvrzení zakládá výjimky jako zadané uživatelem a servery jako potvrzené.

## Úvodní prompt (`templates/R7`)

Nástroj `get_template_prompt` (`token` nebo `template`) vrátí prompt a pokyny z nastavení. `list_projects` a `get_environment` u projektu ze šablony uvedou, že prompt existuje, a pravidla prostředí agentovi řeknou, ať si ho na začátku práce vyžádá. `list_templates` vrátí přidané šablony (id, název, popis, verze), aby agent mohl prompt získat i podle šablony, se kterou chce uživatel pracovat. Prompt oprávnění nemění. V okně je prompt k přečtení u šablony i před přidáním.

## Záloha (`templates/R4`)

Se zapnutou zálohou nastavení (`features/backup/settings.md`) jde zip každé přidané šablony do servisního repozitáře `templates/<id>/<version>.zip` a `templates.yaml` se souhlasy do složky počítače. Obnova šablony vrátí i se souhlasy, bez nového souhlasu. Bez zálohy zůstávají jen na počítači.

## Odebrání (`templates/R8`)

Šablonu jde v okně odebrat ze seznamu; projekty ze šablony se nemění, ze zálohy nastavení zmizí při její další aktualizaci, `get_template_prompt` u nich pak vrátí, že šablona už není přidaná.

## Akceptační kritéria

1. Agent nemůže šablonu přidat ani souhlasit s licencí (`templates/R2`, `templates/R3`).
2. Zip s cestou mimo, odkazem, chybějícím manifestem nebo heslem v nastavení se odmítne s důvodem (`templates/R2`, `templates/R6`).
3. Projekt ze šablony má soubory, licenci a git s prvním uloženým stavem a bez značky verze; změna šablony ho neovlivní (`templates/R1`, `templates/R5`).
4. Nastavení ze šablony neplatí bez potvrzení uživatele, i když projekt založil agent (`templates/R6`).
4a. Po založení projektu ze šablony s nastavením agentem je v hlavním okně mezi čekajícími žádostmi i na řádku projektu vidět, že nastavení čeká na potvrzení, dokud ho uživatel nepotvrdí; po Povolit v okně se otevře detail projektu u nastavení (`templates/R6`).
5. Novější verze nahradí starší, změněná licence vyžádá nový souhlas (`templates/R5`).
6. Agent dostane úvodní prompt u projektu ze šablony i podle `id` šablony (`templates/R7`).
7. Po obnově ze zálohy jsou šablony a souhlasy zpět (`templates/R4`).
