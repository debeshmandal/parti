/// Harmonic repulsive contact force between two overlapping spheres.
/// Returns the force (fx, fy, fz) exerted on particle i by particle j.
/// dx, dy, dz = position_i - position_j
/// r2 = dx^2 + dy^2 + dz^2 (precomputed)
/// diameter = 2 * radius
/// spring_k = spring stiffness
/// damping = velocity-dependent damping coefficient (0 = elastic)
#[inline]
pub fn harmonic_contact_force(
    dx: f32, dy: f32, dz: f32,
    r2: f32,
    dvx: f32, dvy: f32, dvz: f32,  // velocity_i - velocity_j
    diameter: f32,
    spring_k: f32,
    damping: f32,
) -> (f32, f32, f32) {
    if r2 >= diameter * diameter || r2 < 1e-8 {
        return (0.0, 0.0, 0.0);
    }
    let r = r2.sqrt();
    let inv_r = 1.0 / r;

    let overlap = diameter - r;

    // Spring force magnitude (repulsive — pushes i away from j)
    let f_spring = spring_k * overlap;

    // Damping: project relative velocity onto contact normal, damp that component
    let nx = dx * inv_r;
    let ny = dy * inv_r;
    let nz = dz * inv_r;
    let dv_dot_n = dvx * nx + dvy * ny + dvz * nz;
    let f_damp = damping * dv_dot_n; // negative when approaching → adds to repulsion

    let f_total = f_spring - f_damp;

    (f_total * nx, f_total * ny, f_total * nz)
}

/// Inverse-square mouse attractor/repulsor force.
/// Positive strength = attractor, negative = repulsor.
#[inline]
pub fn mouse_force(
    px: f32, py: f32, pz: f32,
    mx: f32, my: f32, mz: f32,
    strength: f32,
) -> (f32, f32, f32) {
    let dx = mx - px;
    let dy = my - py;
    let dz = mz - pz;
    let r2 = (dx * dx + dy * dy + dz * dz).max(1.0); // prevent singularity
    let r = r2.sqrt();
    let scale = strength / (r * r2); // 1/r^2 magnitude
    (dx * scale, dy * scale, dz * scale)
}
