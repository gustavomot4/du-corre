// B · Copo. The add-on tach with a shift light that people bolt to a tuned
// hatch, drawn as an object: metal rim, printed face, lit needle, glass.
HUDS.b = {
  name: "Copo",
  draw(c, s) {
    const TAU = Math.PI * 2;
    const pod = (x, y, r, rim) => {
      c.save();
      c.shadowColor = "rgba(0,0,0,.75)";
      c.shadowBlur = 46;
      c.shadowOffsetY = 14;
      c.beginPath();
      c.arc(x, y, r, 0, TAU);
      c.fillStyle = "#08090c";
      c.fill();
      c.restore();
      const m = c.createConicGradient(-Math.PI / 2, x, y);
      [[0, "#aab4c4"], [0.09, "#4b525e"], [0.2, "#1d2128"], [0.32, "#5277ad"], [0.4, "#20262f"], [0.55, "#0f1216"], [0.66, "#5e2a30"], [0.74, "#1c1a1f"], [0.88, "#59616e"], [1, "#aab4c4"]]
        .forEach(([t, k]) => m.addColorStop(t, k));
      c.beginPath();
      c.arc(x, y, r, 0, TAU);
      c.arc(x, y, r - rim, 0, TAU, true);
      c.fillStyle = m;
      c.fill();
      c.beginPath();
      c.arc(x, y, r - rim, 0, TAU);
      c.lineWidth = 3;
      c.strokeStyle = "#020304";
      c.stroke();
      const f = c.createRadialGradient(x, y - r * 0.1, r * 0.1, x, y, r - rim);
      f.addColorStop(0, "#172130");
      f.addColorStop(0.7, "#0d1219");
      f.addColorStop(1, "#050709");
      c.fillStyle = f;
      c.fill();
    };
    const glass = (x, y, r) => {
      c.save();
      c.beginPath();
      c.arc(x, y, r, 0, TAU);
      c.clip();
      const g = c.createLinearGradient(x - r, y - r, x + r * 0.2, y + r * 0.3);
      g.addColorStop(0, "rgba(214,228,255,.20)");
      g.addColorStop(0.55, "rgba(214,228,255,.03)");
      g.addColorStop(1, "rgba(214,228,255,0)");
      c.beginPath();
      c.arc(x, y, r, 0, TAU);
      c.arc(x + r * 0.34, y + r * 0.52, r * 1.12, 0, TAU, true);
      c.fillStyle = g;
      c.fill("evenodd");
      c.restore();
    };

    // Gear pod sits behind the tach.
    const gx = 1364, gy = 926, gr = 88;
    pod(gx, gy, gr, 11);
    const flash = clamp(1 - s.sinceShift / 0.25);
    c.save();
    c.shadowColor = PRIMARY;
    c.shadowBlur = 14 + 26 * flash;
    text(c, s.gear, gx, gy + 41, vao(118), flash > 0.4 ? "#ffffff" : SOFT, "center");
    c.restore();
    if (!s.auto) text(c, "MANUAL", gx, gy + 64, vao(18), INK, "center", 1);
    glass(gx, gy, gr - 11);

    const x = 1622, y = 822, R = 204, F = R - 18;
    pod(x, y, R, 18);
    const A0 = Math.PI * 0.75, SWEEP = Math.PI * 1.5, MAX = 7000;
    const at = (rpm) => A0 + (SWEEP * rpm) / MAX;
    const ring = (r, a) => [x + Math.cos(a) * r, y + Math.sin(a) * r];
    c.beginPath();
    c.arc(x, y, F - 11, at(CUT_RPM - 400), at(MAX));
    c.lineWidth = 13;
    c.strokeStyle = "#d3263c";
    c.stroke();
    for (let v = 0; v <= MAX; v += 250) {
      const big = v % 1000 === 0, half = v % 500 === 0, a = at(v);
      c.beginPath();
      c.moveTo(...ring(F - 5, a));
      c.lineTo(...ring(F - (big ? 27 : half ? 19 : 13), a));
      c.lineWidth = big ? 5 : 2;
      c.strokeStyle = big ? INK : MUTED;
      c.stroke();
      if (big) {
        const [tx, ty] = ring(F - 50, a);
        text(c, String(v / 1000), tx, ty + 14, vao(40), v >= 6000 ? DANGER : INK, "center");
      }
    }
    text(c, "RPM X1000", x, y - 50, vao(18), MUTED, "center", 1);

    // Speed in the open wedge of the dial.
    c.save();
    c.shadowColor = alpha(SOFT, 0.55);
    c.shadowBlur = 16;
    text(c, String(Math.round(s.kmh)), x, y + 126, vao(104), "#f2f5fa", "center");
    c.restore();
    text(c, "KM/H", x, y + 156, vao(22), MUTED, "center", 1);

    // Needle with its own light on the face.
    const a = at(clamp(s.rpm, 0, MAX));
    c.save();
    c.translate(x, y);
    c.rotate(a);
    c.shadowColor = "rgba(0,0,0,.6)";
    c.shadowBlur = 8;
    c.shadowOffsetY = 6;
    poly(c, [[-34, -6], [F - 22, -2], [F - 22, 2], [-34, 6]]);
    c.fillStyle = "#ff4a34";
    c.fill();
    c.shadowOffsetY = 0;
    c.shadowColor = "#ff3a24";
    c.shadowBlur = 20;
    c.fill();
    poly(c, [[0, -1.6], [F - 24, -0.8], [F - 24, 0.8], [0, 1.6]]);
    c.fillStyle = "#ffd9cf";
    c.fill();
    c.restore();
    const h = c.createRadialGradient(x - 8, y - 10, 2, x, y, 27);
    h.addColorStop(0, "#626b79");
    h.addColorStop(0.5, "#252a32");
    h.addColorStop(1, "#0a0c10");
    c.beginPath();
    c.arc(x, y, 26, 0, TAU);
    c.fillStyle = h;
    c.fill();
    glass(x, y, F);

    // Shift light on the rim.
    const [lx, ly] = ring(R + 10, -Math.PI * 0.75), on = s.rpm >= WARN_RPM;
    c.save();
    c.beginPath();
    c.arc(lx, ly, 31, 0, TAU);
    c.fillStyle = "#14171c";
    c.shadowColor = "rgba(0,0,0,.7)";
    c.shadowBlur = 18;
    c.fill();
    c.lineWidth = 4;
    c.strokeStyle = "#565f6d";
    c.stroke();
    const b = c.createRadialGradient(lx - 6, ly - 8, 1, lx, ly, 23);
    b.addColorStop(0, on ? "#fff3ee" : "#8a3b42");
    b.addColorStop(on ? 0.45 : 0.3, on ? "#ff4b4f" : "#4a171c");
    b.addColorStop(1, on ? "#ff1136" : "#260a0d");
    c.beginPath();
    c.arc(lx, ly, 22, 0, TAU);
    c.fillStyle = b;
    if (on) {
      c.shadowColor = "#ff1136";
      c.shadowBlur = 70;
      c.fill();
      c.fill();
    }
    c.shadowBlur = 0;
    c.fill();
    c.restore();

    // Map in a matching pod.
    const mx = 252, my = 868, mr = 156;
    pod(mx, my, mr, 13);
    c.save();
    c.beginPath();
    c.arc(mx, my, mr - 14, 0, TAU);
    c.clip();
    c.translate(mx, my + 40);
    flatMap(c, s, 1.0, { road: "#333c49", main: "#566274" });
    carArrow(c, 0, 0, 17);
    c.restore();
    c.save();
    c.beginPath();
    c.arc(mx, my, mr - 14, 0, TAU);
    c.clip();
    c.fillStyle = "rgba(6,8,11,.9)";
    c.fillRect(mx - mr, my + 82, 2 * mr, mr);
    c.restore();
    text(c, STREET, mx, my + 113, vao(26), INK, "center", 1);
    glass(mx, my, mr - 13);
    cash(c);
  },
};
