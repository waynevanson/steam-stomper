//! GPU mirror of the Eulerian fire simulation in `fire.rs`.
//!
//! One storage-buffer state is ping-ponged between `cur` and `nxt` for the
//! passes that cannot run in place. Every entry point dispatches over the
//! whole padded grid (or the whole output texture) with a bounds check, so the
//! host only has to loop over the entry points in simulation order.

const NUM_X: u32 = 98u;
const NUM_Y: u32 = 54u;
const CELLS: u32 = 5292u;
const COLS: u32 = 96u;
const ROWS: u32 = 52u;
const MAX_SWIRLS: u32 = 100u;
const TEXTURE_WIDTH: u32 = 384u;
const TEXTURE_HEIGHT: u32 = 208u;

struct Params {
    dt: f32,
    h: f32,
    burning: f32,
    heat: f32,
    choke: f32,
    gravity: f32,
    swirl_time_span: f32,
    swirl_omega: f32,
    swirl_damping_rate: f32,
    swirl_probability: f32,
    swirl_radius: f32,
    fire_cooling_rate: f32,
    smoke_cooling_rate: f32,
    lift: f32,
    bed_coverage: f32,
    acceleration_rate: f32,
    firebox_draft: f32,
}

struct State {
    u: array<f32, CELLS>,
    v: array<f32, CELLS>,
    t: array<f32, CELLS>,
}

struct Swirl {
    x: f32,
    y: f32,
    omega: f32,
    time: f32,
    // Sampled flow carried from the advection pass into the splat pass.
    u_adv: f32,
    v_adv: f32,
}

struct Control {
    // Two compacted swirl lists; `current` selects the active one for this step.
    lists: array<array<Swirl, MAX_SWIRLS>, 2>,
    current: u32,
    active_count: u32,
    tick: u32,
    // Atomic append cursor for the next compacted list.
    spawn_next: atomic<u32>,
}

@group(0) @binding(0) var<storage, read_write> cur: State;
@group(0) @binding(1) var<storage, read_write> nxt: State;
@group(0) @binding(2) var<storage, read_write> control: Control;
@group(0) @binding(3) var<uniform> params: Params;
@group(0) @binding(4) var out_texture: texture_storage_2d<rgba16float, write>;

fn hash_u32(input: u32) -> u32 {
    var v = input;
    v = v ^ (v >> 16u);
    v = v * 0x7feb352du;
    v = v ^ (v >> 15u);
    v = v * 0x846ca68bu;
    v = v ^ (v >> 16u);
    return v;
}

fn cell_index(i: u32, j: u32) -> u32 {
    return i * NUM_Y + j;
}

fn cell_i(idx: u32) -> u32 {
    return idx / NUM_Y;
}

fn cell_j(idx: u32) -> u32 {
    return idx % NUM_Y;
}

// --- Bilinear sampling of the staggered fields, matching `sample_field` ------

fn sample_u(x_in: f32, y_in: f32) -> f32 {
    let h = params.h;
    let h1 = 1.0 / h;
    let x = clamp(x_in, h, f32(NUM_X) * h);
    let y = clamp(y_in, h, f32(NUM_Y) * h);
    let dy = 0.5 * h;
    let x0 = clamp(i32(floor((x - 0.0) * h1)), 0, i32(NUM_X) - 1);
    let tx = ((x - 0.0) - f32(x0) * h) * h1;
    let x1 = min(x0 + 1, i32(NUM_X) - 1);
    let y0 = clamp(i32(floor((y - dy) * h1)), 0, i32(NUM_Y) - 1);
    let ty = ((y - dy) - f32(y0) * h) * h1;
    let y1 = min(y0 + 1, i32(NUM_Y) - 1);
    let sx = 1.0 - tx;
    let sy = 1.0 - ty;
    let ix0 = u32(x0) * NUM_Y;
    let ix1 = u32(x1) * NUM_Y;
    let iy0 = u32(y0);
    let iy1 = u32(y1);
    return sx * sy * cur.u[ix0 + iy0]
        + tx * sy * cur.u[ix1 + iy0]
        + tx * ty * cur.u[ix1 + iy1]
        + sx * ty * cur.u[ix0 + iy1];
}

