# Contributing

Issues and pull requests are welcome. Look at your screenshots first: they show the names of your projects.

## Ground rules

- **Command lines, environment variables and paths stay in the collector.** `RawProcess` has no field for them, and it
  stays that way. New tools are recognised with a word in the fixed list in `classify.rs`.
- **The application only watches.** Do not add a way to end, change or start processes.
- **No administrator rights.** A missing permission is a normal case that needs a test.
- **No network code or telemetry.**
- **A metric that some computers lack is optional.** Say why it is missing instead of showing zero.

## Structure

| Folder | Content |
|---|---|
| `crates/core` | Collector, classification, history, alerts and settings. No user interface. |
| `src-tauri` | The desktop application: one sampling thread and four commands. |
| `src` | The user interface in TypeScript, without a framework. |

`tests/fixtures/interface.json` describes the data between Rust and TypeScript, and the tests of both sides check it.
After a deliberate change run `UPDATE_FIXTURES=1 cargo test` and adapt `src/types.ts`.

## Checks

```console
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run typecheck
npm run lint
npm test
npm run test:browser      # needs Google Chrome
npm run screenshots       # after changing the user interface
```

`cargo` leaves out the desktop application unless you add `--workspace`, because it needs the system libraries of Tauri.

Use a conventional prefix for commits (`feat:`, `fix:`, `docs:`, `test:`, `build:`, `ci:`) and update `CHANGELOG.md`.
Contributions are licensed under the [MIT licence](LICENSE).
