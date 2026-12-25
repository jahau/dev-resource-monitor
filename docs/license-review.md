# Licence review

Dev Resource Monitor is under the [MIT licence](../LICENSE). All components allow distribution together with it.

## In the application

| Component | Licence |
|---|---|
| [Tauri](https://tauri.app) and its notification plugin | MIT or Apache-2.0 |
| [sysinfo](https://github.com/GuillaumeGomez/sysinfo) | MIT |
| [@tauri-apps/api](https://www.npmjs.com/package/@tauri-apps/api) | MIT or Apache-2.0 |

Together with their dependencies they use these licences: MIT, Apache-2.0 (also with the LLVM exception), BSD-3-Clause, ISC,
Zlib, Unlicense, CC0-1.0, MIT-0, Unicode-3.0 and MPL-2.0.

- **MPL-2.0** applies to `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext` and `selectors`. They are used unchanged.
  This licence covers its own files only, and the notices link to their source.
- **WebKitGTK** (LGPL-2.1 and BSD) is not part of the deb package, which uses the one from the system. The AppImage contains it
  and other libraries from Ubuntu 24.04 as separate, replaceable files.
- **WebView2** is part of Windows. If it is missing, the installer downloads it from Microsoft.

The installers contain `LICENSE` and `THIRD-PARTY-LICENSES.html` with the texts of the Rust and npm components.
`scripts/third-party-notices.sh` generates it.

## For development only

The npm tools use MIT, Apache-2.0, BSD, ISC, BlueOak-1.0.0 and MPL-2.0. They are not distributed.

## Checks in CI

- `cargo deny` compares the licences and sources of all crates with [`deny.toml`](../deny.toml) and looks for known
  vulnerabilities.
- `cargo about` fails if a licence text is missing or not accepted.
- `npm run licenses` does the same for the npm packages.

The icon and the demo data were made for this project.
