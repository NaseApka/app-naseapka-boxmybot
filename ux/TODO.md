# 1. 1. 2027 16:06 – Linux 0.3.4 hotový, čeká se na 0.3.5 pro Windows

- Linux (ubuntu) 0.3.4 z Release: aktualizace S1 (s výhradou, dotaz nejde ověřit z 0.1.1), odinstalace S3 k1–2, instalace S1, S8 prošly, posláno vedoucímu (1f94f61300e8).
- Zbývá: Windows po buildu 0.3.5 (U-168) – aktualizace S1, odinstalace S1 (volba Smazat i data), instalace S1, S8; na 0.3.5 ověřit i dotaz na běžící příkaz při aktualizaci z 0.3.4. windows11 neresetovat (crash dumpy).
- Linuxové balíčky 0.1.1 a 0.3.4 z Release jsou v /workspace/.drop/rel/ (inst011.sh = install.sh přesměrovaný na v0.1.1). Agent: /workspace/.drop/ub/agent.py.

# Přerušeno 1. 1. 2027 16:30 na pokyn člověka – test vydané 0.3.4 (pokyny dc44375bb5ec, 43ce589fafb6: Windows a Linux paralelně)

## Hotové
- Windows aktualizace S1 (0.1.1 → 0.3.4 z appky): nález U-168 (blokující). Binárka 0.3.4 z GitHub Release padá hned po startu (0xc0000005), lokální dist běží. Odesláno implementátorovi (3e9cff4bb32e, čeká na vedoucího) i vedoucímu (8028d05000cc). 0.1.1 se před aktualizací neptala na 2 běžící příkazy na pozadí a spojení agenta skončilo bez app_updating. To je chování staré verze, nehlášeno.
- Windows odinstalace S1 (odinstalátor 0.3.4): chybí stránka s volbou „Smazat i moje data“. Úklid skončil chybou -1073741819 (= pád z U-168), pak „Ano“. Poslední stránka je v pořádku (připomenutí Claude/Codex), procesy neběží, složky projektů zůstaly. Výsledek „nález U-168“, chybějící volbu po opravě U-168 ověřit znovu (nejspíš je to týž pád).

## Rozpracované / zbývá
- Windows: vm_reset, čistá instalace 0.3.4 ze setup.exe z Release (C:\cml\boxmybot\rel\ po resetu zmizí – nahrát znovu z /workspace/.drop/rel/) = instalace-a-start S1, S8. Čekám pád U-168, do opravy nemá smysl.
- Linux (ubuntu): podagent zastaven hned na začátku (psal skript agenta, ubuntu nejspíš po resetu). Zbývá celé: stáhnout linuxové tar.xz 0.1.1 a 0.3.4 z GitHub Release, aktualizace S1, odinstalace S1, instalace-a-start S1, S8.
- Ve windows11: C:\Users\cml\cml (skript agenta, lad, d, g), C:\cml\boxmybot\win a dist – smaže vm_reset. Token v /workspace/.drop/win/q.jsonl je dočasný.

# Přerušeno 1. 1. 2027 na pokyn vedoucího (hned po zadání) – test vydané 0.3.4

- Zadání vedoucího: aktualizace S1 (z 0.1.1, Zrušit, pak potvrdit), odinstalace S1, čistá instalace 0.3.4 = instalace-a-start S1 a S8; Windows, pak Linux (ubuntu), paralelně dle zdrojů; výsledek hlásit po každém scénáři. Instalátory jen z GitHub Release (/workspace/.drop/rel/, VM C:\cml\boxmybot\rel\), builds/rc/v0.3.4 a generaci builds-81e3989d neřešit.
- Nic z toho ještě nezačato; stav VM beze změny proti záznamu níže.

# Přerušeno 1. 1. 2027 15:37 na pokyn člověka – test vydané 0.3.4, navázat odsud

