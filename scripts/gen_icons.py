from pathlib import Path
import struct
import zlib

ROOT = Path(__file__).resolve().parents[1] / "src-tauri" / "icons"
ROOT.mkdir(parents=True, exist_ok=True)


def pixel(x: int, y: int, size: int) -> bytes:
    cx = cy = size / 2
    dx, dy = x - cx + 0.5, y - cy + 0.5
    r2 = dx * dx + dy * dy
    outer = (size * 0.42) ** 2
    inner = (size * 0.12) ** 2
    paper = (243, 234, 214)
    ink = (42, 33, 24)
    terra = (196, 92, 38)
    if r2 <= inner:
        c = terra
    elif r2 <= outer:
        c = ink
    else:
        c = paper
    return bytes((c[0], c[1], c[2], 255))


def write_png(path: Path, size: int) -> bytes:
    raw = b"".join(b"\x00" + b"".join(pixel(x, y, size) for x in range(size)) for y in range(size))
    def chunk(tag: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
    path.write_bytes(png)
    return png


def write_ico(path: Path, png: bytes) -> None:
    # PNG-in-ICO
    header = struct.pack("<HHH", 0, 1, 1)
    entry = struct.pack("<BBBBHHII", 0, 0, 0, 0, 1, 32, len(png), 22)
    path.write_bytes(header + entry + png)


png32 = write_png(ROOT / "32x32.png", 32)
png128 = write_png(ROOT / "128x128.png", 128)
write_png(ROOT / "128x128@2x.png", 256)
png256 = write_png(ROOT / "icon.png", 256)
write_ico(ROOT / "icon.ico", png256)
(ROOT / "icon.icns").write_bytes(png256)
print("icons written", ROOT)
