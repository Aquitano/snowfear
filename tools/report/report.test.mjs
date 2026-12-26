import test from "node:test";
import assert from "node:assert/strict";
import { readTests, compare } from "./results.mjs";
import { indexFunctions, render } from "./render.mjs";

const name = "playthrough::properties::example";
const successes = n => "proptest: Test case passed\n".repeat(n);
function run(n) {
  return readTests(`test ${name} ... ok
test playthrough::properties::sweep ... ignored, long run

---- ${name} stdout ----
${successes(n)}
test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.06s`);
}

test("links synchronous and async Rust tests, omitting ambiguous names", () => {
  const links = new Map();
  indexFunctions(links, "src/game.rs", "fn play() {}\nfn setup() {}");
  indexFunctions(links, "src/api.rs", "    #[tokio::test]\r\n    async fn fetch() {}\r\nfn setup() {}");
  assert.equal(links.get("play"), "src/game.rs#L1");
  assert.equal(links.get("fetch"), "src/api.rs#L2");
  assert.equal(links.get("setup"), null);
});

test("subtracts replayed inputs, excludes ignored tests and accepts missing base logs", () => {
  const result = compare(run(0), run(4), run(36), readTests(""));
  assert.ok(result.valid);
  assert.equal(result.focused.length, 1);
  assert.equal(result.focused[0].inputs, 32);
  assert.equal(result.rows.length, 2);
});

test("incomplete or empty runs cannot report success", () => {
  assert.ok(!readTests("test " + name + " ... ok").ok);
  assert.ok(!readTests(run(0).log, 1).ok);
  assert.ok(!compare(run(0), run(4), run(4), run(0)).valid);
  assert.ok(!compare(run(0), run(4), readTests("compiler error"), run(0)).valid);
});

test("flags a stale test binary even if both focused runs passed", () => {
  const other = readTests(run(0).log.replaceAll(name, "ground::properties::other"));
  const comparison = compare(other, run(1), run(12), run(0));
  assert.equal(comparison.valid, false);
  assert.match(comparison.issue, /differ between runs/);
});

test("a truncated base cannot be confused with added tests", () => {
  const partial = readTests(run(0).log.replace("1 passed", "2 passed"));
  const result = compare(run(0), run(1), run(3), partial);
  assert.equal(result.valid, true);
  assert.equal(result.focused[0].previous, undefined);
});

test("a compiler error still has a report and a failed status", () => {
  const error = readTests("error: cannot find function", 101);
  const page = render({ suite: error, base: readTests(""), replay: readTests(""), seeded: readTests(""),
    repository: "owner/name", seed: "51226", date: "2026-01-02" });
  assert.equal(page.valid, false);
  assert.match(page.html, /cannot find function/);
  assert.match(page.summary, /did not finish/);
});

test("reads timestamped GitHub output and compares tests by name", () => {
  const base = readTests(run(0).log.replaceAll(name, "ground::properties::old")
    .replace(/^/gm, "2026-12-26T14:06:24.1683040Z "));
  const result = compare(run(0), run(1), run(257), base);
  assert.ok(base.ok);
  assert.equal(result.rows.find(row => row.name.endsWith("::old")).ordinary, undefined);
  assert.equal(result.focused[0].previous, undefined);
});

test("shows failures, escapes untrusted output and keeps the reproduction command", () => {
  const failed = readTests(`test ${name} ... FAILED
minimal failing input: x = 1
</pre><script>alert(1)</script>
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.20s`, 101);
  const report = render({ suite: run(0), replay: run(2), seeded: failed, base: readTests(""),
    repository: "owner/name", seed: "51226", date: "2026-01-02" });
  assert.equal(report.valid, false);
  assert.match(report.html, /minimal failing input: x = 1/);
  assert.doesNotMatch(report.html, /<script>alert/);
  assert.match(report.html, /PROPTEST_RNG_SEED=51226 cargo test/);
  assert.match(report.html, /data-filter="problem" aria-pressed="true"/);
});
