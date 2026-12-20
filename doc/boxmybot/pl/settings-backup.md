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
| ustawienia aplikacji i folder na projekty | pliki projektów (mają własną kopię) |
| projekty: nazwa folderu i powiązanie z ich kopią | dostęp do GitHuba (po przywróceniu połączysz go ponownie) |
| dozwolone adresy i zestawy adresów w internecie | połączenia agentów, Claude ani Codexa |
| serwery zdalne, bez haseł | nic z Linuxa projektów |
| dodane szablony projektów i zgody na ich licencje | |
| nazwy sekretów projektów | |
| **tylko z kodem odzyskiwania:** hasła i klucze serwerów zdalnych oraz wartości sekretów projektów, zaszyfrowane | |

Aplikacja sama tworzy repozytorium i nim zarządza, agent nie ma do niego dostępu.
Nie pojawia się wśród repozytoriów do pobrania jako projekt. Po każdej zmianie
kopia jest aktualizowana w ciągu 30 sekund. Jeśli się to nie uda (np. bez
internetu), Ustawienia pokażą to z czasem ostatniego powodzenia, a aplikacja
sama próbuje ponownie.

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
  w którejkolwiek wcześniejszej kopii. Zmień je: starsze kopie zostają w historii
  repozytorium, a stary kod je otworzy.

Kopie z innych komputerów (zob. niżej) pozostaną zaszyfrowane starym kodem,
dopóki nie zostanie z nich wykonana nowa kopia; okno je wymieni. Inny komputer
po zmianie kodu przestanie kopiować hasła i poprosi o nowy kod.

<a id="restore"></a>

## Przywracanie na nowym komputerze

1. Zainstaluj BoxMyBot i połącz GitHub w oknie **Kopia na GitHubie**.
2. Aplikacja zaproponuje **Przywróć z kopii**. Jeśli kopii jest kilka, wybierz,
   z której.
3. Wpisz kod odzyskiwania: przepisz go, wklej albo wybierz **Wczytaj obraz
   z QR** i wskaż zdjęcie wydrukowanej strony. Bez kodu wybierz **Kontynuuj bez
   kodu**.
4. Aplikacja zaproponuje folder na projekty, którego używała kopia
   (**Użyj tego folderu**), albo wybierzesz inny.

Co się stanie:

- Ustawienia aplikacji zostaną przejęte.
- Projekty z kopią na GitHubie zostaną pobrane. Istniejący folder nie zostanie
  nadpisany. Projekty bez kopii zostaną przywrócone tylko wtedy, gdy ich folder
  jest na komputerze; pozostałe okno wymieni.
- Dozwolone adresy i serwery zdalne **nie obowiązują, dopóki ich nie
  potwierdzisz** w szczegółach projektu (wszystkie naraz lub wybrane).
- Z kodem zostaną przywrócone hasła i sekrety. **Bez kodu** (lub ze złym kodem)
  okno wymieni hasła i sekrety do ponownego ręcznego wpisania w szczegółach
  projektu.
- Przywrócone zostaną też szablony projektów i zgody na ich licencje.

Przywrócony komputer zapisuje potem do kopii, z której go przywrócono.

<a id="more"></a>

## Wiele kopii i komputerów

Domyślnie jest jedna kopia **Kopia główna**, do której zapisują wszystkie Twoje
komputery. Obowiązuje zawsze stan komputera, który zapisywał ostatni; starsze
stany zostają w historii repozytorium.

Aby mieć osobną kopię dla każdego komputera, w **Ustawienia → Kopia ustawień**
wybierz **Utwórz kolejną kopię**, wpisz nazwę (najwyżej 60 znaków, inną niż
pozostałe) i wybierz **Utwórz**. Ten komputer będzie wtedy zapisywać do niej.
Na liście **Kopiuj do** możesz przełączyć komputer na inną kopię.

Gdy włączasz kopię na kolejnym komputerze, a kopia już istnieje, aplikacja:

- przy jednej kopii jej użyje, przy kilku zapyta, której;
- ostrzeże, że do kopii zapisywał już inny komputer i kopie będą się
  nadpisywać; włączy ją dopiero po potwierdzeniu;
- do kopii haseł wymaga **dotychczasowego** kodu odzyskiwania, nowego nie tworzy.

<a id="turn-off"></a>

## Wyłączenie i usunięcie repozytorium

W **Ustawienia → Kopia ustawień** wybierz **Wyłącz kopię**. Aplikacja przestanie
tworzyć kopie i zapomni klucz do haseł. Repozytorium na GitHubie zostanie wraz
z historią, w której hasła są nadal zaszyfrowane.

Repozytorium usuniesz na GitHubie: otwórz repozytorium `boxmybot-settings`
(ewentualnie z numerem), **Settings**, na dole **Danger zone → Delete this
repository**.

Odłączenie GitHuba wstrzymuje kopię.
