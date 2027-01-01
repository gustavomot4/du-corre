// The walls of the sorts of ordinary building of typology_style.gdshaderinc: where the
// openings of a bay are, what is between them, and what lies over both. After
// `Opening` and `Coat`. What sticks out is in tools/osm-import/src/typology_dress.rs.

/// The opening of one bay on one floor. `level` is never the street floor under flats
/// and offices, which `opening_at` knows, and `last` is the highest.
Opening typed_opening(int typology, int variant, int column, int level, int last, float bay, float storey, bool front) {
	float s = float(variant) + 40.0 * float(typology);
	float luck = hash(vec2(float(column) + 0.5, s + 3.0));
	float middle = bay * 0.5;
	Opening o = Opening(vec2(middle - 0.75, 0.95), vec2(middle + 0.75, 2.25), 0.16, SLIDING, 0.0);
	bool ground = level == 0 && front;
	if (typology == T_GABLE) {
		o.type = variant % 2 == 0 ? SHUTTERS : SLIDING;
		o.low.x = middle - 0.62;
		o.high.x = middle + 0.62;
		if (ground && column == 0) {
			o = Opening(vec2(middle - 0.46, 0.0), vec2(middle + 0.46, 2.15), 0.14, DOOR, 0.0);
		} else if (ground && column == 1 && bay > 2.6 && variant % 3 != 0) {
			o = Opening(vec2(0.25, 0.0), vec2(bay - 0.25, 2.3), 0.12, GARAGE, 0.0);
		}
	} else if (typology == T_ROW) {
		o.low = vec2(middle - 0.55, 0.95);
		o.high = vec2(middle + 0.55, 2.2);
		o.type = (variant + column / 2) % 3 == 0 ? SHUTTERS : SLIDING;
		if (ground && column % 2 == 0) {
			o = Opening(vec2(middle - 0.45, 0.0), vec2(middle + 0.45, 2.15), 0.18, DOOR, 0.0);
		}
	} else if (typology == T_PALACETE) {
		o = Opening(vec2(middle - 0.46, 0.80), vec2(middle + 0.46, 2.62), 0.20, variant % 3 == 0 ? SLIDING : SHUTTERS, variant % 2 == 0 ? 0.46 : 0.18);
		if (ground && column == 0) {
			o.type = DOOR;
			o.low = vec2(middle - 0.62, 0.0);
			o.high = vec2(middle + 0.62, 2.62);
		}
	} else if (typology == T_SELF_BUILT) {
		o.low = vec2(middle - 0.60, 1.05);
		o.high = vec2(middle + 0.60, 2.1);
		if (ground && column == 0) {
			o = Opening(vec2(middle - 0.42, 0.0), vec2(middle + 0.42, 2.1), 0.12, DOOR, 0.0);
		} else if (ground && column % 3 == 1 && bay > 2.6) {
			o = Opening(vec2(0.28, 0.0), vec2(bay - 0.28, 2.35), 0.10, GARAGE, 0.0);
		} else if (luck < 0.24) {
			o.high = o.low;
		}
	} else if (typology == T_MODERN) {
		if (ground && column == 0) {
			o = Opening(vec2(0.10, 0.0), vec2(bay - 0.10, 2.45), 0.30, GARAGE, 0.0);
		} else if (hash(vec2(float(column + level * 7), s)) < 0.34) {
			o.high = o.low;
		} else {
			o = Opening(vec2(0.12, 0.10), vec2(bay - 0.12, 2.50), 0.35, CURTAIN_WALL, 0.0);
		}
	} else if (typology == T_SEVENTIES) {
		o.type = variant % 3 == 0 ? SLIDING : SHUTTERS;
		if (ground) {
			// The arches of a porch, with the front room in the shade.
			o = Opening(vec2(0.24, column % 2 == 0 ? 0.0 : 0.75), vec2(bay - 0.24, 2.45), 0.95, PORCH, 0.62);
		}
	} else if (typology == T_DECO) {
		o = Opening(vec2(0.42, 1.05), vec2(bay - 0.42, 2.35), 0.14, SMALL_PANES, 0.0);
	} else if (typology == T_ECLECTIC) {
		o = Opening(vec2(middle - 0.50, 0.92), vec2(middle + 0.50, 2.86), 0.24, variant % 4 == 0 ? SLIDING : SHUTTERS, variant % 3 == 0 ? 0.0 : 0.50);
		if (ground) {
			o.low.y = 0.0;
			o.type = DOOR;
		}
	} else if (typology == T_CLAD) {
		o.high = o.low;
		if (ground) {
			o = Opening(vec2(0.2, 0.0), vec2(bay - 0.2, 2.75), 0.12, GARAGE, 0.0);
		}
	} else if (typology == T_STEEL) {
		o = Opening(vec2(0.07, ground ? 0.06 : 0.92), vec2(bay - 0.07, storey - 0.30), 0.12, SMALL_PANES, 0.0);
	} else if (typology == T_BRICKWORKS) {
		o = Opening(vec2(0.55, 1.05), vec2(bay - 0.55, 2.75), 0.22, SMALL_PANES, variant % 2 == 0 ? 0.40 : 0.0);
		if (ground && column % 5 == 2) {
			o = Opening(vec2(0.55, 0.0), vec2(bay - 0.55, 2.9), 0.25, GARAGE, 0.45);
		}
	} else if (typology == T_SHED) {
		o.high = o.low;
		if (ground && (column % 3 == 1 || luck < 0.2)) {
			o = Opening(vec2(0.35, 0.0), vec2(bay - 0.35, 2.95), 0.10, GARAGE, 0.0);
		} else if (level == last) {
			o = Opening(vec2(-0.1, 2.05), vec2(bay + 0.1, 2.85), 0.05, RIBBON, 0.0);
		}
	} else if (typology == T_WALK_UP) {
		if (front && column % 8 == 0) {
			o = Opening(vec2(middle - 0.85, 0.0), vec2(middle + 0.85, storey), 0.10, BREEZE_BLOCKS, 0.0);
		} else if (column % 4 == 3) {
			o.low = vec2(middle - 0.35, 1.5);
			o.high = vec2(middle + 0.35, 2.25);
		}
	} else if (typology == T_RIBBED) {
		o = Opening(vec2(middle - 0.62, 0.72), vec2(middle + 0.62, 2.42), 0.22, SLIDING, 0.0);
	} else if (typology == T_BAND) {
		o = Opening(vec2(-0.1, 1.02), vec2(bay + 0.1, 2.72), 0.10, RIBBON, 0.0);
	} else if (typology == T_NEOCLASSIC) {
		o = Opening(vec2(middle - 0.72, 0.70), vec2(middle + 0.72, 2.40), 0.18, SLIDING, level == last ? 0.5 : 0.0);
	} else if (typology == T_VERANDA) {
		o = Opening(vec2(middle - 0.62, 1.0), vec2(middle + 0.62, 2.35), 0.12, SLIDING, 0.0);
	} else if (typology == T_STUDIO) {
		// No two floors have them in the same place.
		float shift = (hash(vec2(float(level) + 7.0, float(column / 2) + s)) - 0.5) * (bay - 1.65);
		float half_wide = level % 2 == 0 ? 0.72 : 0.58;
		o = Opening(vec2(middle + shift - half_wide, 0.12), vec2(middle + shift + half_wide, 2.62), 0.14, CURTAIN_WALL, 0.0);
	} else if (typology == T_SHAFTED) {
		bool forward = column % 4 == 1 || column % 4 == 2;
		o.low = vec2(middle - (forward ? 1.05 : 0.42), forward ? 0.85 : 1.35);
		o.high = vec2(middle + (forward ? 1.05 : 0.42), 2.35);
	} else if (typology == T_HOUSING) {
		o.low = vec2(middle - 0.62, 1.05);
		o.high = vec2(middle + 0.62, 2.15);
		if (front && column % 6 == 3) {
			o = Opening(vec2(0.35, 0.35), vec2(bay - 0.35, storey - 0.35), 0.10, BREEZE_BLOCKS, 0.0);
		} else if (column % 6 == 4 || column % 6 == 2) {
			o.low = vec2(middle - 0.32, 1.45);
			o.high = vec2(middle + 0.32, 2.15);
		}
	} else if (typology == T_MIRROR) {
		o = Opening(vec2(0.02, 0.0), vec2(bay - 0.02, storey), 0.02, CURTAIN_WALL, 0.0);
		if (variant % 4 > 1 && column % 9 == 0) {
			// Shafts of granite between the mirrors.
			o.high = o.low;
		}
	} else if (typology == T_FINNED) {
		o = Opening(vec2(0.02, 0.0), vec2(bay - 0.02, storey - 0.35), 0.05, CURTAIN_WALL, 0.0);
	} else if (typology == T_BRISE) {
		o = Opening(vec2(0.10, 0.16), vec2(bay - 0.10, storey - 0.16), 0.75, CURTAIN_WALL, 0.0);
	} else {
		o = Opening(vec2(0.18, 0.0), vec2(bay - 0.18, storey - 0.32), 1.1, PARKED, 0.0);
	}
	if (front && typed_balcony(typology, variant, column)) {
		o = Opening(vec2(bay * 0.08, 0.05), vec2(bay * 0.92, typology == T_VERANDA ? 2.7 : 2.4), 0.12, BALCONY_DOOR, typology == T_NEOCLASSIC && variant % 2 == 0 ? 0.35 : 0.0);
	}
	return o;
}

