// Plasma demoscene pour la cracktro (matériau UI plein écran).
// params.x = temps (s), params.y = ratio largeur/hauteur, params.z/w = réservés.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

@group(1) @binding(0)
var<uniform> params: vec4<f32>;

fn palette(t: f32) -> vec3<f32> {
    let a = vec3<f32>(0.5, 0.5, 0.5);
    let b = vec3<f32>(0.5, 0.5, 0.5);
    let c = vec3<f32>(1.0, 1.0, 1.0);
    let d = vec3<f32>(0.0, 0.33, 0.67);
    return a + b * cos(6.28318 * (c * t + d));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let t = params.x;
    let aspect = max(params.y, 0.1);
    let uv = in.uv;
    let p = vec2<f32>(uv.x * aspect, uv.y);
    var v = 0.0;
    v += sin(p.x * 5.5 + t * 1.25);
    v += sin(p.y * 6.5 - t * 1.05);
    v += sin((p.x + p.y) * 4.5 + t * 0.85);
    let cx = p.x * 0.9 + 0.55 * sin(t * 0.45);
    let cy = p.y * 0.9 + 0.55 * cos(t * 0.37);
    let dist = sqrt(cx * cx + cy * cy);
    v += sin(dist * 8.5 - t * 2.1);
    let c1 = palette(v * 0.16 + t * 0.06);
    let c2 = palette(v * 0.16 + 0.38 - t * 0.04 + dist * 0.15);
    let col = 0.55 * c1 + 0.45 * c2;
    // plasma assombri pour rester un fond lisible derrière les textes
    let lum = 0.135 + 0.105 * (v * 0.35 + 0.5);
    // lignes de balayage CRT discrètes
    let scan = 0.93 + 0.07 * sin(in.position.y * 1.5);
    // assombrit légèrement les bords haut/bas
    let edge = 0.78 + 0.22 * sin(uv.y * 3.14159);
    return vec4<f32>(col * lum * scan * edge, 1.0);
}
