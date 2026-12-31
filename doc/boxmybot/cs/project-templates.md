# Šablony projektů

Šablona projektu je připravený začátek práce: soubory a složky, které se
objeví v novém projektu. Z jedné šablony jde založit libovolně mnoho projektů.
Šablona má verze. Projekt si pamatuje, ze které šablony a verze vznikl. Když
vyjde novější verze, appka ji projektu nabídne a agent ho na ni po souhlasu
uživatele převede.

Šablonu přidáte jen v okně appky, a to buď ze souboru (výběrem nebo
přetažením zipu), nebo z odkazu (vložením adresy). Agent ji přidat ani nahrát
její novou verzi nemůže. Před přidáním okno ukáže název, verzi, původ (soubor,
nebo adresu serveru odkazu) a obsah šablony jako strom složek a souborů
s velikostmi.

<a id="zip"></a>

## Co obsahuje zip

Šablona je jeden soubor `.zip` se soubory a složkami projektu. Jeho obsah se
v novém projektu objeví ve stejné struktuře, jak je v zipu. Výjimkou jsou dva
soubory popisu šablony, `boxmybot-template.yaml` a `boxmybot-migration.md`.
Appka je přečte, ale do projektu je nekopíruje.

Zip vyrobíte tak, že soubory projektu dáte do jedné složky a zabalíte její
**obsah** (ne složku samotnou). Oba soubory popisu musí být v kořeni zipu.

<a id="manifest"></a>

## Popis šablony: identifikátor, název a verze

V kořeni zipu musí být soubor `boxmybot-template.yaml` v kódování UTF-8:

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

- **`id`** je identifikátor šablony ve tvaru UUID
  (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, šestnáctkové číslice). Vygenerujte
  ho jednou náhodně a mezi verzemi ho neměňte, podle něj appka pozná, že jde
  o tutéž šablonu. Vygenerujete ho třeba příkazem `uuidgen` (macOS, Linux),
  v PowerShellu `[guid]::NewGuid()` nebo v Pythonu
  `python3 -c "import uuid; print(uuid.uuid4())"`. Velikost písmen nevadí.
- **`name`** je název šablony, 1 až 60 znaků, jak ho uvidí uživatelé. Na
  názvu souboru zipu už nezáleží. Dvě různé šablony mohou mít stejný název,
  okno u šablon ukazuje název i verzi.
- **`version`** je číslo verze: 1 až 4 nezáporná celá čísla oddělená tečkou
  (`2`, `2.3`, `2.3.1`). Verze se porovnávají číselně po částech a chybějící
  část je 0, takže `2.3` je totéž co `2.3.0` a `2.10` je novější než `2.9`.
  Číslo s tečkou dejte do uvozovek, aby ho YAML nebral jako desetinné číslo.
  Bez uvozovek appka takovou verzi odmítne; celé číslo (`version: 2`) přijme.
- **`public_key`** je veřejný klíč autora ve formátu OpenSSH, jen typ Ed25519
  (řádek `ssh-ed25519 AAAA…` ze souboru `.pub`, komentář na konci nevadí).
  Podle něj appka pozná, že další verze pochází od vás (viz Podpis verze).

<a id="migration"></a>

## Pokyny k převodu na novou verzi

Ke každé verzi kromě první přiložte do kořene zipu soubor
`boxmybot-migration.md` (UTF-8). Jsou to pokyny pro agenta, jak převést
projekt z **předchozí** verze na **tuto** verzi. Zip každé verze nese pokyny
jen ke své verzi. Když projekt přeskočí několik verzí, agent dostane pokyny
všech chybějících verzí postupně, od nejnižší.

Pište konkrétně, co se změnilo a co má agent udělat, například:

```markdown
Verze 1.1 přechází z Flasku na FastAPI.

- Přepiš routy z app.py do main.py ve stylu FastAPI.
- V requirements.txt nahraď flask za fastapi a uvicorn.
- Spouštěj aplikaci příkazem uvicorn main:app --host 0.0.0.0 --port 8000.
- Upravené soubory uživatele zachovej; když si nejsi jistý, zeptej se.
```

Seznam přidaných, změněných a odebraných souborů pokyny opakovat nemusí.
Appka ho agentovi i uživateli dá sama.

<a id="signature"></a>

## Podpis verze

