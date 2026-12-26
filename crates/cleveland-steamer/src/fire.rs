//! Eulerian fire simulation, following Matthias Müller's Ten Minute Physics
//! tutorial 21, "How to write a fire simulator".
//!
//! The fluid lives on a staggered MAC grid: `u` is stored on vertical faces,
//! `v` on horizontal faces, and the temperature `t` in cell centres. Every
//! fixed step the solver
//!
//! 1. applies gravity, buoyancy, and turbulence from swirls,
//! 2. projects the velocity field to be divergence free,
//! 3. advects velocity and temperature along the field with semi-Lagrangian
//!    backtracing, and
//! 4. burns source cells and cools the temperature field.
//!
//! Temperature is rendered through an ink -> sepia smoke -> ember -> brass
//! ramp matched to the app's Victorian palette, with empty cells left
//! transparent over the firebox.

/// Gauss-Seidel iterations used to make the velocity field divergence free
/// each step.
const NUM_ITERATIONS: usize = 10;
/// Uniform downward acceleration in simulation units per second squared.
const GRAVITY: f32 = 0.0;

/// Upper bound on concurrent swirls.
const MAX_SWIRLS: usize = 100;
/// Lifetime of a swirl in seconds.
const SWIRL_TIME_SPAN: f32 = 1.0;
/// Maximum angular velocity of a swirl, in radians per second.
const SWIRL_OMEGA: f32 = 24.0;
/// Fraction of the sampled flow removed per second while advecting a swirl.
const SWIRL_DAMPING_RATE: f32 = 10.0;
/// Base probability weight for spawning swirls in burning cells.
const SWIRL_PROBABILITY: f32 = 6.4;
/// Radius of a swirl's velocity kernel in simulation units.
const SWIRL_RADIUS: f32 = 0.045;

/// Temperature lost per second by hot cells.
const FIRE_COOLING_RATE: f32 = 1.2;
/// Temperature lost per second by smoke cells below 0.3.
const SMOKE_COOLING_RATE: f32 = 0.3;
/// Buoyancy coefficient driving upward flow from temperature.
const LIFT: f32 = 2.9;
/// Fraction of the firebox floor the burning bed can span at full heat.
const BED_COVERAGE: f32 = 1.0;
/// Rate at which vertical velocity relaxes toward its target, per second.
const ACCELERATION_RATE: f32 = 6.0;
/// Fixed draft driving an upward flow in the firebox.
const FIREBOX_DRAFT: f32 = 0.5;

/// Interior simulation cells across the firebox.
pub const GRID_COLS: usize = 96;
/// Interior simulation cells up the firebox.
pub const GRID_ROWS: usize = 52;
/// Pixels per simulation cell in the rendered temperature texture. The field
/// is bilinearly interpolated at this resolution so flames render smoothly.
pub const TEXTURE_SCALE: u32 = 4;
/// Rendered texture width in pixels (`GRID_COLS * TEXTURE_SCALE`).
pub const TEXTURE_WIDTH: u32 = GRID_COLS as u32 * TEXTURE_SCALE;
/// Rendered texture height in pixels (`GRID_ROWS * TEXTURE_SCALE`).
pub const TEXTURE_HEIGHT: u32 = GRID_ROWS as u32 * TEXTURE_SCALE;
/// RGBA byte length of one rendered texture.
pub const TEXTURE_BYTES: usize = (TEXTURE_WIDTH * TEXTURE_HEIGHT * 4) as usize;

/// Total firebox simulation height in normalised units.
const SIM_HEIGHT: f32 = 1.0;

/// Live-adjustable parameters driving the fire fluid. The defaults match the
/// tuning constants above so tests, captures, and normal play are unchanged
/// until the debug panel overrides a field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireTuning {
    /// Uniform downward acceleration in simulation units per second squared.
    pub gravity: f32,
    /// Lifetime of a swirl in seconds.
    pub swirl_time_span: f32,
    /// Maximum angular velocity of a swirl, in radians per second.
    pub swirl_omega: f32,
    /// Fraction of the sampled flow removed per second while advecting a swirl.
    pub swirl_damping_rate: f32,
    /// Base probability weight for spawning swirls in burning cells.
    pub swirl_probability: f32,
    /// Radius of a swirl's velocity kernel in simulation units.
    pub swirl_radius: f32,
    /// Temperature lost per second by hot cells.
    pub fire_cooling_rate: f32,
    /// Temperature lost per second by smoke cells below 0.3.
    pub smoke_cooling_rate: f32,
    /// Buoyancy coefficient driving upward flow from temperature.
    pub lift: f32,
    /// Fraction of the firebox floor the burning bed can span at full heat.
    pub bed_coverage: f32,
    /// Rate at which vertical velocity relaxes toward its target, per second.
    pub acceleration_rate: f32,
    /// Fixed draft driving an upward flow in the firebox.
    pub firebox_draft: f32,
}

