#! /bin/sh

# Disconnect all Bluetooth devices and power off the adapter.
bluetoothctl disconnect
bluetoothctl power off

# Stop the Bluetooth daemon to save power.
killall -q bluetoothd
