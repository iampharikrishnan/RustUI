// Normal web app with no framework: imperative DOM, same workload shape.
const root = document.getElementById("app");

let count = 0;
const countEl = document.createElement("p");
countEl.id = "count";
countEl.textContent = "0";
root.appendChild(countEl);

let label = "";
const labelEl = document.createElement("p");
labelEl.id = "label";
labelEl.textContent = "";
root.appendChild(labelEl);

const list = document.createElement("ul");
list.id = "list";
root.appendChild(list);

const items = []; // [key, value]
const nodes = new Map();

function setCount(n) {
  count = n;
  countEl.textContent = String(n);
}

function setLabel(s) {
  label = s;
  labelEl.textContent = s;
}

function renderItem(key, value) {
  const li = document.createElement("li");
  li.dataset.key = key;
  li.textContent = value;
  return li;
}

function keyedInsert(key, value) {
  if (items.some(([k]) => k === key)) return;
  items.push([key, value]);
  const li = renderItem(key, value);
  nodes.set(key, li);
  list.appendChild(li);
}

function reverse() {
  items.reverse();
  // reorder existing nodes to match new order, preserving identity
  const ordered = items.map(([k]) => nodes.get(k));
  let cursor = list.firstChild;
  for (const node of ordered) {
    if (cursor !== node) list.insertBefore(node, cursor);
    cursor = node.nextSibling;
  }
}

window.__setCount = setCount;
window.__insertItem = keyedInsert;
window.__reverse = reverse;
window.__setLabel = setLabel;
document.body.dataset.activated = "true";
