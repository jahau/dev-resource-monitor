import { beforeEach, describe, expect, it, vi } from "vitest";
import { startApp } from "../../src/app";
import { createDemoBackend, demoSettings, demoSnapshot } from "../../src/demo";
import type { Backend, Sample, Settings, Start } from "../../src/types";

const TIME = 1_700_000_000_000;

/** The demo backend with parts replaced, and handles for sending events. */
function fake(change: Partial<Start> = {}, methods: Partial<Backend> = {}) {
  const demo = createDemoBackend(TIME);
  let onSample: (sample: Sample) => void = () => undefined;
  let onFailure: (problem: string) => void = () => undefined;
  const backend: Backend = {
    ...demo,
    start: async () => ({ ...(await demo.start()), ...change }),
    history: vi.fn(demo.history),
    onSample: (handler) => {
      onSample = handler;
      return Promise.resolve();
    },
    onFailure: (handler) => {
      onFailure = handler;
      return Promise.resolve();
    },
    ...methods,
  };
  return { backend, send: (sample: Sample) => onSample(sample), fail: (problem: string) => onFailure(problem) };
}

let root: HTMLElement;
beforeEach(() => {
  root = document.createElement("div");
  document.body.replaceChildren(root);
  // jsdom has no modal dialogs.
  HTMLDialogElement.prototype.showModal = function () {
    this.open = true;
  };
  HTMLDialogElement.prototype.close = function () {
    this.open = false;
    this.dispatchEvent(new Event("close"));
  };
});

const settle = () => new Promise((done) => setTimeout(done, 0));
const buttons = (within: ParentNode = root) => [...within.querySelectorAll("button")];
function button(name: string, within: ParentNode = root): HTMLButtonElement {
  const found = buttons(within).find((b) => (b.getAttribute("aria-label") ?? b.textContent) === name);
  if (!found) {
    throw new Error(`no button “${name}” among: ${buttons(within).map((b) => b.textContent).join(", ")}`);
  }
  return found;
}
const chip = (name: string) => buttons().find((b) => b.classList.contains("chip") && b.textContent.startsWith(name)) as HTMLButtonElement;
const names = () => [...root.querySelectorAll(".table-wrap .link")].map((e) => e.textContent);
const sample = (change: Partial<Sample["snapshot"]> = {}): Sample => ({ snapshot: { ...demoSnapshot(TIME), ...change }, alerts: [] });

