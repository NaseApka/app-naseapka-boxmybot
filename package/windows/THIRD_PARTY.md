# Cizí programy v balíčku

## QEMU (`vm/qemu/`)

Emulátor, ve kterém běží Linux. Licence GPL 2, texty jsou v `vm/qemu/COPYING`
a `vm/qemu/COPYING.LIB`.

- Verze: 11.1.0, sestavení pro Windows z 11. 8. 2026
- Převzato z: https://qemu.weilnetz.de/w64/2026/qemu-w64-setup-20260811.exe
- Zdrojový kód QEMU: https://github.com/qemu/qemu

## Alpine Linux (`vm/kernel`, `vm/initramfs`, `vm/linux.img`)

Systém, ve kterém se spouštějí příkazy. Je složený z balíčků distribuce
Alpine Linux 3.25 (https://alpinelinux.org), každý má vlastní licenci.
Seznam balíčků s verzemi je v `vm/packages.lock`.
