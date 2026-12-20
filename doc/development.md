# BoxMyBot — vývoj

## Lokální spuštění

```
cargo run
```

## Nástroje

Rust (stable, verze nejméně podle `rust-version` v `Cargo.toml`) s `clippy`
a `rustfmt`, cíle `x86_64-unknown-linux-gnu` a `x86_64-pc-windows-gnu`, linker
`x86_64-w64-mingw32-gcc` (balíček `gcc-mingw-w64-x86-64`), `zip`, `nsis`
a na Linuxu systémové knihovny pro okno (X11/Wayland/GL). Verze pro macOS se
staví jen na Macu nebo v CI (`make macos`); kód pro macOS jde na Linuxu
zkontrolovat přes `make check-macos`. Přesný postup
instalace na čistém Ubuntu je v `.github/workflows/release.yml`.

Verze knihoven zamyká `Cargo.lock`. Licence, které smějí mít, určuje
`.cargo/deny.toml` a hlídá je CI (`cargo deny check licenses`): nic, co by
vyžadovalo zveřejnit kód appky.

## Linux v balíčku a prototyp

QEMU pro Windows a obraz Linuxu do balíčku stáhne a sestaví `make prebuilt`
(`package/prebuild.sh`). Spusť ho před `make windows`; výsledek v `dist/prebuilt/`
stačí obnovit po změně v `package/vm/`. Obraz staví `package/vm/build.sh` na
Linuxu bez práv správce; stahuje z `dl-cdn.alpinelinux.org` s kontrolním
součtem. QEMU pro Windows skládá `package/vm/qemu-windows.sh` z balíčků MSYS2
(`repo.msys2.org`) zamčených v `package/qemu-msys2.lock` i se SHA-256; přibalí
jen knihovny, které emulátor a `qemu-img` načítají. Zámek se mění jen vědomě,
příkazem `make update-locks`.

