/**
 * Made-up data for the browser demo, the browser tests and the screenshots: a developer works on a web shop.
 * Every value is a function of the time, so history and live samples agree.
 */
import type { Alert, Backend, Category, Point, ProcessInfo, Range, Sample, Settings, Snapshot, Workload } from "./types";

const MB = 1024 ** 2;
const GB = 1024 ** 3;
const INTERVAL = 2000;
const TOTAL = 32 * GB;

type DemoProcess = [name: string, share: number, extra?: Partial<ProcessInfo>];

interface DemoWorkload {
  category: Category;
  name: string;
  project: string | null;
  cpu: number;
  memory: number;
  /** How restless the CPU use is, from 0 to 1. */
  wave: number;
  processes: DemoProcess[];
  more?: number;
}

const WORKLOADS: DemoWorkload[] = [
  {
    category: "node", name: "Node.js", project: "harbour-shop", cpu: 14, memory: 4300 * MB, wave: 0.8,
    processes: [["node", 0.62, { tool: "next" }], ["node", 0.2, { tool: "vitest" }], ["node", 0.12, { tool: "npm" }], ["esbuild", 0.06]],
  },
  { category: "node", name: "Node.js", project: "parcel-api", cpu: 2.4, memory: 410 * MB, wave: 0.5, processes: [["node", 0.7, { tool: "tsx" }], ["node", 0.3, { tool: "pnpm" }]] },
  {
    category: "editors", name: "VS Code", project: null, cpu: 5.2, memory: 3600 * MB, wave: 0.5,
    processes: [["code", 0.3], ["code", 0.24], ["node", 0.2, { tool: "tsserver" }], ["rust-analyzer", 0.16], ["code", 0.06], ["bash", 0.04]],
  },
  { category: "databases", name: "PostgreSQL", project: null, cpu: 3.1, memory: 720 * MB, wave: 0.6, processes: [["postgres", 0.5, { inContainer: true, limited: true }], ["postgres", 0.3, { inContainer: true, limited: true }], ["postgres", 0.2, { inContainer: true, limited: true }]] },
  { category: "databases", name: "Redis", project: null, cpu: 0.4, memory: 64 * MB, wave: 0.2, processes: [["redis-server", 1, { inContainer: true, limited: true }]] },
  { category: "containers", name: "Docker", project: null, cpu: 1.6, memory: 540 * MB, wave: 0.3, processes: [["dockerd", 0.5, { limited: true }], ["containerd", 0.25, { limited: true }], ["containerd-shim-runc-v2", 0.15, { limited: true }], ["docker-proxy", 0.1, { limited: true }]] },
  { category: "tools", name: "Rust", project: "tide-indexer", cpu: 9, memory: 1500 * MB, wave: 1, processes: [["rustc", 0.7], ["rustc", 0.22], ["cargo", 0.08]] },
  { category: "tools", name: "Python", project: "price-model", cpu: 1.1, memory: 380 * MB, wave: 0.4, processes: [["python3.13", 1, { tool: "jupyter" }]] },
  { category: "other", name: "Other processes", project: null, cpu: 4.5, memory: 5200 * MB, wave: 0.4, processes: [["firefox", 0.4], ["firefox", 0.2], ["thunderbird", 0.1], ["gnome-shell", 0.08]], more: 180 },
];

const idOf = (w: DemoWorkload): string => (w.category === "other" ? "other" : w.project === null ? w.name : `${w.name}/${w.project}`);

/** Smooth noise between 0 and 1. */
function noise(seed: number, position: number): number {
  const at = (n: number) => {
    const v = Math.sin(n * 127.1 + seed * 311.7) * 43758.5453;
    return v - Math.floor(v);
  };
  const base = Math.floor(position);
  const share = position - base;
  const eased = share * share * (3 - 2 * share);
  return at(base) * (1 - eased) + at(base + 1) * eased;
}

function usage(index: number, time: number): { cpu: number; memory: number } {
  const w = WORKLOADS[index];
  if (!w) {
    return { cpu: 0, memory: 0 };
  }
  const slow = noise(index, time / 95_000);
  const quick = noise(index + 50, time / 7_000);
  // Work comes in bursts: long quiet times and short peaks.
  const burst = slow > 0.55 ? 1.6 : 0.4;
  const cpu = w.cpu * (1 - w.wave + w.wave * burst * (0.5 + quick));
  return { cpu, memory: Math.round(w.memory * (0.92 + 0.16 * noise(index + 90, time / 240_000))) };
}

