import { rmSync } from "node:fs";
import { join } from "node:path";
import { brokenLinks } from "./links";
import { routes } from "./routes";

const OUT = join(import.meta.dir, "build");
rmSync(OUT, { recursive: true, force: true });

const all = routes(),
  text = new Map<string, string>();
for (const [path, make] of all) {
  const content = make();
  if (typeof content === "string") text.set(path, content);
  await Bun.write(join(OUT, path.endsWith("/") ? `${path}index.html` : path), content);
}

const broken = brokenLinks(text, all);
if (broken.length) {
  console.error(`Broken links:\n${broken.join("\n")}`);
  process.exit(1);
}
const pages = [...text.keys()].filter((path) => path.endsWith("/")).length;
console.log(`${pages} pages in site/build, no broken links`);
