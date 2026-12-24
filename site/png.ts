import { existsSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inflateSync } from "node:zlib";

/** The size of a picture and the box in which something is drawn, in the units of the layout, and the colour around it. */
export type Drawn = { width: number; height: number; x: number; y: number; w: number; h: number; around: string };
const CACHE = join(import.meta.dir, ".pictures.json");
const known: Record<string, { at: number; drawn: Drawn }> = existsSync(CACHE)
  ? JSON.parse(readFileSync(CACHE, "utf8"))
  : {};
let changed = false;
export const keepMeasures = () => {
  if (changed) writeFileSync(CACHE, JSON.stringify(known));
  changed = false;
};

export const measure = (file: string): Drawn => {
  const at = statSync(file).mtimeMs;
  if (known[file]?.at !== at) {
    known[file] = { at, drawn: decode(file) };
    changed = true;
  }
  return known[file].drawn;
};

const decode = (file: string): Drawn => {
  const bytes = readFileSync(file),
    width = bytes.readUInt32BE(16),
    height = bytes.readUInt32BE(20);
  const step = ({ 2: 3, 6: 4 } as Record<number, number>)[bytes[25]];
  if (bytes[24] !== 8 || !step || bytes[28]) throw new Error(`${file} is not a plain RGB picture`);
  const parts: Buffer[] = [];
  for (let i = 8; i < bytes.length; ) {
    const length = bytes.readUInt32BE(i);
    if (bytes.toString("latin1", i + 4, i + 8) === "IDAT") parts.push(bytes.subarray(i + 8, i + 8 + length));
    i += length + 12;
  }
  const raw = inflateSync(Buffer.concat(parts)),
    row = width * step,
    first = new Uint8Array(3);
  let above = new Uint8Array(row),
    left = width,
    right = -1,
    top = height,
    bottom = -1;
  for (let y = 0; y < height; y++) {
    const start = y * (row + 1),
      filter = raw[start],
      line = new Uint8Array(row);
    for (let x = 0; x < row; x++) {
      const a = x < step ? 0 : line[x - step],
        b = above[x],
        c = x < step ? 0 : above[x - step];
      line[x] =
        raw[start + 1 + x] +
        (filter === 0 ? 0 : filter === 1 ? a : filter === 2 ? b : filter === 3 ? (a + b) >> 1 : paeth(a, b, c));
    }
    if (!y) first.set(line.subarray(0, 3));
    const differs = (x: number) =>
      Math.abs(line[x * step] - first[0]) > 4 ||
      Math.abs(line[x * step + 1] - first[1]) > 4 ||
      Math.abs(line[x * step + 2] - first[2]) > 4;
    let from = 0,
      to = width - 1;
    while (from < width && !differs(from)) from++;
    if (from < width) {
      while (!differs(to)) to--;
      left = Math.min(left, from);
      right = Math.max(right, to);
      top = Math.min(top, y);
      bottom = y;
    }
    above = line;
  }
  if (right < 0) [left, right, top, bottom] = [0, width - 1, 0, height - 1];
  return {
    width: width / 2,
    height: height / 2,
    x: left / 2,
    y: top / 2,
    w: (right - left + 1) / 2,
    h: (bottom - top + 1) / 2,
    around: `rgb(${first.join()})`,
  };
};

const paeth = (a: number, b: number, c: number) => {
  const p = a + b - c,
    x = Math.abs(p - a),
    y = Math.abs(p - b),
    z = Math.abs(p - c);
  return x <= y && x <= z ? a : y <= z ? b : c;
};
