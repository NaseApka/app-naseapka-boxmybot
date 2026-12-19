# Šablony projektů

Šablona projektu je připravený začátek práce: soubory projektu, případně
licence, nastavení projektu a úvodní pokyny pro agenta. Z jedné šablony jde
založit libovolně mnoho projektů. Založený projekt je na šabloně nezávislý,
pozdější změna šablony ho neovlivní.

Šablonu přidáte jen v okně appky (výběrem souboru nebo přetažením). Agent ji
přidat nemůže a nemůže ani souhlasit s její licencí. Před přidáním okno ukáže
název, popis, autora, verzi, úvodní pokyny a licenci.

<a id="zip"></a>

## Co obsahuje zip

Šablona je jeden soubor `.zip`. V jeho kořeni je:

| Položka | Povinná | Obsah |
|---|---|---|
| `boxmybot-template.yaml` | ano | popis šablony (níže) |
| `files/` | ano | soubory, které se zkopírují do nového projektu |
| soubor licence, např. `LICENSE` | ne | znění licence; leží mimo `files/` |
| soubor s úvodními pokyny, např. `PROMPT.md` | ne | text pro agenta v Markdownu |

<a id="manifest"></a>

## Popis šablony

Soubor `boxmybot-template.yaml` je ve formátu YAML:

| Pole | Povinné | Obsah |
|---|---|---|
| `id` | ano | stálý identifikátor z malých písmen bez diakritiky, číslic a pomlček, např. `web-firmy`; podle něj appka pozná další verze téže šablony |
| `name` | ano | název, který uvidí uživatel |
| `description` | ano | krátký popis |
| `author` | ano | autor |
| `version` | ano | verze ve tvaru `1.0.0` |
| `license` | ne | cesta k souboru licence v zipu, např. `LICENSE` |
| `prompt` | ne | cesta k souboru s úvodními pokyny, např. `PROMPT.md` |
| `settings` | ne | nastavení projektu (níže) |

**Licence.** Má-li šablona licenci, uživatel ji před přidáním musí odsouhlasit
zaškrtnutím „Souhlasím s licencí“. Appka si uloží znění a datum souhlasu.
V novém projektu je licence jako soubor `TEMPLATE-LICENSE`.

**Verze.** Šablona se stejným `id` a vyšší verzí nahradí v seznamu starší.
Nižší nebo stejnou verzi appka odmítne. Změní-li se znění licence, je potřeba
nový souhlas. Projekty založené dřív se nemění.

<a id="settings"></a>

## Nastavení projektu

Pole `settings` může obsahovat:

| Položka | Obsah |
|---|---|
| `network` | adresy, na které smí projekt na internet, např. `pypi.org`, nebo názvy připravených sad adres, např. `npm` |
| `remote_servers` | vzdálené servery: `name`, `protocol` (`sftp` nebo `ftps`), `host`, `port` (nepovinný), `username`, `auth` (`password` nebo `key`), `remote_dir`, `permission` (`read`, `read_write` nebo `read_write_delete`) |
| `packages` | programy pro Linux projektu, jména balíčků Alpine Linuxu |
| `secrets` | jména tajemství s popisem (`name`, `description`), která má uživatel doplnit; hodnota se do šablony nepíše |
| `agent_notes` | pokyny pro agenta, přidají se k úvodním pokynům |

Nastavení neplatí samo. Po založení projektu ho okno ukáže po položkách
a uživatel ho potvrdí tlačítkem **Použít nastavení**; jednotlivé položky může
odškrtnout. Platí to i tehdy, když projekt založil agent. Projekt jde používat
i před potvrzením.

<a id="prompt"></a>

## Úvodní pokyny pro agenta

Úvodní pokyny řeknou agentovi, jak s projektem pracovat. Agent si je vyžádá
na začátku práce; appka mu u projektu ze šablony řekne, že existují. Pokyny
mu nedávají žádná oprávnění navíc.

<a id="refused"></a>

## Co appka odmítne

Appka šablonu nepřidá a řekne proč, když:

- zip je poškozený nebo větší než 50 MB;
- popis `boxmybot-template.yaml` chybí, nejde přečíst nebo v něm chybí
  povinné pole;
- některá cesta v zipu vede mimo něj (obsahuje `..` nebo začíná `/`);
- zip obsahuje odkaz (symlink);
- některý soubor má po rozbalení přes 100 MB nebo všechny dohromady přes 1 GB;
- ve `files/` je složka `.git`;
- nastavení obsahuje heslo nebo hodnotu tajemství; uvádějí se jen jména.

Soubory, které appka chrání (například nastavení gitu), okno před přidáním
vyjmenuje. Nepotvrzené se do projektu nezkopírují.

<a id="example"></a>

## Příklad

Malá šablona pro jednoduchý web v Pythonu. Zip `web-v-pythonu.zip` obsahuje:

```
boxmybot-template.yaml
LICENSE
PROMPT.md
files/app.py
files/requirements.txt
```

`boxmybot-template.yaml`:

```yaml
id: web-v-pythonu
name: Jednoduchý web v Pythonu
description: Webová stránka s Flaskem, kterou agent spustí a ukáže.
author: Jana Nováková
version: 1.0.0
license: LICENSE
prompt: PROMPT.md
settings:
  network:
    - pypi.org
    - files.pythonhosted.org
  packages:
    - py3-pip
  secrets:
    - name: CONTACT_EMAIL
      description: E-mail, na který mají chodit zprávy z formuláře
  agent_notes: Odpovídej česky a změny ukazuj snímkem stránky.
```

`PROMPT.md`:

```markdown
Projekt je jednoduchý web ve Flasku. Nejdřív nainstaluj závislosti
z requirements.txt, spusť app.py na pozadí a pošli snímek stránky.
```

`files/app.py`:

```python
from flask import Flask

app = Flask(__name__)


@app.route("/")
def home():
    return "<h1>Ahoj z BoxMyBot</h1>"


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)
```

`files/requirements.txt`:

```
flask
```

`LICENSE`: libovolný text licence, například licence MIT.

Zip vyrobíte tak, že všechny položky dáte do jedné složky a zabalíte **obsah**
složky (ne složku samotnou), aby `boxmybot-template.yaml` ležel v kořeni zipu.
