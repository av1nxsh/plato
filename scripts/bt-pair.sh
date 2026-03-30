#! /bin/sh

DEST=com.kobo.mtk.bluedroid
ADAPTER=/org/bluez/hci0
LOGFILE="/mnt/onboard/.adds/plato/bt.log"

log() {
    echo "[$(date '+%Y-%m-%dT%H:%M:%S')] [$1] bt-pair: $2" >> "$LOGFILE" 2>/dev/null
}

if [ -z "$1" ]; then
    log "ERROR" "No address provided"
    echo "Usage: bt-pair.sh <address>"
    exit 1
fi

ADDR=$(echo "$1" | sed 's/:/_/g')
DEV=$ADAPTER/dev_$ADDR

log "INFO" "Starting pairing with device $1"

# Trust the device (required before pairing on mtkbtd).
log "DEBUG" "Trusting device $1"
dbus-send --system --dest=$DEST --print-reply --reply-timeout=10000 $DEV \
    org.freedesktop.DBus.Properties.Set \
    string:org.bluez.Device1 string:Trusted variant:boolean:true \
    > /dev/null 2>&1
RC=$?
if [ $RC -ne 0 ]; then
    log "WARN" "Trust failed for $1 (exit code $RC)"
else
    log "DEBUG" "Device $1 trusted"
fi

# Pair.
log "INFO" "Pairing with device $1"
dbus-send --system --dest=$DEST --print-reply --reply-timeout=15000 $DEV \
    org.bluez.Device1.Pair > /dev/null 2>&1
RC=$?
if [ $RC -ne 0 ]; then
    log "ERROR" "Pair failed for $1 (exit code $RC)"
    exit 1
else
    log "INFO" "Paired with device $1"
fi

# Connect.
log "INFO" "Connecting to device $1"
dbus-send --system --dest=$DEST --print-reply --reply-timeout=10000 $DEV \
    org.bluez.Device1.Connect > /dev/null 2>&1
RC=$?
if [ $RC -ne 0 ]; then
    log "ERROR" "Connect failed for $1 (exit code $RC)"
    exit 1
else
    log "INFO" "Connected to device $1"
fi
