#!/bin/bash

# Target EFI File Path
EFI_FILE="target/x86_64-unknown-uefi/debug/uefi-gop-mandelbrot.efi"

# OVMF Firmware
OVMF_CODE="/usr/share/OVMF/OVMF_CODE_4M.fd"
OVMF_VARS="/usr/share/OVMF/OVMF_VARS_4M.fd"

# Testing Disk Image
IMG_PATH="/tmp/esp.img"
IMG_SIZE_MB=32

echo "=== Check Required Files ==="
if [ ! -f "$EFI_FILE" ]; then
    echo "EFI file not found!"
    exit 1
fi

if [ ! -f "$OVMF_CODE" ]; then
    echo "OVMF_CODE file not found!"
    exit 1
fi

if [ ! -f "$OVMF_VARS" ]; then
    echo "OVMF_VARS file not found!"
    exit 1
fi

if [ -f "$IMG_PATH" ]; then
    echo "Disk image exists! Deleting..."
    rm -f "$IMG_PATH"
fi

echo "=== Create Disk Image ==="
dd if=/dev/zero of="$IMG_PATH" bs=1M count="$IMG_SIZE_MB" status=progress

echo "=== Format Disk Image ==="
sudo mkfs.vfat "$IMG_PATH"

echo "=== Copy EFI file to Disk Image ==="
mmd -i "$IMG_PATH" ::/EFI
mmd -i "$IMG_PATH" ::/EFI/BOOT
mcopy -i "$IMG_PATH" "$EFI_FILE" ::/EFI/BOOT/BOOTX64.EFI

echo "=== Start QEMU UEFI VM ==="
qemu-system-x86_64 \
    -enable-kvm \
    -m 512 \
    -drive if=pflash,format=raw,readonly=on,file="$OVMF_CODE" \
    -drive if=pflash,format=raw,readonly=on,file="$OVMF_VARS" \
    -drive format=raw,file="$IMG_PATH"

echo "=== Clean up ==="
rm -f "$IMG_PATH"