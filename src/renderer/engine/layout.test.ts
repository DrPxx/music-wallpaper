import { describe, expect, it } from "vitest";
import { wrapOffset, rowOffset } from "./animation";
import { buildLayout, computeRowCount, visibleItems } from "./layout";
import { clampSettings, defaultSettings } from "../../ipc/dto";

describe("layout", () => {
  it("keeps 3 to 5 rows", () => {
    expect(computeRowCount(400, 220, 24)).toBe(3);
    expect(computeRowCount(1600, 120, 8)).toBe(5);
  });

  it("staggers even and odd rows", () => {
    const layout = buildLayout({
      width: 1920,
      height: 1080,
      coverSize: 220,
      gap: 24,
      itemCount: 20,
    });
    expect(layout.rows.length).toBeGreaterThanOrEqual(3);
    expect(layout.rows[1].initialOffset).toBe(layout.stride / 2);
    expect(layout.loopWidth).toBe(20 * layout.stride);
  });

  it("virtualizes to viewport plus one screen on each side", () => {
    const layout = buildLayout({
      width: 800,
      height: 600,
      coverSize: 200,
      gap: 20,
      itemCount: 500,
    });
    const items = visibleItems(layout, layout.rows.map((r) => r.initialOffset), 800, 500);
    expect(items.length).toBeLessThan(500);
    expect(items.length).toBeGreaterThan(layout.rows.length);
  });
});

describe("animation", () => {
  it("wraps loop without jump at boundary", () => {
    expect(wrapOffset(0, 100)).toBe(0);
    expect(wrapOffset(100, 100)).toBe(0);
    expect(wrapOffset(-1, 100)).toBe(99);
  });

  it("is time based so 2s at 20px/s moves 40px", () => {
    expect(rowOffset(2000, 20, 0, 1000)).toBe(40);
  });
});

describe("settings", () => {
  it("clamps mvp ranges", () => {
    const clamped = clampSettings({
      ...defaultSettings(),
      speedPxPerSecond: 400,
      coverSizePx: 10,
      gapPx: 0,
      targetFps: 60,
    });
    expect(clamped.speedPxPerSecond).toBe(80);
    expect(clamped.coverSizePx).toBe(120);
    expect(clamped.gapPx).toBe(8);
    expect(clamped.targetFps).toBe(60);
  });
});
