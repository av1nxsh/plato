# Bluetooth Page Turner Support

Plato supports Bluetooth page turners on Kobo models with Bluetooth hardware. Once a BT HID device is paired and connected, it appears as a standard Linux input device at `/dev/input/eventN`. Plato monitors for these devices and translates button presses into page-turn actions.

## Supported Kobo Models

The following models have Bluetooth hardware:

- Kobo Libra 2
- Kobo Sage
- Kobo Clara 2E
- Kobo Elipsa 2E
- Kobo Libra Colour
- Kobo Clara Colour
- Kobo Clara BW

## Compatible Page Turners

### 8BitDo Zero 2

- **Weight**: 20.7g
- **Dimensions**: 73 x 36.5 x 14.7mm
- **Battery**: 180mAh rechargeable lithium-ion, ~8 hours play time, 1-2 hours charge via USB Micro
- **Auto power-off**: After 15 minutes of inactivity
- **Connectivity**: Bluetooth only (USB is for charging and firmware updates)

#### Modes

The 8BitDo Zero 2 has multiple modes selected by holding a button combo during power-on:

| Combo       | Mode              | LED Blinks |
|-------------|-------------------|------------|
| B + START   | Android/DirectInput | 1        |
| X + START   | XInput            | 2          |
| A + START   | macOS/iOS         | 3          |
| Y + START   | Nintendo Switch   | 4          |
| R + START   | Keyboard          | 5          |

#### Pairing

1. Hold **SELECT** for 3 seconds to enter pairing mode (LED blinks rapidly)
2. On the Kobo, scan and pair (see Setup below)
3. Once paired, press **START** to auto-reconnect on subsequent uses
4. LED becomes solid when connected

#### Key Codes

The key codes sent by the 8BitDo Zero 2 depend on which mode it is in:

