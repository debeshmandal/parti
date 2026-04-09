use crate::spatial_hash::SpatialHash;
use crate::forces::{harmonic_contact_force, mouse_force};
use rand::prelude::*;
use rand_distr::Normal;

pub struct Simulation {
    pub n:         usize,
    pub box_size:  f32,
    pub radius:    f32,
    pub diameter:  f32,
    pub spring_k:  f32,
    pub damping:   f32,

    // Flat arrays, length = n*3, layout: [x0,y0,z0, x1,y1,z1, ...]
    pub positions:  Vec<f32>,
    pub velocities: Vec<f32>,
    forces_curr:    Vec<f32>,
    forces_next:    Vec<f32>,

    grid:           SpatialHash,
    pair_scratch:   Vec<(usize, usize)>,
}

impl Simulation {
    pub fn new(n: usize, box_size: f32) -> Self {
        let radius    = 0.5_f32;
        let diameter  = 2.0 * radius;
        let spring_k  = 500.0_f32;
        let damping   = 5.0_f32;
        let cell_size = diameter; // spatial hash cell = diameter

        let mut rng    = rand::thread_rng();
        let normal     = Normal::new(0.0_f32, 1.0_f32).unwrap();

        let mut positions  = Vec::with_capacity(n * 3);
        let mut velocities = Vec::with_capacity(n * 3);

        for _ in 0..n {
            positions.push(rng.gen::<f32>() * box_size);
            positions.push(rng.gen::<f32>() * box_size);
            positions.push(rng.gen::<f32>() * box_size);
            velocities.push(normal.sample(&mut rng));
            velocities.push(normal.sample(&mut rng));
            velocities.push(normal.sample(&mut rng));
        }

        // Remove center-of-mass drift
        let (mut vcm_x, mut vcm_y, mut vcm_z) = (0.0_f32, 0.0_f32, 0.0_f32);
        for i in 0..n {
            vcm_x += velocities[3*i  ];
            vcm_y += velocities[3*i+1];
            vcm_z += velocities[3*i+2];
        }
        let inv_n = 1.0 / n as f32;
        for i in 0..n {
            velocities[3*i  ] -= vcm_x * inv_n;
            velocities[3*i+1] -= vcm_y * inv_n;
            velocities[3*i+2] -= vcm_z * inv_n;
        }

        let forces_curr  = vec![0.0_f32; n * 3];
        let forces_next  = vec![0.0_f32; n * 3];
        let grid         = SpatialHash::new(box_size, cell_size, n);
        let pair_scratch = Vec::with_capacity(n * 27);

        let mut sim = Simulation {
            n, box_size, radius, diameter, spring_k, damping,
            positions, velocities,
            forces_curr, forces_next,
            grid, pair_scratch,
        };

        // Warm-up: run pure force steps (no position/velocity update) to
        // compute a valid initial force buffer and help separate overlapping
        // particles from random init.
        sim.grid.rebuild(&sim.positions, sim.n);
        sim.grid.candidate_pairs_into(sim.n, &mut sim.pair_scratch);
        sim.compute_forces_into_next(false, 0.0, 0.0, 0.0, 0.0);
        // Swap so forces_curr is populated for the first Verlet step
        std::mem::swap(&mut sim.forces_curr, &mut sim.forces_next);
        sim.forces_next.iter_mut().for_each(|f| *f = 0.0);

        sim
    }

