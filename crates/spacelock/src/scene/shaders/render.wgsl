// The last 48 rows are the wordmark's ink at one sample per font pixel.
// The CPU draws the moving glyphs and owns the opaque authentication prompt.
@compute @workgroup_size(8, 8)
fn render(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= cfg.width || id.y >= cfg.height + 48u { return; }
    let x = (f32(id.x) + 0.5) / f32(cfg.width);
    var c: vec3<f32>;
    if id.y >= cfg.height {
        let row = id.y - cfg.height;
        let v = (f32(row) + 0.5) / 48.0;
        let colour = shade_ink(cfg.scene, x, v, cfg.time, row);
        c = mix(hex(0xffe6adu), mixl(colour, WHITE, 0.10 + 0.12 * (1.0 - v)), cfg.ink_fade);
    } else {
        let y = (f32(id.y) + 0.5) / f32(cfg.height);
        let field = backdrop(cfg.scene, x, y, id.x, id.y, cfg.time);
        let rim = smoothstep(0.06, 0.46, abs(y - 0.5));
        let vignette = 1.0 - 0.85 * dot(vec2(x,y) - 0.5, vec2(x,y) - 0.5);
        c = mix(background(cfg.scene), field * vignette, cfg.fade * (0.50 + rim * 0.50));
    }
    image[id.y * cfg.width + id.x] = pack4x8unorm(vec4(c.bgr, 1.0));
}
