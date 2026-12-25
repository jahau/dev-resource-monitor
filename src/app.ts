import { Chart } from "./chart";
import { h, replace } from "./dom";
import { alertText, CATEGORY_NAMES, clock, memory, percent, workloadTitle } from "./format";
import { openSettings } from "./settings-dialog";
import { CATEGORIES } from "./types";
import type { Alert, Backend, Category, GpuStatus, Point, Range, Sample, Settings, Snapshot, Workload } from "./types";

const RANGES: { range: Range; name: string; millis: number }[] = [
  { range: "5m", name: "5 minutes", millis: 5 * 60_000 },
  { range: "1h", name: "1 hour", millis: 60 * 60_000 },
  { range: "24h", name: "24 hours", millis: 24 * 60 * 60_000 },
];

const COLUMNS = [
  { sort: "name", name: "Workload" },
  { sort: "processes", name: "Processes" },
  { sort: "cpu", name: "CPU" },
  { sort: "memory", name: "Memory" },
] as const;
type Sort = (typeof COLUMNS)[number]["sort"];

interface State {
  sample: Sample | null;
  settings: Settings;
  /** The workload in the charts, or null for the whole computer. */
  selected: { id: string; title: string } | null;
  category: Category | null;
  sort: Sort;
  open: Set<string>;
  range: Range;
  showTable: boolean;
}

