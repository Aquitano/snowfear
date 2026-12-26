// From the repo root: node tools/report/run.mjs. CI reuses the ordinary test job.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync, appendFileSync } from "node:fs";
import { readTests } from "./results.mjs";
import { render } from "./render.mjs";

const { env } = process;
const [suiteFile, baseFile] = process.argv.slice(2);
const event = env.GITHUB_EVENT_PATH ? JSON.parse(readFileSync(env.GITHUB_EVENT_PATH, "utf8")) : {};
const seed = "51226";

function cargo(args, options = {}) {
  const clean = Object.fromEntries(Object.entries(env).filter(([k]) => !k.startsWith("PROPTEST_")));
  const run = spawnSync("cargo", ["test", "--locked", ...args], {
    env: { ...clean, ...options, CARGO_TERM_COLOR: "never" }, encoding: "utf8", maxBuffer: 32 * 1024 * 1024,
  });
  const result = readTests([run.error?.message, run.stderr, run.stdout].filter(Boolean).join("\n"), run.status);
  console.log(result.ok ? "Passed" : "Incomplete or failed", args.join(" "), result.summary ?? "");
  if (!result.ok) console.error(result.log);
  return result;
}

const suite = suiteFile
  ? readTests(existsSync(suiteFile) ? readFileSync(suiteFile, "utf8") : "", env.TEST_OUTCOME === "success" ? 0 : 1)
  : cargo([]);
const base = readTests(baseFile && existsSync(baseFile) ? readFileSync(baseFile, "utf8") : "");
const focused = ["--bin", "snowfear", "properties::", "--", "--format", "pretty", "--show-output"];
const trace = { PROPTEST_RNG_SEED: seed, PROPTEST_VERBOSE: "2" };
// Keep the tests' own case budgets. Count successes in both runs to separate
// the seeds shared by each source file from freshly generated inputs.
const replay = suite.summary
  ? cargo(focused, { ...trace, PROPTEST_CASES: "0", PROPTEST_MAX_SHRINK_ITERS: "256" })
  : readTests("No test binary was built.");
const seeded = suite.summary ? cargo(focused, trace) : readTests("No test binary was built.");
const { html, valid, summary } = render({
  suite, base, replay, seeded, seed, pr: event.pull_request,
  sha: env.GITHUB_SHA ?? spawnSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).stdout?.trim(),
  repository: env.GITHUB_REPOSITORY ?? "Aquitano/snowfear",
  run: env.GITHUB_RUN_ID, date: new Date().toISOString().slice(0, 10),
});
mkdirSync("target", { recursive: true });
writeFileSync("target/snowfear-report.html", html);
if (env.GITHUB_STEP_SUMMARY) appendFileSync(env.GITHUB_STEP_SUMMARY, summary);
console.log("Wrote target/snowfear-report.html");
if (!valid) process.exitCode = 1;
