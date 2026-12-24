import { readFileSync, statSync } from "node:fs";
import { inflateSync } from "node:zlib";

type Picture = { width: number; height: number; left: number; right: number };
const known = new Map<string, { at: number; picture: Picture }>();

/** The size of a picture in dp, and where its content starts and ends as a part of the width. */
export const measure = (file: string): Picture => {
  const at = statSync(file).mtimeMs,
    hit = known.get(file);
  if (hit?.at === at) return hit.picture;
  const picture = decode(file);
  known.set(file, { at, picture });
  return picture;
};

const decode = (file: string): Picture => {
  const bytes = readFileSync(file);
  const width = bytes.readUInt32BE(16),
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
    row = width * step;
  let above = new Uint8Array(row),
    left = width,
    right = 0;
  const first = new Uint8Array(3);
  for (let y = 0; y < height; y++) {
    const start = y * (row + 1),
      filter = raw[start],
      line = new Uint8Array(row);
    for (let x = 0; x < row; x++) {
      const a = x < step ? 0 : line[x - step],
        b = above[x],
        c = x < step ? 0 : above[x - step];
      line[x] = raw[start + 1 + x] + [0, a, b, (a + b) >> 1, filter === 4 ? paeth(a, b, c) : 0][filter];
    }
    if (!y) first.set(line.subarray(0, 3));
    const differs = (x: number) => [0, 1, 2].some((i) => Math.abs(line[x * step + i] - first[i]) > 6);
    for (let x = 0; x < left; x++) if (differs(x)) left = x;
    for (let x = width - 1; x >= right; x--) if (differs(x)) right = x + 1;
    above = line;
  }
  return { width: width / 2, height: height / 2, left: right ? left / width : 0, right: right ? right / width : 1 };
};

const paeth = (a: number, b: number, c: number) => {
  const p = a + b - c,
    x = Math.abs(p - a),
    y = Math.abs(p - b),
    z = Math.abs(p - c);
  return x <= y && x <= z ? a : y <= z ? b : c;
};
