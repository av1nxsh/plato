#! /bin/sh

# De-activate the touch screen.
echo 1 > /sys/power/state-extended

# Prevent the following error on the last line:
# *write error: Operation not permitted*.
sleep 2

# Synchronize the file system.
sync

# Enable page turn buttons as wake source.
for wakeup in /sys/devices/platform/gpio-keys*/power/wakeup \
              /sys/devices/platform/ntx_event*/power/wakeup; do
    [ -e "$wakeup" ] && echo enabled > "$wakeup" 2>/dev/null
done

# Suspend to RAM.
echo mem > /sys/power/state
