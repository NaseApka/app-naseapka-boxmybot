# Szablony projektów

Szablon projektu to przygotowany początek pracy: pliki projektu, ewentualnie
licencja, ustawienia projektu i instrukcje startowe dla agenta. Z jednego
szablonu można utworzyć dowolnie wiele projektów. Utworzony projekt jest
niezależny od szablonu, późniejsza zmiana szablonu na niego nie wpływa.

Szablon dodaje się tylko w oknie aplikacji (wybierając plik lub przeciągając go).
Agent nie może go dodać ani zaakceptować jego licencji. Przed dodaniem okno
pokaże nazwę, opis, autora, wersję, instrukcje startowe i licencję.

<a id="zip"></a>

## Co zawiera zip

Szablon to jeden plik `.zip`. W jego katalogu głównym jest:

| Pozycja | Wymagana | Zawartość |
|---|---|---|
| `boxmybot-template.yaml` | tak | opis szablonu (poniżej) |
| `files/` | tak | pliki, które zostaną skopiowane do nowego projektu |
| plik licencji, np. `LICENSE` | nie | treść licencji; leży poza `files/` |
| plik z instrukcjami startowymi, np. `PROMPT.md` | nie | tekst dla agenta w Markdownie |

<a id="manifest"></a>

## Opis szablonu

Plik `boxmybot-template.yaml` jest w formacie YAML:

| Pole | Wymagane | Zawartość |
|---|---|---|
| `id` | tak | stały identyfikator z małych liter bez znaków diakrytycznych, cyfr i łączników, np. `web-firmy`; po nim aplikacja rozpoznaje kolejne wersje tego samego szablonu |
| `name` | tak | nazwa widoczna dla użytkownika |
| `description` | tak | krótki opis |
| `author` | tak | autor |
| `version` | tak | wersja w postaci `1.0.0` |
| `license` | nie | ścieżka do pliku licencji w zipie, np. `LICENSE` |
| `prompt` | nie | ścieżka do pliku z instrukcjami startowymi, np. `PROMPT.md` |
| `settings` | nie | ustawienia projektu (poniżej) |

**Licencja.** Jeśli szablon ma licencję, użytkownik musi ją przed dodaniem
zaakceptować, zaznaczając „Akceptuję licencję”. Aplikacja zapisuje treść i datę
zgody. W nowym projekcie licencja jest plikiem `TEMPLATE-LICENSE`.

**Wersje.** Szablon z tym samym `id` i wyższą wersją zastępuje na liście
starszy. Niższą lub taką samą wersję aplikacja odrzuci. Jeśli zmieni się treść
licencji, potrzebna jest nowa zgoda. Wcześniej utworzone projekty się nie zmieniają.

<a id="settings"></a>

## Ustawienia projektu

Pole `settings` może zawierać:

| Pozycja | Zawartość |
|---|---|
| `network` | adresy, z którymi projekt może łączyć się w internecie, np. `pypi.org`, lub nazwy gotowych zestawów adresów, np. `npm` |
| `remote_servers` | serwery zdalne: `name`, `protocol` (`sftp` lub `ftps`), `host`, `port` (opcjonalny), `username`, `auth` (`password` lub `key`), `remote_dir`, `permission` (`read`, `read_write` lub `read_write_delete`) |
| `packages` | programy dla Linuxa projektu, nazwy pakietów Alpine Linux |
| `secrets` | nazwy sekretów z opisem (`name`, `description`), które użytkownik ma uzupełnić; wartości nie wpisuje się do szablonu |
| `agent_notes` | instrukcje dla agenta, dołączane do instrukcji startowych |

Ustawienia nie obowiązują same. Po utworzeniu projektu okno pokaże je pozycja
po pozycji, a użytkownik potwierdzi je przyciskiem **Zastosuj ustawienia**;
poszczególne pozycje może odznaczyć. Dotyczy to także projektu utworzonego przez
agenta. Projektu można używać także przed potwierdzeniem.

<a id="prompt"></a>

## Instrukcje startowe dla agenta

Instrukcje startowe mówią agentowi, jak pracować z projektem. Agent pobiera je
na początku pracy; przy projekcie z szablonu aplikacja informuje go, że istnieją.
Instrukcje nie dają mu żadnych dodatkowych uprawnień.

<a id="refused"></a>

## Co aplikacja odrzuci

Aplikacja nie doda szablonu i poda przyczynę, gdy:

- zip jest uszkodzony lub większy niż 50 MB;
- brakuje opisu `boxmybot-template.yaml`, nie da się go odczytać lub brakuje
  w nim wymaganego pola;
- któraś ścieżka w zipie prowadzi poza niego (zawiera `..` lub zaczyna się od `/`);
- zip zawiera odnośnik (symlink);
- któryś plik po rozpakowaniu ma ponad 100 MB lub wszystkie razem ponad 1 GB;
- w `files/` jest folder `.git`;
- ustawienia zawierają hasło lub wartość sekretu; podaje się tylko nazwy.

Pliki, które aplikacja chroni (na przykład ustawienia gita), okno wymieni przed
dodaniem. Niepotwierdzone nie zostaną skopiowane do projektu.

<a id="example"></a>

## Przykład

Mały szablon prostej strony w Pythonie. Zip `web-v-pythonu.zip` zawiera:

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

`LICENSE`: dowolny tekst licencji, na przykład licencja MIT.

Zip utworzysz, umieszczając wszystkie pozycje w jednym folderze i pakując
**zawartość** folderu (nie sam folder), tak aby `boxmybot-template.yaml` leżał
w katalogu głównym zipu.
