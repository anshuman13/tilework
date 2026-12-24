/** A part of a picture in dp, for a picture that shows more than one thing. */
export type Cut = { x?: number; y: number; width?: number; height: number };

/** Pictures with a table: the part of the picture that belongs to each row. */
export const PARTS: Record<string, Cut[]> = {
  "button-variants": [
    [10, 84],
    [91, 108],
    [195, 108],
    [303, 62],
  ].map(([x, width]) => ({ x, y: 10, width, height: 56 })),
};
