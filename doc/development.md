# BoxMyBot — vývoj

## Lokální spuštění

```
cargo run
```

Balíček k vyzkoušení se staví rychle bez archivu a instalátoru:
`make dev` (Linux) a `make windows-dev` (Windows) vytvoří v `dist/` adresář
balíčku se stejným obsahem jako balíček vydání, jen s binárkou z rychlého
profilu `fast` (bez LTO). Archivy a instalátor (`make linux`, `make windows`,
`make dist`) staví jen `release.yml` na GitHubu.

## Nástroje

Rust (stable, verze nejméně podle `rust-version` v `Cargo.toml`) s `clippy`
a `rustfmt`, cíle `x86_64-unknown-linux-gnu` a `x86_64-pc-windows-gnu`, linker
`x86_64-w64-mingw32-gcc` (balíček `gcc-mingw-w64-x86-64`, mingw-w64 nejméně 13, tj. Ubuntu 26.04;
s mingw-w64 11 z Ubuntu 24.04 sestavená binárka na Windows hned po spuštění
spadla), `zip`, `nsis`
a na Linuxu systémové knihovny pro okno (X11/Wayland/GL). Verze pro macOS se
staví jen na Macu nebo v CI (`make macos`); kód pro macOS jde na Linuxu
zkontrolovat přes `make check-macos`. Přesný postup
instalace na čistém Ubuntu je v `.github/workflows/release.yml`.

Verze knihoven zamyká `Cargo.lock`. Licence, které smějí mít, určuje
`.cargo/deny.toml` a hlídá je CI (`cargo deny check licenses`): nic, co by
vyžadovalo zveřejnit kód appky.

## Linux v balíčku a prototyp

QEMU pro Windows a obraz Linuxu do balíčku stáhne a sestaví `make prebuilt`
(`package/prebuild.sh`). Spusť ho před `make dev` nebo `make windows-dev`; výsledek v `dist/prebuilt/`
stačí obnovit po změně v `package/vm/`. Obraz staví `package/vm/build.sh` na
Linuxu bez práv správce z balíčků Debianu (seznam `package/vm/debian-packages`)
zamčených v `package/image-debian.lock` (vydání, čas snímku
`snapshot.debian.org`, u každého balíčku verze a SHA-256 pro oba procesory):
základ složí `mmdebstrap` (varianta `minbase`, režim bez práv správce),
skripty balíčků proběhnou v emulovaném Linuxu cílového procesoru a výsledek
se zabalí do `squashfs`. Pomocné nástroje sestavení (emulátor, `mksquashfs`,
`qemu-img`) bere z balíčků Alpine. `uv` je binárka z vydání `astral-sh/uv`
zamčená v `package/uv.lock`. Sestavení jednoho procesoru trvá asi 9 minut
(x86_64), resp. 16 minut (aarch64). Liší-li se nainstalované balíčky od
zámku, sestavení skončí chybou. QEMU pro Windows skládá `package/vm/qemu-windows.sh` z balíčků MSYS2
(`repo.msys2.org`) zamčených v `package/qemu-msys2.lock` i se SHA-256; přibalí
jen knihovny, které emulátor a `qemu-img` načítají. Zámek se mění jen vědomě,
příkazem `make update-locks`.

