import { h } from "./dom";
import type { Limit, Settings } from "./types";

type LimitName = "systemCpu" | "systemMemory" | "workloadCpu" | "workloadMemory";

const LIMITS: { name: LimitName; label: string; unit: string; min: number; max: number; step: number }[] = [
  { name: "systemCpu", label: "CPU use of the computer", unit: "%", min: 1, max: 100, step: 1 },
  { name: "systemMemory", label: "Memory use of the computer", unit: "%", min: 1, max: 100, step: 1 },
  { name: "workloadCpu", label: "CPU use of one workload", unit: "%", min: 1, max: 100, step: 1 },
  { name: "workloadMemory", label: "Memory use of one workload", unit: "GB", min: 0.1, max: 4096, step: 0.1 },
];

const INTERVALS = [1, 2, 5, 10, 30, 60];

/** Opens the settings. `save` rejects with a sentence that is shown in the dialog. */
export function openSettings(settings: Settings, save: (settings: Settings) => Promise<void>): HTMLDialogElement {
  const interval = h(
    "select",
    { name: "interval" },
    ...[...new Set([...INTERVALS, settings.intervalSeconds])].sort((a, b) => a - b).map((n) => h("option", { value: n }, n === 1 ? "every second" : `every ${n} seconds`)),
  );
  interval.value = String(settings.intervalSeconds);
  const notifications = h("input", { type: "checkbox", name: "notifications" });
  notifications.checked = settings.alerts.notifications;

  const rows = LIMITS.map((limit) => {
    const current = settings.alerts[limit.name];
    const enabled = h("input", { type: "checkbox", name: `${limit.name}-enabled` });
    enabled.checked = current.enabled;
    const value = h("input", { type: "number", name: `${limit.name}-value`, min: limit.min, max: limit.max, step: "any", required: true, "aria-label": `${limit.label}, limit in ${limit.unit}` });
    value.value = String(Number(current.value.toFixed(2)));
    const seconds = h("input", { type: "number", name: `${limit.name}-seconds`, min: 0, max: 3600, step: 1, required: true, "aria-label": `${limit.label}, for how many seconds` });
    seconds.value = String(current.seconds);
    const read = (): Limit => ({ enabled: enabled.checked, value: Number(value.value), seconds: Number(seconds.value) });
    const row = h("div", { class: "limit" }, h("label", {}, enabled, ` ${limit.label}`), h("span", {}, "at least ", value, ` ${limit.unit} for `, seconds, " s"));
    return { name: limit.name, row, read };
  });

  const problem = h("p", { class: "problem", role: "alert", hidden: true });
  const submit = async (event: Event) => {
    event.preventDefault();
    const limits = Object.fromEntries(rows.map((r) => [r.name, r.read()])) as Record<LimitName, Limit>;
    try {
      await save({ version: settings.version, intervalSeconds: Number(interval.value), alerts: { ...limits, notifications: notifications.checked } });
      dialog.close();
    } catch (error) {
      problem.textContent = error instanceof Error ? error.message : String(error);
      problem.hidden = false;
    }
  };
  const form = h(
    "form",
    { submit: (event) => void submit(event) },
    h("h2", { id: "settings-title" }, "Settings"),
    h("label", { class: "field" }, "Take a sample ", interval),
    h("h3", {}, "Alerts"),
    h("p", { class: "muted" }, "CPU values are a share of the whole computer. An alert starts when a value stays at or above its limit."),
    ...rows.map((r) => r.row),
    h("label", { class: "field" }, notifications, " Also show alerts as system notifications"),
    problem,
    h("div", { class: "buttons" }, h("button", { type: "button", click: () => dialog.close() }, "Cancel"), h("button", { type: "submit", class: "primary" }, "Save")),
  );
  const dialog = h("dialog", { "aria-labelledby": "settings-title", close: () => dialog.remove() }, form);
  document.body.append(dialog);
  dialog.showModal();
  return dialog;
}