- Virtuál windows11 už jde (reset OK), ale má jen 4 GB paměti (dřív 6 GB); instalátor to hlásí. Požadavky na prostředí 1d6ce9f9c975, 5eaa9061b80e zkontrolovat a uzavřít (ubuntu neověřen).
- builds/rc/v0.3.4 je useknuté (tar.xz, setup.exe, zip menší než release.json) – nahlášeno vedoucímu (afd43b2dbf05). Správné instalátory 0.1.1 a 0.3.4 z GitHub Release jsou v /workspace/.drop/rel/ a ve windows11 v C:\cml\boxmybot\rel\.
- Windows: po resetu nainstalována 0.1.1 (snapshot obsahuje stará data appky – 5 projektů, agenti Claude/claude-code). Appka nabízí „Je k dispozici verze 0.3.4 / Aktualizovat“. Appka ukončena, virtuál uvolněn.
- Chybí skript agenta (C:\Users\cml\cml neexistuje) – pro aktualizace S1 ho znovu napsat přes boxmybot-connect.exe v C:\Users\cml\AppData\Local\Programs\BoxMyBot.
- Další krok: agent s příkazem na pozadí → aktualizace S1 (Zrušit, pak potvrdit), odinstalace S1, čistá instalace 0.3.4 (instalace S1, S8), pak Linux na ubuntu. Odhad ~2 h.

# Přerušeno 31. 12. 2026 večer – test vydané 0.3.4 (pokyn 545dbad717f7)

## Hotové
- rc.16: U-164–U-167 ověřeny opravené na Linuxu, výsledek poslán vedoucímu (8023e6aec3bf). Windows U-166 a addons/R3 neověřeny (nabídnuto vedoucímu).
- 0.3.4 instalace-a-start S8, velikosti z GitHub Release v0.3.4: prošlo (Linux tar.xz 189 MB, setup.exe 231 MB, zip 231 MB). Průběžně posláno vedoucímu (76cbba1fad28).

## Rozpracované
- Blokováno: oba virtuály (windows11, ubuntu) nejdou spustit ani resetovat – na hostiteli chybí /mnt/data. Požadavky 1d6ce9f9c975, 5eaa9061b80e.
- Generace builds-5272f6dc, builds-a2864396, builds-1748ec95, builds-0eaf0674 (0.3.1–0.3.4 dist) nepotvrzené – potvrdit po testu 0.3.4.

## Další krok
Až budou virtuály: Windows – vm_reset, nainstalovat 0.1.1 (setup.exe z Release v0.1.1), aktualizace S1 na 0.3.4 (i s agentem), odinstalace S1, pak čistá instalace 0.3.4 = instalace-a-start S1 + S8 (Zkontrolovat, že vše funguje). Linux totéž přes tar.xz/install.sh (ubuntu reset ztratí stav gh-test1). Výsledky po řádcích vedoucímu, nálezy implementátorovi. Uzavřít požadavky na prostředí. macOS se nedělá.
Pozor: po vm_put na Linux opravit práva (chown test, chmod +x binárky a vm/qemu).

# Přerušeno 31. 12. 2026 10:37 (aktualizováno 11:10) – navázat odsud (rc.15)

## Hotové
- rc.15 lokální průchod podle pokynů vedoucího (1b27d72cbcaa, 5b6cd87cf4e1, 48e5ff9d8f98) hotový kromě dvou scénářů níže; výsledky poslány vedoucímu (d5ba485e110e, cd29598534a3, 254c5189ca7a, bb7d9f44ff0c – čekají na schválení člověkem).
- Ověřeno: U-157, U-158, U-159, U-160, U-161, U-162 (Linux i Windows). U-156 nejde vyvolat. U-163 odložený B-34. Nový U-164 (0 MB) odeslán implementátorovi (99cb88fdd664), o odložení rozhoduje člověk.
- Prošlo: samooprava S4, S8, S5 (bez kroku poškozený doplněk – agent není root), doplnky S4, S9, instalace-a-start S2, S6, diagnostika S1.
- Scénáře s krátkým časovým překryvem vyřazeny, pravidlo v pokyny.md. Všechny generace do rc.15 ackovány.

## Rozpracované
- profily S7 k3 hotovo 11:25 (prošlo; nálezy U-165–U-167 odeslány).

## Další krok
S3a hotovo a posláno (32ea974b7b9d, 11:10). Dál profily S7 k3; výsledek po řádcích vedoucímu vydání. Pak čekat na kandidáta z GitHubu (instalace S1, S3, S7, S8, aktualizace S1, S3, odinstalace S1–S4, jazyky S4, samooprava S3, S7, doplnky S7 k2, macOS).
Pozor: Windows – nikdy Stop-Process qemu* (zabije guest agenta), jen qemu-system*. vm_reset windows11 blokuje libvirt i pro ubuntu (~4 min).

