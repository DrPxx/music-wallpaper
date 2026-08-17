import { rowOffsets } from "./animation";
import { ImagePool } from "./image-pool";
import { buildLayout, visibleItems } from "./layout";
import { FrameMetrics } from "./metrics";
import type { CoverItem, Layout, RenderMetrics } from "./types";

export interface RendererOptions {
  speedPxPerSecond: number;
  coverSizePx: number;
  gapPx: number;
  targetFps: number;
  paused: boolean;
  showMetrics: boolean;
}

export class AlbumWallRenderer {
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;
  private items: CoverItem[] = [];
  private options: RendererOptions;
  private pool = new ImagePool(64);
  private metrics = new FrameMetrics();
  private layout: Layout | null = null;
  private raf = 0;
  private start = 0;
  private lastFrame = 0;
  private running = false;
  private dpr = 1;
  private resizeTimer = 0;
  private bg = "#ead9b8";

  constructor(canvas: HTMLCanvasElement, options: RendererOptions) {
    this.canvas = canvas;
    const ctx = canvas.getContext("2d", { alpha: false });
    if (!ctx) {
      throw new Error("canvas 2d unavailable");
    }
    this.ctx = ctx;
    this.options = options;
    this.handleResize = this.handleResize.bind(this);
    window.addEventListener("resize", this.handleResize);
    this.resize();
  }

  setItems(items: CoverItem[]) {
    this.items = items;
    this.rebuild();
    for (const item of items.slice(0, 24)) {
      void this.pool.load(item.key, item.src);
    }
  }

  setOptions(options: Partial<RendererOptions>) {
    const pausedChanged = options.paused !== undefined && options.paused !== this.options.paused;
    this.options = { ...this.options, ...options };
    this.rebuild();
    if (pausedChanged) {
      if (this.options.paused) {
        this.stopLoop();
        this.draw(performance.now());
      } else {
        this.startLoop();
      }
    }
  }

  startLoop() {
    if (this.running || this.options.paused) {
      return;
    }
    this.running = true;
    this.start = performance.now();
    this.lastFrame = 0;
    const tick = (now: number) => {
      if (!this.running) {
        return;
      }
      const minDelta = 1000 / this.options.targetFps;
      if (this.lastFrame === 0 || now - this.lastFrame >= minDelta - 0.5) {
        this.metrics.tick(now);
        this.draw(now);
        this.lastFrame = now;
      }
      this.raf = requestAnimationFrame(tick);
    };
    this.raf = requestAnimationFrame(tick);
  }

  stopLoop() {
    this.running = false;
    if (this.raf) {
      cancelAnimationFrame(this.raf);
      this.raf = 0;
    }
  }

  destroy() {
    this.stopLoop();
    window.removeEventListener("resize", this.handleResize);
    this.pool.clear();
  }

  snapshot(): RenderMetrics {
    return {
      fps: this.metrics.fps,
      frameMsP95: this.metrics.frameMsP95,
      activeBitmaps: this.pool.size,
      cacheHits: this.pool.hits,
      cacheMisses: this.pool.misses,
      visibleCount: this.layout
        ? visibleItems(
            this.layout,
            this.layout.rows.map((r) => r.initialOffset),
            this.canvas.clientWidth,
            this.items.length,
          ).length
        : 0,
    };
  }

  private handleResize() {
    window.clearTimeout(this.resizeTimer);
    this.resizeTimer = window.setTimeout(() => this.resize(), 80);
  }

  private resize() {
    this.dpr = window.devicePixelRatio || 1;
    const width = Math.max(1, this.canvas.clientWidth);
    const height = Math.max(1, this.canvas.clientHeight);
    this.canvas.width = Math.floor(width * this.dpr);
    this.canvas.height = Math.floor(height * this.dpr);
    this.ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    this.rebuild();
  }