QEMU pro Ubuntu skládá `package/vm/alpine.py` z balíčků Alpine zamčených
v `package/qemu-alpine.lock`; stahuje je `package/prepare.sh`. Balíčky obrazu
Linuxu zamyká `package/image-alpine.lock`. Zámky obnovuje jen
`make update-locks` ([postup](operations.md#obnova-zámků-balíčků)).

`tests/linux.rs` zkouší příkazy na skutečném emulátoru. V CI nic nedělá; pustí
se s proměnnou `BOXMYBOT_VM`, která vede na složku s obrazem a podsložkou `qemu`.
Tu po `make prebuilt` připraví `sh scripts/test_vm.sh <složka>` s týmž QEMU,
jaké je v balíčku pro Ubuntu. Emulátor i v testech spouští sestavená appka
v izolaci (`src/vm_isolation.rs`), potřebuje proto Linux s Landlockem (jádro 6.7+).
Zkoušky vestavěného prohlížeče (`tests/browser.rs` a část `tests/linux.rs`)
potřebují navíc `BOXMYBOT_CHROMIUM` s cestou k programu Chromium, v kontejneru i
`BOXMYBOT_CHROMIUM_NO_SANDBOX=1`. Bez proměnných testy nic nezkouší a projdou.

Ukládání hesel na Linuxu zkouší test `keyring_keeps_replaces_and_clears` jen
s proměnnou `BOXMYBOT_KEYRING=1` a běžící odemčenou klíčenkou (Secret Service),
jinak projde bez zkoušky. Smaže všechny položky appky, nepouštějte ho proto
v účtu, kde appku používáte.

`make prototype` sestaví `dist/boxmybot-prototype.zip`: QEMU pro
Windows, obraz Linuxu z balíčků Alpine a program, který ve Windows vyzkouší,
co appka od Linuxu potřebuje, a zapíše výsledek do `vm/report.txt`. Soubory si
před zkouškou zkopíruje do místních dat uživatele a po ní je smaže. Do
balíčku appky se nedostane.

## Chromium v balíčku

`package/prepare.sh` přidá do balíčku pro Windows sestavení open-source
Chromia v pevné revizi (číslo revize a SHA-256 archivu jsou ve skriptu).
Seznam licencí komponent Chromia je v `package/chromium/`
(`CHROMIUM_LICENSES.txt`, `chromium-components.json`,
`THIRD_PARTY_CHROMIUM.md`). Vzniká skriptem `package/chromium_licenses.py`
ze zdrojů téže revize: bere komponenty označené jako dodávané a závislosti
z `DEPS` a vyřazuje ty, které patří jen jiným systémům (seznam s důvody je
ve skriptu). Při změně revize je potřeba seznam vygenerovat znovu; skript
k tomu potřebuje částečnou kopii zdrojů Chromia (soubory `DEPS`,
`README.chromium` a licence), jinak `prepare.sh` balíček odmítne.

Z archivu Chromia se do balíčku dostanou jen soubory vyjmenované
v `package/chromium/files-linux.txt` a `files-windows.txt`: bez testovacích
programů, sestavovacích údajů `.pak.info` a jazyků kromě češtiny
a angličtiny. Chybí-li vyjmenovaný soubor v archivu, sestavení skončí chybou.
Při změně revize je potřeba seznamy projít znovu. Obraz Linuxu se staví bez
dokumentace, manuálových stránek a mezipaměti balíčků (`package/vm/build.sh`).
Obsah hotových balíčků v `dist/` zkontroluje `tests/test_package_content.py`
(součást `make check`).

## Verze pro Mac

Verze pro Mac se vydává spolu s ostatními (`MACOS := 1` v `Makefile`;
`.dmg` staví `release.yml` na Macu z GitHub Actions). Obraz Linuxu pro
procesor Apple staví `make prebuilt` na Linuxu spolu s obrazem pro Windows
(`dist/prebuilt/vm-aarch64`, zámek `package/image-alpine-aarch64.lock`).
Na Macu s procesorem Apple appku postaví, nainstaluje do `~/Applications`
a spustí jeden příkaz:

```
sh scripts/mac_dev.sh
```

Potřebuje zdroje i se složkou `dist/prebuilt/vm-aarch64` a nástroje
příkazové řádky Xcode (`xcode-select --install`, bez plochy a bez práv
správce `softwareupdate -i "Command Line Tools for Xcode …"`); Rust si
doinstaluje sám. Linux na Macu běží ve Virtualization.framework
(`src/macos/vz.rs`), bez QEMU.

Testy včetně testů Linuxu (`tests/linux.rs`) spustí na Macu:

```
sh scripts/mac_dev.sh test
```

Virtuální počítač běží v procesu, který ho spouští, takže skript testovací
programy nejdřív místně podepíše oprávněním pro virtualizaci. Testy Linuxu
běží nejvýš dva naráz, každý spouští vlastní Linux.

## Rozbor pádu ve Windows

Balíček obsahuje binárku bez symbolů. `make windows` si před odstraněním
symbolů uloží kopii téže binárky do `$CARGO_TARGET_DIR/symbols/<appka>-<verze>-<procesor>.exe`;
odstranění symbolů kód neposouvá, takže posuny z obou souborů platí stejně.
Posun pádu je v události Windows (Prohlížeč událostí, Aplikace, Application Error)
nebo v záznamech appky (`logs/`, událost `aborted`, pole `offsets`; `:` je v nich nahrazená `-`).
Funkci k posunu najdete takto:

```sh
x86_64-w64-mingw32-addr2line -fCe "$CARGO_TARGET_DIR/symbols/boxmybot-0.0.3-x86_64.exe" 0x$(printf '%x' $((0x140000000 + 0x<posun>)))
```

Kopie se symboly patří ke konkrétnímu sestavení; po novém `make windows` platí jen pro nové balíčky.

## Uspořádání kódu

Pravidla (co je povoleno) leží v samostatných modulech knihovny `src/` bez
okna a bez sítě, `app.rs` jen vykresluje. K souborům projektu vede jediná
cesta přes `project_fs.rs`; seznam chráněných souborů je v `protected.rs`
a výchozí povolené domény v `domains.rs`.

## Testy

```
make check
```

Spustí kontrolu formátu, statickou kontrolu pro Linux i Windows a testy.
`tests/project_access.rs` zkouší dostat se ze složky projektu nebo změnit
chráněný soubor; každý takový pokus musí selhat. Testy běží na Linuxu, chování
na Windows ověřuje před vydáním člověk.

Zátěž procesoru v klidu změří `python3 scripts/measure_idle.py <cesta
k appce>` nad nainstalovaným balíčkem (asi 9 minut, počítač se mezitím
nemá používat). Skončí chybou, překročí-li appka limit ze specifikace.

## Dokumentace pro školení

`doc/boxmybot/` čte editor školení, který z repozitáře nevidí nic jiného.
Má podsložku pro každý z osmi jazyků (`cs`, `en`, `de`, `fr`, `es`, `pl`, `it`,
`pt`) se stejnými soubory. Zdrojem je čeština; ostatní jazyky se upravují ve
stejné změně jako ona. Mění se spolu s chováním, které popisuje; co appka ještě
neumí, je označené „Zatím nefunguje“ (v jazyce složky). Testy hlídají, že
`mcp-interface.md` popisuje přesně nabízené nástroje a jejich parametry, že
verze v `README.md` odpovídá `Cargo.toml`, že odkazy nevedou mimo složku a že
všechny jazyky mají stejné kotvy a bloky kódu jako čeština.

## Jazyky okna

Texty okna, ikony, upozornění a diagnostiky jsou v `locales/<jazyk>/app.ftl`
v osmi jazycích se stejnými klíči (`scripts/check_i18n.py`). Zdrojem je čeština,
ostatní se překládají ve stejné změně. Když jazyk systému appka nemá, mluví
anglicky; jazyk jde zvolit v Nastavení. Instalační skripty a instalátor pro
Windows jsou zatím jen česky (dodá je šablona).

## Web appky

Web `https://boxmybot.com` se celý vyrábí z `doc/boxmybot/<jazyk>/` generátorem
mdBook, každý jazyk pod `/<jazyk>/`. Popisky navigace, heslo do titulku
a alternativní texty obrázků jsou v `assets/<jazyk>/site.yaml`, obrázky
v `assets/media/` (obrázky s textem jako `<název>.<jazyk>.svg`). Kořen webu
a adresy z doby jednojazyčného webu přesměrují podle jazyka prohlížeče, jinak
na angličtinu; nic se neukládá. Místně web postaví `make site` do `dist/site/`,
stejný příkaz web i zkontroluje. Testy webu (`tests/test_site.py`) potřebují `node`.

Každý nadpis druhé a třetí úrovně v `doc/boxmybot/` i v README každého jazyka má
před sebou kotvu `<a id="…"></a>`, ve všech jazycích stejnou. Vydané adresy a kotvy
se nemění ani nemažou; jejich seznam (bez jazyka) je v `doc/site-anchors.txt`
a nová do něj patří ve stejné změně.

Web zveřejní `pages.yml`, když člověk zveřejní vydání, a jde spustit i ručně
(Actions → Web → Run workflow). Bere vždy nejnovější zveřejněné vydání.
Jednou předem je potřeba na GitHubu nastavit:

1. v nastavení účtu nebo organizace (Settings → Pages) ověřit doménu
   `boxmybot.com` podle pokynů GitHubu;
2. u správce domény DNS záznamy pro GitHub Pages: pro `boxmybot.com` adresy
   z [návodu GitHubu](https://docs.github.com/pages/configuring-a-custom-domain-for-your-github-pages-site),
   pro `www` záznam CNAME na adresu Pages účtu;
3. v repozitáři Settings → Pages: zdroj **GitHub Actions**, vlastní doména
   `boxmybot.com` a **Enforce HTTPS**;
4. v Settings → Environments → `github-pages` povolit nasazení z větve `main`
   a z tagů `v*`; výchozí nastavení tagy nepouští.

## Nové vydání

Vydání je commit v `main`, který prošel CI, se zvýšenou `version`
v `Cargo.toml`. `make prebuilt linux windows` z něj postaví balíčky do
`dist/` pojmenované podle verze. Před vytvořením tagu se spustí
`make check-size`: porovná balíčky s posledním zveřejněným vydáním a selže,
narostl-li některý o více než 10 %. Takový růst schvaluje jen člověk
z NašíApky záznamem v `package/size-approvals.yaml` (verze, balíček, nejvyšší
velikost v bajtech a důvod); stejnou kontrolu dělá `release.yml`, který také
vloží do popisu vydání tabulku velikostí balíčků.

Na GitHubu běží při změně v `main` a u pull requestu jen kontroly
(`ci.yml`), balíčky se tam nestaví. Po pushnutí tagu `v<verze>` postaví
`release.yml` balíčky všech zapnutých platforem, podepíše popis vydání
`release.json`, vyrobí instalační skripty a založí vydání. Další soubory
vydání (např. archiv zdrojů) vyrábí `package/release-files.sh`
(`make release-files`); ty, bez kterých vydání nesmí vyjít, jsou
v `required_files` v `Cargo.toml`. `macos.yml` staví balíček pro macOS jen
ručně k vyzkoušení před vydáním.

`release.json` obsahuje i `installed_files`: pro každý balíček relativní
cestu a SHA-256 každého souboru, který se instaluje (spočítané z obsahu
archivu; instalátor instaluje obsah archivu téže verze a procesoru).
`release.py notes dist` z něj vyrobí tabulku, kterou `release.yml` vloží
do popisu vydání. Appka si otisk bere, když antivirus zablokuje její
součást (text pro AI v okně).

Ke všem balíčkům, dalším souborům vydání a instalačním skriptům vytvoří
`release.yml` potvrzení původu od GitHubu; bez něj vydání skončí chybou.
V `Cargo.toml` je `publish = "manual"`, takže `release.yml` nechá kompletní
vydání jako koncept a dokončí ho člověk:

1. Počká, až `release.yml` skončí; odkaz na koncept je v souhrnu běhu.
2. Stáhne soubory: `gh release download v<verze> --dir <adresář>`.
3. Každý balíček ověří:
   `gh attestation verify <soubor> --repo <vlastník>/<repo>`.
4. Balíčky pro Windows (instalátor a programy z instalace) odešle
   Microsoftu ke kontrole: formulář pro vývojáře softwaru v Microsoft
   Security Intelligence, „software bez škodlivého kódu“. Číslo podání
   doplní do popisu konceptu na GitHubu. Automaticky to nejde: formulář
   vyžaduje přihlášení účtem Microsoft a veřejné rozhraní pro odesílání
   nemá.
5. Na stránce konceptu klikne na „Publish release“ se zapnutým „Set as the
   latest release“.

Soubory konceptu nemění. Má-li se změnit obsah, koncept smaže, vydá novou
verzi a ke kontrole odešle její soubory.

Před prvním vydáním nastaví člověk v repu na GitHubu:

1. Settings → Environments → `release`: tajemství `RELEASE_SIGNING_KEY`
   (hlavní soukromý klíč vydání NašíApky) a v „Deployment branches and
   tags“ jen tagy `v*`.
2. Settings → Rules → Rulesets: pravidlo pro tagy `v*`, které jejich
   vytvoření a smazání povolí jen správcům repa.
3. V `Cargo.toml` v `[package.metadata.release]` zvolit `channel`
   (`SPEC.md` šablony §Cesty vydání). U `github`: `update_url` je
   `https://github.com/<vlastník>/<repo>/releases/latest/download`, repo
   je veřejné a v Settings → General → Releases je zapnuté „Enable release
   immutability“. Ověření: `gh api repos/<vlastník>/<repo>/immutable-releases`
   vrátí `"enabled":true`.
4. V témže oddílu zvolit `publish`: `auto`, nebo `manual`. BoxMyBot má
   `manual` kvůli kontrole u Microsoftu.

Klíče se vyrábějí jednou pro všechny appky (`python3 scripts/release.py
keygen <adresář>`), veřejné leží v `installer/release-keys/`. Automatická
aktualizace je zapnutá a čte vydání z `update_url` v `Cargo.toml`.