/// The wall between the openings. As `wall_look`.
Coat typed_coat(int typology, int variant, vec2 m, vec2 p, float bay, float storey, int column, int level, Opening o, float pixel, inout Relief relief) {
	vec3 tone = typed_wall(typology, variant);
	vec3 pale = typed_trim(typology, variant);
	float s = float(variant) + 40.0 * float(typology);
	float edge = min(p.x, bay - p.x);
	float there = step(0.01, o.high.x - o.low.x) * step(0.01, o.high.y - o.low.y);
	float around = there * box(p, o.low - vec2(0.13, 0.12), o.high + vec2(0.13, 0.16), vec2(pixel));
	float damp = hash(vec2(s, 33.0)) * 0.34 - 0.10;
	Coat coat;
	if (level < 0) {
		// The plinth of the tall ones.
		if (typology == T_WALK_UP || typology == T_BAND || typology == T_STUDIO || typology == T_VERANDA) {
			return tiled(typology == T_BAND ? vivid_tone(variant) * 0.8 : mix(tone, vec3(0.10, 0.09, 0.08), 0.65), 0.1);
		}
		if (typology == T_HOUSING) {
			return rendered(pale * 0.9, false, 0.18);
		}
		if (typology == T_SHAFTED || typology == T_BRISE || typology == T_CAR_PARK) {
			return coat_of(GRAIN_BOARDS, BARE_CONCRETE);
		}
		vec3 stone = typology == T_NEOCLASSIC ? tone * 0.72 : vec3(0.135, 0.120, 0.112);
		vec2 slab = typology == T_NEOCLASSIC ? vec2(1.2, 0.45) : vec2(0.9, 0.6);
		stone *= 0.88 + 0.24 * hash(floor(m / slab) + s);
		float joint = max(lines(m.x, slab.x, 0.005, pixel), lines(m.y, slab.y, 0.009, pixel));
		relief.height -= 0.006 * joint;
		return coat_of(GRAIN_GRANITE, stone * (1.0 - 0.4 * joint));
	}
	if (typology == T_GABLE) {
		if (m.y < 0.75) {
			return tiled(vec3(0.150, 0.085, 0.060), 0.2);
		}
		relief.height += 0.025 * around;
		return rendered(mix(tone, pale, around), variant % 4 == 0, damp * (1.0 - around));
	}
	if (typology == T_ROW) {
		// Each pair of bays is someone else's house.
		int home = column / 2;
		float mine = hash(vec2(float(home), s + 5.0));
		vec3 paint_tone = plaster_tone(int(mine * 157.0));
		float seam = (column % 2 == 0 ? bay - p.x : p.x);
		seam = column % 2 == 0 ? p.x : bay - p.x;
		float party = within(seam, 0.05, pixel);
		relief.height -= 0.02 * party;
		if (m.y < 0.9 && mine > 0.55) {
			return tiled(mix(paint_tone, vivid_tone(int(mine * 71.0)), 0.6), 0.15);
		}
		relief.height += 0.02 * around;
		return rendered(mix(paint_tone, mine < 0.3 ? paint_tone * 0.5 : pale, around) * (1.0 - 0.5 * party), mine > 0.8, (hash(vec2(float(home), 9.0)) * 0.36 - 0.12) * (1.0 - around));
	}
	if (typology == T_PALACETE || typology == T_ECLECTIC) {
		// Stucco: pilasters at the bays, frames with a keystone, courses below.
		vec2 above = p - vec2(bay * 0.5, o.high.y);
		float frame = around * (1.0 - step(o.arch, 0.01) * 0.0);
		float key = there * within(abs(above.x), 0.10, pixel) * step(-0.05, above.y) * step(above.y, 0.30);
		float pilaster = within(edge, typology == T_ECLECTIC ? 0.14 : 0.10, pixel) * step(0.5, float(typology == T_ECLECTIC || variant % 4 < 2));
		float white = max(max(frame, key), pilaster);
		vec3 color = mix(tone, pale, white);
		if (level == 0 && variant % 3 != 1) {
			float groove = lines(m.y, 0.42, 0.018, pixel) * (1.0 - frame);
			color *= 1.0 - 0.35 * groove;
			relief.height -= 0.02 * groove;
		}
		relief.height += 0.035 * white;
		return rendered(color, false, damp * (1.0 - white));
	}
	if (typology == T_SELF_BUILT) {
		// Painted where the family got to; above it the bricks wait, between the
		// columns and the slab of the frame.
		bool done = level == 0 ? variant % 5 != 0 : variant % 7 == 0;
		if (done) {
			vec3 paint_tone = variant % 2 == 0 ? mix(vivid_tone(variant / 2), vec3(0.40, 0.38, 0.34), 0.45) : plaster_tone(variant);
			return rendered(paint_tone * (m.y < 0.6 ? 0.6 : 1.0), variant % 3 == 0, 0.08);
		}
		if (variant % 5 == 3 && level > 0) {
			return rendered(vec3(0.225, 0.215, 0.198), true, 0.02);
		}
		float frame = max(within(edge, 0.11, pixel), within(p.y, 0.24, pixel));
		frame = max(frame, there * within(abs(p.y - o.high.y - 0.08), 0.08, pixel) * step(o.low.x - 0.15, p.x) * step(p.x, o.high.x + 0.15));
		relief.height += 0.02 * frame;
		coat = coat_of(frame > 0.5 ? GRAIN_CEMENT : (variant % 3 == 1 ? GRAIN_BLOCK : GRAIN_BRICK), frame > 0.5 ? vec3(0.235, 0.226, 0.206) : (variant % 3 == 1 ? vec3(0.250, 0.243, 0.228) : tone));
		coat.bumps = 1.6;
		return coat;
	}
	if (typology == T_MODERN) {
		float blank = 1.0 - there;
		if (blank > 0.5 && variant % 2 == 0) {
			// Slats of wood, or courses of stone.
			if (variant % 4 == 0) {
				float gap = lines(p.x, 0.12, 0.012, pixel);
				relief.height -= 0.012 * gap;
				coat = coat_of(GRAIN_NONE, vec3(0.185, 0.100, 0.052) * (0.8 + 0.35 * hash(vec2(floor(p.x / 0.12), s))) * (1.0 - 0.7 * gap));
				coat.shine = 0.6;
				return coat;
			}
			vec2 piece = vec2(0.55, 0.12);
			vec2 id = floor(m / piece + vec2(0.5 * mod(floor(m.y / piece.y), 2.0), 0.0));
			relief.height -= 0.012 * lines(m.y, piece.y, 0.006, pixel);
			return coat_of(GRAIN_GRANITE, vec3(0.235, 0.205, 0.165) * (0.65 + 0.6 * hash(id)));
		}
		return variant % 4 == 1 ? coat_of(GRAIN_BOARDS, tone) : rendered(tone, false, 0.0);
	}
	if (typology == T_SEVENTIES) {
		if (level == 0 && variant % 3 != 2) {
			// Slabs of pink and grey stone, laid like a broken plate.
			vec2 q = m / 0.42 + 0.35 * vec2(noise(m * 1.7 + s), noise(m * 1.7 + 30.0));
			vec2 id = floor(q);
			vec2 f = abs(fract(q) - 0.5);
			float joint = within(0.5 - max(f.x, f.y), 0.03, pixel * 2.4);
			relief.height -= 0.012 * joint;
			coat = rendered(mix(vec3(0.235, 0.190, 0.155), vec3(0.165, 0.160, 0.155), hash(id + s)) * (0.8 + 0.4 * hash(id)) * (1.0 - 0.35 * joint), false, 0.0);
			coat.bumps = 2.0;
			return coat;
		}
		relief.height += 0.02 * around;
		return rendered(mix(tone, variant % 2 == 0 ? pale : tone * 0.55, around), true, damp * (1.0 - around));
	}
	if (typology == T_DECO) {
		// Three lines run from corner to corner at the height of the windows.
		float speed = 0.0;
		for (int k = 0; k < 3; k++) {
			speed = max(speed, within(abs(p.y - 2.52 - 0.13 * float(k)), 0.028, pixel));
		}
		float side = within(edge, 0.09, pixel) * float(variant % 2);
		vec3 accent = variant % 4 < 2 ? pale : vivid_tone(variant / 4);
		float mark = max(max(speed, side), around);
		relief.height += 0.02 * mark;
		return rendered(mix(tone, accent, mark), variant % 3 == 0, damp * (1.0 - mark));
	}
	if (typology == T_CLAD) {
		return rendered(tone * 0.9, false, damp);
	}
	if (typology == T_STEEL) {
		if (variant % 4 == 1) {
			float gap = lines(p.y, 0.14, 0.008, pixel);
			relief.height -= 0.010 * gap;
			coat = coat_of(GRAIN_NONE, tone * (0.75 + 0.45 * hash(vec2(floor(p.y / 0.14), floor(m.x / 1.8) + s))) * (1.0 - 0.6 * gap));
			coat.shine = 0.6;
			return coat;
		}
		if (variant % 4 == 0) {
			coat = coat_of(GRAIN_NONE, tone);
			coat.shine = 0.45;
			return coat;
		}
		return coat_of(variant % 4 == 2 ? GRAIN_BOARDS : GRAIN_BRICK, tone);
	}
	if (typology == T_BRICKWORKS) {
		float pier = max(within(edge, 0.26, pixel), step(storey - 0.20, p.y));
		float lintel = around * step(o.high.y - o.arch, p.y);
		relief.height += 0.04 * pier;
		return coat_of(GRAIN_BRICK, tone * (1.0 + 0.10 * pier) * (1.0 + 0.45 * lintel));
	}
	if (typology == T_SHED) {
		if (m.y < 1.1) {
			return coat_of(GRAIN_BLOCK, vec3(0.245, 0.238, 0.225));
		}
		float rib = fract(m.x / 0.25);
		float seen = 1.0 - smoothstep(0.03, 0.10, pixel);
		relief.lean.x += (step(0.5, rib) * step(rib, 0.62) - step(0.88, rib)) * 0.7 * seen;
		coat = coat_of(GRAIN_NONE, tone * mix(0.9, 0.72 + 0.32 * smoothstep(0.5, 0.62, rib), seen) * (0.8 + 0.3 * noise(m * vec2(0.6, 0.15) + s)));
		coat.shine = 0.5;
		return coat;
	}
	if (typology == T_WALK_UP) {
		// One colour of tile under the windows and another round them.
		float under = there * step(p.y, o.low.y) * step(o.low.x - 0.1, p.x) * step(p.x, o.high.x + 0.1);
		if (variant % 3 == 1) {
			relief.height += 0.02 * within(p.y, 0.14, pixel);
			return rendered(mix(tone, pale, max(within(p.y, 0.14, pixel), around * 0.5)), true, damp);
		}
		return tiled(mix(tone, variant % 2 == 0 ? vivid_tone(variant / 2) : tone * 0.55, under), variant % 4 == 0 ? 0.1 : 0.05);
	}
	if (typology == T_RIBBED) {
		// Stone dust, with a panel under each window.
		float panel = box(p, vec2(o.low.x, 0.10), vec2(o.high.x, 0.62), vec2(pixel));
		float zig = panel * step(0.5, fract((abs(fract(p.x / 0.44) - 0.5) * 0.9 + p.y) / 0.18)) * float(variant % 2) * (1.0 - smoothstep(0.03, 0.10, pixel));
		relief.height += 0.02 * zig - 0.02 * panel;
		return rendered(tone * (1.0 - 0.14 * panel + 0.20 * zig), true, 0.0);
	}
	if (typology == T_BAND) {
		vec3 accent = vivid_tone(variant);
		float band = step(p.y, o.low.y);
		if (variant % 4 == 3) {
			// A pattern of two tiles, as they laid them then.
			vec2 q = floor(m / 0.3);
			band *= mix(1.0, 0.25 + 0.75 * mod(q.x + q.y, 2.0), 1.0 - smoothstep(0.08, 0.3, pixel));
		}
		return tiled(mix(tone, accent, band), 0.05);
	}
	if (typology == T_NEOCLASSIC) {
		vec3 color = mix(tone, pale, around);
		float corner = within(edge, 0.16, pixel) * step(0.5, float(column % 4 == 2));
		if (level < 2) {
			float groove = lines(m.y, 0.5, 0.02, pixel) * (1.0 - around);
			color *= 1.0 - 0.3 * groove;
			relief.height -= 0.02 * groove;
		}
		relief.height += 0.03 * max(around, corner);
		return rendered(mix(color, pale, corner), false, 0.0);
	}
	if (typology == T_VERANDA) {
		// The column with the kitchens goes up in stone or wood.
		if (column % 4 == 3) {
			vec3 accent = variant % 3 == 0 ? vec3(0.205, 0.125, 0.075) : (variant % 3 == 1 ? vec3(0.125, 0.122, 0.120) : vec3(0.260, 0.225, 0.180));
			float joint = lines(m.y, 0.6, 0.008, pixel);
			relief.height -= 0.006 * joint;
			return coat_of(variant % 3 == 1 ? GRAIN_GRANITE : GRAIN_PAINT, accent * (0.88 + 0.24 * hash(vec2(floor(m.y / 0.6), float(column)))) * (1.0 - 0.3 * joint));
		}
		return rendered(tone, variant % 2 == 0, 0.0);
	}
	if (typology == T_STUDIO) {
		float beside = there * step(o.low.y, p.y) * step(p.y, o.high.y) * step(o.high.x, p.x) * step(p.x, o.high.x + 0.55);
		float slabs = within(p.y, 0.10, pixel) * float(variant % 2);
		vec3 leaf = variant % 4 < 2 ? vec3(0.215, 0.122, 0.064) : typed_trim(typology, variant);
		relief.height += 0.015 * slabs;
		coat = rendered(mix(mix(tone, leaf * (0.9 + 0.2 * step(0.5, fract(p.x / 0.11))), beside), vec3(0.09), slabs), false, 0.0);
		return coat;
	}
	if (typology == T_SHAFTED) {
		if (column % 4 == 1 || column % 4 == 2) {
			float slab = within(p.y, 0.16, pixel);
			relief.height += 0.015 * slab;
			return rendered(mix(pale, pale * 0.72, slab), true, damp * 0.5);
		}
		return coat_of(GRAIN_BRICK, tone);
	}
	if (typology == T_HOUSING) {
		// One block of columns painted from the ground to the roof, and the joints of
		// the blocks under the paint.
		float stripe = step(0.5, float(column % 6 == 2 || column % 6 == 4 || column % 6 == 3));
		float joint = within(p.y, 0.05, pixel);
		relief.height -= 0.008 * joint;
		return rendered(mix(tone, pale, stripe) * (1.0 - 0.25 * joint), false, damp + 0.08);
	}
	if (typology == T_MIRROR) {
		float joint = max(lines(m.x, bay * 0.5, 0.005, pixel), lines(m.y, storey * 0.5, 0.005, pixel));
		return coat_of(GRAIN_GRANITE, tone * (1.0 - 0.35 * joint));
	}
	if (typology == T_FINNED) {
		coat = coat_of(GRAIN_NONE, tone);
		coat.shine = 0.4;
		return coat;
	}
	return coat_of(typology == T_BRISE && variant % 2 == 1 ? GRAIN_PAINT : GRAIN_BOARDS, tone);
}