Trvalé pokyny člověka jsou v pokyny.md – číst před každým testem.

## Přerušeno 27. 12. – přetest 0.3.0 na pokyn vedoucího vydání
- Hotové: U-119, U-120, U-121, U-122, U-123, U-124 ověřeny opravené (Linux dist 02:06, Windows dist 02:59); GitHub S1–S4, S5 kroky 1–2, doplnky S9 prošly. Výsledek poslán vedoucímu vydání (e1122ae358c9). U-126 = rozhodnutí specifikace (AppContainer), u editora specifikace. U-125 schválený (panel debc82700560), zatím neodeslaný. Generace builds-* potvrzeny až po builds-9b4fca58 (jen experimenty implementátora k U-126/R17, nic k testu).
- Rozpracované: profily S7 (Ubuntu), GitHub S5 krok 3 = obnova zálohy na čistém počítači. Ve virtuálu ubuntu je připojený účet SampleNaseApka, projekt gh-test1, repo SampleNaseApka/gh-test1 existuje; klíčenka „Login“, heslo test. Oba virtuály uvolněné, Windows bez WHPX.
- Další krok: projít profily S7 a obnovu zálohy na Ubuntu; pak poslat U-125 (+ případné nové) implementátorovi jedním blokem, výsledek doplnit vedoucímu vydání; úklid – odpojit GitHub v ubuntu, repo gh-test1 smazat ručně na GitHubu, vm_release; potvrdit generace user_changelog-*.
- Nabídnuto člověku (bez odpovědi): projít pokus experiment/NAVOD.txt ve Windows s WHPX; nezávisle změřit R17 ve Windows.

## 0.3.0 – pokyn vedoucího vydání 6fcc26d0f29b

