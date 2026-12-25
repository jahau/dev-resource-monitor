import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Backend, Sample } from "./types";

export const desktopBackend: Backend = {
  start: () => invoke("start"),
  history: (workload, range) => invoke("history", { workload, range }),
  saveSettings: (settings) => invoke("save_settings", { settings }),
  clearEndedAlerts: () => invoke("clear_ended_alerts"),
  onSample: async (handler) => {
    await listen<Sample>("sample", (event) => handler(event.payload));
  },
  onFailure: async (handler) => {
    await listen<string>("sample-failed", (event) => handler(event.payload));
  },
};
