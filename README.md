# C4 TV Remote (Rust + OpenGL ES 3.0)

Universal TV remote control for Android supporting both **Smart TVs (Wi-Fi/LAN)** and **Regular/Legacy TVs (Infrared & Broadlink RM)**, powered by a pure-Rust engine (`libc4_remote.so`) and a 120Hz SDF Glassmorphic GLES 3.0 UI.

## Download APK

- Direct APK in repo: [`C4_TV_Remote.apk`](C4_TV_Remote.apk)
- Or download from [GitHub Releases](https://github.com/ger352366-sys/c4-tv-remote/releases/latest)

## Supported Protocols

### Smart TVs (Wi-Fi / LAN)
- **Android TV / Google TV** (Remote v2 TLS mutual-auth pairing on `6467` + control on `6466` + ADB-TCP `5555` fallback) — verified live with Toshiba Android TV
- **Toshiba / Hisense VIDAA** (MQTT v3.1.1 RemoteNow on `36669`)
- **LG webOS** (SSAP WebSocket `3000`/`3001` + pointer/touchpad socket)
- **Samsung Tizen** (WebSocket `8001`/`8002` + token auth + cursor)
- **Sony Bravia** (IRCC-IP SOAP + JSON-RPC)
- **Roku TV** (ECP HTTP REST `8060`)
- **Philips JointSpace** (REST `1925`/`1926`)
- **DLNA / UPnP MediaRenderer** + **Wake-on-LAN**

### Regular / Legacy TVs (IR)
- Microsecond pulse synthesizer: `NEC`, `NEC-Ext`, `Samsung32`, `Sony SIRC 12/15/20`, `Panasonic Kaseikyo`, `Philips RC-5 / RC-6`, `Sharp-15`, `JVC-16`
- 21 brand profiles (`Samsung`, `LG`, `Sony`, `TCL`, `Casper`, `Asanzo`, `Hisense`, `Xiaomi`, `Panasonic`, `Toshiba Regza`, `Toshiba OEM`, `Skyworth/Coocaa`, `Sharp`, `Philips`, `Darling/Arirang`, `Vizio`, `Roku IR`, `JVC`, `Hitachi/Sanyo`, `Universal NEC`) + Auto-Match Wizard + **Broadlink RM Wi-Fi IR Bridge** (AES-128-CBC).

## Build from Source

Requires Rust (`aarch64-linux-android`), `clang`, `ecj`, `dx`, `aapt`, `zipalign`, and `openssl`.

```bash
python3 build.py
```

Runs `cargo test`, compiles `aarch64-linux-android` release `cdylib` (`libc4_remote.so`), builds the Java JNI/GLES3 shell, packages, signs (v1 + v2 + v3 + 4-byte zipalign), and outputs `C4_TV_Remote.apk`.

## License

[MIT](LICENSE)
