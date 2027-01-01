# Antigravity Android APK — USB OTG Bridge Specification (`v1.0.0`)

This document defines the exact local loopback contract expected by **`agy-device-hub`** (`otg_usb_list`, `otg_usb_connect`, `otg_serial_exec`, `remote_android_connect(mode: "otg")`) so that Antigravity for Android can diagnose external Android phones (ADB / Fastboot) and USB-Serial UART consoles over a **direct USB-C OTG cable** without root.

---

## 1. Why the APK Bridge Is Needed

On unrooted Android, native binaries inside `$PREFIX/bin` (such as `$PREFIX/bin/adb`) cannot directly open `/dev/bus/usb/*` because SELinux restricts USB device file descriptors to the Android app's Java `android.hardware.usb.UsbManager` API after user permission approval.

By hosting a lightweight, loopback-only **`UsbOtgBridgeServer`** inside `CoreServerService` (in `com.agy.usb`), the APK:
1. Enumerates attached USB OTG devices via `UsbManager.getDeviceList()`.
2. Prompts Android's native USB permission dialog via `UsbManager.requestPermission(...)`.
3. Opens a local TCP listener on `127.0.0.1:<port>` (`45160..45199`) that transparently tunnels bytes between TCP and the USB Bulk IN/OUT endpoints.
4. Lets standard `$PREFIX/bin/adb connect 127.0.0.1:<port>` handle RSA authentication (`$HOME/.android/adbkey`), `shell`, `logcat`, `screencap`, `pull/push`, `install`, and `tcpip 5555` natively with zero custom ADB crypto code in Java!

---

## 2. `AndroidManifest.xml` Additions

Add USB Host feature declaration (non-required so devices without OTG still install the APK):

```xml
<uses-feature
    android:name="android.hardware.usb.host"
    android:required="false" />
```

Optionally register a dynamic `BroadcastReceiver` inside `CoreServerService` for:
- `com.agy.USB_PERMISSION` (result of `UsbManager.requestPermission`)
- `android.hardware.usb.action.USB_DEVICE_ATTACHED`
- `android.hardware.usb.action.USB_DEVICE_DETACHED` (auto-closes any active bridge for the detached `deviceId`)

---

## 3. Discovery & Loopback Binding

- **Control HTTP API bind address:** `127.0.0.1:45159` (loopback ONLY; never bind `0.0.0.0`; avoids reserved core ports `45157` and `45158`).
- **Tunnel port pool:** `127.0.0.1:45160` through `127.0.0.1:45199` (or ephemeral `ServerSocket(0, 8, InetAddress.getByName("127.0.0.1"))`).
- **Runtime descriptor file:** On startup, write `$HOME/.gemini/runtime/usb-otg-bridge.json` (mode `0600`):

```json
{
  "version": 1,
  "url": "http://127.0.0.1:45159",
  "token": "<optional-32-byte-random-hex-token>",
  "pid": 12345,
  "started_at": 1764470000
}
```

- **Auth behavior:** If `token` is non-empty, require `Authorization: Bearer <token>` on every HTTP request and return `401` otherwise. `agy-device-hub` reads `$HOME/.gemini/runtime/usb-otg-bridge.json` automatically (and also honors `AGY_USB_BRIDGE_URL` / `AGY_USB_BRIDGE_TOKEN` env overrides).

---

## 4. USB Interface Classification Rules

For each `UsbDevice` in `usbManager.getDeviceList().values()`, inspect its `UsbInterface` list:

| Protocol | Match Rule | Endpoints |
| :--- | :--- | :--- |
| `"adb"` | `iface.getInterfaceClass() == 0xFF && iface.getInterfaceSubclass() == 0x42 && iface.getInterfaceProtocol() == 0x01` | 1x `USB_ENDPOINT_XFER_BULK` IN + 1x `USB_ENDPOINT_XFER_BULK` OUT |
| `"fastboot"` | `iface.getInterfaceClass() == 0xFF && iface.getInterfaceSubclass() == 0x42 && iface.getInterfaceProtocol() == 0x03` | 1x BULK IN + 1x BULK OUT |
| `"serial"` | Class `0x02`/`0x0A` (CDC-ACM) OR Vendor IDs `0x0403` (FTDI), `0x1A86` (CH340/CH341), `0x10C4` (CP210x), `0x067B` (PL2303) | 1x BULK IN + 1x BULK OUT |
| `"other"` | Anything else | — |

Format `vendor_id` and `product_id` as 4-char lowercase hex strings (e.g. `"18d1"`, `"4ee7"`). Note: calling `device.getSerialNumber()` on Android 10+ throws `SecurityException` when `!usbManager.hasPermission(device)` — catch it and return `null` until permission is granted.

---

## 5. HTTP/1.1 JSON Control Endpoints

All responses use `Content-Type: application/json` and `Connection: close`.

### `GET /v1/health`
```json
{
  "ok": true,
  "service": "agy-usb-otg-bridge",
  "version": "1.0.0",
  "usb_host_supported": true,
  "active_bridges": 0
}
```

