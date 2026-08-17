import { ControlApp } from "./ControlApp";
import { WallpaperApp } from "./WallpaperApp";

export default function App() {
  const wallpaper = new URLSearchParams(window.location.search).get("window") === "wallpaper";
  return wallpaper ? <WallpaperApp /> : <ControlApp />;
}
