# Szablony projektów

Szablon projektu to przygotowany początek pracy: pliki i foldery, które pojawią się w nowym projekcie. Z jednego szablonu można założyć dowolnie wiele projektów. Szablon ma wersje. Projekt pamięta, z którego szablonu i której wersji powstał. Gdy pojawi się nowsza wersja, aplikacja zaproponuje ją projektowi, a po zgodzie użytkownika agent przeniesie projekt na nią.

Szablon dodasz tylko w oknie aplikacji, z pliku (wybierając lub przeciągając zip) albo z linku (wklejając adres). Agent nie może dodać szablonu ani wgrać jego nowej wersji. Przed dodaniem okno pokaże nazwę, wersję, pochodzenie (plik albo serwer linku) i zawartość szablonu jako drzewo folderów i plików z rozmiarami.

<a id="zip"></a>

## Co zawiera zip

Szablon to jeden plik `.zip` z plikami i folderami projektu. Jego zawartość pojawi się w nowym projekcie w tej samej strukturze co w zipie. Wyjątkiem są dwa pliki opisu szablonu, `boxmybot-template.yaml` i `boxmybot-migration.md`. Aplikacja je czyta, ale nie kopiuje do projektu.

Aby zrobić zip, umieść pliki projektu w jednym folderze i spakuj jego **zawartość** (nie sam folder). Oba pliki opisu muszą być w katalogu głównym zipa.

<a id="manifest"></a>

## Opis szablonu: identyfikator, nazwa i wersja

W katalogu głównym zipa musi być plik `boxmybot-template.yaml` w kodowaniu UTF-8:

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

- **`id`** to identyfikator szablonu w postaci UUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, cyfry szesnastkowe). Wygeneruj go raz losowo i nie zmieniaj między wersjami; po nim aplikacja pozna, że to ten sam szablon. Wygenerujesz go na przykład poleceniem `uuidgen` (macOS, Linux), w PowerShellu `[guid]::NewGuid()` albo w Pythonie `python3 -c "import uuid; print(uuid.uuid4())"`. Wielkość liter nie ma znaczenia.
- **`name`** to nazwa szablonu, od 1 do 60 znaków, tak jak zobaczą ją użytkownicy. Nazwa pliku zip nie ma już znaczenia. Dwa różne szablony mogą mieć tę samą nazwę; okno pokazuje przy szablonach nazwę i wersję.
- **`version`** to numer wersji: od 1 do 4 nieujemnych liczb całkowitych oddzielonych kropką (`2`, `2.3`, `2.3.1`). Wersje porównuje się liczbowo część po części, a brakująca część to 0, więc `2.3` to to samo co `2.3.0`, a `2.10` jest nowsza niż `2.9`. Ujmij numer w cudzysłów, aby YAML nie odczytał go jako liczby dziesiętnej. Bez cudzysłowu aplikacja taką wersję odrzuci; liczbę całkowitą (`version: 2`) przyjmie.
- **`public_key`** to klucz publiczny autora w formacie OpenSSH, tylko typu Ed25519 (wiersz `ssh-ed25519 AAAA…` z pliku `.pub`; komentarz na końcu nie przeszkadza). Po nim aplikacja pozna, że kolejne wersje pochodzą od Ciebie (zob. Podpis wersji).

<a id="migration"></a>

## Instrukcje przejścia na nową wersję

Do każdej wersji oprócz pierwszej dołącz w katalogu głównym zipa plik `boxmybot-migration.md` (UTF-8). To instrukcje dla agenta, jak przenieść projekt z **poprzedniej** wersji na **tę** wersję. Zip każdej wersji zawiera instrukcje tylko do swojej wersji. Gdy projekt pominie kilka wersji, agent dostanie instrukcje wszystkich brakujących wersji po kolei, od najniższej.

Pisz konkretnie, co się zmieniło i co agent ma zrobić, na przykład:

```markdown
Verze 1.1 přechází z Flasku na FastAPI.

- Přepiš routy z app.py do main.py ve stylu FastAPI.
- V requirements.txt nahraď flask za fastapi a uvicorn.
- Spouštěj aplikaci příkazem uvicorn main:app --host 0.0.0.0 --port 8000.
- Upravené soubory uživatele zachovej; když si nejsi jistý, zeptej se.
```

