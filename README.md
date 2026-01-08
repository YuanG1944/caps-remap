# 🚀 Magic Caps (macOS Rust Edition)

**Magic Caps** is a high-performance keyboard remapping tool for macOS, written in **Rust**.

It implements the classic **SpaceFn** logic (applied here to the Caps Lock key), designed to significantly boost productivity for programmers and writers by keeping your hands on the home row while navigating.

> **Core Concept**: Transforms the underutilized **Caps Lock** key into a powerful **Fn modifier**. Hold it down to navigate; tap it to toggle case.

---

## ✨ Features

* **Zero Latency**: Built on Rust's `rdev` and native macOS APIs for instant response.
* **Smart Dual-Mode (SpaceFn)**:
* **Short Press (<250ms)**: Toggles Caps Lock (preserves original function).
* **Long Press + Combo**: Triggers navigation keys (Arrows, Home, End, etc.).


* **Physical Level Mapping**: Uses `hidutil` to take over Caps Lock at the system level, offering superior stability compared to pure software simulation.
* **Flash Restoration Technology**: Features a unique logic to bypass the macOS remapping deadlock, ensuring 100% reliability when toggling the actual Caps Lock state.
* **Dependency Free**: Runs as a single binary. No need for heavy kernel extensions like Karabiner-Elements.

---

## ⌨️ Key Mappings

When you **hold down Caps Lock**, the following keys transform into navigation controls:

| Combination | Function | Physical Key Code | Use Case |
| --- | --- | --- | --- |
| **Caps + W** | ↑ Up | Up Arrow | Cursor Movement |
| **Caps + A** | ← Left | Left Arrow | Cursor Movement |
| **Caps + S** | ↓ Down | Down Arrow | Cursor Movement |
| **Caps + D** | → Right | Right Arrow | Cursor Movement |
| **Caps + Q** | 🏠 Home | **Home** (Code 115) | Jump to Start of Line / Doc |
| **Caps + E** | 🔚 End | **End** (Code 119) | Jump to End of Line / Doc |
| **Caps + R** | 📄 PageUp | **PageUp** (Code 116) | Scrolling |
| **Caps + F** | 📄 PageDn | **PageDown** (Code 121) | Scrolling |

> **Note**: If you simply **tap** Caps Lock quickly (without pressing any other keys), it triggers the standard **Caps Lock Toggle**.

---

## 🛠️ Build & Installation

### Prerequisites

* macOS
* Rust development environment (`cargo`)

### 1. Dependencies

Ensure your `Cargo.toml` includes:

```toml
[dependencies]
rdev = "0.5"
lazy_static = "1.4"
ctrlc = "3.4"

```

### 2. One-Click Update Script

It is recommended to use the `update.sh` script in the root directory for building, signing, and deploying:

```bash
./update.sh

```

This script will automatically:

1. Kill any running instances.
2. Run `cargo build --release`.
3. Move the binary to `~/magic_caps_bin/magic_caps`.
4. Apply ad-hoc `codesign` (to prevent repeated macOS permission popups).

---

## ⚙️ Auto-Start (Launchd)

To run the tool silently in the background on startup, configure a `launchd` service.

1. Create the plist file:
```bash
nano ~/Library/LaunchAgents/com.user.magiccaps.plist

```


2. Paste the following configuration:
```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.user.magiccaps</string>
    <key>ProgramArguments</key>
    <array>
        <string>/Users/u0047610/magic_caps_bin/magic_caps</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>/tmp/magic_caps.log</string>
    <key>StandardErrorPath</key>
    <string>/tmp/magic_caps.log</string>
</dict>
</plist>

```


3. Load the service:
```bash
launchctl load ~/Library/LaunchAgents/com.user.magiccaps.plist

```



---

## ⚠️ Permissions (Important)

Since the program listens for global keyboard events, macOS requires explicit permission. On the first run, go to:

**System Settings** -> **Privacy & Security** -> **Accessibility**

Ensure `magic_caps` (or your terminal app during development) is allowed.

> **Troubleshooting**: If keys stop responding after an update, try **removing** the entry from Accessibility settings and re-adding it to force a permission refresh.

---

## 🧠 Technical Implementation

1. **System Interception**: On startup, the program uses `hidutil` to remap the physical **Caps Lock (0x39)** to **F19 (0x50)**. This prevents the OS from triggering the default case-toggle behavior.
2. **Event Listening**: The Rust binary uses `rdev` to listen for global F19 key events.
3. **Mode Dispatch**:
* F19 Down -> Activates Navigation Mode -> Intercepts W/A/S/D and injects Arrow Key events.


4. **Flash Restoration (Deadlock Escape)**:
* **The Problem**: Sending a virtual "Caps Lock" keypress while `hidutil` is active will result in the OS seeing another "F19" press, creating a loop where Caps Lock can never be toggled.
* **The Solution**: When a short press is detected, the program momentarily disables the `hidutil` mapping -> sends a raw Caps Lock signal -> instantly re-enables the mapping. This entire process happens within ~200ms and is imperceptible to the user.



---

## 📝 Logs

To debug or monitor behavior:

```bash
tail -f /tmp/magic_caps.log

```

---

Enjoy your Magic Caps! 🚀