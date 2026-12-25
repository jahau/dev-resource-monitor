//! Decides which development workload a process belongs to.

use std::collections::{BTreeMap, HashMap};

use crate::collector::RawProcess;
use crate::model::{Category, ProcessInfo, Workload};

/// How many processes of "Other processes" are listed. All of them are counted.
const MAX_OTHER_LISTED: usize = 15;

/// Longer parent chains are treated as damaged data.
const MAX_DEPTH: usize = 64;

const OTHER_ID: &str = "other";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct App {
    category: Category,
    name: &'static str,
    /// Separate workloads per project folder.
    by_project: bool,
    /// System services also run on these, so they need another sign of development work.
    general_purpose: bool,
}

const fn app(category: Category, name: &'static str) -> App {
    App { category, name, by_project: false, general_purpose: false }
}

const fn project_app(category: Category, name: &'static str) -> App {
    App { category, name, by_project: true, general_purpose: false }
}

const fn interpreter(name: &'static str) -> App {
    App { category: Category::Tools, name, by_project: true, general_purpose: true }
}

/// Recognises a program by its lower-case file name without ".exe".
fn find_app(name: &str) -> Option<App> {
    use Category::{Containers, Databases, Editors, Node, Tools};
    let found = match name {
        "dockerd" | "docker" | "docker-proxy" | "docker-compose" | "docker desktop" | "docker-desktop" | "containerd" | "ctr"
        | "runc" | "buildkitd" | "docker-buildx" | "docker-init" => app(Containers, "Docker"),
        "podman" | "conmon" | "buildah" | "crun" => app(Containers, "Podman"),
        "kubelet" | "k3s" | "k3s-server" | "minikube" | "kind" | "kubectl" => app(Containers, "Kubernetes"),
        "vmmem" | "vmmemwsl" => app(Containers, "WSL and Docker virtual machine"),

        "code" | "code-insiders" | "code-tunnel" | "codium" | "vscodium" => app(Editors, "VS Code"),
        "cursor" => app(Editors, "Cursor"),
        "windsurf" => app(Editors, "Windsurf"),
        "zed" | "zed-editor" => app(Editors, "Zed"),
        "sublime_text" => app(Editors, "Sublime Text"),
        "idea" | "idea64" => app(Editors, "IntelliJ IDEA"),
        "pycharm" | "pycharm64" => app(Editors, "PyCharm"),
        "webstorm" | "webstorm64" => app(Editors, "WebStorm"),
        "phpstorm" | "phpstorm64" => app(Editors, "PhpStorm"),
        "rider" | "rider64" | "rider.backend" => app(Editors, "Rider"),
        "clion" | "clion64" => app(Editors, "CLion"),
        "goland" | "goland64" => app(Editors, "GoLand"),
        "rustrover" | "rustrover64" => app(Editors, "RustRover"),
        "datagrip" | "datagrip64" => app(Editors, "DataGrip"),
        "studio" | "studio64" => app(Editors, "Android Studio"),
        "devenv" | "servicehub.host.dotnet.x64" => app(Editors, "Visual Studio"),
        "eclipse" => app(Editors, "Eclipse"),
        "vim" | "nvim" | "gvim" => app(Editors, "Vim"),
        "emacs" => app(Editors, "Emacs"),
        "hx" | "helix" => app(Editors, "Helix"),

        "node" | "nodejs" | "npm" | "npx" | "pnpm" | "yarn" | "corepack" | "esbuild" | "turbo" | "next-server" => {
            project_app(Node, "Node.js")
        }
        "bun" | "bunx" => project_app(Node, "Bun"),
        "deno" => project_app(Node, "Deno"),

        "postgres" | "postmaster" | "pg_ctl" | "psql" => app(Databases, "PostgreSQL"),
        "mysqld" | "mysql" => app(Databases, "MySQL"),
        "mariadbd" | "mariadb" => app(Databases, "MariaDB"),
        "mongod" | "mongos" | "mongosh" => app(Databases, "MongoDB"),
        "redis-server" | "redis-sentinel" | "redis-cli" => app(Databases, "Redis"),
        "valkey-server" | "valkey-cli" => app(Databases, "Valkey"),
        "memcached" => app(Databases, "Memcached"),
        "sqlservr" => app(Databases, "SQL Server"),
        "clickhouse" | "clickhouse-server" => app(Databases, "ClickHouse"),
        "cockroach" => app(Databases, "CockroachDB"),
        "influxd" => app(Databases, "InfluxDB"),
        "sqlite3" => app(Databases, "SQLite"),

        "cargo" | "rustc" | "rust-analyzer" | "rustup" | "clippy-driver" | "rustdoc" => project_app(Tools, "Rust"),
        "go" | "gopls" | "dlv" => project_app(Tools, "Go"),
        "dotnet" | "msbuild" | "vbcscompiler" => project_app(Tools, ".NET"),
        "gcc" | "g++" | "cc1" | "cc1plus" | "clang" | "clang++" | "clangd" | "cl" | "ld" | "lld" | "ld.lld" | "mold" | "link"
        | "cmake" | "ninja" | "make" | "gdb" | "lldb" => project_app(Tools, "C and C++"),
        "javac" | "gradle" | "mvn" | "mvnd" | "kotlinc" => project_app(Tools, "Java"),
        "git" | "gh" | "git-lfs" => project_app(Tools, "Git"),
        "java" => interpreter("Java"),
        "ruby" => interpreter("Ruby"),
        "php" | "php-fpm" => interpreter("PHP"),
        "python" | "pythonw" | "uv" | "ipython" => interpreter("Python"),
        _ if name.starts_with("containerd-shim") || name.starts_with("com.docker.") => app(Containers, "Docker"),
        // Node.js renames its main thread, and only that name is visible for processes of other users.
        _ if name.starts_with("node-mainthread") => project_app(Node, "Node.js"),
        _ if name.strip_prefix("python").is_some_and(is_version) => interpreter("Python"),
        _ if name.strip_prefix("php-fpm").is_some_and(is_version) => interpreter("PHP"),
        _ => return None,
    };
    Some(found)
}

