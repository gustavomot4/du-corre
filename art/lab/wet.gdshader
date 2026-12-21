shader_type spatial;
uniform sampler2D diffuse_map : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D rough_map : filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D bump_map : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform float wetness : hint_range(0.0, 1.0) = 0.85;
uniform vec3 sources[14];
uniform vec3 radiance[14];
uniform float pulse_a = 1.0;
uniform float pulse_b = 1.0;
uniform bool local_patrol = false;
uniform float night_glints = 0.0;
// Distância da esquina até o eixo dos rebaixos. A V02 conserva o valor original.
uniform float crossing_offset = 2.05;
uniform bool retail = false;
// Posição e intensidade da régua de luz do abrigo. A bancada C1 mantém 14 fontes.
uniform vec4 stop_light = vec4(0.0);
uniform bool parked_contact = false;
uniform vec2 parked[4];
varying vec3 world;
varying float upward;

float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * .1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

float noise(vec2 p) {
    vec2 f = fract(p);
    f = f*f*(3.0-2.0*f);
    vec2 i = floor(p);
    return mix(mix(hash(i), hash(i+vec2(1,0)), f.x),
               mix(hash(i+vec2(0,1)),hash(i+1.),f.x), f.y);
}

void vertex() {
    world = (MODEL_MATRIX * vec4(VERTEX,1.0)).xyz;
    upward = normalize(MODEL_NORMAL_MATRIX * NORMAL).y;
}

vec2 tile_offset(vec2 cell) {
    return vec2(hash(cell), hash(cell + vec2(4.7, 19.3)));
}

// A mesma pedra deve aparecer na cor, na rugosidade e na normal. As derivadas
// vêm da pista contínua para o mipmap não borrar a borda dos triângulos.
void asphalt(vec2 p, out vec3 color, out float rough, out vec3 bump) {
    vec2 uv = p / 3.0;
    vec2 dx = dFdx(uv);
    vec2 dy = dFdy(uv);
    vec2 grid = vec2(p.x - .57735*p.y, 1.1547*p.y) / 1.85;
    vec2 cell = floor(grid);
    vec2 f = fract(grid);
    float diagonal = 1.0 - f.x - f.y;
    vec3 w = vec3(abs(diagonal), f);
    if (diagonal < 0.0) {
        cell += 1.0;
        w.yz = 1.0 - f;
    }
    w *= w;
    w /= dot(w, vec3(1.0));
    float side = diagonal < 0.0 ? -1.0 : 1.0;
    vec2 a = uv + tile_offset(cell);
    vec2 b = uv + tile_offset(cell + vec2(side, 0.0));
    vec2 c = uv + tile_offset(cell + vec2(0.0, side));
    color = textureGrad(diffuse_map,a,dx,dy).rgb*w.x
          + textureGrad(diffuse_map,b,dx,dy).rgb*w.y
          + textureGrad(diffuse_map,c,dx,dy).rgb*w.z;
    rough = textureGrad(rough_map,a,dx,dy).r*w.x
          + textureGrad(rough_map,b,dx,dy).r*w.y
          + textureGrad(rough_map,c,dx,dy).r*w.z;
    bump = textureGrad(bump_map,a,dx,dy).rgb*w.x
         + textureGrad(bump_map,b,dx,dy).rgb*w.y
         + textureGrad(bump_map,c,dx,dy).rgb*w.z;
}

// Cobertura de um traço em metros. Conserva o brilho médio a distância.
float band(float x, float radius, float pixel) {
    float d = abs(x);
    return clamp((radius - d) / pixel + .5, 0.0, min(1.0, 2.0*radius/pixel));
}

float repair_distance(vec2 p, vec2 center, vec2 half_size) {
    vec2 q = abs(p - center) - half_size;
    return max(q.x, q.y);
}

