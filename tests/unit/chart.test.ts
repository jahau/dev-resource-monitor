import { describe, expect, it } from "vitest";
import { Chart, scale, segments } from "../../src/chart";
import type { ChartOptions, Series } from "../../src/chart";

const every = (step: number, count: number, from = 0): Series[] => Array.from({ length: count }, (_, i) => ({ time: from + i * step, value: i }));

const options: ChartOptions = { title: "CPU", color: "--cpu", max: 100, minMax: 4, unit: 1, format: (v) => `${v} %`, from: 0, to: 18_000 };

describe("scale", () => {
  it("has round ticks that reach the highest value", () => {
    expect(scale(100, 1)).toEqual([0, 25, 50, 75, 100]);
    expect(scale(5.6, 1)).toEqual([0, 2, 4, 6]);
    expect(scale(32 * 1024 ** 3, 1024 ** 3).map((t) => t / 1024 ** 3)).toEqual([0, 10, 20, 30, 40]);
    for (const max of [0.3, 1, 7, 33, 480, 9999]) {
      const ticks = scale(max, 1);
      expect(ticks.at(-1)).toBeGreaterThanOrEqual(max * (1 - 1e-9));
      expect(ticks.length).toBeLessThanOrEqual(6);
    }
  });

  it("survives zero", () => {
    expect(scale(0, 1).every(Number.isFinite)).toBe(true);
  });
});

describe("segments", () => {
  it("breaks the line where samples are missing", () => {
    expect(segments([...every(2000, 10), ...every(2000, 10, 600_000)]).map((s) => s.length)).toEqual([10, 10]);
  });

  it("does not break at a small delay or with few points", () => {
    expect(segments([...every(2000, 10), ...every(2000, 10, 26_000)])).toHaveLength(1);
    expect(segments([])).toEqual([]);
    expect(segments(every(1, 1))).toHaveLength(1);
  });
});

describe("Chart", () => {
  it("waits for two points", () => {
    const chart = new Chart("test");
    chart.update(every(2000, 1), options);
    expect(chart.element.textContent).toContain("Collecting data");
    chart.update(every(2000, 2), options);
    expect(chart.element.querySelectorAll("path.line")).toHaveLength(1);
  });

  it("labels five minutes without skipping one", () => {
    const chart = new Chart("test");
    const from = new Date(2026, 4, 4, 14, 25, 40).getTime();
    chart.update(every(2000, 151, from), { ...options, from, to: from + 300_000 });
    const labels = [...chart.element.querySelectorAll("text")].map((t) => t.textContent).filter((t) => t.includes(":"));
    expect(labels).toEqual(["14:25", "14:26", "14:27", "14:28", "14:29", "14:30"]);
  });

  it("reads values with the arrow keys and keeps the place when data arrives", () => {
    const chart = new Chart("test");
    document.body.replaceChildren(chart.element);
    chart.update(every(2000, 10), options);
    const press = (key: string) => chart.element.querySelector("svg")?.dispatchEvent(new KeyboardEvent("keydown", { key }));
    const tooltip = () => chart.element.querySelector(".tooltip strong")?.textContent;
    chart.element.querySelector("svg")?.focus();
    press("ArrowLeft");
    press("ArrowLeft");
    expect(tooltip()).toBe("8 %");
    chart.update(every(2000, 11), { ...options, to: 20_000 });
    expect(tooltip()).toBe("8 %");
    press("ArrowRight");
    expect(tooltip()).toBe("9 %");
  });
});