impl Default for FireTuning {
    fn default() -> Self {
        Self {
            gravity: GRAVITY,
            swirl_time_span: SWIRL_TIME_SPAN,
            swirl_omega: SWIRL_OMEGA,
            swirl_damping_rate: SWIRL_DAMPING_RATE,
            swirl_probability: SWIRL_PROBABILITY,
            swirl_radius: SWIRL_RADIUS,
            fire_cooling_rate: FIRE_COOLING_RATE,
            smoke_cooling_rate: SMOKE_COOLING_RATE,
            lift: LIFT,
            bed_coverage: BED_COVERAGE,
            acceleration_rate: ACCELERATION_RATE,
            firebox_draft: FIREBOX_DRAFT,
        }
    }
}

impl FireTuning {
    /// Effective lift coefficient at a firebox heat. Only this control and
    /// heat shape it.
    fn lift_for(&self, heat: f32) -> f32 {
        self.lift * (0.45 + 0.55 * heat)
    }

    /// Effective swirl spawn rate at a firebox heat. Only this control and
    /// heat shape it.
    fn swirl_probability_for(&self, h: f32, heat: f32) -> f32 {
        self.swirl_probability * h * h * (0.5 + 0.5 * heat)
    }

    /// Effective upward draft at a firebox heat. Only this control and heat
    /// shape it.
    fn draft_for(&self, heat: f32) -> f32 {
        self.firebox_draft * heat
    }
}

/// The firebox conditions that drive heat sources and turbulence.
#[derive(Clone, Copy, Debug, Default)]
pub struct FireInput {
    /// False when the fire is out; existing heat still cools and rises away.
    pub burning: bool,
    /// Normalised firebox heat in `0.0..=1.0`. Also scales the bed width.
    pub heat: f32,
    /// Normalised overfeed choke in `0.0..=1.0`.
    pub choke: f32,
}

impl FireInput {
    fn heat(&self) -> f32 {
        self.heat.clamp(0.0, 1.0)
    }

    fn choke(&self) -> f32 {
        self.choke.clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Swirl {
    x: f32,
    y: f32,
    omega: f32,
    time: f32,
}

#[derive(Clone, Copy)]
enum Field {
    U,
    V,
    T,
}

/// Small deterministic xorshift generator so captures and tests repeat.
#[derive(Clone, Debug)]
struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    fn next_f32(&mut self) -> f32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        ((x >> 40) as f32) / ((1u64 << 24) as f32)
    }

    fn signed(&mut self) -> f32 {
        self.next_f32() * 2.0 - 1.0
    }
}

/// The Eulerian fire fluid on its padded staggered grid.
#[derive(Clone, Debug)]
pub struct FireFluid {
    num_x: usize,
    num_y: usize,
    h: f32,
    u: Vec<f32>,
    v: Vec<f32>,
    new_u: Vec<f32>,
    new_v: Vec<f32>,
    s: Vec<f32>,
    t: Vec<f32>,
    new_t: Vec<f32>,
    swirls: Vec<Swirl>,
    rng: Rng,
    tuning: FireTuning,
}

impl Default for FireFluid {
    fn default() -> Self {
        Self::new(GRID_COLS, GRID_ROWS, SIM_HEIGHT / GRID_ROWS as f32)
    }
}

impl FireFluid {
    /// Create a fluid with `cols` by `rows` interior cells of width `h`.
    /// The grid is padded by one ghost cell on each side, as in the tutorial.
    pub fn new(cols: usize, rows: usize, h: f32) -> Self {
        let num_x = cols + 2;
        let num_y = rows + 2;
        let num_cells = num_x * num_y;
        Self {
            num_x,
            num_y,
            h,
            u: vec![0.0; num_cells],
            v: vec![0.0; num_cells],
            new_u: vec![0.0; num_cells],
            new_v: vec![0.0; num_cells],
            s: vec![1.0; num_cells],
            t: vec![0.0; num_cells],
            new_t: vec![0.0; num_cells],
            swirls: Vec::with_capacity(MAX_SWIRLS),
            rng: Rng::new(0x5EED_F1AE_2026_0001),
            tuning: FireTuning::default(),
        }
    }

    /// The live tuning values driving this fluid.
    #[cfg(any(debug_assertions, test))]
    pub fn tuning(&self) -> FireTuning {
        self.tuning
    }

    /// Replace the live tuning values; [`FireTuning::default`] restores the
    /// compiled constants.
    #[cfg(any(debug_assertions, test))]
    pub fn set_tuning(&mut self, tuning: FireTuning) {
        self.tuning = tuning;
    }

    #[cfg(test)]
    #[inline]
    fn idx(&self, i: usize, j: usize) -> usize {
        i * self.num_y + j
    }

    /// Add uniform vertical acceleration, such as gravity.
    fn integrate(&mut self, dt: f32, gravity: f32) {
        let n = self.num_y;
        for i in 1..self.num_x {
            for j in 1..self.num_y - 1 {
                let idx = i * n + j;
                if self.s[idx] != 0.0 && self.s[i * n + j - 1] != 0.0 {
                    self.v[idx] += gravity * dt;
                }
            }
        }
    }

