# ⚡ Gunam
[![Crates.io](https://img.shields.io/crates/v/gunam)](https://crates.io/crates/gunam)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)

**Gunam** — A cloud-free, FFI-first Rust agent for on-premises device management. OTA updates, telemetry, panic-safe operation, and offline-first sync.

---

## Why Gunam?

Most device management tools assume you want the cloud. Gunam is built for the opposite: on-premises, air-gapped, and edge environments where:

- ❌ Cloud dependencies are unacceptable
- ❌ Network connectivity is unreliable (offline-first)
- ❌ Panics crashing your host application are a dealbreaker
- ❌ A/B rollback and delta updates are required, not nice-to-have

Gunam solves these by being:

- **FFI-first** — Call from C, Python, Go, Zig, or anything with a C ABI
- **Panic-safe** — Every FFI entry point catches panics. The host never crashes.
- **Cloud-free** — SQLite for local sync, MQTT for optional telemetry
- **Honest** — Every probe returns `Available`, `Unavailable`, or `Failed`. No silent assumptions.

---

## Features (v0.1)

### Modules

| Module | Description | Status |
|--------|-------------|--------|
| **CPU** | Load percentage, core count, frequency via `/proc/stat` | ✅ Linux |
| **Memory** | Total/used/free RAM, swap usage via `/proc/meminfo` | ✅ Linux |
| **Disk** | Total/used/free space, I/O stats via `/sys/block` | ✅ Linux |
| **Battery** | Percentage, status (charging/discharging), cycle count via `/sys/class/power_supply` | ✅ Linux |
| **Network** | Interface stats, connectivity check (background, non-blocking) | ✅ Linux (partial) |

### Core Capabilities

- **Panic Firewall** — `catch_unwind` at every FFI boundary
- **Polling Strategies** — `Constant`, `Interval(Duration)`, `OnEvent`, `OnDemand`
- **OTA State Machine** — `Idle → Downloading → Verified → Applying → Active | RollingBack → Idle` (persisted)
- **Sync Buffer** — SQLite-backed queue, events deleted only after server ACK
- **Capability Report** — Printed at startup, queryable via `agent.has_capability("battery")`
- **Platform Detection** — `DeviceClass` enum (Linux first, Android/Windows planned)

---

## Roadmap

### Next — v0.2–v0.5 (Months 2–6)

| Feature | Status |
|---------|--------|
| Android platform support | 🚧 Planned |
| Windows platform support | 🚧 Planned |
| MQTT message queue | 🚧 Planned |
| Delta updates (bsdiff/bspatch) | 🚧 Planned |
| A/B partition-style rollback | 🚧 Planned |
| Event-type sensors | 🚧 Planned |

### Later — v1.x (Year 1)

- WebSocket dashboard layer
- Air-gapped update support (IPSec/WiFi Direct)
- Stream-type inputs (camera, radar, audio)
- Rule-based device health scoring

### Exploratory — v2.x–v3.x

- Custom storage engine
- ML-based health scoring
- Scoped MDM-style permission model
- ML model integration hooks

📖 **Full details:** [ROADMAP.md](ROADMAP.md)

---

## Quick Start

### Add to Cargo.toml

```toml
[dependencies]
gunam = "0.1.0"