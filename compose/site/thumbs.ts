import { icon } from "./icons";
import { type Mode, role } from "./repo";

const d = (c: string, h = "", st = "") => `<div class="${c}"${st ? ` style="${st}"` : ""}>${h}</div>`;
const btn = (t: string, c = "") => d(`b ${c}`, t);
const box = (h: string, w = 190) => d("f", h, `width:${w}px`);
const lab = (t: string, h: string) => d("col", d("lb", t) + h, "gap:5px");
const row = (t: string, m = "", end = "", lead = "") =>
  d("r", lead + d("grow", d("t", t) + (m ? d("m", m) : "")) + end);
const ph = (h: string, top = false) => d(`ph${top ? " top" : ""}`, h);
const ln = (w: number | string) => d("ln", "", `width:${typeof w === "number" ? `${w}px` : w}`);
const check = (on: boolean, t: string) =>
  d("r tight", d(`cb${on ? " on" : ""}`, on ? icon("check", 12) : "") + d("t", t));
const radio = (on: boolean, t: string) => d("r tight", d(`rb${on ? " on" : ""}`) + d("t", t));
const veil = (h: string, end = false) => ph(d(`veil${end ? " end" : ""}`, h));
const dlg = (h: string) => d("dlg", h);
const lines = ln("100%") + ln("76%");
const two = (mode: Mode) => `background:${role("page", mode)};color:${role("text", mode)}`;
const nav = (n: string, t: string, on = false) => d(`nv${on ? " on" : ""}`, d("pill", icon(n, 16)) + t);