/// Aluminium, bronze, iron or white paint, the same in the whole building.
vec3 typed_frames(int typology, int variant) {
	if (typology == T_STEEL || typology == T_STUDIO || typology == T_MODERN || typology == T_FINNED || typology == T_MIRROR) {
		return vec3(0.022);
	}
	if (typology == T_VERANDA || typology == T_SHAFTED) {
		return variant % 2 == 0 ? vec3(0.030) : vec3(0.095, 0.062, 0.035);
	}
	if (typology == T_BRICKWORKS || typology == T_DECO) {
		return variant % 2 == 0 ? vec3(0.030, 0.050, 0.042) : vec3(0.110, 0.045, 0.030);
	}
	if (typology == T_BRISE || typology == T_BAND || typology == T_SELF_BUILT || typology == T_HOUSING) {
		return vec3(0.240, 0.245, 0.250);
	}
	return vec3(0.420, 0.415, 0.395);
}

vec3 typed_shutters_leaves(int i) {
	vec3 found = vec3(0.050, 0.115, 0.080);
	found = i == 1 ? vec3(0.125, 0.068, 0.038) : found;
	found = i == 2 ? vec3(0.060, 0.110, 0.180) : found;
	found = i == 3 ? vec3(0.400, 0.390, 0.365) : found;
	found = i == 4 ? vec3(0.150, 0.050, 0.035) : found;
	found = i == 5 ? vec3(0.110, 0.165, 0.155) : found;
	return found;
}

