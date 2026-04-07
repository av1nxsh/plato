#! /bin/sh

DEST=com.kobo.mtk.bluedroid
ADAPTER=/org/bluez/hci0
LOGFILE="/mnt/onboard/.adds/plato/bt.log"

log() {
    echo "[$(date '+%Y-%m-%dT%H:%M:%S')] [$1] bt-scan: $2" >> "$LOGFILE" 2>/dev/null
}

log "INFO" "Starting Bluetooth discovery"

# Start discovery.
dbus-send --system --dest=$DEST --print-reply $ADAPTER \
    org.bluez.Adapter1.StartDiscovery > /dev/null 2>&1
RC=$?
if [ $RC -ne 0 ]; then
    log "ERROR" "StartDiscovery failed (exit code $RC)"
fi

# Wait for devices to appear.
sleep 8

# Stop discovery.
dbus-send --system --dest=$DEST --print-reply $ADAPTER \
    org.bluez.Adapter1.StopDiscovery > /dev/null 2>&1
RC=$?
if [ $RC -ne 0 ]; then
    log "WARN" "StopDiscovery failed (exit code $RC)"
fi

log "INFO" "Discovery stopped, enumerating devices"

# List discovered device nodes.
NODES=$(dbus-send --system --dest=$DEST --print-reply $ADAPTER \
    org.freedesktop.DBus.Introspectable.Introspect 2>/dev/null \
    | grep '<node name="dev_' | sed 's/.*name="\(dev_[^"]*\)".*/\1/')

DEVICE_COUNT=0
for node in $NODES; do
    NAME=$(dbus-send --system --dest=$DEST --print-reply $ADAPTER/$node \
        org.freedesktop.DBus.Properties.Get \
        string:org.bluez.Device1 string:Name 2>/dev/null \
        | grep 'variant' | sed 's/.*string "\(.*\)"/\1/')

    ADDR=$(echo "$node" | sed 's/^dev_//;s/_/:/g')

    # Only list devices with a name.
    if [ -n "$NAME" ]; then
        log "DEBUG" "Found device: $ADDR ($NAME)"
        printf "%s\t%s\n" "$ADDR" "$NAME"
        DEVICE_COUNT=$((DEVICE_COUNT + 1))
    fi
done

log "INFO" "Scan complete: $DEVICE_COUNT device(s) found"
