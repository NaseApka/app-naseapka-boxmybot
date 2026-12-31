![BoxMyBot](../media/banner.png)

[🇬🇧 English](../../README.md) · [🇨🇿 Čeština](../cs/README.md) · [🇩🇪 Deutsch](../de/README.md) · [🇫🇷 Français](../fr/README.md) · [🇪🇸 Español](../es/README.md) · 🇵🇱 **Polski** · [🇮🇹 Italiano](../it/README.md) · [🇵🇹 Português](../pt/README.md)

Instalacja: [Windows](#install-windows) · [Mac](#install-macos) · [Linux](#install-linux) | [Strona](https://boxmybot.com/pl/)

**Jedno środowisko dla ludzi, którzy chcą pracować z AI, ale nie są programistami
ani administratorami. Chatboty uruchamiają w nim potencjalnie niebezpieczne operacje
oddzielnie od Twojego komputera i danych i docierają tylko tam, gdzie je wpuścisz.**

✅ Działa z OpenAI (ChatGPT/Codex) i Anthropic (Claude), w wersjach desktopowych<br>
✅ Działa na Windowsie, Macu i Linuksie<br>
✅ Działa też na zwykłym koncie użytkownika, bez uprawnień administratora<br>
✅ Stara się stosować sprawdzone praktyki tworzenia oprogramowania:<br>
&emsp;&ensp;• oddzielne środowisko dla każdego projektu<br>
&emsp;&ensp;• wersje w gicie<br>
&emsp;&ensp;• kopie zapasowe na GitHubie<br>
&emsp;&ensp;• hasła w systemowym pęku kluczy<br>
✅ Ma udokumentowane właściwości i ograniczenia<br>
✅ Nie zmienia z czasem swoich zasad, a jeśli je zmieni, wyraźnie o tym poinformuje<br>
✅ Ma otwarty kod źródłowy, więc możesz sam sprawdzić, jak działa

**Do czego się nadaje?**

BoxMyBot powstał, gdy chciałem szkolić z tworzenia stron internetowych i potrzebowałem
do tego 15 różnych wersji instrukcji dla różnych systemów operacyjnych i dostawców AI. Teraz
wystarczy zainstalować desktopowego chatbota i uruchomić BoxMyBot. Od tej chwili
całe szkolenie przebiega u wszystkich tak samo i nie muszę chodzić od komputera do komputera i wyjaśniać, dlaczego jednemu
coś działa, a drugiemu nie.

Uczestnikom szkolenia środowisko będzie działać także po jego zakończeniu. A gdy stary komputer
się zepsuje albo trzeba się przenieść na nowy, projekty i ustawienia
dość łatwo odtworzą na nim z kopii zapasowej na GitHubie.

**Do czego się nie nadaje?**

❌ Nie nadaje się dla zaawansowanych użytkowników, dla nich są lepsze opcje sandboxingu<br>
❌ Nie nadaje się do sandboxa o większej wydajności, do tego lepsza jest inna forma wirtualizacji<br>
❌ Nie pilnuje, co chatbot robi poza BoxMyBot<br>
❌ Nie chroni przed bardzo wyrafinowanymi atakami<br>
❌ Nie chroni plików w projekcie, chatbot może je nadpisać i usunąć<br>
❌ Nie chroni przed skutkami własnych decyzji

**Co jest w planach?**

🔜 Praca z wideo (montaż, napisy)<br>
🔜 Praca ze zdjęciami i grafiką<br>
🔜 Praca z dokumentami Office (teksty, arkusze, prezentacje)<br>
🔜 Połączenie ze skrzynką e-mail<br>
🔜 Połączenie z narzędziami marketingowymi (e-mail marketing, media społecznościowe, ruch na stronie)<br>
🔜 Cykliczne zadania uruchamiane automatycznie<br>
🔜 Obsługa kolejnych chatbotów (np. Google Gemini)<br>
🔜 Praca zdalna: chatbot w przeglądarce połączony z BoxMyBot na Twoim komputerze

---

- [Opis](#description)
- [Architektura](#architecture)
    - [Windows](#architecture-windows)
    - [Mac](#architecture-macos)
    - [Linux](#architecture-linux)
- [Instalacja](#install)
    - [Windows](#install-windows)
    - [Mac](#install-macos)
    - [Linux](#install-linux)
    - [Weryfikacja pochodzenia pakietu](#verify-package)
    - [Gdy antywirus blokuje aplikację](#antivirus)
    - [Odinstalowanie](#uninstall)
- [Rozwój](#development)
    - [Build](#build)
    - [Uruchamianie i kontrole](#run-and-check)
- [Licencja](#license)

<a id="description"></a>

## Opis

BoxMyBot pozwala bezpiecznie używać AI do programowania, przetwarzania danych i podobnej
pracy. Chatbot, który dalej nazywamy agentem, dostaje tylko foldery, które wybierzesz,
i tylko te adresy w internecie, na które mu pozwolisz. O kolejne musi poprosić. Polecenia
uruchamia w izolowanym środowisku.

<a id="your-part"></a>

### Czego oczekujemy od Ciebie

Aby BoxMyBot Ci pomógł, a Twoje dane były bezpieczne, potrzebuje od Ciebie tego:

- **Wkładaj do projektu kopie, a nie jedyne oryginały, i na bieżąco zapisuj
  wersje (git).** Aplikacja pomoże Ci w zapisywaniu wersji. Zapisaną wersję zawsze
  można przywrócić. To, co powstało od ostatniej zapisanej wersji, możesz stracić, jeśli
  agent to nadpisze lub usunie. Dotyczy to jednak tylko folderu, który
  mu udostępniłeś; reszty komputera to nie dotyka.
- **Zastanów się, gdzie wpuszczasz agenta.** Aplikacja udostępnia mu tylko to, co
  wybierzesz, więc wybieraj z namysłem. Jeśli nie jesteś pewien, poproś
  o radę.
- **Pamiętaj, że BoxMyBot pilnuje tylko tego, co agent robi przez niego.** To, co wolno mu
  poza tym, ustawia się bezpośrednio w agencie.

<a id="responsibility"></a>

### Kto za co odpowiada

Gdy używasz BoxMyBot zgodnie z instrukcją, aplikacja jest zaprojektowana tak, aby agent sam
nie przekroczył granic, których pilnuje. Za skutki własnych decyzji odpowiadasz
Ty: na przykład gdy pozwolisz agentowi na kolejne adresy w internecie, pozwolisz mu
pracować poza aplikacją, dodasz mu inne rozszerzenia, będziesz pracować z cudzym kodem albo
uruchomisz lub otworzysz to, co agent stworzył.

BoxMyBot to otwarty projekt, który udostępniamy bezpłatnie. Robimy, co możemy,
aby działał niezawodnie i bezpiecznie, ale udostępniamy go bez gwarancji. Szczegóły
są w [licencji](#license).

<a id="architecture"></a>

## Architektura

<a id="security-layers"></a>

### Bezpieczeństwo jest jak ogr… khm, cebula

<img src="../media/security-layers.png" alt="Ogr z napisem „Layers!”" width="224">

Sprawdzona praktyka to budowanie obrony przed atakami warstwami: gdy jedna zawiedzie,
atak może zatrzymać następna. BoxMyBot trzyma się więc tych zasad:

- **Oddzielać rzeczy od siebie.** Polecenia agenta nie działają bezpośrednio na Twoim komputerze, tylko
  z boku, w maszynie wirtualnej z Linuksem. Każdy projekt ma tam własnego
  użytkownika.
- **Co nie jest dozwolone, jest zabronione.** Agent dostanie się tylko do projektów, na które mu
  pozwolisz, a polecenia tylko pod dozwolone adresy w internecie. Bez pytania mają
  tylko pakiety dla Pythona i Debiana.
- **Dawać tylko niezbędne uprawnienia.** Aplikacja nie potrzebuje uprawnień administratora. Dostęp
  do projektu możesz agentowi w każdej chwili odebrać, a po 7 dniach bez użycia wygaśnie sam.
- **Trzymać hasła z boku.** Są w systemowym pęku kluczy, na Macu w pliku
  zaszyfrowanym kluczem z Pęku kluczy. Na dysku nigdy nie leżą w czytelnej postaci.
- **Wiedzieć, co się stało.** Aplikacja zapisuje, co agent robił i co mu zablokowała.
  Zapisy zostają na Twoim komputerze i nie zawierają haseł ani zawartości plików.

<a id="architecture-windows"></a>

### Windows

![Warstwy izolacji w Windows: komputer, a w nim moje konto z aplikacją desktopową ChatGPT / Claude i moimi danymi. ChatGPT / Claude łączy się z BoxMyBot przez MCP. Wewnątrz BoxMyBot w izolacji Windows (AppContainer) działa maszyna wirtualna (QEMU) z Linuksem (Debian). Linux oferuje Pythona, powłokę, Git, ImageMagick, curl, jq i standardowe narzędzia Linuksa; użytkownik projektu ma w nim folder projektu i uruchamia polecenia, które pracują z folderem projektu. Folder projektu prowadzi przez zaporę BoxMyBot do danych projektu w moich danych, a polecenia przez zaporę do internetu. Linux oferuje na żądanie dodatek przeglądarki (Chromium). Obok maszyny wirtualnej BoxMyBot oferuje Git (GitHub) i kopiowanie na serwery (SFTP, FTPS).](../media/isolation-layers-windows.pl.svg)

<a id="architecture-macos"></a>

### Mac

![Warstwy izolacji na Macu: komputer, a w nim moje konto z aplikacją desktopową ChatGPT / Claude i moimi danymi. ChatGPT / Claude łączy się z BoxMyBot przez MCP. Wewnątrz BoxMyBot działa maszyna wirtualna (Virtualization.framework) z Linuksem (Debian). Linux oferuje Pythona, powłokę, Git, ImageMagick, curl, jq i standardowe narzędzia Linuksa; użytkownik projektu ma w nim folder projektu i uruchamia polecenia, które pracują z folderem projektu. Folder projektu prowadzi przez zaporę BoxMyBot do danych projektu w moich danych, a polecenia przez zaporę do internetu. Linux oferuje na żądanie dodatek przeglądarki (Chromium). Obok maszyny wirtualnej BoxMyBot oferuje Git (GitHub) i kopiowanie na serwery (SFTP, FTPS).](../media/isolation-layers-macos.pl.svg)

<a id="architecture-linux"></a>

### Linux

![Warstwy izolacji w Linuksie: komputer, a w nim moje konto z aplikacją desktopową ChatGPT / Claude i moimi danymi. ChatGPT / Claude łączy się z BoxMyBot przez MCP. Wewnątrz BoxMyBot w izolacji Linuksa (Landlock, seccomp) działa maszyna wirtualna (QEMU, KVM) z Linuksem (Debian). Linux oferuje Pythona, powłokę, Git, ImageMagick, curl, jq i standardowe narzędzia Linuksa; użytkownik projektu ma w nim folder projektu i uruchamia polecenia, które pracują z folderem projektu. Folder projektu prowadzi przez zaporę BoxMyBot do danych projektu w moich danych, a polecenia przez zaporę do internetu. Linux oferuje na żądanie dodatek przeglądarki (Chromium). Obok maszyny wirtualnej BoxMyBot oferuje Git (GitHub) i kopiowanie na serwery (SFTP, FTPS).](../media/isolation-layers-linux.pl.svg)

<a id="install"></a>

## Instalacja

Nie musisz sam sprawdzać, czy Twój komputer spełnia wymagania. Polecenie
instalacyjne sprawdzi to jeszcze przed pobraniem aplikacji. Jeśli czegoś nie spełnia,
wypisze co i zapyta, czy kontynuować. W nieobsługiwanym systemie lub na nieobsługiwanym procesorze
kontynuować nie można.

Gdy instalacja się nie powiedzie, pokaże krok i kod błędu, na przykład „krok download-package,
kod download-failed”. Przepisz je i wyślij nam na podpora@naseapka.cz.

<a id="install-windows"></a>

### Instalacja w Windows

Otwórz PowerShell i uruchom:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

Wymagania: Windows 10 (kompilacja 17763 i nowsza) lub 11 na x86-64,
Windows 11 na ARM; 8 GB pamięci i 4 procesory logiczne.

Instalacja nie wymaga uprawnień administratora, a aplikację znajdziesz w menu Start.

Instalator ani program nie są podpisane cyfrowo, dlatego Windows może pokazać niebieskie okno „System Windows ochronił Twój komputer”. W takim razie kliknij **Więcej informacji**, a potem **Uruchom mimo to**. Jeśli aplikację zablokuje funkcja Smart App Control, nie da się w niej zrobić wyjątku dla jednego programu. Nie wyłączaj jej i napisz do nas na podpora@naseapka.cz.

**Windows 10** jest obsługiwany tylko z włączonymi rozszerzonymi aktualizacjami
zabezpieczeń (ESU) i najdłużej do 12. 10. 2027. Jak włączyć ESU, opisuje
[Microsoft](https://learn.microsoft.com/windows/whats-new/extended-security-updates).

<a id="install-macos"></a>

### Instalacja na Macu

Otwórz Terminal i uruchom:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Wymagania: Mac z procesorem Apple, macOS 15 i nowszy; 8 GB pamięci
i 4 procesory logiczne. Aplikacja instaluje się w `~/Applications` bez hasła
administratora.

Jeśli macOS zablokuje aplikację, otwórz **Ustawienia systemowe → Prywatność i ochrona**, znajdź na dole komunikat o tej aplikacji i kliknij **Otwórz mimo to**. Mac może poprosić o hasło administratora. Jeśli to nie pomoże, napisz do nas na podpora@naseapka.cz.

<a id="install-linux"></a>

### Instalacja w Linuksie

Otwórz terminal i uruchom:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

Wymagania: Linux na x86-64; 8 GB pamięci i 4 procesory logiczne. Sprawdzamy go
na Ubuntu 26.04 LTS. Na innych dystrybucjach i wersjach może działać również, ale
tego nie gwarantujemy. Jeśli chcesz go używać w innym systemie
albo chcesz nam pomóc w sprawdzeniu, daj nam znać. Aplikacja instaluje się w `~/.local/lib/boxmybot/` bez
uprawnień administratora i pojawia się na liście aplikacji.

<a id="verify-package"></a>

### Weryfikacja pochodzenia pakietu

GitHub do każdego pakietu publikuje potwierdzenie, że powstał z publicznego kodu
źródłowego aplikacji. Pobrany pakiet zweryfikujesz narzędziem [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify <plik> --repo NaseApka/app-naseapka-boxmybot
```

<a id="antivirus"></a>

### Gdy antywirus blokuje aplikację

Nie wyłączaj antywirusa. Zezwól w nim tylko na folder BoxMyBot, i to dopiero po sprawdzeniu, że
plik naprawdę pochodzi od nas. Instrukcję podpowie Ci AI, któremu wyślesz ten tekst. Dane
w nawiasach uzupełnij:

> Zainstalowałem program BoxMyBot firmy NašeApka, wersja (uzupełnij), do
> folderu (uzupełnij). Mój antywirus (uzupełnij nazwę) blokuje plik (uzupełnij).
> Odciski SHA-256 wszystkich plików są w opisie wydania na
> https://github.com/NaseApka/app-naseapka-boxmybot/releases. Napisz mi krok
> po kroku, jak najpierw sprawdzić, że plik na moim dysku ma taki sam odcisk jak w
> wydaniu mojej wersji. Dopiero gdy się zgadza, doradź mi, jak w antywirusie zezwolić tylko
> na folder BoxMyBot i jak zgłosić producentowi antywirusa fałszywy alarm. Antywirusa
> nie chcę wyłączać.

Folder to w Windows `%LOCALAPPDATA%\Programs\boxmybot`, na Macu
`~/Applications/boxmybot.app`, a w Linuksie `~/.local/lib/boxmybot/`.

<a id="uninstall"></a>

### Odinstalowanie

- **Windows:** Ustawienia → Aplikacje → Zainstalowane aplikacje (w Windows 10
  **Aplikacje i funkcje**), znajdź BoxMyBot i wybierz **Odinstaluj**.
- **Mac i Linux:** w Ustawieniach aplikacji kliknij **Odinstaluj BoxMyBot**. Na
  Macu nie wystarczy przenieść aplikacji do kosza, na komputerze zostałyby dane i dane
  logowania.

Zapisane dane logowania i sekrety zawsze zostaną usunięte. Ustawienia i dane aplikacji
zostaną usunięte tylko wtedy, gdy zaznaczysz to przy odinstalowaniu. Foldery z Twoimi projektami
zawsze zostają.

Połączenie z agentem usuń samodzielnie:

- **Anthropic (Claude):** w ustawieniach aplikacji otwórz rozszerzenia i usuń BoxMyBot.
- **OpenAI (ChatGPT/Codex):** w pliku `config.toml` (w Windows
  `%USERPROFILE%\.codex\`, na Macu i w Linuksie `~/.codex/`) usuń część `mcp_servers`, która należy do BoxMyBot.

<a id="development"></a>

## Rozwój

Cała aplikacja jest napisana przy pomocy AI. Ludzie określają, co ma umieć, i sprawdzają wynik.

<a id="build"></a>

### Build

```sh
make dev          # dist/boxmybot-<wersja>-x86_64-linux/, szybki build
make windows-dev  # dist/boxmybot-<wersja>-x86_64-windows/, szybki build

# Do wydania, na GitHubie w release.yml (nie lokalnie):
make linux     # dist/boxmybot-<wersja>-x86_64-linux.tar.xz
make windows   # dist/boxmybot-<wersja>-x86_64-windows.zip
               # oraz instalator …-windows-setup.exe
```

Gotowe binarki leżą w `dist/` w katalogu głównym repozytorium (ignorowane przez gita). Wersja to
`version` z `Cargo.toml`.

<a id="run-and-check"></a>

### Uruchamianie i kontrole

```sh
cargo run
make check                    # teksty, format, clippy, testy
python3 scripts/check_docs.py
python3 scripts/check_reqvis.py
```

<a id="license"></a>

## Licencja

Aplikacja jest wolnym oprogramowaniem na licencji GNU GPL w wersji 3 lub późniejszej (GPL-3.0-or-later), pełny tekst jest w `LICENSE`.