void fragment() {
    vec2 p = world.xz;
    vec3 stone, bump;
    float grain;
    asphalt(p, stone, grain, bump);

    // A avenida segue para -Z. A transversal segue para -X e tem a faixa
    // do meio alinhada com a viatura. O miolo do cruzamento fica livre.
    bool lateral = abs(p.x) > 7.0;
    vec2 lane = lateral ? vec2(p.y+30.0, p.x) : vec2(p.x, p.y+30.0);
    vec2 pixel = max(fwidth(lane), vec2(.001));
    float half_width = lateral ? 6.0 : 7.0;
    float junction = lateral ? 7.0 : 6.0;
    float width = lateral ? 3.75 : 3.5;
    float across = lane.x + (lateral ? width*.5 : 0.0);
    float edge = half_width - abs(lane.x);
    float approach = abs(lane.y) - junction;
    float horizontal = smoothstep(.9, .99, upward);
    float grit = noise(p*31.7) - .5;
    float chips = noise(p*8.2) - .5;
    float fine = 1.0-smoothstep(.012,.065,max(pixel.x,pixel.y));
    float erosion = (grit*.6 + chips*.4)*fine;
    float jitter = .018*erosion;
    float separator = mod(across+width*.5,width)-width*.5;
    float dash = band(mod((lateral ? p.x : p.y)+2.0,8.0)-1.8,1.8,pixel.y);
    float stripes = band(separator+jitter,.073,pixel.x)*dash;
    stripes *= step(1.0,edge)*step(lane.y > 0.0 ? 5.39 : 4.9,approach);
    float zebra = band(mod(lane.x,1.0)-.5+jitter,.275,pixel.x);
    zebra *= band(approach-crossing_offset,1.65,pixel.y)*step(.32,edge);
    float stop_line = band(lane.y-junction-5.2+jitter,.19,pixel.y)*step(.35,edge);
    float marking = max(max(stripes,zebra),stop_line)*horizontal;

    // O desgaste segue as duas rodas e varia entre as faixas.
    float drift = noise(lane*vec2(.8,.12))-.5;
    float track = abs(mod(across+drift*.22,width)-width*.5)-.735;
    float tires = (1.0-smoothstep(.06,.35,abs(track)+.07*chips))
                * smoothstep(-.2,1.6,approach) * (.72+.5*drift);
    float intact = smoothstep(-.31,.01,erosion + .34*(grain-.72) - .19*tires);
    float paint = marking * mix(.26,1.0,intact) * (1.0-.22*tires);

    float cut = min(repair_distance(p,vec2(3.94,-6.4),vec2(1.24,1.87)),
                    repair_distance(p,vec2(-1.3,-12.6),vec2(1.03,1.39)));
    cut = min(cut,repair_distance(p,vec2(5.88,-15.4),vec2(.26,4.43)));
    cut += chips*.085 + grit*.024*fine;
    float repaired = 1.0-smoothstep(-.025,.025,cut);
    float seam = 1.0-smoothstep(.012,.05,abs(cut));
    float gutter = (1.0-smoothstep(.28,.32,edge))*smoothstep(.0,.18,approach);
    float grime = (1.0-smoothstep(.03,.78,edge))*step(.0,approach);
    float age = noise(p*.27);
    vec3 road = stone * (.63+.35*age) * (1.0-.24*repaired-.33*seam-.16*tires);
    road = mix(road,vec3(.12,.113,.102)*(.7+.6*grain),gutter);
    road *= 1.0-grime*(.25+.33*chips);

    // Primeiro molham as depressões e a sarjeta. A película sobre a brita
    // ainda dispersa a luz mesmo quando a água parada já alisou a normal.
    float basin = .61*noise(p*vec2(.91,.59)+9.8) + .27*noise(p*2.06)
                + .12*noise(p*6.07) + .17*gutter + .056*tires - .07*repaired;
    float rain = wetness*horizontal;
    float waterline = basin + .33*(rain-.85);
    float pool = smoothstep(.52,.74,waterline)*smoothstep(.18,.76,rain);
    float film = clamp(rain*(.66+.56*basin),0.0,1.0);
    vec3 enamel = vec3(.62,.61,.55) * (.9+.13*grain);
    ALBEDO = mix(road,enamel,paint)*(1.0-.25*film-.09*pool);
    float dry = .49+.39*grain-.11*paint-.058*tires-.045*repaired;
    float damp = .18+.2*grain-.052*tires-.06*paint+.06*seam;
    ROUGHNESS = mix(mix(dry,damp,film),.105+.044*grain,pool);
    NORMAL_MAP = bump;
    NORMAL_MAP_DEPTH = mix(.69,.23,film)*(1.0-.82*pool)*(1.0-.3*paint-.22*repaired);
    SPECULAR = mix(.5,.4,pool);
    // A luz da barra não atravessa a carroceria. A V03 projeta os quatro
    // carros estáticos no asfalto, com uma penumbra mais curta nos pneus.
    float transmission = 1.0;
    if (parked_contact && abs(p.x) < 7.6) {
        for (int i = 0; i < 4; i++) {
            vec2 delta = p - parked[i];
            vec2 local = i == 3 ? delta.yx : delta;
            float body = repair_distance(local,vec2(0.,.09),vec2(.76,1.73));
            vec2 axle = abs(local-vec2(0.,.095)) - vec2(.69,1.245);
            float tires_contact = length(axle * vec2(1.18,1.));
            transmission *= mix(.10,1.,smoothstep(-.23,.27,body))
                            * mix(.05,1.,smoothstep(.06,.24,tires_contact));
        }
        ALBEDO *= transmission;
        SPECULAR *= transmission;
    }
    // Reflexo aproximado das luminárias sobre a película, inclusive fora do quadro.
    // A direção depende da câmera, e o relevo fragmenta os brilhos no asfalto.
    if (film > .01) {
        vec3 eye = normalize(CAMERA_POSITION_WORLD - world);
        vec2 ripple = (bump.xy - .5) * (.38 - .21*pool);
        vec3 n = normalize(vec3(ripple.x,1.,ripple.y));
        vec3 ray = reflect(-eye,n);
        float spread = mix(.0019,.00055,pool);
        vec3 reflected = vec3(0.);
        for (int i = 0; i < 14; i++) {
            vec3 delta = sources[i] - world;
            vec3 direction = normalize(delta);
            vec3 diff = direction-ray;
            float error = dot(diff.xz,diff.xz) + diff.y*diff.y*.17;
            float lobe = spread/(spread + error);
            float pulse = i == 12 ? pulse_a : (i == 13 ? pulse_b : 1.);
            if (local_patrol && i >= 12) {
                pulse *= 1.0 - smoothstep(11.,21.,length(delta.xz));
            }
            reflected += radiance[i] * pulse * lobe*lobe;
        }
        if (retail) {
            // Marquise do bar e boca da oficina. A chuva alarga a imagem na direção do olhar.
            for (int i=0; i<2; i++) {
                vec3 from = i==0 ? vec3(-9.60,2.79,-8.) : vec3(11.69,3.51,-44.87);
                vec3 tint = i==0 ? vec3(.54,.30,.14) : vec3(.24,.38,.37);
                vec3 diff = normalize(from-world)-ray;
                float d=dot(diff.xz,diff.xz)+.17*diff.y*diff.y;
                float lobe=spread*2.1/(spread*2.1+d);
                reflected+=tint*lobe*lobe;
            }
        }
        if (stop_light.w > 0.0 && abs(world.z-stop_light.z) < 22.) {
            // Interseção do raio refletido com a fita sob a cobertura, ao longo de Z.
            vec3 target = stop_light.xyz;
            target.z += clamp(world.z + ray.z * (target.y-world.y) / max(.04, ray.y) - target.z, -1.65, 1.65);
            vec3 diff = normalize(target-world)-ray;
            float d = dot(diff.xz,diff.xz) + .17*diff.y*diff.y;
            float lobe = 1.9*spread / (1.9*spread + d);
            float fade = 1. - smoothstep(14.,22.,abs(world.z-stop_light.z));
            reflected += vec3(.72,.46,.22) * stop_light.w * lobe*lobe * fade;
        }
        if (night_glints > 0.) {
            // Imagem da faixa iluminada do bar. Projetar no plano da fachada
            // impede que a cor acompanhe a câmera ou cubra toda a avenida.
            vec3 hit = world + ray * ((-9.52 - world.x) / min(-.025,ray.x));
            float band = 1. - smoothstep(2.45,3.83,abs(hit.z + 8.));
            float dh = (hit.y - 3.37) / (1.18 - .66 * pool);
            float sign_glint = band * (1. - smoothstep(-.24,.0,ray.x)) / (1.+dh*dh);
            reflected += vec3(.40,.024,.012) * sign_glint * night_glints;
        }
        // O próprio hatch bloqueia a contribuição dos postes junto às rodas.
        float clearance = max(abs(p.x-1.75)-.83, abs(p.y)-1.94);
        float visibility = smoothstep(.0,.42,clearance);
        EMISSION = transmission * reflected * visibility * film*film * (.42+pool*.92) * (1.-paint*.55);
    }
}