    /// Single velocity-Verlet physics step.
    pub fn step(
        &mut self,
        dt: f32,
        mx: f32, my: f32, mz: f32,
        mouse_active: bool,
        mouse_strength: f32,
    ) {
        let n      = self.n;
        let dt_sq  = dt * dt;

        // 1. Position update: x(t+dt) = x(t) + v*dt + 0.5*f*dt²
        for i in 0..n {
            let b = 3 * i;
            self.positions[b  ] += self.velocities[b  ] * dt + 0.5 * self.forces_curr[b  ] * dt_sq;
            self.positions[b+1] += self.velocities[b+1] * dt + 0.5 * self.forces_curr[b+1] * dt_sq;
            self.positions[b+2] += self.velocities[b+2] * dt + 0.5 * self.forces_curr[b+2] * dt_sq;
        }

        // 2. Reflective walls
        self.apply_boundary();

        // 3. Rebuild spatial hash with new positions
        self.grid.rebuild(&self.positions, n);
        self.grid.candidate_pairs_into(n, &mut self.pair_scratch);

        // 4. Compute f(t+dt)
        let ms = if mouse_active { mouse_strength } else { 0.0 };
        self.compute_forces_into_next(mouse_active, mx, my, mz, ms);

        // 5. Velocity update: v(t+dt) = v(t) + 0.5*(f_curr + f_next)*dt
        for i in 0..n {
            let b = 3 * i;
            self.velocities[b  ] += 0.5 * (self.forces_curr[b  ] + self.forces_next[b  ]) * dt;
            self.velocities[b+1] += 0.5 * (self.forces_curr[b+1] + self.forces_next[b+1]) * dt;
            self.velocities[b+2] += 0.5 * (self.forces_curr[b+2] + self.forces_next[b+2]) * dt;
        }

        // 6. Swap force buffers
        std::mem::swap(&mut self.forces_curr, &mut self.forces_next);
        self.forces_next.iter_mut().for_each(|f| *f = 0.0);
    }

    fn apply_boundary(&mut self) {
        for i in 0..self.n {
            let b = 3 * i;
            for k in 0..3 {
                let p = &mut self.positions[b + k];
                let v = &mut self.velocities[b + k];
                if *p < self.radius {
                    *p = self.radius;
                    if *v < 0.0 { *v = -*v; }
                }
                if *p > self.box_size - self.radius {
                    *p = self.box_size - self.radius;
                    if *v > 0.0 { *v = -*v; }
                }
            }
        }
    }

    fn compute_forces_into_next(
        &mut self,
        mouse_active: bool,
        mx: f32, my: f32, mz: f32,
        mouse_strength: f32,
    ) {
        // Iterate candidate pairs from spatial hash
        // pair_scratch was already populated by the caller via candidate_pairs_into
        let diameter  = self.diameter;
        let spring_k  = self.spring_k;
        let damping   = self.damping;
        let diam_sq   = diameter * diameter;

        // We need to borrow positions/velocities/forces separately.
        // Use raw index arithmetic to avoid borrow checker issues.
        let pairs: Vec<(usize, usize)> = self.pair_scratch.clone();

        for (i, j) in &pairs {
            let i = *i;
            let j = *j;
            let bi = 3 * i;
            let bj = 3 * j;

            let dx = self.positions[bi  ] - self.positions[bj  ];
            let dy = self.positions[bi+1] - self.positions[bj+1];
            let dz = self.positions[bi+2] - self.positions[bj+2];
            let r2 = dx*dx + dy*dy + dz*dz;

            if r2 >= diam_sq || r2 < 1e-8 { continue; }

            let dvx = self.velocities[bi  ] - self.velocities[bj  ];
            let dvy = self.velocities[bi+1] - self.velocities[bj+1];
            let dvz = self.velocities[bi+2] - self.velocities[bj+2];

            let (fx, fy, fz) = harmonic_contact_force(
                dx, dy, dz, r2, dvx, dvy, dvz, diameter, spring_k, damping,
            );

            self.forces_next[bi  ] += fx;
            self.forces_next[bi+1] += fy;
            self.forces_next[bi+2] += fz;
            self.forces_next[bj  ] -= fx;
            self.forces_next[bj+1] -= fy;
            self.forces_next[bj+2] -= fz;
        }

        // Mouse force (applied to all particles)
        if mouse_active {
            for i in 0..self.n {
                let b = 3 * i;
                let (fx, fy, fz) = mouse_force(
                    self.positions[b  ],
                    self.positions[b+1],
                    self.positions[b+2],
                    mx, my, mz,
                    mouse_strength,
                );
                self.forces_next[b  ] += fx;
                self.forces_next[b+1] += fy;
                self.forces_next[b+2] += fz;
            }
        }
    }
}
