export class ImagePool {
  private readonly maxSize: number;
  private readonly map = new Map<string, ImageBitmap | HTMLImageElement>();
  private readonly inflight = new Map<string, Promise<ImageBitmap | HTMLImageElement | null>>();
  hits = 0;
  misses = 0;

  constructor(maxSize = 64) {
    this.maxSize = maxSize;
  }

  get(key: string): ImageBitmap | HTMLImageElement | undefined {
    const value = this.map.get(key);
    if (value) {
      this.hits += 1;
      this.map.delete(key);
      this.map.set(key, value);
    } else {
      this.misses += 1;
    }
    return value;
  }

  get size(): number {
    return this.map.size;
  }

  async load(key: string, src: string | null): Promise<ImageBitmap | HTMLImageElement | null> {
    if (!src) {
      return null;
    }
    const cached = this.get(key);
    if (cached) {
      return cached;
    }
    const pending = this.inflight.get(key);
    if (pending) {
      return pending;
    }
    const task = decodeImage(src)
      .then((image) => {
        if (image) {
          this.set(key, image);
        }
        this.inflight.delete(key);
        return image;
      })
      .catch(() => {
        this.inflight.delete(key);
        return null;
      });
    this.inflight.set(key, task);
    return task;
  }

  put(key: string, value: ImageBitmap | HTMLImageElement) {
    this.set(key, value);
  }

  private set(key: string, value: ImageBitmap | HTMLImageElement) {
    if (this.map.has(key)) {
      this.map.delete(key);
    }
    this.map.set(key, value);
    while (this.map.size > this.maxSize) {
      const oldest = this.map.keys().next().value as string | undefined;
      if (!oldest) {
        break;
      }
      const evicted = this.map.get(oldest);
      this.map.delete(oldest);
      if (evicted && typeof ImageBitmap !== "undefined" && evicted instanceof ImageBitmap) {
        evicted.close();
      }
    }
  }

  clear() {
    for (const value of this.map.values()) {
      if (typeof ImageBitmap !== "undefined" && value instanceof ImageBitmap) {
        value.close();
      }
    }
    this.map.clear();
    this.inflight.clear();
  }
}

async function decodeImage(src: string): Promise<ImageBitmap | HTMLImageElement | null> {
  if (typeof createImageBitmap === "function" && typeof fetch === "function") {
    try {
      const response = await fetch(src);
      const blob = await response.blob();
      return await createImageBitmap(blob);
    } catch {
      // fall through to HTMLImageElement
    }
  }
  return decodeWithElement(src);
}

function decodeWithElement(src: string): Promise<HTMLImageElement | null> {
  return new Promise((resolve) => {
    const image = new Image();
    image.decoding = "async";
    image.onload = () => {
      if (image.decode) {
        image.decode().then(() => resolve(image)).catch(() => resolve(image));
      } else {
        resolve(image);
      }
    };
    image.onerror = () => resolve(null);
    image.src = src;
  });
}