    /// Gauss-Seidel pressure relaxation that makes every fluid cell
    /// divergence free, with over-relaxation as in the tutorial.
    fn solve_incompressibility(&mut self, num_iters: usize, _dt: f32) {
        let n = self.num_y;
        let over_relaxation = 1.9_f32;
        for _ in 0..num_iters {
            for i in 1..self.num_x - 1 {
                for j in 1..self.num_y - 1 {
                    let idx = i * n + j;
                    if self.s[idx] == 0.0 {
                        continue;
                    }
                    let sx0 = self.s[(i - 1) * n + j];
                    let sx1 = self.s[(i + 1) * n + j];
                    let sy0 = self.s[i * n + j - 1];
                    let sy1 = self.s[i * n + j + 1];
                    let s = sx0 + sx1 + sy0 + sy1;
                    if s == 0.0 {
                        continue;
                    }
                    let div =
                        self.u[(i + 1) * n + j] - self.u[idx] + self.v[i * n + j + 1] - self.v[idx];
                    let p = -div / s * over_relaxation;
                    self.u[idx] -= sx0 * p;
                    self.u[(i + 1) * n + j] += sx1 * p;
                    self.v[idx] -= sy0 * p;
                    self.v[i * n + j + 1] += sy1 * p;
                }
            }
        }
    }

    /// Copy boundary tangential velocities from their interior neighbours.
    fn extrapolate(&mut self) {
        let n = self.num_y;
        for i in 0..self.num_x {
            self.u[i * n] = self.u[i * n + 1];
            self.u[i * n + self.num_y - 1] = self.u[i * n + self.num_y - 2];
        }
        for j in 0..self.num_y {
            self.v[j] = self.v[n + j];
            self.v[(self.num_x - 1) * n + j] = self.v[(self.num_x - 2) * n + j];
        }
    }

    /// Bilinear sample of a staggered quantity at world position `(x, y)`.
    fn sample_field(&self, x: f32, y: f32, field: Field) -> f32 {
        let n = self.num_y;
        let h = self.h;
        let h1 = 1.0 / h;
        let h2 = 0.5 * h;

        let x = x.clamp(h, self.num_x as f32 * h);
        let y = y.clamp(h, self.num_y as f32 * h);

        let (values, dx, dy) = match field {
            Field::U => (&self.u, 0.0, h2),
            Field::V => (&self.v, h2, 0.0),
            Field::T => (&self.t, h2, h2),
        };

        let x0 = (((x - dx) * h1).floor() as isize).clamp(0, self.num_x as isize - 1) as usize;
        let tx = ((x - dx) - x0 as f32 * h) * h1;
        let x1 = (x0 + 1).min(self.num_x - 1);

        let y0 = (((y - dy) * h1).floor() as isize).clamp(0, self.num_y as isize - 1) as usize;
        let ty = ((y - dy) - y0 as f32 * h) * h1;
        let y1 = (y0 + 1).min(self.num_y - 1);

        let sx = 1.0 - tx;
        let sy = 1.0 - ty;

        sx * sy * values[x0 * n + y0]
            + tx * sy * values[x1 * n + y0]
            + tx * ty * values[x1 * n + y1]
            + sx * ty * values[x0 * n + y1]
    }

    fn avg_u(&self, i: usize, j: usize) -> f32 {
        let n = self.num_y;
        (self.u[i * n + j - 1]
            + self.u[i * n + j]
            + self.u[(i + 1) * n + j - 1]
            + self.u[(i + 1) * n + j])
            * 0.25
    }

    fn avg_v(&self, i: usize, j: usize) -> f32 {
        let n = self.num_y;
        (self.v[(i - 1) * n + j]
            + self.v[i * n + j]
            + self.v[(i - 1) * n + j + 1]
            + self.v[i * n + j + 1])
            * 0.25
    }

    /// Semi-Lagrangian velocity advection: trace each face velocity backward
    /// along the field and interpolate its old value.
    fn advect_vel(&mut self, dt: f32) {
        self.new_u.copy_from_slice(&self.u);
        self.new_v.copy_from_slice(&self.v);

        let n = self.num_y;
        let h = self.h;
        let h2 = 0.5 * h;

        for i in 1..self.num_x {
            for j in 1..self.num_y {
                let idx = i * n + j;

                // u component
                if self.s[idx] != 0.0 && self.s[(i - 1) * n + j] != 0.0 && j < self.num_y - 1 {
                    let x = i as f32 * h;
                    let y = j as f32 * h + h2;
                    let u = self.u[idx];
                    let v = self.avg_v(i, j);
                    let x = x - dt * u;
                    let y = y - dt * v;
                    self.new_u[idx] = self.sample_field(x, y, Field::U);
                }

                // v component
                if self.s[idx] != 0.0 && self.s[i * n + j - 1] != 0.0 && i < self.num_x - 1 {
                    let x = i as f32 * h + h2;
                    let y = j as f32 * h;
                    let u = self.avg_u(i, j);
                    let v = self.v[idx];
                    let x = x - dt * u;
                    let y = y - dt * v;
                    self.new_v[idx] = self.sample_field(x, y, Field::V);
                }
            }
        }

        self.u.copy_from_slice(&self.new_u);
        self.v.copy_from_slice(&self.new_v);
    }

