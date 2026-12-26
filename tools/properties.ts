// Run the ordinary Rust tests. Proptest handles generation, shrinking and replay.
import { spawnSync } from "node:child_process";

const [mode = "check", seed = "51226", ...extra] = Bun.argv.slice(2);
const sizes = new Map([
  ["check", [256, 32]],
  ["replay", [0, 0]],
  ["stress", [8192, 512]],
]);
const counts = sizes.get(mode);
if (!counts || extra.length || !/^\d{1,20}$/.test(seed) || BigInt(seed) >= (1n << 64n)) {
  console.error("Usage: mise run properties [check|replay|stress] [unsigned 64-bit seed]");
  process.exit(2);
}

const [quick, frames] = counts;
const replay = mode === "replay";
const rules = "properties::quick::";
const simulations = "properties::frames::";
const sweep = "ground::properties::sweep_open_door_sightlines";
const groups = [
  { name: "Examples", args: ["properties::", "--skip", rules, "--skip", simulations, "--skip", sweep] },
  { name: "Rules", args: [rules], cases: quick },
  { name: "Game frames", args: [simulations], cases: frames },
];
if (mode === "stress") {
  groups.push({
    name: "Door sweep",
    args: ["--ignored", "--exact", sweep, "--show-output"],
  });
}

// Keep a preset reproducible even in a shell with other proptest settings.
const env = { ...process.env };
for (const name of Object.keys(env)) if (name.startsWith("PROPTEST_")) delete env[name];
env.PROPTEST_RNG_SEED = seed;
if (replay) {
  env.PROPTEST_MAX_SHRINK_ITERS = "256";
  env.PROPTEST_VERBOSE = "2";
}

function info(program: string, ...args: string[]) {
  return spawnSync(program, args, { encoding: "utf8" }).stdout?.trim();
}

const started = new Date().toISOString();
const commit = info("git", "rev-parse", "--short", "HEAD") || "unversioned";
const dirty = info("git", "status", "--porcelain") ? " (working tree modified)" : "";
const report = `target/properties-${mode}.md`;
const rows: string[] = [];
const logs: string[] = [];
let passed = true;
let inputs = 0;

for (const { name, args, cases } of groups) {
  console.log(`\n${name} (seed ${seed})`);
  const saved = replay && cases !== undefined;
  if (saved) args.push("--show-output");
  const start = performance.now();
  const result = spawnSync("cargo", ["test", "--locked", "--bin", "snowfear", "--", "--format", "pretty", ...args], {
    encoding: "utf8",
    env: { ...env, PROPTEST_CASES: String(cases ?? 0) },
  });
  const seconds = ((performance.now() - start) / 1000).toFixed(1);
  let output = [result.error?.message, result.stderr, result.stdout].filter(Boolean).join("\n").trim();
  // A filter that matched nothing is a broken check, even if Cargo exited successfully.
  const summary = /^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;/m.exec(result.stdout ?? "");
  const tests = Number(summary?.[1] ?? 0);
  let ok = result.status === 0 && tests > 0 && summary?.[3] === "0";
  if (!ok && result.status === 0) output += `\nMissing or ignored tests in ${name}.`;
  let count: number | undefined;
  if (ok && cases !== undefined) {
    count = tests * cases;
    if (saved) {
      // With zero fresh cases a property can pass without running any inputs.
      // Count proptest's actual successes, grouped by the Rust test that ran them.
      const blocks = output.split(/^---- .* stdout ----\r?$/m).slice(1);
      const hits = blocks.map(block => block.match(/^proptest: Test case passed\r?$/gm)?.length ?? 0);
      count = hits.reduce((sum, n) => sum + n, 0);
      if (hits.filter(n => n > 0).length !== tests) {
        ok = false;
        output += `\nMissing saved inputs in ${name}. Check proptest-regressions/ and the test source paths.`;
      }
    }
  }
  if (!ok) passed = false;
  console.log(output);
  inputs += count ?? 0;
  rows.push(`| ${name} | ${ok ? "Pass" : "Fail"} | ${summary?.[1] ?? "–"} | ${summary?.[2] ?? "–"} | ${count ?? "–"} | ${seconds}s |`);
  logs.push(`### ${name}\n\n~~~text\n${output}\n~~~`);
  if (!summary) break; // A build error prevents the remaining groups from running.
}

const total = !passed ? "Check the output below for the failure."
  : replay ? `${inputs} saved inputs passed. No fresh cases were requested.`
  : `${inputs.toLocaleString("en-US")} fresh cases passed.`;
await Bun.write(report, `# Snowfear property tests · ${passed ? "Passed" : "Failed"}

${commit}${dirty} · ${info("rustc", "--version")} · ${process.platform} ${process.arch} · ${started}

${total}

| Group | Result | Tests passed | Tests failed | ${replay ? "Saved inputs" : "Fresh cases"} | Time |
| --- | --- | ---: | ---: | ---: | ---: |
${rows.join("\n")}

Repeat with \`mise run properties ${mode} ${seed}\`. Times include Cargo startup and compilation.
${replay ? "Each property in a source file reuses that file’s seeds. One seed can exercise several properties." : "Fresh cases count only generated inputs in passing groups. Saved seeds, fixed examples and the door grid are separate."}
${mode === "stress" ? "" : "The full door sweep runs only in stress mode."}

## Test output

${logs.join("\n\n")}
`);
console.log(`\n${total} Report saved to ${report}`);
if (!passed) process.exit(1);
