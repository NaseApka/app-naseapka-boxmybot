# Web boxmybot.com

Testuje se sestavený web kandidáta v prohlížeči (Linux, Windows), v okně 1366×768 a 1920×1080, ve světlém i tmavém režimu. Projdou se aspoň jazyky cs, en, de a jeden s dlouhými slovy (fr nebo pl).

## S1 Úvodní stránka: banner, ikona, titulek
Pokrývá: documentation/R11, documentation/R14, documentation/R3
1. Otevřu `/<jazyk>/` v každém procházeném jazyce.

Očekávám: stránka začíná bannerem; v záhlaví je ikona appky; na kartě prohlížeče je favicon BoxMyBot a titulek „BoxMyBot – <heslo v jazyce stránky>“ (pomlčka s mezerami, „BoxMyBot“ jen jednou); obrázky se načtou, nic se neořízne ani nepřeteče.

## S2 Stránka o bezpečnosti: vrstvy a schémata izolace
Pokrývá: documentation/R11, documentation/R14, documentation/R3
1. Otevřu stránku o bezpečnosti v každém procházeném jazyce.

Očekávám: obrázek vrstev ochrany a tři schémata izolace (Windows, macOS, Linux) ve stejném pořadí a s popiskem jako README; texty ve schématech jsou v jazyce stránky (žádná angličtina na německé stránce apod.) a jsou čitelné i v tmavém režimu; po najetí myší nebo čtečkou má obrázek popis v jazyce stránky.

## S3 Titulky ostatních stránek
Pokrývá: documentation/R14
1. Projdu několik stránek dokumentace (instalace, připojení agentů, omezení) a podívám se na kartu prohlížeče, otevřu několik karet najednou.

Očekávám: titulek „<nadpis stránky> – BoxMyBot“ v jazyce stránky; karty jdou od sebe rozeznat podle začátku titulku.

## S4 Přepínač jazyka a volba podle prohlížeče
Pokrývá: documentation/R14
1. Otevřu kořen webu s prohlížečem v němčině, pak v japonštině.
2. Na stránce o bezpečnosti přepnu jazyk.

Očekávám: kořen vede na `/de/`, resp. `/en/`; přepínač vede na tutéž stránku v jiném jazyce, obrázky se přepnou na variantu nového jazyka, ikona i favicon zůstanou.

## S5 Úzké okno
Pokrývá: documentation/R11
1. Zúžím okno prohlížeče na šířku telefonu.

Očekávám: banner i schémata se zmenší na šířku stránky, bez vodorovného posouvání; ikona v záhlaví nepřekrývá text.