- **Keyboard mode** (R + START): D-pad reportedly maps to letter keys (C through O range)
- **XInput/gamepad mode** (X + START): D-pad sends gamepad events (BTN_NORTH, BTN_SOUTH, ABS_Y, etc.)
- The [kobo-btpt](https://github.com/tsowell/kobo-btpt) project's example config uses EV_KEY codes 105 (`KEY_LEFT`) and 106 (`KEY_RIGHT`)

**The actual key codes depend on mode and firmware version. Always verify with `evtest` on your device** (see Determining Key Codes below).

### 8BitDo Micro

Similar to the Zero 2 but slightly different form factor. Configuration is the same — use `evtest` to determine key codes.

### Kobo Remote

Kobo's official Bluetooth page turner. Simple two-button forward/backward design, single AAA battery, Bluetooth 5.0.

### Other Devices

Bluetooth keyboards, mice, and presentation remotes may also work. Any device that appears as a Linux HID input device after pairing can be configured.

## Setup

### Step 1: Pair the Device

**Option A — Pair via Nickel (easiest):**

1. Boot into Kobo's stock firmware (Nickel)
2. Go to Settings > Bluetooth
3. Put your page turner in pairing mode
4. Select it from the discovered devices list
5. Note the MAC address
6. Launch Plato — pairing data persists in `/var/lib/bluetooth/`

**Option B — Pair via SSH (if running Plato only):**

1. Enable WiFi in Plato
2. SSH into the Kobo
3. Run:
   ```sh
   bluetoothd &
   bluetoothctl
   > power on
   > scan on
   # put your device in pairing mode
   # wait for it to appear, note the MAC address
   > pair XX:XX:XX:XX:XX:XX
   > trust XX:XX:XX:XX:XX:XX
   > connect XX:XX:XX:XX:XX:XX
   > quit
   ```

**Note**: `bluetoothctl` may not be available on all Kobo firmware versions. If it is missing, use Option A (pair through Nickel) or cross-compile BlueZ utilities.

### Step 2: Configure Settings.toml

Add the following to your `Settings.toml`:

```toml
bluetooth = true
bluetooth-device-address = "XX:XX:XX:XX:XX:XX"
```

The default key map works for devices that send `KEY_LEFT` (105) and `KEY_RIGHT` (106):

```toml
[bluetooth-key-map]
105 = "backward"
106 = "forward"
```

To customize for your device (e.g., if using different buttons or a different controller), change the key codes based on `evtest` output.

### Step 3: Enable Bluetooth

Toggle "Enable Bluetooth" in Plato's main menu (gear icon), or set `bluetooth = true` in `Settings.toml` and restart.

## Determining Key Codes

The key codes your page turner sends must be verified on the actual device. Do not assume they match documentation — codes vary by mode, firmware version, and device.

1. Connect to your Kobo via SSH
2. Pair and connect your BT device
3. Find the input device:
   ```sh
   cat /proc/bus/input/devices
   # Look for entries with Bus=0005 (Bluetooth)
   # Note the eventN in the Handlers line
   ```
4. Run evtest:
   ```sh
   evtest /dev/input/eventN
   # Press buttons on your page turner
   # Note the type, code, and value for each button press
   ```
5. Update `bluetooth-key-map` in `Settings.toml` with the codes you see

Example evtest output:
```
Event: time 1234567890.123456, type 1 (EV_KEY), code 106 (KEY_RIGHT), value 1
Event: time 1234567890.234567, type 1 (EV_KEY), code 106 (KEY_RIGHT), value 0
```

In this example, code `106` fires on the button press. Map it in Settings.toml:
```toml
[bluetooth-key-map]
106 = "forward"
```

## How It Works

1. When Bluetooth is enabled, Plato runs `scripts/bt-enable.sh` to start `bluetoothd` and connect to the configured device
2. A background thread periodically scans `/proc/bus/input/devices` for Bluetooth HID devices (Bus=0005)
3. When a BT input device is found, the thread opens it and polls for events
4. `EV_KEY` events with codes matching `bluetooth-key-map` are translated to `KEY_BACKWARD`/`KEY_FORWARD` and injected into Plato's standard input pipeline
5. Page turns, chapter navigation (via hold), and button scheme settings all work automatically
6. If the device disconnects, the thread retries every 2 seconds
7. On suspend, Bluetooth is disabled. On resume, it reconnects automatically

## Troubleshooting

**Device won't connect:**
- Ensure WiFi is enabled first on WMT chipset devices (WiFi initialization loads the BT kernel module)
- Verify the device is in pairing mode and within range
- Check that the MAC address in `Settings.toml` is correct

**Buttons don't turn pages:**
- Use `evtest` to verify the actual key codes (see above)
- Ensure the device is in the correct mode (try different mode combos)
- Check that `bluetooth-key-map` in `Settings.toml` matches the codes from `evtest`

**Device disconnects frequently:**
- The 8BitDo Zero 2 auto-powers-off after 15 minutes of inactivity — press START to reconnect
- The monitor thread will automatically detect reconnection

**No `bluetoothctl` on device:**
- Pair through Nickel instead (Option A above)
- Or cross-compile BlueZ utilities for ARM and place in `bin/`

**Bluetooth not available after suspend/resume:**
- Plato automatically disables BT on suspend and re-enables on resume
- If the device fails to reconnect, toggle Bluetooth off and on in the menu

## References

- [8BitDo Zero 2 FAQ](https://support.8bitdo.com/faq/zero2.html)
- [8BitDo Zero 2 Keyboard Mode Manual](https://manual.8bitdo.com/zero2/zero2_keyboard_mode.html)
- [kobo-btpt — Bluetooth Page Turner for Kobo](https://github.com/tsowell/kobo-btpt)
- [Kobo eReaders Support Remote Page Turners](https://blog.the-ebook-reader.com/2024/12/26/kobo-ereaders-support-remote-page-turners-like-the-8bitdo-micro/)
- [Linux Input Event Codes](https://docs.kernel.org/input/event-codes.html)
