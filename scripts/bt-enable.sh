#! /bin/sh

DEST=com.kobo.mtk.bluedroid
ADAPTER=/org/bluez/hci0

# Power on the Bluetooth adapter.
dbus-send --system --dest=$DEST --print-reply $ADAPTER \
    org.freedesktop.DBus.Properties.Set \
    string:org.bluez.Adapter1 string:Powered variant:boolean:true \
    > /dev/null 2>&1

# If a device address was provided, connect to it.
if [ -n "$1" ]; then
    ADDR=$(echo "$1" | sed 's/:/_/g')
    DEV=$ADAPTER/dev_$ADDR

    dbus-send --system --dest=$DEST --print-reply $DEV \
        org.freedesktop.DBus.Properties.Set \
        string:org.bluez.Device1 string:Trusted variant:boolean:true \
        > /dev/null 2>&1

    dbus-send --system --dest=$DEST --print-reply --reply-timeout=10000 $DEV \
        org.bluez.Device1.Connect \
        > /dev/null 2>&1
fi