/** Builds the interface and keeps it up to date with the backend. */
export async function startApp(root: HTMLElement, backend: Backend): Promise<void> {
  const start = await backend.start();
  let settingsProblem = start.settingsProblem;
  const state: State = {
    sample: start.sample,
    settings: start.settings,
    selected: null,
    category: null,
    sort: "memory",
    open: new Set(),
    range: "5m",
    showTable: false,
  };

  const status = h("p", { class: "status muted" });
  const notice = h("p", { class: "notice", role: "status", hidden: true });
  const tiles = h("section", { class: "tiles", "aria-label": "The computer now" });
  const historyHead = h("div", { class: "card-head" });
  const historyTable = h("div", { class: "history-table", hidden: true });
  const cpuChart = new Chart("chart-cpu");
  const memoryChart = new Chart("chart-memory");
  const charts = h("div", { class: "charts" }, cpuChart.element, memoryChart.element);
  const filters = h("div", { class: "filters", role: "group", "aria-label": "Categories" });
  const workloads = h("div", { class: "table-wrap" });
  const alerts = h("section", { class: "card alerts", "aria-label": "Alerts" });
  const footer = h("footer", { class: "muted" });

  const settingsButton = h("button", { type: "button", click: () => openSettings(state.settings, saveSettings) }, "Settings");
  root.replaceChildren(
    h("header", {}, h("h1", {}, "Dev Resource Monitor"), status, settingsButton),
    notice,
    h(
      "main",
      {},
      tiles,
      h("section", { class: "card", "aria-label": "History" }, historyHead, charts, historyTable),
      h("section", { class: "card", "aria-label": "Workloads" }, filters, workloads),
      alerts,
    ),
    footer,
  );

  async function saveSettings(settings: Settings): Promise<void> {
    await backend.saveSettings(settings);
    state.settings = settings;
    settingsProblem = null;
    notice.hidden = true;
    renderStatus();
  }

  function showNotice(text: string): void {
    notice.textContent = text;
    notice.hidden = false;
  }

  function renderStatus(): void {
    const seconds = state.settings.intervalSeconds;
    const took = state.sample ? ` The last one took ${Math.max(1, Math.round(state.sample.snapshot.samplingMillis))} ms.` : "";
    status.textContent = `A sample every ${seconds === 1 ? "second" : `${seconds} seconds`}.${took}`;
  }

  function renderHistoryHead(): void {
    replace(
      historyHead,
      h("h2", {}, state.selected?.title ?? "Whole computer"),
      state.selected && h("button", { type: "button", "data-key": "whole", click: () => select(null) }, "Show the whole computer"),
      h(
        "div",
        { class: "segmented", role: "group", "aria-label": "Time range" },
        ...RANGES.map((r) =>
          h("button", { type: "button", "data-key": `range-${r.range}`, "aria-pressed": String(state.range === r.range), click: () => setRange(r.range) }, r.name),
        ),
      ),
      h("button", { type: "button", "data-key": "as-table", "aria-pressed": String(state.showTable), click: toggleTable }, "Table"),
    );
  }

  /** Only the answer to the latest question is drawn. */
  let question = 0;
  async function renderHistory(): Promise<void> {
    const mine = ++question;
    const { selected, range } = state;
    const points = await backend.history(selected?.id ?? null, range);
    if (mine !== question) {
      return;
    }
    // The right edge is now, also when the selected workload has already ended.
    const to = state.sample?.snapshot.time ?? points.at(-1)?.time ?? Date.now();
    const from = to - (RANGES.find((r) => r.range === range)?.millis ?? 0);
    const total = state.sample?.snapshot.system.memoryTotal ?? 0;
    cpuChart.update(
      points.map((p) => ({ time: p.time, value: p.cpuPercent })),
      { title: "CPU, share of the whole computer", color: "--cpu", max: selected ? null : 100, minMax: 4, unit: 1, format: (v) => `${Number(v.toFixed(1))} %`, from, to },
    );
    memoryChart.update(
      points.map((p) => ({ time: p.time, value: p.memoryBytes })),
      { title: "Memory", color: "--memory", max: selected ? null : total, minMax: 64 * 1024 ** 2, unit: selected && Math.max(...points.map((p) => p.memoryBytes)) < 1024 ** 3 ? 1024 ** 2 : 1024 ** 3, format: memoryTick, from, to },
    );
    charts.hidden = state.showTable;
    historyTable.hidden = !state.showTable;
    if (state.showTable) {
      replace(historyTable, tableOf(points));
    }
  }

  function select(workload: Workload | null): void {
    state.selected = workload && { id: workload.id, title: workloadTitle(workload) };
    renderHistoryHead();
    renderWorkloads();
    void renderHistory();
  }

  function setRange(range: Range): void {
    state.range = range;
    renderHistoryHead();
    void renderHistory();
  }

  function toggleTable(): void {
    state.showTable = !state.showTable;
    renderHistoryHead();
    void renderHistory();
  }

  function renderWorkloads(): void {
    const snapshot = state.sample?.snapshot;
    if (!snapshot) {
      replace(workloads, h("p", { class: "empty" }, "Taking the first sample…"));
      return;
    }
    renderFilters(snapshot);
    const shown = snapshot.workloads.filter((w) => state.category === null || w.category === state.category).sort(comparison(state.sort));
    if (shown.length === 0) {
      const name = state.category ? CATEGORY_NAMES[state.category] : "";
      replace(workloads, h("p", { class: "empty" }, `Nothing is running in “${name}”.`));
      return;
    }
    const head = COLUMNS.map((c) =>
      h(
        "th",
        { scope: "col", class: c.sort === "name" ? null : "number", "aria-sort": state.sort === c.sort ? (c.sort === "name" ? "ascending" : "descending") : null },
        h("button", { type: "button", class: "sort", "data-key": `sort-${c.sort}`, click: () => setSort(c.sort) }, c.name),
      ),
    );
    const rows = shown.flatMap((w) => [workloadRow(w, snapshot), state.open.has(w.id) && processRow(w)]);
    const table = h("table", {}, h("thead", {}, h("tr", {}, ...head)), h("tbody", {}, ...rows));
    replace(workloads, table);
  }

  function setSort(sort: Sort): void {
    state.sort = sort;
    renderWorkloads();
  }

  function renderFilters(snapshot: Snapshot): void {
    const total = snapshot.workloads.reduce((sum, w) => sum + w.memoryBytes, 0);
    const parts = CATEGORIES.map((category) => {
      const own = snapshot.workloads.filter((w) => w.category === category);
      return { category, memory: own.reduce((sum, w) => sum + w.memoryBytes, 0), cpu: own.reduce((sum, w) => sum + w.cpuPercent, 0) };
    });
    const bar = h("div", { class: "share", role: "img", "aria-label": "Memory by category. The buttons below show the amounts." });
    for (const part of parts.filter((p) => p.memory > 0)) {
      const block = h("span", { class: `fill-${part.category}`, title: `${CATEGORY_NAMES[part.category]}: ${memory(part.memory)}` });
      block.style.flexGrow = String(part.memory / Math.max(1, total));
      bar.append(block);
    }
    const chips = parts.map((part) =>
      h(
        "button",
        {
          type: "button",
          class: "chip",
          "data-key": `category-${part.category}`,
          "aria-pressed": String(state.category === part.category),
          click: () => {
            state.category = state.category === part.category ? null : part.category;
            renderWorkloads();
          },
        },
        h("span", { class: `dot fill-${part.category}`, "aria-hidden": "true" }),
        h("span", {}, CATEGORY_NAMES[part.category]),
        h("span", { class: "muted" }, `${percent(part.cpu)} · ${memory(part.memory)}`),
      ),
    );
    replace(filters, h("h2", {}, "Workloads"), bar, h("div", { class: "chips" }, ...chips));
  }

  function workloadRow(workload: Workload, snapshot: Snapshot): HTMLElement {
    const isOpen = state.open.has(workload.id);
    const title = workloadTitle(workload);
    return h(
      "tr",
      { class: state.selected?.id === workload.id ? "selected" : null },
      h(
        "td",
        {},
        h(
          "button",
          {
            type: "button",
            class: "expand",
            "data-key": `open-${workload.id}`,
            "aria-expanded": String(isOpen),
            "aria-label": `Processes of ${title}`,
            click: () => {
              if (!state.open.delete(workload.id)) {
                state.open.add(workload.id);
              }
              renderWorkloads();
            },
          },
          isOpen ? "▾" : "▸",
        ),
        h("span", { class: `dot fill-${workload.category}`, title: CATEGORY_NAMES[workload.category] }),
        h("button", { type: "button", class: "link", "data-key": `select-${workload.id}`, title: "Show its history", click: () => select(workload) }, title),
      ),
      h("td", { class: "number" }, String(workload.processCount)),
      h("td", { class: "number" }, meter(workload.cpuPercent / 100, "cpu"), h("span", { class: "amount" }, percent(workload.cpuPercent))),
      h("td", { class: "number" }, meter(workload.memoryBytes / snapshot.system.memoryTotal, "memory"), h("span", { class: "amount" }, memory(workload.memoryBytes))),
    );
  }

  function render(): void {
    renderStatus();
    if (state.sample) {
      const { snapshot } = state.sample;
      renderTiles(tiles, snapshot);
      renderFooter(footer, snapshot, start.version);
    }
    renderHistoryHead();
    renderWorkloads();
    renderAlerts();
    void renderHistory();
  }

  function renderAlerts(): void {
    const list = state.sample?.alerts ?? [];
    const clear = async () => {
      const remaining = await backend.clearEndedAlerts();
      if (state.sample) {
        state.sample = { ...state.sample, alerts: remaining };
      }
      renderAlerts();
    };
    replace(
      alerts,
      h(
        "div",
        { class: "card-head" },
        h("h2", {}, "Alerts"),
        list.some((a) => a.ended !== null) && h("button", { type: "button", "data-key": "clear", click: () => void clear() }, "Clear ended alerts"),
      ),
      list.length === 0 ? h("p", { class: "empty" }, "No limit has been exceeded.") : h("ul", {}, ...list.map(alertItem)),
    );
  }

  // Replacing a button between press and release would lose the click, so drawing waits for the release.
  let pressed = false;
  let waiting = false;
  const release = () => {
    pressed = false;
    if (waiting) {
      waiting = false;
      // The click event comes right after the release.
      setTimeout(render, 0);
    }
  };
  root.addEventListener("pointerdown", () => (pressed = true));
  for (const event of ["pointerup", "pointercancel", "blur"]) {
    window.addEventListener(event, release);
  }

  await backend.onSample((sample) => {
    state.sample = sample;
    if (settingsProblem === null) {
      notice.hidden = true;
    }
    if (pressed) {
      waiting = true;
    } else {
      render();
    }
  });
  await backend.onFailure((problem) => showNotice(`No new sample: ${problem}`));
  if (settingsProblem !== null) {
    showNotice(settingsProblem);
  }
  // A sample may have arrived before the handlers were in place.
  state.sample = (await backend.start()).sample ?? state.sample;
  render();
}

