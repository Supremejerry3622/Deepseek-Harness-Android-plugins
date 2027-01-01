# AGY Device Hub (Rescue Bridge) v1.0.0 — Centro Portátil de Diagnóstico en Rust ARM64

**`agy-device-hub` (`v1.0.0`)** convierte a **Antigravity for Android** en una estación portátil plug-and-play para descubrir, diagnosticar y reparar **otros dispositivos** (**Windows, macOS, Ubuntu/Linux, otros teléfonos Android y consolas USB-Serial UART**) directamente desde tu teléfono con la menor configuración manual posible.

---

## ¿Qué resuelve?

1. **Diagnóstico de PCs (Windows, macOS y Ubuntu/Linux) por Wi-Fi, Tailscale o Cable USB:**
   - **Sin Wi-Fi ni router (USB Tethering):** conecta el teléfono por cable USB a cualquier PC, activa *Anclaje de red por USB* en Android y ejecuta `hub_discover`: detecta automáticamente la interfaz `rndis0`/`usb0`, la IP de la PC y sus puertos activos (`SSH:22`, `WinRM:5985`, `RDP:3389`).
   - **Onboarding en 1 línea (`hub_bootstrap_script`):** genera un comando listo para copiar y pegar (PowerShell Admin en Windows, Bash/Zsh en macOS y Ubuntu) con la llave Ed25519 dedicada de tu teléfono (`~/.ssh/agy_device_hub_ed25519`).
   - **Triage cross-OS en 1 llamada (`pc_diagnose`):** detecta el sistema operativo automáticamente y recopila CPU/RAM, discos, procesos pesados, servicios caídos, errores recientes (*Event Viewer* / `journalctl` / `log show`), red y batería/temperatura.
   - **Ejecución segura (`pc_exec` + `pc_file_transfer`):** en Windows codifica PowerShell automáticamente en UTF-16LE Base64 (`-EncodedCommand`) para evitar errores de comillas/Unicode, bloquea comandos destructivos sin confirmación explícita y transfiere logs/scripts vía SCP.

2. **Diagnóstico de otros teléfonos Android (Cable USB-C OTG o Depuración Inalámbrica):**
   - **Cable USB-C OTG directo (`otg_usb_list`, `otg_usb_connect`):** se integra con el puente `UsbManager` del APK de Antigravity (`127.0.0.1:45159` o `~/.gemini/runtime/usb-otg-bridge.json`), solicita el permiso USB nativo, abre el túnel local TCP↔USB Bulk y ejecuta `adb connect` automáticamente (con opción `--tcpip` para desconectar el cable después).
   - **Sin cables por Wi-Fi o Hotspot (`remote_android_connect`):** descubrimiento mDNS sin consumo de batería y emparejamiento/reconexión ADB inalámbrica aislando por completo tu loopback local (`127.0.0.1:5555` / `emulator-5554`).
   - **Triage remoto completo (`remote_android_diagnose`, `remote_android_exec`):** batería/temperatura, almacenamiento, RAM, procesos, buffer de crashes (`logcat -b crash`), capturas de pantalla PNG para inspección visual, instalación de APKs y transferencia de archivos.

3. **Consolas USB-Serial UART por OTG (`otg_serial_exec`):**
   - Comunícate con routers, Raspberry Pi, placas Linux o microcontroladores ESP32 mediante adaptadores `CH340`, `FTDI`, `CP210x` o `CDC-ACM` a través del túnel serial del puente OTG.

---

## 14 Herramientas MCP Nativas

| Categoría | Herramientas |
| :--- | :--- |
| **Hub & Descubrimiento** | `hub_status`, `hub_setup`, `hub_discover`, `hub_profile_manage`, `hub_bootstrap_script` |
| **PCs (SSH / PowerShell / Bash)** | `pc_diagnose`, `pc_exec`, `pc_file_transfer` |
| **Puente USB OTG (APK)** | `otg_usb_list`, `otg_usb_connect`, `otg_serial_exec` |
| **Android Remoto (OTG / Wi-Fi)** | `remote_android_connect`, `remote_android_diagnose`, `remote_android_exec` |

## Inicio Rápido

```bash
agy-hub-setup                  # Instala openssh + android-tools y crea llave Ed25519
agy-hub discover               # Escanea USB Tethering, LAN mDNS, Tailscale y USB OTG
agy-hub bootstrap windows      # Genera 1-liner PowerShell para vincular un PC Windows
agy-hub otg list               # Lista dispositivos USB OTG expuestos por el APK
agy-hub android diag           # Diagnóstico rápido del Android remoto/OTG conectado
```