Každá verze kromě první musí být podepsaná vaším soukromým klíčem. Appka si
při přidání šablony zapamatuje `public_key` z verze, se kterou šablonu
přidala, a každou další verzi ověří proti němu. Tak pozná, že verze pochází od
vás, i když ji uživatel dostane odkazem nebo souborem od někoho jiného.

**Klíč vytvoříte jednou** příkazem (macOS, Linux i Windows s OpenSSH):

```
ssh-keygen -t ed25519 -f boxmybot-autor -C autor@example.cz
```

Vznikne soukromý klíč `boxmybot-autor` a veřejný klíč `boxmybot-autor.pub`.
Obsah souboru `.pub` vložte do `public_key` v `boxmybot-template.yaml`.
Soukromý klíč nikomu nedávejte a nedávejte ho do šablony ani do repozitáře.

**Verzi podepíšete** přiloženým skriptem (níže). Dejte soubory verze do jedné
složky včetně `boxmybot-template.yaml` a případně `boxmybot-migration.md`
a spusťte:

```
python3 sign_template.py web-v-pythonu boxmybot-autor web-v-pythonu-1.1.zip
```

Skript spočítá otisk obsahu, podepíše ho programem `ssh-keygen` a sestaví zip
i s podpisem `boxmybot-signature.sig`. Potřebuje jen Python 3 a OpenSSH.
Podpis pokrývá všechny soubory zipu, takže po podepsání už nic neměňte, jinak
podpis přestane platit.

**Výměna klíče.** Chcete-li klíč vyměnit, vytvořte nový, vložte jeho `.pub` do
`public_key` další verze a tu verzi podepište ještě **dosavadním** klíčem.
Appka ji přijme bez varování a od té doby ověřuje novým klíčem.

**Co uvidí uživatel.** Verzi podepsanou vaším klíčem appka přijme bez
varování. Verzi bez podpisu (podpis chybí, nejde přečíst nebo po podepsání
někdo změnil soubor) nebo podepsanou jiným klíčem nepřijme, dokud ji
uživatel výslovně nepřijme tlačítkem Přesto přijmout po červeném varování
„POZOR: verze nemá podpis autora. Nemusí pocházet od autora šablony.“,
nebo „POZOR: verze je podepsaná jiným klíčem, než dosud. Nemusí pocházet od
autora šablony.“ Agent podpisy ani přijetí ovlivnit nemůže.

**Když klíč unikne**, může kdokoli vydat verzi, kterou appka přijme jako
pravou. Klíč proto chraňte. Při úniku vydejte šablonu znovu s novým `id`
a novým klíčem a uživatelům řekněte, ať přidají novou šablonu.

<a id="sign-script"></a>

### Skript k podepsání

Uložte ho jako `sign_template.py`:

```python
#!/usr/bin/env python3
"""Signs a version of a BoxMyBot template and builds its zip.

Usage: python3 sign_template.py <template folder> <private key> <output zip>
"""
import hashlib
import os
import subprocess
import sys
import tempfile
import unicodedata
import zipfile

SIGNATURE = "boxmybot-signature.sig"


def files(folder):
    found = {}
    for root, dirs, names in os.walk(folder):
        dirs[:] = [d for d in dirs if d != ".git"]
        for name in names:
            full = os.path.join(root, name)
            path = os.path.relpath(full, folder).replace(os.sep, "/")
            path = unicodedata.normalize("NFC", path)
            if path != SIGNATURE:
                found[path] = full
    return dict(sorted(found.items(), key=lambda item: item[0].encode("utf-8")))


def digest(found):
    lines = ["boxmybot-template-content-v1\n"]
    for path, full in found.items():
        with open(full, "rb") as f:
            lines.append(f"{hashlib.sha256(f.read()).hexdigest()}  {path}\n")
    return "".join(lines).encode("utf-8")


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    folder, key, output = sys.argv[1:]
    found = files(folder)
    with tempfile.TemporaryDirectory() as tmp:
        content = os.path.join(tmp, "content")
        with open(content, "wb") as f:
            f.write(digest(found))
        subprocess.run(["ssh-keygen", "-Y", "sign", "-f", key,
                        "-n", "boxmybot-template", content], check=True)
        with open(content + ".sig", "rb") as f:
            signature = f.read()
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as z:
        for path, full in found.items():
            z.write(full, path)
        z.writestr(SIGNATURE, signature)
    print(f"Done: {output}, {len(found)} files, signed")


if __name__ == "__main__":
    main()
```

<a id="new-version"></a>

## Nová verze