/// Of the leaves of its shutters.
vec3 typed_shutters(int variant) {
	return typed_shutters_leaves((variant / 2) % 6);
}

vec3 typed_glass_coats(int i) {
	vec3 found = vec3(0.170, 0.260, 0.340);
	found = i == 1 ? vec3(0.300, 0.215, 0.125) : found;
	found = i == 2 ? vec3(0.150, 0.255, 0.225) : found;
	found = i == 3 ? vec3(0.160, 0.165, 0.178) : found;
	return found;
}

/// What coats the glass, and how much of a mirror it is.
vec4 typed_glass(int typology, int variant) {
	if (typology == T_MIRROR) {
		return vec4(typed_glass_coats(variant % 4), 0.88);
	}
	if (typology == T_FINNED) {
		return vec4(variant % 2 == 0 ? vec3(0.170, 0.225, 0.250) : vec3(0.185, 0.215, 0.200), 0.62);
	}
	return vec4(vec3(0.16, 0.17, 0.18), typology == T_BRISE ? 0.25 : 0.10);
}

vec3 parked_floor_cars(int i) {
	vec3 found = vec3(0.330);
	found = i == 1 ? vec3(0.030) : found;
	found = i == 2 ? vec3(0.420, 0.415, 0.400) : found;
	found = i == 3 ? vec3(0.230, 0.022, 0.018) : found;
	found = i == 4 ? vec3(0.110, 0.115, 0.120) : found;
	found = i == 5 ? vec3(0.035, 0.060, 0.120) : found;
	return found;
}

