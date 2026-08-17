export class FrameMetrics {
  private frames: number[] = [];
  private lastTs = 0;
  fps = 0;
  frameMsP95 = 0;

  tick(now: number) {
    if (this.lastTs > 0) {
      this.frames.push(now - this.lastTs);
      if (this.frames.length > 90) {
        this.frames.shift();
      }
      const avg = this.frames.reduce((a, b) => a + b, 0) / this.frames.length;
      this.fps = avg > 0 ? 1000 / avg : 0;
      const sorted = [...this.frames].sort((a, b) => a - b);
      const idx = Math.min(sorted.length - 1, Math.floor(sorted.length * 0.95));
      this.frameMsP95 = sorted[idx] ?? 0;
    }
    this.lastTs = now;
  }

  reset() {
    this.frames = [];
    this.lastTs = 0;
    this.fps = 0;
    this.frameMsP95 = 0;
  }
}