describe("workloads", () => {
  it("lists workloads with their CPU and memory, the largest memory first", async () => {
    await startApp(root, fake().backend);
    expect(names().slice(0, 3)).toEqual(["Other processes", "Node.js · harbour-shop", "VS Code"]);
    const row = button("PostgreSQL").closest("tr");
    expect(row?.textContent).toMatch(/PostgreSQL3[\d.]+ %\d+ MB/);
  });

  it("filters by category and sorts by any column", async () => {
    await startApp(root, fake().backend);
    chip("Databases").click();
    expect(names().sort()).toEqual(["PostgreSQL", "Redis"]);
    expect(chip("Databases").getAttribute("aria-pressed")).toBe("true");
    chip("Databases").click();
    button("Workload").click();
    expect(names()).toEqual([...names()].sort((a, b) => a.localeCompare(b)));
    expect(root.querySelector('[aria-sort="ascending"]')?.textContent).toBe("Workload");
  });

  it("says so when a category is empty", async () => {
    await startApp(root, fake({ sample: sample({ workloads: [] }) }).backend);
    chip("Docker").click();
    expect(root.textContent).toContain("Nothing is running in “Docker and containers”.");
  });

  it("shows the history of the selected workload", async () => {
    const { backend } = fake();
    await startApp(root, backend);
    button("PostgreSQL").click();
    button("1 hour").click();
    await settle();
    expect(backend.history).toHaveBeenLastCalledWith(expect.stringContaining("PostgreSQL"), "1h");
    expect(root.querySelector('[aria-label="History"] h2')?.textContent).toBe("PostgreSQL");
    button("Show the whole computer").click();
    await settle();
    expect(backend.history).toHaveBeenLastCalledWith(null, "1h");
  });

  it("offers the history as a table", async () => {
    await startApp(root, fake().backend);
    button("Table").click();
    await settle();
    const rows = root.querySelectorAll(".history-table tbody tr");
    expect(rows.length).toBeGreaterThan(20);
    expect(rows.length).toBeLessThanOrEqual(60);
  });

  it("marks processes whose details the system does not show", async () => {
    const snapshot = demoSnapshot(TIME);
    const workload = snapshot.workloads[0];
    const process = workload?.processes[0];
    if (!workload || !process) {
      throw new Error("the demo has no processes");
    }
    const limited = { ...workload, processCount: 60, processes: [{ ...process, name: "", tool: null, limited: true }] };
    await startApp(root, fake({ sample: { snapshot: { ...snapshot, limitedProcesses: 1, workloads: [limited] }, alerts: [] } }).backend);
    buttons().find((b) => b.classList.contains("expand"))?.click();
    expect(root.querySelector(".processes")?.textContent).toContain("(unnamed) limited details");
    expect(root.textContent).toContain("The 1 largest of 60 processes are listed.");
    expect(root.textContent).toContain("1 process belongs to the system or another user and show");
  });

  it("does not show an unknown use as zero", async () => {
    const snapshot = demoSnapshot(TIME);
    const [workload] = snapshot.workloads;
    if (!workload) {
      throw new Error("the demo has no workloads");
    }
    const base = { pid: 1, name: "service", tool: null, cpuPercent: 0, memoryBytes: 0, inContainer: false };
    const processes = [
      { ...base, limited: true },
      { ...base, limited: false },
    ];
    await startApp(root, fake({ sample: sample({ workloads: [{ ...workload, processCount: 2, processes }] }) }).backend);
    buttons().find((b) => b.classList.contains("expand"))?.click();
    const cells = [...root.querySelectorAll(".processes tbody tr")].map((row) => [...row.querySelectorAll("td")].slice(2).map((c) => c.textContent));
    expect(cells).toEqual([
      ["–", "–"],
      ["0.0 %", "0 MB"],
    ]);
  });

  it("does not treat names as markup", async () => {
    const snapshot = demoSnapshot(TIME);
    const evil = '<img src=x onerror="alert(1)">';
    const workloads = snapshot.workloads.map((w) => ({ ...w, name: evil, project: evil, processes: w.processes.map((p) => ({ ...p, name: evil, tool: evil })) }));
    await startApp(root, fake({ sample: { snapshot: { ...snapshot, workloads }, alerts: [] } }).backend);
    buttons().find((b) => b.classList.contains("expand"))?.click();
    expect(root.textContent).toContain(evil);
    expect(root.querySelector("img")).toBeNull();
  });
});

describe("updates", () => {
  it("keeps the focus and the open rows when a sample arrives", async () => {
    const { backend, send } = fake();
    await startApp(root, backend);
    button("Processes of Redis").click();
    button("Processes of Redis").focus();
    const before = document.activeElement;
    send(sample());
    expect(document.activeElement).not.toBe(before);
    expect(document.activeElement?.getAttribute("aria-label")).toBe("Processes of Redis");
    expect(button("Processes of Redis").getAttribute("aria-expanded")).toBe("true");
  });

  it("does not replace a button while it is being pressed", async () => {
    const { backend, send } = fake();
    await startApp(root, backend);
    const pressed = button("Redis");
    pressed.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true }));
    send(sample({ workloads: [] }));
    expect(pressed.isConnected).toBe(true);
    window.dispatchEvent(new MouseEvent("pointerup"));
    pressed.click();
    await settle();
    expect(names()).toEqual([]);
    expect(root.querySelector('[aria-label="History"] h2')?.textContent).toBe("Redis");
  });

  it("waits for the first sample", async () => {
    const { backend, send } = fake({ sample: null });
    await startApp(root, backend);
    expect(root.textContent).toContain("Taking the first sample…");
    send(sample());
    expect(names().length).toBeGreaterThan(3);
  });

  it("shows a failure until the next sample", async () => {
    const { backend, send, fail } = fake();
    await startApp(root, backend);
    const notice = root.querySelector<HTMLElement>(".notice");
    fail("the process list is not available");
    expect(notice?.hidden).toBe(false);
    expect(notice?.textContent).toBe("No new sample: the process list is not available");
    send(sample());
    expect(notice?.hidden).toBe(true);
  });
});

