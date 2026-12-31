# Povolené adresy

Linux smí ven jen na povolené adresy: trojice doména, protokol a port (`network/R2`). Všechno ostatní, včetně UDP, je zablokované.

## Cesta do internetu

Linux nemá síťovou kartu. Má loopback a rozhraní `dummy` `gate0` s výchozí cestou, aby spojení na libovolnou adresu nekončilo chybou „síť nedostupná“ dřív, než ho zachytí brána.

**Brána v Linuxu (`netgate`).** Malý program appky v obrazu Linuxu, jeden na projekt, běží pod uživatelem projektu a jádro ho spouští spojením projektu (`runtime.md` §Spojení s Linuxem). Pravidla `nftables`, která při založení uživatele projektu nastaví jádro jako root v síťovém prostoru projektu, přesměrují pro každý proces v tomto prostoru (uživatele projektu i prohlížeč `bmb-browser`, `features/browser/page.md`), kromě samotné brány:

- každé odchozí spojení TCP mimo `127.0.0.0/8` na port brány (`redirect`), brána zjistí původní cíl (`SO_ORIGINAL_DST`);
- dotazy DNS (UDP i TCP port 53) na DNS bránu; ostatní UDP zahodí.

`/etc/resolv.conf` ukazuje na bránu. Dotaz na jméno brána předá jádru; jméno, které neexistuje, vrátí `NXDOMAIN`, jinak odpoví syntetickou adresou z `100.64.0.0/10`, jedinečnou pro jméno, a zapamatuje si dvojici. Spojení na syntetickou adresu brána předá jádru jako `jméno:port`, spojení na jinou adresu (FTPS pasivní data, adresa zadaná číslem) jako `adresa:port`. Předává ho zpětným tunelem spojení projektu, takže **projekt určuje spojení, ne údaj z Linuxu** (`runtime.md`). Brána nic nekontroluje: všechna pravidla platí v jádru a agent, který bránu vymění, nezíská nic navíc.

Programy proto nepotřebují proxy ani jiné nastavení (`network/R17`): `ssh`, `sftp`, `lftp`, `git`, `curl` a `pip` fungují na povolené adresy samy. Proměnné proxy se v prostředí příkazů nenastavují.

**Kontrola v jádru.** Pro každé spojení:

1. Najde se povolení projektu (výchozí seznam, výjimka, sada; `network/R4`, `network/R5`, `network/R18`) s touto doménou a portem. Holá adresa bez jména projde jen jako pasivní data FTPS (níže).
2. Jádro přečte začátek spojení od programu a rozpozná protokol (§Rozpoznání protokolu). Jiný než povolený protokol odmítne, i na povoleném portu (`network/R16`).
3. Jméno přeloží jádro a připojí se přesně na ověřenou adresu. Adresa tohoto počítače se odmítne vždy. Adresa místní sítě (soukromé rozsahy, link-local, CGNAT, ULA) se odmítne, ledaže je povolení zadané uživatelem přesným jménem (`entities.md` §DomainException, původ); potvrzení žádosti agenta ani sada nestačí, protože uživatel z dotazu nepozná, že jméno míří do jeho sítě (`network/R16`).
4. Obsah jádro nečte ani nedešifruje, kromě začátku spojení podle §Rozpoznání protokolu. Spojení jádro samo časem neukončuje, ani dlouho otevřené (WebSocket, `network/R15`).

Zablokované spojení skončí hned (RST); u nešifrovaného HTTP jádro nejdřív vrátí 403 s textem „BoxMyBot blocked access to X (port P, protocol Q): <důvod>. Use the request_domain tool to ask for it.“ Nedostupný server: u HTTP 502 s jiným textem, jinak odmítnuté spojení; neexistující jméno `NXDOMAIN` (`network/R7`).

Odebrání povolení ukončí i jeho otevřená spojení.

## Protokoly (`network/R15`)

| Protokol | `protocol` | Obvyklý port | Vzor s `*.` |
|---|---|---|---|
| HTTPS (i WebSocket přes TLS) | `https` | 443 | ano |
| HTTP (i WebSocket) | `http` | 80 | ano |
| SSH/SFTP | `ssh` | 22 | ne |
| FTPS | `ftps` | 21 | ne |
| jiné TCP | `tcp` | zadá uživatel | ne |

