// The walls of the houses beside the famous ones, drawn from a few measures each
// by the way they were built. For facade.gdshader only, after
// landmark_looks.gdshaderinc, whose glass it uses.

// Ways to build.
const int CLASSIC = 0;
const int STREAMLINED = 1;
const int LATTICE_WALL = 2;
const int PANES = 3;

struct Neighbour {
	int built;
	/// Metres above the street where the foot ends and where the tall pilasters do
	/// (the same when there are none), and below the top where the roof begins.
	float foot;
	float order;
	float roof;
	float storey;
	/// Half of a window, its sill, its head and how far back the glass is.
	vec4 window;
	/// Windows in a bay.
	float pair;
	/// Of the blinds over the windows, or of the panes. Nothing when it is black.
	vec3 cloth;
};

Neighbour neighbour_of_all(int i) {
	if (i == 0) {
		return Neighbour(CLASSIC, 10.6, 25.4, 3.2, 4.75, vec4(1.05, 0.75, 3.55, 0.35), 1.0, vec3(0.42, 0.030, 0.028));
	}
	if (i == 1) {
		return Neighbour(STREAMLINED, 8.2, 8.2, 2.2, 3.55, vec4(0.95, 1.05, 2.55, 0.28), 1.0, vec3(0.0));
	}
	if (i == 2) {
		return Neighbour(STREAMLINED, 8.2, 8.2, 1.2, 4.0, vec4(2.05, 1.15, 2.55, 0.35), 1.0, vec3(0.0));
	}
	if (i == 3) {
		return Neighbour(CLASSIC, 5.4, 5.4, 1.4, 3.65, vec4(0.68, 0.45, 2.75, 0.26), 1.0, vec3(0.0));
	}
	if (i == 4) {
		return Neighbour(CLASSIC, 5.4, 5.4, 1.2, 3.65, vec4(0.68, 0.45, 2.75, 0.26), 1.0, vec3(0.0));
	}
	if (i == 5) {
		return Neighbour(LATTICE_WALL, 6.0, 6.0, 3.0, 3.02, vec4(1.02, 0.55, 2.80, 0.62), 1.0, vec3(0.0));
	}
	if (i == 6) {
		return Neighbour(PANES, 5.2, 5.2, 3.6, 3.05, vec4(0.70, 0.95, 2.75, 0.10), 1.0, vec3(0.050, 0.062, 0.080));
	}
	if (i == 7) {
		return Neighbour(CLASSIC, 6.2, 6.2, 6.4, 3.45, vec4(0.56, 0.75, 2.55, 0.24), 2.0, vec3(0.0));
	}
	if (i == 8) {
		return Neighbour(PANES, 6.4, 6.4, 2.6, 3.50, vec4(0.66, 0.90, 3.00, 0.16), 1.0, vec3(0.075, 0.120, 0.118));
	}
	if (i == 9) {
		return Neighbour(PANES, 6.4, 6.4, 0.8, 3.50, vec4(0.66, 0.90, 3.00, 0.16), 1.0, vec3(0.075, 0.120, 0.118));
	}
	if (i == 10) {
		return Neighbour(CLASSIC, 6.4, 6.4, 1.0, 3.05, vec4(0.60, 0.70, 2.35, 0.24), 1.0, vec3(0.0));
	}
	if (i == 11) {
		return Neighbour(CLASSIC, 7.2, 7.2, 5.8, 4.10, vec4(0.68, 0.70, 3.05, 0.30), 2.0, vec3(0.0));
	}
	if (i == 12) {
		return Neighbour(CLASSIC, 5.6, 5.6, 1.2, 3.40, vec4(0.72, 0.85, 2.50, 0.22), 1.0, vec3(0.0));
	}
	if (i == 13) {
		return Neighbour(CLASSIC, 5.8, 5.8, 1.0, 3.35, vec4(0.70, 0.85, 2.45, 0.22), 1.0, vec3(0.0));
	}
	if (i == 14) {
		return Neighbour(CLASSIC, 4.9, 4.9, 1.4, 3.30, vec4(0.62, 0.45, 2.60, 0.24), 1.0, vec3(0.0));
	}
	if (i == 15) {
		return Neighbour(STREAMLINED, 5.1, 5.1, 1.0, 3.40, vec4(1.15, 1.00, 2.55, 0.22), 1.0, vec3(0.0));
	}
	if (i == 16) {
		return Neighbour(STREAMLINED, 5.3, 5.3, 1.0, 3.30, vec4(1.10, 1.05, 2.45, 0.24), 1.0, vec3(0.0));
	}
	if (i == 17) {
		return Neighbour(LATTICE_WALL, 9.0, 9.0, 1.8, 3.80, vec4(1.35, 0.85, 3.05, 0.42), 1.0, vec3(0.0));
	}
	if (i == 18) {
		return Neighbour(CLASSIC, 8.1, 8.1, 2.2, 3.20, vec4(0.56, 0.70, 2.45, 0.26), 1.0, vec3(0.0));
	}
	if (i == 19) {
		return Neighbour(CLASSIC, 8.1, 8.1, 0.6, 3.20, vec4(0.50, 0.70, 2.45, 0.26), 1.0, vec3(0.0));
	}
	if (i == 20) {
		return Neighbour(CLASSIC, 7.6, 19.6, 3.2, 4.10, vec4(0.85, 0.75, 3.20, 0.32), 1.0, vec3(0.0));
	}
	if (i == 21) {
		return Neighbour(CLASSIC, 5.0, 5.0, 1.2, 3.30, vec4(0.66, 0.75, 2.45, 0.22), 1.0, vec3(0.0));
	}
	if (i == 22) {
		return Neighbour(STREAMLINED, 5.2, 5.2, 0.9, 3.35, vec4(1.15, 1.00, 2.50, 0.26), 1.0, vec3(0.0));
	}
	if (i == 23) {
		return Neighbour(CLASSIC, 4.9, 4.9, 1.0, 3.55, vec4(0.95, 0.80, 2.55, 0.22), 1.0, vec3(0.0));
	}
	if (i == 24) {
		return Neighbour(STREAMLINED, 5.2, 5.2, 0.9, 3.15, vec4(1.05, 0.95, 2.40, 0.22), 1.0, vec3(0.0));
	}
	if (i == 25) {
		return Neighbour(STREAMLINED, 5.2, 5.2, 0.9, 3.10, vec4(1.10, 1.00, 2.35, 0.24), 1.0, vec3(0.0));
	}
	if (i == 26) {
		return Neighbour(CLASSIC, 6.4, 6.4, 1.2, 4.30, vec4(0.62, 0.95, 3.30, 0.26), 1.0, vec3(0.0));
	}
	if (i == 27) {
		return Neighbour(CLASSIC, 6.4, 6.4, 1.2, 4.30, vec4(0.62, 0.95, 3.30, 0.26), 1.0, vec3(0.0));
	}
	if (i == 28) {
		return Neighbour(CLASSIC, 7.4, 7.4, 1.2, 3.75, vec4(0.62, 0.75, 2.85, 0.30), 2.0, vec3(0.0));
	}
	if (i == 29) {
		return Neighbour(CLASSIC, 5.2, 5.2, 1.0, 3.45, vec4(0.60, 0.80, 2.60, 0.26), 1.0, vec3(0.0));
	}
	if (i == 30) {
		return Neighbour(CLASSIC, 4.4, 4.4, 0.8, 4.05, vec4(0.52, 0.55, 2.90, 0.24), 1.0, vec3(0.0));
	}
	if (i == 31) {
		return Neighbour(LATTICE_WALL, 5.2, 5.2, 0.9, 3.30, vec4(1.28, 0.70, 2.95, 0.55), 1.0, vec3(0.0));
	}
	if (i == 32) {
		return Neighbour(CLASSIC, 7.6, 7.6, 1.4, 3.55, vec4(0.62, 0.70, 2.75, 0.30), 2.0, vec3(0.0));
	}
	if (i == 33) {
		return Neighbour(STREAMLINED, 5.4, 5.4, 1.0, 3.35, vec4(1.20, 0.95, 2.60, 0.34), 1.0, vec3(0.0));
	}
	if (i == 34) {
		return Neighbour(STREAMLINED, 5.2, 5.2, 1.0, 3.45, vec4(1.10, 0.95, 2.55, 0.26), 1.0, vec3(0.0));
	}
	if (i == 35) {
		return Neighbour(CLASSIC, 8.2, 19.4, 1.6, 4.10, vec4(0.80, 0.75, 3.20, 0.32), 1.0, vec3(0.0));
	}
	if (i == 36) {
		return Neighbour(CLASSIC, 5.2, 5.2, 1.0, 3.80, vec4(0.60, 0.70, 2.80, 0.26), 1.0, vec3(0.0));
	}
	return Neighbour(CLASSIC, 6.0, 6.0, 1.3, 5.00, vec4(0.70, 0.85, 3.60, 0.30), 1.0, vec3(0.0));
}

