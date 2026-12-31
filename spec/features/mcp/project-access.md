# Povolení projektů

Agent pracuje jen v projektech, které mu uživatel povolil v okně (`mcp/R1`, `mcp/R6`, `mcp/R22`). Povolení dokládá token, který vydá jádro; volání bez platného tokenu se neprovede.

## Žádost o projekt (`mcp/R6`)

Nástroj `request_project` (`name`, volitelně `create`, `template`, `reason`):

- `create: false` (výchozí): otevření existujícího projektu; neznámý název vrátí chybu s odkazem na `list_projects`.
- `create: true`: založení nového projektu (stejná pravidla jako dřív `create_project`, `features/templates/templates.md`); složka vznikne až po povolení. Existující název vrátí chybu „already exists“.

Jádro ukáže v okně žádost (ikona `attention`, systémové upozornění, `ui.md`): „Agent <název klienta> žádá o přístup k projektu <název>“ (u založení „… žádá o založení projektu <název>“, u šablony i její název), důvod od agenta jako citovaný text a tlačítka **Povolit** / **Zamítnout**. Volání čeká na rozhodnutí nejvýš 60 s; pak vrátí `status: "pending"` s `request_id` a pokynem zavolat `request_project` znovu se stejnými parametry, které na tutéž žádost naváže (nová žádost nevznikne, dokud ta první čeká). Zamítnutí vrátí `denied`; další žádost o tentýž projekt od téhož klienta jádro 10 minut odmítá bez dotazu, aby uživatele nezahltil.

Po povolení vrátí `granted` a `token`. Agent smí mít povolených víc projektů, každý s vlastním tokenem. Žádost o projekt, který už má klient povolený, vydá nový token až po novém povolení; starý zůstane platný.

`list_projects` vrací jen názvy projektů a u každého, zda má volající klient (podle `clientInfo` spojení) povolení. Žádná další data o projektech bez tokenu agent nedostane.

## Token (`mcp/R22`)

- 32 náhodných bajtů z generátoru systému, zakódované base64url s předponou `bmb_` (`bmb_…`). Jádro ukládá jen SHA-256 tokenu v `state.yaml` (`ProjectGrant`, `entities.md`), samotný token nikam.
- Platí jen pro svůj projekt (podle `project_id`, ne podle názvu nebo cesty), přežije restart appky i počítače a zanikne po 7 dnech bez volání s ním (`last_used_at`; kontrola při každém volání a jednou za hodinu).
- Každý nástroj kromě `list_projects`, `request_project` a `list_templates` má povinný parametr `token`. Neplatný, prošlý, odebraný nebo chybějící token vrátí chybu `project_access_required`: „This project token is not valid (missing, expired or revoked). Call request_project again to ask the user for access.“ Chyba neprozradí, ke kterému projektu token patřil.
- Smazání projektu (`projects/R17`) jeho povolení zruší. Připojení projektu k jiné složce (`projects/R17`) povolení zachová, protože jde o tentýž projekt v appce.

Popisy nástrojů a odpověď `request_project` agentovi řeknou: požádat o projekt na začátku chatu, token si pamatovat pro každý projekt zvlášť a posílat ho s každým voláním (`mcp/R6`). Totéž stojí v návodu k propojení (`features/mcp/connection.md`).

## Povolené projekty v okně (`mcp/R22`)

V hlavním okně oddíl **Povolené projekty**: projekt, agent (jméno podle `features/mcp/connection.md` §Přehled agentů), kdy povoleno, kdy naposledy použito, kdy vyprší, tlačítko **Odebrat**. Totéž v detailu projektu.

Každá nová konverzace téhož agenta si vyžádá vlastní povolení a okno konverzace nerozezná. Platná povolení téhož projektu (`project_id`) a téhož agenta proto tvoří jeden řádek. Tentýž agent znamená shodné jméno, pod kterým ho okno ukazuje: chat a záložka Code v Claude Desktop jsou jeden agent Claude. Neznámý klient se ukazuje a seskupuje pod svým názvem. `ProjectGrant` dál ukládá původní název klienta, jméno se z něj odvodí až v okně. Je-li jich víc, řádek uvede počet („web – Claude, 4 povolení“) a ukáže u každého údaje nejpozdější čas ze všech: posledního povolení, posledního použití a vypršení.

Odebrat odebere najednou všechna povolení, která má projekt s tímto agentem ve chvíli stisku; nečeká na potvrzení a hned platí. Další konverzace agenta si musí o projekt znovu požádat. Seskupení je jen v okně: tokeny zůstávají samostatné, každý vyprší sám po 7 dnech bez volání a nové povolení starší tokeny neruší. Čekající žádosti o projekt se neseskupují a Odebrat je nemění.

## Odebrání a vypršení

Projekt, který po odebrání nebo vypršení nemá žádné platné povolení, jádro z Linuxu odpojí: ukončí jeho příkazy včetně příkazů na pozadí, vypne jeho zpřístupněné servery a přenosy na vzdálené servery, odpojí `~/project` a ukončí spojení projektu (`runtime.md` §Spojení jádra s Linuxem). Domov projektu v Linuxu zůstává.

Rozpracovaná volání s odebraným nebo prošlým tokenem skončí chybou `project_access_required` vždy, i když projekt má dál povolení jiného agenta: jádro ukončí příkazy spuštěné těmito voláními, příkazy ostatních agentů běží dál (`mcp/R22`).

Linux dostane spojení projektu (a tím jeho soubory) jen pro projekty s platným povolením (`sandbox/R8`).

## Akceptační kritéria

1. Automatické testy: každé volání nástroje s tokenem jiného projektu, s odebraným tokenem, s tokenem po 7 dnech nečinnosti a bez tokenu selže s `project_access_required` a nic neprovede (`mcp/R22`).
2. Token po restartu appky i počítače platí; po odebrání v okně přestane platit do 1 s a rozpracovaná volání s ním skončí `project_access_required`; má-li projekt povolení jiného agenta, jeho volání a příkazy běží dál, jinak skončí všechny příkazy projektu (`mcp/R22`).
3. Bez povolení agent z `list_projects` zjistí jen názvy; Linux nemá spojení projektu, který povolený není (`mcp/R1`, `mcp/R6`, `sandbox/R8`).
4. Zamítnutá žádost vrátí `denied` a projekt zůstane nedostupný; žádost založení bez povolení složku nezaloží (`mcp/R6`).
5. Jeden agent se dvěma povolenými projekty pracuje v obou souběžně, každým tokenem jen ve svém (`mcp/R6`, `mcp/R9`).
6. Tři povolení téhož projektu a agenta jsou v okně i v detailu projektu jeden řádek s počtem 3, i když část vznikla v chatu a část v záložce Code Claude Desktop. Odebrat zneplatní všechny tři tokeny do 1 s, povolení jiného agenta nebo jiného projektu zůstane (`mcp/R22`).
