// Surfaces from photos, with relief, and water that moves. See surfaces.rs. Everything is measured in metres on the map, so a picture has its real size wherever it is.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Relief {
    // The picture's size across and down in metres, the kind (see KINDS), and how much it is worn.
    form: vec4<f32>,
    // The map's x axis on the ground of the world, and where the map begins.
    axes: vec4<f32>,
    // The size of the picture of what lies under it, how strong the relief is, and how light the picture is made.
    under: vec4<f32>,
    // The colour of the sky that lies in the water.
    sky: vec4<f32>,
    // The flat colour, and 1 where only that is drawn.
    mean: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> relief: Relief;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var colour_picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var pictures: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var relief_picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var under_colour: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var under_relief: texture_2d<f32>;

const LAID: f32 = 0.0;
const ROUND: f32 = 1.0;
const GROUND: f32 = 2.0;
const WEATHERED: f32 = 5.0;
const PANEL: f32 = 6.0;
const WATER: f32 = 3.0;
const FALL: f32 = 4.0;
const TURN: f32 = 6.2831853;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x), mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

// Noise of several sizes, about 0.5 in the middle.
fn rough_noise(p: vec2<f32>) -> f32 {
    return 0.53 * noise(p) + 0.27 * noise(p * 2.13 + 7.1) + 0.2 * noise(p * 4.7 + 3.3);
}

struct Look {
    colour: vec3<f32>,
    normal: vec3<f32>,
    roughness: f32,
}

// One picture on a plane: `right` and `down` are its axes in the world.
fn look(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, right: vec3<f32>, down: vec3<f32>, out: vec3<f32>, strength: f32) -> Look {
    let c = textureSampleGrad(colour_picture, pictures, uv, dx, dy).rgb;
    let r = textureSampleGrad(relief_picture, pictures, uv, dx, dy).rgb;
    let slope = (r.rg * 2.0 - 1.0) * strength;
    return Look(c, normalize(out + right * slope.x + down * slope.y), r.b);
}

fn look_under(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, right: vec3<f32>, down: vec3<f32>, out: vec3<f32>, strength: f32) -> Look {
    let c = textureSampleGrad(under_colour, pictures, uv, dx, dy).rgb;
    let r = textureSampleGrad(under_relief, pictures, uv, dx, dy).rgb;
    let slope = (r.rg * 2.0 - 1.0) * strength;
    return Look(c, normalize(out + right * slope.x + down * slope.y), r.b);
}

fn blend(a: Look, b: Look, share: f32) -> Look {
    return Look(mix(a.colour, b.colour, share), normalize(mix(a.normal, b.normal, share)), mix(a.roughness, b.roughness, share));
}

