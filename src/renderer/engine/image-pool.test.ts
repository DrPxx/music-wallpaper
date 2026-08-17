import { describe, expect, it } from "vitest";
import { ImagePool } from "./image-pool";

describe("image pool", () => {
  it("evicts oldest keys when over capacity", async () => {
    const pool = new ImagePool(2);
    const a = makeImage();
    const b = makeImage();
    const c = makeImage();
    pool.put("a", a);
    pool.put("b", b);
    pool.put("c", c);
    expect(pool.size).toBe(2);
    expect(pool.get("a")).toBeUndefined();
    expect(pool.get("c")).toBe(c);
  });
});

function makeImage(): HTMLImageElement {
  return { width: 1, height: 1 } as HTMLImageElement;
}
