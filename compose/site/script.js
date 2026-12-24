const root = document.documentElement;
const $ = (selector) => document.querySelector(selector);
const all = (selector) => [...document.querySelectorAll(selector)];

$("#theme").onclick = () => {
  root.dataset.theme = root.dataset.theme === "dark" ? "light" : "dark";
  localStorage.theme = root.dataset.theme;
};

const menu = $("#menu");
const showMenu = (open) => {
  root.classList.toggle("menu", open);
  menu.textContent = open ? "Close" : "Menu";
  menu.setAttribute("aria-expanded", open);
};
menu.onclick = () => showMenu(!root.classList.contains("menu"));

const find = $("#find"),
  field = $("#find input"),
  found = $(".found"),
  status = $("#find [role=status]");
let pages;

const search = () => {
  const text = field.value.trim().toLowerCase();
  const rank = (page) => {
    const title = page.title.toLowerCase();
    return title === text ? 0 : title.startsWith(text) ? 1 : title.includes(text) ? 2 : 3;
  };
  const hits = !pages
    ? []
    : !text
      ? pages.filter((page) => page.help)
      : pages
          .filter((page) => `${page.title} ${page.words}`.toLowerCase().includes(text))
          .sort((a, b) => rank(a) - rank(b));
  found.replaceChildren(
    ...hits.map((page) => {
      const link = document.createElement("a"),
        kind = document.createElement("span");
      link.href = page.href;
      kind.textContent = page.kind;
      link.append(page.title, kind);
      return link;
    }),
  );
  status.textContent = text && pages && !hits.length ? "Nothing has that name." : "";
};
const openSearch = async () => {
  if (find.open) return;
  showMenu(false);
  field.value = "";
  search();
  find.showModal();
  field.focus();
  if (pages) return;
  try {
    pages = await (await fetch("/search.json")).json();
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
find.onkeydown = (event) => {
  const links = [...found.children],
    at = links.indexOf(document.activeElement);
  if (event.key === "Enter" && at < 0 && document.activeElement === field && links.length) links[0].click();
  const next = { ArrowDown: at + 1, ArrowUp: at - 1 }[event.key];
  if (next === undefined) return;
  event.preventDefault();
  (next < 0 ? field : links[next])?.focus();
};
addEventListener("keydown", (event) => {
  if (event.key === "Escape") showMenu(false);
  const typing = event.target.matches?.("input, textarea");
  if (event.key !== "/" || typing || event.metaKey || event.ctrlKey || event.altKey) return;
  event.preventDefault();
  openSearch();
});

const said = (label, text) => {
  label.dataset.text ??= label.textContent;
  const before = label.dataset.text;
  label.textContent = text;
  setTimeout(() => {
    label.textContent = before;
  }, 1500);
};
const copy = (text, label) =>
  navigator.clipboard.writeText(text).then(
    () => said(label, "Copied"),
    () => said(label, "Could not copy"),
  );

all(".copy").forEach((button) => {
  button.onclick = () => copy(button.nextElementSibling.textContent, button);
});
all(".icons button").forEach((button) => {
  button.onclick = () => copy(button.dataset.name, button.lastChild);
});
$(".filter")?.addEventListener("input", (event) => {
  const text = event.target.value.trim().toLowerCase();
  const icons = all(".icons button");
  for (const icon of icons) icon.hidden = !icon.dataset.name.includes(text);
  $(".none").hidden = icons.some((icon) => !icon.hidden);
});
const themes = all(".pick button");
themes.forEach((button) => {
  button.onclick = () => {
    for (const other of themes) other.setAttribute("aria-pressed", other === button);
    ["light", "dark"].forEach((mode) => {
      const { style } = $(`.${mode}-colours`);
      style.setProperty("--accent", button.dataset[mode]);
      style.setProperty("--soft", button.dataset[`${mode}Soft`]);
    });
  };
});
$("#play")?.addEventListener("click", () => $(".motion").classList.toggle("go"));
