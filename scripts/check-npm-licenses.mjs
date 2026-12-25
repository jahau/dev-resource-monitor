// Checks the licences of every npm package in package-lock.json against an
// allow-list and prints a summary. Runtime packages (bundled into the app) and
// development-only packages are listed separately. See docs/license-review.md.
//
// Usage: node scripts/check-npm-licenses.mjs

import { readFileSync } from "node:fs";

const ALLOWED = new Set([
  "MIT",
  "Apache-2.0",
  "Apache-2.0 OR MIT",
  "MIT OR Apache-2.0",
  "ISC",
  "BSD-2-Clause",
  "BSD-3-Clause",
  "0BSD",
  "BlueOak-1.0.0",
  "CC0-1.0",
  "MPL-2.0",
]);

// Packages whose licence is only allowed in development tooling (never bundled).
const DEV_ONLY_LICENSES = new Set(["MPL-2.0"]);

const lock = JSON.parse(readFileSync(new URL("../package-lock.json", import.meta.url), "utf8"));
const problems = [];
const counts = { runtime: new Map(), dev: new Map() };

for (const [path, pkg] of Object.entries(lock.packages ?? {})) {
  if (path === "" || !path.includes("node_modules/")) {
    continue;
  }
  const name = path.slice(path.lastIndexOf("node_modules/") + "node_modules/".length);
  const license = typeof pkg.license === "string" ? pkg.license : JSON.stringify(pkg.license ?? null);
  const scope = pkg.dev || pkg.devOptional ? "dev" : "runtime";
  counts[scope].set(license, (counts[scope].get(license) ?? 0) + 1);
  if (!ALLOWED.has(license)) {
    problems.push(`${name}@${pkg.version}: licence ${license} is not on the allow-list`);
  } else if (scope === "runtime" && DEV_ONLY_LICENSES.has(license)) {
    problems.push(`${name}@${pkg.version}: licence ${license} is allowed for development tools only`);
  }
}

for (const scope of ["runtime", "dev"]) {
  const total = [...counts[scope].values()].reduce((a, b) => a + b, 0);
  console.log(`${scope} packages: ${total}`);
  for (const [license, n] of [...counts[scope]].sort((a, b) => b[1] - a[1])) {
    console.log(`  ${license}: ${n}`);
  }
}

if (problems.length > 0) {
  console.error(problems.join("\n"));
  process.exit(1);
}
console.log("npm licences ok");