function comparison(sort: Sort): (a: Workload, b: Workload) => number {
  switch (sort) {
    case "name":
      return (a, b) => workloadTitle(a).localeCompare(workloadTitle(b));
    case "processes":
      return (a, b) => b.processCount - a.processCount;
    case "cpu":
      return (a, b) => b.cpuPercent - a.cpuPercent;
    case "memory":
      return (a, b) => b.memoryBytes - a.memoryBytes;
  }
}

function memoryTick(bytes: number): string {
  const inGigabytes = bytes / 1024 ** 3;
  return bytes === 0 ? "0" : inGigabytes >= 1 ? `${Number(inGigabytes.toFixed(1))} GB` : `${Number((inGigabytes * 1024).toFixed(1))} MB`;
}

function meter(share: number, kind: "cpu" | "memory"): HTMLElement {
  const fill = h("span", {});
  fill.style.width = `${Math.min(100, Math.max(0, share * 100)).toFixed(1)}%`;
  return h("span", { class: `meter ${kind}`, "aria-hidden": "true" }, fill);
}

function processRow(workload: Workload): HTMLElement {
  const hidden = workload.processCount - workload.processes.length;
  const rows = workload.processes.map((p) => {
    // Windows does not reveal the use of some system processes, which is not the same as no use.
    const unknown = p.limited && p.memoryBytes === 0;
    return h(
      "tr",
      {},
      h(
        "td",
        {},
        p.name || "(unnamed)",
        p.tool && " ",
        p.tool && h("span", { class: "tag" }, p.tool),
        p.inContainer && " ",
        p.inContainer && h("span", { class: "tag" }, "in a container"),
        p.limited && " ",
        p.limited && h("span", { class: "tag", title: "The system did not allow reading the details of this process." }, "limited details"),
      ),
      h("td", { class: "number muted" }, String(p.pid)),
      h("td", { class: "number" }, unknown ? "–" : percent(p.cpuPercent)),
      h("td", { class: "number" }, unknown ? "–" : memory(p.memoryBytes)),
    );
  });
  const head = ["Process", "ID", "CPU", "Memory"].map((name, i) => h("th", { scope: "col", class: i === 0 ? null : "number" }, name));
  return h(
    "tr",
    { class: "processes" },
    h(
      "td",
      { colspan: 4 },
      h("table", {}, h("thead", {}, h("tr", {}, ...head)), h("tbody", {}, ...rows)),
      hidden > 0 && h("p", { class: "muted" }, `The ${workload.processes.length} largest of ${workload.processCount} processes are listed.`),
    ),
  );
}

