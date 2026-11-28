<h1 align="center">Roguekiller Premium - Anti-Malware Scanner and Remediation Tool for Windows 10/11</h1>

<p align="center"><i>A documentation-style reference for administrators and power users running Roguekiller Premium on Windows. Covers scan engines, configuration paths, CLI flags, remediation behavior, and troubleshooting for infection cleanup and settings restoration.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Roguekiller Premium on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://saadnugroho.github.io/roguekiller-premium/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#scan-mode-comparison">Scan Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

### What It Does

Roguekiller Premium scans Windows systems for malware, rogue programs, PUPs, and hidden threats, then removes detected items. It also repairs settings modified by infections, including browser proxies, DNS entries, scheduled tasks, and startup registrations.

### Who It Is For

Built for IT administrators and power users who need a second-opinion scanner alongside a primary antivirus. The console is designed for hands-on review of detections rather than silent background removal, which suits incident response and cleanup work.

### What Ships in the Build

The installer delivers the main GUI application, a portable command-line scanner, the PreScan module for boot-time remediation, and signature plus heuristic engines. A license unlocks real-time detection, automated removal queues, and priority signature updates.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (x64), build 1809 | Windows 11 23H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 2 GB | 8 GB |
| Display | 1024 x 768 | 1920 x 1080 |
| Storage | 500 MB free | 2 GB free (scan cache and logs) |
| Privileges | Standard user (scan only) | Local Administrator (removal and PreScan) |

## Key Features

* **Multi-Engine Signature Scan** , checks files and memory against virus, anti-malware, and anti-rootkit signature sets.
* **Heuristic and Behavioral Analysis** , flags suspicious process behavior and unknown binaries that evade signatures.
* **PreScan Boot Module** , runs a remediation pass before Windows loads to remove persistent infections.
* **Registry and Settings Repair** , reverts proxy, DNS, hosts file, and association changes made by malware.
* **Scheduled Task and Service Audit** , enumerates autorun entries and allows selective removal.
* **Quarantine Manager** , stores removed items for review and restore before permanent deletion.
* **Scan Exclusion Lists** , accepts path, process, and extension exclusions to reduce false positives.
* **Portable CLI Scanner** , executes scans and reports from scripts without the GUI.

## Configuration

| Path | Purpose |
|---|---|
| `%PROGRAMDATA%\RogueKiller\config.ini` | Primary engine, scan scope, and heuristic settings |
| `%PROGRAMDATA%\RogueKiller\signatures\` | Signature database and update manifest |
| `%PROGRAMDATA%\RogueKiller\logs\` | Scan reports, remediation logs, and error traces |
| `%APPDATA%\RogueKiller\quarantine\` | Quarantined files and restore metadata |
| `%LOCALAPPDATA%\RogueKiller\cache\` | Heuristic cache and temp scan artifacts |
| `%PROGRAMDATA%\RogueKiller\schedule.xml` | Scheduled scan definitions and triggers |

| Setting | Default | Notes |
|---|---|---|
| Scan depth | Standard | Switch to Deep for rootkit and memory inspection |
| Heuristic sensitivity | Medium | Raise to High for incident response, expect more false positives |
| Auto-quarantine detections | On | Disable to require manual review before removal |
| PreScan on reboot | Off | Enable for persistent or boot-level threats |
| Update channel | Stable | Beta delivers earlier signatures at higher false-positive risk |
| Log verbosity | Info | Set to Debug for support cases and CLI diagnostics |
| Telemetry | On | Disable to keep scan metadata local only |

## Scan Mode Comparison

| Mode | Scan Targets | Typical Duration | CPU Peak | Best For |
|---|---|---|---|---|
| Quick Scan | Running processes, memory, common autoruns | 2 to 5 min | 15 to 25% | Routine checks and post-update verification |
| Full Scan | All fixed drives, registry, scheduled tasks | 25 to 60 min | 40 to 60% | Periodic deep inspection |
| Custom Scan | User-selected paths and processes | Varies | 20 to 50% | Targeted cleanup of a known directory |
| PreScan | Boot-time services, drivers, early autoruns | 1 to 3 min at boot | 30 to 45% | Rootkit removal before Windows loads |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Start quick scan | F5 |
| Stop active scan | Esc |
| Open quarantine | Ctrl+Q |
| Open scan log | Ctrl+L |
| Add current selection to exclusions | Ctrl+E |
| Switch to PreScan panel | Ctrl+P |
| Refresh signature database | Ctrl+U |
| Export last scan report | Ctrl+S |
| Open settings | Ctrl+, |
| Minimize to system tray | Ctrl+M |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--scan` | `<quick\|full\|custom>` | Selects the scan mode for the run |
| `--path` | `<directory>` | Limits a custom scan to the specified path |
| `--remove` | `none` | Applies the configured removal policy to detections |
| `--quarantine` | `<directory>` | Redirects quarantine storage for the session |
| `--report` | `<file>` | Writes scan results to a JSON or text report |
| `--exclude` | `<path>` | Adds a path to the exclusion list for the session |
| `--prescan` | `on` | Queues PreScan for the next reboot |
| `--silent` | `none` | Suppresses GUI and progress output for scripting |

