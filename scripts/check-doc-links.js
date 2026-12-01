import fs from "node:fs";
import path from "node:path";

const root = process.cwd();
const markdownFiles = [];

function visit(directory) {
  for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
    if (entry.name === "node_modules" || entry.name === ".git" || entry.name === "target") continue;
    const full = path.join(directory, entry.name);
    if (entry.isDirectory()) visit(full);
    else if (entry.name.endsWith(".md")) markdownFiles.push(full);
  }
}

visit(root);

const broken = [];
for (const file of markdownFiles) {
  const text = fs.readFileSync(file, "utf8");
  const links = text.matchAll(/\[[^\]]*\]\(([^)#]+)(?:#[^)]+)?\)/g);
  for (const match of links) {
    const target = match[1];
    if (/^(?:https?:|mailto:)/.test(target)) continue;
    const clean = decodeURIComponent(target.replace(/^<|>$/g, ""));
    const resolved = path.resolve(path.dirname(file), clean);
    if (!fs.existsSync(resolved)) broken.push(`${path.relative(root, file)} -> ${target}`);
  }
}

if (broken.length) {
  console.error("Broken local Markdown links:");
  for (const item of broken) console.error(`- ${item}`);
  process.exit(1);
}

console.log(`Checked ${markdownFiles.length} Markdown files: all local links exist.`);
