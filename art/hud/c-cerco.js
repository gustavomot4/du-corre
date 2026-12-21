// C · Cerco. No panel: light enters from both corners and closes on the speed
// as the engine climbs. When the two sides touch the number, it is the cut.
HUDS.c = {
  name: "Cerco",
  draw(c, s) {
    const hot = s.rpm >= WARN_RPM, Y = 1000, H = 15, MID = 960;
    const shade = c.createLinearGradient(0, 760, 0, 1080);
    shade.addColorStop(0, "rgba(8,10,14,0)");
    shade.addColorStop(0.62, "rgba(8,10,14,.66)");
    shade.addColorStop(1, "rgba(8,10,14,.88)");
    c.fillStyle = shade;
    c.fillRect(0, 760, 1920, 320);

    const OUT = 864, IN = 232, SPAN = OUT - IN, t = clamp(s.rpm / CUT_RPM);
    const tone = hot ? HOT : PRIMARY, core = hot ? "#ffd3d6" : "#dbe8ff";
    for (const side of [-1, 1]) {
      c.save();
      c.translate(MID, Y);
      c.scale(side, 1);
      const bar = (d0, d1) => poly(c, [[d0, 0], [d0 + 6, -H], [d1 + 6, -H], [d1, 0]]);
      bar(IN, OUT);
      c.fillStyle = "rgba(228,232,239,.17)";
      c.fill();
      const zone = IN + SPAN * (1 - WARN_RPM / CUT_RPM);
      bar(IN, zone);
      c.fillStyle = "rgba(255,56,82,.42)";
      c.fill();

      const tip = OUT - SPAN * t;
      // Wet-road streak: brightest under the tip, gone before the corner.
      const reach = Math.min(300, OUT - tip);
      if (reach > 24) {
        for (let k = 0; k < 18; k++) {
          const g = c.createLinearGradient(tip - 70, 0, tip + reach, 0);
          g.addColorStop(0, alpha(tone, 0));
          g.addColorStop(90 / (reach + 70), alpha(tone, 0.4 * Math.pow(1 - k / 18, 2)));
          g.addColorStop(1, alpha(tone, 0));
          c.fillStyle = g;
          c.fillRect(tip - 70, 4 + k * 3.4, reach + 70, 3.4);
        }
      }
      c.save();
      c.translate(tip + 8, -H / 2);
      c.scale(1, 0.42);
      const spot = c.createRadialGradient(0, 0, 0, 0, 0, 92);
      spot.addColorStop(0, alpha(tone, 0.62));
      spot.addColorStop(1, alpha(tone, 0));
      c.fillStyle = spot;
      c.fillRect(-92, -92, 184, 184);
      c.restore();

      const body = c.createLinearGradient(OUT, 0, tip, 0);
      body.addColorStop(0, alpha(tone, 0.35));
      body.addColorStop(0.75, tone);
      body.addColorStop(1, core);
      bar(tip, OUT);
      c.fillStyle = body;
      c.fill();
      bar(tip, tip + 7);
      c.fillStyle = "#ffffff";
      c.fill();
      for (let k = 1; k <= 6; k++) {
        const d = OUT - (SPAN * k * 1000) / CUT_RPM;
        poly(c, [[d - 2, 1], [d + 4, -H - 1], [d + 7, -H - 1], [d + 1, 1]]);
        c.fillStyle = "rgba(8,10,14,.85)";
        c.fill();
      }
      c.restore();
    }

    // Speed centred under the car; gear beside it, told apart by size and hue.
    const flash = clamp(1 - s.sinceShift / 0.22), GEAR = MID - 190;
    lit(c, String(Math.round(s.kmh)), MID, Y + 14, vao(184), INK, "center", 0, 0.9);
    lit(c, "KM/H", MID, Y + 48, vao(24), MUTED, "center", 1);
    lit(c, s.gear, GEAR, Y + 14, vao(104), hot ? HOT : flash > 0 ? "#ffffff" : PRIMARY, "center", 0, 0.9);
    if (!s.auto) lit(c, "MANUAL", GEAR, Y + 48, vao(24), INK, "center", 1);
    this.map(c, s);
    lit(c, STREET, 96, 1046, vao(26), INK, "left", 1);
    cash(c);
  },

  // Streets laid on the ground: no box, they fade into the night. Painted
  // opaque off screen first, so overlapping roads do not add up.
  map(c, s) {
    const W = 460, HT = 260, CX = 230, CY = 206, D = 130, K = 250, HORIZON = 215;
    this.layer ??= Object.assign(document.createElement("canvas"), { width: W, height: HT });
    const m = this.layer.getContext("2d");
    m.globalCompositeOperation = "source-over";
    m.clearRect(0, 0, W, HT);
    const project = ([mx, my]) => {
      const depth = D - my, k = K / depth;
      return [CX + mx * k, CY - HORIZON * (1 - D / depth)];
    };
    const road = (pts, metres, color) => {
      m.fillStyle = color;
      for (let i = 1; i < pts.length; i++) {
        const a = toCar(s, pts[i - 1]), b = toCar(s, pts[i]);
        const len = Math.hypot(b[0] - a[0], b[1] - a[1]);
        if (len < 0.5) continue;
        const nx = (-(b[1] - a[1]) / len) * metres * 0.5, ny = ((b[0] - a[0]) / len) * metres * 0.5;
        // Clip to what lies in front of the map camera.
        const near = D - 45, inside = (p) => p[1] <= near;
        if (!inside(a) && !inside(b)) continue;
        const cut = (p, q) => (inside(p) ? p : [lerp(p[0], q[0], (p[1] - near) / (p[1] - q[1])), near]);
        const p = cut(a, b), q = cut(b, a);
        poly(m, [[p[0] + nx, p[1] + ny], [q[0] + nx, q[1] + ny], [q[0] - nx, q[1] - ny], [p[0] - nx, p[1] - ny]].map(project));
        m.fill();
      }
    };
    for (const r of ROADS.slice(1)) road(r.p, r.w, "#7f8b9d");
    road(ROADS[0].p, 17, "#b4bfce");
    road(routeFrom(s), 9, PRIMARY);
    m.globalCompositeOperation = "destination-in";
    m.save();
    m.translate(CX, 150);
    m.scale(1, 0.56);
    const mask = m.createRadialGradient(0, 0, 60, 0, 0, 228);
    mask.addColorStop(0, "#000");
    mask.addColorStop(0.55, "rgba(0,0,0,.85)");
    mask.addColorStop(1, "rgba(0,0,0,0)");
    m.fillStyle = mask;
    m.fillRect(-CX, -400, W, 800);
    m.restore();

    const X = 66, TOP = 706;
    c.save();
    c.translate(X + CX, TOP + 150);
    c.scale(1, 0.62);
    const halo = c.createRadialGradient(0, 0, 40, 0, 0, 290);
    halo.addColorStop(0, "rgba(8,10,14,.8)");
    halo.addColorStop(1, "rgba(8,10,14,0)");
    c.fillStyle = halo;
    c.fillRect(-290, -290, 580, 580);
    c.restore();
    c.drawImage(this.layer, X, TOP);
    carArrow(c, X + CX, TOP + CY, 19);
  },
};