**Šablona ze souboru.** V seznamu šablon zvolte u šablony Nahrát novou verzi
a vyberte zip, nebo zip na seznam šablon přetáhněte. Appka novou verzi přijme,
jen když má zip stejné `id` a vyšší `version` než poslední přijatá verze. Jinak
ji odmítne s důvodem („Soubor je jiná šablona“, „Verze 1.0 není novější než
1.1“) a šablona zůstane beze změny. Kontroly obsahu platí stejně jako při
přidání.

**Šablona z odkazu.** Novou verzi nikam nenahráváte. Stačí ji zveřejnit na
serveru (viz níže) a appka si ji při další kontrole najde sama.

**Co uvidí uživatel.** Appka novou verzi zkontroluje, když projekt ze šablony
povolí agentovi, když uživatel v detailu projektu zvolí Zkontrolovat novou
verzi, a když se zeptá agent. Je-li nejnovější verze vyšší než verze projektu,
objeví se nahoře v hlavním okně žádost. Obsahuje projekt, šablonu, původ,
verzi projektu, novou verzi, pokyny všech chybějících verzí a seznam změněných
souborů. Uživatel ji potvrdí, nebo odmítne. Odmítnutí nic nezmění a žádost se
při další kontrole objeví znovu.

**Převod projektu.** Po potvrzení appka uloží současný stav projektu, aby se
k němu šlo vrátit, a agent projekt převede postupně, verzi po verzi. U každého
souboru se dozví, jestli ho uživatel od předchozí verze měnil. Nezměněný
soubor nahradí novou verzí, změněný sloučí tak, aby se úpravy uživatele
neztratily, a když si není jistý, zeptá se. Projekt bez gitu převod nezačne
a appka nabídne git zapnout. Rozpracovaný převod přežije restart appky.

Projekty založené ze šablony dřív se bez potvrzení uživatele nikdy nezmění.

<a id="link"></a>

## Zveřejnění na odkazu

Šablonu můžete místo souboru zveřejnit na vlastním serveru, například pro
účastníky kurzu. Uživatel vloží do appky odkaz `https://` a appka si z něj
stahuje nové verze sama. Odkaz smí obsahovat token, třeba
`https://kurz.example.cz/sablony/web?token=…`. Appka ho drží jako heslo:
neukazuje ho (v okně je vidět jen adresa serveru), nezapisuje ho do záznamů
a nepředá ho agentovi ani do Linuxu. Odkaz musí používat HTTPS s platným
certifikátem a přesměrovat smí jen zase na `https://`.

**Seznam verzí.** Na dotaz `GET` na odkaz server vrátí JSON
(`Content-Type: application/json`, nejvýš 1 MB):

```json
{
  "boxmybot_template_source": 1,
  "id": "b5c29f0e-a192-4e75-a416-8d7685c06619",
  "versions": [
    { "version": "1.0", "url": "1.0.zip", "sha256": "<64 šestnáctkových číslic>" },
    { "version": "1.1", "url": "https://kurz.example.cz/sablony/web/1.1.zip?token=…", "sha256": "<64 šestnáctkových číslic>" }
  ]
}
```

- `boxmybot_template_source` je verze tohoto rozhraní, zatím vždy `1`.
- `id` je identifikátor šablony z `boxmybot-template.yaml`.
- `versions` obsahuje všechny verze, které jde stáhnout. Nejnovější je ta
  s nejvyšší `version`, na pořadí v seznamu nezáleží.
- `url` je adresa zipu verze, buď absolutní `https://`, nebo relativní vůči
  odkazu. Smí nést vlastní token.
- `sha256` je kontrolní součet zipu (třeba `sha256sum 1.1.zip`, v PowerShellu
  `Get-FileHash 1.1.zip`).

**Stažení verze.** Appka zip stáhne dotazem `GET` na jeho `url` a ověří, že
odpovídá `sha256` a že jeho `boxmybot-template.yaml` má stejné `id`
a `version` jako záznam v seznamu. Vadnou verzi odmítne s důvodem. Na každou
odpověď čeká nejvýš 30 sekund.

**Starší verze nemažte.** Projekt, který několik verzí přeskočil, potřebuje
stáhnout všechny chybějící, protože každá nese své pokyny.

<a id="invalid-link"></a>

## Neplatný odkaz

Když má uživatel o šablonu přijít, třeba po odhlášení z kurzu, odpovězte na
dotaz na seznam verzí i na zip stavem HTTP **401, 403, 404 nebo 410**. Appka
pak uživateli řekne: „Šablonu nejde aktualizovat: odkaz už neplatí, například
po odhlášení z kurzu. Projekt zůstal beze změny.“ a nabídne vložení nového
odkazu.

