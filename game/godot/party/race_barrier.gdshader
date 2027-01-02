shader_type spatial;
render_mode cull_disabled;

varying flat vec2 signal_data;

void vertex() {
	signal_data = INSTANCE_CUSTOM.xy;
}

void fragment() {
	// MeshTools.panel reserva UV 1–2 para a tela. O ferro fica em zero.
	vec2 p = UV - vec2(1.5);
	vec2 pixel = fwidth(p);
	float aa = max(0.001, min(0.10, max(pixel.x, pixel.y) * 0.60));
	ALBEDO = vec3(0.082, 0.095, 0.11);
	ROUGHNESS = 0.44;
	METALLIC = 0.72;
	EMISSION = vec3(0.0);
	if (UV.x > 0.5) {
		// A trama some antes de virar moiré na tela dividida.
		vec2 diamond = vec2(p.x + p.y, p.x - p.y) * 30.0;
		vec2 cell = abs(fract(diamond) - 0.5);
		float detail = 1.0 - smoothstep(0.004, 0.017, pixel.x + pixel.y);
		float wire = mix(0.25, smoothstep(0.34, 0.48, max(cell.x, cell.y)), detail);
		ALBEDO = mix(vec3(0.006, 0.012, 0.013), vec3(0.075, 0.088, 0.092), wire);
		float turn = signal_data.x;
		vec2 q = abs(turn) < 0.5 ? vec2(-p.y, p.x) : vec2(p.x * turn, p.y);
		float edge = max(abs(q.x + 1.13 * abs(q.y) - 0.19) - 0.136, abs(q.y) - 0.34);
		float mark = 1.0 - smoothstep(-aa, aa, edge);
		// A onda percorre os módulos no sentido da curva sem apagar nenhuma seta.
		float phase = TIME * 5.0 - (signal_data.y + p.x) * turn * 1.65;
		float power = 1.48 + 0.48 * cos(phase);
		float glow = 0.20 * exp(-max(0.0, edge) * 16.0);
		if (FRONT_FACING) {
			EMISSION = vec3(0.012, 1.0, 0.36) * (mark * power * (1.0 - 0.48 * wire) + glow);
		}
	}
}
