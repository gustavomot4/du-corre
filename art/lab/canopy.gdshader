shader_type spatial;
render_mode cull_disabled, diffuse_lambert_wrap;

uniform sampler2D sprig : filter_linear_mipmap, repeat_disable;
uniform float wind_time = -1.;

void vertex() {
	float t = wind_time < 0. ? TIME : wind_time;
	vec3 p = MODEL_MATRIX[3].xyz;
	float gust = sin(t*1.32 + dot(p,vec3(.67,.32,.53)));
	float flick = sin(t*3.1 + dot(p,vec3(4.3,.2,3.7)));
	vec3 offset = vec3(.032,.005,.013)*gust + vec3(.012,.009,-.006)*flick*(1.-UV.y);
	// A mesma brisa em metros nos dois níveis, inclusive na passagem de sombra.
	VERTEX += transpose(MODEL_NORMAL_MATRIX)*offset;
}

void fragment() {
	vec4 leaf = texture(sprig,UV);
	ALPHA = leaf.a;
	ALPHA_SCISSOR_THRESHOLD = .43;
	ALBEDO = COLOR.rgb * leaf.r / max(leaf.a,.3);
	ROUGHNESS = .68;
	SPECULAR = .17;
	BACKLIGHT = ALBEDO * vec3(.34,.42,.12);
}
