import type { Alert, Category, Workload } from "./types";

const MB = 1024 ** 2;
const GB = 1024 ** 3;

export const CATEGORY_NAMES: Record<Category, string> = {
  containers: "Docker and containers",
  editors: "Editors and IDEs",
  node: "Node.js",
  databases: "Databases",
  tools: "Build tools and languages",
  other: "Other",
};

export function memory(bytes: number): string {
  if (bytes >= 10 * GB) {
    return `${(bytes / GB).toFixed(0)} GB`;
  }
  return bytes >= GB ? `${(bytes / GB).toFixed(1)} GB` : `${Math.round(bytes / MB)} MB`;
}

export function percent(value: number): string {
  if (value > 0 && value < 0.1) {
    return "< 0.1 %";
  }
  return `${value < 10 ? value.toFixed(1) : value.toFixed(0)} %`;
}

export function clock(time: number, withSeconds = false): string {
  const date = new Date(time);
  const parts = [date.getHours(), date.getMinutes(), ...(withSeconds ? [date.getSeconds()] : [])];
  return parts.map((p) => String(p).padStart(2, "0")).join(":");
}

export function workloadTitle(workload: Pick<Workload, "name" | "project">): string {
  return workload.project === null ? workload.name : `${workload.name} · ${workload.project}`;
}

export function alertText(alert: Alert): string {
  const subject = alert.workload ?? "The computer";
  switch (alert.kind) {
    case "systemCpu":
    case "workloadCpu":
      return `${subject}: CPU up to ${percent(alert.peak)}, limit ${percent(alert.limit)}`;
    case "systemMemory":
      return `${subject}: memory up to ${percent(alert.peak)}, limit ${percent(alert.limit)}`;
    case "workloadMemory":
      return `${subject}: memory up to ${memory(alert.peak * GB)}, limit ${memory(alert.limit * GB)}`;
  }
}
