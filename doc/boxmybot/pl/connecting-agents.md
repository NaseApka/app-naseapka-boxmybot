# Połączenie z Claude i Codexem

Instrukcja jest bezpośrednio w aplikacji: w oknie głównym naciśnij **Połącz agenta**.
Przy pierwszym uruchomieniu otwiera się sama, zaraz po wyborze folderu na projekty.

BoxMyBot pilnuje tylko tego, co agent robi przez niego. Co agentowi wolno poza tym,
ustawia się bezpośrednio w agencie.

<a id="project-access"></a>

## Zezwolenie na projekt

Agent na początku czatu poprosi o projekt, z którym chcesz pracować, ewentualnie
o utworzenie nowego. W oknie BoxMyBot pojawi się prośba z jego uzasadnieniem,
a Ty zezwolisz lub odmówisz. Zezwolenia są w oknie w sekcji
**Dozwolone projekty** i można je w każdej chwili usunąć.

Agent może też pytać o zgodę na same narzędzia BoxMyBot; zezwól na nie.

<a id="claude"></a>

## Claude

Dotyczy aplikacji Claude Desktop, czatu i karty Code. Instrukcja nie obejmuje
Claude Code w terminalu.

1. Naciśnij **Połącz agenta**, wybierz Claude i przejdź dalej.
2. Naciśnij **Zapisz rozszerzenie**. Aplikacja zapisze w Pobranych
   `boxmybot.mcpb` i go pokaże. Nie otwieraj pliku, zainstaluj go w Claude:
   w lewym dolnym rogu kliknij swoją nazwę, potem **Settings**, **Desktop app**,
   **Extensions**, **Advanced settings**, **Install extension**, wybierz plik,
   kliknij **Preview**, **Install** i ponownie potwierdź **Install**.
3. Całkowicie zamknij Claude i uruchom ponownie.

Rozszerzenie przygotowane w jednym systemie nie działa w innym.

<a id="codex"></a>

## ChatGPT/Codex

1. Naciśnij **Połącz agenta**, wybierz ChatGPT/Codex i przejdź dalej.
2. Naciśnij **Kopiuj**, a potem **Otwórz plik**. Wklej skopiowany blok na
   koniec pliku i zapisz; jeśli plik nie istnieje, Notatnik zaproponuje jego
   utworzenie, wybierz **Tak**. Blok zawiera tylko połączenie z BoxMyBot,
   pozostałe opcje zostaną. Aplikacja sama do pliku nie zapisuje.
3. Całkowicie zamknij Codex i uruchom ponownie.

Plik ustawień to `%USERPROFILE%\.codex\config.toml`, na Macu i Linuxie
`~/.codex/config.toml`.

Aplikacja plik tylko czyta. Jeśli połączenie jest w nim już poprawne, okno powie
**Już ustawione**. Jeśli się różni, okno pokaże tylko tabelę
`[mcp_servers.boxmybot]` z zaznaczonymi różnicami i poprawiony blok do jej
zastąpienia. Jeśli plik jest niepoprawny, okno pokaże wiersz z błędem.

<a id="tool-approval"></a>

## Zezwalanie na narzędzia

Agent może pytać, czy może użyć narzędzia BoxMyBot. To w porządku,
zezwól na narzędzia BoxMyBot.

<a id="project-instructions"></a>

## Tekst do instrukcji projektu (opcjonalnie)

W szczegółach projektu w oknie BoxMyBot jest krótki tekst „W tym projekcie pracuj przez
BoxMyBot, projekt …” z przyciskiem **Kopiuj**. Po wklejeniu go do instrukcji
projektu w Claude lub ChatGPT podpowie agentowi w nowym czacie, aby sam poprosił
o projekt i pracował przez aplikację. Tekst tylko podpowiada, niczego nie wymusza
i nie zastępuje zezwolenia na projekt. Aplikacja działa także bez niego.

<a id="check-connection"></a>

## Sprawdzenie połączenia

Okno z instrukcją samo pokaże **Połączono**, gdy agent się odezwie. Można to też
sprawdzić tak:

1. BoxMyBot musi działać, jego ikona jest obok zegara.
2. Poproś agenta: „Wypisz moje projekty w BoxMyBot.”
3. Odpowie listą Twoich projektów. W oknie aplikacji w sekcji **Agenci** pojawi się
   jego nazwa i czas ostatniego połączenia.

Pierwsze polecenie trwa dłużej, bo aplikacja dopiero uruchamia Linuxa, zwykle 10 do 25
sekund. Za pierwszym razem po instalacji może to trwać ponad pół minuty, bo nowe
pliki sprawdza antywirus; agent dostaje wtedy wiadomość, że Linux dopiero się
uruchamia, i powtarza polecenie. To nie jest błąd.

<a id="troubleshooting"></a>

## Gdy agent się nie łączy

| Co widać | Co zrobić |
|---|---|
| Agent zgłasza „BoxMyBot nie działa” | uruchom BoxMyBot z menu Start i spróbuj ponownie |
| Agent w ogóle nie wie o BoxMyBot | całkowicie zamknij agenta, także z ikony obok zegara, i uruchom ponownie; potem sprawdź połączenie w jego ustawieniach |
| „Połączenie z BoxMyBot zostało przerwane” | ostatni krok mógł się wykonać; niech agent najpierw sprawdzi wynik |
| „Łącznik … nie działa z tą wersją aplikacji …” | przygotuj połączenie ponownie dla nowej wersji aplikacji |
| „Nowa wersja aplikacji nie kontynuuje poprzedniej sesji” | uruchom agenta ponownie |
| Agent nie widzi żadnego projektu | w oknie aplikacji sprawdź folder na projekty; projekt to jego bezpośredni podfolder |

<a id="disconnect"></a>

## Usunięcie połączenia

- **Claude:** w ustawieniach aplikacji otwórz rozszerzenia i usuń BoxMyBot.
- **Codex:** w pliku `config.toml` usuń sekcję `mcp_servers`, która należy do
  BoxMyBot.
