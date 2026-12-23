# BoxMyBot

Wersja aplikacji: 0.1.1

BoxMyBot dopuszcza agenta sztucznej inteligencji, na przykład Claude lub ChatGPT/Codex,
tylko do jednego folderu na Twoim komputerze. Polecenia agenta działają osobno w małym Linuxie.

Dokumentacja opisuje, co aplikacja w tej wersji naprawdę robi. To, co jest w planach,
ale jeszcze nie działa, jest oznaczone **Jeszcze nie działa**.

> **Stan tej wersji:** aplikacja jest w fazie rozwoju. Nie została w pełni
> sprawdzona na prawdziwym komputerze z Windows ani na czystym Macu.

<a id="contents"></a>

## Gdzie co znaleźć

- [Przegląd funkcji](features.md)
- [Co aplikacja potrafi, a czego nie](capabilities.md)
- [Instalacja i odinstalowanie](installation.md)
- [Osobne konto komputera](separate-account.md)
- [Połączenie z Claude i Codexem](connecting-agents.md)
- [Szablony projektów](project-templates.md)
- [Kopia ustawień i haseł](settings-backup.md)
- [Interfejs MCP: wszystkie narzędzia i typowe zadania](mcp-interface.md)
- [Ograniczenia i znane problemy](limitations.md)

<a id="problem"></a>

## Jaki problem rozwiązuje aplikacja

Agent, na przykład Claude lub Codex, jest przydatny głównie wtedy, gdy może
pracować z Twoimi plikami i uruchamiać programy. Na zwykłym komputerze z Windows
lub Makiem oznacza to jednak dopuszczenie go do całego komputera: do dokumentów,
zdjęć, haseł w plikach i do ustawień systemu. Wystarczy jedno źle zrozumiane
polecenie, a szkoda może powstać daleko od tego, nad czym trwała praca.

BoxMyBot daje agentowi tylko to, czego potrzebuje do pracy: **jeden folder**
wybrany przez Ciebie i **oddzielny mały Linux**, w którym uruchamia polecenia.
Reszty komputera przez aplikację nie widzi.

<a id="who-it-is-for"></a>

## Dla kogo

Dla każdego, kto chce pracować z agentem na własnych plikach i nie chce
otwierać mu całego komputera. Nie trzeba być programistą ani znać Linuxa,
polecenia uruchamia w nim agent. Aplikacja nie jest związana z jednym szkoleniem
ani jednym rodzajem pracy.

<a id="comparison"></a>

## Czym różni się praca

| | Agent bezpośrednio na komputerze | Agent z BoxMyBot |
|---|---|---|
| Pliki | zależnie od ustawień nawet cały komputer | tylko podfoldery wybranego folderu |
| Polecenia | działają bezpośrednio w Windows lub na Macu | działają w oddzielnym Linuxie |
| Narzędzia jak Python | instalowane na komputerze | są już w Linuxie |
| Internet dla poleceń | bez ograniczeń | tylko dozwolone adresy |
| Szybkość | pełna | polecenia są wyraźnie wolniejsze |

BoxMyBot pilnuje tylko tego, co agent robi przez niego. Co agentowi wolno poza
tym, ustawia się bezpośrednio w agencie.

<a id="glossary"></a>

## Słowniczek

- **Agent** — program ze sztuczną inteligencją, który sam wykonuje kroki: Claude,
  ChatGPT/Codex i podobne.
- **MCP** — ustalony sposób, w jaki agent korzysta z innych programów. BoxMyBot
  jest takim programem i oferuje agentowi swoje narzędzia.
- **Narzędzie** — jedna rzecz, o którą agent może poprosić aplikację, na przykład
  odczytanie pliku.
- **Folder na projekty** — folder wybierany przy pierwszym uruchomieniu.
- **Projekt** — każdy folder bezpośrednio w folderze na projekty.
- **Linux** — mały system działający wewnątrz aplikacji. Agent uruchamia w nim polecenia.
- **Katalog domowy projektu** — miejsce w Linuxie na rzeczy pomocnicze projektu.
  Twoich plików w nim nie ma.
- **Polecenie w tle** — polecenie, które działa dalej, nawet gdy agent robi coś
  innego, na przykład serwer WWW.
- **Git** — program zapisujący wersje plików, aby można było do nich wrócić.