fn sample_v(x_in: f32, y_in: f32) -> f32 {
    let h = params.h;
    let h1 = 1.0 / h;
    let x = clamp(x_in, h, f32(NUM_X) * h);
    let y = clamp(y_in, h, f32(NUM_Y) * h);
    let dx = 0.5 * h;
    let x0 = clamp(i32(floor((x - dx) * h1)), 0, i32(NUM_X) - 1);
    let tx = ((x - dx) - f32(x0) * h) * h1;
    let x1 = min(x0 + 1, i32(NUM_X) - 1);
    let y0 = clamp(i32(floor((y - 0.0) * h1)), 0, i32(NUM_Y) - 1);
    let ty = ((y - 0.0) - f32(y0) * h) * h1;
    let y1 = min(y0 + 1, i32(NUM_Y) - 1);
    let sx = 1.0 - tx;
    let sy = 1.0 - ty;
    let ix0 = u32(x0) * NUM_Y;
    let ix1 = u32(x1) * NUM_Y;
    let iy0 = u32(y0);
    let iy1 = u32(y1);
    return sx * sy * cur.v[ix0 + iy0]
        + tx * sy * cur.v[ix1 + iy0]
        + tx * ty * cur.v[ix1 + iy1]
        + sx * ty * cur.v[ix0 + iy1];
}

fn sample_t(x_in: f32, y_in: f32) -> f32 {
    let h = params.h;
    let h1 = 1.0 / h;
    let x = clamp(x_in, h, f32(NUM_X) * h);
    let y = clamp(y_in, h, f32(NUM_Y) * h);
    let dx = 0.5 * h;
    let dy = 0.5 * h;
    let x0 = clamp(i32(floor((x - dx) * h1)), 0, i32(NUM_X) - 1);
    let tx = ((x - dx) - f32(x0) * h) * h1;
    let x1 = min(x0 + 1, i32(NUM_X) - 1);
    let y0 = clamp(i32(floor((y - dy) * h1)), 0, i32(NUM_Y) - 1);
    let ty = ((y - dy) - f32(y0) * h) * h1;
    let y1 = min(y0 + 1, i32(NUM_Y) - 1);
    let sx = 1.0 - tx;
    let sy = 1.0 - ty;
    let ix0 = u32(x0) * NUM_Y;
    let ix1 = u32(x1) * NUM_Y;
    let iy0 = u32(y0);
    let iy1 = u32(y1);
    return sx * sy * cur.t[ix0 + iy0]
        + tx * sy * cur.t[ix1 + iy0]
        + tx * ty * cur.t[ix1 + iy1]
        + sx * ty * cur.t[ix0 + iy1];
}

// --- Solver passes ----------------------------------------------------------

fn solve_cell(i: u32, j: u32) {
    let idx = cell_index(i, j);
    let right = idx + NUM_Y;
    let div = cur.u[right] - cur.u[idx] + cur.v[idx + 1u] - cur.v[idx];
    let p = -div / 4.0 * 1.9;
    cur.u[idx] -= p;
    cur.u[right] += p;
    cur.v[idx] -= p;
    cur.v[idx + 1u] += p;
}

@compute @workgroup_size(64)
fn solve_red(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= CELLS) {
        return;
    }
    let i = cell_i(idx);
    let j = cell_j(idx);
    if (i >= 1u && i < NUM_X - 1u && j >= 1u && j < NUM_Y - 1u && ((i + j) & 1u) == 0u) {
        solve_cell(i, j);
    }
}

@compute @workgroup_size(64)
fn solve_blue(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= CELLS) {
        return;
    }
    let i = cell_i(idx);
    let j = cell_j(idx);
    if (i >= 1u && i < NUM_X - 1u && j >= 1u && j < NUM_Y - 1u && ((i + j) & 1u) == 1u) {
        solve_cell(i, j);
    }
}

@compute @workgroup_size(64)
fn extrapolate(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= CELLS) {
        return;
    }
    let i = cell_i(idx);
    let j = cell_j(idx);
    if (j == 0u) {
        cur.u[idx] = cur.u[i * NUM_Y + 1u];
    }
    if (j == NUM_Y - 1u) {
        cur.u[idx] = cur.u[i * NUM_Y + (NUM_Y - 2u)];
    }
    if (i == 0u) {
        cur.v[idx] = cur.v[NUM_Y + j];
    }
    if (i == NUM_X - 1u) {
        cur.v[idx] = cur.v[(NUM_X - 2u) * NUM_Y + j];
    }
}

