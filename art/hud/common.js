// Shared by the three HUD studies: Vão night tokens (art/brand/DESIGN.md), the
// illustrative street map and small canvas helpers. Every study draws on a
// 1920 x 1080 canvas so the calls port to Godot's CanvasItem._draw().
const INK = "#e4e8ef", MUTED = "#9da5b1", BG = "#111419", SURFACE = "#1a1e25";
const PRIMARY = "#6298ee", ON_PRIMARY = "#0c121a", SOFT = "#b1cfff";
const DANGER = "#f49287", HOT = "#ff3852";
const CUT_RPM = 6400, WARN_RPM = 5700; // game/data/cars/hatch.toml redline
const STREET = "AV. PAULISTA", CASH = "R$ 1.280";
const HUDS = {};

const vao = (px) => `${px}px "Du Corre Vao"`;
const archivo = (px, weight = 600) => `${weight} ${px}px Archivo`;
const clamp = (v, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
const lerp = (a, b, t) => a + (b - a) * t;
const alpha = (hex, a) => hex + Math.round(clamp(a) * 255).toString(16).padStart(2, "0");

function text(c, value, x, y, font, color, align = "left", spacing = 0) {
  c.font = font;
  c.textAlign = align;
  c.letterSpacing = spacing + "px";
  c.fillStyle = color;
  c.fillText(value, x, y);
  c.letterSpacing = "0px";
}

// Dark halo that keeps light text readable over crosswalks and daylight.
function lit(c, value, x, y, font, color, align = "left", spacing = 0, halo = 0.75) {
  c.save();
  c.shadowColor = `rgba(8,10,14,${halo})`;
  c.shadowBlur = 16;
  text(c, value, x, y, font, color, align, spacing);
  c.shadowBlur = 5;
  text(c, value, x, y, font, color, align, spacing);
  c.restore();
}

function poly(c, points) {
  c.beginPath();
  points.forEach(([x, y], i) => (i ? c.lineTo(x, y) : c.moveTo(x, y)));
  c.closePath();
}

// Balance, top right. Facades behind it go from night to lit signs, so it gets
// its own soft shade that dies out before any edge shows.
function cash(c, slant = 0) {
  c.save();
  c.translate(1722, 86);
  c.scale(1, 0.42);
  const g = c.createRadialGradient(0, 0, 40, 0, 0, 300);
  g.addColorStop(0, "rgba(8,10,14,.82)");
  g.addColorStop(0.4, "rgba(8,10,14,.62)");
  g.addColorStop(1, "rgba(8,10,14,0)");
  c.fillStyle = g;
  c.fillRect(-300, -300, 600, 600);
  c.restore();
  c.save();
  c.transform(1, 0, slant, 1, 1820, 104);
  lit(c, CASH, 0, 0, vao(48), INK, "right", 1);
  c.restore();
}

// The avenue and its cross-street match art/lab; the blocks around them are
// illustrative until osm-import provides the real network.
const ROADS = [
  { w: 18, p: [[0, 400], [0, -900]] },
  { w: 12, p: [[-420, -30], [420, -30]] },
  { w: 10, p: [[-420, 96], [420, 82]] },
  { w: 10, p: [[-420, -150], [420, -166]] },
  { w: 12, p: [[-420, -292], [420, -276]] },
  { w: 10, p: [[-420, -420], [420, -430]] },
  { w: 10, p: [[-118, 400], [-112, -900]] },
  { w: 10, p: [[124, 400], [116, -900]] },
  { w: 9, p: [[-240, 400], [-232, -900]] },
  { w: 9, p: [[238, 400], [246, -900]] },
  { w: 9, p: [[-112, -150], [0, -292], [116, -424]] },
];
const ROUTE = [[1, -276], [117, -278], [117, -424], [300, -428]];
const routeFrom = (s) => [[s.x, s.z], [1, Math.min(s.z, -276)], ...ROUTE];

// World metres to car-up map metres.
function toCar(s, [wx, wz]) {
  const dx = wx - s.x, dz = wz - s.z, co = Math.cos(s.yaw), si = Math.sin(s.yaw);
  return [dx * co - dz * si, dx * si + dz * co];
}

function flatMap(c, s, scale, style) {
  const line = (pts, width, color) => {
    c.beginPath();
    pts.forEach((p, i) => {
      const [x, y] = toCar(s, p);
      i ? c.lineTo(x * scale, y * scale) : c.moveTo(x * scale, y * scale);
    });
    c.lineWidth = width;
    c.strokeStyle = color;
    c.stroke();
  };
  c.lineJoin = "round";
  c.lineCap = "butt";
  for (const r of ROADS.slice(1)) line(r.p, r.w * scale, style.road);
  line(ROADS[0].p, ROADS[0].w * scale, style.main);
  line(routeFrom(s), 8, PRIMARY);
}

function carArrow(c, x, y, size) {
  poly(c, [[x, y - size], [x + size * 0.72, y + size * 0.8], [x, y + size * 0.42], [x - size * 0.72, y + size * 0.8]]);
  c.lineWidth = 5;
  c.strokeStyle = BG;
  c.stroke();
  c.fillStyle = INK;
  c.fill();
}
