// The first request starts the separate Go runtime. The hosted game only
// downloads it when people play together.
const snowfearSleep = (ms) => new Promise(resolve => setTimeout(resolve, ms));
const relayMap = /*RELAYS*/;
let tailcat;
let sequence = 0;
const pending = new Map();
const crewSockets = new Map();

async function startTailcat() {
  const packed = await payload("tailcat");
  const source = /*RUNTIME*/ + `
    onmessage = async ({data}) => {
      try {
        const stream = new Blob([data]).stream().pipeThrough(new DecompressionStream("gzip"));
        const go = new Go();
        const {instance} = await WebAssembly.instantiate(await new Response(stream).arrayBuffer(), go.importObject);
        await go.run(instance);
      } finally {
        postMessage("stopped");
      }
    };
  `;
  const url = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
  const worker = new Worker(url);
  URL.revokeObjectURL(url);
  return new Promise((resolve, reject) => {
    const failed = () => {
      worker.onerror = worker.onmessage = null;
      worker.terminate();
      tailcat = undefined;
      reject();
      for (const call of pending.values()) call.reject();
      pending.clear();
      for (const release of crewSockets.values()) release();
      crewSockets.clear();
    };
    worker.onerror = failed;
    worker.onmessage = ({data}) => {
      if (data === "ready") return resolve(worker);
      if (data === "stopped") return failed();
      const [id, value, ok] = data;
      const call = pending.get(id);
      pending.delete(id);
      if (ok) call.resolve(value);
      else call.reject();
    };
    worker.postMessage(packed, [packed.buffer]);
  });
}

function send(worker, op, socket, data) {
  const id = ++sequence;
  worker.postMessage([id, op, socket, data, relayMap]);
  return new Promise((resolve, reject) => pending.set(id, {resolve, reject}));
}

// Wait for our own board lookup to disconnect before joining. Only a
// different tab holding the lock means busy, regardless of frame time.
let crewReady = Promise.resolve();
function withCrew(socket, book, open) {
  return new Promise((resolve, reject) => {
    const closed = new Promise(release => crewSockets.set(socket, release));
    crewReady = crewReady.then(() => {
      if (!crewSockets.has(socket)) return reject();
      return navigator.locks.request("snowfear.crew.connection", { ifAvailable: true }, lock => {
        if (!lock) return reject("busy");
        if (!crewSockets.has(socket)) return reject();
        if (localStorage.getItem("snowfear.crew.v1") !== book) return reject("changed");
        resolve(open());
        return closed;
      });
    }).catch(() => reject());
  });
}

async function snowfearRequest(op, socket, data) {
  if (op === "close") {
    if (!tailcat) return;
    const worker = await tailcat.catch(() => null);
    if (!worker) return;
    const release = crewSockets.get(socket);
    crewSockets.delete(socket);
    // A waiting request can no longer open this socket. An active one
    // releases its identity only after the worker acknowledges shutdown.
    try {
      await send(worker, op, socket, null);
    } catch {
      // The worker has already stopped.
    } finally {
      release?.();
    }
    return;
  }
  const worker = await (tailcat ??= startTailcat().catch(error => {
    tailcat = undefined;
    throw error;
  }));
  const book = op === "host" ? data : op === "dial" && data[1];
  const open = () => send(worker, op, socket, data);
  return book ? withCrew(socket, book, open) : open();
}

async function snowfearSaveCrew(previous, data) {
  const key = "snowfear.crew.v1";
  await navigator.locks.request(key, () => {
    if (localStorage.getItem(key) !== (previous ?? null)) throw Error("Crew changed");
    localStorage.setItem(key, data);
  });
}

const inviteDialog = document.getElementById("invite");
const field = inviteDialog.querySelector("input");
const submit = inviteDialog.querySelector("button[type=submit]");
const dismiss = inviteDialog.querySelector("button[type=button]");
const note = inviteDialog.querySelector("p");
const joinHint = "Paste a link or code.";
let joined;
let opening = 0;

function snowfearTakeJoin() {
  const code = joined;
  joined = undefined;
  return code;
}

function snowfearInvite(code, hosting) {
  opening++;
  const link = hosting && /^https?:$/.test(location.protocol);
  inviteDialog.querySelector("h2").textContent = hosting ? "Invite friends" : "Join friends";
  note.textContent = hosting ? "Anyone with this invite can join while you host." : joinHint;
  field.removeAttribute("aria-invalid");
  field.readOnly = hosting;
  field.value = link ? location.origin + location.pathname + "#join=" + code : code;
  submit.textContent = hosting ? (link ? "Copy link" : "Copy code") : "Join";
  dismiss.textContent = hosting ? "Done" : "Cancel";
  inviteDialog.showModal();
  field.select();
}

inviteDialog.onkeydown = event => event.stopPropagation();
field.oninput = () => {
  if (!field.hasAttribute("aria-invalid")) return;
  field.removeAttribute("aria-invalid");
  note.textContent = joinHint;
};
dismiss.onclick = () => inviteDialog.close();
inviteDialog.onclose = () => {
  if (inviteDialog.open) return;
  field.value = "";
  document.querySelector("canvas")?.focus();
};
inviteDialog.querySelector("form").onsubmit = async event => {
  event.preventDefault();
  if (field.readOnly) {
    // A clipboard prompt can outlive the dialog, even if the host reopens the same link.
    const current = opening;
    try {
      await navigator.clipboard.writeText(field.value);
    } catch {
      if (!inviteDialog.open || current !== opening) return;
      field.select();
      note.textContent = "Use Copy on the selected invite.";
      return;
    }
    if (current !== opening) return;
  } else {
    const code = field.value.match(/(?:^|[^a-zA-Z0-9_-])(tc[a-zA-Z0-9_-]{39,191})(?![a-zA-Z0-9_-])/);
    if (!code) {
      note.textContent = "Check the link or code.";
      field.setAttribute("aria-invalid", "true");
      field.select();
      return;
    }
    joined = code[1];
  }
  inviteDialog.close();
};

// The fragment never goes to the static host. Remove it from history and
// ask before contacting anyone, even when following a shared link.
if (location.hash.startsWith("#join=")) {
  const code = location.hash.slice(6);
  history.replaceState(null, "", location.href.split("#")[0]);
  addEventListener("snowfear-ready", () => snowfearInvite(code, false), { once: true });
}
