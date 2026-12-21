// A · Lâmina. The slanted selection band of the Vão menu becomes the tach: a
// blade that thickens towards the redline, with the gear riding the band.
HUDS.a = {
  name: "Lâmina",
  draw(c, s) {
    const SLANT = -0.2, R = 1812, B = 996, L = 780;
    const hot = s.rpm >= WARN_RPM;

    // Corner shade, no visible edge.
    for (const [x, y, r] of [[1560, 1040, 640], [230, 1000, 480]]) {
      const g = c.createRadialGradient(x, y, 0, x, y, r);
      g.addColorStop(0, "rgba(9,11,15,.72)");
      g.addColorStop(1, "rgba(9,11,15,0)");
      c.fillStyle = g;
      c.fillRect(x - r, y - r, 2 * r, 2 * r);
    }

    c.save();
    c.transform(1, 0, SLANT, 1, R, B);
    const top = (t) => -(7 + 63 * Math.pow(t, 2.1));
    const blade = (t0, t1) => {
      c.beginPath();
      c.moveTo(-L + L * t0, 0);
      for (let i = 0; i <= 24; i++) {
        const t = lerp(t0, t1, i / 24);
        c.lineTo(-L + L * t, top(t));
      }
      c.lineTo(-L + L * t1, 0);
      c.closePath();
    };
    const MAX = 7000, fill = s.rpm / MAX, gap = 0.0035;
    for (let k = 0; k < 7; k++) {
      const t0 = k / 7 + (k ? gap : 0), t1 = (k + 1) / 7 - gap;
      blade(t0, t1);
      c.fillStyle = k === 6 ? "rgba(74,24,28,.86)" : "rgba(26,30,37,.86)";
      c.fill();
      if (fill > t0) {
        blade(t0, Math.min(t1, fill));
        c.fillStyle = hot ? HOT : PRIMARY;
        c.fill();
      }
    }
    // Bright cutting edge at the current engine speed.
    blade(Math.max(0, fill - 0.008), fill);
    c.fillStyle = "#ffffff";
    c.fill();
    for (let k = 1; k <= 6; k++)
      lit(c, String(k), -L + (L * k) / 7, 27, vao(22), k === 6 ? DANGER : MUTED, "center");

    // Gear on the menu band.
    const flash = clamp(1 - s.sinceShift / 0.22);
    const G = -596, base = -48;
    poly(c, [[G, base], [G, base - 158], [G + 118, base - 158], [G + 118, base]]);
    c.fillStyle = hot ? HOT : flash > 0 ? "#ffffff" : PRIMARY;
    c.fill();
    text(c, s.gear, G + 59, base - 22, vao(162), ON_PRIMARY, "center");
    if (!s.auto) lit(c, "MANUAL", G, base - 172, vao(26), INK, "left", 1);

    const n = String(Math.round(s.kmh));
    lit(c, n, -92, -84, vao(224), INK, "right");
    lit(c, "KM/H", -80, -84, vao(30), INK, "left", 1, 0.95);
    c.restore();

    // Map: same slant, same ground line as the blade.
    const W = 330, H = 236, X = 146;
    c.save();
    c.transform(1, 0, SLANT, 1, X, B);
    poly(c, [[0, 0], [0, -H], [W, -H], [W, 0]]);
    c.fillStyle = "rgba(27,33,42,.9)";
    c.fill();
    c.clip();
    c.translate(W / 2, -H * 0.36);
    c.transform(1, 0, -SLANT, 1, 0, 0);
    flatMap(c, s, 1.05, { road: "#4a5565", main: "#6d7a8c" });
    carArrow(c, 0, 0, 17);
    c.restore();
    c.save();
    c.transform(1, 0, SLANT, 1, X, B);
    lit(c, STREET, 0, 29, vao(26), INK, "left", 1);
    c.restore();
    cash(c, SLANT);
  },
};
