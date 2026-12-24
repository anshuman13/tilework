/** A part of a picture in dp, for a picture that shows more than one thing. */
export type Cut = { x?: number; y: number; width?: number; height: number };

/** Pages whose large picture is not the first one of the text, or only a part of it. */
export const COVERS: Record<string, { name: string; cut?: Cut }> = {
  "button": { name: "button-with-an-icon", cut: { x: 8, y: 6, width: 142, height: 64 } },
  "text-field": { name: "text-field-empty-filled-off", cut: { y: 94, height: 94 } },
  "number-field": { name: "number-field-states", cut: { y: 10, height: 94 } },
  "one-time-code": { name: "one-time-code-states", cut: { y: 10, height: 80 } },
  "search-field": { name: "search-field-empty-and-filled", cut: { y: 76, height: 60 } },
  "checkbox": { name: "checkbox-states", cut: { y: 2, height: 116 } },
  "radio-group": { name: "radio-group-with-a-label" },
  "switch": { name: "switch-states", cut: { y: 8, height: 122 } },
  "segmented-control": { name: "segmented-control-two-three-and-four", cut: { y: 68, height: 56 } },
  "progress": { name: "progress-tones", cut: { y: 4, height: 24 } },
  "select": { name: "select-states", cut: { y: 10, height: 94 } },
  "combobox": { name: "combobox-one-pick", cut: { y: 10, height: 80 } },
  "date-field": { name: "date-field-states", cut: { y: 10, height: 80 } },
  "time-field": { name: "time-field-states", cut: { y: 10, height: 80 } },
  "nav-rail": { name: "nav-rail-three-pages", cut: { x: 0, y: 0, width: 80, height: 240 } },
  "load-more": { name: "load-more-the-end-of-a-list", cut: { y: 6, height: 64 } },
  "toast": { name: "toast-with-and-without-an-action", cut: { y: 76, height: 64 } },
  "banner": { name: "banner-with-a-title-an-action-and-a-way-to-close", cut: { y: 8, height: 130 } },
  "card": { name: "card-card-plain-chosen-off", cut: { y: 6, height: 186 } },
};

/** Pictures with a table under them: the part of the picture that belongs to each row. */
export const PARTS: Record<string, Cut[]> = {
  "button-variants": [[10, 84], [91, 108], [195, 108], [303, 62]].map(([x, width]) => ({ x, y: 10, width, height: 56 })),
};
