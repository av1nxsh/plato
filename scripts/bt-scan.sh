#! /bin/sh

DEST=com.kobo.mtk.bluedroid
ADAPTER=/org/bluez/hci0

# Start discovery.
dbus-send --system --dest=$DEST --print-reply $ADAPTER \
    org.bluez.Adapter1.StartDiscovery > /dev/null 2>&1

# Wait for devices to appear.
sleep 8

# Stop discovery.
dbus-send --system --dest=$DEST --print-reply $ADAPTER \
    org.bluez.Adapter1.StopDiscovery > /dev/null 2>&1

# List discovered device nodes.
NODES=$(dbus-send --system --dest=$DEST --print-reply $ADAPTER \
    org.freedesktop.DBus.Introspectable.Introspect 2>/dev/null \
    | grep '<node name="dev_' | sed 's/.*name="\(dev_[^"]*\)".*/\1/')

for node in $NODES; do
    NAME=$(dbus-send --system --dest=$DEST --print-reply $ADAPTER/$node \
        org.freedesktop.DBus.Properties.Get \
        string:org.bluez.Device1 string:Name 2>/dev/null \
        | grep 'variant' | sed 's/.*string "\(.*\)"/\1/')

    ADDR=$(echo "$node" | sed 's/^dev_//;s/_/:/g')

    # Only list devices with a name.
    if [ -n "$NAME" ]; then
        printf "%s\t%s\n" "$ADDR" "$NAME"
    fi
done
