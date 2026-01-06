#!/bin/bash

# Brick Road Hardware Rules Setup
# Defines persistent symlinks for modular hardware "Legos"

set -e

if [ "$EUID" -ne 0 ]; then
  echo "Please run as root"
  exit 1
fi

RULES_FILE="/etc/udev/rules.d/99-brick-road.rules"

echo "Installing Brick Road Udev Rules to $RULES_FILE..."

cat <<EOF > "$RULES_FILE"
# Brick Road Hardware Registry
# These rules create stable symlinks in /dev/brick_road/ for known devices.

# 1. Logitech C925e Webcam
# Vendor: 046d (Logitech), Product: 085b (C925e)
SUBSYSTEM=="video4linux", ATTRS{idVendor}=="046d", ATTRS{idProduct}=="085b", SYMLINK+="brick_road/cam_c925e"

# 2. HLK-LD2410 mmWave Sensor (USB-UART)
# NOTE: Update these IDs if your specific USB adapter differs!
# Common IDs:
# CP210x: 10c4:ea60
# CH340:  1a86:7523
# FTDI:   0403:6001
# Current Default: WCH CH340 (Common on Ali-express modules)
SUBSYSTEM=="tty", ATTRS{idVendor}=="1a86", ATTRS{idProduct}=="7523", SYMLINK+="brick_road/radar_ld2410", MODE="0666"

EOF

echo "Reloading Udev rules..."
udevadm control --reload-rules
udevadm trigger

echo "Done! Check /dev/brick_road/ to see if devices are recognized."