@compute @workgroup_size(64)
fn advect_vel(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= CELLS) {
        return;
    }
    let i = cell_i(idx);
    let j = cell_j(idx);
    nxt.u[idx] = cur.u[idx];
    nxt.v[idx] = cur.v[idx];
    nxt.t[idx] = cur.t[idx];

    let n = NUM_Y;
    if (i >= 1u && j >= 1u && j < NUM_Y - 1u) {
        let x = f32(i) * params.h;
        let y = f32(j) * params.h + 0.5 * params.h;
        let u = cur.u[idx];
        let im1 = (i - 1u) * n;
        let ip0 = i * n;
        let v = (cur.v[im1 + j] + cur.v[ip0 + j] + cur.v[im1 + j + 1u] + cur.v[ip0 + j + 1u]) * 0.25;
        nxt.u[idx] = sample_u(x - params.dt * u, y - params.dt * v);
    }

    if (i >= 1u && i < NUM_X - 1u && j >= 1u) {
        let x = f32(i) * params.h + 0.5 * params.h;
        let y = f32(j) * params.h;
        let ip0 = i * n;
        let ip1 = (i + 1u) * n;
        let u = (cur.u[ip0 + j - 1u] + cur.u[ip0 + j] + cur.u[ip1 + j - 1u] + cur.u[ip1 + j]) * 0.25;
        let v = cur.v[idx];
        nxt.v[idx] = sample_v(x - params.dt * u, y - params.dt * v);
    }
}

@compute @workgroup_size(64)
fn advect_temp(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx == 0u) {
        control.tick = control.tick + 1u;
    }
    if (idx >= CELLS) {
        return;
    }
    let i = cell_i(idx);
    let j = cell_j(idx);
    nxt.u[idx] = cur.u[idx];
    nxt.v[idx] = cur.v[idx];
    nxt.t[idx] = cur.t[idx];
    if (i >= 1u && i < NUM_X - 1u && j >= 1u && j < NUM_Y - 1u) {
        let u = (cur.u[idx] + cur.u[idx + NUM_Y]) * 0.5;
        let v = (cur.v[idx] + cur.v[idx + 1u]) * 0.5;
        let x = f32(i) * params.h + 0.5 * params.h - params.dt * u;
        let y = f32(j) * params.h + 0.5 * params.h - params.dt * v;
        nxt.t[idx] = sample_t(x, y);
    }

    // Age and advect the active swirls into the next compacted list.
    if (idx < MAX_SWIRLS) {
        let count = min(control.active_count, MAX_SWIRLS);
        if (idx < count) {
            let source_list = control.current;
            let dest_list = 1u - source_list;
            var swirl = control.lists[source_list][idx];
            swirl.time = swirl.time - params.dt;
            if (swirl.time > 0.0) {
                let damping = 1.0 - params.swirl_damping_rate * params.dt;
                let swirl_u = damping * sample_u(swirl.x, swirl.y);
                let swirl_v = damping * sample_v(swirl.x, swirl.y);
                let max_x = f32(NUM_X - 1u) * params.h;
                let max_y = f32(NUM_Y - 1u) * params.h;
                swirl.x = clamp(swirl.x + swirl_u * params.dt, params.h, max_x);
                swirl.y = clamp(swirl.y + swirl_v * params.dt, params.h, max_y);
                swirl.u_adv = swirl_u;
                swirl.v_adv = swirl_v;
                let slot = atomicAdd(&control.spawn_next, 1u);
                if (slot < MAX_SWIRLS) {
                    control.lists[dest_list][slot] = swirl;
                }
            }
        }
    }
}

// --- Fire update passes -----------------------------------------------------

@compute @workgroup_size(64)
fn splat_swirls(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= CELLS) {
        return;
    }
    let i = cell_i(idx);
    let j = cell_j(idx);
    let h = params.h;
    let radius = params.swirl_radius;
    let radius2 = radius * radius;
    let core2 = 0.64 * radius2;
    let count = min(atomicLoad(&control.spawn_next), MAX_SWIRLS);
    let list = 1u - control.current;
    var u = cur.u[idx];
    var v = cur.v[idx];
    let ux = f32(i) * h;
    let uy = (f32(j) + 0.5) * h;
    let vx = (f32(i) + 0.5) * h;
    let vy = f32(j) * h;
    for (var slot = 0u; slot < count; slot = slot + 1u) {
        let swirl = control.lists[list][slot];
        let rx = ux - swirl.x;
        let ry = uy - swirl.y;
        if (abs(rx) < radius && abs(ry) < radius) {
            let r2 = rx * rx + ry * ry;
            if (r2 < radius2) {
                var s = 1.0;
                if (r2 > core2) {
                    s = 5.0 - 5.0 / radius * sqrt(r2);
                }
                u += (ry * swirl.omega + swirl.u_adv - u) * s;
            }
        }
        let rx2 = vx - swirl.x;
        let ry2 = vy - swirl.y;
        if (abs(rx2) < radius && abs(ry2) < radius) {
            let r2 = rx2 * rx2 + ry2 * ry2;
            if (r2 < radius2) {
                var s2 = 1.0;
                if (r2 > core2) {
                    s2 = 5.0 - 5.0 / radius * sqrt(r2);
                }
                v += (-rx2 * swirl.omega + swirl.v_adv - v) * s2;
            }
        }
    }
    cur.u[idx] = u;
    cur.v[idx] = v;
}