/// Behind the edge of a floor of a car park: tubes on the ceiling, and roofs of cars.
/// The light in a.
vec4 parked_floor(vec2 q, float bay, float storey, vec2 room, vec3 r, float pixel) {
	float luck = hash(room * vec2(1.0, 7.3) + 5.0);
	float in_there = clamp(0.35 + 0.3 * r.y, 0.1, 0.6);
	vec3 tone = vec3(0.055, 0.053, 0.050) * (0.6 + in_there);
	float light = 0.10;
	if (q.y > storey - 0.75) {
		float tube = within(abs(q.y - storey + 0.52), 0.035, pixel) * step(abs(q.x - bay * 0.5), 0.62);
		light = 0.14 + 2.6 * tube * step(0.2, fract(luck * 9.0));
		tone = mix(tone, vec3(0.45), tube);
	} else if (luck < 0.72) {
		// Seen from the back or the side, above the edge of the slab.
		vec2 c = (q - vec2(bay * (0.42 + 0.16 * fract(luck * 5.0)), 0.95)) / vec2(0.95, 0.52);
		float body = 1.0 - smoothstep(0.92, 1.0, pow(abs(c.x), 4.0) + pow(max(c.y, 0.0), 2.4));
		float glass = body * step(0.12, c.y) * step(abs(c.x), 0.78) * step(c.y, 0.82);
		tone = mix(tone, mix(parked_floor_cars(int(luck * 53.0) % 6) * 0.7, vec3(0.012), glass), body);
		light = mix(light, 0.30, body);
	}
	return vec4(tone, light);
}

