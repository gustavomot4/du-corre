shader_type spatial;

uniform vec3 pigment : source_color;
uniform sampler2D diffuse_map : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_map : repeat_enable, filter_linear_mipmap_anisotropic;
uniform int finish;
varying vec3 pos;
varying vec3 face;

float hash(vec2 v){
	vec3 p = fract(v.xyx*.1031);
	p+=dot(p,p.yzx+33.33);
	return fract((p.x+p.y)*p.z);
}

float grain(vec2 v){
	vec2 a=floor(v);
	vec2 t=smoothstep(vec2(0.),vec2(1.),fract(v));
	return mix(mix(hash(a),hash(a+vec2(1,0)),t.x),
		mix(hash(a+vec2(0,1)),hash(a+1.),t.x),t.y);
}

void vertex(){
	pos=(MODEL_MATRIX*vec4(VERTEX,1.)).xyz;
	face=normalize(MODEL_NORMAL_MATRIX*NORMAL);
}

void fragment(){
	vec3 n=normalize(face);
	vec3 u=abs(n.x)>.7?vec3(0.,0.,-sign(n.x)):vec3(1.,0.,0.);
	vec3 v=abs(n.y)>.7?vec3(0.,0.,1.):vec3(0.,1.,0.);
	vec2 p=vec2(dot(pos,u),dot(pos,v));
	float px=max(.0001,max(length(dFdx(p)),length(dFdy(p))));
	float clouds=grain(p*.78);
	vec2 uv=p/2.37;
	vec3 plaster=texture(diffuse_map,uv).rgb;
	float g=dot(plaster,vec3(.33));
	float scale=texture(diffuse_map,p*.135).r;
	vec2 bumps=texture(normal_map,uv).rg-.5;
	vec3 base=pigment*(.72+.51*clouds)*(.88+.55*g);
	float rough=.76;
	float chips=grain(p*vec2(12.,7.))*.68+grain(p*vec2(51.,13.))*.32;
	if(finish==1 || finish==2 || finish==4){
		vec2 size=finish==1?vec2(.066):finish==2?vec2(.225,.075):vec2(.61,.32);
		vec2 grid=(p-vec2(0.,.15))/size;
		if(finish==2)grid.x+=.5*mod(floor(grid.y),2.);
		vec2 cell=floor(grid);
		vec2 local=fract(grid)-.5;
		vec2 edge=(.5-abs(local))*size;
		float seam=finish==1?.0016:finish==2?.0042:.002;
		float d=min(edge.x,edge.y);
		float fade=1.-smoothstep(.25,.86,px/size.y);
		float mortar=(1.-smoothstep(seam-px*.55,seam+px*.55,d))*fade;
		float grain_id=hash(cell)-.5;
		base*=1.+fade*grain_id*(finish==2?.57:.29);
		base=mix(base,finish==2?vec3(.24,.2,.16):vec3(.09,.086,.075),mortar*.86);
		float bevel=(1.-smoothstep(0.,seam*2.+px,d))*fade;
		bumps=bumps*(finish==1?.18:.82)+.33*bevel*(edge.x<edge.y?vec2(sign(local.x),0.):vec2(0.,sign(local.y)));
		rough=(finish==1?.26:finish==2?.85:.54)+.17*mortar+.09*grain_id;
	}else if(finish==3){
		vec2 voids=abs(fract(p/vec2(1.22,.61))-.5);
		float bore=1.-smoothstep(.009,.015+px,length(voids*vec2(1.22,.61)));
		base*=.68+.84*g+.21*scale-.43*bore*min(1.,.018/px);
	}
	// Escorridos partem das juntas horizontais e pingadeiras, com comprimento variável.
	float drop=grain(vec2(p.x*5.8,p.y*.51))*.57+.43*grain(vec2(p.x*28.,p.y*.91));
	float fall=mod(4.04-pos.y,3.);
	float line=exp(-fall*(3.+5.*clouds));
	float trail=smoothstep(.5,.82,drop+.1*chips)*exp(-fall*1.25);
	float rising=1.-smoothstep(.13,.55+.50*clouds+.23*chips,pos.y);
	float water=clamp((.32*line+.56*trail)*(1.-abs(n.y))+.58*rising,0.,.89);
	float wear=smoothstep(.83,.95,chips*.50+water*.62+.17*scale);
	base=mix(base,vec3(.255,.207,.165),wear*.69);
	ALBEDO=base*(1.-water*vec3(.79,.73,.68));
	ROUGHNESS=clamp(rough-.16*rising,.1,1.);
	NORMAL=normalize(mat3(VIEW_MATRIX)*(n+.79*(u*bumps.x+v*bumps.y)));
}
