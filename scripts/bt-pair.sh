#! /bin/sh

DEST=com.kobo.mtk.bluedroid
ADAPTER=/org/bluez/hci0

if [ -z "$1" ]; then
    echo "Usage: bt-pair.sh <address>"
    exit 1
fi

ADDR=$(echo "$1" | sed 's/:/_/g')
DEV=$ADAPTER/dev_$ADDR

# Trust the device (required before pairing on mtkbtd).
dbus-send --system --dest=$DEST --print-reply $DEV \
    org.freedesktop.DBus.Properties.Set \
    string:org.bluez.Device1 string:Trusted variant:boolean:true \
    > /dev/null 2>&1

# Pair.
dbus-send --system --dest=$DEST --print-reply --reply-timeout=15000 $DEV \
    org.bluez.Device1.Pair > /dev/null 2>&1

# Connect.
dbus-send --system --dest=$DEST --print-reply --reply-timeout=10000 $DEV \
    org.bluez.Device1.Connect > /dev/null 2>&1