Hotovo 30. 12. odpoledne (posláno): detail S1 (U-153 stažen – omyl), S3, S7, S8; soubory S1, S3 (bez přejmenování složky B), S4. Hotovo i: zadosti (bez S2), sablony S1–S5, doplnky S1, S5 (bez doplňku), S6. Dál: doplnky S2, S3, S5 s doplňkem, S7–S9 na ubuntu (internet); github, profily S7/3, instalace, aktualizace S4, uzavreni S4 (ubuntu), pak Windows.
U-154 přidat do bloku nálezů pro implementátora. Zadosti hotové (kromě S2 – Windows, systémové upozornění a ikona – ubuntu). (30. 12.), výsledky posílat průběžně po oblastech
- rc.9 (30. 12. 17:26/17:31): HOTOVO a posláno: Windows aktualizace S2, R17/U-144 ověřen, doplnky S4/U-146 ověřen, U-145 neopraveno (609 s); Ubuntu samooprava S1 (U-155 nový, poslán), S2 prošlo (poslat), upozornění ubuntu OK. Ubuntu agent: /home/test/cml/ub/a.sh (stdin jsonl, TOK = token gh-test1 v tok), kill -9 přes pgrep -x boxmybot + pgrep -f qemu-system-x86 v jednom for (vm_run vrátí -1, ověřit pgrep). Hotovo i: samooprava S6 (posláno); doplnky S5 s doplňkem prošlo (Ubuntu 18:48, všech 7 kroků OK, neposláno – přidat do další zprávy). Ubuntu rozbalený balíček nemá v Nastavení „Repair app…“ ani „Uninstall BoxMyBot“ (Windows rozbalený „Opravit appku…“ má) – ověřit u vedoucího vydání, zda záměr; S7 proto ve Windows. Dál Ubuntu: samooprava S4, S5, S8, doplnky S2,S3,S5 s doplňkem,S7–S9, sablony S14, profily S7/3, github bez GitHubu, instalace S2/S4–S6, aktualizace S4, uzavreni S4; Windows: S3a, samooprava, jen-Windows seznam, zámek složky. Dál Windows doplnky S4 (U-146), S3a, samooprava S1–S8, jen-Windows seznam, zámek složky; Linux rc.9 nasazen na ubuntu (/home/test/cml/boxmybot, běží). Windows: agent C:/Users/cml/cml/win/wagent.ps1 (-In jsonl -Out), token web116 v o1.txt; rc.8 záloha C:/Users/cml/cml/rc8-old. Nálezy U-147…U-154 odeslány (a2b0cfa49ca3).
- Po ohlášení rc.9: aktualizace S2 (U-143, U-144), doplnky S4 (U-145, U-146), samooprava S1–S8 – Linux i Windows.
- Hotovo (posláno vedoucímu vydání): jazyky S1 (U-147), S2; uzavreni S1, S2 prošly, S3 U-148, S4 zbývá na ubuntu (PyPI). Nálezy k odeslání implementátorovi na konci: U-125, U-147, U-148, U-149 (ověřit), U-151, U-152.
- Kontejner: appka běží v ui-shot (HOME=scratchpad/h-cs), agent scratchpad/tools/agent.py + c.sh (fronta q.txt, výstup out.log; agent spadl – před dalším použitím spustit znovu).
- Neprojito (smí se už teď): aktualizace S4; detail S1, S3, S7, S8; doplnky S1–S3, S5–S9; github „Změna a verze bez GitHubu“; instalace-a-start S2, S3a, S4–S6; jazyky S1, S2; profily S7 krok 3; sablony S1–S5, S14; soubory S1, S3, S4; uzavreni S1, S2, S4; zadosti S1 a nečíslované; vzdalene S1–S3 (není testovací server – napsat).
- Jen Windows: hlavni-okno, nastaveni, zaznamy, zastavit-praci, jazyky S3, detail S2/S5/S6, soubory S2, uzavreni S3, zadosti S2.
- Ne teď: instalace S1, S3, S7, S8, jazyky S4, aktualizace S1, S3, odinstalace S1–S4. macOS přeskočen.
- Changelog user_changelog-2e818c26 (rychlejší instalace doplňku): Ubuntu ověřeno 30. 12. 13:55 – dist 13:44, Prohlížeč 61 s (dříve 177 s), odinstalace 20 s, stav i velikost 894 MB OK. Windows čeká na rc.9 (windows dist 09:50 změnu nemá) – pak ack. V logu při odinstalaci warn addon_start_refused addons/already_running (bez dopadu v UI, sledovat).
- Ubuntu: nový dist nasazen do /home/test/cml/boxmybot (po vm_put opravit práva: chown test, chmod 755 binárky a vm/qemu), appka běží s Prohlížečem.
- Dist 14:20 UTC (po U-150): U-150 ověřeno; původní znění samoopravy v changelogu vráceno implementátorovi (ec31ad34d5da). ui/R17 Linux: funguje (dev dist 14:24 UTC, zpoždění 60 s) – U-151, U-152; Windows čeká na rc.9. Generace builds-b7a3b6ab, user_changelog-3550154d (+ případné další) nepotvrzeny do rc.9. U-149 ověřit znovu před odesláním.
- Spustit při: opravy od implementátora (6f7cd6949f73) zapsány do všech 17 scénářů.

## 0.3.0-rc.8 (pokyny 64e92bdb4287, e1d8968a87d3) – přerušeno 30. 12. na žádost člověka
- Další krok: na ubuntu profily S7 krok 3 (záloha profilu bez sítě), pak šablony S14 (kontejner + ubuntu), pak ostatní doplňky; nakonec výsledek vedoucímu vydání.
- Stav prostředí: windows11 vzalo cml implementátorovi (30. 12.) – před přetestem ověřit, co na něm zůstalo (appka, site\, skripty); dříve Prohlížeč „nainstalovaný“ po selhané odinstalaci (U-146), Linux běží; ubuntu Prohlížeč nainstalovaný, okno otevřené; kontejner appka běží.
- Obraz c3c65a43 nasazen: kontejner, windows11, ubuntu (/home/test/cml/boxmybot).
- Ověřeno: U-138, U-139 (Win), U-140, U-141; U-142 uzavřen (limit šablony v60). Prohlížeč Ubuntu 177 s / odinstalace 31 s OK.
- Nové U-143–U-146 poslány implementátorovi (8d0439a76420); průběžný výsledek vedoucímu vydání (809fa604b336).
- Plný průchod hotový: Linux hlavní okno, nastavení, záznamy, diagnostika, zastavit práci, uzavření S3, jazyky S3, žádosti S2, soubory S2, detail S2/S5/S6; Windows detail S4, web S1–S5, diagnostika.
- Zbývá: profily S7 krok 3, šablony S14 (ubuntu volný; GitHub účet přes test_account), doplňky ostatní; po opravě U-143–U-146 přetest ve Windows. Aktualizace S1/S3 a odinstalace appky: chybí instalátor 0.3.0. macOS neověřen.
- Úklid: windows11 C:/Users/cml/cml/site + pomocné skripty; GitHub repo boxmybot-tpl-test a token; vm_release.