/// What lies over wall and windows alike: fins, and lamps that light the front.
void typed_finish(int typology, int variant, vec2 m, vec2 p, vec3 r, float bay, float storey, int column, int level, int last, float pixel, bool front, inout vec3 wall, inout vec3 glow, inout float shine, inout float metal) {
	if (typology == T_FINNED) {
		// Blades that stand a hand out of the glass: from the side they close it.
		const float DEEP = 0.36;
		float gap = bay * 0.5;
		float lean = clamp(r.x / r.z * DEEP, -gap * 0.94, gap * 0.94);
		float from = m.x / gap;
		float to = (m.x - lean) / gap;
		float near = abs(floor(from) - floor(to)) > 0.5 ? 1.0 : 0.0;
		float rim = within(abs(fract(to + 0.5) - 0.5) * gap, 0.028, pixel);
		float cover = mix(max(near, rim), abs(lean) / gap + 0.05, smoothstep(gap * 0.12, gap * 0.45, pixel));
		vec3 blade = typed_wall(typology, variant) * (lean > 0.0 ? 0.80 : 1.02) * mix(0.9, 1.1, rim);
		vec3 lamp = variant % 4 == 0 ? vec3(0.30, 0.55, 1.0) : (variant % 4 == 1 ? vec3(1.0, 0.55, 0.22) : vec3(0.75, 0.88, 1.0));
		// A line of light goes up behind each second one.
		float lit = front && variant % 3 == 0 ? night : 0.0;
		wall = mix(wall, blade, cover);
		glow = mix(glow, lamp * lit * 0.05, cover);
		glow += lamp * lit * 0.5 * exp(-pow(min(fract(from * 0.5), 1.0 - fract(from * 0.5)) * gap * 2.0 / (0.05 + pixel), 2.0)) * 0.05 / (0.05 + pixel);
		shine = mix(shine, 0.42, cover);
		metal *= 1.0 - cover;
	} else if (typology == T_NEOCLASSIC && front) {
		// Lamps at the foot of the pilasters.
		float to_line = min(p.x, bay - p.x);
		float up = max(m.y - GROUND_FLOOR, 0.0);
		float cone = exp(-pow(to_line / (0.16 + 0.05 * up), 2.0)) * exp(-up * 0.16) * step(GROUND_FLOOR, m.y) * float(column % 4 >= 2);
		glow += wall * vec3(1.0, 0.72, 0.40) * cone * 2.2 * night;
		// And a line that washes the last floors.
		glow += wall * vec3(1.0, 0.75, 0.45) * night * 0.55 * float(level >= last - 1);
	} else if (typology == T_DECO && front && variant % 3 != 1) {
		// The middle one of the three lines is a tube of neon.
		vec3 lamp = variant % 2 == 0 ? vec3(1.0, 0.16, 0.34) : vec3(0.14, 0.72, 1.0);
		float far_off = abs(p.y - 2.65);
		float on = night * float(level == last);
		glow += lamp * on * (within(far_off, 0.020, pixel) * 2.4 + 0.16 * exp(-far_off * 6.0));
	} else if (typology == T_MIRROR && front && level >= last && variant % 3 == 0) {
		glow += vec3(0.75, 0.88, 1.0) * night * within(abs(p.y - storey + 0.08), 0.05, pixel) * 2.0;
	} else if (typology == T_RIBBED && front && variant % 4 == 1) {
		float up = max(m.y - GROUND_FLOOR, 0.0);
		glow += wall * vec3(1.0, 0.80, 0.52) * night * 0.9 * exp(-up * 0.22) * step(GROUND_FLOOR, m.y);
	}
}
