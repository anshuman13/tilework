/** The links and pictures of the pages in `text` that lead to no address in `known` or to no id. */
export const brokenLinks = (text: Map<string, string>, known: { has: (path: string) => boolean }) => {
  const ids = new Map(
    [...text].map(([path, html]) => [path, new Set([...html.matchAll(/ id="([^"]+)"/g)].map((m) => m[1]))]),
  );
  const broken: string[] = [];
  for (const [path, content] of text) {
    const found = path.endsWith(".json")
      ? JSON.parse(content).map((entry: { href: string }) => entry.href)
      : [...content.matchAll(/ (?:href|src)="([^"]*)"|url\(([^)]+)\)/g)].map((m) => m[1] ?? m[2]);
    for (const address of new Set<string>(found)) {
      if (/^(https?|mailto|data):/.test(address)) continue;
      const [page, id] = address.split("#"),
        target = page || path;
      if (!known.has(target) || (id && !ids.get(target)?.has(id))) broken.push(`${path} links to ${address}`);
    }
  }
  return broken;
};
