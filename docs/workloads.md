# How workloads are recognised

A process is assigned by the first rule that fits:

1. **Helpers of an editor.** `rust-analyzer`, `gopls`, `clangd`, `tsserver`, the ESLint server and Pylance belong to the editor
   that started them.
2. **Its own program.** The file name decides, see the table. Names are compared without case and `.exe`.
3. **Its closest recognised ancestor.** A shell or browser that a Node.js script started counts as part of that script.
   A terminal inside an editor counts as part of the editor, but Node.js or Rust started from it is a workload of its own.
4. **Other processes.**

| Category | Recognised programs |
|---|---|
| Docker and containers | Docker, containerd, Podman, Kubernetes tools, and the virtual machine of WSL and Docker Desktop |
| Editors and IDEs | VS Code, Cursor, Windsurf, Zed, Sublime Text, the JetBrains IDEs, Android Studio, Visual Studio, Eclipse, Vim, Emacs, Helix |
| Node.js | Node.js with npm, pnpm, Yarn, esbuild and Turborepo; Bun; Deno |
| Databases | PostgreSQL, MySQL, MariaDB, MongoDB, Redis, Valkey, Memcached, SQL Server, ClickHouse, CockroachDB, InfluxDB, SQLite, Elasticsearch, Cassandra |
| Build tools and languages | Rust, Go, .NET, C and C++, Java, Git, Python, Ruby, PHP |

The full list is in [`classify.rs`](../crates/core/src/classify.rs).

**Python, Ruby, PHP and Java** also run parts of the operating system. They count as development only in a project folder,
in a container or with a known tool in their command line.

**A program in a container** is assigned by its own name: PostgreSQL in a container is in the category Databases and marked
"in a container". Unknown programs in containers belong to Docker or Podman.

## Projects

Node.js and language tools are separated by project. The project is the closest folder at or above the working directory
of the process with one of these: `.git`, `package.json`, `Cargo.toml`, `pyproject.toml`, `go.mod`, `pom.xml`,
`build.gradle`, `build.gradle.kts`, `composer.json`, `Gemfile`, `docker-compose.yml` or `compose.yaml`. The home folder is
never a project.

- Two projects whose folders have the same name are shown as one.
- In a monorepo each package with its own `package.json` is a project.
- The project is looked up when a process is first seen. It does not follow a later change of directory.

## Tools

A label such as `vite` or `pytest` next to a process comes from a fixed list that is compared with the first few words of
its command line. Other text from the command line is never shown.
