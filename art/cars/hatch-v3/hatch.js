/* Gerador procedural de um hatch compacto de 5 portas (proporções de um hatch
   brasileiro de 2010: 3,82 m x 1,65 m x 1,44 m, entre-eixos 2,49 m).
   Sem marcas nem logotipos. Unidades: metros. Eixos: x para a frente, y para cima,
   z para a direita do carro. Funciona no navegador (window.CarModel) e no Node. */
(function (root) {
  'use strict';

  /* ---------- utilidades ---------- */
  function pchip(pts) {
    pts = pts.slice().sort((a, b) => a[0] - b[0]);
    const xs = pts.map(p => p[0]), ys = pts.map(p => p[1]), n = xs.length, d = [], m = [];
    for (let i = 0; i < n - 1; i++) d.push((ys[i + 1] - ys[i]) / (xs[i + 1] - xs[i]));
    m[0] = d[0]; m[n - 1] = d[n - 2];
    for (let i = 1; i < n - 1; i++) m[i] = d[i - 1] * d[i] <= 0 ? 0 : (d[i - 1] + d[i]) / 2;
    for (let i = 0; i < n - 1; i++) {
      if (d[i] === 0) { m[i] = 0; m[i + 1] = 0; continue; }
      const a = m[i] / d[i], b = m[i + 1] / d[i], s = a * a + b * b;
      if (s > 9) { const t = 3 / Math.sqrt(s); m[i] = t * a * d[i]; m[i + 1] = t * b * d[i]; }
    }
    return x => {
      if (x <= xs[0]) return ys[0];
      if (x >= xs[n - 1]) return ys[n - 1];
      let i = 0; while (x > xs[i + 1]) i++;
      const h = xs[i + 1] - xs[i], t = (x - xs[i]) / h, t2 = t * t, t3 = t2 * t;
      return (2 * t3 - 3 * t2 + 1) * ys[i] + (t3 - 2 * t2 + t) * h * m[i] + (-2 * t3 + 3 * t2) * ys[i + 1] + (t3 - t2) * h * m[i + 1];
    };
  }
  const lerp = (a, b, t) => a + (b - a) * t;
  const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
  const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
  const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const norm = a => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };

  /* malha simples: {pos:[[x,y,z]...], idx:[i,j,k,...]} */
  function mesh() { return { pos: [], idx: [] }; }
  function append(dst, src) {
    const o = dst.pos.length;
    for (const p of src.pos) dst.pos.push(p);
    for (const i of src.idx) dst.idx.push(i + o);
    if (src.flat) dst.flat = true;
    return dst;
  }
  function signedVolume(m) {
    let v = 0;
    for (let i = 0; i < m.idx.length; i += 3) {
      const a = m.pos[m.idx[i]], b = m.pos[m.idx[i + 1]], c = m.pos[m.idx[i + 2]];
      v += dot(a, cross(b, c));
    }
    return v;
  }
  function flip(m) { for (let i = 0; i < m.idx.length; i += 3) { const t = m.idx[i + 1]; m.idx[i + 1] = m.idx[i + 2]; m.idx[i + 2] = t; } return m; }
  function orientClosed(m) { if (signedVolume(m) < 0) flip(m); return m; }
  /* faz as faces de uma malha aberta apontarem para o lado de "out" */
  function orientOpen(m, out) {
    let s = 0;
    for (let i = 0; i < m.idx.length; i += 3) {
      const a = m.pos[m.idx[i]], b = m.pos[m.idx[i + 1]], c = m.pos[m.idx[i + 2]];
      s += dot(cross(sub(b, a), sub(c, a)), out);
    }
    if (s < 0) flip(m);
    return m;
  }
  function transform(m, f) { m.pos = m.pos.map(f); return m; }
  function mirrorZ(m) { const r = { pos: m.pos.map(p => [p[0], p[1], -p[2]]), idx: m.idx.slice(), flat: m.flat }; return flip(r); }

  /* grade fechada em anel: rows[i][j], j em volta (fechado), i ao longo */
  function loft(rows, capStart, capEnd) {
    const m = mesh(), K = rows[0].length, R = rows.length;
    for (const r of rows) for (const p of r) m.pos.push(p);
    for (let i = 0; i < R - 1; i++) for (let j = 0; j < K; j++) {
      const a = i * K + j, b = i * K + (j + 1) % K, c = (i + 1) * K + j, d = (i + 1) * K + (j + 1) % K;
      m.idx.push(a, c, b, b, c, d);
    }
    const cap = (ri) => {
      const r = rows[ri], cen = [0, 0, 0];
      for (const p of r) { cen[0] += p[0] / K; cen[1] += p[1] / K; cen[2] += p[2] / K; }
      const ci = m.pos.length; m.pos.push(cen);
      for (let j = 0; j < K; j++) m.idx.push(ci, ri * K + j, ri * K + (j + 1) % K);
    };
    if (capStart) cap(0);
    if (capEnd) cap(R - 1);
    return m;
  }
  /* revolução em torno do eixo z local; perfil [[raio, w]], fechado ou não */
  function lathe(profile, segs, closed) {
    const rows = [];
    for (const [r, w] of profile) {
      const row = [];
      for (let j = 0; j < segs; j++) { const a = j / segs * Math.PI * 2; row.push([r * Math.cos(a), r * Math.sin(a), w]); }
      rows.push(row);
    }
    if (closed) rows.push(rows[0].map(p => p.slice()));
    return loft(rows, false, false);
  }
  function ellipsoid(c, r, su, sv) {
    su = su || 24; sv = sv || 14;
    const rows = [];
    for (let i = 1; i < sv; i++) {
      const v = i / sv * Math.PI, row = [];
      for (let j = 0; j < su; j++) { const u = j / su * Math.PI * 2; row.push([c[0] + r[0] * Math.cos(v), c[1] + r[1] * Math.sin(v) * Math.cos(u), c[2] + r[2] * Math.sin(v) * Math.sin(u)]); }
      rows.push(row);
    }
    return orientClosed(loft(rows, true, true));
  }
  function cylinder(a, b, r, segs) {
    segs = segs || 16;
    const ax = norm(sub(b, a)), t = Math.abs(ax[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
    const u = norm(cross(ax, t)), v = cross(ax, u), rows = [];
    for (const p of [a, b]) {
      const row = [];
      for (let j = 0; j < segs; j++) { const q = j / segs * Math.PI * 2, c = Math.cos(q) * r, s = Math.sin(q) * r; row.push([p[0] + u[0] * c + v[0] * s, p[1] + u[1] * c + v[1] * s, p[2] + u[2] * c + v[2] * s]); }
      rows.push(row);
    }
    return orientClosed(loft(rows, true, true));
  }
  /* caixa com faces planas; frame opcional: f(lx,ly,lz) -> ponto */
  function box(sx, sy, sz, f) {
    const m = mesh(); m.flat = true;
    const h = [sx / 2, sy / 2, sz / 2];
    const faces = [[0, 1], [0, -1], [1, 1], [1, -1], [2, 1], [2, -1]];
    for (const [ax, s] of faces) {
      const a1 = (ax + 1) % 3, a2 = (ax + 2) % 3, q = [];
      for (const [u, v] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) { const p = [0, 0, 0]; p[ax] = s * h[ax]; p[a1] = u * h[a1]; p[a2] = v * h[a2]; q.push(f ? f(p[0], p[1], p[2]) : p); }
      const o = m.pos.length; m.pos.push(...q);
      if (s > 0) m.idx.push(o, o + 1, o + 2, o, o + 2, o + 3); else m.idx.push(o, o + 2, o + 1, o, o + 3, o + 2);
    }
    return orientClosed(m);
  }

  /* ---------- carroceria (parte de baixo, até a linha de cintura) ---------- */
  const NT = 6, NB = 8;
  const BODY = [ // x, base, topo (capô / cintura), meia-largura
    [1.935,.245,.446,.095],
    [1.930,.210,.490,.31],
    [1.912,.18,.543,.504],
    [1.881,.171,.632,.648],
    [1.835,.168,.689,.713],
    [1.765,.17,.731,.766],
    [1.66,.176,.789,.805],
    [1.53,.18,.838,.82],
    [1.28,.18,.875,.825],
    [.91,.174,.916,.826],
    [0.60, 0.172, 0.955, 0.826],
    [0.20, 0.172, 0.97, 0.826],
    [-0.40, 0.172, 0.985, 0.826],
    [-1.00, 0.175, 1.0, 0.824],
    [-1.40, 0.185, 1.01, 0.818],
    [-1.62, 0.20, 1.015, 0.805],
    [-1.76, 0.225, 1.01, 0.785],
    [-1.85, 0.26, 0.995, 0.755],
    [-1.90, 0.31, 0.97, 0.70],
    [-1.925, 0.37, 0.93, 0.58],
    [-1.937, 0.43, 0.87, 0.38]
  ];
  const XF = 1.935, XR = -1.937;
  const bYb = pchip(BODY.map(s => [s[0], s[1]])), bYt = pchip(BODY.map(s => [s[0], s[2]])), bHw = pchip(BODY.map(s => [s[0], s[3]]));
  const tumble = v => v > 0 ? 1 - 0.054 * v * v : 1 - 0.05 * v * v;

  function makeCar(opt) {
    opt = Object.assign({ drop: 0, wheel: 'calota', rimR: 0.178, tinted: false, spoiler: false, fog: false, mirrorsBody: false, exhaust: 1 }, opt || {});

    // tabela rápida das seções
    const TN = 2400, TAB = [];
    for (let i = 0; i <= TN; i++) { const x = XR + (XF - XR) * i / TN; TAB.push([bYb(x), bYt(x), bHw(x)]); }
    const sec = x => {
      const f = clamp((x - XR) / (XF - XR), 0, 1) * TN, i = Math.min(TN - 1, Math.floor(f)), t = f - i, a = TAB[i], b = TAB[i + 1];
      return [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];
    };

    // rodas
    const road = opt.road;
    const WR = 0.29, WHEELS = [[1.15, 0.732], [-1.34, 0.732]], ARCH = 0.342, ZIN = road ? 0.46 : 0.50;
    const inWell = (x, y) => WHEELS.some(([wx]) => Math.hypot(x - wx, y - WR) < ARCH);

    function inside(x, y, z) {
      if (x < XR || x > XF) return false;
      const [yb, yt, hw] = sec(x), yc = (yb + yt) / 2, ry = (yt - yb) / 2, v = (y - yc) / ry;
      if (Math.abs(v) > 1) return false;
      const n = v > 0 ? NT : NB, zs = hw * tumble(v) * Math.pow(1 - Math.pow(Math.abs(v), n), 1 / n);
      if (Math.abs(z) > zs) return false;
      if (Math.abs(z) > ZIN && inWell(x, y)) return false;
      return true;
    }
    // altura da superfície superior da carroceria em (x, z)
    function topY(x, z) {
      const [yb, yt, hw] = sec(x), yc = (yb + yt) / 2, ry = (yt - yb) / 2;
      let lo = 0, hi = 1;
      for (let k = 0; k < 40; k++) { const v = (lo + hi) / 2, zs = hw * tumble(v) * Math.pow(1 - Math.pow(v, NT), 1 / NT); if (zs > Math.abs(z)) lo = v; else hi = v; }
      return yc + ry * lo;
    }
    function sectionLoop(x, K) {
      const [yb, yt, hw] = sec(x), yc = (yb + yt) / 2, ry = (yt - yb) / 2, M = 900, dense = [];
      for (let i = 0; i < M; i++) {
        const a = -Math.PI / 2 + i / M * Math.PI * 2, c = Math.cos(a), s = Math.sin(a), n = s > 0 ? NT : NB;
        const u = Math.sign(c) * Math.pow(Math.abs(c), 2 / n), v = Math.sign(s) * Math.pow(Math.abs(s), 2 / n);
        dense.push([hw * tumble(v) * u, yc + ry * v]);
      }
      const L = [0];
      for (let i = 1; i <= M; i++) { const p = dense[i - 1], q = dense[i % M]; L.push(L[i - 1] + Math.hypot(q[0] - p[0], q[1] - p[1])); }
      const out = []; let k = 0;
      for (let j = 0; j < K; j++) {
        const t = j / K * L[M];
        while (L[k + 1] < t) k++;
        const f = (t - L[k]) / (L[k + 1] - L[k] || 1), p = dense[k], q = dense[(k + 1) % M];
        out.push([x, lerp(p[1], q[1], f), lerp(p[0], q[0], f)]);
      }
      return out;
    }

    const parts = {}, wheels = {};
    const add = (mat, m, target = parts) => {
      // As caixas já têm vértices independentes por face. Não achatar o restante do material.
      if (road) m.flat = false;
      if (road && target === parts) mat = road.group(mat, m.pos);
      append(target[mat] ||= mesh(), m);
    };

    /* corpo com caixas de roda */
    {
      const NX = road ? 152 : 420, K = road ? 88 : 192, rows = [];
      for (let i = 0; i <= NX; i++) {
        const t = i / NX, x = XR + (XF - XR) * (0.12 * (0.5 - 0.5 * Math.cos(Math.PI * t)) + 0.88 * t);
        rows.push(sectionLoop(x, K));
      }
      // A tampa e o para-choque precisam de v�rtices internos para que o vinco
      // horizontal n�o deforme o painel inteiro ao mover a borda da se��o.
      const closeEnd=ring=>{
        const [x]=ring[0], cy=(bYt(x)+bYb(x))/2;
        const rings = road ? 10 : 32;
        return Array.from({length:rings},(_,k)=>ring.map(([,y,z])=>{
          const f=1-(k+1)/(rings+1);
          return [x,cy+(y-cy)*f,z*f];
        }));
      };
      const m = orientClosed(loft([...closeEnd(rows[0]).reverse(),...rows,...closeEnd(rows[NX])], true, true));
      const well = new Array(m.pos.length).fill(false);
      const BAND = 0.045;
      m.pos.forEach((p, i) => {
        if (Math.abs(p[2]) < ZIN - 0.02) return;
        for (const [wx] of WHEELS) {
          const dx = p[0] - wx, dy = p[1] - WR, r = Math.hypot(dx, dy);
          if (r < ARCH + BAND && r > ARCH - BAND && p[1] > 0.1) { // encaixa a borda no círculo do para-lama
            const k = ARCH / r; p[0] = wx + dx * k; p[1] = WR + dy * k;
            if (r < ARCH) { well[i] = true; p[2] = Math.sign(p[2]) * ZIN; }
          } else if (r <= ARCH - BAND) { well[i] = true; p[2] = Math.sign(p[2]) * Math.min(Math.abs(p[2]), ZIN); }
        }
      });
      const paint = mesh(), dark = mesh(), map1 = new Map(), map2 = new Map();
      const take = (dst, mp, i) => { if (!mp.has(i)) { mp.set(i, dst.pos.length); dst.pos.push(m.pos[i].slice()); } return mp.get(i); };
      for (let i = 0; i < m.idx.length; i += 3) {
        const a = m.idx[i], b = m.idx[i + 1], c = m.idx[i + 2];
        const w = well[a] && well[b] && well[c] ? 2 : (well[a] || well[b] || well[c]) ? 1 : 0;
        if (w === 0) paint.idx.push(take(paint, map1, a), take(paint, map1, b), take(paint, map1, c));
        else dark.idx.push(take(dark, map2, a), take(dark, map2, b), take(dark, map2, c));
      }
      add('pintura', paint); add('caixaRoda', dark);
    }

    /* ---------- cabine (vidros, colunas e teto) ---------- */
    const GH = [ // x, teto, meia-largura na cintura, meia-largura no teto
      [0.64, null, 0.74, 0.70],
      [0.47, 1.075, 0.765, 0.665],
      [0.28, 1.195, 0.775, 0.645],
      [0.08, 1.31, 0.778, 0.632],
      [-0.12, 1.395, 0.778, 0.625],
      [-0.34, 1.44, 0.776, 0.62],
      [-0.80, 1.452, 0.772, 0.618],
      [-1.20, 1.443, 0.764, 0.612],
      [-1.44, 1.418, 0.752, 0.60],
      [-1.58, 1.37, 0.742, 0.59],
      [-1.70, 1.245, 0.73, 0.58],
      [-1.78, 1.12, 0.715, 0.57],
      [-1.83, null, 0.70, 0.56]
    ];
    GH[0][1] = topY(GH[0][0], 0) + 0.004;
    GH[GH.length - 1][1] = topY(GH[GH.length - 1][0], 0) + 0.004;
    const GX0 = GH[0][0], GX1 = GH[GH.length - 1][0];
    const gYt = pchip(GH.map(s => [s[0], s[1]])), gB = pchip(GH.map(s => [s[0], s[2]])), gT = pchip(GH.map(s => [s[0], s[3]]));

    function ghPoint(x, t) {
      const yt = gYt(x), hb = gB(x), ht = gT(x), yb = topY(x, hb) - 0.012;
      const c = 0.065, ys = yt - c;
      let z, y;
      if (t < 0.25 || t > 0.75) {
        const f = t < 0.25 ? t / 0.25 : (1 - t) / 0.25;
        const sideY = Math.max(ys, yb);
        z = hb + (ht - hb) * f + 0.012 * Math.sin(Math.PI * f);
        y = yb + (sideY - yb) * f;
        if (t < 0.25) z = -z;
      } else {
        const g = (t - 0.25) / 0.5 * 2 - 1;
        z = g * ht;
        y = Math.max(ys, yb) + c * Math.pow(1 - Math.pow(Math.abs(g), 2.4), 1 / 2.4);
      }
      return [x, y, z];
    }
    function ghNormal(x, t) {
      const e = 0.002, p = ghPoint(x, t), a = sub(ghPoint(x + e, t), ghPoint(x - e, t)), b = sub(ghPoint(x, t + e), ghPoint(x, t - e));
      let n = norm(cross(a, b));
      const out = [0, p[1] - 0.7, p[2]];
      if (dot(n, out) < 0) n = [-n[0], -n[1], -n[2]];
      return n;
    }
    {
      const NX = road ? 56 : 120, K = road ? 52 : 120, base = road ? 2 : 8, rows = [];
      for (let i = 0; i <= NX; i++) {
        const x = lerp(GX0, GX1, i / NX), row = [];
        for (let j = 0; j < K; j++) row.push(ghPoint(x, j / (K - 1)));
        // fecha por baixo (escondido dentro da carroceria)
        const l = row[0], r = row[K - 1];
        for (let j = 1; j < base; j++) row.push([x, l[1] - 0.06, lerp(r[2], l[2], j / base)]);
        rows.push(row);
      }
      add('pintura', orientClosed(loft(rows, true, true)));
    }

    /* ---------- decalques (vidros, faróis, lanternas, frisos...) ---------- */
    // polígono 2D com cantos arredondados
    function rounded(pts, r, seg) {
      seg = seg || 6;
      const out = [], n = pts.length;
      for (let i = 0; i < n; i++) {
        const p = pts[(i + n - 1) % n], c = pts[i], q = pts[(i + 1) % n];
        const rr = Array.isArray(r) ? r[i] : r;
        const d1 = Math.hypot(p[0] - c[0], p[1] - c[1]), d2 = Math.hypot(q[0] - c[0], q[1] - c[1]);
        const k = Math.min(rr, d1 * 0.45, d2 * 0.45);
        const a = [c[0] + (p[0] - c[0]) / d1 * k, c[1] + (p[1] - c[1]) / d1 * k];
        const b = [c[0] + (q[0] - c[0]) / d2 * k, c[1] + (q[1] - c[1]) / d2 * k];
        for (let s = 0; s <= seg; s++) {
          const t = s / seg, u = 1 - t;
          out.push([u * u * a[0] + 2 * u * t * c[0] + t * t * b[0], u * u * a[1] + 2 * u * t * c[1] + t * t * b[1]]);
        }
      }
      return out;
    }
    function resample(poly, K) {
      const L = [0], n = poly.length;
      for (let i = 1; i <= n; i++) { const p = poly[i - 1], q = poly[i % n]; L.push(L[i - 1] + Math.hypot(q[0] - p[0], q[1] - p[1])); }
      const out = []; let k = 0;
      for (let j = 0; j < K; j++) {
        const t = j / K * L[n];
        while (L[k + 1] < t) k++;
        const f = (t - L[k]) / (L[k + 1] - L[k] || 1), p = poly[k], q = poly[(k + 1) % n];
        out.push([lerp(p[0], q[0], f), lerp(p[1], q[1], f)]);
      }
      return out;
    }
    // malha em anéis concêntricos sobre um polígono estrelado; map(u,v) -> ponto 3D ou null
    function ringDecal(poly, map, outDir, K, R) {
      K = K || 72; R = R || 7;
      const b = resample(poly, K), cen = [0, 0];
      for (const p of b) { cen[0] += p[0] / K; cen[1] += p[1] / K; }
      const m = mesh(), id = [];
      for (let r = 0; r <= R; r++) {
        const row = [], s = 1 - r / R;
        for (let j = 0; j < (r === R ? 1 : K); j++) {
          const p = b[j], u = cen[0] + (p[0] - cen[0]) * s, v = cen[1] + (p[1] - cen[1]) * s;
          const q = map(u, v);
          row.push(q ? (m.pos.push(q), m.pos.length - 1) : -1);
        }
        id.push(row);
      }
      const tri = (a, b2, c) => { if (a >= 0 && b2 >= 0 && c >= 0) m.idx.push(a, b2, c); };
      for (let r = 0; r < R; r++) for (let j = 0; j < K; j++) {
        const j2 = (j + 1) % K;
        if (r === R - 1) tri(id[r][j], id[r + 1][0], id[r][j2]);
        else { tri(id[r][j], id[r + 1][j], id[r][j2]); tri(id[r][j2], id[r + 1][j], id[r + 1][j2]); }
      }
      return orientOpen(m, outDir);
    }
    function raycast(o, d) {
      let prev = 0, hit = -1;
      for (let s = 0; s < 4.5; s += 0.006) { if (inside(o[0] + d[0] * s, o[1] + d[1] * s, o[2] + d[2] * s)) { hit = s; break; } prev = s; }
      if (hit < 0) return null;
      let lo = prev, hi = hit;
      for (let k = 0; k < 22; k++) { const m2 = (lo + hi) / 2; if (inside(o[0] + d[0] * m2, o[1] + d[1] * m2, o[2] + d[2] * m2)) hi = m2; else lo = m2; }
      return lo;
    }
    // projeções: 'frente' (u=z, v=y), 'tras' (u=z, v=y), 'esq'/'dir' (u=x, v=y), 'cima' (u=x, v=z)
    function projector(view, off) {
      const cfg = {
        frente: [(u, v) => [2.6, v, u], [-1, 0, 0]],
        tras: [(u, v) => [-2.6, v, u], [1, 0, 0]],
        esq: [(u, v) => [u, v, -1.6], [0, 0, 1]],
        dir: [(u, v) => [u, v, 1.6], [0, 0, -1]],
        cima: [(u, v) => [u, 2.2, v], [0, -1, 0]]
      }[view];
      const [org, d] = cfg;
      const fn = (u, v) => {
        const o = org(u, v), s = raycast(o, d);
        if (s === null) return null;
        const t = s - off;
        return [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t];
      };
      fn.out = [-d[0], -d[1], -d[2]];
      return fn;
    }
    function decal(mat, view, poly, off, K, R) {
      const pr = projector(view, off || 0.003);
      if (road) {
        K = Math.max(10, 2 * Math.round((K || 72) / 5));
        R = Math.max(1, Math.round((R || 7) / 2.5));
      }
      add(mat, ringDecal(poly, pr, pr.out, K, R));
    }
    const sym = (poly) => poly.map(([u, v]) => [-u, v]).reverse();
    const both = (mat, view, poly, off, K, R) => { decal(mat, view, poly, off, K, R); decal(mat, view, sym(poly), off, K, R); };
    const sides = (mat, poly, off, K, R) => { decal(mat, 'esq', poly, off, K, R); decal(mat, 'dir', poly, off, K, R); };

    // vidros na cabine (coordenadas: u = x, v = t)
    const windows = [];
    // `rise` é a altura sobre a chapa, ou uma função que a dá para cada ponto.
    function glass(mat, poly, rise) {
      if (mat === vid) windows.push(poly);
      const map = (u, v) => { const off = typeof rise === 'function' ? rise(u, v) : rise; const p = ghPoint(u, v), n = ghNormal(u, v); return [p[0] + n[0] * off, p[1] + n[1] * off, p[2] + n[2] * off]; };
      // Deixar as duas camadas curvas alinhadas, sem a borracha atravessar o vidro.
      const windshield = (mat === vid || mat === 'preto') && poly.every(([, t]) => t >= .26 && t <= .74);
      const signal = ['lanterna', 'lanternaBranca', 'brake'].includes(mat);
      const [samples, rings] = !road || windshield ? [80, 8] : signal ? [48, 5] : [32, 3];
      const m = ringDecal(poly, map, [0, 0, 0], samples, rings);
      // orienta pelo normal local
      const c = m.pos[m.pos.length - 1], cen = [c[0], c[1] - 0.7, c[2]];
      add(mat, orientOpen(m, cen));
    }
    const vid = opt.tinted ? 'vidroEscuro' : 'vidro';
    const rect = (x0, x1, t0, t1, r) => rounded([[x0, t0], [x1, t0], [x1, t1], [x0, t1]], r);
    glass(vid, rounded([[0.6, 0.30], [0.6, 0.70], [-0.30, 0.725], [-0.30, 0.275]], [0.02, 0.02, 0.06, 0.06]), 0.004); // para-brisa
    glass(vid, rounded([[-1.462, 0.265], [-1.462, 0.735], [-1.822, 0.738], [-1.822, 0.262]], 0.05), 0.004); // vidro traseiro
    for (const L of [true, false]) {
      const T = (a) => L ? a : 1 - a;
      glass(vid, rounded([[0.50, T(0.035)], [-0.44, T(0.035)], [-0.44, T(0.232)], [0.24, T(0.231)]], [0.03, 0.03, 0.04, 0.12]), 0.004); // porta dianteira
      glass(vid, rounded([[-0.53, T(0.035)], [-1.48, T(0.038)], [-1.236, T(0.224)], [-0.53, T(0.232)]], [0.02, 0.036, 0.115, 0.045]), 0.004); // porta traseira
      glass('pinturaDet', rect(-0.445, -0.525, T(0.02), T(0.24), 0.01), 0.003); // coluna B preta
    }
    // borracha preta em volta do para-brisa e do vidro traseiro
    // Na pista, o miolo da borracha afunda: o vidro o cobre, e as duas camadas curvas
    // se atravessavam em pontinhos pretos.
    const seal = inside => (u, v) => road && inside(u, Math.abs(v - .5)) ? -.004 : .0025;
    glass('preto', rounded([[0.615, 0.285], [0.615, 0.715], [-0.315, 0.74], [-0.315, 0.26]], [0.02, 0.02, 0.07, 0.07]),
      seal((u, t) => u < .585 && u > -.285 && t < .19 + .025 * (.6 - u) / .9));
    const top = road ? -1.434 : -1.45;
    glass('preto', rounded([[top, 0.278], [top, 0.722], [-1.80, 0.71], [-1.80, 0.29]], 0.055),
      seal((u, t) => u < -1.47 && u > -1.79 && t < .2));
    // Visto de trás, o alto do para-brisa passava do teto em riscos pretos. Esta aba
    // sai da chapa em rampa, para não deixar fresta por baixo.
    if (road) glass('pinturaDet', rounded([[-0.297, 0.27], [-0.297, 0.73], [-0.38, 0.73], [-0.38, 0.27]], 0.012),
      u => lerp(-.001, .0062, (u + .38) / .083));

    // Os frisos acompanham o raio da chapa, inclusive nas extremidades.
    const strip = (mat, view, x1, x2, y, h, depth) =>
      decal(mat,view,rounded([[x1,y],[x2,y],[x2,y+h],[x1,y+h]],Math.min(h*.3,.012)),depth,mat === 'slat' && road && x2-x1 < .01 ? 24 : 96,5);
    const front = (mat,x1,x2,y,h,d) => strip(mat,'frente',x1,x2,y,h,d);
    const rear = (mat,x1,x2,y,h,d) => strip(mat,'tras',x1,x2,y,h,d);
    const fascia = (mat,poly,d) => both(mat,'frente',rounded(poly,.018),d,120,10);
    // O recorte do capô desce até o canto interno da lente.
    const frontPanel = (mat,points,d,r=.013) =>
      decal(mat,'frente',rounded(points,r),d,144,12);
    const grille = (mat,top,bottom,wide,narrow,d) =>
      frontPanel(mat,[[-wide,top],[0,top-.008],[wide,top],[narrow,bottom],[0,bottom-.007],[-narrow,bottom]],d,[.026,.015,.026,.039,.012,.039]);
    grille('trim',.689,.552,.448,.399,.006);
    grille('preto',.679,.559,.441,.392,.009);
    for(let j=0;j<4;j++){
      const half=.382+j*.012;
      front('slat',-half,half,.566+j*.026,.006,.014);
    }
    grille('cromado',.656,.617,.436,.424,.019);
    front('rim',-.415,.415,.615,.004,.021);
    // Uma lente envolvente por lado. Os refletores compartilham o mesmo volume.
    const edge = [[.445,.536],[.482,.633],[.539,.716],[.61,.763],[.682,.788],[.736,.79],[.755,.694],[.766,.564],[.661,.542],[.533,.534]];
    const optic=(mat,k,d)=>both(mat,'frente',rounded(edge.map(([z,y])=>[.621+(z-.621)*k,.644+(y-.644)*k]),[.009,.028,.028,.026,.028,.013,.017,.014,.018,.022]),d,180,16);
    optic('trim',1.015,.007);
    optic('rim',.954,.010);
    optic('farol',.90,.013);
    for(const side of [-1,1]){
      const project=projector('frente',0);
      function patch(mat,cols,rows,fn){
        if (road) {
          cols = Math.max(2, Math.ceil(cols / 2));
          rows = Math.max(1, Math.ceil(rows / 2));
        }
        const m=mesh();
        for(let j=0;j<=rows;j++) for(let i=0;i<=cols;i++){
          const [z,y,depth]=fn(i/cols,j/rows);
          const p=project(side*z,y);
          if(!p) throw Error('Lente fora da chapa '+[z,y]);
          m.pos.push([p[0]+depth,p[1],p[2]]);
          const a=m.pos.length-1;
          if(i&&j)m.idx.push(a-cols-2,a-cols-1,a,a-cols-2,a,a-1);
        }
        add(mat,orientOpen(m,[1,0,0]));
      }
      // Facetas da parábola e copo da lâmpada, sem projetores externos.
      for(const [z,y,rx,ry] of [[.589,.633,.083,.084],[.693,.700,.035,.049]]){
        patch('cromado',84,10,(t,r)=>{
          const a=t*2*Math.PI, f=.12+.88*r;
          return [z+rx*f*Math.cos(a),y+ry*f*Math.sin(a),.015+.010*f*f+.0016*Math.cos(28*a)];
        });
        patch('rim',80,3,(t,r)=>[z+rx*(1-.08*r)*Math.cos(t*6.283185),y+ry*(1-.08*r)*Math.sin(t*6.283185),.026+.002*r]);
        patch('lampada',40,5,(t,r)=>[z+rx*r*.32*Math.cos(t*6.283185),y+ry*r*.33*Math.sin(t*6.283185),.024-.006*r*r]);
      }
      for(let j=0;j<12;j++)patch(j===6?'pisca':'rim',2,10,(t,r)=>[.664+.006*j+.003*t,.568+.055*r+.006*j/12,.021+.004*t]);
      for(let j=0;j<3;j++)patch('rim',38,1,(t,r)=>[.488+.24*t,.55+.004*j+.002*r+.012*t*t,.024]);
    }
    optic('lens',.952,.032);
    // O para-choque continua na cor da lataria. Recortes negros somente nas entradas.
    front('trim',-.764,.764,.522,.003,.004);
    frontPanel('preto',[[-.483,.325],[.483,.325],[.454,.198],[-.454,.198]],.012,.016);
    for(let j=0;j<5;j++){
      const half=.44+.005*j;
      front('slat',-half,half,.211+j*.023,.005,.017);
    }
    for(let j=-19;j<=19;j++)front('slat',j*.022-.002,j*.022+.002,.206,.113,.017);
    fascia('trim',[[.679,.231],[.685,.333],[.739,.347],[.723,.255]],.01);
    fascia('pinturaDet',[[.5,.217],[.504,.32],[.637,.328],[.62,.221]],.011);
    
    
    front('trim',-.48,.48,.18,.009,.005);

    // Lanternas nas duas quinas do vidro, com lente segmentada.
    for(const sign of [1,-1]){
      const T=t=>sign===1?t:1-t;
      function lens(mat,x1,x2,a,b,d){
        glass(mat,rounded([[x1,T(a)],[x2,T(a+.015)],[x2,T(b-.006)],[x1,T(b)]],.009),d);
      }
      lens('preto',-1.818,-1.485,.149,.279,.008);
      lens('lanterna',-1.808,-1.49,.158,.273,.013);
      lens('lanternaBranca',-1.735,-1.69,.166,.266,.017);
      lens('brake',-1.679,-1.568,.168,.264,.017);
      lens('brake',-1.799,-1.748,.166,.265,.017);
      glass('pinturaDet',rounded([[-1.233,T(.024)],[-1.146,T(.024)],[-1.045,T(.241)],[-1.136,T(.241)]],.003),.013);
      glass('pinturaDet',rect(-.54,-.43,T(.02),T(.24),.006),.011);
      glass('preto',rect(-1.40,.47,T(.015),T(.036),.002),.009);
    }
    // Na pista, 2 mm de filete não enchem um pixel e saíam tracejados: quem desenha
    // o desembaçador é o vidro, em auto_surface.gdshader.
    if(!road)for(let j=0;j<8;j++)glass('trim',rect(-1.755+j*.032,-1.753+j*.032,.31,.69,.001),.009);
    glass('brake',rect(-1.512,-1.486,.428,.572,.004),.014);
    glass('preto',rounded([[-1.80,.50],[-1.793,.51],[-1.668,.338],[-1.674,.328]],.002),.023);
    // As frestas da tampa também engordam na pista, pelo mesmo motivo.
    const gap = road ? .005 : .003;
    rear('trim',-.604,.604,.5295-gap*7/6,gap*7/3,.007);
    
    
    rear('trim',-.093,.093,.645,.043,.008);
    decal('trim','tras',circle(0,.692,.055,40),.008);
    decal('rim','tras',circle(0,.699,.011,30),.012);
    for(const sign of [-1,1]){
      const a=sign*.593;
      rear('trim',a-gap,a+gap,.533,.964,.009);
      rear('lanterna',a-(sign===1?.061:.113),a+(sign===1?.113:.061),.446,.031,.012);
    }
    for(const x of [-.325,-1.03]){
      sides('trim',circle(x,.842,.030,32),.008);
      sides('preto',rounded([[x-.084,.822],[x+.084,.822],[x+.084,.859],[x-.084,.859]],.016),.014);
      sides('pinturaDet',rounded([[x-.078,.844],[x+.078,.844],[x+.078,.866],[x-.078,.866]],.01),.02);
    }
    for (const [wx] of WHEELS) for(const side of [-1,1]){
      const rows=[];
      const segments = road ? 48 : 96;
      for(let j=0;j<=segments;j++){
        const a=-.16+(Math.PI+.32)*j/segments;
        rows.push([[.332,.788],[.344,.838],[.369,.839],[.395,.816],[.39,.797]].map(([r,z])=>{
          const x=wx+r*Math.cos(a),y=WR+r*Math.sin(a);
          z-=.075*Math.max(0,1-Math.min(j,segments-j)*96/segments/10);
          return [x,y,side*(z-(.826-bHw(x))-.023*Math.max(0,(y-.50)/.2))];
        }));
      }
      add('pinturaDet',loft(rows,false,false));
    }
    for(const sign of [-1,1]){
      add('pinturaDet',box(1.84,.049,.052,(x,y,z)=>[x-.095,.204+y,sign*(.792+z)]));
      add('preto',box(1.83,.009,.052,(x,y,z)=>[x-.095,.179+y,sign*(.792+z)]));
    }
    // laterais: portas, frisos, maçanetas, lanterna lateral
    const line = (pts, w) => { // polilinha fina -> polígono
      const L = [], R2 = [];
      for (let i = 0; i < pts.length; i++) {
        const p = pts[i], q = pts[Math.min(i + 1, pts.length - 1)], o = pts[Math.max(i - 1, 0)];
        const dx = q[0] - o[0], dy = q[1] - o[1], l = Math.hypot(dx, dy) || 1, nx = -dy / l * w / 2, ny = dx / l * w / 2;
        L.push([p[0] + nx, p[1] + ny]); R2.push([p[0] - nx, p[1] - ny]);
      }
      return L.concat(R2.reverse());
    };
    const seamW = 0.009;
    for (const s of [
      [[0.66, 0.25], [0.655, 0.60], [0.64, 0.80], [0.61, 0.93]], // frente da porta dianteira
      [[-0.48, 0.25], [-0.48, 0.968]], // entre portas
      [[-0.955, 0.25], [-1.03, 0.60], [-1.14, 0.80], [-1.22, 0.959]], // trás da porta traseira
      [[0.655, 0.25], [-0.955, 0.25]] // soleira
    ]) {
      // ponto a ponto, faz pequenas tiras retas (polígonos convexos)
      for (let i = 0; i < s.length - 1; i++) sides('preto', line([s[i], s[i + 1]], seamW), 0.011, 48, 2);
    }
    sides('pinturaDet', rounded([[0.62, 0.515], [-.44, 0.515], [-.44, 0.575], [0.62, 0.575]], 0.02), 0.012, 84, 4);
    sides('pinturaDet',rounded([[-.51,.515],[-.98,.515],[-1,.575],[-.51,.575]],.019),.012,60,4);
    
    // portinhola do combustível (lado direito)
    decal('preto', 'dir', circle(-1.52, 0.80, 0.075, 40), 0.002, 40, 3);
    decal('pinturaDet', 'dir', circle(-1.52, 0.80, 0.07, 40), 0.003, 40, 3);
    for(const sign of [-1,1])for(let j=0;j<26;j++){
      const trace=t=>[.62+.96*t,sign*(.692+.045*t)];
      decal('trim','cima',line([trace(j/26),trace((j+1)/26)],.005),.004,14,2);
    }
    /* ---------- retrovisores ---------- */
    for (const sgn of [-1, 1]) {
      const c = [0.40, 0.997, sgn * 0.868];
      const cap = ellipsoid(c, [0.086, 0.062, 0.106], 28, 16);
      transform(cap, p => [p[0] < c[0] ? c[0] - (c[0] - p[0]) * 0.35 : p[0], p[1], p[2]]); // traseira achatada
      add(opt.mirrorsBody ? 'pinturaDet' : 'trim', cap);
      add('trim', box(0.121, 0.048, 0.164, (x, y, z) => [0.405 + x, 0.971 + y + sgn*.115*z, sgn * 0.788 + z]));
      const g = ellipsoid([c[0] - 0.014, c[1], c[2]], [0.006, 0.05, 0.09], 20, 10);
      add('espelho', g);
    }

    /* ---------- limpadores, antena, escape ---------- */
    for (const zc of [-0.30, 0.18]) {
      const a = ghPoint(0.585, 0.5 + zc / 1.4 * 0.5), b = ghPoint(0.52, 0.5 + (zc + 0.45) / 1.4 * 0.5);
      add('preto', cylinder([a[0], a[1] + 0.008, a[2]], [b[0], b[1] + 0.008, b[2]], 0.007, 8));
    }
    {
      const p = ghPoint(-1.25, 0.5);
      add('preto', cylinder([p[0], p[1], p[2]], [p[0] - 0.22, p[1] + 0.2, p[2]], 0.004, 8));
      add('preto', ellipsoid([p[0] + 0.01, p[1] + 0.008, p[2]], [0.03, 0.015, 0.018], 12, 8));
    }
    const exZ = opt.exhaust === 2 ? [-0.45, -0.36] : [-0.45];
    for (const ez of exZ) {
      const ex = lathe([[0.024, 0], [0.036, 0.137], [0.03, 0.137], [0.02, 0.01]], 20, false);
      transform(ex, ([px, py, w]) => [-1.84 - w, 0.26 + py, ez + px]);
      add('cromado', ex);
    }
    if (opt.spoiler) {
      const rows = [];
      for (let i = 0; i <= 20; i++) {
        const t = i / 20, z = lerp(-0.56, 0.56, t), tt = 0.5 + z / 2.48, a = ghPoint(-1.40, tt), b = ghPoint(-1.53, tt);
        rows.push([[a[0], a[1] + 0.005, z], [b[0] - 0.154, b[1] + 0.018, z], [b[0] - 0.146, b[1] - 0.012, z], [a[0] + 0.02, a[1] - 0.01, z]]);
      }
      add('pinturaDet', orientClosed(loft(rows, true, true)));
    }

    /* ---------- rodas ---------- */
    function circle(cu, cv, r, n) { const o = []; for (let i = 0; i < n; i++) { const a = i / n * Math.PI * 2; o.push([cu + r * Math.cos(a), cv + r * Math.sin(a)]); } return o; }
    function wheel(wx, wz, sgn) {
      const W = 0.175, rr = opt.rimR, tr = WR;
      const T = m => transform(m, ([px, py, w]) => [wx + px, WR + py, wz * sgn + sgn * w]);
      const axle = wx > 0 ? 'F' : 'R', side = sgn > 0 ? 'R' : 'L';
      const put = (mat, m) => {
        if (sgn < 0) flip(m);
        if (road) {
          transform(m, ([x,y,z]) => [sgn*z,y,-x]);
          add(mat + '_Wheel' + axle + side, m, wheels);
        } else add(mat, T(m));
      };
      // pneu
      const tireProf = [
        [rr + 0.005, -W / 2 + 0.01], [rr + 0.03, -W / 2 - 0.004], [tr - 0.07, -W / 2 - 0.012], [tr - 0.03, -W / 2 - 0.004], [tr - 0.008, -W / 2 + 0.02],
        [tr, -W / 2 + 0.045], [tr, -0.03], [tr - 0.008, -0.028], [tr - 0.008, -0.018], [tr, -0.016], [tr, 0.016], [tr - 0.008, 0.018], [tr - 0.008, 0.028], [tr, 0.03], [tr, W / 2 - 0.045],
        [tr - 0.008, W / 2 - 0.02], [tr - 0.03, W / 2 + 0.004], [tr - 0.07, W / 2 + 0.012], [rr + 0.03, W / 2 + 0.004], [rr + 0.005, W / 2 - 0.01]
      ];
      put('pneu', orientClosed(lathe(tireProf, road ? 40 : 72, true)));
      const face = W / 2 - 0.012;
      if (opt.wheel === 'calota') {
        put('aroAco', lathe([[rr + 0.006, face - 0.004], [rr - 0.005, face - 0.012], [rr - 0.005, -W / 2 + 0.02], [0.0, -W / 2 + 0.03]], 64, false));
        put('calota', lathe([[0.0, face + 0.03], [0.05, face + 0.028], [0.09, face + 0.022], [0.13, face + 0.014], [0.165, face + 0.006], [rr + 0.008, face - 0.002], [rr + 0.008, face - 0.012]], 64, false));
        put('preto', lathe([[0.0, face + 0.031], [0.035, face + 0.03]], 32, false));
        for (let k = 0; k < 10; k++) {
          const a = k / 10 * Math.PI * 2, rm = 0.118;
          put('preto', box(0.045, 0.014, 0.01, (x, y, z) => { const r = rm + x; const aa = a + y / rm; return [r * Math.cos(aa), r * Math.sin(aa), face + 0.017 - (r - 0.09) * 0.2 + z]; }));
        }
      } else {
        const ns = 6;
        put('rim',lathe([[rr-.003,face+.018],[rr+.006,face+.018],[rr+.009,face+.006],[rr-.005,face+.008]],road ? 40 : 96,true));
        put('rim',lathe([[ .025,face+.019],[.036,face+.019],[.036,face+.012]],48,false));
        put('caliper',box(.049,.119,.034,(x,y,z)=>[x-.124,y,z+.028]));
        for(let j=0;j<32;j+=road ? 2 : 1){
          const a=j*Math.PI/16;
          put('bolt',cylinder([.167*Math.cos(a),.167*Math.sin(a),face+.011],[.167*Math.cos(a),.167*Math.sin(a),face+.019],.0035,8));
        }
        put('aroLiga', lathe([[rr + 0.012, face - 0.006], [rr + 0.012, face + 0.004], [rr - 0.004, face + 0.006], [rr - 0.012, face - 0.006], [rr - 0.012, -W / 2 + 0.02], [rr + 0.004, -W / 2 + 0.015]], road ? 40 : 72, false));
        put('cubo', lathe([[0, -0.02], [rr - 0.01, -0.02]], 48, false)); // fundo escuro
        put('freio', lathe([[0.05, 0.0], [0.135, 0.0], [0.135, 0.012], [0.05, 0.012]], 40, true));
        put('aroLiga', orientClosed(lathe([[0.0, face + 0.01], [0.055, face + 0.01], [0.065, face - 0.01], [0.065, face - 0.04], [0.0, face - 0.04]], 40, true)));
        put('bolt', lathe([[0.0, face + 0.012], [0.028, face + 0.012]], 24, false));
        for (let k = 0; k < ns; k++) {
          const a = k / ns * Math.PI * 2 + Math.PI / 2;
          const sw = .041;
          put('aroLiga', box(1, 1, 1, (x, y, z) => {
            const r = lerp(0.05, rr - 0.004, x + 0.5), w = lerp(sw * 1.25, sw, x + 0.5) * y, aa = a + w / r + (x+.5)*.13;
            const depth = face + 0.003 + (x + 0.5) * 0.008 + z * 0.022;
            return [r * Math.cos(aa), r * Math.sin(aa), depth];
          }));
        }
        for (let h = 0; h < 4; h++) {
          const a = h / 4 * Math.PI * 2 + Math.PI / 4;
          put('bolt', cylinder([0.035 * Math.cos(a), 0.035 * Math.sin(a), face + 0.004], [0.035 * Math.cos(a), 0.035 * Math.sin(a), face + 0.02], 0.007, 10));
        }
      }
    }
    for (const [wx, wz] of WHEELS) { wheel(wx, wz, 1); wheel(wx, wz, -1); }

    // O friso moldado abraça os cantos. O capô tem dois vincos que convergem na grade.
    const reshape = (material, [x, y, z]) => {
      const smooth=t=>{t=clamp(t,0,1);return t*t*(3-2*t);};
      const band=(a,b,c)=>smooth((y-a)/c)*smooth((b-y)/c);
      if(x>1.45){
        const f=smooth((x-1.45)/.32),u=Math.abs(z);
        // Plano largo da travessa, com os cantos recolhidos junto aos para-lamas.
        if(material==='pintura'){
          const weight=smooth((x-1.73)/.105)*band(.29,.532,.059);
          x=lerp(x,1.935-.122*u*u-.15*u**6,weight);
        }
        const bulge=band(.324,.457,.032)*.017-band(.31,.34,.018)*.005;
        const inset=band(.192,.34,.026)*smooth((u-.46)/.043)*.017;
        const dx=f*(bulge-inset);
        x+=dx*(1-.55*smooth((u-.57)/.24));
        z+=Math.sign(z)*dx*smooth((u-.59)/.18);
      }
      if(x>.6&&y>.695){
        const a=smooth((x-.6)/.32)*smooth((1.83-x)/.22);
        const u=Math.abs(z)-(.675-.235*(x-.6)/1.23);
        y+=.014*a*Math.exp(-((u/.04)**2))*smooth((y-.695)/.09);
      }
      if(x< -1.65){
        x-=.022*smooth((-x-1.65)/.22)*band(.298,.521,.043);
      }
      // A quebra do vidro traseiro termina abaixo da cintura da porta.
      const rearSlope=smooth((-x-1.495)/.316)*smooth((y-.73)/.28);
      y-=rearSlope*.103;
      x+=.112*smooth((x+.36)/.78)*smooth((1.38-x)/.68)*smooth((y-.56)/.34);
      return [x,y,z];
    };
    for (const [material, part] of Object.entries(parts)) transform(part, p => reshape(material, p));
    // Suportes planos independentes da curvatura dos para-choques.
    for(const sign of [-1,1]){
      const x=sign===1?1.964:-1.962, y=sign===1?.362:.38;
      add('preto',box(.055,.137,.436,(a,b,c)=>[x+a-sign*.026,y+b,c]));
      add('placa',box(.005,.119,.403,(a,b,c)=>[x+a+sign*.004,y+b,c]));
    }
    // rebaixamento: desce tudo menos as rodas
    if (opt.drop) {
      for (const k of Object.keys(parts)) {
        if (['rim','caliper','bolt','pneu', 'aroAco', 'calota', 'aroLiga', 'cubo', 'freio'].includes(k)) continue;
        parts[k].pos = parts[k].pos.map(p => [p[0], p[1] - opt.drop, p[2]]);
      }
    }
    if (road) {
      for (const [material, part] of Object.entries(parts)) {
        transform(part, p => road.bodyPoint(material, p));
      }
      // O interior nasce da mesma casca da cabine (cabin.cjs).
      road.inside?.((x, t) => road.bodyPoint('vidro', reshape('vidro', ghPoint(x, t))), windows);
    }
    return Object.assign(parts, wheels);
  }

  /* ---------- normais e empacotamento ---------- */
  function finalize(m) {
    let pos = m.pos, idx = m.idx;
    if (m.flat) { // vértices por triângulo
      const p2 = [], i2 = [];
      for (let i = 0; i < idx.length; i++) { p2.push(pos[idx[i]]); i2.push(i); }
      pos = p2; idx = i2;
    }
    const n = pos.map(() => [0, 0, 0]);
    for (let i = 0; i < idx.length; i += 3) {
      const a = pos[idx[i]], b = pos[idx[i + 1]], c = pos[idx[i + 2]], f = cross(sub(b, a), sub(c, a));
      for (const k of [idx[i], idx[i + 1], idx[i + 2]]) { n[k][0] += f[0]; n[k][1] += f[1]; n[k][2] += f[2]; }
    }
    const P = new Float32Array(pos.length * 3), N = new Float32Array(pos.length * 3), I = new Uint32Array(idx);
    pos.forEach((p, i) => { P.set(p, i * 3); N.set(norm(n[i]), i * 3); });
    return { positions: P, normals: N, indices: I };
  }

  const COLORS = {
    prata: { nome: 'Prata', hex: '#b7bcc1' },
    preto: { nome: 'Preto', hex: '#15171a' },
    branco: { nome: 'Branco', hex: '#eef0f0' },
    vermelho: { nome: 'Vermelho', hex: '#a3141c' },
    azul: { nome: 'Azul', hex: '#1d3f78' },
    verde: { nome: 'Verde', hex: '#2f5b3e' },
    cinza: { nome: 'Cinza grafite', hex: '#4a4f55' }
  };
  const VARIANTS = {
    basico: { nome: 'Básico', cor: 'prata', opt: { wheel: 'calota', rimR: 0.178 } },
    completo: { nome: 'Completo', cor: 'vermelho', opt: { wheel: 'liga5', rimR: 0.178, fog: true, mirrorsBody: true } },
    esportivo: { nome: 'Esportivo', cor: 'preto', opt: { wheel: 'liga7', rimR: 0.184, fog: true, mirrorsBody: true, tinted: true, spoiler: false, drop: 0.012, exhaust: 1 } }
  };
  function materials(paintHex) {
    return {
      lens:{color:'#c3d2dd',metalness:.1,roughness:.09},
      slat:{color:'#38393d',metalness:.42,roughness:.45},
      rim:{color:'#e2e4ec',metalness:.88,roughness:.19},
      bolt:{color:'#262932',metalness:.8,roughness:.28},
      caliper:{color:'#474749',metalness:.36,roughness:.35},
      brake:{color:'#ff0910',metalness:.2,roughness:.2,emissive:'#ff0810'},
      pintura: { color: paintHex, metalness: 0.55, roughness: 0.32, clearcoat: 1 },
      pinturaDet: { color: paintHex, metalness: 0.55, roughness: 0.32, clearcoat: 1 },
      vidro: { color: '#1b262d', metalness: 0.0, roughness: 0.05 },
      vidroEscuro: { color: '#07090b', metalness: 0.0, roughness: 0.05 },
      preto: { color: '#121314', metalness: 0.0, roughness: 0.65 },
      trim: { color: '#1c1d1f', metalness: 0.0, roughness: 0.75 },
      caixaRoda: { color: '#0b0b0c', metalness: 0.0, roughness: 0.95 },
      cromado: { color: '#d9dcdf', metalness: 1.0, roughness: 0.16 },
      farol: { color: '#adb6ba', metalness: 0.85, roughness: 0.12 },
      lampada: { color: '#f4f6f8', metalness: 0.6, roughness: 0.1, emissive: '#2a2a2a' },
      pisca: { color: '#e5841c', metalness: 0.1, roughness: 0.25 },
      lanterna: { color: '#a50f17', metalness: 0.1, roughness: 0.22 },
      lanternaBranca: { color: '#e8e8e8', metalness: 0.3, roughness: 0.2 },
      placa: { color: '#252730', metalness: 0.1, roughness: 0.5 },
      espelho: { color: '#9aa6ad', metalness: 1.0, roughness: 0.05 },
      pneu: { color: '#1a1a1b', metalness: 0.0, roughness: 0.92 },
      aroAco: { color: '#3a3c3f', metalness: 0.6, roughness: 0.5 },
      calota: { color: '#b4b8bc', metalness: 0.7, roughness: 0.35 },
      aroLiga: { color: '#c3c7cb', metalness: 0.85, roughness: 0.28 },
      cubo: { color: '#141414', metalness: 0.2, roughness: 0.8 },
      freio: { color: '#6b6d70', metalness: 0.8, roughness: 0.45 }
    };
  }
  function build(variant, colorKey, road = false) {
    const v = VARIANTS[variant] || VARIANTS.basico;
    const raw = makeCar({ ...v.opt, road }), out = [];
    for (const [k, m] of Object.entries(raw)) {
      if (m.idx.length) out.push(Object.assign({ name: k, material: k }, finalize(road ? road.compact(m) : m)));
    }
    const col = COLORS[colorKey || v.cor] || COLORS.prata;
    return { parts: out, materials: materials(col.hex), variant: v, color: col };
  }

  /* ---------- exportação: GLB, OBJ+MTL, STL, ZIP ---------- */
  const hexRGB = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16) / 255);
  const srgbToLin = c => c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  function toGLB(res) {
    const mats = Object.keys(res.materials), bufs = [], views = [], accs = [], meshes = [], nodes = [];
    let off = 0;
    const push = (arr, target) => {
      const u8 = new Uint8Array(arr.buffer, arr.byteOffset, arr.byteLength), pad = (4 - (u8.length % 4)) % 4;
      bufs.push(u8); if (pad) bufs.push(new Uint8Array(pad));
      views.push({ buffer: 0, byteOffset: off, byteLength: u8.length, target });
      off += u8.length + pad; return views.length - 1;
    };
    for (const p of res.parts) {
      const mn = [1e9, 1e9, 1e9], mx = [-1e9, -1e9, -1e9];
      for (let i = 0; i < p.positions.length; i += 3) for (let k = 0; k < 3; k++) { mn[k] = Math.min(mn[k], p.positions[i + k]); mx[k] = Math.max(mx[k], p.positions[i + k]); }
      const vp = push(p.positions, 34962), vn = push(p.normals, 34962), vi = push(p.indices, 34963), n = p.positions.length / 3;
      accs.push({ bufferView: vp, componentType: 5126, count: n, type: 'VEC3', min: mn, max: mx });
      accs.push({ bufferView: vn, componentType: 5126, count: n, type: 'VEC3' });
      accs.push({ bufferView: vi, componentType: p.indices instanceof Uint16Array ? 5123 : 5125, count: p.indices.length, type: 'SCALAR' });
      const a = accs.length;
      meshes.push({ name: p.name, primitives: [{ attributes: { POSITION: a - 3, NORMAL: a - 2 }, indices: a - 1, material: mats.indexOf(p.material) }] });
      nodes.push({ name: p.node || p.name, mesh: meshes.length - 1, translation: p.translation });
    }
    const gltf = {
      asset: { version: '2.0', generator: 'hatch-compacto car.js' },
      scene: 0, scenes: [{ name: 'Hatch', nodes: [nodes.length] }],
      nodes: nodes.concat([{ name: 'Hatch', children: nodes.map((_, i) => i) }]),
      meshes, accessors: accs, bufferViews: views, buffers: [{ byteLength: off }],
      materials: mats.map(k => {
        const m = res.materials[k], c = hexRGB(m.color).map(srgbToLin);
        const o = { name: k, doubleSided: true, pbrMetallicRoughness: { baseColorFactor: c.concat([1]), metallicFactor: m.metalness, roughnessFactor: m.roughness } };
        if(k==='lens'){o.alphaMode='BLEND';o.pbrMetallicRoughness.baseColorFactor[3]=.19;}
        if (m.emissive) o.emissiveFactor = hexRGB(m.emissive).map(srgbToLin);
        return o;
      })
    };
    if (res.groups) {
      gltf.nodes = nodes.concat(res.groups);
      gltf.scenes[0].nodes = res.groups.map((_, i) => nodes.length + i);
    }
    let json = new TextEncoder().encode(JSON.stringify(gltf));
    const jp = (4 - json.length % 4) % 4, total = 12 + 8 + json.length + jp + 8 + off;
    const out = new Uint8Array(total), dv = new DataView(out.buffer);
    dv.setUint32(0, 0x46546C67, true); dv.setUint32(4, 2, true); dv.setUint32(8, total, true);
    dv.setUint32(12, json.length + jp, true); dv.setUint32(16, 0x4E4F534A, true);
    out.set(json, 20); out.fill(0x20, 20 + json.length, 20 + json.length + jp);
    let q = 20 + json.length + jp;
    dv.setUint32(q, off, true); dv.setUint32(q + 4, 0x004E4942, true); q += 8;
    for (const b of bufs) { out.set(b, q); q += b.length; }
    return out;
  }
  function toOBJ(res, base) {
    const L = ['# Hatch compacto 5 portas - unidades em metros, Y para cima', 'mtllib ' + base + '.mtl'], M = [];
    let vo = 1;
    const f = x => (Math.round(x * 1e5) / 1e5).toString();
    for (const p of res.parts) {
      L.push('o ' + p.name, 'usemtl ' + p.material);
      for (let i = 0; i < p.positions.length; i += 3) L.push('v ' + f(p.positions[i]) + ' ' + f(p.positions[i + 1]) + ' ' + f(p.positions[i + 2]));
      for (let i = 0; i < p.normals.length; i += 3) L.push('vn ' + f(p.normals[i]) + ' ' + f(p.normals[i + 1]) + ' ' + f(p.normals[i + 2]));
      for (let i = 0; i < p.indices.length; i += 3) { const a = p.indices[i] + vo, b = p.indices[i + 1] + vo, c = p.indices[i + 2] + vo; L.push('f ' + a + '//' + a + ' ' + b + '//' + b + ' ' + c + '//' + c); }
      vo += p.positions.length / 3;
    }
    for (const [k, m] of Object.entries(res.materials)) {
      const c = hexRGB(m.color).map(x => x.toFixed(4)).join(' ');
      M.push('newmtl ' + k, 'Kd ' + c, 'Ka 0 0 0', 'Ks ' + (m.metalness > 0.5 ? '0.8 0.8 0.8' : '0.2 0.2 0.2'), 'Ns ' + Math.round((1 - m.roughness) * 200 + 10), 'illum 2', '');
    }
    return { obj: L.join('\n') + '\n', mtl: M.join('\n') };
  }
  // STL binário; escala opcional (ex.: 1000 = milímetros)
  function toSTL(res, scale) {
    scale = scale || 1;
    let n = 0; for (const p of res.parts) n += p.indices.length / 3;
    const out = new ArrayBuffer(84 + n * 50), dv = new DataView(out);
    const head = 'Hatch compacto 5 portas'; for (let i = 0; i < head.length; i++) dv.setUint8(i, head.charCodeAt(i));
    dv.setUint32(80, n, true);
    let o = 84;
    for (const p of res.parts) {
      const P = p.positions, I = p.indices;
      for (let i = 0; i < I.length; i += 3) {
        // STL usa Z para cima: (x, y, z) -> (x, -z, y)
        const v = [I[i], I[i + 1], I[i + 2]].map(k => [P[k * 3] * scale, -P[k * 3 + 2] * scale, P[k * 3 + 1] * scale]);
        const nn = norm(cross(sub(v[1], v[0]), sub(v[2], v[0])));
        for (let k = 0; k < 3; k++) dv.setFloat32(o + k * 4, nn[k] || 0, true);
        o += 12;
        for (const w of v) { for (let k = 0; k < 3; k++) dv.setFloat32(o + k * 4, w[k], true); o += 12; }
        dv.setUint16(o, 0, true); o += 2;
      }
    }
    return new Uint8Array(out);
  }
  // ZIP sem compressão
  const CRC = (() => { const t = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xEDB88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; } return t; })();
  const crc32 = d => { let c = 0xFFFFFFFF; for (let i = 0; i < d.length; i++) c = CRC[(c ^ d[i]) & 255] ^ (c >>> 8); return (c ^ 0xFFFFFFFF) >>> 0; };
  function zip(files) { // [{name, data: Uint8Array|string}]
    const enc = new TextEncoder(), loc = [], cen = []; let off = 0;
    for (const f of files) {
      const data = typeof f.data === 'string' ? enc.encode(f.data) : f.data, name = enc.encode(f.name), crc = crc32(data);
      const h = new DataView(new ArrayBuffer(30));
      h.setUint32(0, 0x04034b50, true); h.setUint16(4, 20, true); h.setUint16(6, 0x0800, true); h.setUint16(8, 0, true);
      h.setUint16(10, 0, true); h.setUint16(12, 0x21, true); h.setUint32(14, crc, true); h.setUint32(18, data.length, true); h.setUint32(22, data.length, true);
      h.setUint16(26, name.length, true); h.setUint16(28, 0, true);
      loc.push(new Uint8Array(h.buffer), name, data);
      const c = new DataView(new ArrayBuffer(46));
      c.setUint32(0, 0x02014b50, true); c.setUint16(4, 20, true); c.setUint16(6, 20, true); c.setUint16(8, 0x0800, true); c.setUint16(10, 0, true);
      c.setUint16(12, 0, true); c.setUint16(14, 0x21, true); c.setUint32(16, crc, true); c.setUint32(20, data.length, true); c.setUint32(24, data.length, true);
      c.setUint16(28, name.length, true); c.setUint32(42, off, true);
      cen.push(new Uint8Array(c.buffer), name);
      off += 30 + name.length + data.length;
    }
    const csize = cen.reduce((s, b) => s + b.length, 0), e = new DataView(new ArrayBuffer(22));
    e.setUint32(0, 0x06054b50, true); e.setUint16(8, files.length, true); e.setUint16(10, files.length, true);
    e.setUint32(12, csize, true); e.setUint32(16, off, true);
    const all = loc.concat(cen, [new Uint8Array(e.buffer)]), out = new Uint8Array(all.reduce((s, b) => s + b.length, 0));
    let q = 0; for (const b of all) { out.set(b, q); q += b.length; }
    return out;
  }

  const api = { build, COLORS, VARIANTS, materials, toGLB, toOBJ, toSTL, zip };
  if (typeof module !== 'undefined' && module.exports) module.exports = api; else root.CarModel = api;
})(typeof self !== 'undefined' ? self : this);



