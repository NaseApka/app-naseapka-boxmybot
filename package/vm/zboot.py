"""zboot.py <vmlinuz> <Image>: the uncompressed arm64 kernel from an EFI zboot
file of Alpine (Linux drivers/firmware/efi/libstub/zboot-header.S), as
Virtualization.framework starts it."""

import gzip
import sys

data = open(sys.argv[1], "rb").read()
if data[4:8] != b"zimg":
    sys.exit(f"{sys.argv[1]} is not an EFI zboot kernel")
offset = int.from_bytes(data[8:12], "little")
size = int.from_bytes(data[12:16], "little")
method = data[24:32].rstrip(b"\0").decode()
if method != "gzip":
    sys.exit(f"{sys.argv[1]}: unsupported compression {method}")
image = gzip.decompress(data[offset : offset + size])
# Magic of an arm64 Image (Documentation/arch/arm64/booting.rst).
if image[56:60] != b"ARM\x64":
    sys.exit(f"{sys.argv[1]}: the payload is not an arm64 Image")
open(sys.argv[2], "wb").write(image)
