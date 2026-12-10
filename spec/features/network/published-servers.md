# Zpřístupnění serveru z Linuxu

`publish_server(port)` ověří, že na portu v projektu něco naslouchá, a otevře na `127.0.0.1` a `::1` port, který předává spojení tunelem SSH do projektu. Uživatele se neptá. Vrací `http://localhost:<port>/` (`network/R1`, `network/R13`).

Stránku v běžném prohlížeči otevírá jen uživatel tlačítkem Otevřít v detailu projektu, nikdy appka sama ani na žádost agenta (`network/R14`). Povolené domény se na ni nevztahují; detail to u tlačítka krátce říká (`ui.md` §Upozornění na riziko).

## Čísla portů

- První zpřístupnění přidělí projektu nejnižší číslo od 6020, které nemá žádný projekt a je zrovna volné. Uloží se natrvalo.
- Další souběžný server dostane nejnižší právě nepoužité číslo z uložených čísel projektu, jinak se přidělí a zapamatuje nové.
- Opakované zpřístupnění téhož portu Linuxu vrátí stejnou adresu. Jen běží-li na dočasném čísle a stálé se mezitím uvolnilo, přejde na stálé a dočasná adresa skončí.
- Je-li číslo projektu ve Windows obsazené jiným programem, použije se dočasné volné mimo přidělená čísla; odpověď to řekne. Uložené číslo se nemění a další zpřístupnění ho zkusí znovu.
- Detail projektu u dočasné adresy ukáže, že stálý port je obsazený, a jde-li to zjistit bez správce, i název programu: „Stálý port 6020 je obsazený programem priklad.exe. Web je dočasně na jiné adrese.“ Jinak název vynechá.

Zpřístupnění končí vypnutím v okně, zastavením příkazu, který na portu naslouchal, nebo vypnutím Linuxu. Po novém spuštění serveru ho agent zpřístupní znovu a adresa je stejná.

## Akceptační kritéria

1. Adresa projektu je stejná po restartu i aktualizaci appky (`network/R1`).
2. Dva projekty se serverem na stejném portu Linuxu mají dvě funkční adresy (`mcp/R9`).
3. Z jiného zařízení v síti se server neotevře a dotaz Windows Firewallu se neobjeví (`network/R13`).
4. Žádný nástroj MCP neotevře běžný prohlížeč (`network/R14`).
5. S obsazeným stálým portem server běží na dočasné adrese a detail ukáže, který program port drží; po uvolnění vrátí další zpřístupnění stálou adresu (`network/R1`).
6. Port bez serveru vrátí chybu, ne adresu.