  private rebuild() {
    this.layout = buildLayout({
      width: this.canvas.clientWidth,
      height: this.canvas.clientHeight,
      coverSize: this.options.coverSizePx,
      gap: this.options.gapPx,
      itemCount: Math.max(1, this.items.length),
    });
  }

  private draw(now: number) {
    const width = this.canvas.clientWidth;
    const height = this.canvas.clientHeight;
    this.ctx.fillStyle = this.bg;
    this.ctx.fillRect(0, 0, width, height);
    if (!this.layout || this.items.length === 0) {
      this.drawCounter(now, width, height);
      return;
    }
    const elapsed = now - this.start;
    const offsets = rowOffsets(
      elapsed,
      this.options.speedPxPerSecond,
      this.layout.rows.map((row) => row.initialOffset),
      this.layout.loopWidth,
    );
    const vis = visibleItems(this.layout, offsets, width, this.items.length);
    for (const cell of vis) {
      const item = this.items[cell.itemIndex];
      if (!item) {
        continue;
      }
      const image = this.pool.get(item.key);
      if (!image) {
        void this.pool.load(item.key, item.src);
        this.drawPlaceholder(cell.x, cell.y, cell.size, item.placeholder);
        continue;
      }
      this.roundRect(cell.x, cell.y, cell.size, cell.size, 3);
      this.ctx.save();
      this.ctx.clip();
      this.ctx.globalAlpha = 0.96;
      this.ctx.drawImage(image, cell.x, cell.y, cell.size, cell.size);
      this.ctx.restore();
    }
    if (this.options.showMetrics) {
      this.drawMetrics(width);
    }
  }

  private drawPlaceholder(x: number, y: number, size: number, glyph: string) {
    this.ctx.fillStyle = "#c45c26";
    this.roundRect(x, y, size, size, 3);
    this.ctx.fill();
    this.ctx.fillStyle = "#f6ead3";
    this.ctx.font = `${Math.floor(size * 0.38)}px "Noto Serif SC", serif`;
    this.ctx.textAlign = "center";
    this.ctx.textBaseline = "middle";
    this.ctx.fillText(glyph.slice(0, 1), x + size / 2, y + size / 2 + 2);
  }

  private drawCounter(now: number, width: number, height: number) {
    const frame = Math.floor(now / 33);
    this.ctx.fillStyle = "#c45c26";
    this.ctx.fillRect(0, 0, width, 8);
    this.ctx.fillStyle = "#2a2118";
    this.ctx.font = "28px Fraunces, serif";
    this.ctx.fillText(`辑墙 · 帧 ${frame}`, 48, height / 2);
  }

  private drawMetrics(width: number) {
    const snap = this.snapshot();
    this.ctx.fillStyle = "rgba(42,33,24,0.72)";
    this.ctx.fillRect(width - 220, 12, 208, 88);
    this.ctx.fillStyle = "#f6ead3";
    this.ctx.font = "12px Outfit, sans-serif";
    this.ctx.textAlign = "left";
    this.ctx.fillText(`FPS ${snap.fps.toFixed(1)}`, width - 204, 36);
    this.ctx.fillText(`P95 ${snap.frameMsP95.toFixed(1)}ms`, width - 204, 54);
    this.ctx.fillText(`bitmaps ${snap.activeBitmaps}`, width - 204, 72);
    this.ctx.fillText(
      `hit ${snap.cacheHits} / miss ${snap.cacheMisses}`,
      width - 204,
      90,
    );
  }

  private roundRect(x: number, y: number, w: number, h: number, r: number) {
    const ctx = this.ctx;
    ctx.beginPath();
    ctx.moveTo(x + r, y);
    ctx.arcTo(x + w, y, x + w, y + h, r);
    ctx.arcTo(x + w, y + h, x, y + h, r);
    ctx.arcTo(x, y + h, x, y, r);
    ctx.arcTo(x, y, x + w, y, r);
    ctx.closePath();
  }
}
