import { pictures } from "./markdown";
import { keepMeasures } from "./png";
import { routes } from "./routes";

const TYPES: Record<string, string> = { css: "text/css", js: "text/javascript", json: "application/json" };
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: Number(process.env.PORT ?? 4178),
  fetch(request) {
    const path = decodeURI(new URL(request.url).pathname),
      all = routes(),
      make = all.get(path);
    if (pictures.has(path)) return new Response(Bun.file(pictures.get(path)!));
    if (!make && all.has(`${path}/`)) return Response.redirect(`${path}/`, 302);
    const content = (make ?? all.get("/404.html")!)();
    keepMeasures();
    return typeof content === "string"
      ? new Response(content, {
          status: make ? 200 : 404,
          headers: { "content-type": `${TYPES[path.split(".")[1]] ?? "text/html"}; charset=utf-8` },
        })
      : new Response(content);
  },
});
console.log(`The site is at ${server.url}`);
