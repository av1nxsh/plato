#! /bin/sh

DEST=com.kobo.mtk.bluedroid
ADAPTER=/org/bluez/hci0
LOGFILE="/mnt/onboard/.adds/plato/bt.log"

log() {
    echo "[$(date '+%Y-%m-%dT%H:%M:%S')] [$1] bt-disable: $2" >> "$LOGFILE" 2>/dev/null
}

log "INFO" "Powering off Bluetooth adapter"

# Power off the Bluetooth adapter.
dbus-send --system --dest=$DEST --print-reply $ADAPTER \
    org.freedesktop.DBus.Properties.Set \
    string:org.bluez.Adapter1 string:Powered variant:boolean:false \
    > /dev/null 2>&1
RC=$?
if [ $RC -ne 0 ]; then
    log "ERROR" "Failed to power off adapter (exit code $RC)"
else
    log "INFO" "Adapter powered off successfully"
fi
