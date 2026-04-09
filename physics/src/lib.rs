use wasm_bindgen::prelude::*;

mod forces;
mod simulation;
mod spatial_hash;

use simulation::Simulation;

#[wasm_bindgen]
pub struct SimulationHandle {
    inner: Simulation,
}

#[wasm_bindgen]
impl SimulationHandle {
    #[wasm_bindgen(constructor)]
    pub fn new(n: usize, box_size: f32) -> SimulationHandle {
        SimulationHandle {
            inner: Simulation::new(n, box_size),
        }
    }

    pub fn step(
        &mut self,
        dt: f32,
        mouse_x: f32,
        mouse_y: f32,
        mouse_z: f32,
        mouse_active: bool,
        mouse_strength: f32,
    ) {
        self.inner.step(dt, mouse_x, mouse_y, mouse_z, mouse_active, mouse_strength);
    }

    /// Pointer into WASM linear memory for the flat positions array [x0,y0,z0,...].
    /// JS reads this via: new Float32Array(wasm.memory.buffer, ptr, n*3)
    pub fn positions_ptr(&self) -> *const f32 {
        self.inner.positions.as_ptr()
    }

    /// Pointer into WASM linear memory for the flat velocities array.
    pub fn velocities_ptr(&self) -> *const f32 {
        self.inner.velocities.as_ptr()
    }

    pub fn particle_count(&self) -> usize {
        self.inner.n
    }

    pub fn box_size(&self) -> f32 {
        self.inner.box_size
    }

    /// Set spring stiffness live (no reinit needed).
    pub fn set_spring_k(&mut self, k: f32) {
        self.inner.spring_k = k;
    }

    /// Set contact damping live (no reinit needed).
    pub fn set_damping(&mut self, d: f32) {
        self.inner.damping = d;
    }

    /// Scale all velocities by a factor (simple thermostat).
    pub fn rescale_velocities(&mut self, factor: f32) {
        for v in self.inner.velocities.iter_mut() {
            *v *= factor;
        }
    }
}
