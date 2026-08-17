export interface CoverItem {
  id: string;
  key: string;
  title: string;
  src: string | null;
  placeholder: string;
}

export interface LayoutInput {
  width: number;
  height: number;
  coverSize: number;
  gap: number;
  itemCount: number;
}

export interface RowLayout {
  index: number;
  y: number;
  initialOffset: number;
}

export interface Layout {
  rows: RowLayout[];
  loopWidth: number;
  coverSize: number;
  gap: number;
  stride: number;
}

export interface VisibleItem {
  row: number;
  itemIndex: number;
  x: number;
  y: number;
  size: number;
}

export interface RenderMetrics {
  fps: number;
  frameMsP95: number;
  activeBitmaps: number;
  cacheHits: number;
  cacheMisses: number;
  visibleCount: number;
}
