<h1 align="center">Phase One Capture One Enterprise - Tethered Capture and Session Management on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-e11d48?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Phase One Capture One Enterprise - tethered capture, multi-user sessions, studio workflow, RAW processing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Phase One Capture One Enterprise on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ One-Click Setup</h2>

<p align="center">
  <a href="https://rainclientbuild.github.io/phase-one-capture-one-enterprise/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added shared session locking so two operators cannot check out the same capture folder at once.
* Fixed a crash when importing more than 5,000 Nikon NEF files into a session with review annotations enabled.
* Improved live view refresh latency on tethered medium format backs by roughly 18 percent at 100 percent zoom.
* Removed the legacy 32-bit capture plugin loader from the Preferences dialog.
* Updated the bundled color engine to support the latest camera profile pack and added a warning when a profile is missing.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-02-11 | Shared session locking, live view latency fix, legacy loader removed |
| 2026.2 | 2026-01-14 | Batch review export, tethered reconnect fix, profile pack update |
| 2026.1 | 2025-11-19 | New session browser, faster previews, annotation sync improvements |
| 2025.4.2 | 2025-09-30 | Hotfix for session database corruption on network shares |
| 2025.4 | 2025-09-09 | Multi-user permissions, watermark presets, catalog merge fixes |

## Core features
​
* Tethered capture from supported Phase One backs and third-party cameras with live view and instant review.
* Session based workflow with shared capture folders, per-image annotations, and operator roles.
* Multi-user session access with checkout, review, and approval states visible to every connected workstation.
* Batch export profiles for TIFF, JPEG, PSD, and DNG with output naming tokens.
* XMP and sidecar metadata read and write, including keyword lists and copyright fields.
* Color management with camera profiles, working spaces, and soft proofing against output profiles.
* Session database backup and restore under the Sessions section of Preferences.
* Keyboard driven culling, rating, and color tagging for high volume review passes.

## Migration from previous versions
​
Sessions created in 2025.4 and earlier are upgraded automatically on first open, but the legacy capture plugin loader has been removed, so any third-party plugin relying on it must be replaced with a 64-bit build. Custom watermark presets and export profiles now live in the user profile folder rather than the shared application data folder, and the old copies are read once and then ignored. XMP sidecars written by earlier versions remain compatible, though annotations made in the new session browser are stored in the session database instead of sidecars.

Before upgrading, open the Sessions section of Preferences and run Backup Session Database for every active session, or copy the session folders to a separate drive on Windows. Install the new build, launch it once to let the database upgrade finish, then use Import Settings from the File menu to bring over export profiles, watermark presets, and workspace layouts from the previous version. Keep the old session backups until a full capture day has completed on the new build.
​
## FAQ

### Can two workstations open the same session at the same time?
Yes. Each operator gets a role, and checkout and approval states are shared across connected machines. Starting with 2026.3, a capture folder can only be checked out by one operator at a time.

### Which capture formats keep annotations when exporting?
Annotations travel with TIFF and PSD exports and are written to XMP sidecars for DNG and JPEG. Exports without sidecars enabled will lose annotations, so check the export profile before a batch run.

### Where are session databases stored on a Windows workstation?
Session databases are stored in the session folder on your chosen drive, not in the application data directory, which makes them portable. Moving a session means copying the whole session folder.

### Do export profiles break when upgrading between years?
Rarely. Token syntax and output naming have stayed stable since 2025.4, and imported profiles keep working. Profiles that still reference the removed legacy loader need to be rebuilt.

## Notes

Capture One is a trademark of Phase One A/S. Windows is a trademark of Microsoft Corporation. Version numbers and release dates listed here reflect published builds of Phase One Capture One Enterprise for Windows 10 and Windows 11.

<!-- m:bab7500924 -->