// The height of the waves: three trains of them that run with the stream, bent by noise so that none is straight.
fn waves(p: vec2<f32>, time: f32) -> f32 {
    let bend = noise(p * 0.9 + vec2<f32>(-time * 0.35, 0.0)) * 3.0;
    let a = sin(p.x * 7.0 - time * 2.6 + bend) * 0.35;
    let b = sin(p.x * 11.0 + p.y * 8.0 - time * 3.7 + bend * 1.7) * 0.2;
    let c = noise(p * vec2<f32>(5.0, 7.5) + vec2<f32>(-time * 1.3, time * 0.2)) + 0.5 * noise(p * vec2<f32>(12.0, 15.0) + vec2<f32>(-time * 2.1, 0.0));
    return a + b + c;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let kind = relief.form.z;
    let n = pbr.world_normal;
    let x_axis = vec3<f32>(relief.axes.x, 0.0, relief.axes.y);
    let z_axis = vec3<f32>(-relief.axes.y, 0.0, relief.axes.x);
    let place = in.world_position.xyz - vec3<f32>(relief.axes.z, 0.0, relief.axes.w);
    let at = vec3<f32>(dot(place, x_axis), place.y, dot(place, z_axis));
    let far = distance(view.world_position, in.world_position.xyz);
    var tint = vec4<f32>(1.0);
    @if(VERTEX_COLORS) {
        tint = in.color;
    }

    // Which way it lies, on the ground: the tint's alpha is a share of a full turn. 1 is along the map.
    let turn = select(tint.a, 0.0, tint.a > 0.95) * TURN;
    let way = vec2<f32>(cos(turn), sin(turn));
    let right = x_axis * way.x + z_axis * way.y;
    let down = -x_axis * way.y + z_axis * way.x;
    let flat_at = vec2<f32>(dot(at.xz, way), dot(at.xz, vec2<f32>(-way.y, way.x)));
    let side = normalize(vec3<f32>(n.z, 0.0, -n.x) + vec3<f32>(1e-5, 0.0, 0.0));
    let wall_at = vec2<f32>(dot(place, side), -place.y);
    let size = relief.form.xy;
    let flat_uv = flat_at / size;
    let wall_uv = wall_at / size;
    // How fast each changes on the screen has to be asked before anything depends on the place.
    let at_dx = dpdx(at);
    let at_dy = dpdy(at);
    let across = vec2<f32>(-way.y, way.x);
    let plan_dx = vec2<f32>(dot(at_dx.xz, way), dot(at_dx.xz, across));
    let plan_dy = vec2<f32>(dot(at_dy.xz, way), dot(at_dy.xz, across));
    let face_dx = dpdx(wall_at);
    let face_dy = dpdy(wall_at);
    let flat_dx = plan_dx / size;
    let flat_dy = plan_dy / size;
    let wall_dx = face_dx / size;
    let wall_dy = face_dy / size;
    let below = relief.under.xy;
    let strength = relief.under.z;
    let level = smoothstep(0.55, 0.8, abs(n.y));

    // Panel vertices carry distances from the top left in metres and the remaining light.
    let panel_dx = dpdx(tint.rg);
    let panel_dy = dpdy(tint.rg);
    var found: Look;
    var shine = vec3<f32>(0.0);
    if tint.a >= 2.0 || relief.mean.w > 0.5 {
        // A leaf or a blade of its own, or the plain version for slow devices.
        found = Look(select(relief.mean.rgb, vec3<f32>(1.0), tint.a >= 2.0), n, 0.62);
    } else if kind == WATER {
        // The metres down the stream and across it are in the tint, so that the waves run round its bends.
        let p = tint.rg;
        let swift = tint.b;
        let time = globals.time;
        let step = 0.03;
        let here = waves(p, time);
        let fade = 1.0 / (1.0 + far * far * 0.004);
        let slope = vec2<f32>(waves(p + vec2<f32>(step, 0.0), time) - here, waves(p + vec2<f32>(0.0, step), time) - here) / step * relief.form.w * swift * fade;
        let wave = normalize(n - right * slope.x - down * slope.y);
        // The bed is seen through it, bent by the waves and deeper than the surface.
        let v = pbr.V;
        let deep = relief.under.w;
        let shift = (v - n * dot(v, n)) / max(dot(v, n), 0.25) * deep * 0.75;
        let bed_at = (vec2<f32>(dot(at.xz, way), dot(at.xz, vec2<f32>(-way.y, way.x))) - vec2<f32>(dot(shift, right), dot(shift, down)) + slope * 0.12) / below;
        let bed = look_under(bed_at, plan_dx / below, plan_dy / below, right, down, n, 0.6);
        // Light that the waves gather on the bed.
        let glints = pow(clamp(here * 0.62, 0.0, 1.0), 5.0) * 0.5 * fade;
        let through = exp(-vec3<f32>(3.4, 2.1, 2.5) * deep * (1.0 + 0.6 / max(dot(v, n), 0.3)));
        let murk = vec3<f32>(0.018, 0.028, 0.022);
        let mirror = 0.02 + 0.98 * pow(1.0 - max(dot(wave, v), 0.0), 5.0);
        // Foam where the waves are steepest.
        let foam = smoothstep(0.86, 1.05, here * 0.55 + rough_noise(p * 2.0 - vec2<f32>(time * 0.6, 0.0)) * 0.55) * 0.35 * fade * smoothstep(0.7, 1.6, swift);
        let colour = mix(bed.colour * (1.0 + glints) * through + murk, vec3<f32>(0.62, 0.68, 0.69), foam) * (1.0 - mirror);
        found = Look(colour, wave, mix(0.07, 0.6, foam));
        shine = relief.sky.rgb * mirror;
    } else if kind == FALL {
        let time = globals.time;
        let p = wall_at;
        // Threads of water that get longer and whiter as they fall.
        let sway = (noise(vec2<f32>(p.x * 3.0, p.y * 1.5 - time * 2.0)) - 0.5) * 0.12;
        let thread = noise(vec2<f32>((p.x + sway) * 26.0, p.y * 2.2 - time * 5.5)) * 0.6 + noise(vec2<f32>((p.x + sway) * 61.0, p.y * 5.0 - time * 9.0)) * 0.4;
        let share = smoothstep(0.38, 0.72, thread);
        let wet = textureSampleGrad(under_colour, pictures, p / below, face_dx / below, face_dy / below).rgb * 0.45;
        let tilt = side * (thread - 0.5) * 1.2;
        found = Look(mix(wet, vec3<f32>(0.60, 0.67, 0.69), share), normalize(n + tilt), mix(0.12, 0.45, share));
        shine = relief.sky.rgb * 0.25 * (1.0 - share);
    } else if kind == PANEL {
        let across_wall = select(z_axis, x_axis, abs(dot(n, z_axis)) > 0.5);
        let vertical = vec3<f32>(0.0, -1.0, 0.0);
        let wide_uv = clamp(tint.rg / size, vec2<f32>(0.003), vec2<f32>(0.997));
        let wide_view = look(wide_uv, panel_dx / size, panel_dy / size, across_wall, vertical, n, strength);
        let near_uv = (tint.rg - vec2<f32>(4.05, 0.0)) / below;
        let inset = look_under(clamp(near_uv, vec2<f32>(0.003), vec2<f32>(0.997)), panel_dx / below, panel_dy / below, across_wall, vertical, n, strength);
        let margin = min(min(near_uv.x, 1.0 - near_uv.x), 1.0 - near_uv.y);
        found = blend(wide_view, inset, smoothstep(0.0, 0.085, margin));
    } else if kind == WEATHERED {
        // Break up the small patches of render and clay without stretching the grain along the wall.
        let horizontal = level > 0.5;
        let uv = select(wall_uv, flat_uv, horizontal);
        let dx = select(wall_dx, flat_dx, horizontal);
        let dy = select(wall_dy, flat_dy, horizontal);
        let u = select(side, right, horizontal);
        let v = select(vec3<f32>(0.0, -1.0, 0.0), down, horizontal);
        let shift = vec2<f32>(noise(uv * 0.39), noise(uv * 0.43 + 8.5));
        let one = look(uv + shift, dx, dy, u, v, n, strength);
        let two = look(0.37 - uv * 0.83 + shift.yx, -dx * 0.83, -dy * 0.83, -u, -v, n, strength);
        found = blend(one, two, smoothstep(0.3, 0.7, noise(uv * 0.62)));
        // Blotches larger than the grain. Sample in metres so they never follow the tile.
        let blotch = rough_noise(select(wall_at, flat_at, horizontal) * 1.85);
        found.colour *= 1.0 + relief.form.w * 1.3 * (blotch - 0.5);
        let streak = rough_noise(select(wall_at, flat_at, horizontal) * vec2<f32>(7.0, 1.8));
        found.colour *= 1.0 - relief.form.w * smoothstep(0.46, 0.85, streak) * 0.58;
    } else if kind == ROUND {
        // From three sides, by which way it faces.
        let share = pow(abs(vec3<f32>(dot(n, x_axis), n.y, dot(n, z_axis))), vec3<f32>(4.0));
        let w = share / (share.x + share.y + share.z);
        let a = look(at.zy * vec2<f32>(1.0, -1.0) / size, at_dx.zy / size, at_dy.zy / size, z_axis, vec3<f32>(0.0, -1.0, 0.0), n, strength);
        let b = look(at.xz / size, at_dx.xz / size, at_dy.xz / size, x_axis, z_axis, n, strength);
        let c = look(at.xy * vec2<f32>(1.0, -1.0) / size, at_dx.xy / size, at_dy.xy / size, x_axis, vec3<f32>(0.0, -1.0, 0.0), n, strength);
        found = Look(a.colour * w.x + b.colour * w.y + c.colour * w.z, normalize(a.normal * w.x + b.normal * w.y + c.normal * w.z), a.roughness * w.x + b.roughness * w.y + c.roughness * w.z);
        // Moss, Piedmont white/ochre lichen, and damp darkening on shaded lower faces.
        let moss = smoothstep(0.55, 0.95, n.y) * smoothstep(0.50, 0.68, rough_noise(at.xz * 3.1)) * relief.form.w;
        found.colour = mix(found.colour, vec3<f32>(0.05, 0.085, 0.022), moss * 0.68);
        let lichen = smoothstep(0.73, 0.85, rough_noise(at.xz * 4.7 + vec2<f32>(at.y * 3.1, -at.y * 2.3))) * relief.form.w;
        let ochre = smoothstep(0.62, 0.78, noise(at.xz * 6.5 + 11.4));
        let lichen_col = mix(vec3<f32>(0.52, 0.54, 0.50), vec3<f32>(0.46, 0.36, 0.12), ochre * 0.55);
        found.colour = mix(found.colour, lichen_col, lichen * 0.42);
        let damp = (1.0 - smoothstep(-0.35, 0.25, n.y)) * 0.24 * relief.form.w;
        found.colour *= 1.0 - damp;
        found.roughness = mix(found.roughness, 0.32, damp);
    } else {
        let wall = look(wall_uv, wall_dx, wall_dy, side, vec3<f32>(0.0, -1.0, 0.0), n, strength);
        let floor = look(flat_uv, flat_dx, flat_dy, right, down, n, strength);
        found = blend(wall, floor, level);
        if kind == GROUND {
            // Golden-angle rotated second sample breaks up lawn grid repetition across wide bowls.
            let rot = mat2x2<f32>(vec2<f32>(0.7374, -0.6755), vec2<f32>(0.6755, 0.7374));
            let rot_uv = (rot * flat_uv) * 0.73 + vec2<f32>(0.37, 0.61);
            let rot_dx = (rot * flat_dx) * 0.73;
            let rot_dy = (rot * flat_dy) * 0.73;
            let r_right = right * 0.7374 + down * 0.6755;
            let r_down = -right * 0.6755 + down * 0.7374;
            let other = look(rot_uv, rot_dx, rot_dy, r_right, r_down, n, strength);
            found = blend(found, other, smoothstep(0.32, 0.68, rough_noise(at.xz * 0.55)));
        }
        // Wear. On slopes, winter leaf litter gathers heavily with domain-warped subtle Piedmont soil rills.
        let under = look_under(flat_at.yx / below, plan_dx.yx / below, plan_dy.yx / below, down, right, n, strength);
        let warp = vec2<f32>(noise(at.xz * 0.31), noise(at.xz * 0.31 + vec2<f32>(17.3, 9.1))) - 0.5;
        let spread = rough_noise(at.xz * 0.42 + warp * 0.9);
        if kind == GROUND {
            let steep = 1.0 - n.y;
            let fall = normalize(vec2<f32>(dot(n, x_axis), dot(n, z_axis)) + vec2<f32>(1e-5, 0.0));
            let along = dot(at.xz, fall);
            let aside = dot(at.xz, vec2<f32>(-fall.y, fall.x));
            let rill = rough_noise(vec2<f32>(aside * 1.45 + warp.x * 1.8, along * 0.24 + warp.y * 0.6));
            let cut = smoothstep(0.64, 0.82, rill) * smoothstep(0.03, 0.12, steep) * relief.form.w;
            // On the steep banks winter oak/magnolia leaves blanket the slope.
            let bank_share = 0.36 * smoothstep(0.04, 0.14, steep);
            let litter = clamp(smoothstep(0.48, 0.62, bank_share + spread + (noise(at.xz * 6.5) - 0.5) * 0.14), 0.0, 1.0) * relief.form.w;
            found = blend(found, under, litter);
            // Subtle muted Piedmont clay-humus soil in eroded patches.
            let clay = vec3<f32>(0.15, 0.088, 0.052) * (0.7 + 0.65 * noise(at.xz * 19.0));
            found.colour = mix(found.colour, clay, cut * 0.48);
            let bank = (noise(vec2<f32>(aside * 1.45 + 0.12, along * 0.24)) - noise(vec2<f32>(aside * 1.45 - 0.12, along * 0.24))) * 1.4 * cut;
            found.normal = normalize(found.normal - (x_axis * -fall.y + z_axis * fall.x) * bank);
            // Warm winter-dormant grass patches vs shaded emerald hollows.
            found.colour *= mix(vec3<f32>(0.84, 0.93, 0.78), vec3<f32>(1.22, 1.12, 0.80), rough_noise(at.xz * 0.13 + 4.0));
        } else {
            // On brick, concrete and stone: earth & moss in rough joints, dark vertical water streaks, and subtle wall lichen.
            let joint = smoothstep(0.60, 0.92, found.roughness);
            let dirt = level * smoothstep(0.50, 0.74, spread) * (0.22 + 0.78 * joint) * relief.form.w;
            found = blend(found, under, dirt);
            let joint_moss = level * joint * smoothstep(0.60, 0.80, rough_noise(at.xz * 2.4 + 5.2)) * relief.form.w;
            found.colour = mix(found.colour, vec3<f32>(0.055, 0.09, 0.025), joint_moss * 0.55);
            let streak = (1.0 - level) * smoothstep(0.55, 0.82, noise(vec2<f32>(wall_at.x * 2.3, wall_at.y * 0.35))) * relief.form.w;
            found.colour *= 1.0 - 0.40 * streak;
            found.colour *= 0.84 + 0.32 * noise(select(wall_at, at.xz, level > 0.5) * 0.7);
        }
    }

    let light = select(relief.under.w, 1.0, (kind == WATER || kind == FALL) || tint.a >= 2.0 || relief.mean.w > 0.5);
    let shade = select(select(tint.rgb, vec3<f32>(tint.b), kind == PANEL), vec3<f32>(1.0), (kind == WATER || kind == FALL));
    pbr.material.base_color = vec4<f32>(found.colour * shade * light, 1.0);
    pbr.material.perceptual_roughness = clamp(found.roughness, 0.06, 1.0);
    // Water shines brightest; brick, stone and leaves retain natural dielectric Fresnel grazing sheen.
    pbr.material.reflectance = select(vec3<f32>(0.42), vec3<f32>(0.5), (kind == WATER || kind == FALL));
    // A blade of grass or a leaf is lit from both sides.
    pbr.N = found.normal;
    pbr.material.emissive = vec4<f32>(shine, pbr.material.emissive.a);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
