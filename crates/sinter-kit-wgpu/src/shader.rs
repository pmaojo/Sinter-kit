//! Shader WGSL: transforma panel→NDC y evalúa paint por píxel
//! (gradientes, moleteado, estrías, cepillado, papel, sombra).

pub const SHADER: &str = r#"
struct Uniforms { scale: vec2<f32>, offset: vec2<f32> }
@group(0) @binding(0) var<uniform> u: Uniforms;

struct VsIn {
    @location(0) pos: vec2<f32>,
    @location(1) c0: vec4<f32>,
    @location(2) c1: vec4<f32>,
    @location(3) c2: vec4<f32>,
    @location(4) params: vec4<f32>,
    @location(5) geom: vec4<f32>,
}
struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) panel: vec2<f32>,
    @location(1) c0: vec4<f32>,
    @location(2) c1: vec4<f32>,
    @location(3) c2: vec4<f32>,
    @location(4) params: vec4<f32>,
    @location(5) geom: vec4<f32>,
}

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    let ndc = in.pos * u.scale + u.offset;
    out.clip = vec4<f32>(ndc, 0.0, 1.0);
    out.panel = in.pos;
    out.c0 = in.c0;
    out.c1 = in.c1;
    out.c2 = in.c2;
    out.params = in.params;
    out.geom = in.geom;
    return out;
}

fn ramp(in: VsOut, t: f32) -> vec4<f32> {
    let a = clamp(in.params.y, 0.001, 0.999);
    if (t < a) {
        return mix(in.c0, in.c1, clamp(t / a, 0.0, 1.0));
    }
    return mix(in.c1, in.c2, clamp((t - a) / max(1.0 - a, 0.001), 0.0, 1.0));
}

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let mode = in.params.x;
    let pitch = max(in.params.w, 1.0);
    if (mode < 0.5) {
        return in.c0;
    }
    if (mode < 1.5) {
        let from = in.geom.xy;
        let axis = in.geom.zw - from;
        let t = clamp(dot(in.panel - from, axis) / max(dot(axis, axis), 0.001), 0.0, 1.0);
        return ramp(in, t);
    }
    if (mode < 2.5) {
        let t = clamp(distance(in.panel, in.geom.xy) / max(in.geom.z, 0.001), 0.0, 1.0);
        return ramp(in, t);
    }
    if (mode < 3.5) {
        // Moleteado: rombos a 45 grados, faceta clara/oscura según diagonal.
        let q = vec2<f32>(in.panel.x + in.panel.y, in.panel.x - in.panel.y) / pitch;
        let cell = abs(fract(q) - 0.5);
        let facet = smoothstep(0.5, 0.0, max(cell.x, cell.y));
        var col = mix(in.c2, in.c1, facet) * vec4<f32>(vec3<f32>(0.92 + 0.16 * facet), 1.0);
        col.a = in.c0.a;
        return col;
    }
    if (mode < 4.5) {
        // Estrías horizontales del cap de fader.
        let f = fract(in.panel.y / pitch);
        let light = smoothstep(0.0, 0.25, f) * smoothstep(1.0, 0.55, f);
        return mix(in.c2, in.c1, light);
    }
    if (mode < 5.5) {
        // Aluminio cepillado: anillos concéntricos finos + grano angular.
        let d = distance(in.panel, in.geom.xy);
        let rings = 0.5 + 0.5 * sin(d * 2.4);
        let grain = hash(floor(in.panel * 2.0)) * 0.04;
        return mix(in.c0, in.c1, rings * 0.18 + grain);
    }
    if (mode < 6.5) {
        // Papel envejecido: grano determinista por píxel de panel.
        let g = hash(floor(in.panel * 1.5));
        let tone = mix(in.c2, in.c1, g);
        return mix(in.c0, tone, 0.22);
    }
    // Sombra: el alfa ya viene interpolado centro→borde en c0.a.
    return in.c0;
}
"#;
