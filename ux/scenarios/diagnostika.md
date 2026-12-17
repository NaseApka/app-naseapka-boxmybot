# Diagnostika

## S1 Zkontrolovat, že vše funguje
Pokrývá: ui/R5, ui/R10
1. Kliknu Zkontrolovat, že vše funguje a počkám na výsledek.

Očekávám: průběh po krocích (Linux, soubory, příkaz, webový server a prohlížeč, proxy, internet, připojení agenta, otevření v běžném prohlížeči); u chyby česká rada a tlačítko zkopírovat text pro AI; trvání rozumné a je vidět, že se něco děje.

## S9 Krok Běžný prohlížeč čeká na uživatele
Pokrývá: changelog „Kontrola běžného prohlížeče počká na vás“
1. Spustím Zkontrolovat, že vše funguje a u kroku Běžný prohlížeč nic nedělám 60 s.
2. Kliknu na Otevřít zkušební stránku.

Očekávám: krok čeká na mé kliknutí (žádný časový limit předtím), po kliknutí se otevře výchozí prohlížeč se zkušební stránkou a krok do 30 s skončí výsledkem.

## S10 Kontrola po sobě uklidí
Pokrývá: changelog „Kontrola po sobě uklidí“
1. Nechám kontrolu doběhnout a podívám se do složky pro projekty a do seznamu projektů.

Očekávám: nezůstal zkušební projekt ani jeho složka.

## Zavření nedokončené kontroly
Pokrývá: ui/R5, sandbox/R11
1. Spustím kontrolu a u kroku Běžný prohlížeč ji zavřu bez otevření zkušební stránky.
2. Po minutě dám v nabídce ikony Ukončit.

Očekávám: appka se ukončí bez dotazu, protože žádný příkaz agenta neběží.
