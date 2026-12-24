import { routes } from "./routes";

const TYPES: Record<string, string> = { css: "text/css", js: "text/javascript", json: "application/json" };

const server = Bun.serve({
  hostname: "localhost",
  port: Number(process.env.PORT ?? 4178),
  fetch(request) {
    const path = new URL(request.url).pathname,
      all = routes(),
      make = all.get(path);
    if (!make)
      return all.has(`${path}/`) ? Response.redirect(`${path}/`, 302) : new Response("Not found", { status: 404 });
    const content = make();
    if (typeof content !== "string") return new Response(content);
    return new Response(content, {
      headers: { "content-type": `${TYPES[path.split(".")[1]] ?? "text/html"}; charset=utf-8` },
    });
  },
});
console.log(`The site is at ${server.url}`);
