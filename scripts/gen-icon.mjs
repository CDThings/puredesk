// PureDesk app icon generator (zero dependency).
// Deep-slate rounded square + warm rice-white crescent moon + coral memory dot.
// Palette: #2C4048 / #24363E / #344850 / #FCF4E8 / #608478 / #F26B50
import { deflateSync } from "node:zlib";
import { writeFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const S = 1024;
const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const outPaths = [
  join(root, "assets", "icon.png"),
  join(root, "src-tauri", "icons", "icon.png"),
];

// ---------- PNG encoding ----------
const crcTable = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();
function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) c = crcTable[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([len, body, crc]);
}
function encodePng(width, height, rgba) {
  const sig = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  const raw = Buffer.alloc((width * 4 + 1) * height);
  for (let y = 0; y < height; y++) {
    raw[y * (width * 4 + 1)] = 0;
    rgba.copy(raw, y * (width * 4 + 1) + 1, y * width * 4, (y + 1) * width * 4);
  }
  const idat = deflateSync(raw, { level: 9 });
  return Buffer.concat([sig, chunk("IHDR", ihdr), chunk("IDAT", idat), chunk("IEND", Buffer.alloc(0))]);
}

// ---------- drawing ----------
const SLATE_MAIN = [44, 64, 72];      // #2C4048
const SLATE_DARK = [36, 54, 62];      // #24363E
const SLATE_LIGHT = [52, 72, 80];     // #344850
const RICE = [252, 244, 232];         // #FCF4E8
const SAGE = [96, 132, 120];          // #608478
const CORAL = [242, 107, 80];         // #F26B50

const clamp01 = (v) => Math.min(1, Math.max(0, v));
const cover = (sd) => clamp01(0.5 - sd);
const u8 = (v) => Math.min(255, Math.max(0, Math.round(v)));
const lerp = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
function blend(dst, i, c, a) {
  const na = 1 - a;
  dst[i] = u8(c[0] * a + dst[i] * na);
  dst[i + 1] = u8(c[1] * a + dst[i + 1] * na);
  dst[i + 2] = u8(c[2] * a + dst[i + 2] * na);
  dst[i + 3] = Math.max(dst[i + 3], a * 255);
}
function sdfRoundRect(px, py, cx, cy, hx, hy, r) {
  const qx = Math.abs(px - cx) - (hx - r);
  const qy = Math.abs(py - cy) - (hy - r);
  const ax = Math.max(qx, 0), ay = Math.max(qy, 0);
  return Math.hypot(ax, ay) + Math.min(Math.max(qx, qy), 0) - r;
}

const data = Buffer.alloc(S * S * 4);

// Deep-slate gradient rounded square.
for (let y = 0; y < S; y++) {
  for (let x = 0; x < S; x++) {
    const i = (y * S + x) * 4;
    const sdBg = sdfRoundRect(x + 0.5, y + 0.5, S / 2, S / 2, S / 2 - 6, S / 2 - 6, 224);
    const aBg = cover(sdBg);
    if (aBg <= 0) continue;
    const t = (x + y) / (2 * S);
    let c = t < 0.5
      ? lerp(SLATE_LIGHT, SLATE_MAIN, t / 0.5)
      : lerp(SLATE_MAIN, SLATE_DARK, (t - 0.5) / 0.5);
    const hl = clamp01(1 - Math.hypot(x - S * 0.28, y - S * 0.22) / (S * 0.75)) * 0.08;
    c = lerp(c, RICE, hl);
    blend(data, i, c, aBg);
  }
}

function drawCircle(cx, cy, r, color, alpha) {
  const x0 = Math.max(0, Math.floor(cx - r - 2));
  const x1 = Math.min(S - 1, Math.ceil(cx + r + 2));
  const y0 = Math.max(0, Math.floor(cy - r - 2));
  const y1 = Math.min(S - 1, Math.ceil(cy + r + 2));
  for (let y = y0; y <= y1; y++) {
    for (let x = x0; x <= x1; x++) {
      const sd = Math.hypot(x + 0.5 - cx, y + 0.5 - cy) - r;
      const a = cover(sd) * alpha;
      if (a > 0) blend(data, (y * S + x) * 4, color, a);
    }
  }
}

function drawCrescent(cx, cy, R, cutDx, cutDy, cutR, color) {
  const x0 = Math.max(0, Math.floor(cx - R - 2));
  const x1 = Math.min(S - 1, Math.ceil(cx + R + 2));
  const y0 = Math.max(0, Math.floor(cy - R - 2));
  const y1 = Math.min(S - 1, Math.ceil(cy + R + 2));
  for (let y = y0; y <= y1; y++) {
    for (let x = x0; x <= x1; x++) {
      const px = x + 0.5, py = y + 0.5;
      const d1 = Math.hypot(px - cx, py - cy) - R;
      const d2 = Math.hypot(px - (cx + cutDx), py - (cy + cutDy)) - cutR;
      const a = cover(d1) * (1 - cover(d2));
      if (a > 0) blend(data, (y * S + x) * 4, color, a);
    }
  }
}

// Warm rice-white crescent, coral memory dot with a sage halo.
drawCrescent(S * 0.46, S * 0.52, S * 0.30, S * 0.126, -S * 0.09, S * 0.264, RICE);
drawCircle(S * 0.70, S * 0.30, S * 0.095, SAGE, 0.28);
drawCircle(S * 0.70, S * 0.30, S * 0.055, CORAL, 1);

for (const outPath of outPaths) {
  mkdirSync(dirname(outPath), { recursive: true });
  writeFileSync(outPath, encodePng(S, S, data));
  console.log("icon written:", outPath);
}
