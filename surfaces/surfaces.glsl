// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
struct Relief {
    vec4 form;
    vec4 axes;
    vec4 under;
    vec4 sky;
    vec4 mean;
};
uniform Relief relief;
uniform sampler2D colour_picture, relief_picture, under_colour, under_relief;
const float LAID = 0.0;
const float ROUND = 1.0;
const float GROUND = 2.0;
const float WEATHERED = 5.0;
const float PANEL = 6.0;
const float WATER = 3.0;
const float FALL = 4.0;
const float TURN = 6.2831853;

float hash(vec2 p) {
    vec2 q = fract(p * vec2(0.1031, 0.1030));
    vec2 r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

float mft_noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

// Noise of several sizes, about 0.5 in the middle.
float rough_noise(vec2 p) {
    return 0.53 * mft_noise(p) + 0.27 * mft_noise(p * 2.13 + 7.1) + 0.2 * mft_noise(p * 4.7 + 3.3);
}

struct Look {
    vec3 colour;
    vec3 normal;
    float roughness;
};

// One picture on a plane: `right` and `down` are its axes in the world.
Look look(vec2 uv, vec2 dx, vec2 dy, vec3 right, vec3 down, vec3 outward, float strength) {
    vec3 c = textureGrad(colour_picture, uv, dx, dy).rgb;
    vec3 r = textureGrad(relief_picture, uv, dx, dy).rgb;
    vec2 slope = (r.rg * 2.0 - 1.0) * strength;
    return Look(c, normalize(outward + right * slope.x + down * slope.y), r.b);
}

Look look_under(vec2 uv, vec2 dx, vec2 dy, vec3 right, vec3 down, vec3 outward, float strength) {
    vec3 c = textureGrad(under_colour, uv, dx, dy).rgb;
    vec3 r = textureGrad(under_relief, uv, dx, dy).rgb;
    vec2 slope = (r.rg * 2.0 - 1.0) * strength;
    return Look(c, normalize(outward + right * slope.x + down * slope.y), r.b);
}

Look blend(Look a, Look b, float share) {
    return Look(mix(a.colour, b.colour, share), normalize(mix(a.normal, b.normal, share)), mix(a.roughness, b.roughness, share));
}

// The height of the waves: three trains of them that run with the stream, bent by mft_noise so that none is straight.
float waves(vec2 p, float time) {
    float bend = mft_noise(p * 0.9 + vec2(-time * 0.35, 0.0)) * 3.0;
    float a = sin(p.x * 7.0 - time * 2.6 + bend) * 0.35;
    float b = sin(p.x * 11.0 + p.y * 8.0 - time * 3.7 + bend * 1.7) * 0.2;
    float c = mft_noise(p * vec2(5.0, 7.5) + vec2(-time * 1.3, time * 0.2)) + 0.5 * mft_noise(p * vec2(12.0, 15.0) + vec2(-time * 2.1, 0.0));
    return a + b + c;
}

struct Surface {
    vec3 colour;
    vec3 normal;
    float roughness;
    float reflectance;
    vec3 emission;
};

// All directions and positions are in Y-up game space. Times are seconds.
Surface mft_surface(vec3 at, vec3 n, vec4 tint, vec3 eye, float seconds) {
    vec3 x_axis = vec3(1.0,0.0,0.0);
    vec3 z_axis = vec3(0.0,0.0,1.0);
    vec3 place = at;
    float distance_m = distance(eye, at);
    float kind = relief.form.z;
    // Which way it lies, on the ground: the tint's alpha is a share of a full turn. 1 is along the map.
    float turn = (tint.a > 0.95 ? 0.0 : tint.a) * TURN;
    vec2 way = vec2(cos(turn), sin(turn));
    vec3 right = x_axis * way.x + z_axis * way.y;
    vec3 down = -x_axis * way.y + z_axis * way.x;
    vec2 flat_at = vec2(dot(at.xz, way), dot(at.xz, vec2(-way.y, way.x)));
    vec3 side = normalize(vec3(n.z, 0.0, -n.x) + vec3(1e-5, 0.0, 0.0));
    vec2 wall_at = vec2(dot(place, side), -place.y);
    vec2 size = relief.form.xy;
    vec2 flat_uv = flat_at / size;
    vec2 wall_uv = wall_at / size;
    // How fast each changes on the screen has to be asked before anything depends on the place.
    vec3 at_dx = dFdx(at);
    vec3 at_dy = dFdy(at);
    vec2 across = vec2(-way.y, way.x);
    vec2 plan_dx = vec2(dot(at_dx.xz, way), dot(at_dx.xz, across));
    vec2 plan_dy = vec2(dot(at_dy.xz, way), dot(at_dy.xz, across));
    vec2 face_dx = dFdx(wall_at);
    vec2 face_dy = dFdy(wall_at);
    vec2 flat_dx = plan_dx / size;
    vec2 flat_dy = plan_dy / size;
    vec2 wall_dx = face_dx / size;
    vec2 wall_dy = face_dy / size;
    vec2 below = relief.under.xy;
    float strength = relief.under.z;
    float level = smoothstep(0.55, 0.8, abs(n.y));

    vec2 panel_dx = dFdx(tint.rg);
    vec2 panel_dy = dFdy(tint.rg);
    Look found;
    vec3 shine = vec3(0.0);
    if (tint.a >= 2.0 || relief.mean.w > 0.5) {
        // A leaf or a blade of its own, or the plain version for slow devices.
        found = Look((tint.a >= 2.0 ? vec3(1.0) : relief.mean.rgb), n, 0.62);
    } else if (kind == WATER) {
        // The metres down the stream and across it are in the tint, so that the waves run round its bends.
        vec2 p = tint.rg;
        float swift = tint.b;
        float time = seconds;
        float delta_m = 0.03;
        float here = waves(p, time);
        float fade = 1.0 / (1.0 + distance_m * distance_m * 0.004);
        vec2 slope = vec2(waves(p + vec2(delta_m, 0.0), time) - here, waves(p + vec2(0.0, delta_m), time) - here) / delta_m * relief.form.w * swift * fade;
        vec3 wave = normalize(n - right * slope.x - down * slope.y);
        // The bed is seen through it, bent by the waves and deeper than the surface.
        vec3 v = normalize(eye - at);
        float deep = relief.under.w;
        vec3 shift = (v - n * dot(v, n)) / max(dot(v, n), 0.25) * deep * 0.75;
        vec2 bed_at = (vec2(dot(at.xz, way), dot(at.xz, vec2(-way.y, way.x))) - vec2(dot(shift, right), dot(shift, down)) + slope * 0.12) / below;
        Look bed = look_under(bed_at, plan_dx / below, plan_dy / below, right, down, n, 0.6);
        // Light that the waves gather on the bed.
        float glints = pow(clamp(here * 0.62, 0.0, 1.0), 5.0) * 0.5 * fade;
        vec3 through = exp(-vec3(3.4, 2.1, 2.5) * deep * (1.0 + 0.6 / max(dot(v, n), 0.3)));
        vec3 murk = vec3(0.018, 0.028, 0.022);
        float mirror = 0.02 + 0.98 * pow(1.0 - max(dot(wave, v), 0.0), 5.0);
        // Foam where the waves are steepest.
        float foam = smoothstep(0.86, 1.05, here * 0.55 + rough_noise(p * 2.0 - vec2(time * 0.6, 0.0)) * 0.55) * 0.35 * fade * smoothstep(0.7, 1.6, swift);
        vec3 colour = mix(bed.colour * (1.0 + glints) * through + murk, vec3(0.62, 0.68, 0.69), foam) * (1.0 - mirror);
        found = Look(colour, wave, mix(0.07, 0.6, foam));
        shine = relief.sky.rgb * mirror;
    } else if (kind == FALL) {
        float time = seconds;
        vec2 p = wall_at;
        // Threads of water that get longer and whiter as they fall.
        float sway = (mft_noise(vec2(p.x * 3.0, p.y * 1.5 - time * 2.0)) - 0.5) * 0.12;
        float thread = mft_noise(vec2((p.x + sway) * 26.0, p.y * 2.2 - time * 5.5)) * 0.6 + mft_noise(vec2((p.x + sway) * 61.0, p.y * 5.0 - time * 9.0)) * 0.4;
        float share = smoothstep(0.38, 0.72, thread);
        vec3 wet = textureGrad(under_colour, p / below, face_dx / below, face_dy / below).rgb * 0.45;
        vec3 tilt = side * (thread - 0.5) * 1.2;
        found = Look(mix(wet, vec3(0.60, 0.67, 0.69), share), normalize(n + tilt), mix(0.12, 0.45, share));
        shine = relief.sky.rgb * 0.25 * (1.0 - share);
    } else if (kind == PANEL) {
        vec3 axis = abs(dot(n, z_axis)) > 0.5 ? x_axis : z_axis;
        vec3 vertical = vec3(0.0, -1.0, 0.0);
        Look wide = look(clamp(tint.rg / size, 0.003, 0.997), panel_dx / size, panel_dy / size, axis, vertical, n, strength);
        vec2 inset_uv = (tint.rg - vec2(4.05, 0.0)) / below;
        Look inset = look_under(clamp(inset_uv, 0.003, 0.997), panel_dx / below, panel_dy / below, axis, vertical, n, strength);
        float margin = min(min(inset_uv.x, 1.0 - inset_uv.x), 1.0 - inset_uv.y);
        found = blend(wide, inset, smoothstep(0.0, 0.085, margin));
    } else if (kind == WEATHERED) {
        bool horizontal = level > 0.5;
        vec2 uv = horizontal ? flat_uv : wall_uv;
        vec2 dx = horizontal ? flat_dx : wall_dx;
        vec2 dy = horizontal ? flat_dy : wall_dy;
        vec3 u = horizontal ? right : side;
        vec3 v = horizontal ? down : vec3(0.0, -1.0, 0.0);
        vec2 shift = vec2(mft_noise(uv * 0.39), mft_noise(uv * 0.43 + 8.5));
        Look one = look(uv + shift, dx, dy, u, v, n, strength);
        Look two = look(0.37 - uv * 0.83 + shift.yx, -dx * 0.83, -dy * 0.83, -u, -v, n, strength);
        found = blend(one, two, smoothstep(0.3, 0.7, mft_noise(uv * 0.62)));
        vec2 metres = horizontal ? flat_at : wall_at;
        found.colour *= 1.0 + relief.form.w * 1.3 * (rough_noise(metres * 1.85) - 0.5);
        found.colour *= 1.0 - relief.form.w * smoothstep(0.46, 0.85, rough_noise(metres * vec2(7.0, 1.8))) * 0.58;
    } else if (kind == ROUND) {
        // From three sides, by which way it faces.
        vec3 share = pow(abs(vec3(dot(n, x_axis), n.y, dot(n, z_axis))), vec3(4.0));
        vec3 w = share / (share.x + share.y + share.z);
        Look a = look(at.zy * vec2(1.0, -1.0) / size, at_dx.zy / size, at_dy.zy / size, z_axis, vec3(0.0, -1.0, 0.0), n, strength);
        Look b = look(at.xz / size, at_dx.xz / size, at_dy.xz / size, x_axis, z_axis, n, strength);
        Look c = look(at.xy * vec2(1.0, -1.0) / size, at_dx.xy / size, at_dy.xy / size, x_axis, vec3(0.0, -1.0, 0.0), n, strength);
        found = Look(a.colour * w.x + b.colour * w.y + c.colour * w.z, normalize(a.normal * w.x + b.normal * w.y + c.normal * w.z), a.roughness * w.x + b.roughness * w.y + c.roughness * w.z);
        // Moss, Piedmont white/ochre lichen, and damp darkening on shaded lower faces.
        float moss = smoothstep(0.55, 0.95, n.y) * smoothstep(0.50, 0.68, rough_noise(at.xz * 3.1)) * relief.form.w;
        found.colour = mix(found.colour, vec3(0.05, 0.085, 0.022), moss * 0.68);
        float lichen = smoothstep(0.73, 0.85, rough_noise(at.xz * 4.7 + vec2(at.y * 3.1, -at.y * 2.3))) * relief.form.w;
        float ochre = smoothstep(0.62, 0.78, mft_noise(at.xz * 6.5 + 11.4));
        vec3 lichen_col = mix(vec3(0.52, 0.54, 0.50), vec3(0.46, 0.36, 0.12), ochre * 0.55);
        found.colour = mix(found.colour, lichen_col, lichen * 0.42);
        float damp = (1.0 - smoothstep(-0.35, 0.25, n.y)) * 0.24 * relief.form.w;
        found.colour *= 1.0 - damp;
        found.roughness = mix(found.roughness, 0.32, damp);
    } else {
        Look wall = look(wall_uv, wall_dx, wall_dy, side, vec3(0.0, -1.0, 0.0), n, strength);
        Look floor = look(flat_uv, flat_dx, flat_dy, right, down, n, strength);
        found = blend(wall, floor, level);
        if (kind == GROUND) {
            // Golden-angle rotated second sample breaks up lawn grid repetition across wide bowls.
            mat2 rot = mat2(0.7374, -0.6755, 0.6755, 0.7374);
            vec2 rot_uv = (rot * flat_uv) * 0.73 + vec2(0.37, 0.61);
            vec2 rot_dx = (rot * flat_dx) * 0.73;
            vec2 rot_dy = (rot * flat_dy) * 0.73;
            vec3 r_right = right * 0.7374 + down * 0.6755;
            vec3 r_down = -right * 0.6755 + down * 0.7374;
            Look other = look(rot_uv, rot_dx, rot_dy, r_right, r_down, n, strength);
            found = blend(found, other, smoothstep(0.32, 0.68, rough_noise(at.xz * 0.55)));
        }
        // Wear. On slopes, winter leaf litter gathers heavily with domain-warped subtle Piedmont soil rills.
        Look under = look_under(flat_at.yx / below, plan_dx.yx / below, plan_dy.yx / below, down, right, n, strength);
        vec2 warp = vec2(mft_noise(at.xz * 0.31), mft_noise(at.xz * 0.31 + vec2(17.3, 9.1))) - 0.5;
        float spread = rough_noise(at.xz * 0.42 + warp * 0.9);
        if (kind == GROUND) {
            float steep = 1.0 - n.y;
            vec2 fall = normalize(vec2(dot(n, x_axis), dot(n, z_axis)) + vec2(1e-5, 0.0));
            float along = dot(at.xz, fall);
            float aside = dot(at.xz, vec2(-fall.y, fall.x));
            float rill = rough_noise(vec2(aside * 1.45 + warp.x * 1.8, along * 0.24 + warp.y * 0.6));
            float cut = smoothstep(0.64, 0.82, rill) * smoothstep(0.03, 0.12, steep) * relief.form.w;
            // On the steep banks winter oak/magnolia leaves blanket the slope.
            float bank_share = 0.36 * smoothstep(0.04, 0.14, steep);
            float litter = clamp(smoothstep(0.48, 0.62, bank_share + spread + (mft_noise(at.xz * 6.5) - 0.5) * 0.14), 0.0, 1.0) * relief.form.w;
            found = blend(found, under, litter);
            // Subtle muted Piedmont clay-humus soil in eroded patches.
            vec3 clay = vec3(0.15, 0.088, 0.052) * (0.7 + 0.65 * mft_noise(at.xz * 19.0));
            found.colour = mix(found.colour, clay, cut * 0.48);
            float bank = (mft_noise(vec2(aside * 1.45 + 0.12, along * 0.24)) - mft_noise(vec2(aside * 1.45 - 0.12, along * 0.24))) * 1.4 * cut;
            found.normal = normalize(found.normal - (x_axis * -fall.y + z_axis * fall.x) * bank);
            // Warm winter-dormant grass patches vs shaded emerald hollows.
            found.colour *= mix(vec3(0.84, 0.93, 0.78), vec3(1.22, 1.12, 0.80), rough_noise(at.xz * 0.13 + 4.0));
        } else {
            // On brick, concrete and stone: earth & moss in rough joints, dark vertical water streaks, and subtle wall lichen.
            float joint = smoothstep(0.60, 0.92, found.roughness);
            float dirt = level * smoothstep(0.50, 0.74, spread) * (0.22 + 0.78 * joint) * relief.form.w;
            found = blend(found, under, dirt);
            float joint_moss = level * joint * smoothstep(0.60, 0.80, rough_noise(at.xz * 2.4 + 5.2)) * relief.form.w;
            found.colour = mix(found.colour, vec3(0.055, 0.09, 0.025), joint_moss * 0.55);
            float streak = (1.0 - level) * smoothstep(0.55, 0.82, mft_noise(vec2(wall_at.x * 2.3, wall_at.y * 0.35))) * relief.form.w;
            found.colour *= 1.0 - 0.40 * streak;
            found.colour *= 0.84 + 0.32 * mft_noise((level > 0.5 ? at.xz : wall_at) * 0.7);
        }
    }

    float light = ((kind == WATER || kind == FALL) || tint.a >= 2.0 || relief.mean.w > 0.5 ? 1.0 : relief.under.w);
    vec3 shade = ((kind == WATER || kind == FALL) ? vec3(1.0) : (kind == PANEL ? vec3(tint.b) : tint.rgb));
    return Surface(found.colour * shade * light, found.normal, clamp(found.roughness, 0.06, 1.0), ((kind == WATER || kind == FALL) ? 0.5 : 0.42), shine);
}
