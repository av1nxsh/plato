#! /bin/sh

DEST=com.kobo.mtk.bluedroid
ADAPTER=/org/bluez/hci0

# Power off the Bluetooth adapter.
dbus-send --system --dest=$DEST --print-reply $ADAPTER \
    org.freedesktop.DBus.Properties.Set \
    string:org.bluez.Adapter1 string:Powered variant:boolean:false \
    > /dev/null 2>&1
