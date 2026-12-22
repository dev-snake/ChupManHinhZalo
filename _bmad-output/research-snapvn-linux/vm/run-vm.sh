#!/usr/bin/env bash
# Máy ảo Ubuntu GNOME để thử SnapVN. Chạy trong Ubuntu WSL2 (cần /dev/kvm, WSLg).
# Dùng: run-vm.sh [đường dẫn ISO]   (truyền ISO khi cài hoặc chạy thử live)
# Trong máy ảo, lấy tệp từ ~/snapvn-vm/share: sudo mount -t 9p -o trans=virtio share /mnt
set -euo pipefail
DIR="$HOME/snapvn-vm"
ISO="${1:-}"
mkdir -p "$DIR/share"
[ -f "$DIR/disk.qcow2" ] || qemu-img create -q -f qcow2 "$DIR/disk.qcow2" 40G
[ -f "$DIR/vars.fd" ] || cp /usr/share/OVMF/OVMF_VARS_4M.fd "$DIR/vars.fd"
args=(
  -name snapvn-ubuntu -machine q35,accel=kvm -cpu host -smp 6 -m 6G
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd
  -drive if=pflash,format=raw,file="$DIR/vars.fd"
  -drive file="$DIR/disk.qcow2",if=virtio,format=qcow2
  -device virtio-vga,xres=1920,yres=1200
  -display gtk,zoom-to-fit=off
  -device qemu-xhci -device usb-tablet
  -nic user,model=virtio-net-pci
  -virtfs local,path="$DIR/share",mount_tag=share,security_model=mapped-xattr
  -qmp unix:"$DIR/qmp.sock",server=on,wait=off
)
[ -n "$ISO" ] && args+=(-drive file="$ISO",media=cdrom,readonly=on)
exec qemu-system-x86_64 "${args[@]}"
