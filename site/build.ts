import { rmSync } from "node:fs";
import { join } from "node:path";
import { BASE, pictures } from "./markdown";
import { keepMeasures } from "./png";
import { routes } from "./routes";

const OUT = join(import.meta.dir, "build");
rmSync(OUT, { recursive: true, force: true });
const text = new Map<string, string>();
for (const [path, make] of routes()) {
  const content = make();
  if (typeof content === "string") text.set(path, content);
  await Bun.write(join(OUT, path.endsWith("/") ? `${path}index.html` : path), content);
}
for (const [path, file] of pictures) await Bun.write(join(OUT, path), Bun.file(file));
keepMeasures();

const broken = new Set<string>();
for (const [path, html] of text)
  if (/\/$|html$/.test(path))
    for (const [, to] of html.matchAll(/ href="(\/[^"#?]*|#[^"]*)/g)) {
      if (to.startsWith("#")) {
        if (!html.includes(`id="${to.slice(1)}"`)) broken.add(`${path} links to ${to}`);
      } else if (!to.startsWith(`${BASE}/`) || (!text.has(to.slice(BASE.length)) && !/\.(css|svg)$/.test(to)))
        broken.add(`${path} links to ${to}`);
    }
if (broken.size) {
  console.error([...broken].join("\n"));
  process.exit(1);
}
console.log(
  `${[...text.keys()].filter((x) => x.endsWith("/")).length} pages and ${pictures.size} pictures in site/build, no broken links`,
);
