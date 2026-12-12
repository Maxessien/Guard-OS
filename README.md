# Guard-OS

A Windows endpoint security agent written in Rust that monitors system telemetry
across multiple vectors — network packets, clipboard changes, and audio — to
detect phishing links and social-engineering threats in real time.

## Features

- **DNS packet inspection** — intercepts outbound DNS/mDNS queries (ports 53 and
  5353) via WinDivert, extracts A/AAAA query names, and scores domains with the
  `phishnano` ML model. Domains scoring ≥ 0.45 trigger a Windows toast
  notification, unless they match a built-in allowlist of CDN/telemetry
  infrastructure (`src/utils.rs`).
- **Clipboard monitoring** — watches for clipboard changes; when copied text
  parses as a URL, it is scored with `phishnano` and suspicious links trigger a
  notification.
- **Audio capture & analysis** — records system audio via WASAPI and can submit
  recordings to the Modulate Velma-2 API for speech-to-text, speaker
  diarization, emotion detection, deepfake scoring, and vishing/social-
  engineering behavior detection (`src/audio.rs`).
- **Windows toast notifications** — alerts the user with the flagged domain and
  risk score via `win32_notif` (`src/notification.rs`).
- **STUN detection** — parses outbound UDP payloads for STUN messages to detect
  voice/video call initiation and trigger audio analysis.

## Requirements

- Windows 10/11 (WinDivert, WASAPI, and toast notifications are Windows-only)
- Rust toolchain with edition 2024 support
- WinDivert 2.2.2 x64 runtime and driver — bundled by the installer
- Administrator privileges (the installed app prompts for elevation to capture
  network traffic)
- A Modulate API key (required at startup)

## Build & Run

```sh
cargo build --release
# Run elevated — WinDivert requires admin rights
cargo run --release
```

## Create a Windows installer

Build the release executable, then compile `installer.iss` with the Inno Setup
Compiler (`ISCC.exe installer.iss`). The installer installs the WinDivert
runtime and signed driver file alongside the app; WinDivert loads the driver
when the elevated app starts. It then prompts for a Modulate API key and saves
it for the installing Windows user under
`%LOCALAPPDATA%\Guard-OS\modulate_api_key` (plain text, protected by the user
profile's file permissions). It also registers the `Guard-OS` Windows toast
notification app ID. The `MODULATE_API_KEY` environment variable can still
override the saved key. The installer is written to
`target/installer/Guard-OS-Setup-0.1.0.exe`. The installed shortcuts prompt for
administrator approval when launched.

## Project Structure

| File | Purpose |
|------|---------|
| `src/main.rs` | Entry point: WinDivert packet loop, clipboard handler, phishing scoring |
| `src/audio.rs` | WASAPI recording and Modulate API client (`ModulateChecker`) |
| `src/notification.rs` | Windows toast notification builder |
| `src/utils.rs` | Constants: Modulate endpoint, behavior presets, domain allowlist |

## Key Dependencies

- `windivert` — kernel-level packet capture/injection
- `phishnano` — ML-based URL phishing classifier
- `clipboard-master` / `clipboard-win` — clipboard monitoring
- `wasapi` — Windows audio capture
- `reqwest` — Modulate API uploads
- `win32_notif` — toast notifications
- `tokio` — async runtime
- `simple-dns`, `packet_parser`, `stun-types`, `psl` — protocol parsing

## Notes

- The phishing score threshold is `0.45` (see `src/main.rs`).
- The network monitor captures outbound traffic only and reinjects captured
  packets after inspection.
