export const isProperty = name => /(^|::)properties::/.test(name);

// Read libtest's pretty format, also used in the test job on main.
export function readTests(log, status = 0) {
  const tests = new Map();
  let current;
  let summary;
  for (const raw of log.split(/\r?\n/)) {
    const line = raw.replace(/^\d{4}-\d\d-\d\dT[\d:.]+Z /, "").replace(/\x1b\[[\d;]*m/g, "");
    const row = /^test ([\w:]+) \.\.\. (ok|FAILED|ignored)(?:, .*?)?$/.exec(line);
    if (row) tests.set(row[1], { result: row[2], inputs: 0 });
    const output = /^---- ([\w:]+) stdout ----$/.exec(line);
    if (output) current = tests.get(output[1]);
    if (current && line === "proptest: Test case passed") current.inputs++;
    const end = /^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;.*finished in ([\d.]+)s/.exec(line);
    if (end) {
      summary = { passed: +end[2], failed: +end[3], ignored: +end[4], seconds: +end[5] };
    }
  }
  const count = result => [...tests.values()].filter(t => t.result === result).length;
  const complete = Boolean(summary && summary.passed === count("ok") &&
    summary.failed === count("FAILED") && summary.ignored === count("ignored"));
  const ok = Boolean(complete && status === 0 && !summary.failed && summary.passed);
  // Keep the failure, including the smallest failing input. Successful traces can
  // contain thousands of lines of generated inputs.
  const text = log.replace(/^proptest: (?:Next test input: .*|Test case passed)\r?\n/gm, "")
    .replace(/\n{3,}/g, "\n\n").trim();
  return { tests, summary, complete, ok, log: text.slice(-32000) };
}

export function compare(suite, replay, seeded, base) {
  const baseline = base.complete ? base.tests : new Map();
  const names = new Set([...suite.tests.keys(), ...seeded.tests.keys(), ...replay.tests.keys(), ...baseline.keys()]);
  const rows = [...names].map(name => {
    const ordinary = suite.tests.get(name);
    const previous = baseline.get(name);
    const saved = replay.tests.get(name);
    const fresh = seeded.tests.get(name);
    const active = t => Boolean(t && t.result !== "ignored");
    const focused = isProperty(name) && active(ordinary);
    const failed = [ordinary, saved, fresh].some(t => t?.result === "FAILED");
    const mismatch = active(saved) !== focused || active(fresh) !== focused;
    const inputs = saved && fresh && saved.result === "ok" && fresh.result === "ok"
      ? fresh.inputs - saved.inputs : null;
    const problem = failed || mismatch || inputs < 0;
    return { name, ordinary, previous, saved, fresh, focused, problem, mismatch, inputs };
  });
  const focused = rows.filter(r => r.focused);
  let issue = "";
  if (!suite.ok || !replay.ok || !seeded.ok) issue = "A run failed or did not finish. See the test output below.";
  else if (rows.some(r => r.mismatch)) issue = "The property tests differ between runs. Rebuild and rerun from one checkout.";
  else if (rows.some(r => r.inputs < 0)) issue = "The seeded run exercised fewer inputs than the replay.";
  else if (!focused.some(r => r.inputs > 0)) issue = "No fresh inputs were recorded. Check the property filters and proptest output.";
  return { rows, focused, valid: !issue, issue };
}