Neighbour neighbour_of(int which) {
	return neighbour_of_all(neighbour_row(which));
}

Coat neighbour_coat(int which, vec2 m, inout Relief relief) {
	int built = neighbour_of(which).built;
	return coat_of(built == PANES ? GRAIN_NONE : (built == STREAMLINED ? GRAIN_BOARDS : GRAIN_PAINT), neighbour_tone(which));
}

// `skin` is that coat with its grain.
Wall neighbour_wall(int which, vec2 m, float bay, float top, vec3 ray, vec3 outside, vec3 along, vec2 aa, float stain, bool front, vec3 skin, inout Relief relief) {
	Neighbour n = neighbour_of(which);
	float pixel = max(aa.x, aa.y);
	float s = float(which) + 90.0;
	vec3 r = vec3(dot(ray, along), ray.y, max(dot(ray, -outside), 0.08));
	vec2 slope = r.xy / r.z;
	vec3 cool = vec3(0.82, 0.92, 1.0);
	vec3 warm = vec3(1.0, 0.76, 0.48);
	Wall w;
	w.tone = skin * stain;
	w.glow = vec3(0.0);
	w.shine = n.built == PANES ? 0.35 : 0.85;
	w.metal = 0.0;
	float seen = 1.0 - smoothstep(0.04, 0.16, pixel);
	float blur = smoothstep(0.3, 1.0, pixel / bay * 2.0);
	bool foot = m.y < n.foot;
	float eaves = top - n.roof;
	float level = foot ? -1.0 : floor((m.y - n.foot) / n.storey);
	float wide = foot ? bay : bay / n.pair;
	float column = floor(m.x / wide);
	vec2 p = vec2(m.x - column * wide, foot ? m.y : m.y - n.foot - level * n.storey);
	vec2 room = vec2(column, level);
	// Whether the whole storey fits under the roof.
	float there = foot ? 1.0 : step(n.foot + (level + 1.0) * n.storey, eaves + 0.6);
	float middle = wide * 0.5;
	float edge = min(mod(m.x, bay), bay - mod(m.x, bay));
	float half_wide = min(n.window.x, middle - 0.18);
	vec2 low = vec2(middle - half_wide, n.window.y);
	vec2 high = vec2(middle + half_wide, n.window.z);
	float round_head = 0.0;
	if (foot && n.foot > 8.5) {
		// The bank stands on polished black.
		w.tone = vec3(0.022, 0.022, 0.023);
		w.shine = 0.22;
	} else if (n.order > 19.5 && m.y < n.foot * 0.55) {
		// And justice on rose granite.
		w.tone = vec3(0.300, 0.185, 0.142) * stain;
	}
	vec3 stone = w.tone;

	if (foot && !front && which < SECOND_NEIGHBOUR) {
		// Towards the neighbours it is only a wall.
		w.tone *= 0.9;
		return w;
	}
	if (n.built == CLASSIC) {
		if (foot) {
			// Long courses and round arches with the shops behind them.
			float groove = lines(m.y, 0.62, 0.028, pixel);
			stone *= 0.92 * (1.0 - 0.40 * groove);
			relief.height -= 0.03 * groove;
			half_wide = bay * 0.33;
			low = vec2(middle - half_wide, 0.0);
			high = vec2(middle + half_wide, n.foot - 1.5);
			round_head = 1.0;
			float ring = arched(p, low - vec2(0.24, 0.0), high + 0.24, 1.0, aa) - arched(p, low, high, 1.0, aa);
			stone = mix(stone, w.tone * 1.08, max(ring, 0.0));
			relief.height += 0.05 * max(ring, 0.0);
			stone = mix(stone, w.tone * 1.05, step(n.foot - 0.55, m.y));
		} else if (m.y < n.order) {
			// Pilasters as tall as the storeys between them.
			float pilaster = within(edge, bay * 0.13, pixel);
			float flute = lines(m.x, bay * 0.0433, 0.03, pixel) * seen;
			float between = 1.0 - pilaster;
			stone = mix(stone * 0.52, stone * 1.06 * (1.0 - 0.30 * flute), pilaster);
			relief.height += 0.10 * pilaster - 0.02 * flute * pilaster;
			float cap = pilaster * max(step(n.order - 1.0, m.y), step(m.y, n.foot + 0.7));
			stone *= 1.0 + 0.10 * cap;
			half_wide = bay * 0.31;
			low = vec2(middle - half_wide, 0.95);
			high = vec2(middle + half_wide, n.storey - 0.35);
			// A plate of iron with a frame before each slab.
			vec2 q = abs(vec2(p.x - middle, p.y - 0.45)) - vec2(half_wide - 0.12, 0.28);
			stone *= 1.0 - 0.35 * between * within(abs(max(q.x, q.y)), 0.03, pixel);
		} else {
			// Ashlar joints, a frame round each window and a stone above it.
			float joint = max(lines(m.y, 0.6, 0.008, pixel), lines(m.x + 0.4 * floor(m.y / 0.6), 1.3, 0.006, pixel) * seen);
			stone *= 1.0 - 0.18 * joint;
			float around = box(p, low - vec2(0.17, 0.10), high + vec2(0.17, 0.24), aa) * there;
			stone = mix(stone, w.tone * 1.10, around);
			relief.height += 0.05 * around;
			float sill = box(p, low - vec2(0.30, 0.26), vec2(high.x + 0.30, low.y - 0.08), aa) * there;
			stone = mix(stone, w.tone * 1.05, sill);
			relief.height += 0.08 * sill;
			// The plate under every window of the storeys in the middle.
			vec2 q = abs(vec2(p.x - middle, p.y - 0.20)) - vec2(half_wide, 0.20);
			stone *= 1.0 - 0.22 * within(abs(max(q.x, q.y)), 0.025, pixel) * step(1.0, level) * there;
			if (n.pair > 1.5) {
				float pier = within(edge, bay * 0.11, pixel);
				stone *= 1.0 + 0.06 * pier;
				relief.height += 0.06 * pier;
				// Low arches carved over the windows of every other storey.
				float arch = length(p - vec2(middle, high.y + 0.12)) - 0.42;
				float carved = within(arch, 0.0, pixel) * step(high.y + 0.12, p.y) * step(0.5, mod(level, 2.0)) * there;
				stone *= 1.0 - carved * (0.18 + 0.30 * seen * step(0.5, noise(p * 14.0)));
			}
		}
		if (m.y > eaves && n.roof > 4.0) {
			// A roof of slate almost as steep as the wall, with dormers.
			float seam = lines(m.x, 0.55, 0.02, pixel);
			vec3 slate = vec3(0.105, 0.112, 0.122) * (0.85 + 0.3 * noise(m * vec2(0.8, 2.0))) * (1.0 - 0.25 * seam);
			float up = m.y - eaves;
			float dormer = arched(vec2(p.x, up), vec2(middle - 0.85, 0.7), vec2(middle + 0.85, 4.3), 1.0, aa);
			stone = mix(up < 1.0 ? w.tone * 0.95 : slate, w.tone, dormer);
			relief.height += 0.12 * dormer;
			p = vec2(p.x, up);
			low = vec2(middle - 0.55, 1.3);
			high = vec2(middle + 0.55, 3.0);
			there = step(0.0, eaves);
			level = 99.0;
			room.y = 99.0;
		}
	} else if (n.built == STREAMLINED) {
		float every = bay * 4.0;
		float pier = within(min(mod(m.x, every), every - mod(m.x, every)), 0.42, pixel);
		if (foot) {
			// Glass from pier to pier under a canopy, and a band of windows over it.
			bool shops = m.y < 4.6;
			half_wide = bay * 0.47;
			// Where the street falls the glass goes down with it.
			low = vec2(middle - half_wide, shops ? -20.0 : 5.6);
			high = vec2(middle + half_wide, shops ? 4.0 : 7.4);
			stone *= shops ? 0.72 : 1.0;
			float canopy = within(abs(m.y - 4.4), 0.24, pixel);
			stone = mix(stone, vec3(0.40, 0.39, 0.37) * (0.75 + 0.35 * step(0.5, fract(m.x / 0.4))), canopy);
			relief.height += 0.2 * canopy;
		} else {
			// Smooth cement, streaked, with a rounded band under each row.
			float band = within(abs(p.y - low.y + 0.12), 0.07, pixel) + within(abs(p.y - high.y - 0.12), 0.07, pixel);
			stone *= 1.0 + 0.10 * band;
			relief.height += 0.04 * band;
			stone = mix(stone, w.tone * 1.08, pier);
			relief.height += 0.16 * pier;
			there *= 1.0 - pier;
		}
	} else if (n.built == LATTICE_WALL) {
		if (foot) {
			half_wide = bay * 0.46;
			low = vec2(middle - half_wide, 0.0);
			high = vec2(middle + half_wide, n.foot - 1.1);
		} else {
			// Slabs and posts that stand out, the sill between them.
			float frame = max(within(edge, 0.13, pixel), within(min(p.y, n.storey - p.y), 0.12, pixel));
			stone *= mix(0.78, 1.05, frame);
			relief.height += 0.10 * frame;
		}
	} else if (n.built == PANES) {
		if (foot) {
			stone *= 0.30;
			half_wide = bay * 0.47;
			low = vec2(middle - half_wide, 0.0);
			high = vec2(middle + half_wide, n.foot - 1.3);
		}
	}

	bool shop = foot;
	float hole = arched(p, low, high, round_head, aa) * there;
	vec2 q = p + slope * n.window.w * (shop ? 1.4 : 1.0);
	float pane = hole * arched(q, low, high, round_head, aa);
	float share = shop ? 1.0 : (hash(vec2(level, s)) < 0.25 ? 0.6 : 0.16);
	float lit = night * step(hash(room + s), share) * (shop ? 1.0 : 0.85);
	Wall glass = pane_of(ray, outside, q - vec2(low.x, 0.0), vec2(high.x - low.x, shop ? n.foot : n.storey), room, m.y, n.built == PANES ? n.cloth : vec3(0.2), n.built == PANES ? 0.45 : 0.0, lit, shop ? warm : mix(cool, warm, step(0.5, hash(room + 5.0))), !shop, blur);
	float bar;
	if (n.built == STREAMLINED) {
		bar = max(lines(q.x - low.x, 0.62, 0.022, pixel), within(abs(q.y - mix(max(low.y, 0.0), high.y, 0.5)), 0.02, pixel));
		bar = max(bar, shop ? within(abs(q.y), 0.04, pixel) : 0.0);
	} else if (n.built == LATTICE_WALL) {
		bar = max(within(abs(q.x - middle), 0.03, pixel), within(abs(q.y - 1.15), 0.035, pixel));
	} else if (shop) {
		bar = max(lines(q.x - low.x, (high.x - low.x) * 0.3334, 0.03, pixel), within(abs(q.y - 3.0), 0.05, pixel));
	} else if (n.built == CLASSIC) {
		bar = max(within(abs(q.x - middle), 0.035, pixel), lines(q.y - low.y, 0.62, 0.016, pixel) * seen);
	} else {
		bar = 0.0;
	}
	vec3 frames = n.built == LATTICE_WALL ? vec3(0.24, 0.24, 0.23) : (n.pair > 1.5 ? vec3(0.110, 0.045, 0.026) : vec3(0.045, 0.043, 0.040));
	if (n.built == PANES && !shop) {
		// Panes from floor to floor, one low and two narrow, held by pale tubes.
		float strip = p.y < n.window.y ? 0.45 : 1.0;
		glass.tone *= mix(0.72, 1.0, step(0.5, strip));
		glass.glow *= step(0.5, strip);
		float tube = within(edge, 0.085, pixel);
		float narrow = within(abs(p.x - bay * 0.24), 0.035, pixel);
		float across = max(within(abs(p.y - n.window.y), 0.06, pixel), within(min(p.y, n.storey - p.y), 0.07, pixel));
		float solid = max(max(tube, narrow * 0.8), across);
		solid = mix(solid, 0.24, blur);
		solid = max(solid, step(eaves, m.y));
		// Coolers hung from some of the windows.
		vec2 box_at = abs(p - vec2(bay * 0.62, n.window.y + 0.24)) - vec2(0.32, 0.22);
		float cooler = within(max(box_at.x, box_at.y), 0.0, pixel) * step(hash(room + 31.0), 0.13);
		w.tone = mix(glass.tone, stone, solid);
		w.tone = mix(w.tone, vec3(0.30, 0.295, 0.28) * (0.7 + 0.4 * step(0.5, fract(p.y / 0.06))), cooler);
		solid = max(solid, cooler);
		w.shine = mix(glass.shine, 0.40, solid);
		w.metal = glass.metal * (1.0 - solid);
		w.glow = glass.glow * (1.0 - solid);
		relief.height += 0.05 * tube;
		relief.lean *= solid;
		return w;
	}
	// Blinds, some down and some half way; curtains in the houses to live in.
	float drop = step(high.y - (high.y - low.y) * hash(room + 9.0), q.y) * step(hash(room + 2.0), 0.55) * float(!shop);
	glass.tone = mix(glass.tone, vec3(0.24, 0.23, 0.205), drop * 0.75);
	glass.glow *= mix(1.0, 0.45, drop);
	vec3 opening = mix(stone * (q.y > high.y ? 0.35 : 0.62), mix(glass.tone, frames, bar), pane);
	if (n.built == CLASSIC && n.cloth.r > 0.0 && !foot) {
		// Red awnings over most of the windows.
		float reach = low.y + (high.y - low.y) * 0.60;
		float cloth = hole * smoothstep(reach - aa.y, reach + aa.y, p.y) * step(hash(room + 21.0), 0.82);
		vec3 red = n.cloth * (0.75 + 0.45 * smoothstep(reach, high.y, p.y));
		red *= 1.0 - 0.35 * within(abs(p.y - reach - 0.10), 0.03, pixel);
		opening = mix(opening, red, cloth);
		pane *= 1.0 - cloth;
	}
	if (n.built == LATTICE_WALL && !foot) {
		vec2 box_at = abs(p - vec2(middle + 0.45, low.y + 0.22)) - vec2(0.32, 0.20);
		float cooler = within(max(box_at.x, box_at.y), 0.0, pixel) * step(hash(room + 31.0), 0.34) * there;
		opening = mix(opening, vec3(0.32, 0.315, 0.30) * (0.65 + 0.4 * step(0.5, fract(p.y / 0.06))), cooler);
		pane *= 1.0 - cooler;
	}
	w.tone = mix(stone, opening, hole);
	w.shine = mix(w.shine, mix(0.08, 0.5, bar), pane);
	relief.lean *= 1.0 - hole;
	w.glow = glass.glow * pane * (1.0 - bar);
	if (n.built == CLASSIC) {
		// The old ones are lit from their ledges after dark.
		float wash = 0.10 * exp(-max(m.y - n.foot, 0.0) * 0.16) + 0.07 * exp(-abs(m.y - n.order - 1.0) * 0.4);
		w.glow += stone * warm * night * wash * 4.0 * float(front) * (1.0 - hole);
	}
	return w;
}
