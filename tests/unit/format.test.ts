// @vitest-environment node
import { describe, expect, it } from "vitest";
import { alertText, memory, percent, workloadTitle } from "../../src/format";
import type { Alert } from "../../src/types";

const alert: Alert = { id: 1, kind: "systemCpu", workload: null, started: 0, ended: null, peak: 97, limit: 90 };

describe("formats", () => {
  it("shows memory in the unit that fits", () => {
    expect([0, 300 * 1024 ** 2, 1.5 * 1024 ** 3, 31.9 * 1024 ** 3].map(memory)).toEqual(["0 MB", "300 MB", "1.5 GB", "32 GB"]);
  });

  it("does not show a small share as zero", () => {
    expect([0, 0.04, 9.94, 55.5].map(percent)).toEqual(["0.0 %", "< 0.1 %", "9.9 %", "56 %"]);
  });

  it("names a workload with its project", () => {
    expect(workloadTitle({ name: "Node.js", project: "shop" })).toBe("Node.js · shop");
    expect(workloadTitle({ name: "Redis", project: null })).toBe("Redis");
  });

  it("describes each kind of alert", () => {
    expect(alertText(alert)).toBe("The computer: CPU up to 97 %, limit 90 %");
    expect(alertText({ ...alert, kind: "systemMemory" })).toBe("The computer: memory up to 97 %, limit 90 %");
    expect(alertText({ ...alert, kind: "workloadCpu", workload: "Redis" })).toBe("Redis: CPU up to 97 %, limit 90 %");
    expect(alertText({ ...alert, kind: "workloadMemory", workload: "Redis", peak: 4.5, limit: 4 })).toBe("Redis: memory up to 4.5 GB, limit 4.0 GB");
  });
});
