#!/usr/bin/env bash
# Generate the third-party licence notices that the installers contain.
#
# Usage: bash scripts/third-party-notices.sh OUT_DIR
#
# Writes OUT_DIR/THIRD-PARTY-LICENSES.html: the crates linked into the application and the npm
# packages bundled into its user interface (package.json "dependencies").
# Uses cargo-about 0.9 (about.toml, about.hbs) and Cargo.lock, for the two release targets.
# Run `npm ci` first: the npm licence texts are read from node_modules. The output depends
# only on the lock files, so CI and a local run produce the same files.
# Runs in Linux and Git Bash; needs cargo-about (`cargo install --locked cargo-about
# --version 0.9.3 --features cli`) and Python 3.8+.
set -euo pipefail

if [ "$#" -ne 1 ]; then
    echo "usage: bash scripts/third-party-notices.sh OUT_DIR" >&2
    exit 2
fi
out=$1
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)

python=
for candidate in python3 python; do
    if "$candidate" -c 'import sys; sys.exit(sys.version_info < (3, 8))' >/dev/null 2>&1; then
        python=$candidate
        break
    fi
done
if [ -z "$python" ]; then
    echo "error: Python 3.8 or newer is required" >&2
    exit 1
fi

mkdir -p "$out"
log=$(mktemp)
trap 'rm -f "$log"' EXIT

generate() { # MANIFEST OUTPUT
    if ! cargo about generate --locked --fail -c "$root/about.toml" -m "$1" -o "$2" \
        "$root/about.hbs" 2> "$log"; then
        cat "$log" >&2
        exit 1
    fi
    cat "$log" >&2
    # cargo-about only warns about some problems, such as a licence it cannot identify.
    if grep -q 'WARN' "$log"; then
        echo "error: cargo-about reported warnings" >&2
        exit 1
    fi
}

generate "$root/src-tauri/Cargo.toml" "$out/THIRD-PARTY-LICENSES.html"

# Add the licences of the npm packages that are bundled into the app's UI.
"$python" -I - "$root" "$out/THIRD-PARTY-LICENSES.html" <<'PY'
import html
import json
import os
import sys

root, notices = sys.argv[1:3]
MARKER = "<!-- npm packages -->"


def fail(message):
    sys.exit(f"error: {message}")


with open(os.path.join(root, "package.json"), encoding="utf-8") as f:
    dependencies = sorted(json.load(f).get("dependencies", {}))
if not dependencies:
    fail("package.json has no runtime dependencies; update this script")

sections = ["<h2>npm packages in the user interface</h2>"]
for name in dependencies:
    directory = os.path.join(root, "node_modules", *name.split("/"))
    try:
        with open(os.path.join(directory, "package.json"), encoding="utf-8") as f:
            package = json.load(f)
    except OSError:
        fail(f"{directory} not found; run `npm ci` first")
    licence_files = sorted(
        entry for entry in os.listdir(directory)
        if entry.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE"))
    )
    if not licence_files:
        fail(f"{name} has no licence file")
    sections.append("<section>")
    sections.append(
        f"<h3>{html.escape(name)} {html.escape(package['version'])} "
        f"({html.escape(package.get('license', 'see below'))})</h3>"
    )
    sections.append(
        f'<p><a href="https://www.npmjs.com/package/{html.escape(name)}/v/'
        f'{html.escape(package["version"])}">npmjs.com/package/{html.escape(name)}</a></p>'
    )
    for licence_file in licence_files:
        with open(os.path.join(directory, licence_file), encoding="utf-8") as f:
            text = f.read().replace("\r\n", "\n")
        sections.append(f"<p>{html.escape(licence_file)}:</p>")
        sections.append(f"<pre>{html.escape(text)}</pre>")
    sections.append("</section>")

with open(notices, encoding="utf-8", newline="") as f:
    page = f.read()
if page.count(MARKER) != 1:
    fail(f"{notices} does not contain {MARKER!r} once; check about.hbs")
page = page.replace(MARKER, "\n".join(sections))
with open(notices, "w", encoding="utf-8", newline="\n") as f:
    f.write(page)
PY

ls -l "$out/THIRD-PARTY-LICENSES.html"
