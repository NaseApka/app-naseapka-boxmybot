# Ograniczenia i znane problemy

Funkcje, których w tej wersji jeszcze nie ma, wymienia
[przegląd tego, co jeszcze nie działa](capabilities.md#not-working-yet). Tutaj jest
to, z czym trzeba się liczyć w przypadku tego, co działa.

<a id="security"></a>

## Bezpieczeństwo

- **Kto zdobędzie klucz prywatny autora szablonu, może wydać wersję, którą
  aplikacja przyjmie jako prawdziwą.** Autor chroni klucz, a po wycieku wydaje szablon
  ponownie z nowym identyfikatorem.
- **Aplikacja nie rozróżnia programów na Twoim koncie.** Do projektów dostanie się
  przez nią każdy program uruchomiony na komputerze na Twoim koncie. Programom,
  którym nie ufasz, nie pozwalaj na to — po prostu ich nie uruchamiaj.
- **Dozwolone projekty oddziela od siebie w Linuxie tylko konto użytkownika Linuxa.**
  Gdyby polecenie wykorzystało błąd Linuxa i zdobyło uprawnienia administratora,
  widziałoby wszystkie dozwolone projekty i katalogi domowe wszystkich projektów
  w Linuxie, także niedozwolonych. Projektów, na które agent nie ma zezwolenia, Linux
  nie dostaje. Do niczego innego na komputerze by się nie dostało.
- **Aplikacja nie chroni plików projektu przed zmianą.** Tego, co agent nadpisze lub usunie,
  nie da się cofnąć w BoxMyBot, jeśli nie ma tego w historii gita. Umieszczaj w projekcie
  kopie, nie jedyne oryginały, i zapisuj pracę w wersjach.

<a id="computer-and-installation"></a>

## Komputer i instalacja

- **Windows 10 tylko z rozszerzonymi aktualizacjami zabezpieczeń (ESU)
  i najpóźniej do 12.10.2027.** Bez nich Windows 10 nie dostaje poprawek
  zabezpieczeń.
- **Pakiety dla Windows, Maca ani Linuxa nie są podpisane cyfrowo.** System
  nie pokaże zweryfikowanego wydawcy i może przy instalacji ostrzegać lub aplikację
  zablokować, w Windows 11 głównie funkcja Smart App Control. Postępowanie opisuje [instalacja](installation.md#install-windows).
- **Instalator nie rozpozna dwurdzeniowego procesora z czterema wątkami.** Taki komputer
  nie spełnia wymagań, ale ostrzeżenie się nie pojawi. Sprawdź liczbę rdzeni samodzielnie.
- **Maki z procesorem Intel i systemy starsze niż macOS 15 nie są obsługiwane.**
  System odrzuci na nich aplikację własnym komunikatem.
- **Na Macu aplikacja nie widzi zakazu uruchamiania po zalogowaniu w Ustawieniach systemowych.**
  Przełącznik w Ustawieniach aplikacji pokazuje wtedy włączenie, choć aplikacja po
  zalogowaniu się nie uruchomi.
- **Na Macu aplikacja nie rozpozna, że nowa wersja po aktualizacji uległa awarii.** Przywraca
  poprzednią wersję tylko wtedy, gdy wymiana lub uruchomienie zawiedzie od razu. Jeśli
  nowa wersja ulegnie awarii dopiero po uruchomieniu, zainstaluj aplikację ponownie
  poleceniem z instrukcji.
- Jeśli uruchamianie aplikacji zostanie wyłączone w Menedżerze zadań, okno aplikacji tego nie pokaże.
- Folder na projekty nie może być na dysku sieciowym.
- Wygląd „Jak w systemie” jest przejmowany przy uruchomieniu aplikacji.
  Jeśli zmienisz jasny lub ciemny tryb systemu w trakcie działania, okno zmieni
  się dopiero po ponownym uruchomieniu aplikacji.

<a id="speed"></a>

## Szybkość

- **Polecenia są wolniejsze niż bezpośrednio na komputerze**, bo działają
  w maszynie wirtualnej.
- **Bez szybkiej wirtualizacji Linux działa w wolnym trybie programowym**,
  kilka razy wolniej. W Windows przyspiesza go funkcja Windows Hypervisor
  Platform (przycisk **Przyspiesz**, działa po ponownym uruchomieniu Windows);
  jeśli wirtualizacja jest wyłączona w ustawieniach BIOS/UEFI, trzeba ją tam
  włączyć. Na Ubuntu bez KVM Linux zostaje w trybie wolnym.
  W Windows 10 szybka wirtualizacja w izolacji aplikacji nie działa, Linux działa tam zawsze w trybie wolnym.
- **W Windows odczyt dużych plików z projektu jest wolniejszy**: z Linuksa około 9 razy wolniej niż bezpośrednio w Windows (około 45 MB/s), zapis około 1,5 raza wolniej. Konwersji wideo to nie spowalnia, decyduje procesor; operacje bez konwersji na dużych plikach (kopiowanie, cięcie) już tak. `git status` w projekcie z tysiącami plików trwa w Windows kilka sekund.
- **Zapis wielu małych plików do projektu jest wolny**, dziesiątki milisekund na
  plik. Agent ma polecenie trzymać pobrane pakiety i pliki pomocnicze w katalogu
  domowym projektu, gdzie to nie dotyczy.
- **Pierwsze uruchomienie Linuxa po instalacji może trwać dłużej**, gdy nowe pliki
  sprawdza antywirus.
- Linux wyłącza się po 30 minutach bez pracy, a kolejne polecenie chwilę czeka na jego
  start. Polecenia w tle zapobiegają wyłączeniu.
- **W Linuksie działa naraz najwyżej jedna przeglądarka** (zrzut, okno albo
  przeglądarka agenta). Inny projekt czeka na nią najwyżej 30 s, a potem
  dostaje odpowiedź, żeby spróbował za chwilę.

<a id="agent-work"></a>

## Praca agenta

- **Polecenia mają internet tylko do dozwolonych adresów.** Bez pytania tylko pakiety dla
  Pythona (PyPI) i dla Debiana. Na GitHub i npm trzeba zezwolić. Połączenie z
  niedozwolonym adresem aplikacja od razu kończy, a agent dowiaduje się o tym wraz z przyczyną.
- **Na adresy zezwalasz w szczegółach projektu** (klikając projekt w oknie), potwierdzając
  prośbę agenta lub wpisując je do pliku `projects.yaml`. Protokół, port i zablokowane połączenia są w szczegółach projektu po rozwinięciu **Szczegóły**.
- **Strona z Linuxa jest widoczna tylko na tym komputerze.** Agent udostępnia ją pod adresem
  `http://localhost:<číslo>/`; z telefonu ani innego komputera w sieci się nie otworzy.
  Udostępnienie kończy się z wyłączeniem Linuxa lub serwera, agent udostępnia ją wtedy
  ponownie pod tym samym adresem.
- **W folderze projektu nie można tworzyć odnośników do plików** (dowiązań symbolicznych). Agent
  użyje kopii. Istniejący odnośnik prowadzący poza projekt aplikacja odrzuci.
- **Nie można mieć dwóch plików różniących się tylko wielkością liter**, na przykład
  `Obrazek.png` i `obrazek.png`.
- **Polecenie `git init` w projekcie się nie powiedzie**, podobnie jak pobranie do niego
  cudzego repozytorium. Gita tworzy narzędzie aplikacji.
- **Autorem zapisanych wersji jest `BoxMyBot user`,** dopóki agent nie poda nazwy
  i e-maila przy poleceniu. Na stałe w projekcie ustawić się ich nie da.
- **Programy śledzące zmiany plików mogą nie zauważyć nowego, usuniętego lub
  przemianowanego pliku**, gdy zmiana powstała w Windows. Agent powinien je wtedy
  uruchomić ponownie. Zmienioną treść pliku zauważą w ciągu sekundy.
- **Po wyłączeniu Linuxa polecenia w tle i ich wyjście są zapominane.**
- **Programy doinstalowane przez agenta znikają po aktualizacji aplikacji
  z nowym Linuxem.** Ponowne uruchomienie Linuxa przetrwają; po aktualizacji
  agent poprosi o nie ponownie. Katalogi domowe projektów zostają.
- **Dodatek Przeglądarka pobiera się z internetu** i zajmuje około 750 MB.
  Bez internetu nie da się go zainstalować.
- Najdłuższe czekanie na jedno polecenie to 200 sekund. Dłuższa praca należy do tła.
- Folder o zmienionej nazwie lub przeniesiony aplikacja w ciągu minuty rozpozna jako brakujący
  i zaproponuje połączenie z nowym folderem. Po odmowie folder o zmienionej nazwie
  staje się nowym projektem z pustym katalogiem domowym.
- Pliki w `~/tmp` znikają z wyłączeniem Linuxa, łącznie z pełnymi wynikami poleceń.

