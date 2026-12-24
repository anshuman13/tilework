const base = document.currentScript.dataset.base,
  root = document.documentElement;
const $ = (selector) => document.querySelector(selector),
  all = (selector) => [...document.querySelectorAll(selector)];

$("#theme").onclick = () => {
  localStorage.theme = root.dataset.theme = root.dataset.theme === "dark" ? "light" : "dark";
};

const libs = all("button[data-lib]");
const showLib = (lib) => {
  localStorage.lib = root.dataset.lib = lib;
  for (const b of libs) b.setAttribute("aria-pressed", b.dataset.lib === lib);
  const to = new URL(location);
  if (lib === "phone") to.searchParams.set("lib", lib);
  else to.searchParams.delete("lib");
  history.replaceState(null, "", to);
};
libs.forEach((b) => {
  b.onclick = () => showLib(b.dataset.lib);
});
showLib(root.dataset.lib);

const menu = $("#menu"),
  showMenu = (open) => {
    root.classList.toggle("menu", open);
    menu.setAttribute("aria-expanded", open);
  };
menu.onclick = () => showMenu(!root.classList.contains("menu"));
const here = $("aside details a[aria-current]");
if (here && here.offsetTop > innerHeight - 120) here.closest("nav").scrollTop = here.offsetTop - 200;

const heads = all(".toc a").map((link) => [link, document.getElementById(decodeURIComponent(link.hash.slice(1)))]);
const mark = () => {
  const seen = heads.filter(([, head]) => head?.offsetParent),
    end = innerHeight + scrollY >= document.body.scrollHeight - 4;
  const now = end ? seen.at(-1) : (seen.findLast(([, head]) => head.getBoundingClientRect().top < 120) ?? seen[0]);
  for (const entry of heads) entry[0].classList.toggle("on", entry === now);
};
if (heads.length) {
  addEventListener("scroll", mark, { passive: true });
  mark();
  for (const b of libs) b.addEventListener("click", mark);
}

const find = $("#find"),
  field = $("#find input"),
  found = $(".found"),
  status = $("#find [role=status]");
let pages,
  at = 0;
const rankOne = (page, text) => {
  const title = page.title.toLowerCase(),
    words = page.words.toLowerCase();
  const place =
    title === text
      ? 0
      : title.startsWith(text)
        ? 1
        : title.includes(text)
          ? 2
          : words.split(/[ :]+/).includes(text)
            ? 3
            : words.includes(text)
              ? 4
              : page.line.toLowerCase().includes(text)
                ? 5
                : 9;
  return place * 2 + !page.libs.includes(root.dataset.lib);
};
const rank = (page, text) =>
  Math.min(rankOne(page, text), Math.max(...text.split(/\s+/).map((word) => rankOne(page, word))));
const pick = (to) => {
  const links = [...found.children];
  at = Math.max(0, Math.min(links.length - 1, to));
  links.forEach((link, i) => {
    link.classList.toggle("on", i === at);
  });
  links[at]?.scrollIntoView({ block: "nearest" });
};
const search = () => {
  if (!pages) return;
  const text = field.value.trim().toLowerCase();
  const hits = text
    ? pages
        .map((page) => [rank(page, text), page])
        .filter(([n]) => n < 18)
        .sort((a, b) => a[0] - b[0])
        .slice(0, 12)
        .map(([, page]) => page)
    : [];
  found.replaceChildren(
    ...hits.map((page) => {
      const link = document.createElement("a"),
        line = document.createElement("small"),
        kind = document.createElement("span");
      link.href = base + page.href + (page.libs.includes(root.dataset.lib) ? "" : `?lib=${page.libs[0]}`);
      line.textContent = page.line;
      kind.textContent = page.kind;
      link.append(page.title, kind, line);
      return link;
    }),
  );
  status.textContent = !text
    ? "Type a name, such as button or dialog."
    : hits.length
      ? ""
      : `Nothing is called “${field.value.trim()}”. Try another word.`;
  pick(0);
};
const openSearch = async () => {
  if (find.open) return;
  showMenu(false);
  field.value = "";
  find.showModal();
  field.focus();
  search();
  if (pages) return;
  try {
    const answer = await fetch(`${base}/search.json`);
    if (!answer.ok) throw 0;
    pages = await answer.json();
    search();
  } catch {
    status.textContent = "Could not load the search. Close it and try again.";
  }
};
$("#search").onclick = openSearch;
$("#find button").onclick = () => find.close();
field.oninput = search;
find.onclick = (event) => {
  if (event.target === find) find.close();
};
field.onkeydown = (event) => {
  if (event.key === "Enter") found.children[at]?.click();
  const next = { ArrowDown: at + 1, ArrowUp: at - 1 }[event.key];
  if (next !== undefined) {
    event.preventDefault();
    pick(next);
  }
};
addEventListener("keydown", (event) => {
  if (event.key === "Escape") showMenu(false);
  const typing = event.target.matches?.("input, textarea"),
    command = (event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k";
  if (!command && (event.key !== "/" || typing || event.metaKey || event.ctrlKey || event.altKey)) return;
  event.preventDefault();
  openSearch();
});

const copy = (text, label) =>
  navigator.clipboard
    .writeText(text)
    .then(
      () => "Copied",
      () => "Could not copy",
    )
    .then((said) => {
      label.dataset.text ??= label.textContent;
      const before = label.dataset.text;
      label.textContent = said;
      setTimeout(() => {
        label.textContent = before;
      }, 1500);
    });
all(".copy").forEach((b) => {
  b.onclick = () => copy(b.parentElement.querySelector("pre").textContent, b.lastElementChild);
});
all(".demo>details").forEach((d) => {
  const place = () => d.parentElement.style.setProperty("--bar", `${d.offsetTop + 9}px`);
  d.ontoggle = place;
  place();
});
all(".icons button").forEach((b) => {
  b.onclick = () => copy(b.dataset.name, b.lastElementChild);
});
$(".filter")?.addEventListener("input", (event) => {
  const text = event.target.value.trim().toLowerCase();
  const icons = all(".icons button");
  for (const icon of icons) icon.hidden = !icon.dataset.name.includes(text);
  $(".none").hidden = icons.some((icon) => !icon.hidden);
});