Instrukcje nie muszą powtarzać listy dodanych, zmienionych i usuniętych plików. Aplikacja sama poda ją agentowi i użytkownikowi.

<a id="signature"></a>

## Podpis wersji

Każda wersja oprócz pierwszej musi być podpisana Twoim kluczem prywatnym. Przy dodaniu szablonu aplikacja zapamięta `public_key` z wersji, z którą szablon dodała, i każdą kolejną wersję sprawdzi względem niego. Tak pozna, że wersja pochodzi od Ciebie, nawet gdy użytkownik dostanie ją linkiem lub plikiem od kogoś innego.

**Klucz tworzysz raz** poleceniem (macOS, Linux i Windows z OpenSSH):

```
ssh-keygen -t ed25519 -f boxmybot-autor -C autor@example.cz
```

Powstanie klucz prywatny `boxmybot-autor` i klucz publiczny `boxmybot-autor.pub`. Zawartość pliku `.pub` wklej do `public_key` w `boxmybot-template.yaml`. Klucza prywatnego nikomu nie dawaj i nie umieszczaj go w szablonie ani w repozytorium.

**Wersję podpisujesz** załączonym skryptem (poniżej). Umieść pliki wersji w jednym folderze, łącznie z `boxmybot-template.yaml` i ewentualnie `boxmybot-migration.md`, i uruchom:

```
python3 sign_template.py web-v-pythonu boxmybot-autor web-v-pythonu-1.1.zip
```

Skrypt obliczy skrót zawartości, podpisze go programem `ssh-keygen` i zbuduje zip razem z podpisem `boxmybot-signature.sig`. Potrzebuje tylko Pythona 3 i OpenSSH. Podpis obejmuje wszystkie pliki zipa, więc po podpisaniu już nic nie zmieniaj, inaczej podpis przestanie być ważny.

**Wymiana klucza.** Jeśli chcesz wymienić klucz, utwórz nowy, wklej jego `.pub` do `public_key` kolejnej wersji i tę wersję podpisz jeszcze **dotychczasowym** kluczem. Aplikacja przyjmie ją bez ostrzeżenia i od tej pory sprawdza nowym kluczem.

**Co zobaczy użytkownik.** Wersję podpisaną Twoim kluczem aplikacja przyjmie bez ostrzeżenia. Wersji bez podpisu (podpisu brak, nie da się go odczytać lub ktoś po podpisaniu zmienił plik) albo podpisanej innym kluczem nie przyjmie, dopóki użytkownik wyraźnie jej nie przyjmie przyciskiem Mimo to przyjmij po czerwonym ostrzeżeniu „UWAGA: wersja nie ma podpisu autora. Może nie pochodzić od autora szablonu.” lub „UWAGA: wersja jest podpisana innym kluczem niż dotąd. Może nie pochodzić od autora szablonu.” Agent nie może wpłynąć na podpisy ani na przyjęcie.

**Gdy klucz wycieknie**, każdy może wydać wersję, którą aplikacja przyjmie jako prawdziwą. Dlatego chroń klucz. Po wycieku wydaj szablon ponownie z nowym `id` i nowym kluczem i powiedz użytkownikom, żeby dodali nowy szablon.

<a id="sign-script"></a>

### Skrypt do podpisywania

Zapisz go jako `sign_template.py`:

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

## Nowa wersja

**Szablon z pliku.** Na liście szablonów wybierz przy szablonie Wgraj nową wersję i wskaż zip albo przeciągnij zip na listę szablonów. Aplikacja przyjmie nową wersję tylko wtedy, gdy zip ma ten sam `id` i wyższą `version` niż ostatnia przyjęta wersja. W przeciwnym razie odrzuci ją z podaniem powodu („Plik to inny szablon”, „Wersja 1.0 nie jest nowsza niż 1.1”), a szablon pozostanie bez zmian. Kontrole zawartości obowiązują tak samo jak przy dodawaniu.