fn is_version(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit() || c == '.')
}

/// Databases that run on a general-purpose program.
fn app_from_tool(tool: Option<&str>) -> Option<App> {
    match tool? {
        "elasticsearch" => Some(app(Category::Databases, "Elasticsearch")),
        "cassandra" => Some(app(Category::Databases, "Cassandra")),
        _ => None,
    }
}

/// Language tools that editors start for themselves.
fn is_editor_helper(process: &RawProcess) -> bool {
    matches!(process.tool, Some("tsserver" | "eslint-server" | "pylance"))
        || matches!(normalise(&process.name).as_str(), "rust-analyzer" | "gopls" | "clangd")
}

/// Tools to recognise in the command line of an interpreter.
const TOOLS: &[&str] = &[
    "angular",
    "astro",
    "cassandra",
    "celery",
    "cypress",
    "django",
    "elasticsearch",
    "electron",
    "eslint",
    "eslint-server",
    "expo",
    "flask",
    "gradle",
    "gunicorn",
    "jest",
    "jupyter",
    "kafka",
    "maven",
    "mypy",
    "next",
    "nodemon",
    "npm",
    "npx",
    "nuxt",
    "nx",
    "parcel",
    "pip",
    "playwright",
    "pm2",
    "pnpm",
    "prettier",
    "pylance",
    "pytest",
    "rails",
    "react-scripts",
    "rollup",
    "storybook",
    "tailwindcss",
    "ts-node",
    "tsc",
    "tsserver",
    "tsx",
    "turbo",
    "uvicorn",
    "vite",
    "vitest",
    "webpack",
    "webpack-dev-server",
    "yarn",
];

/// Different spellings of tools in [`TOOLS`].
const ALIASES: &[(&str, &str)] = &[
    ("npm-cli", "npm"),
    ("npx-cli", "npx"),
    ("manage", "django"),
    ("eslintserver", "eslint-server"),
    ("langserver.index", "pylance"),
    ("org.elasticsearch.server", "elasticsearch"),
    ("org.elasticsearch.bootstrap.elasticsearch", "elasticsearch"),
    ("org.apache.cassandra.service.cassandradaemon", "cassandra"),
    ("kafka.kafka", "kafka"),
    ("org.gradle.launcher.daemon.bootstrap.gradledaemon", "gradle"),
    ("org.codehaus.plexus.classworlds.launcher.launcher", "maven"),
    ("ng", "angular"),
    ("jupyter-lab", "jupyter"),
    ("jupyter-notebook", "jupyter"),
    ("ipykernel_launcher", "jupyter"),
];