### `GET /v1/usb/devices`
```json
{
  "ok": true,
  "devices": [
    {
      "device_id": 1002,
      "device_name": "/dev/bus/usb/001/002",
      "vendor_id": "18d1",
      "product_id": "4ee7",
      "manufacturer": "Google",
      "product_name": "Pixel 8",
      "serial": "39141FDH2000AB",
      "protocol": "adb",
      "interface_id": 0,
      "has_permission": true,
      "bridge_active": false,
      "bridge_port": null,
      "adb_endpoint": null
    }
  ]
}
```

### `POST /v1/usb/request-permission`
Request body:
```json
{ "device_id": 1002 }
```
Behavior:
- If `usbManager.hasPermission(device)` is already `true`, return immediately: `{"ok": true, "granted": true}`.
- Otherwise, register a `CountDownLatch(1)` for `com.agy.USB_PERMISSION`, call `usbManager.requestPermission(device, pendingIntent)` (using `PendingIntent.FLAG_MUTABLE` on API 31+ so Android populates `EXTRA_PERMISSION_GRANTED`!), wait up to 20 seconds, and return:
```json
{ "ok": true, "granted": true, "device_id": 1002 }
```

### `POST /v1/usb/bridge`
Request body:
```json
{ "device_id": 1002, "protocol": "adb", "baud_rate": 115200 }
```
Behavior:
- Verify `hasPermission(device)` (return HTTP `403` `{"ok": false, "error": "permission_required"}` if not granted).
- If a bridge is already open for `device_id`, return its existing port idempotently!
- Otherwise open `UsbDeviceConnection`, call `claimInterface(iface, true)`, bind `ServerSocket` on `127.0.0.1:<port>` (`45160..45199`), start accept/proxy threads, and return:
```json
{
  "ok": true,
  "device_id": 1002,
  "protocol": "adb",
  "host": "127.0.0.1",
  "port": 45160,
  "adb_endpoint": "127.0.0.1:45160"
}
```

### `POST /v1/usb/close`
Request body (either `device_id` or `port` or both):
```json
{ "device_id": 1002, "port": 45160 }
```
Closes the local `ServerSocket` + active client socket, calls `releaseInterface` + `connection.close()`, and returns:
```json
{ "ok": true, "closed": true }
```

---

## 6. Critical Implementation Notes for TCP <-> USB Bulk ADB Framing

ADB over USB and ADB over TCP use the **exact same 24-byte packet header + payload**! The only USB-specific requirement is preserving packet boundaries on `BULK_OUT` (and sending a Zero-Length Packet when a payload is an exact multiple of `epOut.getMaxPacketSize()`):

### Thread 1 (`TCP -> USB BULK_OUT`)
```java
byte[] header = new byte[24];
int maxPkt = epOut.getMaxPacketSize(); // typically 512 (USB 2.0) or 1024 (USB 3.0)
while (running) {
    readFully(tcpIn, header, 24);
    int dataLen = (header[12] & 0xFF)
                | ((header[13] & 0xFF) << 8)
                | ((header[14] & 0xFF) << 16)
                | ((header[15] & 0xFF) << 24);
    if (dataLen < 0 || dataLen > 2 * 1024 * 1024) break;

    // 1) Send 24-byte ADB header in one bulk transfer
    int sentHdr = conn.bulkTransfer(epOut, header, 24, 5000);
    if (sentHdr != 24) break;

    // 2) Send payload if present (chunked <= 16384 bytes per USBFS limit)
    if (dataLen > 0) {
        byte[] payload = new byte[dataLen];
        readFully(tcpIn, payload, dataLen);
        int off = 0;
        while (off < dataLen) {
            int chunk = Math.min(16384, dataLen - off);
            int n = conn.bulkTransfer(epOut, payload, off, chunk, 5000);
            if (n <= 0) throw new IOException("USB bulk OUT failed");
            off += n;
        }
        // Zero-Length Packet (ZLP) required by USB spec when total payload is exact multiple of maxPkt
        if (maxPkt > 0 && (dataLen % maxPkt) == 0) {
            conn.bulkTransfer(epOut, new byte[0], 0, 2000);
        }
    }
}
```

### Thread 2 (`USB BULK_IN -> TCP`)
```java
byte[] buf = new byte[16384];
while (running) {
    int n = conn.bulkTransfer(epIn, buf, buf.length, 500);
    if (n > 0) {
        tcpOut.write(buf, 0, n);
        tcpOut.flush();
    } else if (n < 0) {
        // Timeout on idle bulk IN returns -1 on Android; check socket/detach state and loop.
        if (clientSocket.isClosed() || !usbAlive) break;
    }
}
```

> [!TIP]
> For `protocol: "serial"`, simply stream raw bytes bidirectionally between `tcpIn`/`tcpOut` and `bulkTransfer(epOut)`/`bulkTransfer(epIn)` after configuring baud rate via standard CDC `SET_LINE_CODING` (`0x20`) or vendor control transfer (FTDI/CH340/CP210x).

---

## 7. Quick Verification Once APK Update Is Installed

```bash
curl -s http://127.0.0.1:45159/v1/health
agy-hub otg list
agy-hub otg connect
agy-hub android diag
```