QEMU pro Ubuntu skládá `package/vm/alpine.py` z balíčků Alpine zamčených
v `package/qemu-alpine.lock`; stahuje je `package/prepare.sh`. Zámky obnovuje
jen `make update-locks` ([postup](operations.md#obnova-zámků-balíčků)).

`tests/linux.rs` zkouší příkazy na skutečném emulátoru. V CI nic nedělá; pustí
se s proměnnou `BOXMYBOT_VM`, která vede na složku s obrazem a podsložkou `qemu`.
Tu po `make prebuilt` připraví `sh scripts/test_vm.sh <složka>` s týmž QEMU,
jaké je v balíčku pro Ubuntu. Emulátor i v testech spouští sestavená appka
v izolaci (`src/vm_isolation.rs`), potřebuje proto Linux s Landlockem (jádro 6.7+).
Zkouška doplňku Prohlížeč (`browser_addon_installs_works_isolated_and_goes`
v `tests/linux.rs`) instaluje Chromium z repozitáře Debianu, potřebuje proto
internet a proměnnou `BOXMYBOT_ADDONS=1`; v emulaci bez KVM trvá desítky minut.
Bez proměnné nic nezkouší a projde.

Samoopravu (`features/app/repair.md`, kritéria 1 a 2) zkouší `tests/repair.rs`
se stejnými proměnnými `BOXMYBOT_VM` a `BOXMYBOT_ADDONS=1` a s volbou
`--all-features`, která zapne `test-hooks` (příkaz jako root v Linuxu, jen pro
testy). Kritérium 1 spouští jádro jako podproces testu a v náhodném okamžiku
každé operace ho i s emulátorem ukončí `SIGKILL`. Další spuštění musí opravit
bez zásahu. Kritérium 2 poškodí hlavičku `system.qcow2` a samostatně
`/var/lib/dpkg/status`. Bez KVM trvá test řádově hodinu:
`BOXMYBOT_VM=<složka> BOXMYBOT_ADDONS=1 cargo test --all-features --test repair -- --test-threads=1`.

Ukládání hesel na Linuxu zkouší test `keyring_keeps_replaces_and_clears` jen
s proměnnou `BOXMYBOT_KEYRING=1` a běžící odemčenou klíčenkou (Secret Service),
jinak projde bez zkoušky. Smaže všechny položky appky, nepouštějte ho proto
v účtu, kde appku používáte.

`make prototype` sestaví `dist/boxmybot-prototype.zip`: QEMU pro
Windows, obraz Linuxu z balíčků Debianu a program, který ve Windows vyzkouší,
co appka od Linuxu potřebuje, a zapíše výsledek do `vm/report.txt`. Soubory si
před zkouškou zkopíruje do místních dat uživatele a po ní je smaže. Do
balíčku appky se nedostane.

## Obsah balíčku

Prohlížeč v balíčku není: je to doplněk, který si Linux uživatele stáhne
z repozitáře Debianu až na žádost (`src/addons.rs`, skripty
`package/vm/rootfs/usr/lib/boxmybot/system-apt`, `browser-run`
a `addon-check-browser`). Obraz Linuxu se staví bez dokumentace, manuálových
stránek a mezipaměti balíčků (`package/vm/debian.py assemble`). Obsah hotových
balíčků verze z `Cargo.toml` v `dist/` zkontroluje
`tests/test_package_content.py` (součást `make check`): žádné Chromium, ladicí
symboly ani zbytky sestavení. Licence `uv` jsou v `package/uv/` a balíček je
nese v `licenses/uv/`.

## Verze pro Mac

Verze pro Mac se vydává spolu s ostatními (`MACOS := 1` v `Makefile`;
`.dmg` staví `release.yml` na Macu z GitHub Actions). Obraz Linuxu pro
procesor Apple staví `make prebuilt` na Linuxu spolu s obrazem pro Windows
(`dist/prebuilt/vm-aarch64`, řádky `aarch64` v `package/image-debian.lock`).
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

## Doba instalace doplňku

Kritérium: instalace Prohlížeče ve Windows trvá nejvýš 300 s (`addons/R2`,
`spec/features/app/addons.md`, akceptační kritérium 9). Měří ji test
`tests/addon_timing.rs`. Je to měření, ne kontrola: spustí Linux z obrazu
balíčku a pro každý režim zápisu systémového disku (s vyprazdňováním,
bez vyprazdňování, bez vyprazdňování a bez `discard`) změří skutečnou
instalaci a odebrání Chromia (`system_apt install` a `purge`).

```sh
cargo test --no-run --release --target x86_64-pc-windows-gnu --features test-hooks --test addon_timing
```

Ve Windows se spouští na ploše přihlášeného uživatele (pod účtem SYSTEM
QEMU v AppContaineru nenaběhne). Složka obrazu musí patřit tomuto uživateli:

```powershell
$env:BOXMYBOT_TIMING='1'; $env:BOXMYBOT_VM='<složka vm z balíčku>'; .\addon_timing.exe --nocapture
```

`BOXMYBOT_TEST_TCG=1` vynutí softwarový režim (TCG) i na počítači s WHPX,
bez restartu a beze změny Windows; funguje jen v sestavení s `test-hooks`.

### Výsledky 30. 12. 2026 (verze 0.3.0, sekundy)

| Počítač | Režim | Start Linuxu | Instalace s vyprazdňováním | Instalace bez vyprazdňování | Odebrání s / bez vyprazdňování |
| --- | --- | --- | --- | --- | --- |
| Vnořený virtuál Windows 11, 2 jádra, ~0,7 GB volné paměti | TCG (WHPX ve virtuálu není) | 45–410 | 620 | 456 | 256 / 215 |
| Skutečný počítač, Pentium G4560 (4 vlákna), Windows 11 | WHPX | 13 | 119 | 39 | 37 / 7 |
| Týž počítač | TCG (vynucený) | 17 | 235 | 193 | 89 / 65 |

Appka instaluje bez vyprazdňování. Bez `discard` (36 s s WHPX) je výsledek
stejný jako s ním, takže `discard` dobu nezvyšuje.

### Závěr

- Na skutečném počítači, i slabém, kritérium platí v obou režimech: s WHPX
  asi 40 s, v softwarovém režimu asi 190 s.
- Ve vnořeném virtuálu bez WHPX kritérium splnit nejde a žádná úprava appky
  na tom nic nezmění. Pomalé je samo vykonávání instrukcí: i start Linuxu tam
  trvá až 410 s proti 17 s v softwarovém režimu na skutečném počítači.
  Tento virtuál proto pro měření doby instalace nevypovídá; slouží jen
  k ověření funkčnosti.
- Vyprazdňování zápisu stojí ve WHPX trojnásobek doby instalace, proto
  appka instaluje bez něj (`addons.md` §Instalace).
- Referenční stroj podle specifikace je skutečný počítač s Windows (ne
  vnořený virtuál) s nejméně 4 vlákny a 4 GB RAM, měřený s WHPX i bez něj;
  limit platí jen pro instalaci. Počítač výše tyto podmínky splňuje.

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
(Actions → Web → Run workflow). Bere vždy nejnovější zveřejněné vydání, nikdy předběžné (kandidáta).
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

Před vydáním se program zkouší jako lokální kandidát z `make dev`
a `make windows-dev`. Instalace se pak zkouší na kandidátovi na GitHubu:
člověk pushne tag `v<verze>-rc.<n>` (`<n>` od 1) a `release.yml` postaví
a podepíše vše jako pro vydání, ale nechá to jako koncept předběžného
vydání, který se nikdy nezveřejní, nenabídne jako aktualizace ani neukáže
na webu; stáhne se `gh release download v<verze>-rc.<n>`. Opravy jdou dalším
`<n>`, koncepty kandidátů se po vydání smažou.

Vydání je commit v `main`, který prošel CI, se zvýšenou `version`
v `Cargo.toml`. `release.yml` porovná balíčky s posledním zveřejněným
vydáním (`scripts/check_package_size.py`, místně `make check-size` nad
balíčky staženými z kandidáta do `dist/`) a selže, narostl-li některý
o více než 10 %. Takový růst schvaluje jen člověk
z NašíApky záznamem v `package/size-approvals.yaml` (verze, balíček, nejvyšší
velikost v bajtech a důvod); stejnou kontrolu dělá `release.yml`, který také
vloží do popisu vydání tabulku velikostí balíčků.

Na GitHubu běží při změně v `main` a u pull requestu jen kontroly
(`ci.yml`), balíčky se tam nestaví. Po pushnutí tagu `v<verze>` postaví
`release.yml` v souběžných úlohách balíčky všech zapnutých platforem, podepíše popis vydání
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
