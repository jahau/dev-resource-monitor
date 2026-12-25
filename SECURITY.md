# Security and privacy

## What the application reads

For each process: number, parent, start time, program file, working directory, command line, CPU and memory use. Environment
variables are never requested.

- **Command lines** can contain passwords and tokens. They are compared with a fixed list of tool names, such as `vite`
  or `pytest`. Only a word from that list is kept, never text from the command line.
- **Working directories** are used to find the project. Only the name of the project folder is kept, not its path.
- **Program files** are reduced to the file name.

The system library that reads the processes holds the command line and the paths in the memory of the application while a process
runs. They are not shown, stored, logged or sent to the user interface. A test starts a process with a secret in its
arguments and environment and checks that neither appears in the data for the interface.

## What the application stores

Only the settings: `settings.json` in the configuration folder of the user, with a version number. The history and the
alerts are in memory and are gone when the application ends. System notifications contain the name of a workload and its
project, and the desktop may keep them.

## What the application cannot do

- It makes no network connections, and no HTTP client is built in. The content security policy of the window allows no outside address.
- The window can call four commands: read the current state, read history, save settings and clear ended alerts.
- No command ends, changes or starts a process.
- It does not ask for administrator rights. Running it with them shows more details but is not needed.

Screenshots show the names of your projects and programs. Look at them before you share them.

## Reporting a vulnerability

Please report security issues privately through
[GitHub Security Advisories](https://github.com/jahau/dev-resource-monitor/security/advisories/new) and not in a public issue.
A way to get text from a command line or an environment variable into the interface, the settings or a log is always a
security issue.
