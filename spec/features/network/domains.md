# Povolené domény

## Cesta do internetu

Projekt má v Linuxu jen loopback. Na `127.0.0.1:3128` je zpětným tunelem SSH dostupná HTTP proxy jádra; projekt určuje spojení (`runtime.md`). Příkazy mají nastavené obvyklé proměnné proxy s výjimkou `localhost`. Program bez podpory proxy skončí chybou nedostupné sítě; překlad jmen musí selhat hned, ne čekáním (`network/R7`).

Proxy podporuje `CONNECT` a běžné HTTP. Pro každé spojení:

1. Doména musí odpovídat výchozímu seznamu nebo výjimce projektu (`network/R2`, `network/R5`). IP adresa místo jména se odmítne.
2. `CONNECT` propustí jen spojení, které začíná zprávou TLS ClientHello se jménem (SNI) shodným s doménou požadavku. Jiné, i bez SNI, ukončí dřív, než cokoli odešle serveru; jinak by šlo přes sdílenou CDN oslovit nepovolenou doménu. Nešifrované HTTP jde jen běžným požadavkem proxy: doména se kontroluje u každého požadavku, i v trvalém spojení, a hlavička `Host` se nastaví podle jeho adresy.
3. Jméno překládá jádro a připojí se přesně na ověřenou adresu. Adresa tohoto počítače a místní sítě se odmítne, ledaže je doména ve výjimkách přesným jménem, které zadal uživatel (`entities.md` §DomainException, původ výjimky); adresa tohoto počítače se odmítne vždy. Potvrzení žádosti agenta nestačí: uživatel z ní nepozná, že jméno míří do jeho sítě. Odpověď 403 pak říká, že doména vede do místní sítě a uživatel ji musí zapsat sám v detailu projektu; do zamítnutých domén se nezapíše.
4. Přesměrování je nové spojení a kontroluje se znovu. Obsah jádro nečte ani nedešifruje.

Odebrání výjimky ukončí i otevřená spojení. Vzory určuje `entities.md` §DomainException (`network/R3`).

Zablokování: stav 403 a čitelný text „MCP Buddy blocked access to domain X. Use the request_domain tool to ask for it.“ Nedostupný server vrací 502 s jiným textem (`network/R7`). Zablokovaná doména se zapíše k projektu (`network/R10`) a nikdy nevyvolá dotaz ani upozornění (`network/R11`).

Důsledek: do internetu fungují jen HTTPS (i jiné protokoly, které začínají TLS se SNI) a běžné HTTP. Nešifrované WebSockety a ostatní protokoly (např. SSH, přímé spojení s databází) ne, ani na povolenou doménu. Je to známý limit: patří do pravidel pro agenta a do `doc/operations.md`. Místních serverů v projektu se netýká.

## Výchozí seznam (`network/R4`)

`dl-cdn.alpinelinux.org`, `pypi.org`, `files.pythonhosted.org` a `releases.astral.sh` (verze Pythonu pro `uv`). Implementátor při zamčení verze `uv` ověří, že verze Pythonu stahuje z tohoto hostitele bez GitHubu; nesmí tiše přidat GitHub. Seznam je v kódu, uživatel ho vidí, ale nemění.

## Žádost agenta (`network/R12`)

- Už povolená doména: hned `allowed`. Neplatný vzor: chyba.
- `agent_manages_domains` zapnuté: výjimka se přidá hned, `allowed`.
- Jinak vznikne žádost, ikona a upozornění; okno ukáže projekt, doménu (u vzoru s hvězdičkou vysvětlení, co všechno povolí) a tlačítka Povolit a Zamítnout.
- Volání čeká nejvýš 45 s, pak vrátí `pending` s pokynem zavolat znovu. Stejné volání se připojí k téže žádosti; dosud nepředané rozhodnutí se předá. Nová žádost po předaném zamítnutí se uživatele zeptá znovu.
- Žádost čeká do rozhodnutí; restart appky ji zruší. Zavření okna není zamítnutí. Zamítnutá doména je v seznamu zamítnutých.

Přepínač `agent_manages_domains` a výchozí seznam nejde přes MCP změnit (`network/R9`).

## Akceptační kritéria

1. Automatické testy: nepovolená doména, IP adresa, cizí nebo chybějící SNI, `CONNECT` bez TLS, jiná hlavička `Host` než doména požadavku, přesměrování na nepovolenou doménu a doména mířící na `127.0.0.1` selžou (`network/R2`, `success-criteria/R2`).
2. Výjimka projektu A neplatí pro projekt B, ani přes proxy nebo server projektu A (`network/R5`).
3. `curl` na zablokovanou doménu ukáže důvod a `run_command` ji uvede v `blocked_domains` (`network/R7`).
4. Sto zablokovaných přístupů nevyvolá žádný dotaz; jedna žádost agenta právě jeden (`network/R11`).
5. Ruční úprava `projects.yaml` platí bez restartu; chybná nic nepovolí navíc (`network/R6`).
6. Jméno mířící na adresu místní sítě projde, jen když ho zadal uživatel; přidané přes `request_domain`, i po potvrzení, selže s vysvětlením (`network/R2`, `purpose/R1`).
7. Instalace balíčku z PyPI a nové verze Pythonu projde bez dotazu uživateli (`network/R4`).
