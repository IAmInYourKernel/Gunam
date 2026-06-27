# Gunam Roadmap

This roadmap tracks where Gunam is, where it's going, and — just as importantly — what's deliberately deferred and why. Items move between sections as they're built; nothing here is a promise of a date, just a sequence.

---

## v0.1 — Foundation (current)

Goal: prove the core architecture on Linux before spreading to other platforms.

| Item                                                                                                   | Status                                |
| ------------------------------------------------------------------------------------------------------ | ------------------------------------- |
| Panic Firewall (`catch_unwind` at every FFI boundary)                                                  | ✅ Done                               |
| `DeviceClass` enum (platform detection)                                                                | ✅ Done                               |
| `AccessTier` model designed (`ImageLevel`, `PrivilegedSystem`, `AppLevel`, `ReadOnly`/`Unknown`)       | ✅ Done                               |
| CPU sensor (`/proc/stat`)                                                                              | 🚧 In progress                        |
| Memory sensor (`/proc/meminfo`)                                                                        | 🚧 In progress                        |
| Disk sensor (`/sys/block`)                                                                             | 🚧 In progress                        |
| Battery sensor (`/sys/class/power_supply`)                                                             | 🚧 In progress                        |
| Network sensor (interface stats, connectivity check)                                                   | 🚧 In progress (partial — Linux only) |
| Polling strategies (`Constant`, `Interval`, `OnEvent`, `OnDemand`)                                     | 🚧 In progress                        |
| OTA state machine skeleton (`Idle → Downloading → Verified → Applying → Active \| RollingBack → Idle`) | 🚧 In progress                        |
| Sync buffer (SQLite-backed, ACK-gated delete)                                                          | 🚧 In progress                        |
| Capability report at startup                                                                           | 🚧 In progress                        |

---

## v0.2 – v0.5 (Months 2–6)

Goal: first real OTA implementation, at the tier most deployments actually live in — `AppLevel` — plus expanding platform coverage.

| Feature                                                                                      | Status     |
| -------------------------------------------------------------------------------------------- | ---------- |
| OTA at `AppLevel` tier — signed binary swap (old/new file + marker), `ed25519-dalek` signing | 🚧 Planned |
| Health-check contract (`HealthCheck` trait) — app-level heartbeat, relaunch-old-on-failure   | 🚧 Planned |
| Tier probing at runtime (detect actual `AccessTier`, not assume from OS)                     | 🚧 Planned |
| Graceful tier downgrade + logging (if expected tier isn't available, drop down and log it)   | 🚧 Planned |
| Immutable local audit log for OTA actions (write-before-act)                                 | 🚧 Planned |
| Manual kill switch (report-only mode, no auto-apply)                                         | 🚧 Planned |
| Idempotent OTA steps (safe to re-run after crash/restart mid-update)                         | 🚧 Planned |
| Android platform support (detection + app-level sensors)                                     | 🚧 Planned |
| Windows platform support (detection + app-level sensors)                                     | 🚧 Planned |
| MQTT message queue (optional telemetry transport)                                            | 🚧 Planned |
| Delta updates (bsdiff/bspatch)                                                               | 🚧 Planned |
| Event-type sensors                                                                           | 🚧 Planned |

---

## v1.x (Year 1)

Goal: production-grade OTA for devices Gunam fully controls, plus richer telemetry.

- `PrivilegedSystem` OTA tier — system-level writes, userspace-driven rollback (rooted Android, admin Windows, sudo Linux)
- `ImageLevel` OTA tier — real A/B partitions, dm-verity, bootloader-driven auto-rollback (GRUB/U-Boot on Linux; OEM/custom AOSP builds on Android)
- Anti-downgrade / rollback-protection in the signing scheme (prevent re-installing an old signed version with known vulnerabilities)
- Key rotation strategy, documented
- Mac platform support
- WebSocket dashboard layer
- Air-gapped update support (IPSec/WiFi Direct)
- Stream-type inputs (camera, radar, audio)
- Rule-based device health scoring
- Staged/canary rollout support (server-side: gate update rollout by device group/percentage)

---

## Exploratory — v2.x–v3.x

No committed timeline — these need real production hours on v0.x/v1.x first.

- Custom storage engine (replacing SQLite sync buffer)
- ML-based health scoring
- Scoped MDM-style permission model
- ML model integration hooks

---

## Deliberately deferred / rejected

Documenting _why_ something isn't being built is as useful as documenting what is.

- **BEAM/XMPP-style actor runtime** — explored, rejected for Gunam itself; interesting as a separate project, not a dependency Gunam needs.
- **Real bootloader/dm-verity integration before `AppLevel` ships** — sequencing matters; building the hardest tier first delays the tier almost everyone will actually use.
- **X.509/PKCS#11/HSM signing at v0.1** — correct for production fleets eventually, premature for the current install base. `ed25519-dalek` is the right scope until `PrivilegedSystem`/`ImageLevel` tiers are real.

---

## Design philosophy notes

- **`DeviceClass` and `AccessTier` are separate axes.** OS identity and actual write-access level are not the same question, and conflating them produces wrong assumptions on rooted/sandboxed/locked-down devices.
- **Tiers are probed, not assumed.** Every session re-checks actual access rather than trusting a static config.
- **No silent assumptions, anywhere.** A `ReadOnly`/`Unknown` tier exists specifically so Gunam can say "I can't safely act here" instead of guessing.
- **Ship the tier most people actually need first.** `AppLevel` before `ImageLevel`, because that's where the real install base lives today.
