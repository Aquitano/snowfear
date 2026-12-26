import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

// The write job deliberately has no checkout. Run its inline github-script
// against fake GitHub APIs in the read-only test job.
const workflow = new URL("../../.github/workflows/report-link.yml", import.meta.url);
const [, script] = readFileSync(workflow, "utf8").split(/\n +script: \|\r?\n/);
const source = { id: 2, full_name: "owner/game", owner: { login: "owner" } };
const head = { repo: source, sha: "a".repeat(40), ref: "changes" };
const pr = { number: 42, state: "open", head };

function fixture(current) {
  const comments = [{ id: 5, user: { login: "reviewer" }, body: "<!-- snowfear-gameplay-report -->" }];
  const artifact = { name: "snowfear-report.html", id: 7 };
  const rest = {
    pulls: {
      get: async args => {
        assert.equal(args.pull_number, current.number);
        return { data: current };
      },
      list: async args => {
        assert.equal(args.head, "contributor:changes");
        return { data: [current] };
      }
    },
    actions: { listWorkflowRunArtifacts: async () => ({ data: { artifacts: [artifact] } }) },
    issues: {
      listComments() {},
      createComment: async args => {
        assert.equal(args.issue_number, current.number);
        comments.push({ id: 6, user: { login: "github-actions[bot]" }, body: args.body });
      },
      updateComment: async args => {
        assert.equal(args.comment_id, 6);
        comments[1].body = args.body;
      }
    }
  };
  const invoke = (payload, runId = 100) => runInNewContext(`(async () => {${script}})()`, {
    github: { rest, paginate: async () => comments },
    context: { repo: { owner: "owner", repo: "game" }, payload, runId }
  });
  return { invoke, comments, artifact };
}

test("a new run updates one bot comment, skips stale runs and clears expired links", async () => {
  const { invoke, comments, artifact } = fixture(pr);
  const event = { pull_request: pr };
  await invoke(event);
  assert.match(comments[1].body, /runs\/100\/artifacts\/7/);
  artifact.id = 8;
  await invoke(event, 101);
  await invoke(event, 100);
  await invoke({ pull_request: { ...pr, head: { ...head, sha: "b".repeat(40) } } }, 102);
  assert.match(comments[1].body, /runs\/101\/artifacts\/8/);
  artifact.expired = true;
  await invoke(event, 103);
  assert.equal(comments.length, 2);
  assert.doesNotMatch(comments[1].body, /artifacts/);
  assert.match(comments[1].body, /runs\/103/);
});

test("a fork run without a PR number must match the open PR's repository, branch and SHA", async () => {
  const fork = { id: 3, full_name: "contributor/game", owner: { login: "contributor" } };
  const { invoke, comments } = fixture({ ...pr, head: { ...head, repo: fork } });
  const run = { id: 104, head_sha: head.sha, head_branch: head.ref, head_repository: fork, pull_requests: [] };
  await invoke({ workflow_run: { ...run, head_repository: { ...fork, id: 4 } } });
  await invoke({ workflow_run: { ...run, pull_requests: [{ number: 42 }, { number: 43 }] } });
  assert.equal(comments.length, 1);
  await invoke({ workflow_run: run });
  assert.match(comments[1].body, /runs\/104\/artifacts\/7/);
  assert.match(comments[1].body, /fork/);
});
