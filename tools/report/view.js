const rows = [...document.querySelectorAll(".matrix details")];
const buttons = [...document.querySelectorAll("[data-filter]")];
const query = document.querySelector("input");
let filter = buttons.find(button => button.getAttribute("aria-pressed") === "true").dataset.filter;

function show(key) {
  filter = key;
  for (const button of buttons) button.setAttribute("aria-pressed", String(button.dataset.filter === key));
  const term = query.value.trim().toLowerCase();
  let n = 0;
  for (const row of rows) {
    row.hidden = !row.dataset.groups.split(" ").includes(key) || !row.textContent.toLowerCase().includes(term);
    if (!row.hidden) n++;
  }
  document.querySelector("#shown").textContent = n + (n === 1 ? " test" : " tests");
  document.querySelector("#empty").hidden = n > 0;
}
for (const button of buttons) button.onclick = () => show(button.dataset.filter);
query.oninput = () => show(filter);
document.querySelector("#reset").onclick = () => { query.value = ""; show("all"); query.focus(); };
show(filter);

for (const button of document.querySelectorAll(".copy")) {
  button.onclick = async () => {
    const code = button.previousElementSibling;
    try {
      await navigator.clipboard.writeText(code.textContent);
      button.textContent = "Copied";
    } catch {
      const selection = getSelection();
      selection.selectAllChildren(code);
      button.textContent = "Selected";
    }
    setTimeout(() => { button.textContent = "Copy"; }, 1600);
  };
}
