# Kopia ustawień i haseł

Kopia ustawień zapisuje ustawienia aplikacji, listę projektów i ich zezwolenia w
**prywatnym repozytorium na Twoim GitHubie**. Hasła i sekrety są w nim
zapisywane tylko zaszyfrowane kodem odzyskiwania. Na nowym komputerze
przywrócisz potem aplikację ze wszystkim, co w niej ustawiono.

To coś innego niż kopia projektów: pliki każdego projektu są kopiowane do
jego własnego repozytorium (okno **Kopia na GitHubie**).

<a id="what"></a>

## Co jest kopiowane, a co nie

| Kopiowane | Niekopiowane |
|---|---|
| ustawienia aplikacji (wygląd, język, pamięć dla Linuksa, sprawdzanie nowych wersji) | pliki projektów (mają własną kopię) |
| projekty: nazwa folderu i powiązanie z ich kopią | dostęp do GitHuba (po przywróceniu połączysz go ponownie) |
| dozwolone adresy i zestawy adresów w internecie | połączenia agentów, Claude ani Codexa |
| serwery zdalne, bez haseł | nic z Linuxa projektów |
| dodane szablony projektów (ostatnia wersja), przy projektach ich szablon i wdrożona wersja | |
| nazwy sekretów projektów | |
| dla każdego komputera: jego nazwa, folder na projekty i które projekty są na nim | |
| **tylko z kodem odzyskiwania:** hasła i klucze serwerów zdalnych, wartości sekretów projektów, linki szablonów i profile przeglądarki, zaszyfrowane | |

Aplikacja sama zakłada repozytorium i nim zarządza; agent nie ma do niego dostępu. Nie
pojawia się wśród repozytoriów do pobrania jako projekt. Po każdej zmianie kopia jest
aktualizowana w ciągu 30 sekund. Ustawienia pokazują „Zapisano w kopii” z czasem, „Czeka na
wysłanie” albo błąd. Gdy wysłanie się nie uda (np. bez internetu), aplikacja sama próbuje
ponownie po 1, 5, a potem co 30 minut oraz przy każdej kolejnej zmianie.

<a id="turn-on"></a>

## Włączenie

1. Połącz GitHub w oknie **Kopia na GitHubie**.
2. Aplikacja raz zaproponuje kopię ustawień. Zaznacz **Zgadzam się na kopię
   ustawień** i wybierz **Włącz kopię**. Propozycję możesz odłożyć przyciskiem
   **Nie teraz** i włączyć kopię później w **Ustawienia → Kopia ustawień**.

W ten sposób kopiowane jest wszystko oprócz haseł i sekretów. Do nich potrzebny
jest kod odzyskiwania.

<a id="code"></a>

## Kod odzyskiwania

> **Uwaga:** kto zdobędzie kod odzyskiwania **i** dostęp do Twojego GitHuba,
> odczyta hasła z kopii. Dlatego włącz weryfikację dwuetapową na GitHubie
> i w swojej poczcie e-mail.

1. W **Ustawienia → Kopia haseł** wybierz **Utwórz kod odzyskiwania**. Kod ma
   25 znaków w pięciu grupach, np. `7K3QD-…`.
2. Zachowaj go na jeden lub oba sposoby:
   - **Drukuj stronę**: aplikacja zapisze w Pobranych stronę z kodem
     i kodem QR i otworzy ją w przeglądarce do wydruku;
   - **Otwórz w poczcie**: przygotuje e-mail z kodem do wysłania samemu sobie
     (albo **Kopiuj treść wiadomości**, **Zapisz stronę z kodem jako plik**).
     Aplikacja sama niczego nie wysyła.
3. Wpisz kod z powrotem w oknie (przepisz go z papieru lub wklej z e-maila)
   i wybierz **Potwierdź**. Dopiero wtedy hasła zaczną być kopiowane.

Kod powstaje tylko na Twoim komputerze. NašeApka go nie zna i nie może go
wysłać ponownie. Przechowuj go poza komputerem, którego kopię tworzysz, na
przykład wydrukowany w domu. Aplikacja nie ma żadnego hasła głównego; kod jest
jedynym kluczem do haseł z kopii.

Przy przepisywaniu kodu wielkość liter, spacje ani łączniki nie mają znaczenia.
Literówkę w jednym znaku lub zamianę dwóch sąsiednich aplikacja rozpozna i poda,
w której grupie jest.

<a id="lost-or-leaked"></a>

## Utracony lub ujawniony kod

W **Ustawienia → Kopia haseł**:

- **Zastąp utracony kod**: powstanie nowy kod, który zachowasz i potwierdzisz
  tak samo jak pierwszy. Kolejne kopie są szyfrowane już tylko nowym kodem.
- **Kod wyciekł**: dodatkowo okno wymieni wszystkie hasła i sekrety, które były
  w którejkolwiek wcześniejszej kopii, oraz wszystkie profile przeglądarki, które
  kiedykolwiek w niej były. Zmień hasła i wyloguj się w profilach z usług: starsze
  kopie zostają w historii repozytorium, a stary kod je otworzy.

