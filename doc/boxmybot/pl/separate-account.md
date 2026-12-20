# Osobne konto komputera

BoxMyBot dopuszcza agenta tylko do folderu z projektami, a jego polecenia uruchamia
w oddzielnym Linuxie. Aby jak najlepiej oddzielić swoje dane od agenta, można
używać BoxMyBot na **osobnym koncie komputera**. Agent nie zobaczy wtedy nic
z Twojego zwykłego konta, nawet gdyby w aplikacji był błąd.

Na zwykłym koncie praca jest wygodniejsza, na osobnym bezpieczniejsza. Wybór proponuje
ekran powitalny przy pierwszym uruchomieniu: przycisk **Chcę osobne konto** pokazuje
tekst do skopiowania do Claude lub innego asystenta AI. Asystent przeprowadzi Cię
przez utworzenie konta i instalację w nim BoxMyBot. Na koniec usuń BoxMyBot
z pierwotnego konta przyciskiem **Usuń BoxMyBot z tego konta**.

<a id="rules"></a>

## Zasady dla osobnego konta

- **Konto bez uprawnień administratora.** Utwórz zwykłe (standardowe) konto, nie
  administratora. BoxMyBot nie potrzebuje uprawnień administratora.
- **Nie loguj się na nim do swoich kont.** Nie podłączaj OneDrive, iCloud,
  Dysku Google ani innych magazynów w chmurze i nie loguj się w przeglądarce
  do swojej poczty, banku ani mediów społecznościowych. Do tego, czego na koncie
  nie ma, agent się nie dostanie.
- **Nie wpisuj hasła administratora bez wyraźnego powodu.** Jeśli na osobnym
  koncie pojawi się prośba o hasło administratora i nie wiadomo dokładnie dlaczego,
  anuluj ją. Ani instalacja, ani zwykła praca z BoxMyBot go nie wymagają.
- **Na koncie powinno być tylko to, nad czym pracuje agent.** Pliki projektu
  skopiuj na nie; oryginały zostaw na swoim zwykłym koncie.

<a id="setup-again"></a>

## Co trzeba ponownie ustawić na nowym koncie

Każde konto ma własne ustawienia. Na osobnym koncie trzeba więc ponownie:

- zainstalować i połączyć aplikację agenta, czyli Claude lub
  ChatGPT/Codex, i się w niej zalogować ([Połączenie z Claude i
  Codexem](connecting-agents.md));
- połączyć GitHub, jeśli projekty mają mieć kopię zapasową.

<a id="windows"></a>

## Windows

**Utworzenie konta:** Ustawienia → Konta → Inni użytkownicy → Dodaj konto. Można
utworzyć konto bez konta Microsoft (opcja „Nie mam informacji logowania tej osoby”,
a potem „Dodaj użytkownika bez konta Microsoft”). Typ konta zostaw **Użytkownik
standardowy**.

**Przełączanie między kontami:** menu Start → ikona konta → nazwa drugiego konta.
Programy na pierwotnym koncie działają przy tym dalej. Powrót odbywa się tak samo.

<a id="macos"></a>

## Mac

**Utworzenie konta:** Ustawienia systemowe → Użytkownicy i grupy → Dodaj użytkownika.
Typ konta zostaw **Standardowy**. Na nowym koncie nie loguj się do iCloud.

**Przełączanie między kontami:** w Ustawieniach systemowych → Centrum sterowania włącz
**Szybkie przełączanie użytkowników**; potem konto wybiera się z paska menu.

<a id="linux"></a>

## Linux (Ubuntu)

**Utworzenie konta:** Ustawienia → System → Użytkownicy → Dodaj użytkownika. Typ
konta zostaw **Standardowy**, nie Administrator.

**Przełączanie między kontami:** menu w prawym górnym rogu → przycisk zasilania → Przełącz
użytkownika.

<a id="what-it-does-not-protect"></a>

## Czego oddzielenie nie chroni

Osobne konto oddziela pliki i ustawienia poszczególnych kont. Nie chroni:

- **folderów współdzielonych** dostępnych dla wszystkich kont, na przykład Publiczne lub Udostępnione;
- **dysków zewnętrznych i pendrive'ów**, zwykle dostępnych z każdego konta;
- **usług działających na komputerze**, np. współdzielonej drukarki, bazy danych lub innego
  programu nasłuchującego w sieci lokalnej;
- **plików skopiowanych na konto samodzielnie.**
