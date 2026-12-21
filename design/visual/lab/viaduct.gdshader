shader_type spatial;
uniform sampler2D plaster : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
varying vec3 pos;
void vertex(){
	pos=(MODEL_MATRIX*vec4(VERTEX,1.)).xyz;
}
float hash(float n){
	return fract(sin(n*15.631)*1763.109);
}
// Mural da empena. Quatro planos de tinta, caixas de elevador e a curva do viaduto.
void fragment(){
	vec2 p=vec2(pos.x+17.32,pos.y-.13);
	float px=max(length(dFdx(p)),length(dFdy(p)));
	vec3 grain=texture(plaster,p*.42).rgb;
	float chips=texture(plaster,p*.102).r;
	p+=.025*(grain.rg-.2);
	vec3 dark=vec3(.024,.058,.065);
	vec3 ochre=vec3(.77,.333,.089);
	vec3 sand=vec3(.72,.602,.389);
	vec3 pigment=mix(vec3(.034,.17,.193),vec3(.30,.42,.37),smoothstep(.6,4.,p.y));
	float sun=length((p-vec2(-1.44,2.36)));
	pigment=mix(pigment,ochre,1.-smoothstep(1.15,1.15+px,sun));
	for (int row=0;row<3;row++){
		float depth=float(row);
		float step_m=.24+.115*depth;
		float x=p.x/step_m+depth*26.1;
		float k=hash(floor(x));
		float height=.81+(1.89-.29*depth)*k+.45-.43*depth;
		if(abs(fract(x)-.5)<.20)height+=.11;
		if(k>.88&&abs(fract(x)-.5)<.019)height+=.42;
		if(p.y<height){
			pigment=mix(vec3(.22,.35,.30),dark,.39*depth);
			float strip=fract(p.y*(9.-1.3*depth));
			if(strip<.38 && fract(x)<.64 && fract(x)>.18 && hash(floor(p.y*7.)+floor(x))>.69)
				pigment=mix(pigment,sand,.64);
		}
	}
	float curve=.85+.54*sin(.62*p.x-.34)+.042*p.x;
	float upper=p.y-curve;
	if(upper<0. && fract(p.x/1.8)<.137) pigment=dark;
	if(upper>-.072 && upper<.43) pigment=dark;
	if(upper>.13 && upper<.32) pigment=ochre;
	if(upper>.34 && upper<.4) pigment=sand;
	if(upper>.41 && upper<.56 && fract(p.x*7.)<.19) pigment=dark;
	if(upper>.55 && upper<.57) pigment=dark;
	float fade=smoothstep(.46,.76,grain.r+chips*.6)+.4*(1.-smoothstep(.0,.4,p.y));
	float run=texture(plaster,p*vec2(1.63,.062)).r;
	ALBEDO=mix(pigment,vec3(.43,.404,.31),clamp(fade,.0,.85))*(.66+grain*1.16)*(.76+.66*run);
	ROUGHNESS=.83;
}
