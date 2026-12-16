import { run } from "./rust-runtime.mjs";
run("cargo", process.argv.slice(2));