    /// Semi-Lagrangian advection of the cell-centred temperature.
    fn advect_temperature(&mut self, dt: f32) {
        self.new_t.copy_from_slice(&self.t);

        let n = self.num_y;
        let h = self.h;
        let h2 = 0.5 * h;

        for i in 1..self.num_x - 1 {
            for j in 1..self.num_y - 1 {
                let idx = i * n + j;
                if self.s[idx] != 0.0 {
                    let u = (self.u[idx] + self.u[(i + 1) * n + j]) * 0.5;
                    let v = (self.v[idx] + self.v[i * n + j + 1]) * 0.5;
                    let x = i as f32 * h + h2 - dt * u;
                    let y = j as f32 * h + h2 - dt * v;
                    self.new_t[idx] = self.sample_field(x, y, Field::T);
                }
            }
        }

        self.t.copy_from_slice(&self.new_t);
    }

    /// How many burning rows sit above the firebox floor in each column.
    fn source_bed_rows(&self, input: &FireInput) -> Vec<usize> {
        let mut rows = vec![0usize; self.num_x];
        let heat = input.heat();
        if !input.burning || heat <= 0.0 {
            return rows;
        }
        let cols = self.num_x.saturating_sub(2);
        if cols == 0 {
            return rows;
        }

        // The fire bed widens with the firebox heat until it spans the floor.
        let coverage = self.tuning.bed_coverage * heat;
        let half_span = 0.5 * coverage * cols as f32;
        if half_span <= 0.5 {
            return rows;
        }
        let center = self.num_x as f32 * 0.5;
        for (i, row) in rows.iter_mut().enumerate().take(self.num_x - 1).skip(1) {
            let distance = ((i as f32 + 0.5) - center).abs();
            if distance > half_span {
                continue;
            }
            let taper = 1.0 - distance / half_span;
            let mut height = 2;
            if taper > 0.25 {
                height = 3;
            }
            if taper > 0.65 && input.choke() > 0.45 {
                height = 4;
            }
            *row = height;
        }
        rows
    }

    /// Advect and age swirls, bend the velocity field around them, cool the
    /// temperature, apply buoyancy, and re-ignite the burning coal bed.
    fn update_fire(&mut self, dt: f32, input: &FireInput) {
        let n = self.num_y;
        let h = self.h;
        let tuning = self.tuning;
        let heat = input.heat();
        let choke = input.choke();

        let swirl_damping = tuning.swirl_damping_rate * dt;
        let swirl_probability = tuning.swirl_probability_for(h, heat);
        let fire_cooling = tuning.fire_cooling_rate * dt;
        let smoke_cooling = tuning.smoke_cooling_rate * (1.0 - 0.35 * choke) * dt;
        let lift = tuning.lift_for(heat);
        let draft = tuning.draft_for(heat);
        let acceleration = tuning.acceleration_rate * dt;
        let kernel_radius = tuning.swirl_radius;

        // Age out old swirls.
        self.swirls.retain_mut(|swirl| {
            swirl.time -= dt;
            swirl.time > 0.0
        });

        // Advect swirls with the damped local flow and spin up the velocity
        // field around them.
        let max_x = (self.num_x - 1) as f32 * h;
        let max_y = (self.num_y - 1) as f32 * h;
        for nr in 0..self.swirls.len() {
            let mut swirl = self.swirls[nr];
            let swirl_u = (1.0 - swirl_damping) * self.sample_field(swirl.x, swirl.y, Field::U);
            let swirl_v = (1.0 - swirl_damping) * self.sample_field(swirl.x, swirl.y, Field::V);
            swirl.x = (swirl.x + swirl_u * dt).clamp(h, max_x);
            swirl.y = (swirl.y + swirl_v * dt).clamp(h, max_y);

            let omega = swirl.omega;
            let x0 = ((swirl.x - kernel_radius) / h).floor().max(0.0) as usize;
            let y0 = ((swirl.y - kernel_radius) / h).floor().max(0.0) as usize;
            let x1 = (((swirl.x + kernel_radius) / h).floor() as usize + 1).min(self.num_x - 1);
            let y1 = (((swirl.y + kernel_radius) / h).floor() as usize + 1).min(self.num_y - 1);

            for i in x0..=x1 {
                for j in y0..=y1 {
                    let idx = i * n + j;

                    let vx = i as f32 * h;
                    let vy = (j as f32 + 0.5) * h;
                    let rx = vx - swirl.x;
                    let ry = vy - swirl.y;
                    let r = (rx * rx + ry * ry).sqrt();
                    if r < kernel_radius {
                        let s = if r > 0.8 * kernel_radius {
                            5.0 - 5.0 / kernel_radius * r
                        } else {
                            1.0
                        };
                        let target = ry * omega + swirl_u;
                        self.u[idx] += (target - self.u[idx]) * s;
                    }

                    let vx = (i as f32 + 0.5) * h;
                    let vy = j as f32 * h;
                    let rx = vx - swirl.x;
                    let ry = vy - swirl.y;
                    let r = (rx * rx + ry * ry).sqrt();
                    if r < kernel_radius {
                        let s = if r > 0.8 * kernel_radius {
                            5.0 - 5.0 / kernel_radius * r
                        } else {
                            1.0
                        };
                        let target = -rx * omega + swirl_v;
                        self.v[idx] += (target - self.v[idx]) * s;
                    }
                }
            }

            self.swirls[nr] = swirl;
        }

        // Cool the temperature field and burn the coal bed.
        let bed_rows = self.source_bed_rows(input);
        for (i, source_rows) in bed_rows.iter().copied().enumerate() {
            for j in 0..self.num_y {
                let idx = i * n + j;
                let t = self.t[idx];

                let cooling = if t < 0.3 { smoke_cooling } else { fire_cooling };
                self.t[idx] = (t - cooling).max(0.0);

                if source_rows > 0 && j <= source_rows {
                    self.t[idx] = 1.0;
                    if self.swirls.len() < MAX_SWIRLS && self.rng.next_f32() < swirl_probability {
                        self.swirls.push(Swirl {
                            x: i as f32 * h,
                            y: j as f32 * h,
                            omega: self.rng.signed() * tuning.swirl_omega,
                            time: tuning.swirl_time_span,
                        });
                    }
                }
            }
        }

        // Drive every vertical face towards the lift target set by the hot
        // cell above it and the hot cell below it, plus the firebox draft
        // pulling cooler smoke upward.
        for i in 0..self.num_x {
            for j in 0..self.num_y {
                let idx = i * n + j;
                let above = self.t[idx];
                let below = if j > 0 { self.t[idx - 1] } else { 0.0 };
                let avg = 0.5 * (above + below);
                let target_v = avg * lift + draft * (1.0 - avg).max(0.0);
                let v = self.v[idx];
                self.v[idx] += (target_v - v) * acceleration;
            }
        }

        // Break the flat source row into a more organic flame front by
        // replacing fresh source cells with their diagonal average.
        for i in 1..self.num_x - 1 {
            for j in 1..self.num_y - 1 {
                let idx = i * n + j;
                if self.t[idx] == 1.0 {
                    let avg = (self.t[(i - 1) * n + j - 1]
                        + self.t[(i + 1) * n + j - 1]
                        + self.t[(i + 1) * n + j + 1]
                        + self.t[(i - 1) * n + j + 1])
                        * 0.25;
                    self.t[idx] = avg;
                }
            }
        }
    }

