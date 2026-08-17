import type { Layout, LayoutInput, RowLayout, VisibleItem } from "./types";

export function computeRowCount(viewportHeight: number, coverSize: number, gap: number): number {
  const raw = Math.floor((viewportHeight + gap) / (coverSize + gap));
  return Math.min(5, Math.max(3, raw || 3));
}

export function buildLayout(input: LayoutInput): Layout {
  const coverSize = input.coverSize;
  const gap = input.gap;
  const stride = coverSize + gap;
  const rowsCount = computeRowCount(input.height, coverSize, gap);
  const contentHeight = rowsCount * coverSize + (rowsCount - 1) * gap;
  const startY = Math.max(0, (input.height - contentHeight) / 2);
  const loopWidth = Math.max(stride, input.itemCount * stride);
  const rows: RowLayout[] = Array.from({ length: rowsCount }, (_, index) => ({
    index,
    y: startY + index * stride,
    initialOffset: index % 2 === 0 ? 0 : stride / 2,
  }));
  return { rows, loopWidth, coverSize, gap, stride };
}

export function visibleItems(
  layout: Layout,
  offsets: number[],
  viewportWidth: number,
  itemCount: number,
): VisibleItem[] {
  if (itemCount === 0) {
    return [];
  }
  const preload = viewportWidth;
  const items: VisibleItem[] = [];
  for (const row of layout.rows) {
    const offset = offsets[row.index] ?? 0;
    const first = Math.floor((-preload + offset) / layout.stride) - 1;
    const last = Math.ceil((viewportWidth + preload + offset) / layout.stride) + 1;
    for (let n = first; n <= last; n += 1) {
      const x = n * layout.stride - offset;
      const itemIndex = ((n % itemCount) + itemCount) % itemCount;
      items.push({
        row: row.index,
        itemIndex,
        x,
        y: row.y,
        size: layout.coverSize,
      });
    }
  }
  return items;
}