function alertItem(alert: Alert): HTMLElement {
  const active = alert.ended === null;
  const time = active ? `since ${clock(alert.started)}` : `${clock(alert.started)}–${clock(alert.ended ?? alert.started)}`;
  return h(
    "li",
    { class: active ? "active" : null },
    h("span", { class: "badge" }, active ? "▲ High" : "✓ Ended"),
    h("span", {}, alertText(alert)),
    h("span", { class: "muted" }, time),
  );
}

function tile(label: string, value: string, detail: string, extra?: HTMLElement): HTMLElement {
  return h("div", { class: "card tile" }, h("h2", {}, label), h("p", { class: "value" }, value), extra, h("p", { class: "muted" }, detail));
}

function renderTiles(parent: HTMLElement, { system, gpu }: Snapshot): void {
  const share = system.memoryTotal === 0 ? 0 : system.memoryUsed / system.memoryTotal;
  replace(
    parent,
    tile("CPU", percent(system.cpuPercent), `of ${system.logicalCpus} logical CPUs`, meter(system.cpuPercent / 100, "cpu")),
    tile("Memory", memory(system.memoryUsed), `${percent(share * 100)} of ${memory(system.memoryTotal)}`, meter(share, "memory")),
    system.swapTotal > 0
      ? tile("Swap", memory(system.swapUsed), `of ${memory(system.swapTotal)}`, meter(system.swapUsed / system.swapTotal, "memory"))
      : tile("Swap", "None", "The system has no swap space."),
    gpuTile(gpu),
  );
}

function gpuTile(gpu: GpuStatus): HTMLElement {
  const device = gpu.status === "available" ? gpu.devices[0] : undefined;
  if (gpu.status === "unavailable" || !device) {
    return tile("GPU", "Not available", gpu.status === "unavailable" ? gpu.reason : "");
  }
  const more = gpu.devices.length > 1 ? ` and ${gpu.devices.length - 1} more` : "";
  const used = device.memoryUsed === null ? "" : `, ${memory(device.memoryUsed)}${device.memoryTotal === null ? "" : ` of ${memory(device.memoryTotal)}`}`;
  return device.usagePercent === null
    ? tile("GPU", device.memoryUsed === null ? "–" : memory(device.memoryUsed), `${device.name}${more}. Its load is not available.`)
    : tile("GPU", percent(device.usagePercent), `${device.name}${more}${used}`, meter(device.usagePercent / 100, "cpu"));
}

function renderFooter(parent: HTMLElement, snapshot: Snapshot, version: string): void {
  const count = snapshot.limitedProcesses;
  const limited = count === 0 ? "" : ` ${count} ${count === 1 ? "process belongs" : "processes belong"} to the system or another user and show limited details.`;
  parent.textContent = `Version ${version}. All data stays on this computer.${limited}`;
}

/** At most 60 rows, evenly picked, the newest first. */
function tableOf(points: Point[]): HTMLElement {
  const step = Math.max(1, Math.ceil(points.length / 60));
  const rows = [...points].reverse().filter((_, i) => i % step === 0);
  return h(
    "table",
    {},
    h("thead", {}, h("tr", {}, ...["Time", "CPU", "Memory"].map((n) => h("th", { scope: "col", class: n === "Time" ? null : "number" }, n)))),
    h(
      "tbody",
      {},
      ...rows.map((p) => h("tr", {}, h("td", {}, clock(p.time, true)), h("td", { class: "number" }, percent(p.cpuPercent)), h("td", { class: "number" }, memory(p.memoryBytes)))),
    ),
  );
}