describe("optional metrics", () => {
  const tile = (name: string) => [...root.querySelectorAll(".tile")].find((t) => t.querySelector("h2")?.textContent === name)?.textContent;

  it("says why the GPU is not available", async () => {
    await startApp(root, fake({ sample: sample({ gpu: { status: "unavailable", reason: "No supported GPU was found." } }) }).backend);
    expect(tile("GPU")).toBe("GPUNot availableNo supported GPU was found.");
  });

  it("handles a GPU that reports only a part", async () => {
    const gpu = { status: "available" as const, devices: [{ name: "Card", usagePercent: null, memoryUsed: null, memoryTotal: null }] };
    await startApp(root, fake({ sample: sample({ gpu }) }).backend);
    expect(tile("GPU")).toBe("GPU–Card. Its load is not available.");
  });

  it("handles a computer without swap space", async () => {
    await startApp(root, fake({ sample: sample({ system: { ...demoSnapshot(TIME).system, swapTotal: 0, swapUsed: 0 } }) }).backend);
    expect(tile("Swap")).toBe("SwapNoneThe system has no swap space.");
  });
});

describe("alerts and settings", () => {
  it("clears ended alerts and keeps active ones", async () => {
    await startApp(root, fake().backend);
    expect(root.querySelectorAll(".alerts li")).toHaveLength(2);
    button("Clear ended alerts").click();
    await settle();
    expect([...root.querySelectorAll(".alerts li")].map((e) => e.className)).toEqual(["active"]);
  });

  const field = (name: string) => document.querySelector<HTMLInputElement>(`dialog [name="${name}"]`) as HTMLInputElement;
  const submit = () => document.querySelector("dialog form")?.dispatchEvent(new Event("submit", { cancelable: true }));

  it("saves changed settings", async () => {
    const saveSettings = vi.fn<(settings: Settings) => Promise<void>>(() => Promise.resolve());
    await startApp(root, fake({}, { saveSettings }).backend);
    button("Settings").click();
    field("interval").value = "5";
    field("workloadCpu-enabled").checked = true;
    field("workloadCpu-value").value = "25";
    submit();
    await settle();
    const expected = demoSettings();
    expected.intervalSeconds = 5;
    expected.alerts.workloadCpu = { enabled: true, value: 25, seconds: 120 };
    expect(saveSettings).toHaveBeenCalledWith(expected);
    expect(document.querySelector("dialog")).toBeNull();
    expect(root.textContent).toContain("A sample every 5 seconds.");
  });

  it("keeps the dialog open and explains when saving fails", async () => {
    await startApp(root, fake({}, { saveSettings: () => Promise.reject("The settings could not be saved.") }).backend);
    button("Settings").click();
    submit();
    await settle();
    expect(document.querySelector("dialog .problem")?.textContent).toBe("The settings could not be saved.");
    expect(root.textContent).toContain("A sample every 2 seconds.");
  });

  it("tells about unreadable settings until new ones are saved", async () => {
    const { backend, send } = fake({ settingsProblem: "The settings could not be read." });
    await startApp(root, backend);
    const notice = root.querySelector<HTMLElement>(".notice");
    send(sample());
    expect(notice?.hidden).toBe(false);
    button("Settings").click();
    submit();
    await settle();
    expect(notice?.hidden).toBe(true);
  });
});