    /// Advance the fire simulation by one fixed step.
    pub fn simulate(&mut self, dt: f32, input: &FireInput) {
        let gravity = self.tuning.gravity;
        self.integrate(dt, gravity);
        self.solve_incompressibility(NUM_ITERATIONS, dt);
        self.extrapolate();
        self.advect_vel(dt);
        self.advect_temperature(dt);
        self.update_fire(dt, input);
    }

    /// Temperature at an interior cell, for tests and diagnostics.
    #[cfg(test)]
    pub fn temperature(&self, col: usize, row: usize) -> f32 {
        self.t[self.idx(col + 1, row + 1)]
    }

    /// Vertical face velocity at an interior column and row.
    #[cfg(test)]
    pub fn velocity_v(&self, col: usize, row: usize) -> f32 {
        self.v[self.idx(col + 1, row + 1)]
    }

    /// Bilinearly sample the interior temperature field at normalised `(u, v)`
    /// coordinates, where integer grid coordinates sit on cell centres.
    fn sample_temperature(&self, u: f32, v: f32) -> f32 {
        let cols = self.num_x - 2;
        let rows = self.num_y - 2;
        let cell_x = (u * cols as f32 - 0.5).clamp(0.0, (cols - 1) as f32);
        let cell_y = (v * rows as f32 - 0.5).clamp(0.0, (rows - 1) as f32);
        let x0 = cell_x.floor() as usize;
        let y0 = cell_y.floor() as usize;
        let x1 = (x0 + 1).min(cols - 1);
        let y1 = (y0 + 1).min(rows - 1);
        let fx = cell_x - x0 as f32;
        let fy = cell_y - y0 as f32;
        let sample = |col: usize, row: usize| self.t[(col + 1) * self.num_y + (row + 1)];
        let bottom = sample(x0, y0) * (1.0 - fx) + sample(x1, y0) * fx;
        let top = sample(x0, y1) * (1.0 - fx) + sample(x1, y1) * fx;
        bottom * (1.0 - fy) + top * fy
    }

    /// Render the interior temperature field into an RGBA pixel buffer,
    /// bilinearly resampled and masked to the arch of the firebox opening.
    pub fn render_into(&self, pixels: &mut [u8]) {
        let width = TEXTURE_WIDTH as usize;
        let height = TEXTURE_HEIGHT as usize;
        debug_assert_eq!(pixels.len(), width * height * 4);
        for ty in 0..height {
            let v = 1.0 - (ty as f32 + 0.5) / height as f32;
            for tx in 0..width {
                let base = (ty * width + tx) * 4;
                if !inside_arch_mask(tx, ty, width, height) {
                    pixels[base..base + 4].copy_from_slice(&[0, 0, 0, 0]);
                    continue;
                }
                let u = (tx as f32 + 0.5) / width as f32;
                let temperature = self.sample_temperature(u, v);
                let pixel = fire_rgba(temperature);
                pixels[base..base + 4].copy_from_slice(&pixel);
            }
        }
    }

    /// Copy the dynamic simulation state so it can be restored later.
    #[cfg_attr(not(debug_assertions), allow(dead_code))]
    pub(crate) fn snapshot(&self) -> FireFluidSnapshot {
        FireFluidSnapshot {
            u: self.u.clone(),
            v: self.v.clone(),
            t: self.t.clone(),
            swirls: self.swirls.clone(),
            rng_state: self.rng.state,
        }
    }

