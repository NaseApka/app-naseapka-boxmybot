# Instalacja i odinstalowanie

Aplikację instaluje się jednym poleceniem. Najpierw sprawdza ono, czy komputer
spełnia wymagania, a dopiero potem pobiera aplikację. Uprawnienia administratora
nie są potrzebne. Polecenia działają dopiero po pierwszym wydaniu aplikacji.

<a id="install"></a>

## Instalacja według systemu

- [Windows](#install-windows)
- [Mac](#install-macos)
- [Linux](#install-linux)

Gdy instalacja się nie powiedzie: [co zrobić](#install-failed).

<a id="install-failed"></a>

## Gdy instalacja się nie powiedzie

Komunikat na końcu poda krok i kod, na przykład „krok download-package, kod
download-failed”. Dotychczasowa wersja aplikacji, jeśli ją masz, zostanie.
Sprawdź połączenie z internetem i spróbuj ponownie. Jeśli to nie pomoże,
przepisz krok i kod, dopisz swój system i wyślij je na podpora@naseapka.cz.

<a id="install-windows"></a>

## Windows

<a id="windows-requirements"></a>

### Czego potrzebuje komputer z Windows

| Wymaganie | Jak to sprawdzić |
|---|---|
| Windows 11 lub Windows 10 w kompilacji 17763 lub nowszej | naciśnij klawisze Windows + R, wpisz `winver` i potwierdź |
| procesor Intel lub AMD, nie ARM | Ustawienia → System → Informacje, wiersz **Typ systemu**: ma tam być „x64” |
| co najmniej 4 rdzenie procesora | Menedżer zadań → Wydajność → Procesor, wiersz **Rdzenie** |
| co najmniej 8 GB pamięci | Ustawienia → System → Informacje, wiersz **Zainstalowana pamięć RAM** |

Uprawnienia administratora nie są potrzebne.

<a id="windows-steps"></a>

### Kroki w Windows

1. Otwórz PowerShell: naciśnij klawisz Windows, wpisz `powershell`
   i potwierdź.
2. Wklej to polecenie i potwierdź je:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

3. Jeśli komputer nie spełnia któregoś wymagania, polecenie je wymieni i zapyta,
   czy kontynuować. Na słabszym komputerze aplikacja może nie działać poprawnie.
4. Windows może pokazać niebieskie okno **System Windows ochronił ten komputer**,
   bo program nie jest podpisany cyfrowo. Kliknij **Więcej informacji**,
   a potem **Uruchom mimo to**.
5. Po instalacji aplikacja otworzy się sama. Następnym razem znajdziesz ją
   w menu Start jako **BoxMyBot**.

Taką samą instalację wykona też plik `boxmybot-0.3.2-x86_64-windows-setup.exe`
z wydania aplikacji.

<a id="first-start"></a>

### Pierwsze uruchomienie

1. Ekran powitalny Cię przywita. Przyciskiem **Pokaż licencję** przeczytasz
   licencję, przyciskiem **Kontynuuj** ją akceptujesz.
2. Wybierz folder na projekty:

   - Aplikacja zaproponuje folder `BoxMyBot` w Twoim folderze użytkownika.
     Zostaw go albo przyciskiem **Wybierz inny folder** wybierz inny.
   - Sprawdź listę podfolderów. Agent uzyska dostęp do wszystkich, łącznie
     z prawem zmieniania i usuwania plików. Nie wybieraj więc folderu
     z prywatnymi dokumentami.
   - Potwierdź przyciskiem **Użyj tego folderu**.

Folder nie może być na dysku sieciowym i nie można użyć całego folderu
użytkownika, bo aplikacja ma w nim własne ustawienia.

Zamknięcie okna nie kończy aplikacji. Działa dalej jako ikona obok zegara
(czasem ukryta pod strzałką), a zakończysz ją opcją **Zakończ** w menu ikony. Po
zalogowaniu do Windows uruchamia się sama, wyłączyć to można w **Ustawieniach**.

<a id="antivirus"></a>

### Gdy instalację lub uruchomienie blokuje antywirus

Nie wyłączaj antywirusa. Zezwól w nim tylko na BoxMyBot. Jak to zrobić, podpowie
agent, któremu wyślesz ten tekst z uzupełnioną nazwą swojego antywirusa:

> Mam zainstalowany program BoxMyBot od firmy NašeApka w folderze
> `%LOCALAPPDATA%\Programs\boxmybot`. Mój antywirus (wpisz nazwę)
> go blokuje. Napisz mi krok po kroku, jak zezwolić w nim tylko na ten program.
> Nie chcę wyłączać antywirusa.

<a id="windows-update"></a>

### Nowa wersja w Windows

Aplikacja powiadomi o nowej wersji w oknie. Instalację uruchomisz tam albo
ponownie poleceniem instalacyjnym. Nie odinstalowuj wcześniej starej wersji.
Polecenia, które agent właśnie uruchamiał, zostaną przerwane. Ustawienia,
projekty i katalogi domowe projektów w Linuxie zostaną. Jeśli nowa wersja
przynosi nowego Linuxa, programy doinstalowane przez agenta znikną i agent
poprosi o nie ponownie; zainstalowane dodatki aplikacja przy pierwszym
uruchomieniu Linuxa zainstaluje ponownie sama.

<a id="windows-uninstall"></a>

### Odinstalowanie w Windows

1. Otwórz Ustawienia Windows → Aplikacje → Zainstalowane aplikacje (w
   Windows 10 **Aplikacje i funkcje**), znajdź BoxMyBot i wybierz
   **Odinstaluj**.
2. Deinstalator zaproponuje opcję **Usuń też moje dane i ustawienia** i pokaże,
   ile miejsca zajmują. Bez zaznaczenia zostaną na następną instalację.
3. Połączenie w agencie usuń samodzielnie, zobacz
   [usuwanie połączenia](connecting-agents.md#disconnect). Instrukcję pokaże też
   ostatnia strona deinstalatora.

| Co | Bez zaznaczenia | Z zaznaczeniem |
|---|---|---|
| program i uruchamianie po zalogowaniu | usuwane | usuwane |
| zapisane hasła i dzienniki aktywności | usuwane | usuwane |
| ustawienia, Linux i katalogi domowe projektów | zostają | usuwane |
| folder z Twoimi projektami | zostaje | zostaje |
| połączenie ustawione w agencie | zostaje | zostaje |

<a id="logs"></a>

### Dzienniki aktywności

Aplikacja prowadzi na komputerze dzienniki tego, co robiła i co się nie
powiodło. Sama ich nigdzie nie wysyła, a stare usuwa. Zawierają czasy, nazwy
uruchomionych programów, adresy serwerów zdalnych i domeny. Nie ma w nich haseł,
treści plików ani wyników poleceń.

Gdy potrzebujesz pomocy, otwórz w aplikacji **Ustawienia → Dzienniki**.
Przyciskiem **Przejrzyj zawartość** zobaczysz, co jest w dziennikach, a przyciskiem
**Zapisz do pliku** zapiszesz je dla pomocy technicznej lub swojej AI.
Odinstalowanie zawsze usuwa dzienniki.

<a id="install-linux"></a>

## Linux

Aplikacja jest sprawdzana i testowana tylko na **Ubuntu 26.04 LTS** z procesorem
x86-64. Na innych dystrybucjach i wersjach Linuxa może działać, ale nie
gwarantujemy tego. Jeśli chcesz używać jej w innym systemie lub pomóc w jej
sprawdzeniu, daj nam znać na podpora@naseapka.cz.

<a id="linux-requirements"></a>

### Czego potrzebuje komputer z Linuxem

| Wymaganie | Jak to sprawdzić |
|---|---|
| Ubuntu 26.04 LTS (gdzie indziej tylko z ostrzeżeniem, zob. wyżej) | w terminalu polecenie `cat /etc/os-release` |
| procesor x86-64 | polecenie `uname -m`, ma wypisać `x86_64` |
| co najmniej 4 procesory logiczne | polecenie `nproc` |
| co najmniej 8 GB pamięci | polecenie `free -h`, wiersz **Mem**, kolumna **total** |

Uprawnienia administratora nie są potrzebne.

<a id="linux-steps"></a>

### Kroki w Linuxie

1. Otwórz terminal (klawisze Ctrl + Alt + T).
2. Wklej to polecenie i potwierdź je:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

3. W systemie innym niż Ubuntu 26.04 LTS polecenie tylko ostrzeże, że aplikacja
   nie jest tam sprawdzona, i kontynuuje instalację.
4. Aplikacja zainstaluje się w `~/.local/lib/boxmybot/`, pojawi się na liście
   aplikacji jako **BoxMyBot** i uruchomi się.
   [Pierwsze uruchomienie](#first-start) wygląda tak samo jak w Windows.

<a id="linux-update-and-uninstall"></a>

### Nowa wersja i odinstalowanie w Linuxie

Nową wersję zainstalujesz tym samym poleceniem. Odinstalować można przyciskiem
**Odinstaluj BoxMyBot** w Ustawieniach aplikacji. Usuwa on program, zapisane
hasła, dzienniki aktywności, pozycję na liście aplikacji i uruchamianie po
zalogowaniu. Na końcu okienko potwierdzi, że gotowe, i poda, co zostało; jeśli
czegoś nie uda się usunąć, wypisze co.

<a id="install-macos"></a>

## Mac

Wersja na Maca jest wydawana od pierwszej wersji z pakietem `.dmg`. Instalacja
poleceniem na czystym Macu nie została jeszcze wypróbowana.

<a id="macos-requirements"></a>

### Czego potrzebuje Mac

Procesor Apple (M1 lub nowszy), macOS 15 lub nowszy, 8 GB pamięci i 4 rdzenie
procesora. Procesor, pamięć i wersję systemu pokaże menu Apple w lewym górnym
rogu → **Ten Mac**. Na Macu z procesorem Intel lub ze starszym macOS system nie
uruchomi aplikacji i pokaże własny komunikat.

<a id="macos-steps"></a>

### Kroki na Macu

1. Otworzyć Terminal (Launchpad → Inne → Terminal) i wkleić to polecenie:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

2. Polecenie sprawdzi procesor, wersję macOS, pamięć i dostępność wirtualizacji,
   zainstaluje aplikację w `~/Applications` bez hasła administratora i ją uruchomi.
3. Aplikacja działa jako ikona na pasku menu. Kliknięcie ikony otwiera menu,
   okno otwiera pozycja **Otwórz**. Przy pierwszym uruchomieniu aplikacja poprosi
   o zgodę na powiadomienia.
4. Aplikacji uruchomionej bezpośrednio z pobranego `.dmg` lub spoza folderu
   Aplikacje macOS nie uruchomi; aplikacja pokaże komunikat z prośbą
   o instalację poleceniem.
5. Nową wersję aplikacja zainstaluje sama przyciskiem w Ustawieniach albo
   wystarczy ponownie uruchomić polecenie instalacyjne. Dane i połączenia zostaną.
6. Odinstalować przyciskiem **Odinstaluj BoxMyBot** w ustawieniach aplikacji.
   Samo przeniesienie do kosza zostawiłoby na komputerze dane i zapisane dane
   logowania.