/// Finds a known tool in the arguments of a process.
///
/// The result is always one of the fixed words above, never text from the command line, so passwords and
/// tokens in arguments cannot reach the rest of the program.
pub fn tool_from_args<'a>(args: impl Iterator<Item = &'a str>) -> Option<&'static str> {
    // The script or module comes early. Later arguments are the program's own.
    let words = args.skip(1).filter(|a| !a.starts_with('-') && !a.contains('=') && !a.contains("://"));
    words.take(4).find_map(|arg| {
        let mut parts = arg.rsplit(['/', '\\']);
        let file = parts.next().map(tool_name)?;
        // "node_modules/vite/bin/vite.js", "node_modules/next/dist/bin/next"
        file.or_else(|| parts.take_while(|p| *p != "node_modules").filter_map(tool_name).last())
    })
}

fn tool_name(part: &str) -> Option<&'static str> {
    let lower = part.to_ascii_lowercase();
    let stem = [".js", ".mjs", ".cjs", ".py", ".exe", ".cmd"].iter().find_map(|e| lower.strip_suffix(e)).unwrap_or(&lower);
    TOOLS.iter().find(|t| **t == stem).or_else(|| ALIASES.iter().find(|(alias, _)| *alias == stem).map(|(_, tool)| tool)).copied()
}

fn normalise(name: &str) -> String {
    let lower = name.trim_end_matches(" (deleted)").to_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_owned()
}

/// The workload a process belongs to, before processes are added up.
#[derive(Clone, Debug, PartialEq)]
struct Group {
    category: Category,
    name: &'static str,
    project: Option<String>,
}

impl Group {
    fn id(&self) -> String {
        match &self.project {
            Some(project) => format!("{}/{project}", self.name),
            None => self.name.to_owned(),
        }
    }
}

/// Groups processes. A process that is not recognised itself belongs to the workload of its closest
/// recognised ancestor: a shell or browser that a Node.js script started counts as part of that script.
pub fn group(processes: &[RawProcess]) -> Vec<Workload> {
    let by_pid: HashMap<u32, &RawProcess> = processes.iter().map(|p| (p.pid, p)).collect();
    let mut workloads: BTreeMap<String, Workload> = BTreeMap::new();
    for process in processes {
        let ancestors = ancestors(process, &by_pid);
        let in_container = ancestors.iter().any(|a| is_container_root(a));
        let group = find_group(process, &ancestors, in_container);
        let (id, category, name, project) = match group {
            Some(g) => (g.id(), g.category, g.name, g.project),
            None => (OTHER_ID.to_owned(), Category::Other, "Other processes", None),
        };
        let workload = workloads.entry(id.clone()).or_insert_with(|| Workload {
            id,
            category,
            name: name.to_owned(),
            project,
            cpu_percent: 0.0,
            memory_bytes: 0,
            process_count: 0,
            processes: Vec::new(),
        });
        workload.cpu_percent += process.cpu_percent;
        workload.memory_bytes += process.memory_bytes;
        workload.process_count += 1;
        workload.processes.push(ProcessInfo {
            pid: process.pid,
            name: process.name.clone(),
            tool: process.tool,
            cpu_percent: process.cpu_percent,
            memory_bytes: process.memory_bytes,
            in_container,
            limited: process.limited,
        });
    }
    let mut workloads: Vec<Workload> = workloads.into_values().collect();
    for workload in &mut workloads {
        workload.processes.sort_by_key(|p| (std::cmp::Reverse(p.memory_bytes), p.pid));
        if workload.category == Category::Other {
            workload.processes.truncate(MAX_OTHER_LISTED);
        }
    }
    workloads.sort_by_key(|w| (w.category == Category::Other, std::cmp::Reverse(w.memory_bytes)));
    workloads
}

fn find_group(process: &RawProcess, ancestors: &[&RawProcess], in_container: bool) -> Option<Group> {
    if is_editor_helper(process)
        && let Some(editor) =
            ancestors.iter().find_map(|a| own_group(a, in_container)).filter(|g| g.category == Category::Editors)
    {
        return Some(editor);
    }
    std::iter::once(process).chain(ancestors.iter().copied()).find_map(|p| own_group(p, in_container))
}

