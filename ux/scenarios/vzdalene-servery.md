# Vzdálené servery

## S1 Přidání serveru a Vyzkoušet připojení
Pokrývá: remote/R2, remote/R3, remote/R6, ui/R3
1. V detailu projektu otevřu kartu Vzdálené servery a přidám server (název, protokol, server, port, uživatel, heslo, složka).
2. Porovnám formulář s vizualizací ve `vis/`.
3. Kliknu Vyzkoušet připojení se špatným heslem, s nedostupným serverem a s neexistující složkou.

Očekávám: na výběr jen SFTP a FTPS (žádné nešifrované FTP); heslo skryté; každá chyba česky rozlišená (přihlášení, nedostupnost, otisk, složka) s radou, co dělat; nastavení platí až po potvrzení.

## S2 Klíč a otisk serveru
Pokrývá: remote/R4
1. U SFTP zvolím přihlášení klíčem a nechám appku klíč vytvořit.
2. Zkopíruju veřejnou část.
3. Připojím se k serveru s neznámým otiskem; vložím víc otisků najednou.

Očekávám: veřejná část jde zkopírovat jedním kliknutím; neznámý otisk zastaví a čeká na potvrzení v okně; víc otisků jde uložit.

## S3 Oprávnění agenta
Pokrývá: remote/R5
1. Projdu volby jen číst / číst a nahrávat / i mazat.

Očekávám: výchozí „číst a nahrávat“; okno upozorní, že nahrání může přepsat existující soubor; u mazání zřetelné varování.
