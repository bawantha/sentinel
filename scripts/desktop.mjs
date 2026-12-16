import { createRequire } from "node:module";
import { join } from "node:path";
import { projectRoot, run } from "./rust-runtime.mjs";

const require = createRequire(import.meta.url);
const cli = require.resolve("@tauri-apps/cli/tauri.js");
run(
  process.execPath,
  [cli, ...process.argv.slice(2)],
  join(projectRoot, "apps", "desktop"),
);