**Szablon z linku.** Nowej wersji nigdzie nie wgrywasz. Wystarczy opublikować ją na serwerze (patrz niżej), a aplikacja sama ją znajdzie przy następnym sprawdzeniu.

**Co zobaczy użytkownik.** Aplikacja sprawdza nową wersję, gdy projekt z szablonu zostanie udostępniony agentowi, gdy użytkownik w szczegółach projektu wybierze Sprawdź nową wersję oraz gdy zapyta agent. Jeśli najnowsza wersja jest wyższa niż wersja projektu, u góry okna głównego pojawi się prośba. Zawiera projekt, szablon, pochodzenie, wersję projektu, nową wersję, instrukcje wszystkich brakujących wersji i listę zmienionych plików. Użytkownik ją potwierdzi albo odrzuci. Odrzucenie niczego nie zmienia, a prośba pojawi się znowu przy następnym sprawdzeniu.

**Przeniesienie projektu.** Po potwierdzeniu aplikacja zapisze obecny stan projektu, aby można było do niego wrócić, a agent przeniesie projekt stopniowo, wersja po wersji. Przy każdym pliku dowie się, czy użytkownik zmienił go od poprzedniej wersji. Niezmieniony plik zastąpi nową wersją, a zmieniony scali tak, aby zmiany użytkownika nie przepadły; jeśli nie ma pewności, zapyta. Projekt bez gita nie rozpocznie przeniesienia, a aplikacja zaproponuje włączenie gita. Rozpoczęte przeniesienie przetrwa ponowne uruchomienie aplikacji.

Projekty założone wcześniej z szablonu nigdy nie zmienią się bez potwierdzenia użytkownika.

<a id="link"></a>

## Publikacja pod linkiem

Zamiast pliku możesz opublikować szablon na własnym serwerze, na przykład dla uczestników kursu. Użytkownik wkleja do aplikacji link `https://`, a aplikacja sama pobiera z niego nowe wersje. Link może zawierać token, na przykład `https://kurs.example.pl/szablony/web?token=…`. Aplikacja traktuje go jak hasło: nie pokazuje go (w oknie widać tylko serwer linku), nie zapisuje go w dziennikach i nie przekazuje go agentowi ani do Linuksa. Link musi używać HTTPS z ważnym certyfikatem i może przekierowywać tylko znowu na `https://`.

**Lista wersji.** Na żądanie `GET` pod link serwer zwraca JSON (`Content-Type: application/json`, najwyżej 1 MB):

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

- `boxmybot_template_source` to wersja tego interfejsu, na razie zawsze `1`.
- `id` to identyfikator szablonu z `boxmybot-template.yaml`.
- `versions` zawiera wszystkie wersje, które można pobrać. Najnowsza jest ta z najwyższą `version`; kolejność na liście nie ma znaczenia.
- `url` to adres zipa wersji, bezwzględny `https://` albo względny wobec linku. Może zawierać własny token.
- `sha256` to suma kontrolna zipa (na przykład `sha256sum 1.1.zip`, w PowerShellu `Get-FileHash 1.1.zip`).

**Pobranie wersji.** Aplikacja pobiera zip żądaniem `GET` pod jego `url` i sprawdza, czy odpowiada `sha256` i czy jego `boxmybot-template.yaml` ma ten sam `id` i `version` co wpis na liście. Wadliwą wersję odrzuca z podaniem powodu. Na każdą odpowiedź czeka najwyżej 30 sekund.

**Nie usuwaj starszych wersji.** Projekt, który pominął kilka wersji, musi pobrać wszystkie brakujące, ponieważ każda zawiera własne instrukcje.

<a id="invalid-link"></a>

## Nieważny link

Gdy użytkownik ma utracić szablon, na przykład po wypisaniu się z kursu, odpowiadaj na żądanie listy wersji i na żądanie zipa stanem HTTP **401, 403, 404 lub 410**. Aplikacja powie wtedy użytkownikowi: „Szablonu nie można zaktualizować: link już nie obowiązuje, na przykład po wypisaniu się z kursu. Projekt pozostał bez zmian.” i zaproponuje wklejenie nowego linku.

