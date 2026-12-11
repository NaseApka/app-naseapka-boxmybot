# Snímek a stav stránky

Přibalené Chromium (otevřené sestavení) běží na počítači bez okna. Pro každé volání se spustí nový proces s prázdným dočasným profilem a hned po výsledku skončí včetně profilu (`browser/R5`). Běží nejvýš jeden, další volání čekají.

## Izolace

Obsah stránky je nedůvěryhodný. Chromium má zapnutý vlastní sandbox a veškerou síť včetně `localhost` posílá na dočasnou proxy jádra, která pustí jen servery zvoleného projektu a domény povolené projektu (`network/R14`, `features/network/domains.md`). Ostatní zablokuje a doménu zapíše mezi zamítnuté. Přímá spojení (UDP, QUIC, WebRTC, vlastní překlad jmen), místní soubory, stahování a rozšíření jsou vypnuté. Ovládací kanál DevTools je roura, ne síťový port.

## Nástroje

- Adresu určuje `port` v projektu a `path` (výchozí `/`); jinou stránku otevřít nejde. Server nemusí být zpřístupněný.
- Šířku stránky volí agent parametrem `device` u `take_screenshot` i `get_page_status` (`browser/R4`): `desktop` (výchozí, 1280 × 800) a `mobile` (390 × 844, hustota pixelů 3, dotykové ovládání a identifikace mobilního prohlížeče). `width` a `height` volbu přepíšou, rozsah 320–3840 × 240–2160.
- Čeká se na načtení a 500 ms klidu sítě, nejvýš 30 s; potom se použije aktuální stav a výsledek uvede, že se stránka ještě načítala.
- `take_screenshot`: viditelná část, nebo celá délka (`full_page`, do 16 000 px; delší se ořízne a výsledek to řekne) (`browser/R4`). PNG se uloží do `~/tmp/screenshots/`; odpověď obsahuje jen cestu a rozměry (`browser/R2`).
- `get_page_status`: stav HTTP, titulek, chyby a varování konzole, neošetřené výjimky a odmítnuté Promise se zdrojem a řádkem, neúspěšné požadavky a zablokované domény, jako text (`browser/R3`).
- `read_file` u obrázku z těchto nástrojů vrátí obrázek, aby ho agent mohl vidět (`browser/R2`); platí pro PNG a JPEG do 5 MB.

## Akceptační kritéria

1. Snímek ukazuje obsah vytvořený JavaScriptem (`browser/R1`).
2. Stránka s chybou skriptu ji vrátí v `get_page_status` bez pořízení snímku (`browser/R3`).
3. Po volání, i neúspěšném, neběží proces Chromia a nezůstane profil (`browser/R5`).
4. Stránka s pravidlem CSS pro úzkou obrazovku ho na `mobile` použije, na `desktop` ne; totéž hlásí `get_page_status` (`browser/R4`).
5. Stránka nenačte nepovolenou doménu, server jiného projektu, jiný port počítače ani `file://`; zablokovaná doména je v seznamu zablokovaných spojení (`network/R14`, `success-criteria/R2`).
