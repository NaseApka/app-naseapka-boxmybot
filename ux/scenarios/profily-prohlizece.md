# Profily prohlížeče, ruční okno a agent v prohlížeči

Linux v kontejneru (bez internetu: stránky ze serveru projektu, např. `python3 -m http.server` s přihlašovacím formulářem), přihlášení ke skutečné službě a zálohu ve virtuálech (ubuntu, windows11) s povolenou doménou. Agenta nahrazuje skript přes `boxmybot-connect`. 1366×768 a 1920×1080, světlý i tmavý režim. Porovnat s `vis/` (detail projektu, nastavení). Potřebuje doplněk Prohlížeč.

## S1 Založení, přejmenování a smazání profilu
Pokrývá: browser/R10, browser/R11
1. Nastavení → Profily prohlížeče → Nový profil; zkusím prázdný název, 61 znaků a název, který už existuje jinou velikostí písmen; pak platný název.
2. Profil přejmenuji, změním režim na Plné ovládání a zpět, smažu nepřipojený profil.

Očekávám: neplatný název appka odmítne srozumitelně u pole; nový profil má režim „Pouze prohlížení“ a stav „nepřipojený“; texty obou režimů odpovídají spec (u prohlížení věta, že stránka sama může něco odeslat); bez zálohy červené upozornění „Profily jsou jen na tomto počítači…“ s odkazem na Správu zálohy; vše jde myší i klávesnicí (Tab, Enter, Esc).

## S2 Připojení a odpojení v detailu projektu
Pokrývá: browser/R10
1. V detailu projektu bez profilu zkontroluji text „Projekt bez profilu používá prohlížeč bez uložených dat.“, vyberu profil a Připojím.
2. Zkusím týž profil připojit v druhém projektu; zkusím ho smazat v Nastavení.
3. Odpojím ho v detailu; znovu připojím a odpojím z Nastavení.

Očekávám: detail ukazuje název a režim profilu a Odpojit; připojení v druhém projektu i smazání appka odmítne s názvem projektu, ke kterému profil patří, a radou odpojit nebo uzavřít; Nastavení ukazuje u profilu správný projekt; po odpojení „nepřipojený“.

## S3 Odpojení profilu od chybějícího projektu
Pokrývá: browser/R10, projects/R17
1. Profil připojím k projektu, zavřu appku a složku projektu přejmenuji (nebo změním kořenový adresář).
2. Spustím appku, v Nastavení profil odpojím.

Očekávám: Odpojit jde i u projektu „složka nenalezena“ / z jiného kořenového adresáře; profil pak jde připojit jinam.

## S4 Ruční okno a přihlášení
Pokrývá: browser/R8, browser/R10
1. V detailu projektu s profilem kliknu Otevřít prohlížeč (Linux vypnutý).
2. V záložce zadám adresu, jdu zpět, vpřed, obnovím; vložím heslo ze schránky a přihlásím se; zkopíruji text ze stránky do počítače.
3. Mezitím agent zkusí snímek stránky.
4. Záložku zavřu; agent udělá snímek přihlášené stránky.

Pozn.: v kontejneru nejde (bez internetu doplněk nenainstaluje), testovat v ubuntu; Firefox ve virtuálu překresluje noVNC se zpožděním, psaní ověřit v logu serveru.

Očekávám: záložka nejdřív ukáže „Linux se spouští…“; první záložka Chromia nespadne; horní pruh ukazuje projekt, profil a „Agent prohlížeč nepoužívá“; myš, klávesnice (včetně české diakritiky) a schránka fungují oběma směry; agent během ručního okna dostane srozumitelnou chybu, že prohlížeč používá uživatel; po zavření záložky agentův snímek ukazuje přihlášenou stránku. Bez profilu pruh říká „bez profilu, data se neukládají“ a po zavření přihlášení zmizí.

## S5 Agent v režimu pouze prohlížení a plné ovládání
Pokrývá: browser/R9, browser/R11
1. Profil v režimu Pouze prohlížení: agent otevře stránku s formulářem, udělá snímek, zkusí kliknout, vyplnit, vybrat a stáhnout soubor.
2. Přepnu profil na Plné ovládání; agent formulář vyplní, odešle a stáhne soubor.
3. Projekt bez profilu: agent formulář vyplní a odešle.

Očekávám: v 1. otevření a snímek projdou, každý další pokus vrátí chybu s textem, že profil <název> dovoluje jen prohlížet a plné ovládání zapíná uživatel v Nastavení; server nedostane žádné odeslání. V 2. a 3. server formulář dostane, stažený soubor je v dočasné složce domova projektu, ne v `~/project`. Adresa mimo povolené domény je odmítnuta podle pravidel sítě.

## S6 Profil je pro příkazy projektu nedostupný
Pokrývá: browser/R13
1. Agent příkazem hledá soubory profilu a cookies (`ls /home/.bmb-profiles`, `find / -name Cookies`).
2. Profil odpojím a připojím k jinému projektu; agent původního projektu zkusí prohlížeč.
3. Obnovím prostředí projektu a znovu otevřu ruční okno.

Očekávám: příkazy k profilu nedostanou přístup (odmítnuto); původní projekt po odpojení pracuje bez uložených dat; po obnově prostředí je přihlášení v profilu stále platné.

## S7 Záloha profilu
Pokrývá: browser/R12, backup/R1, backup/R5
1. Se zapnutou zálohou (testovací účet GitHubu) se v ručním okně přihlásím a záložku zavřu; sleduji stav u profilu v Nastavení.
2. Zavřu prohlížeč a hned uzavřu projekt; pak zavřu prohlížeč bez jakékoli změny.
3. Odpojím síť, zavřu prohlížeč po změně; síť vrátím.
4. Na čistém počítači obnovím zálohu s obnovovacím kódem.

Očekávám: stav „čeká na odeslání“ a pak „zálohováno“ s časem; zavření + uzavření dá jedno uložení, beze změny žádné; bez sítě zůstává „čeká na odeslání“ i po restartu appky a po návratu sítě se odešle; po obnově jsou profily nepřipojené s upozorněním, že služby mohly přihlášení zneplatnit, upozornění jde zavřít. Bez zálohy stav „jen zde“.
Testovací účet GitHubu: viz úvod `github.md` (virtuál `ubuntu`, `test_account` id `github`). Krok 4 na čistém počítači: `vm_reset` druhého virtuálu.