fn own_group(process: &RawProcess, in_container: bool) -> Option<Group> {
    let app = app_from_tool(process.tool).or_else(|| find_app(&normalise(&process.name)))?;
    let is_development = process.project.is_some() || process.tool.is_some() || in_container;
    if app.general_purpose && !is_development {
        return None;
    }
    let project = if app.by_project { process.project.clone() } else { None };
    Some(Group { category: app.category, name: app.name, project })
}

fn is_container_root(process: &RawProcess) -> bool {
    let name = normalise(&process.name);
    name.starts_with("containerd-shim") || name == "conmon"
}

fn ancestors<'a>(process: &RawProcess, by_pid: &HashMap<u32, &'a RawProcess>) -> Vec<&'a RawProcess> {
    let mut result: Vec<&RawProcess> = Vec::new();
    let mut child = (process.pid, process.start_time);
    let mut next = process.parent;
    while let Some(parent) = next.and_then(|pid| by_pid.get(&pid)) {
        // A "parent" that started later has taken over the number of the real parent, which has ended.
        if result.len() >= MAX_DEPTH || parent.pid == child.0 || parent.start_time > child.1 {
            break;
        }
        result.push(parent);
        child = (parent.pid, parent.start_time);
        next = parent.parent;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(pid: u32, parent: u32, name: &str) -> RawProcess {
        RawProcess {
            pid,
            parent: (parent != 0).then_some(parent),
            start_time: u64::from(pid),
            name: name.to_owned(),
            cpu_percent: 1.0,
            memory_bytes: 100,
            ..RawProcess::default()
        }
    }

    fn with(mut p: RawProcess, tool: Option<&'static str>, project: Option<&str>) -> RawProcess {
        p.tool = tool;
        p.project = project.map(str::to_owned);
        p
    }

    fn category_of(workloads: &[Workload], pid: u32) -> (Category, &str) {
        let w = workloads.iter().find(|w| w.processes.iter().any(|p| p.pid == pid)).expect("process is listed");
        (w.category, &w.id)
    }

    #[test]
    fn recognises_programs_on_linux_and_windows() {
        for (name, category) in [
            ("dockerd", Category::Containers),
            ("com.docker.backend.exe", Category::Containers),
            ("vmmemWSL", Category::Containers),
            ("Code.exe", Category::Editors),
            ("idea64.exe", Category::Editors),
            ("node", Category::Node),
            ("node (deleted)", Category::Node),
            ("bun.exe", Category::Node),
            ("postgres", Category::Databases),
            ("sqlservr.exe", Category::Databases),
            ("rustc", Category::Tools),
            ("firefox", Category::Other),
            ("nodes", Category::Other),
            ("", Category::Other),
        ] {
            assert_eq!(category_of(&group(&[process(1, 0, name)]), 1).0, category, "{name}");
        }
    }

    #[test]
    fn unknown_children_belong_to_their_closest_known_ancestor() {
        let workloads = group(&[
            process(1, 0, "systemd"),
            process(2, 1, "code"),
            process(3, 2, "bash"),
            with(process(4, 3, "node"), Some("vite"), Some("shop")),
            process(5, 4, "sh"),
            process(6, 5, "chrome"),
            process(7, 1, "firefox"),
        ]);
        assert_eq!(category_of(&workloads, 3), (Category::Editors, "VS Code"));
        assert_eq!(category_of(&workloads, 6), (Category::Node, "Node.js/shop"));
        assert_eq!(category_of(&workloads, 7), (Category::Other, "other"));
        let shop = workloads.iter().find(|w| w.id == "Node.js/shop").unwrap();
        assert_eq!((shop.process_count, shop.memory_bytes, shop.cpu_percent), (3, 300, 3.0));
        assert_eq!(workloads.last().unwrap().category, Category::Other);
    }

    #[test]
    fn projects_are_separate_workloads() {
        let workloads = group(&[
            with(process(1, 0, "node"), None, Some("shop")),
            with(process(2, 0, "node"), None, Some("api")),
            process(3, 0, "node"),
        ]);
        let mut ids: Vec<_> = workloads.iter().map(|w| w.id.as_str()).collect();
        ids.sort_unstable();
        assert_eq!(ids, ["Node.js", "Node.js/api", "Node.js/shop"]);
    }

    #[test]
    fn language_servers_count_towards_the_editor_that_started_them() {
        let server = |pid, parent| with(process(pid, parent, "node"), Some("tsserver"), Some("shop"));
        let workloads = group(&[process(1, 0, "code"), server(2, 1), process(3, 1, "rust-analyzer"), server(4, 0)]);
        assert_eq!(category_of(&workloads, 2).0, Category::Editors);
        assert_eq!(category_of(&workloads, 3).0, Category::Editors);
        assert_eq!(category_of(&workloads, 4).0, Category::Node);
    }

    #[test]
    fn processes_in_containers_keep_their_own_category() {
        let workloads = group(&[
            process(1, 0, "containerd-shim-runc-v2"),
            process(2, 1, "postgres"),
            process(3, 1, "nginx"),
            process(4, 1, "python3.12"),
        ]);
        assert_eq!(category_of(&workloads, 2), (Category::Databases, "PostgreSQL"));
        assert_eq!(category_of(&workloads, 3), (Category::Containers, "Docker"));
        assert_eq!(category_of(&workloads, 4), (Category::Tools, "Python"));
        assert!(workloads.iter().flat_map(|w| &w.processes).all(|p| p.in_container == (p.pid != 1)));
    }

    #[test]
    fn system_services_on_interpreters_are_not_development() {
        let workloads = group(&[process(1, 0, "python3"), with(process(2, 0, "python3"), None, Some("tool"))]);
        assert_eq!(category_of(&workloads, 1).0, Category::Other);
        assert_eq!(category_of(&workloads, 2).0, Category::Tools);
        let search = with(process(3, 0, "java"), Some("elasticsearch"), None);
        assert_eq!(category_of(&group(&[search]), 3).0, Category::Databases);
    }

    #[test]
    fn damaged_parent_information_is_survived() {
        let mut first = process(1, 2, "sh");
        let mut second = process(2, 1, "sh");
        (first.start_time, second.start_time) = (5, 5);
        assert_eq!(group(&[first, second, process(3, 3, "sh"), process(4, 999, "sh")])[0].process_count, 4);
        // The number of a finished parent was given to a newer, unrelated process.
        let mut reused = process(10, 0, "code");
        reused.start_time = 50;
        assert_eq!(category_of(&group(&[reused, process(11, 10, "firefox")]), 11).0, Category::Other);
    }

    #[test]
    fn only_the_largest_other_processes_are_listed_but_all_are_counted() {
        let many: Vec<_> = (1..=40).map(|i| process(i, 0, "service")).collect();
        let workloads = group(&many);
        assert_eq!(workloads[0].process_count, 40);
        assert_eq!(workloads[0].processes.len(), MAX_OTHER_LISTED);
    }

    #[test]
    fn tools_are_found_in_command_lines() {
        for (line, tool) in [
            ("node /home/me/shop/node_modules/vite/bin/vite.js --port 3000", Some("vite")),
            ("node /home/me/shop/node_modules/.bin/next dev", Some("next")),
            ("node /srv/node_modules/typescript/lib/tsserver.js", Some("tsserver")),
            ("node C:\\shop\\node_modules\\jest\\bin\\jest.js", Some("jest")),
            ("node /usr/lib/node_modules/npm/bin/npm-cli.js run dev", Some("npm")),
            ("node /srv/node_modules/webpack/lib/index.js", Some("webpack")),
            ("python manage.py runserver", Some("django")),
            ("python -m pytest -q", Some("pytest")),
            ("java -Xmx1g -Dx=1 -m org.elasticsearch.server/org.elasticsearch.bootstrap.Elasticsearch", Some("elasticsearch")),
            ("java -Xmx1g org.elasticsearch.bootstrap.Elasticsearch", Some("elasticsearch")),
            ("node server.js", None),
            ("node server.js a b c vite", None),
            ("vite", None),
            ("", None),
        ] {
            assert_eq!(tool_from_args(line.split(' ')), tool, "{line}");
        }
    }

    #[test]
    fn arguments_never_reach_the_result() {
        let line = ["node", "server.js", "--password=vite", "hunter2", "postgres://app:next@db/x", "/home/ada/secret-plan"];
        assert_eq!(tool_from_args(line.into_iter()), None);
    }
}
