import { existsSync, readFileSync, readdirSync } from "node:fs";
import { createHash } from "node:crypto";
import { compare, isProperty } from "./results.mjs";

const asset = name => readFileSync(new URL(name, import.meta.url), "utf8");
const escape = text => String(text).replaceAll("&", "&amp;").replaceAll("<", "&lt;")
  .replaceAll(">", "&gt;").replaceAll('"', "&quot;");
const count = n => n.toLocaleString("en-US");
const labels = { ok: "Pass", FAILED: "Fail", ignored: "Skip" };
const badge = test => test ? `<b class="${test.result}">${labels[test.result]}</b>` : "<span>–</span>";
const command = text => `<div class="cmd"><code>${escape(text)}</code><button class="copy">Copy</button></div>`;

// Use an exact source line only when the function name is unambiguous.
export function indexFunctions(links, path, source) {
  source.split("\n").forEach((line, i) => {
    const match = /^\s*(?:async\s+)?fn\s+(\w+)\s*\(/.exec(line);
    if (match) links.set(match[1], links.has(match[1]) ? null : `${path}#L${i + 1}`);
  });
}

function sources() {
  const links = new Map();
  if (!existsSync("src")) return links;
  for (const file of readdirSync("src", { recursive: true })) {
    const path = file.replaceAll("\\", "/");
    if (!/^[\w/]+\.rs$/.test(path)) continue;
    indexFunctions(links, "src/" + path, readFileSync("src/" + path, "utf8"));
  }
  return links;
}

export function render({ suite, base, replay, seeded, pr, seed, sha, repository, run, date }) {
  const { rows, focused, valid, issue } = compare(suite, replay, seeded, base);
  const repo = `https://github.com/${escape(repository)}`;
  const title = pr ? `Pull request #${Number(pr.number)}` : "Local checkout";
  const revision = sha ? escape(sha.slice(0, 7)) : "Local";
  const baseSha = escape(pr?.base.sha.slice(0, 7) ?? "Base");
  const url = pr ? `${repo}/pull/${Number(pr.number)}` : repo;
  const job = run ? `<a href="${repo}/actions/runs/${Number(run)}">Workflow run ↗</a>` : "";
  const passes = tests => [...tests.tests].filter(([key, t]) =>
    isProperty(key) && t.result === "ok").length;
  const total = tests => [...tests.tests].filter(([key, t]) =>
    isProperty(key) && t.result !== "ignored").length;
  const saved = focused.reduce((n, r) => n + (r.saved?.result === "ok" ? r.saved.inputs : 0), 0);
  const fresh = focused.reduce((n, r) => n + Math.max(0, r.inputs ?? 0), 0);
  const stats = suite.summary;
  const summary = `### Snowfear · ${valid ? "Passed" : "Needs attention"}\n\n` +
    (issue ? issue + "\n\n" : "") +
    (stats ? `Rust suite — ${stats.passed} passed, ${stats.failed} failed, ${stats.ignored} ignored.\n\n` : "The Rust suite did not finish.\n\n") +
    `${focused.length} focused checks. ${count(saved)} saved inputs and ${count(fresh)} fresh cases in passing checks. Seed ${seed}.\n\n` +
    (focused.length ? "<details><summary>Compare focused checks</summary>\n\n" +
      "| Check | Base | Suite | Replay | Seeded |\n| --- | --- | --- | --- | --- |\n" +
      focused.map(r => "| " + [r.name.split("::").at(-1).replaceAll("_", " "),
        ...[r.previous, r.ordinary, r.saved, r.fresh].map(t => labels[t?.result] ?? "–")].join(" | ") + " |").join("\n") +
      "\n\n</details>\n\n" : "");

  function bar(label, data) {
    const n = total(data), ok = data.complete ? passes(data) : 0;
    return `<div class="bar">${label}<meter min="0" max="${n || 1}" value="${ok}"></meter>
      <strong>${data.complete ? ok + " / " + n : "—"}</strong></div>`;
  }
  const lines = sources();
  const filters = { focused: "Focused", problem: "Problems", changed: "Changed", all: "All" };
  const buckets = Object.fromEntries(Object.keys(filters).map(k => [k, 0]));
  const table = rows.sort((a, b) => Number(b.problem) - Number(a.problem) || a.name.localeCompare(b.name)).map(row => {
    const { name, ordinary, previous, fresh, saved, focused, problem, inputs } = row;
    const changed = base.complete && suite.complete && previous?.result !== ordinary?.result;
    const groups = ["all", focused && "focused", problem && "problem", changed && "changed"].filter(Boolean);
    groups.forEach(k => buckets[k]++);
    const test = name.split("::").at(-1);
    const line = lines.get(test);
    const source = line && ordinary && sha
      ? `<a href="${repo}/blob/${escape(sha)}/${line}">${line}</a>` : "";
    const rerun = `cargo test --locked --bin snowfear ${name} -- --exact`;
    const cases = inputs > 0 ? `${count(saved.inputs)} saved · ${count(inputs)} fresh` : "";
    const prefix = fresh?.inputs || fresh?.result === "FAILED" ? `PROPTEST_RNG_SEED=${seed} ` : "";
    const repeat = !ordinary ? (suite.complete ? "Only present on the base commit." : "No suite result.")
      : ordinary.result === "ignored" ? "Ignored by the default Rust suite." : command(prefix + rerun);
    return `<details data-groups="${groups.join(" ")}">
      <summary class="row"><strong>${test.replaceAll("_", " ")}</strong>${badge(previous)}${badge(ordinary)}${badge(saved)}${badge(fresh)}</summary>
      <div class="extra"><code>${name}</code><p>${source} ${cases}</p>
      ${repeat}
      ${saved?.inputs || saved?.result === "FAILED" ? command(`PROPTEST_CASES=0 PROPTEST_MAX_SHRINK_ITERS=256 PROPTEST_RNG_SEED=${seed} ${rerun}`) : ""}
      </div></details>`;
  }).join("\n");
  const initial = buckets.problem ? "problem" : buckets.focused ? "focused" : "all";
  const buttons = Object.entries(filters).map(([k, label]) =>
    `<button data-filter="${k}" aria-pressed="${k === initial}">${label} · ${buckets[k]}</button>`).join("");
  const logs = [["Rust suite", suite], ["Saved inputs", replay], ["Seeded checks", seeded]].map(([label, data]) =>
    `<details ${data.ok ? "" : "open"}><summary>${label} · ${data.ok ? "Passed" : "Needs attention"} · ${data.summary?.seconds ?? "–"}s</summary>
      <pre tabindex="0">${escape(data.log || "No test output available. See the workflow run.")}</pre></details>`).join("");
  const image = existsSync("docs/screenshot.png") && readFileSync("docs/screenshot.png").toString("base64");
  const js = asset("view.js").replaceAll("\r\n", "\n");
  const hash = createHash("sha256").update(js).digest("base64");
  const html = `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; script-src 'sha256-${hash}'; base-uri 'none'; form-action 'none'">
<title>Snowfear · ${title} · ${revision}</title><link rel="icon" href="data:,">
<style>${asset("style.css")}</style></head>
<body><header><div class="wrap">
<nav><strong>SNOWFEAR <span> / GAMEPLAY REVIEW</span></strong><a href="${url}">${title} ↗</a></nav>
<div class="hero"><section>
<small>${escape(date)}　/　${pr ? "TEST MERGE" : "CHECKOUT"} ${revision}</small>
<h1>${valid ? `All ${focused.length} checks <em>pass.</em>` : "Review needed."}</h1>
${issue ? `<p class="issue">${issue}</p>` : ""}
<p>${stats ? `${stats.passed} Rust tests passed, ${stats.failed} failed and ${stats.ignored} were ignored.` : "The Rust suite did not finish. Check the output below."}</p>
${pr ? bar("Base " + baseSha, base) : ""}${bar("Current", suite)}
<p class="caption">Focused tests in the regular Rust suite. ${pr && !base.complete ? "Base results unavailable." : ""}</p>
</section>
${image ? `<figure><img alt="A traveller between train cars beside a burning stove" src="data:image/png;base64,${image}">
<figcaption>Repository screenshot · docs/screenshot.png</figcaption></figure>` : ""}</div></div></header>
<main class="wrap">
<section class="stats">
<div><strong>${stats?.passed ?? "–"}</strong>Rust tests passed</div>
<div><strong>${count(fresh)}</strong>Fresh cases</div><div><strong>${count(saved)}</strong>Saved inputs</div>
<div><strong>${seed}</strong>Property seed</div></section>
<section><h2>Test by test</h2>
<p>${pr ? `<a href="${repo}/commit/${escape(pr.head.sha)}">Head ${escape(pr.head.sha.slice(0, 7))}</a> tested with base ${baseSha}.` : ""}
Expand a test for its Rust name and commands. Changed compares each revision’s own suite by name.
A dash means no result. Input counts cover passing property runs only.</p>
<div class="filters">${buttons}<input type="search" aria-label="Search checks" placeholder="Search checks…"></div>
<div class="matrix"><div class="row columns"><strong id="shown" aria-live="polite">Tests</strong><span>Base</span><span>Suite</span><span>Replay</span><span>Seeded</span></div>
${table}<p id="empty" hidden>No matches. <button id="reset">Show all</button></p></div></section>
<section class="logs"><h2>Test output</h2>
<p>Replay runs fixed examples and saved seeds. The seeded run adds fresh inputs using each test’s own budget.
Verbose generated inputs are omitted. Each log shows up to its last 32,000 characters. ${job}</p>${logs}</section>
<section><h2>Run it again</h2><p>From the Snowfear checkout with Rust and Node.js installed</p>
${command("node tools/report/run.mjs")}
${command(`PROPTEST_RNG_SEED=${seed} cargo test --locked --bin snowfear properties::`)}</section>
</main><script>${js}</script></body></html>`;
  return { html, valid, summary };
}