## 0.3.0-rc.6 – plný průchod (pokyn f91e67ea76ae), přerušeno 30. 12. 05:15
- Ohlášeno vedoucímu vydání průběžně (c6153fb933bb); nálezy U-130–U-136 poslány implementátorovi (9bc2e2efb912); U-125–U-129 ověřeny.
- 30. 12. 05:45: U-134, U-135 ověřeny opravené (dist 05:38). U-133 (Channel send error) zatím neověřen – vyvolat Raise and restart u prohlížeče projektu.
- Zbývá: S6 (aktuální dokumentace), S7 krok 3, S14 sync dvou počítačů, ostatní oblasti scénářů Linux+Windows (vč. tmavého režimu, 1920×1080), ověřit U-116, U-117.
- Úklid: smazat repo SampleNaseApka/boxmybot-tpl-test a token boxmybot-ux-test na GitHubu; ve windows11 C:/Users/cml/cml a C:/cml/bmb-win-rc6.zip.
- Testovací obnovovací kód zálohy: (vytvořen 30. 12. v Nastavení → Výměna ztraceného kódu; hodnota se nezapisuje, při dalším testu vytvořit nový). Šablony: scratchpad/tpl + tools/mk.py; agent Linux tools/agent.py+call.sh, Windows C:/Users/cml/cml/wagent.ps1.
- Nepotvrzené generace user_changelog-* – potvrdit po průchodu.

## 0.3.0-rc.9 – samooprava (pokyn 3613582bb5af)
- Scénář scenarios/samooprava.md S1–S8 připraven, řádky „Spustit při“ ověřené implementátorem (52fee0f1998c).
- Dist 30. 12. 14:19 (builds-70f36242, image-id a2b80d67…) už obsahuje samoopravu, ale implementátor na ní ještě pracuje (pokyn člověka 30. 12.) – netestovat, generace builds-bd8e1e7f, builds-70f36242 a builds-f45019c1 nepotvrzovat; projít S1–S8, až implementátor ohlásí hotovo.

## Blokované
- 30. 12.: virtuál ubuntu už běží (hostname ubuntu-test); požadavek bf4e8a25b373 uzavřen.
- Testovací účet GitHubu už je (`test_account` id github). Šablony: chybí testovací zip. Vzdálený server: chybí testovací server.
- macOS: bez Macu.

## Pozor
- Windows: NIKDY `Stop-Process qemu*` – zabije i qemu-ga (guest agenta); zabíjet jen qemu-system*. Zástupce „Restartovat QEMU agenta“ na ploše agenta nenahodí.
- Před startem appky na Linuxu `pgrep -af boxmybot`, staré jádro ukončit `boxmybot --quit`.
- vm_run bez desktop=true běží jako SYSTEM; soubory z vm_put do C:\cml patří SYSTEM – kopírovat jako uživatel.
- Česká klávesnice ve VM komolí vm_type (`_` → `%`, číslice horní řady) – zadávat klikáním nebo skriptem.
- Agenta nahrazuje skript přes `boxmybot-connect`; po `initialize` poslat `notifications/initialized`.
- vm_click občas ztratí klik – klikat skriptem (SetCursorPos, 300 ms, stisk, 90 ms, puštění); velikost okna MoveWindow přes EnumWindows.
- Virtuál ubuntu zapíná člověk v UI hubu; appky spouštět přes gtk-launch.
- ui-shot `--keep --keyring-dir <cesta>` pro trvalou klíčenku; ověření U-82 čeká na tok s tajemstvím (požadavek a6e0aea25bfd).
