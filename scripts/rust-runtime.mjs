import { existsSync } from "node:fs";
import { dirname, join, delimiter } from "node:path";
import { fileURLToPath } from "node:url";
import { spawn } from "node:child_process";

export const projectRoot = dirname(dirname(fileURLToPath(import.meta.url)));

/** Use the project's isolated installation when present; otherwise use system Rust. */
export function rustEnvironment() {
  const env = { ...process.env };
  const bin = join(projectRoot, ".tools", "toolchain", "bin");
  const executable = process.platform === "win32" ? "cargo.exe" : "cargo";
  if (existsSync(join(bin, executable))) {
    const pathKey =
      Object.keys(env).find((key) => key.toLowerCase() === "path") ?? "PATH";
    env[pathKey] = `${bin}${delimiter}${env[pathKey] ?? ""}`;
    env.CARGO_HOME = join(projectRoot, ".tools", "cargo");
    env.RUSTUP_HOME = join(projectRoot, ".tools", "rustup");
  }
  return env;
}

export function run(command, args, cwd = projectRoot) {
  const child = spawn(command, args, {
    cwd,
    env: rustEnvironment(),
    stdio: "inherit",
  });
  child.on("error", (error) => {
    console.error(`Sentinel could not launch ${command}: ${error.message}`);
    process.exitCode = 2;
  });
  child.on("exit", (code, signal) => {
    process.exitCode = code ?? (signal === "SIGINT" ? 130 : 1);
  });
}
