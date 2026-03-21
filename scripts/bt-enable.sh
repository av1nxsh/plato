#! /bin/sh

# Start bluetoothd if not already running.
pidof bluetoothd > /dev/null || bluetoothd &

# Wait for bluetoothd to initialize.
sleep 1

# Power on the Bluetooth adapter.
bluetoothctl power on

# If a device address was provided, connect to it.
if [ -n "$1" ]; then
    bluetoothctl connect "$1"
fi