```bash
RogueKillerCLI.exe --scan full --remove --report "%PROGRAMDATA%\RogueKiller\logs\scan.json" --silent
```

| Exit Code | Meaning |
|---|---|
| 0 | Scan completed, no threats found |
| 1 | Scan completed, threats detected |
| 2 | Invalid arguments or configuration error |
| 3 | Scan aborted by user or timeout |
| 4 | Signature update required before scan |

## Troubleshooting

### Scan Hangs at "Analyzing Memory"

The memory analysis stage stalls when a protected driver blocks inspection.

1. Close memory-heavy applications such as virtual machines and backup agents.
2. Restart the machine and disable Fast Startup in Power Options so drivers unload cleanly.
3. Run the scan as Local Administrator from an elevated prompt.
4. If the stall persists, enable PreScan to inspect memory before Windows loads.

### Removal Fails with "Access Denied"

Malware or another product locks the target file during remediation.

1. Confirm the tool is running elevated.
2. Add the containing folder to exclusions, quarantine the item, and reboot.
3. Use PreScan on the next reboot to remove the item before locking processes start.
4. Check for a competing security product and add RogueKiller to its exclusions list.

### PreScan Does Not Launch After Reboot

The boot module is skipped when the boot entry is blocked or Secure Boot rejects it.

1. Verify PreScan is enabled in settings and confirm the scheduled reboot completes.
2. Check Secure Boot status and re-sign or trust the boot entry if prompted.
3. Disable the shutdown policy that removes boot entries on sign-out.
4. Re-enable PreScan and reboot once more to confirm the module loads.

### Signature Update Fails Behind a Proxy

Updates stall when the network requires an authenticated proxy.

1. Set the system proxy or configure the proxy in RogueKiller settings.
2. Confirm the update host is reachable from the machine.
3. Switch the update channel to Stable if the Beta endpoint is unavailable.
4. Export the update log from `%PROGRAMDATA%\RogueKiller\logs\` for support review.

## FAQ

### Does RogueKiller Premium replace my existing antivirus?

No. RogueKiller Premium is designed as a complementary remediation and second-opinion scanner. Run it alongside a primary antivirus and add exclusions where the two products overlap to avoid conflicts.

### What happens to files removed during a scan?

Detected items are moved to quarantine under `%APPDATA%\RogueKiller\quarantine\` unless permanent removal is configured. Quarantined files can be reviewed and restored before deletion.

### Can I automate scans from a management script?

Yes. The portable CLI scanner accepts flags for scan mode, removal policy, reporting, and silent operation, and returns distinct exit codes so scripts can react to detection results.

## Notes

RogueKiller is a trademark of Adlice Software. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. This page documents Roguekiller Premium behavior as observed on supported Windows builds; settings and detections depend on the version installed.