    /// Restore dynamic simulation state from a previous snapshot, keeping the
    /// current tuning values.
    #[cfg_attr(not(debug_assertions), allow(dead_code))]
    pub(crate) fn restore(&mut self, snapshot: &FireFluidSnapshot) {
        debug_assert_eq!(snapshot.u.len(), self.u.len());
        self.u.copy_from_slice(&snapshot.u);
        self.v.copy_from_slice(&snapshot.v);
        self.t.copy_from_slice(&snapshot.t);
        self.swirls.clone_from(&snapshot.swirls);
        self.rng.state = snapshot.rng_state;
    }
}

/// A restorable point in the fire simulation's fixed-step timeline.
#[cfg_attr(not(debug_assertions), allow(dead_code))]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FireFluidSnapshot {
    u: Vec<f32>,
    v: Vec<f32>,
    t: Vec<f32>,
    swirls: Vec<Swirl>,
    rng_state: u64,
}

/// Whether a texture pixel lies inside the firebox's arched content box.
/// The radii mirror the node's `BorderRadius::px(110, 110, 12, 12)` less its
/// five-pixel border, normalised against the firebox height.
fn inside_arch_mask(x: usize, y: usize, width: usize, height: usize) -> bool {
    let aspect = width as f32 / height as f32;
    let nx = (x as f32 + 0.5) / height as f32;
    let ny = (y as f32 + 0.5) / height as f32;
    if !(0.0..=aspect).contains(&nx) || !(0.0..=1.0).contains(&ny) {
        return false;
    }
    let top_radius = 105.0 / 122.0;
    let bottom_radius = 7.0 / 122.0;
    let corner_distance = |cx: f32, cy: f32, radius: f32| {
        let dx = nx - cx;
        let dy = ny - cy;
        dx * dx + dy * dy <= radius * radius
    };
    if nx < top_radius && ny < top_radius {
        return corner_distance(top_radius, top_radius, top_radius);
    }
    if nx > aspect - top_radius && ny < top_radius {
        return corner_distance(aspect - top_radius, top_radius, top_radius);
    }
    if nx < bottom_radius && ny > 1.0 - bottom_radius {
        return corner_distance(bottom_radius, 1.0 - bottom_radius, bottom_radius);
    }
    if nx > aspect - bottom_radius && ny > 1.0 - bottom_radius {
        return corner_distance(aspect - bottom_radius, 1.0 - bottom_radius, bottom_radius);
    }
    true
}