function pointAt(workload: string | null, time: number): Point {
  let [cpuPercent, memoryBytes] = [0, 0];
  WORKLOADS.forEach((w, i) => {
    if (workload === null || idOf(w) === workload) {
      const used = usage(i, time);
      cpuPercent += used.cpu;
      memoryBytes += used.memory;
    }
  });
  return { time, cpuPercent: Math.min(100, cpuPercent), memoryBytes };
}

export function demoSnapshot(time: number): Snapshot {
  const total = pointAt(null, time);
  const workloads: Workload[] = WORKLOADS.map((w, i) => {
    const used = usage(i, time);
    return {
      id: idOf(w),
      category: w.category,
      name: w.name,
      project: w.project,
      cpuPercent: used.cpu,
      memoryBytes: used.memory,
      processCount: w.processes.length + (w.more ?? 0),
      processes: w.processes.map(([name, share, extra], n) => ({
        pid: 2000 + i * 310 + n * 17,
        name,
        tool: null,
        cpuPercent: used.cpu * share,
        memoryBytes: Math.round(used.memory * share),
        inContainer: false,
        limited: false,
        ...extra,
      })),
    };
  });
  return {
    time,
    system: { cpuPercent: total.cpuPercent, logicalCpus: 16, memoryUsed: total.memoryBytes, memoryTotal: TOTAL, swapUsed: 0.3 * GB, swapTotal: 8 * GB },
    workloads,
    gpu: { status: "available", devices: [{ name: "Example GPU", usagePercent: 6 + 8 * noise(7, time / 9000), memoryUsed: 1.4 * GB, memoryTotal: 8 * GB }] },
    limitedProcesses: 41,
    samplingMillis: 11,
  };
}

export function demoSettings(): Settings {
  return {
    version: 1,
    intervalSeconds: INTERVAL / 1000,
    alerts: {
      systemCpu: { enabled: true, value: 90, seconds: 60 },
      systemMemory: { enabled: true, value: 90, seconds: 30 },
      workloadCpu: { enabled: false, value: 50, seconds: 120 },
      workloadMemory: { enabled: true, value: 4, seconds: 60 },
      notifications: true,
    },
  };
}

/** `now` stands still when given, for repeatable screenshots. */
export function createDemoBackend(now?: number): Backend {
  const fixed = now ?? Number(new URLSearchParams(location.search).get("time") ?? Number.NaN);
  const isFixed = Number.isFinite(fixed);
  const clock = () => (isFixed ? fixed : Math.floor(Date.now() / INTERVAL) * INTERVAL);
  const started = clock();
  let alerts: Alert[] = [
    { id: 2, kind: "workloadMemory", workload: "Node.js (harbour-shop)", started: started - 7 * 60_000, ended: null, peak: 4.5, limit: 4 },
    { id: 1, kind: "systemCpu", workload: null, started: started - 52 * 60_000, ended: started - 47 * 60_000, peak: 97, limit: 90 },
  ];
  const sample = (): Sample => ({ snapshot: demoSnapshot(clock()), alerts });
  const spans: Record<Range, [span: number, step: number]> = { "5m": [300_000, INTERVAL], "1h": [3_600_000, 10_000], "24h": [86_400_000, 300_000] };

  return {
    start: () => Promise.resolve({ version: "0.1.0 (demo with made-up data)", settings: demoSettings(), settingsProblem: null, sample: sample() }),
    history: (workload, range) => {
      const [span, step] = spans[range];
      const end = clock();
      return Promise.resolve(Array.from({ length: span / step + 1 }, (_, i) => pointAt(workload, end - span + i * step)));
    },
    saveSettings: (settings) =>
      settings.alerts.systemCpu.value > 100 ? Promise.reject(new Error("The limit must be between 1 and 100 per cent.")) : Promise.resolve(),
    clearEndedAlerts: () => {
      alerts = alerts.filter((a) => a.ended === null);
      return Promise.resolve(alerts);
    },
    onSample: (handler) => {
      if (!isFixed) {
        setInterval(() => handler(sample()), INTERVAL);
      }
      return Promise.resolve();
    },
    onFailure: () => Promise.resolve(),
  };
}
