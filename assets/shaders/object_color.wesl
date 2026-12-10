import bevy_sprite_render::{mesh2d::vertex_output::VertexOutput, sprite_mesh::functions as sprite_fn};

// ---- Hardcoded "shader_parameter/*" values -------------------------------
const SHIFT_LEVEL_H:          f32       = 0.185;
const SHIFT_LEVEL_S:          f32       = 0.285;
const SHIFT_LEVEL_B:          f32       = 0.513;
const OLD_COLOR:              vec4<f32> = vec4<f32>(0.678553, 0.082063, 0.560815, 1.0);
const SHIFT_SHADES_THRESHOLD: f32       = 1.0;
const SHIFT_SHADES_FACTOR:    f32       = 1.0;

const GRAY_THRESHOLD:         f32       = 0.2;

// ---- Material extension --------------------------------------------------
struct ObjectColorExtension {
    color: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> object_color: ObjectColorExtension;

// ---- rgb <-> hsb ---------------------------------------------------------
fn rgb2hsb(c: vec3<f32>) -> vec3<f32> {
    let K = vec4<f32>(0.0, -1.0 / 3.0, 2.0 / 3.0, -1.0);

    let p = mix(
        vec4<f32>(c.b, c.g, K.w, K.z),
        vec4<f32>(c.g, c.b, K.x, K.y),
        step(c.b, c.g),
    );
    let q = mix(
        vec4<f32>(p.x, p.y, p.w, c.r),
        vec4<f32>(c.r, p.y, p.z, p.x),
        step(p.x, c.r),
    );

    let d = q.x - min(q.w, q.y);
    let e = 1.0e-10;

    return vec3<f32>(
        abs(q.z + (q.w - q.y) / (6.0 * d + e)),
        d / (q.x + e),
        q.x,
    );
}

// GLSL `mod` semantics: result has the same sign as the divisor.
fn glsl_mod(x: vec3<f32>, y: f32) -> vec3<f32> {
    return x - y * floor(x / y);
}

fn hsb2rgb(c: vec3<f32>) -> vec3<f32> {
    var rgb = clamp(
        abs(glsl_mod(c.x * 6.0 + vec3<f32>(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0,
        vec3<f32>(0.0),
        vec3<f32>(1.0),
    );
    rgb = rgb * rgb * (3.0 - 2.0 * rgb);
    return c.z * mix(vec3<f32>(1.0), rgb, vec3<f32>(c.y));
}

// ---- The shift ----------------------------------------------------------
fn apply_color_shift(color: vec4<f32>) -> vec4<f32> {
    var hsb     = rgb2hsb(color.rgb);
    let hsb_old = rgb2hsb(OLD_COLOR.rgb);

    let matches =
        abs(hsb.x - hsb_old.x) < SHIFT_LEVEL_H &&
        abs(hsb.y - hsb_old.y) < SHIFT_LEVEL_S &&
        abs(hsb.z - hsb_old.z) < SHIFT_LEVEL_B;

    if (matches) {
        let hsb_new = rgb2hsb(object_color.color.rgb);

        // Replace the hue.
        hsb.x = hsb_new.x;

        // If the new color is grayish, also take its (low) saturation,
        // otherwise keep the pixel's original saturation.
        if (hsb_new.y < GRAY_THRESHOLD) {
            hsb.y = hsb_new.y;
        }

        // To darken the darker areas more.
        // (Note: mirrors the original Godot code, which tests .y here.)
        if (hsb.y > SHIFT_SHADES_THRESHOLD) {
            hsb.z = hsb.z * SHIFT_SHADES_FACTOR;
        }

        return vec4<f32>(hsb2rgb(hsb), color.a);
    }

    return color;
}

@fragment
fn fragment(input: VertexOutput) -> @location(0) vec4<f32> {
    let sampled = sprite_fn::sample_final_color(input.uv, input.instance_index);
    return apply_color_shift(sampled);
}