Jakákoli jiná chyba, tedy jiný stav HTTP, neplatný JSON, vypršení času nebo
nedostupná síť, znamená, že zdroj teď neodpovídá. Appka to zkusí znovu při
další kontrole a projekt nemění.

Projekty už převedené ani rozpracovaný převod s už staženými verzemi se
neplatným odkazem nepokazí.

Další hlášky u šablony z odkazu:

- **Odkaz patří jiné šabloně**: seznam verzí má jiné `id`, než má šablona. Appka se chová jako u neplatného odkazu a vyzve k vložení odkazu na správnou šablonu.
- **Šablona nemá uložený odkaz**: šablona se obnovila ze zálohy bez obnovovacího kódu. Appka nové verze nehledá, dokud uživatel odkaz nevloží znovu.
- **Verze ze zdroje je vadná**: zip neodpovídá `sha256`, má jiné `id` či `version`, nebo není platný. Appka řekne důvod, projekt nemění a při další kontrole to zkusí znovu.

<a id="prompt"></a>

## Doporučené soubory

Appka je nevyžaduje ani nečte, ale do šablony se hodí:

| Soubor | K čemu |
|---|---|
| `AGENTS.md` | pokyny pro agenta: jak s projektem pracovat, co spustit, na co si dát pozor; agenti ho v projektu sami najdou a přečtou |
| `LICENSE` | podmínky, za kterých smí lidé šablonu používat; appka jejich dodržení neověřuje |

<a id="settings"></a>

## Nastavení projektu

Povolené adresy, vzdálené servery a tajemství šablona nenastavuje. Potřebuje-li
projekt přístup na internet, napište do `AGENTS.md`, ať si o něj agent požádá.
Uživatel žádost uvidí v okně a rozhodne.

<a id="refused"></a>

## Co appka odmítne

Appka šablonu ani její verzi nepřijme a řekne proč, když:

- zip je poškozený nebo větší než 50 MB;
- v kořeni zipu chybí `boxmybot-template.yaml`, nebo v něm chybí platné `id`,
  `name`, `version` či `public_key`;
- zip kromě souborů popisu šablony nic dalšího neobsahuje;
- některá cesta v zipu vede mimo něj (obsahuje `..` nebo začíná `/`);
- zip obsahuje odkaz (symlink);
- některý soubor má po rozbalení přes 100 MB nebo všechny dohromady přes 1 GB;
- v zipu je složka `.git`;
- další verze nemá platný podpis vašeho klíče a uživatel ji po varování
  nepřijme (viz Podpis verze);
- verze z odkazu neodpovídá svému `sha256`, nebo má jiné `id` či `version` než
  záznam v seznamu verzí.

Soubory, které mohou na počítači samy spouštět příkazy (například nastavení
editoru ve složce `.vscode`), okno před přidáním i před převodem na novou
verzi vyjmenuje. Nepotvrzené se do projektu nevytvoří. Soubor, který uživatel
změnil, appka při převodu nepřepíše. V detailu projektu řekne, že jeho novou
verzi nepřevzala, a tlačítkem Porovnat ukáže rozdíl.

<a id="example"></a>

## Příklad

Malá šablona pro jednoduchý web v Pythonu, verze 1.0. Zip obsahuje:

```
boxmybot-template.yaml
AGENTS.md
LICENSE
app.py
requirements.txt
```

`boxmybot-template.yaml`:

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

`AGENTS.md`:

```markdown
Projekt je jednoduchý web ve Flasku. Nejdřív nainstaluj závislosti
z requirements.txt, spusť app.py na pozadí a pošli snímek stránky.
Odpovídej česky.
```

`app.py`:

```python
from flask import Flask

app = Flask(__name__)


@app.route("/")
def home():
    return "<h1>Ahoj z BoxMyBot</h1>"


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)
```

`requirements.txt`:

```
flask
```

`LICENSE`: libovolný text licence, například licence MIT.

Verze 1.1 téže šablony má v `boxmybot-template.yaml` jen jiné číslo
(`version: "1.1"`), navíc soubor `boxmybot-migration.md` s pokyny, jak
projekt z verze 1.0 převést (příklad výše v části Pokyny k převodu na novou
verzi), a je podepsaná skriptem `sign_template.py`.
