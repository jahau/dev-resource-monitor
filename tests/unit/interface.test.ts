// @vitest-environment node
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { createDemoBackend, demoSettings, demoSnapshot } from "../../src/demo";

// Written by the Rust tests, so a change on one side only makes one of the two test suites fail.
const fixture = JSON.parse(readFileSync("tests/fixtures/interface.json", "utf8")) as Record<string, unknown>;

/** The names and basic types of all fields. Lists are described by their first item. */
function shape(value: unknown): unknown {
  if (Array.isArray(value)) {
    return value.length > 0 ? [shape(value[0])] : [];
  }
  if (value !== null && typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value)
        .sort(([a], [b]) => a.localeCompare(b))
        .map(([key, inner]) => [key, shape(inner)]),
    );
  }
  return value === null || typeof value === "string" ? "text or null" : typeof value;
}

/** Fields that may be missing on some computers have either their type or null. */
function withoutNullable(value: unknown): unknown {
  return JSON.parse(JSON.stringify(shape(value), (key, inner: unknown) => (key === "ended" || key === "memoryUsed" || key === "memoryTotal" ? undefined : inner)));
}

describe("the interface between Rust and TypeScript", () => {
  it("has the same fields in the snapshot and the settings", () => {
    expect(withoutNullable(demoSnapshot(1_700_000_000_000))).toEqual(withoutNullable(fixture["snapshot"]));
    expect(shape(demoSettings())).toEqual(shape(fixture["settings"]));
  });

  it("has the same fields in alerts and history", async () => {
    const backend = createDemoBackend(1_700_000_000_000);
    expect(withoutNullable((await backend.start()).sample?.alerts)).toEqual(withoutNullable(fixture["alerts"]));
    expect(shape(await backend.history(null, "5m"))).toEqual(shape(fixture["history"]));
  });

  it("starts with the same default settings", () => {
    expect(demoSettings()).toEqual(fixture["settings"]);
  });
});