fn bed_height(i: u32) -> u32 {
    if (params.burning < 0.5 || params.heat <= 0.0) {
        return 0u;
    }
    if (i == 0u || i >= NUM_X - 1u) {
        return 0u;
    }
    let half_span = 0.5 * params.bed_coverage * f32(COLS);
    if (half_span <= 0.5) {
        return 0u;
    }
    let center = f32(NUM_X) * 0.5;
    let dist = abs((f32(i) + 0.5) - center);
    if (dist > half_span) {
        return 0u;
    }
    let taper = 1.0 - dist / half_span;
    var height = 2u;
    if (taper > 0.25) {
        height = 3u;
    }
    if (taper > 0.65 && params.choke > 0.45) {
        height = 4u;
    }
    return height;
}

@compute @workgroup_size(64)
fn cool_ignite_spawn(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= CELLS) {
        return;
    }
    let i = cell_i(idx);
    let j = cell_j(idx);
    let h = params.h;
    let fire_cooling = params.fire_cooling_rate * params.dt;
    let smoke_cooling = params.smoke_cooling_rate * (1.0 - 0.35 * params.choke) * params.dt;
    var temp = cur.t[idx];
    let cooling = select(smoke_cooling, fire_cooling, temp >= 0.3);
    temp = max(temp - cooling, 0.0);

    let rows = bed_height(i);
    if (rows > 0u && j <= rows) {
        temp = 1.0;
        let probability = params.swirl_probability * h * h * (0.5 + 0.5 * params.heat);
        let tick = control.tick;
        let cell_hash = hash_u32(idx * 0x9e3779b1u + tick * 0x85ebca77u + 0x1b873593u);
        let roll = f32(cell_hash >> 8u) / 16777216.0;
        if (roll < probability) {
            let slot = atomicAdd(&control.spawn_next, 1u);
            if (slot < MAX_SWIRLS) {
                let omega_hash = hash_u32(cell_hash ^ 0x68e31da4u);
                let signed = f32(omega_hash >> 8u) / 16777216.0 * 2.0 - 1.0;
                control.lists[1u - control.current][slot] = Swirl(
                    f32(i) * h,
                    f32(j) * h,
                    signed * params.swirl_omega,
                    params.swirl_time_span,
                    0.0,
                    0.0,
                );
            }
        }
    }
    cur.t[idx] = temp;
}

@compute @workgroup_size(64)
fn smooth_front(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx == 0u) {
        let produced = min(atomicLoad(&control.spawn_next), MAX_SWIRLS);
        control.current = 1u - control.current;
        control.active_count = produced;
        atomicStore(&control.spawn_next, 0u);
    }
    if (idx >= CELLS) {
        return;
    }
    let i = cell_i(idx);
    let j = cell_j(idx);
    nxt.u[idx] = cur.u[idx];

    // Lift and draft act on the pre-smoothing temperature field, then the
    // next step's gravity is folded into the same copy so no separate
    // integrate pass is needed.
    let above = cur.t[idx];
    let below = select(0.0, cur.t[idx - 1u], j > 0u);
    let avg = 0.5 * (above + below);
    let lift = params.lift * (0.45 + 0.55 * params.heat);
    let draft = params.firebox_draft * params.heat;
    let target_v = avg * lift + draft * max(1.0 - avg, 0.0);
    let acceleration = params.acceleration_rate * params.dt;
    let lifted_v = cur.v[idx] + (target_v - cur.v[idx]) * acceleration;
    nxt.v[idx] = lifted_v + params.gravity * params.dt;

    var temp = cur.t[idx];
    if (i >= 1u && i < NUM_X - 1u && j >= 1u && j < NUM_Y - 1u && temp == 1.0) {
        let left = (i - 1u) * NUM_Y;
        let right = (i + 1u) * NUM_Y;
        temp = (cur.t[left + j - 1u]
            + cur.t[right + j - 1u]
            + cur.t[right + j + 1u]
            + cur.t[left + j + 1u]) * 0.25;
    }
    nxt.t[idx] = temp;
}