Port předvyplní okno i dotaz podle protokolu, uživatel ho smí změnit, u `tcp` ho zadá (1–65535). Vzor s hvězdičkou jen u `https` a `http` (`network/R3`).

## Rozpoznání protokolu (`network/R16`)

Jádro čeká na první data od programu nejvýš 10 s, u `tcp` nejvýš 2 s (níže).

- **`https`:** spojení začíná TLS ClientHello se jménem (SNI) shodným s doménou spojení. Bez SNI nebo s cizím se odmítne dřív, než cokoli odejde serveru; jinak by šlo přes sdílenou CDN oslovit nepovolenou doménu.
- **`http`:** požadavek HTTP/1.x; hlavička `Host` se nastaví podle domény spojení. Jádro kontroluje každý požadavek v trvalém spojení; po úspěšném `Upgrade` (WebSocket) už jen přeposílá.
- **`ssh`:** spojení začíná řádkem `SSH-2.0-`.
- **`ftps`:** jádro se připojí, přepošle pozdrav serveru a první příkaz programu musí být `AUTH TLS` (nebo `AUTH SSL`); cokoli jiného, hlavně `USER`, spojení ukončí. Implicitní FTPS (začíná TLS ClientHello) se přijme také. Šifrovaný řídicí kanál jádro nečte, proto pasivní data řeší pravidlem: dokud je řídicí spojení otevřené, projdou spojení na tutéž IP adresu, na kterou vede, port 1024–65535, jen když začínají TLS ClientHello.
- **`tcp`:** program, který první 2 s mlčí, se připojí (protokoly, kde mluví server). Jádro dál čte první data programu a spojení ukončí, pozná-li v nich TLS ClientHello, požadavek HTTP, `SSH-` nebo příkaz FTP (`USER`, `AUTH`).

Kontrolu pokrývají automatické testy v jádru: každý z uvedených pokusů o jiný protokol selže.

## Výchozí seznam (`network/R4`)

`https` na 443 k `deb.debian.org` a `security.debian.org` (balíčky Debianu a jejich bezpečnostní opravy pro `install_package` a doplňky), `pypi.org`, `files.pythonhosted.org` a `releases.astral.sh` (verze Pythonu pro `uv`). Implementátor při zamčení verze `uv` ověří, že verze Pythonu stahuje z tohoto hostitele bez GitHubu; nesmí tiše přidat GitHub. Seznam je v kódu, uživatel ho vidí, ale nemění.

## Sady (`network/R18`)

Sada je pojmenovaný seznam povolení `https` s portem 443, definovaný v kódu s id, číslem verze a příznakem „kdokoli sem nahrává obsah“. Projekt má u sady uloženou přijatou verzi (`entities.md` §AllowedSet) a platí obsah této verze; kód drží obsah všech vydaných verzí sady.

| `id` | Název | Obsah | Kdokoli nahrává |
|---|---|---|---|
| `github` | GitHub | `github.com`, `api.github.com`, `codeload.github.com`, `objects.githubusercontent.com`, `raw.githubusercontent.com`, `release-assets.githubusercontent.com`, `ghcr.io`, `pkg-containers.githubusercontent.com` | ano |
| `npm` | npm | `registry.npmjs.org`, `registry.yarnpkg.com` | ano |

Implementátor obsah ověří proti skutečnému přesměrování stahování (`git clone`, archiv, vydání, `npm install`); odchylku řeší úpravou této tabulky. Přidání sady ukáže všechny adresy a u příznaku upozornění z `ui.md` §Upozornění na riziko. Nová verze sady v nové verzi appky: projekt dál používá přijatou verzi a detail projektu nabídne změnu s rozdílem adres ke schválení. Adresa povolená samostatně zůstane povolená, i když ji nová verze sady přidá nebo odebere (`network/R18`).

## Žádost agenta (`network/R12`)

`request_domain(project, domain, protocol, port?, reason)`; `port` bez zadání podle protokolu, `reason` povinný, nejvýš 500 znaků.

