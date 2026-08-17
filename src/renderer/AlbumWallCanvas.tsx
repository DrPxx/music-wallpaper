import { useEffect, useRef } from "react";
import type { CoverItem } from "./engine/types";
import { AlbumWallRenderer, type RendererOptions } from "./engine/renderer";

interface Props {
  items: CoverItem[];
  options: RendererOptions;
  className?: string;
}

export function AlbumWallCanvas({ items, options, className }: Props) {
  const ref = useRef<HTMLCanvasElement | null>(null);
  const engine = useRef<AlbumWallRenderer | null>(null);

  useEffect(() => {
    if (!ref.current) {
      return;
    }
    const instance = new AlbumWallRenderer(ref.current, options);
    instance.setItems(items);
    instance.startLoop();
    engine.current = instance;
    return () => instance.destroy();
    // canvas instance is created once per mount
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    engine.current?.setItems(items);
  }, [items]);

  useEffect(() => {
    engine.current?.setOptions(options);
  }, [options]);

  return <canvas ref={ref} className={className} aria-label="专辑墙" />;
}
