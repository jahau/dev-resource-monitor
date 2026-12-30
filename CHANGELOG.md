# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.1] - 2026-12-30

### Security

- Updated `zbus` and `zvariant`, which send the notifications on Linux, to versions without
  RUSTSEC-2026-0724, RUSTSEC-2026-0740 and RUSTSEC-2026-0741.

## [0.1.0] - 2026-12-25

First version.

### Added

- CPU, memory, swap and process information on Windows and Linux without administrator rights.
- Workloads in the categories Docker, editors and IDEs, Node.js, databases, and build tools and languages.
- History for 5 minutes, 1 hour and 24 hours as charts and tables, kept in memory.
- Local alerts for the computer and for single workloads, optionally as system notifications.
- GPU load and memory where the driver offers them.
- Versioned settings.
- Installers for Windows x64 (NSIS) and Linux x64 (deb and AppImage).
- A demo with made-up data that runs in a browser.