/// Temperature colour ramp re-tinted to the heritage palette: ink-dark
/// chimney smoke, muted sepia, oxblood ember, deep fire, amber, brass-gold,
/// and a faint parchment highlight at the hottest core.
/// Empty cells fade to transparent so the firebox and glow show through.
pub fn fire_rgba(value: f32) -> [u8; 4] {
    const STOPS: [(f32, [f32; 3]); 8] = [
        (0.00, [0.090, 0.059, 0.039]), // INK_DARK: smoke shadow
        (0.18, [0.235, 0.122, 0.086]), // FURNACE_MORTAR: warm charcoal
        (0.30, [0.356, 0.271, 0.184]), // muted sepia smoke
        (0.40, [0.490, 0.145, 0.090]), // EMBER: oxblood
        (0.56, [0.639, 0.165, 0.063]), // FIRE_DEEP
        (0.74, [0.824, 0.396, 0.129]), // burnished amber
        (0.90, [0.949, 0.639, 0.180]), // FIRE_HOT: brass-gold
        (1.00, [0.949, 0.843, 0.624]), // parchment highlight
    ];
    let val = value.clamp(0.0, 1.0);
    let mut color = STOPS[STOPS.len() - 1].1;
    for pair in STOPS.windows(2) {
        let (t0, c0) = pair[0];
        let (t1, c1) = pair[1];
        if val <= t1 {
            let s = ((val - t0) / (t1 - t0)).clamp(0.0, 1.0);
            color = [
                c0[0] + (c1[0] - c0[0]) * s,
                c0[1] + (c1[1] - c0[1]) * s,
                c0[2] + (c1[2] - c0[2]) * s,
            ];
            break;
        }
    }
    let alpha = (val / 0.18).clamp(0.0, 1.0);
    [
        (color[0] * 255.0).round().clamp(0.0, 255.0) as u8,
        (color[1] * 255.0).round().clamp(0.0, 255.0) as u8,
        (color[2] * 255.0).round().clamp(0.0, 255.0) as u8,
        (alpha * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hot_input() -> FireInput {
        FireInput {
            burning: true,
            heat: 0.98,
            choke: 0.0,
        }
    }

    fn max_divergence(fluid: &FireFluid) -> f32 {
        let n = fluid.num_y;
        let mut max = 0.0_f32;
        for i in 1..fluid.num_x - 1 {
            for j in 1..fluid.num_y - 1 {
                let idx = i * n + j;
                let div =
                    fluid.u[(i + 1) * n + j] - fluid.u[idx] + fluid.v[i * n + j + 1] - fluid.v[idx];
                max = max.max(div.abs());
            }
        }
        max
    }

    #[test]
    fn cold_firebox_stays_dark() {
        let mut fluid = FireFluid::default();
        let input = FireInput::default();
        for _ in 0..20 {
            fluid.simulate(1.0 / 60.0, &input);
        }
        for value in &fluid.t {
            assert_eq!(*value, 0.0);
        }
        let mut pixels = vec![0u8; TEXTURE_BYTES];
        fluid.render_into(&mut pixels);
        assert!(pixels.chunks_exact(4).all(|pixel| pixel[3] == 0));
    }

    #[test]
    fn burning_bed_rises_and_stays_finite() {
        let mut fluid = FireFluid::default();
        let input = hot_input();
        for _ in 0..60 {
            fluid.simulate(1.0 / 60.0, &input);
        }

        let center_col = GRID_COLS / 2;
        let bed_temp = fluid.temperature(center_col, 0);
        let upper_temp = (0..GRID_COLS)
            .map(|col| fluid.temperature(col, GRID_ROWS / 2))
            .fold(0.0_f32, f32::max);
        assert!(bed_temp > 0.0, "coal bed should be burning");
        assert!(
            upper_temp > 0.05,
            "heat should advect up into the firebox, got {upper_temp}"
        );

        let mut upward = 0.0_f32;
        for col in GRID_COLS / 2 - 6..GRID_COLS / 2 + 6 {
            upward = upward.max(fluid.velocity_v(col, 4));
        }
        assert!(upward > 0.0, "buoyancy should drive flow upward");

        for value in fluid.t.iter().chain(fluid.u.iter()).chain(fluid.v.iter()) {
            assert!(value.is_finite(), "simulation produced a non-finite value");
        }
        for value in &fluid.t {
            assert!((0.0..=1.0).contains(value));
        }
        assert!(!fluid.swirls.is_empty(), "fire should seed turbulence");
    }

    #[test]
    fn snapshot_restore_replays_identically() {
        let mut fluid = FireFluid::default();
        let input = hot_input();
        let start = fluid.snapshot();
        for _ in 0..30 {
            fluid.simulate(1.0 / 60.0, &input);
        }
        let expected = fluid.snapshot();

        fluid.restore(&start);
        for _ in 0..30 {
            fluid.simulate(1.0 / 60.0, &input);
        }
        assert_eq!(fluid.snapshot(), expected);
    }

    #[test]
    fn fire_bed_width_scales_with_heat() {
        let fluid = FireFluid::default();
        let width = |heat: f32| {
            let input = FireInput {
                burning: true,
                heat,
                choke: 0.0,
            };
            fluid
                .source_bed_rows(&input)
                .iter()
                .filter(|&&rows| rows > 0)
                .count()
        };
        let cold = width(0.25);
        let warm = width(0.5);
        let hot = width(1.0);
        assert!(cold > 0);
        assert!(warm > cold);
        assert!(hot > warm);
        assert_eq!(hot, GRID_COLS);
    }

    #[test]
    fn fire_controls_only_scale_with_heat() {
        let base = FireTuning::default();
        let drafty = FireTuning {
            firebox_draft: 2.0,
            ..base
        };
        let lifted = FireTuning { lift: 9.0, ..base };
        let swirling = FireTuning {
            swirl_probability: 20.0,
            ..base
        };
        let h = SIM_HEIGHT / GRID_ROWS as f32;
        let heat = 0.8;

        // Another control never changes a control's effective contribution.
        assert_eq!(base.lift_for(heat), drafty.lift_for(heat));
        assert_eq!(base.lift_for(heat), swirling.lift_for(heat));
        assert_eq!(
            base.swirl_probability_for(h, heat),
            drafty.swirl_probability_for(h, heat)
        );
        assert_eq!(
            base.swirl_probability_for(h, heat),
            lifted.swirl_probability_for(h, heat)
        );
        assert_eq!(base.draft_for(heat), lifted.draft_for(heat));
        assert_eq!(base.draft_for(heat), swirling.draft_for(heat));

        // All of them can scale with heat.
        assert!(base.lift_for(0.9) > base.lift_for(0.3));
        assert!(base.swirl_probability_for(h, 0.9) > base.swirl_probability_for(h, 0.3));
        assert!(base.draft_for(0.9) > base.draft_for(0.3));
        assert!(base.draft_for(0.0).abs() < 1e-9);
    }

    #[test]
    fn fire_tuning_overrides_the_simulation() {
        let mut normal = FireFluid::default();
        let mut tuned = FireFluid::default();
        tuned.set_tuning(FireTuning {
            lift: 0.0,
            swirl_probability: 0.0,
            fire_cooling_rate: 2.0,
            smoke_cooling_rate: 1.0,
            ..FireTuning::default()
        });
        for _ in 0..60 {
            normal.simulate(1.0 / 60.0, &hot_input());
            tuned.simulate(1.0 / 60.0, &hot_input());
        }
        let upper_heat = |fluid: &FireFluid| -> f32 {
            (GRID_ROWS / 2..GRID_ROWS)
                .flat_map(|row| (0..GRID_COLS).map(move |col| fluid.temperature(col, row)))
                .sum()
        };
        assert!(
            upper_heat(&normal) > upper_heat(&tuned),
            "tuned fire should be cooler aloft ({} vs {})",
            upper_heat(&normal),
            upper_heat(&tuned)
        );
    }

    #[test]
    fn hotter_fire_reaches_higher_than_kindling() {
        let mut kindling = FireFluid::default();
        let mut even = FireFluid::default();
        let kindling_input = FireInput {
            burning: true,
            heat: 0.3,
            choke: 0.0,
        };
        for _ in 0..90 {
            kindling.simulate(1.0 / 60.0, &kindling_input);
            even.simulate(1.0 / 60.0, &hot_input());
        }
        let upper_heat = |fluid: &FireFluid| -> f32 {
            (GRID_ROWS / 2..GRID_ROWS)
                .flat_map(|row| (0..GRID_COLS).map(move |col| fluid.temperature(col, row)))
                .sum()
        };
        let kindling_heat = upper_heat(&kindling);
        let even_heat = upper_heat(&even);
        assert!(
            even_heat > kindling_heat * 1.5,
            "even fire should carry more heat aloft ({even_heat} vs {kindling_heat})"
        );
    }

    #[test]
    fn projection_reduces_divergence() {
        let mut fluid = FireFluid::new(8, 8, 0.1);
        let n = fluid.num_y;
        for i in 2..fluid.num_x - 2 {
            for j in 2..fluid.num_y - 2 {
                fluid.u[i * n + j] = if i % 2 == 0 { 1.5 } else { -0.5 };
                fluid.v[i * n + j] = if j % 2 == 0 { -0.8 } else { 0.4 };
            }
        }
        let before = max_divergence(&fluid);
        fluid.solve_incompressibility(40, 1.0 / 60.0);
        let after = max_divergence(&fluid);
        assert!(before > 0.5);
        assert!(
            after < before * 0.5,
            "projection should reduce divergence ({after} vs {before})"
        );
    }

    #[test]
    fn swirls_spin_up_velocity() {
        let mut fluid = FireFluid::default();
        let h = fluid.h;
        let center_x = 0.5 * fluid.num_x as f32 * h;
        let center_y = 0.5 * fluid.num_y as f32 * h;
        fluid.swirls.push(Swirl {
            x: center_x,
            y: center_y,
            omega: SWIRL_OMEGA,
            time: SWIRL_TIME_SPAN,
        });
        let input = FireInput::default();
        fluid.update_fire(1.0 / 60.0, &input);

        let mut peak = 0.0_f32;
        for value in fluid.u.iter().chain(fluid.v.iter()) {
            peak = peak.max(value.abs());
        }
        assert!(peak > 0.05, "swirl should disturb the velocity field");
        assert_eq!(fluid.swirls.len(), 1);
    }

    #[test]
    fn smoke_cooling_never_goes_negative() {
        let mut fluid = FireFluid::default();
        for value in &mut fluid.t {
            *value = 0.2;
        }
        let input = FireInput::default();
        for _ in 0..600 {
            fluid.simulate(1.0 / 60.0, &input);
        }
        assert!(fluid.t.iter().all(|value| *value >= 0.0));
        assert!(fluid.t.iter().all(|value| *value <= 1e-6));
    }

    #[test]
    fn temperature_ramp_uses_theme_palette() {
        assert_eq!(fire_rgba(0.0)[3], 0);
        let smoke = fire_rgba(0.15);
        assert!(smoke[0] > smoke[1] && smoke[1] > smoke[2]);
        let ember = fire_rgba(0.4);
        assert!(ember[0] > ember[1] * 2);
        let hot = fire_rgba(0.9);
        assert_eq!(hot, [242, 163, 46, 255]);
        let peak = fire_rgba(1.0);
        assert!(peak[2] > hot[2] && peak[1] < 255);
    }

    #[test]
    fn bilinear_sampling_interpolates_between_cells() {
        let mut fluid = FireFluid::new(2, 1, 1.0);
        let left = fluid.idx(1, 1);
        let right = fluid.idx(2, 1);
        fluid.t[left] = 0.2;
        fluid.t[right] = 0.8;
        assert!((fluid.sample_temperature(0.25, 0.5) - 0.2).abs() < 1e-6);
        assert!((fluid.sample_temperature(0.75, 0.5) - 0.8).abs() < 1e-6);
        assert!((fluid.sample_temperature(0.5, 0.5) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn arch_mask_clips_firebox_corners() {
        let width = TEXTURE_WIDTH as usize;
        let height = TEXTURE_HEIGHT as usize;
        assert!(!inside_arch_mask(0, 0, width, height));
        assert!(!inside_arch_mask(width - 1, 0, width, height));
        assert!(inside_arch_mask(width / 2, 0, width, height));
        assert!(inside_arch_mask(width / 2, height / 2, width, height));
        assert!(inside_arch_mask(width / 2, height - 1, width, height));
    }

    #[test]
    fn simulation_is_deterministic() {
        let input = hot_input();
        let mut a = FireFluid::default();
        let mut b = FireFluid::default();
        for _ in 0..30 {
            a.simulate(1.0 / 60.0, &input);
            b.simulate(1.0 / 60.0, &input);
        }
        assert_eq!(a.t, b.t);
        assert_eq!(a.u, b.u);
        assert_eq!(a.v, b.v);
        assert_eq!(a.swirls.len(), b.swirls.len());
    }
}
