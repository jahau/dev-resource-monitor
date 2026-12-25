# Dev Resource Monitor

[![CI](https://github.com/jahau/dev-resource-monitor/actions/workflows/ci.yml/badge.svg)](https://github.com/jahau/dev-resource-monitor/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/jahau/dev-resource-monitor)](https://github.com/jahau/dev-resource-monitor/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A desktop application for Windows and Linux that shows what your development tools cost in CPU and memory.
Instead of a list of 300 processes, you see workloads: the Node.js processes of one project, your editor with its
language servers, a database, Docker with its containers.

![Workloads of a made-up computer: two Node.js projects, VS Code, Rust, PostgreSQL, Docker and Redis](docs/screenshots/overview-light.png)

- **Processes are grouped into workloads** in the categories Docker, editors and IDEs, Node.js, databases, and build
  tools and languages. Node.js and language tools are separated by project.
- **History** of the whole computer and each workload for 5 minutes, 1 hour or 24 hours.
- **Local alerts** when the CPU or memory use of the computer or one workload stays high.
- **No administrator rights.** Processes whose details the system does not reveal are marked.
- **Nothing leaves the computer.** There are no network connections and no telemetry, and the history is only kept in memory.
- **It only watches.** The application cannot end or change a process.

> [!NOTE]
> The screenshots and the demo use made-up data.

## Try the demo

The demo runs the real user interface in a browser on made-up data. It requires [Node.js](https://nodejs.org) 22.12 or newer.

```console
git clone https://github.com/jahau/dev-resource-monitor
cd dev-resource-monitor
npm ci
npm run demo
```

Then open <http://127.0.0.1:1431>.

## Install

Download the file for your system from the [releases page](https://github.com/jahau/dev-resource-monitor/releases) and
compare it with `SHA256SUMS`:

| System | File | Notes |
|---|---|---|
| Windows 10 and 11, x64 | `…-setup.exe` | Installs for the current user, without administrator rights. |
| Ubuntu 24.04, Debian 13 or newer, x64 | `….deb` | The package manager installs WebKitGTK with it. Installing a package needs `sudo`; running does not. |
| Other Linux, x64 | `….AppImage` | Make it executable and start it. Needs glibc 2.39 or newer. |

The files are not signed, so Windows SmartScreen may warn about them.

## Use

1. Select a category to see only its workloads. Sort by any column.
2. Open a workload with the arrow in front of its name to see its processes.
3. Select the name of a workload to see its history. Point at a chart, or use the arrow keys in it, to read values.
4. Choose the sampling interval and the limits of alerts under **Settings**.

![The history of PostgreSQL over one hour](docs/screenshots/database-history.png)

CPU values are a share of the whole computer: on 8 logical CPUs, one fully used CPU is 12.5 %.

## Limits

- Containers are visible as processes on Linux. On Windows and with Docker Desktop they run in a virtual machine, which is
  shown as one workload.
- Memory that processes share is counted for each of them, so a workload with many processes looks larger than it is.
- Programs are recognised by name. An unknown program belongs to the workload that started it, or to "Other processes".
- GPU readings depend on the graphics card and its driver and cover the whole computer, not one workload.
- macOS is not built or tested.

More in [platform limitations](docs/platforms.md) and [how workloads are recognised](docs/workloads.md).

## Overhead

One sample took a median of 33 ms on a computer with 4 logical CPUs and 188 processes. At the
default interval of 2 seconds that is about 1.7 % of one logical CPU, or 0.4 % of the computer. The window itself adds to
that while it is open. See [sampling overhead](docs/overhead.md) for how to measure your own computer.

## Build

Requires [Rust](https://rustup.rs) 1.95 or newer, Node.js 22.12 or newer and the
[system libraries of Tauri](https://tauri.app/start/prerequisites/).

```console
npm ci
npm run tauri dev      # run it
npm run tauri build    # make the installers of this system
cargo test             # collector and classification
npm test               # user interface
```

See [CONTRIBUTING](CONTRIBUTING.md) for the rest.

## Licence

[MIT](LICENSE). The components it uses are listed in the [licence review](docs/license-review.md).
