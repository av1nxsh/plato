#! /bin/sh

DEST=com.kobo.mtk.bluedroid
ADAPTER=/org/bluez/hci0
LOGFILE="/mnt/onboard/.adds/plato/bt.log"

log() {
    echo "[$(date '+%Y-%m-%dT%H:%M:%S')] [$1] bt-enable: $2" >> "$LOGFILE" 2>/dev/null
}

log "INFO" "Powering on Bluetooth adapter"

# Power on the Bluetooth adapter.
dbus-send --system --dest=$DEST --print-reply $ADAPTER \
    org.freedesktop.DBus.Properties.Set \
    string:org.bluez.Adapter1 string:Powered variant:boolean:true \
    > /dev/null 2>&1
RC=$?
if [ $RC -ne 0 ]; then
    log "ERROR" "Failed to power on adapter (exit code $RC)"
else
    log "INFO" "Adapter powered on successfully"
fi

# If a device address was provided, connect to it.
if [ -n "$1" ]; then
    ADDR=$(echo "$1" | sed 's/:/_/g')
    DEV=$ADAPTER/dev_$ADDR

    log "INFO" "Trusting device $1"
    dbus-send --system --dest=$DEST --print-reply $DEV \
        org.freedesktop.DBus.Properties.Set \
        string:org.bluez.Device1 string:Trusted variant:boolean:true \
        > /dev/null 2>&1
    RC=$?
    if [ $RC -ne 0 ]; then
        log "WARN" "Trust failed for $1 (exit code $RC)"
    fi

    log "INFO" "Connecting to device $1"
    dbus-send --system --dest=$DEST --print-reply --reply-timeout=10000 $DEV \
        org.bluez.Device1.Connect \
        > /dev/null 2>&1
    RC=$?
    if [ $RC -ne 0 ]; then
        log "ERROR" "Connect failed for $1 (exit code $RC)"
        exit 1
    else
        log "INFO" "Connected to device $1"
    fi
fi