/** A small drawing of each component, by the name of its page. */
const THUMBS: Record<string, string> = {
  button: btn("Save", "fill") + btn("Cancel"),
  "icon-button": icon("search", 22) + icon("star-empty", 22) + icon("kebab-vertical", 22),
  fab: d("fab", icon("add", 24)),
  "action-bar": d(
    "r",
    icon("close", 15) + d("t grow", "2 chosen") + btn("Archive", "sm fill"),
    "width:200px;padding:6px 8px 6px 14px;border:1px solid;border-radius:99px;gap:8px",
  ),
  link: d("lk", "Open the plan"),
  "text-field": lab("Name", box("Garden plan")),
  "text-area": lab(
    "Note",
    d(
      "f",
      "Water the lemon tree every third day",
      "width:190px;height:74px;align-items:flex-start;padding-top:9px;white-space:normal",
    ),
  ),
  "inline-field": d("t", "Garden plan<span class='caret'></span>", "font-size:18px;font-weight:600"),
  "number-field": lab("Guests", box(d("grow", "4") + icon("remove", 15) + icon("add", 16))),
  "search-field": d("f", `${icon("search", 16)}<span class='mu'>Search notes</span>`, "width:190px;border-radius:99px"),
  "one-time-code": ["4", "0", "7", ""]
    .map((x) => d(`otp${x ? "" : " now"}`, x || "<span class='caret'></span>"))
    .join(""),
  checkbox: d("col", check(true, "Tomatoes") + check(true, "Basil") + check(false, "Lemons")),
  "radio-group": d("col", radio(true, "English") + radio(false, "Norwegian") + radio(false, "Hindi")),
  switch: d("sw on", "<i></i>") + d("sw", "<i></i>"),
  "segmented-control": d("seg", d("on", "Day") + d("", "Week") + d("", "Month")),
  chip: d("chip on", "Home") + d("chip", "Garden") + d("chip", "Trips"),
  select: lab("Notebook", box(d("grow", "Home") + icon("chevron-down", 15))),
  combobox: d(
    "col",
    box("Gar<span class='caret'></span>") + d("menu", d("mi on", "Garden") + d("mi", "Garage"), "width:190px"),
    "gap:5px",
  ),
  slider: d("sl", "<i></i><b></b>"),
  "date-field": lab("Date", box(d("grow", "14 March") + icon("calendar", 16))),
  "time-field": lab("Time", box(d("grow", "09:30") + icon("clock", 16))),
  section: d(
    "col",
    d("r", d("lb grow", "This week") + icon("add", 15)) + ln("100%") + ln("76%"),
    "width:190px;gap:12px",
  ),
  "list-row": d(
    "card",
    row("Garden plan", "Changed today", icon("chevron-right", 15), icon("note", 18)),
    "width:210px",
  ),
  "property-chip": d("chip", "Booked", "border-radius:99px") + d("chip", "Lofoten", "border-radius:99px"),
  "round-card": d(
    "card",
    row("Order", "", d("m", "Day")) + row("Notes", "", d("sw on", "<i></i>")),
    "width:200px;border-radius:24px",
  ),
  "swipe-row": d("swipe", d("ok", icon("check", 16)) + d("over", "Garden plan")),
  "pull-to-refresh": ph(
    d("col", d("spin", "", "margin:auto") + ln("100%") + ln("100%") + ln("70%"), "gap:12px;padding:16px"),
    true,
  ),
  "load-more": d(
    "col",
    ln(190) + ln(190) + d("r", btn("Show more", "sm"), "justify-content:center;margin-top:6px"),
    "gap:10px",
  ),
  tree: d(
    "col",
    d("r tight", icon("chevron-down", 14) + icon("folder", 16) + d("t", "Garden")) +
      d("r tight", icon("file", 15) + d("t", "Seeds"), "padding-left:34px") +
      d("r tight", icon("file", 15) + d("t", "Watering"), "padding-left:34px"),
  ),
  "floating-header": d(
    "r",
    d("chip", icon("back", 16), "border-radius:99px;padding:6px") +
      d("t grow", "Garden plan") +
      d("chip", icon("add", 16) + icon("dots", 16), "border-radius:99px;padding:6px 10px;gap:10px"),
    "width:210px;gap:10px",
  ),
  "page-header": ph(
    d("bar", icon("arrow-left", 17) + d("t grow", "Garden plan", "font-weight:600") + icon("kebab-vertical", 17)) +
      d("col", lines, "padding:14px;gap:10px"),
    true,
  ),
  "nav-bar": ph(
    d("col grow", lines, "padding:14px;gap:10px") +
      d("navs", nav("note", "Notes", true) + nav("calendar", "Week") + nav("gear", "Settings")),
  ),
  "floating-bar": ph(
    d("col grow", lines, "padding:14px;gap:10px") +
      d(
        "r",
        d("pill on", icon("note", 15)) + icon("calendar", 15) + icon("gear", 15),
        "margin:0 24px 12px;padding:5px 14px 5px 5px;border:1px solid;border-radius:99px;gap:16px",
      ),
  ),
  "nav-rail": d(
    "wide",
    d("rail", d("pill on", icon("note", 15)) + icon("calendar", 15) + icon("gear", 15)) +
      d("col grow", ln("100%") + ln("100%") + ln("60%"), "padding:16px;gap:11px"),
  ),
  "side-drawer": d("wide veiled", d("drawer", d("mi on", "Notes") + d("mi", "Garden") + d("mi", "Trips"))),
  tabs: d("tabs", d("on", "Notes") + d("", "Photos") + d("", "Dates")),
  breadcrumbs: d(
    "r tight",
    `<span class='mu'>Home</span>${icon("chevron-right", 13)}<span class='mu'>Garden</span>${icon("chevron-right", 13)}${d("t", "Seeds")}`,
  ),
  dialog: veil(
    dlg(
      d("t", "Keep the changes?", "font-weight:600") +
        ln("90%") +
        d("r", btn("No", "sm") + btn("Keep", "sm fill"), "justify-content:flex-end;gap:6px"),
    ),
  ),
  "confirm-dialog": veil(
    dlg(
      d("t", "Delete this note?", "font-weight:600") +
        ln("90%") +
        d("r", btn("Cancel", "sm") + btn("Delete", "sm bad"), "justify-content:flex-end;gap:6px"),
    ),
  ),
  "text-dialog": veil(
    dlg(
      d("t", "Rename", "font-weight:600") +
        d("f", "Garden<span class='caret'></span>", "height:30px") +
        d("r", btn("Save", "sm fill"), "justify-content:flex-end"),
    ),
  ),
  sheet: veil(d("sheet", d("handle") + d("t", "Sort by", "font-weight:600") + ln("70%") + ln("55%")), true),
  "page-sheet": veil(
    d(
      "sheet",
      d("r", d("t grow", "Garden plan", "font-weight:600") + icon("close", 15)) + ln("100%") + ln("100%") + ln("60%"),
      "height:112px",
    ),
    true,
  ),
  "form-sheet": veil(
    d(
      "sheet",
      d("t", "New note", "font-weight:600") +
        d("f", "<span class='mu'>Title</span>", "height:28px") +
        btn("Save", "sm fill"),
      "height:122px",
    ),
    true,
  ),
  menu: d(
    "menu",
    d("mi", `${icon("edit", 15)}Rename`) +
      d("mi", `${icon("copy", 15)}Copy`) +
      d("mi bad", `${icon("trash", 15)}Delete`),
    "width:150px",
  ),
  picker: veil(
    dlg(d("t", "State", "font-weight:600") + d("r", d("t grow", "Booked") + icon("check", 14)) + d("t", "Planned")),
  ),
  "filter-sheet": veil(
    d(
      "sheet",
      d("handle") +
        d("t", "Filters", "font-weight:600") +
        d("r", d("t grow", "State") + icon("chevron-right", 14)) +
        d("r", d("t grow", "Trip") + icon("chevron-right", 14)),
    ),
    true,
  ),
  popover: d(
    "col",
    d("menu", d("t", "Last watered", "font-weight:600") + d("m", "Monday at 9:12"), "padding:12px 14px") +
      icon("info", 18),
    "align-items:center;gap:8px",
  ),
  tooltip: d("col", d("tip", "Add a note") + icon("add", 20), "align-items:center;gap:8px"),
  toast: d("toast", `${d("grow", "Note deleted")}<b>Undo</b>`),
  banner: d("note", `${icon("warning", 16)}You are offline`),
  "empty-state": d(
    "col",
    icon("note", 24) + d("t", "No notes yet", "font-weight:600") + d("m", "Write the first one."),
    "align-items:center;gap:5px",
  ),
  "error-state": d("col", d("t", "Could not load the notes") + btn("Try again", "sm"), "align-items:center;gap:10px"),
  spinner: d("spin", "", "width:26px;height:26px") + d("t", "Loading…"),
  skeleton: d("r", d("ln", "", "width:36px;height:36px;border-radius:50%") + d("col", ln(130) + ln(90), "gap:9px")),
  progress: d(
    "col",
    d("r", d("t grow", "Copying") + d("m", "60%")) + d("track", "<i style='width:60%'></i>"),
    "width:190px;gap:8px",
  ),
  steps: d("steps", `${d("done", icon("check", 13))}<hr>${d("now", "2")}<hr>${d("", "3")}`),
  badge: d("bg", "12") + d("bg ok", "Done") + d("bg bad", "Failed"),
  tag: d("tag", "Garden", "background:var(--okc);color:var(--ok)") + d("tag", "Home", "background:var(--infc)"),
  "status-dot":
    d("r tight", d("dot", "", "background:var(--ok)") + d("t", "Saved")) +
    d("r tight", d("dot", "", "background:var(--err)") + d("t", "Failed")),
  avatar: d("av", "NL") + d("av", "KB") + d("av", icon("person", 18)),
  "stat-tile": d(
    "card",
    d("m", "This week") +
      d("t", "128", "font-size:26px;line-height:1.3;font-weight:650") +
      d("m", "+12", "color:var(--ok)"),
    "width:130px;padding:12px 16px",
  ),
  "key-value-list": d(
    "col",
    [
      ["Sown", "3 March"],
      ["Water", "Every third day"],
      ["Bed", "South"],
    ]
      .map(([a, b]) => d("r", d("m grow", a) + d("t", b)))
      .join(""),
    "width:190px;gap:9px",
  ),
  table: d(
    "tb",
    ["Bed", "Seeds", "Out", "North", "Kale", "4", "South", "Dill", "9"].map((x, i) => d(i < 3 ? "m" : "t", x)).join(""),
  ),
  charts: d("bars", [38, 62, 48, 80, 66, 92].map((h) => `<i style="height:${h}px"></i>`).join("")),
  meter: d(
    "col",
    d("r", d("t grow", "Storage") + d("m", "8 of 10 GB")) +
      d("track", "<i style='width:80%;background:var(--warn)'></i>"),
    "width:190px;gap:8px",
  ),
  timeline: d(
    "tl",
    [
      ["Sown", "3 March"],
      ["Planted out", "2 May"],
    ]
      .map(([a, b]) => d("", d("t", a) + d("m", b)))
      .join(""),
  ),
  text:
    d("t", "Aa", "font-size:44px;font-weight:600;line-height:1") +
    d("col", d("t", "Garden plan") + d("m", "Changed today")),
  markdown: d(
    "col",
    d("t", "# Tomatoes", "font-family:JB;font-weight:600") +
      d("t", "Sow them **indoors**", "font-family:JB;font-size:12px") +
      d("t", "- Seeds", "font-family:JB;font-size:12px"),
    "gap:7px",
  ),
  "code-block": d(
    "cbx",
    `<span style="color:var(--kw)">val</span> beds = <span style="color:var(--num)">4</span><br>water(beds)`,
  ),
  icon: ["calendar", "globe", "heart", "flag", "bell", "mic"].map((n) => icon(n, 22)).join(""),
  carousel: d(
    "col",
    d("caro", d("") + d("now") + d("")) +
      d(
        "r tight",
        d("dot", "", "background:var(--line2)") +
          d("dot", "", "background:var(--fg)") +
          d("dot", "", "background:var(--line2)"),
        "justify-content:center;gap:6px",
      ),
    "gap:12px",
  ),
  theme: d("thm", d("", "Aa", two("light")) + d("", "Aa", two("dark"))),
  "page-layout": ph(
    d("bar", ln(60)) +
      d("r", d("chip", "All", "border-radius:99px") + d("t", "Mine"), "padding:10px 12px 0;gap:10px") +
      d("col grow", lines, "padding:12px;gap:9px"),
  ),
  "app-scaffold": d(
    "ph full",
    d("bar", ln(60)) +
      d("col grow", lines, "padding:12px;gap:9px") +
      d(
        "bar",
        ln(18) + ln(18) + ln(18),
        "justify-content:space-around;border-top:1px solid var(--line);border-bottom:0",
      ),
  ),
  card: d(
    "card",
    d("t", "Garden plan", "font-weight:600") + d("m", "Four beds and a lemon tree"),
    "width:200px;padding:14px 16px",
  ),
  divider: d("col", `${d("t", "Seeds")}<hr>${d("t", "Tools")}`, "width:180px;gap:11px"),
  accordion: d(
    "col",
    `${d("r", d("t grow", "Watering", "font-weight:600") + icon("chevron-up", 15)) + d("m", "Every third day")}<hr>${d("r", d("t grow", "Seeds", "font-weight:600") + icon("chevron-down", 15))}`,
    "width:190px;gap:9px",
  ),
};
export const drawing = (id: string) => {
  if (!THUMBS[id]) throw new Error(`No drawing for ${id} in site/thumbs.ts`);
  return THUMBS[id];
};
export const thumb = (id: string) => `<div class="th" aria-hidden="true"><div class="in">${drawing(id)}</div></div>`;
