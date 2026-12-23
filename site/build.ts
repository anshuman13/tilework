import { rmSync } from "fs";
import { join } from "path";
import { routes } from "./routes";

const OUT = join(import.meta.dir, "build");
rmSync(OUT, { recursive: true, force: true });

const all = routes(), text = new Map<string, string>();
for (const [path, make] of all) {
  const content = make();
  if (typeof content === "string") text.set(path, content);
  await Bun.write(join(OUT, path.endsWith("/") ? `${path}index.html` : path), content);
}

const ids = new Map([...text].map(([path, html]) => [path, new Set([...html.matchAll(/ id="([^"]+)"/g)].map(m => m[1]))]));
const broken: string[] = [];
for (const [path, content] of text) {
  const found = path.endsWith(".json")
    ? JSON.parse(content).map((entry: { href: string }) => entry.href)
    : [...content.matchAll(/ (?:href|src)="([^"]*)"|url\(([^)]+)\)/g)].map(m => m[1] ?? m[2]);
  for (const address of new Set<string>(found)) {
    if (/^(https?|mailto|data):/.test(address)) continue;
    const [page, id] = address.split("#"), target = page || path;
    if (!all.has(target) || (id && !ids.get(target)?.has(id))) broken.push(`${path} links to ${address}`);
  }
}
if (broken.length) {
  console.error(`Broken links:\n${broken.join("\n")}`);
  process.exit(1);
}
const pages = [...text.keys()].filter(path => path.endsWith("/")).length;
console.log(`${pages} pages in site/build, no broken links`);
