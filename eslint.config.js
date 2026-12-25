import js from "@eslint/js";
import tseslint from "typescript-eslint";

export default tseslint.config(
  { ignores: ["dist/", "dist-demo/", "target/", "src-tauri/", "node_modules/", "test-results/"] },
  js.configs.recommended,
  ...tseslint.configs.strict,
  { files: ["scripts/**/*.mjs"], languageOptions: { globals: { console: "readonly", process: "readonly", URL: "readonly" } } },
  {
    files: ["src/**/*.ts"],
    rules: {
      // Program names are untrusted: the interface builds DOM nodes and text nodes only.
      "no-restricted-properties": [
        "error",
        { property: "innerHTML", message: "Use text nodes." },
        { property: "outerHTML", message: "Use text nodes." },
        { property: "insertAdjacentHTML", message: "Use text nodes." },
      ],
      "no-restricted-globals": [
        "error",
        { name: "fetch", message: "The app makes no network requests." },
        { name: "XMLHttpRequest", message: "The app makes no network requests." },
        { name: "WebSocket", message: "The app makes no network requests." },
      ],
      "no-eval": "error",
      "no-implied-eval": "error",
      "no-new-func": "error",
    },
  },
);