// --- Colour ramp ------------------------------------------------------------

// The CPU pipeline writes sRGB bytes into an sRGB texture that the UI samples
// as linear. Here we interpolate the same sRGB stop values but hand the UI
// linear colour from an Rgba16Float texture, which displays identically.
// The stops are unrolled: a dynamically indexed const array inside a loop is
// lowered poorly and costs ~25x more than this chain.
fn ramp_srgb(value: f32) -> vec3<f32> {
    let val = clamp(value, 0.0, 1.0);
    if (val <= 0.18) {
        let s = clamp(val / 0.18, 0.0, 1.0);
        return mix(vec3<f32>(0.090, 0.059, 0.039), vec3<f32>(0.235, 0.122, 0.086), s);
    }
    if (val <= 0.30) {
        let s = clamp((val - 0.18) / 0.12, 0.0, 1.0);
        return mix(vec3<f32>(0.235, 0.122, 0.086), vec3<f32>(0.356, 0.271, 0.184), s);
    }
    if (val <= 0.40) {
        let s = clamp((val - 0.30) / 0.10, 0.0, 1.0);
        return mix(vec3<f32>(0.356, 0.271, 0.184), vec3<f32>(0.490, 0.145, 0.090), s);
    }
    if (val <= 0.56) {
        let s = clamp((val - 0.40) / 0.16, 0.0, 1.0);
        return mix(vec3<f32>(0.490, 0.145, 0.090), vec3<f32>(0.639, 0.165, 0.063), s);
    }
    if (val <= 0.74) {
        let s = clamp((val - 0.56) / 0.18, 0.0, 1.0);
        return mix(vec3<f32>(0.639, 0.165, 0.063), vec3<f32>(0.824, 0.396, 0.129), s);
    }
    if (val <= 0.90) {
        let s = clamp((val - 0.74) / 0.16, 0.0, 1.0);
        return mix(vec3<f32>(0.824, 0.396, 0.129), vec3<f32>(0.949, 0.639, 0.180), s);
    }
    let s = clamp((val - 0.90) / 0.10, 0.0, 1.0);
    return mix(vec3<f32>(0.949, 0.639, 0.180), vec3<f32>(0.949, 0.843, 0.624), s);
}

fn srgb_to_linear(c: f32) -> f32 {
    if (c <= 0.04045) {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

@compute @workgroup_size(256)
fn ramp(@builtin(global_invocation_id) gid: vec3<u32>) {
    let pixel = gid.x;
    if (pixel >= TEXTURE_WIDTH * TEXTURE_HEIGHT) {
        return;
    }
    let tx = pixel % TEXTURE_WIDTH;
    let ty = pixel / TEXTURE_WIDTH;
    let u = (f32(tx) + 0.5) / f32(TEXTURE_WIDTH);
    let v = 1.0 - (f32(ty) + 0.5) / f32(TEXTURE_HEIGHT);
    let cell_x = clamp(u * f32(COLS) - 0.5, 0.0, f32(COLS - 1u));
    let cell_y = clamp(v * f32(ROWS) - 0.5, 0.0, f32(ROWS - 1u));
    let x0 = u32(floor(cell_x));
    let y0 = u32(floor(cell_y));
    let x1 = min(x0 + 1u, COLS - 1u);
    let y1 = min(y0 + 1u, ROWS - 1u);
    let fx = cell_x - f32(x0);
    let fy = cell_y - f32(y0);
    let s00 = cur.t[(x0 + 1u) * NUM_Y + (y0 + 1u)];
    let s10 = cur.t[(x1 + 1u) * NUM_Y + (y0 + 1u)];
    let s01 = cur.t[(x0 + 1u) * NUM_Y + (y1 + 1u)];
    let s11 = cur.t[(x1 + 1u) * NUM_Y + (y1 + 1u)];
    let bottom = s00 * (1.0 - fx) + s10 * fx;
    let top = s01 * (1.0 - fx) + s11 * fx;
    let value = bottom * (1.0 - fy) + top * fy;
    let srgb = ramp_srgb(value);
    let linear = vec3<f32>(srgb_to_linear(srgb.x), srgb_to_linear(srgb.y), srgb_to_linear(srgb.z));
    let alpha = clamp(value / 0.18, 0.0, 1.0);
    textureStore(out_texture, vec2<i32>(i32(tx), i32(ty)), vec4<f32>(linear, alpha));
}