Aplikacja od razu zaszyfruje hasła i profile w kopii nowym kodem. Twoje pozostałe
komputery przestaną wtedy kopiować hasła i profile i w Ustawieniach poproszą o nowy
kod; pozostałe ustawienia nadal synchronizują.

<a id="restore"></a>

## Przywracanie na nowym komputerze

1. Zainstaluj BoxMyBot, wybierz folder na projekty i połącz GitHub w oknie **Kopia
   na GitHubie**.
2. Aplikacja zaproponuje **Przywróć z kopii** z listą projektów z kopii. Zaznacz,
   które pobrać na ten komputer; na początku zaznaczone są wszystkie.
3. Wpisz kod odzyskiwania: przepisz go, wklej albo wybierz **Wczytaj obraz
   z QR** i wskaż zdjęcie wydrukowanej strony. Bez kodu wybierz **Kontynuuj bez
   kodu**.

Co się stanie:

- Wspólne ustawienia aplikacji i szablony projektów zostaną przejęte. Folder na
  projekty zostaje ten, który wybrałeś; ustawienia innych komputerów nie są
  przejmowane.
- Zaznaczone projekty z kopią na GitHubie zostaną pobrane. Istniejący folder nie
  zostanie nadpisany. Projekty bez kopii zostaną podłączone tylko do folderu o tej
  samej nazwie, który już jest na komputerze; pozostałe okno wymieni.
- Niezaznaczone projekty zostają w kopii. Pobierzesz je później przyciskiem
  **Pobierz projekt z kopii** na liście projektów.
- Dozwolone adresy i serwery zdalne przywróconych projektów **nie obowiązują,
  dopóki ich nie potwierdzisz** w szczegółach projektu (wszystkie naraz lub wybrane).
- Z kodem zostaną przywrócone hasła, sekrety i profile przeglądarki (niepodłączone
  do żadnego projektu; usługi mogą poprosić o ponowne zalogowanie). **Bez kodu** (lub
  ze złym kodem) okno wymieni hasła i sekrety do ponownego ręcznego wpisania
  w szczegółach projektu, a profile nie zostaną przywrócone.

Przywrócony komputer dołączy potem do kopii jako kolejny komputer (zob. niżej).

<a id="more"></a>

## Więcej komputerów

Kopia ma trzy części:

- **ustawienia komputera**: nazwa komputera, jego folder na projekty, które projekty
  są na nim pobrane i do których projektów są podłączone profile przeglądarki.
  Zapisuje je tylko ten komputer; pozostałe pokazują z nich tylko nazwę i czas;
- **wspólne ustawienia aplikacji**: ustawienia aplikacji, szablony i profile
  przeglądarki;
- **wspólne ustawienia projektów**: dozwolone adresy i zestawy, serwery zdalne,
  nazwy i wartości sekretów, powiązanie z kopią projektu oraz szablon projektu z wdrożoną wersją. Projekt pobrany na innym komputerze dostaje więc propozycje kolejnych wersji szablonu. Rozpoczęte przeniesienie na nową wersję należy tylko do komputera, na którym się zaczęło.

Wspólne ustawienia są takie same na wszystkich twoich komputerach. Aplikacja czyta
je przy uruchomieniu, potem co minutę i przed każdym zapisem i scala je pozycja po
pozycji: jeśli na jednym komputerze dodasz adres, a na drugim szablon, zostanie
jedno i drugie. Gdy ta sama pozycja zmieni się na dwóch komputerach, obowiązuje
nowsza zmiana, a drugi komputer pokaże powiadomienie, na przykład: „Pozycja Wygląd
została zmieniona na komputerze Notebook. Twoja wartość (ciemny) została
zastąpiona.” Przy hasłach i sekretach wartość nie jest pokazywana. Usunięta pozycja
nie wróci ze starszym stanem innego komputera.

Szablon z linku bez kodu odzyskiwania zostanie przywrócony tylko ze swoim zipem; okno poprosi wtedy o ponowne wklejenie linku.

Dozwolone adresy i serwery, które przyjdą z innego komputera, obowiązują od razu.
Synchronizacja nigdy nie pobiera ani nie usuwa projektów i nie zmienia folderu na
projekty. Projekt, którego nie ma na tym komputerze, zostaje w kopii do pobrania.

Gdy włączasz kopię na kolejnym komputerze, a kopia już istnieje, aplikacja jej użyje
i scali z nią ustawienia komputera; przy pozycjach, które już są w kopii, obowiązuje
kopia. Do kopii haseł aplikacja chce **istniejący** kod odzyskiwania, nowego nie
tworzy. W **Ustawienia → Kopia ustawień** widzisz wszystkie komputery, które
zapisują do kopii, i kiedy ostatnio.

<a id="turn-off"></a>

## Wyłączenie i usunięcie repozytorium

W **Ustawienia → Kopia ustawień** wybierz **Wyłącz kopię**. Aplikacja przestanie
tworzyć kopie i zapomni klucz do haseł. Repozytorium na GitHubie zostanie wraz
z historią, w której hasła są nadal zaszyfrowane.

Repozytorium usuniesz na GitHubie: otwórz repozytorium `boxmybot-settings`
(ewentualnie z numerem), **Settings**, na dole **Danger zone → Delete this
repository**.

Odłączenie GitHuba wstrzymuje kopię.