Każdy inny błąd, czyli inny stan HTTP, nieprawidłowy JSON, przekroczenie czasu albo niedostępna sieć, oznacza, że źródło w tej chwili nie odpowiada. Aplikacja spróbuje ponownie przy następnym sprawdzeniu i nie zmieni projektu.

Nieważny link nie zepsuje projektów już przeniesionych ani rozpoczętego przeniesienia z już pobranymi wersjami.

Inne komunikaty przy szablonie z linku:

- **Link należy do innego szablonu**: lista wersji ma inne `id` niż szablon. Aplikacja zachowuje się jak przy nieważnym linku i prosi o link do właściwego szablonu.
- **Szablon nie ma zapisanego linku**: szablon przywrócono z kopii bez kodu odzyskiwania. Aplikacja nie szuka nowych wersji, dopóki link nie zostanie wklejony ponownie.
- **Wersja ze źródła jest wadliwa**: zip nie zgadza się ze swoim `sha256`, ma inne `id` lub `version` albo jest nieprawidłowy. Aplikacja podaje przyczynę, nie zmienia projektu i próbuje ponownie przy następnym sprawdzeniu.

<a id="prompt"></a>

## Zalecane pliki

Aplikacja ich nie wymaga ani nie czyta, ale przydają się w szablonie:

| Plik | Do czego |
|---|---|
| `AGENTS.md` | instrukcje dla agenta: jak pracować z projektem, co uruchomić, na co uważać; agenci sami znajdą i przeczytają go w projekcie |
| `LICENSE` | warunki, na jakich można korzystać z szablonu; aplikacja nie sprawdza ich przestrzegania |

<a id="settings"></a>

## Ustawienia projektu

Szablon nie ustawia dozwolonych adresów, serwerów zdalnych ani sekretów. Jeśli projekt potrzebuje dostępu do internetu, napisz w `AGENTS.md`, aby agent o niego poprosił. Użytkownik zobaczy prośbę w oknie i zdecyduje.

<a id="refused"></a>

## Co aplikacja odrzuci

Aplikacja nie przyjmie szablonu ani jego wersji i powie dlaczego, gdy:

- zip jest uszkodzony lub większy niż 50 MB;
- w katalogu głównym zipa brakuje `boxmybot-template.yaml` albo brakuje w nim prawidłowego `id`, `name`, `version` lub `public_key`;
- zip oprócz plików opisu szablonu nie zawiera nic więcej;
- jakaś ścieżka w zipie prowadzi poza niego (zawiera `..` lub zaczyna się od `/`);
- zip zawiera dowiązanie (symlink);
- jakiś plik ma po rozpakowaniu ponad 100 MB albo wszystkie razem ponad 1 GB;
- w zipie jest folder `.git`;
- kolejna wersja nie ma ważnego podpisu Twojego klucza, a użytkownik nie przyjmie jej po ostrzeżeniu (zob. Podpis wersji);
- wersja z linku nie odpowiada swojej `sha256` albo ma inny `id` lub `version` niż wpis na liście wersji.

Pliki, które mogą same uruchamiać polecenia na komputerze (na przykład ustawienia edytora w folderze `.vscode`), okno wymieni przed dodaniem i przed przeniesieniem na nową wersję. Niepotwierdzone nie zostaną utworzone w projekcie. Pliku zmienionego przez użytkownika aplikacja przy przeniesieniu nie nadpisze. W szczegółach projektu powie, że nie przejęła jego nowej wersji, a przycisk Porównaj pokaże różnicę.

<a id="example"></a>

## Przykład

Mały szablon dla prostej strony w Pythonie, wersja 1.0. Zip zawiera:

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

`LICENSE`: dowolny tekst licencji, na przykład licencja MIT.

Wersja 1.1 tego samego szablonu ma w `boxmybot-template.yaml` tylko inny numer (`version: "1.1"`) i dodatkowo plik `boxmybot-migration.md` z instrukcjami, jak przenieść projekt z wersji 1.0 (przykład wyżej w części Instrukcje przejścia na nową wersję, i jest podpisana skryptem `sign_template.py`.
