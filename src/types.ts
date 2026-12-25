/** The data that the Rust side sends. `tests/fixtures/interface.json` keeps both sides in agreement. */

export const CATEGORIES = ["containers", "editors", "node", "databases", "tools", "other"] as const;
export type Category = (typeof CATEGORIES)[number];

export interface SystemUsage {
  /** Share of the whole computer, from 0 to 100. */
  cpuPercent: number;
  logicalCpus: number;
  memoryUsed: number;
  memoryTotal: number;
  swapUsed: number;
  swapTotal: number;
}

export interface ProcessInfo {
  pid: number;
  name: string;
  tool: string | null;
  cpuPercent: number;
  memoryBytes: number;
  inContainer: boolean;
  limited: boolean;
}

export interface Workload {
  id: string;
  category: Category;
  name: string;
  project: string | null;
  cpuPercent: number;
  memoryBytes: number;
  processCount: number;
  processes: ProcessInfo[];
}

export interface GpuInfo {
  name: string;
  usagePercent: number | null;
  memoryUsed: number | null;
  memoryTotal: number | null;
}

export type GpuStatus = { status: "available"; devices: GpuInfo[] } | { status: "unavailable"; reason: string };

export interface Snapshot {
  time: number;
  system: SystemUsage;
  workloads: Workload[];
  gpu: GpuStatus;
  limitedProcesses: number;
  samplingMillis: number;
}

export interface Alert {
  id: number;
  kind: "systemCpu" | "systemMemory" | "workloadCpu" | "workloadMemory";
  workload: string | null;
  started: number;
  ended: number | null;
  peak: number;
  limit: number;
}

export interface Point {
  time: number;
  cpuPercent: number;
  memoryBytes: number;
}

export type Range = "5m" | "1h" | "24h";

export interface Limit {
  enabled: boolean;
  value: number;
  seconds: number;
}

export interface Settings {
  version: number;
  intervalSeconds: number;
  alerts: {
    systemCpu: Limit;
    systemMemory: Limit;
    workloadCpu: Limit;
    workloadMemory: Limit;
    notifications: boolean;
  };
}

export interface Sample {
  snapshot: Snapshot;
  alerts: Alert[];
}

export interface Start {
  version: string;
  settings: Settings;
  settingsProblem: string | null;
  sample: Sample | null;
}

/** Where the interface gets its data: the desktop application, or made-up data in the demo and the tests. */
export interface Backend {
  start(): Promise<Start>;
  history(workload: string | null, range: Range): Promise<Point[]>;
  /** Rejects with a sentence for the user when the settings cannot be used. */
  saveSettings(settings: Settings): Promise<void>;
  clearEndedAlerts(): Promise<Alert[]>;
  onSample(handler: (sample: Sample) => void): Promise<void>;
  onFailure(handler: (problem: string) => void): Promise<void>;
}