- Už povolená trojice: hned `allowed`. Neplatný vzor nebo kombinace (hvězdička mimo `https`/`http`, port mimo rozsah, `tcp` bez portu): chyba.
- Jinak vznikne žádost, ikona a upozornění. Okno ukáže projekt, doménu, protokol, port, důvod agenta (jako jeho text, ne text appky), u vzoru s hvězdičkou co všechno povolí a upozornění k protokolu (`network/R15`, `ui.md` §Upozornění na riziko), tlačítka Povolit a Zamítnout. Patří-li trojice do sady, přibude volba Povolit celou sadu.
- Povolit může jen uživatel v okně; žádné nastavení, nástroj ani soubor agentovi povolování nedá.
- Volání čeká nejvýš 45 s, pak vrátí `pending` s pokynem zavolat znovu. Stejné volání se připojí k téže žádosti; dosud nepředané rozhodnutí se předá. Nová žádost po předaném zamítnutí se uživatele zeptá znovu.
- Žádost čeká do rozhodnutí; restart appky ji zruší. Zavření okna není zamítnutí. Povolení platí trvale, dokud ho uživatel neodebere.

Výchozí seznam, výjimky ani sady nejde přes MCP změnit.

## Zablokovaná spojení (`network/R7`, `network/R8`, `network/R10`)

Každé zablokované spojení se zapíše k projektu (`entities.md` §BlockedConnection) s doménou (nebo adresou), portem, rozpoznaným protokolem a důvodem:

| `reason` | Text pro agenta |
|---|---|
| `not_allowed` | doména není povolená |
| `protocol_not_allowed` | doména je povolená jen pro jiný protokol nebo port |
| `local_network` | doména vede do místní sítě, povolit ji může jen uživatel přesným jménem v detailu projektu |
| `this_computer` | adresa tohoto počítače není dostupná nikdy |
| `address_without_name` | spojení na adresu bez jména |

- `run_command` vrátí `blocked_connections` se spojeními zablokovanými během příkazu, s pokynem, že povolení jde žádat přes `request_domain` (u `local_network` a `this_computer` bez něj).
- `list_blocked_connections` vrátí zablokovaná spojení projektu za posledních 24 hodin se stejnými údaji.
- Zablokované spojení nikdy nevyvolá dotaz ani upozornění (`network/R11`). Záznamy s důvodem `local_network` a `this_computer` okno nenabízí k zaškrtnutí.

## Akceptační kritéria

1. Automatické testy: nepovolená doména, adresa bez jména, cizí nebo chybějící SNI, jiná hlavička `Host`, přesměrování na nepovolenou doménu a jméno mířící na `127.0.0.1` selžou (`network/R2`, `success-criteria/R2`).
2. Automatické testy `network/R16`: na povolený port `https` projde jen TLS se správným SNI; SSH na port povolený pro `https` selže; FTP s `USER` před `AUTH TLS` selže; pasivní data FTPS projdou jen na adresu řídicího spojení a jen s TLS; `tcp` s TLS, HTTP, `SSH-` nebo `USER` selže; povolená doména mířící do místní sítě selže.
3. Povolení `example.com` pro `https` 443 nepustí `http` 80 ani `https` 8443 (`network/R2`).
4. Výjimka projektu A neplatí pro projekt B, ani přes server projektu A (`network/R5`).
5. `ssh`, `sftp`, `lftp` (FTPS), `git` přes SSH i HTTPS, `curl` a `pip` fungují na povolené adresy bez nastavování (`network/R17`).
6. Zablokované spojení skončí do 1 s a `run_command` ho uvede s doménou, portem, protokolem a důvodem; nedostupný server dá jinou chybu (`network/R7`).
7. Spojení WebSocket přes povolenou doménu zůstane otevřené přes hodinu bez provozu (`network/R15`).
8. Sto zablokovaných spojení nevyvolá žádný dotaz; jedna žádost agenta právě jeden (`network/R11`).
9. Ruční úprava `projects.yaml` platí bez restartu; chybná nic nepovolí navíc (`network/R6`).
10. Jméno mířící do místní sítě projde, jen když ho zadal uživatel; přidané přes `request_domain` nebo sadou selže s vysvětlením (`network/R16`, `purpose/R1`).
11. Instalace balíčku z PyPI a nové verze Pythonu projde bez dotazu uživateli (`network/R4`).
12. Nová verze sady se v projektu projeví až po potvrzení (`network/R18`).
