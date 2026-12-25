import { startApp } from "./app";

const root = document.getElementById("app");
if (root) {
  const backend =
    import.meta.env.MODE === "demo"
      ? (await import("./demo")).createDemoBackend()
      : (await import("./backend")).desktopBackend;
  await startApp(root, backend);
}
