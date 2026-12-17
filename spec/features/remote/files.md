# Soubory na vzdáleném serveru

## Vzdálený server (`remote/R2`, `remote/R7`)

`RemoteServer` patří jednomu projektu (`entities.md`). Pole: `server_id` (náhodné), `name` (jedinečný v projektu), `protocol` (`sftp`, `ftps`), `host`, `port` (výchozí 22 / 21), `username`, `auth` (`password`, `key`; jen SFTP smí `key`), `remote_dir` (absolutní cesta, mimo ni se agent nedostane), `permission` (`read`, `read_write` výchozí, `read_write_delete`), `host_keys` (otisky SFTP), `confirmed` (ano/ne).

- Ukládá se v `projects.yaml` u projektu, heslo a soukromý klíč v úložišti pověření pod `project_id` a `server_id` (`mcp/R18`), nikdy v souboru.
- Uživatel server zadá v detailu projektu. Agent nástrojem `propose_remote_server` předvyplní vše kromě hesla; vznikne žádost s ikonou jako u domény a server platí až po potvrzení v okně (`confirmed`). Každá změna z jakéhokoli zdroje, i ruční úprava `projects.yaml`, nastaví `confirmed: ne` do potvrzení v okně.
- Smazání projektu (`projects/R8`) smaže servery i jejich hesla a klíče; obnova prostředí (`projects/R7`) je nemění.

## Protokoly (`remote/R3`)

- **SFTP**: knihovna `russh` + `russh-sftp` (čistý Rust, bez OpenSSH na počítači).
- **FTPS**: explicitní TLS (`AUTH TLS`), knihovna `suppaftp` s `rustls`, jen pasivní režim, certifikát ověřený proti systémovým kořenovým certifikátům a jménu serveru. Neověřený certifikát přenos zastaví s vysvětlením; výjimku appka nenabízí.
- Nešifrované FTP neexistuje jako volba; spojení, kde server `AUTH TLS` odmítne, skončí chybou.

Přenos dělá jádro mimo Linux přímo ze sítě počítače; síťová pravidla Linuxu (`network/R2`) se na něj nevztahují, rozsah určuje jen nastavený server.

## Klíč a otisky (`remote/R4`)

- „Vytvořit klíč“ vytvoří Ed25519, soukromá část jde do úložiště pověření, veřejnou (formát OpenSSH) okno nabídne zkopírovat.
- Neznámý otisk serveru přenos i Vyzkoušet připojení zastaví s chybou `unknown_host_key`; okno ukáže otisk SHA256 a uživatel ho potvrdí. Agent otisk potvrdit nemůže. Změněný otisk se chová stejně a okno upozorní, že se změnil.
- K serveru jde vložit víc otisků najednou (řádky ve formátu `known_hosts` nebo `SHA256:…`), platí kterýkoli.

## Oprávnění (`remote/R5`)

| `permission` | Smí |
|---|---|
| `read` | vypsat, stáhnout |
| `read_write` | a nahrát, přepsat, vytvořit složku |
| `read_write_delete` | a smazat |

Okno u `read_write` upozorní, že nahrání přepíše existující soubor. V povoleném rozsahu se okno na přenosy neptá.

## Nástroje MCP (`remote/R1`, `remote/R7`)

Všechny mají `token` (`features/mcp/project-access.md`) a `server` (název); cesty na serveru jsou relativní k `remote_dir`, místní relativní ke složce projektu. Cesta mimo `remote_dir` nebo mimo složku projektu (i přes `..`, odkaz nebo chráněnou cestu podle `projects/R16`) skončí chybou. Linux nepotřebují; výjimkou je `remote_sync` s `version`, pro který jádro čte obsah verze gitem v Linuxu (spustí ho jako `features/mcp/interface.md`). Samotný přenos dělá i tehdy jádro mimo Linux.

| Nástroj | Parametry | Výsledek |
|---|---|---|
| `remote_list` | `path`, `recursive` | název, typ, velikost, čas změny |
| `remote_download` | `remote_path`, `local_path` | soubory a bajty |
| `remote_upload` | `local_path`, `remote_path` | soubory a bajty |
| `remote_sync` | `local_dir` nebo `version` (`github/R16`), `remote_dir`, `delete` (výchozí ne), `dry_run` | nahrané, přeskočené, smazané, chyby |
| `remote_delete` | `remote_path` | jen s `read_write_delete` |

Odpověď vždy uvede projekt, server, složku na serveru a místní složku (`remote/R7`). Server jiného projektu: chyba `unknown_server`, nikdy nepoužije jiný projekt.

**Srovnání složky** (`remote/R1`): porovná velikost a čas změny (SFTP) nebo velikost a `MDTM` (FTPS); přenese jen změněné. Každý soubor se nahrává do `.<název>.boxmybot-part` a po dokončení přejmenuje, takže přerušený přenos další pokus dokončí a na serveru nezůstane poloviční soubor. S `version` se zdrojem stane obsah značky verze (jádro ho vybere z gitu bez změny složky projektu). Verze nemá časy změn souborů, proto se s `version` čas neporovnává: při různé velikosti se soubor přenese, při stejné jádro porovná obsah se souborem na serveru a přenese ho jen při rozdílu. Platí to i pro návrat ke starší verzi a pro `dry_run`. `local_dir` a `version` najednou jsou chyba a nic se nepřenese.

**Mazání** při srovnání (`delete: true`, jen s `read_write_delete`): maže jen soubory, které na tento server nahrála appka; jádro si jejich seznam vede v `state.yaml` u serveru (`uploaded_paths`). Ostatní soubory na serveru nesmaže nikdy (`remote/R5`), jen je vypíše.

## Vyzkoušet připojení (`remote/R6`)

Tlačítko v detailu serveru: spojení, přihlášení, otevření `remote_dir`. Výsledek rozliší s radou:

| Výsledek | Rada |
|---|---|
| nedostupný server (DNS, odmítnuté spojení, časový limit) | zkontrolovat adresu a port |
| neznámý nebo změněný otisk | ověřit otisk u poskytovatele a potvrdit |
| neověřený certifikát FTPS | server nemá platný certifikát pro tuto adresu |
| špatné přihlašovací údaje | zkontrolovat jméno a heslo, u klíče vložit veřejný klíč na server |
| chybí složka | zkontrolovat cestu |
| bez oprávnění ke složce | práva u poskytovatele |

## Akceptační kritéria

1. Agent heslo ani klíč nedostane žádným nástrojem a nemůže server potvrdit ani změnit bez okna (`remote/R2`).
2. Nešifrované FTP a FTPS s neověřeným certifikátem nikdy nepřenesou data (`remote/R3`).
3. Neznámý otisk zastaví přenos do potvrzení v okně (`remote/R4`).
4. S `read` neprojde nahrání ani mazání, s `read_write` mazání; srovnání nesmaže soubor, který appka nenahrála (`remote/R5`).
5. Přerušené srovnání dokončí další volání a na serveru nezůstane poloviční soubor. Srovnání se starší verzí přenese i soubor stejné velikosti s jiným obsahem a soubor se stejným obsahem přeskočí; `local_dir` a `version` najednou skončí chybou (`remote/R1`).
6. Automatický test: každý pokus použít server projektu A se soubory projektu B, nebo cestu mimo `remote_dir` či složku projektu, selže (`remote/R7`).
7. Vyzkoušet připojení rozliší všechny výsledky v tabulce (`remote/R6`).
