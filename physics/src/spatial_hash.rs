/// Uniform spatial hash grid for broad-phase neighbour finding.
/// Uses counting sort for O(n) rebuild each frame.
pub struct SpatialHash {
    pub cell_size: f32,
    inv_cell:      f32,
    pub grid_dim:  usize,        // cells per axis
    cell_count:    Vec<u32>,     // [total_cells]  — count of particles per cell
    cell_start:    Vec<u32>,     // [total_cells+1] — prefix sum (start index)
    particle_idx:  Vec<u32>,     // [n] — particles sorted by cell
}

impl SpatialHash {
    pub fn new(box_size: f32, cell_size: f32, n: usize) -> Self {
        let grid_dim = (box_size / cell_size).ceil() as usize + 1;
        let total_cells = grid_dim * grid_dim * grid_dim;
        SpatialHash {
            cell_size,
            inv_cell: 1.0 / cell_size,
            grid_dim,
            cell_count:   vec![0u32; total_cells],
            cell_start:   vec![0u32; total_cells + 1],
            particle_idx: vec![0u32; n],
        }
    }

    #[inline]
    fn cell_index(&self, x: f32, y: f32, z: f32) -> usize {
        let cx = ((x * self.inv_cell) as usize).min(self.grid_dim - 1);
        let cy = ((y * self.inv_cell) as usize).min(self.grid_dim - 1);
        let cz = ((z * self.inv_cell) as usize).min(self.grid_dim - 1);
        (cz * self.grid_dim + cy) * self.grid_dim + cx
    }

    /// Rebuild the grid from current positions. O(n).
    pub fn rebuild(&mut self, positions: &[f32], n: usize) {
        // Zero counts
        self.cell_count.iter_mut().for_each(|c| *c = 0);

        // Count particles per cell
        for i in 0..n {
            let ci = self.cell_index(positions[3*i], positions[3*i+1], positions[3*i+2]);
            self.cell_count[ci] += 1;
        }

        // Prefix sum → cell_start
        self.cell_start[0] = 0;
        for k in 0..self.cell_count.len() {
            self.cell_start[k + 1] = self.cell_start[k] + self.cell_count[k];
        }

        // Scatter particles into sorted order (reuse cell_count as write cursor)
        self.cell_count.iter_mut().for_each(|c| *c = 0);
        for i in 0..n {
            let ci = self.cell_index(positions[3*i], positions[3*i+1], positions[3*i+2]);
            let slot = (self.cell_start[ci] + self.cell_count[ci]) as usize;
            self.particle_idx[slot] = i as u32;
            self.cell_count[ci] += 1;
        }
    }

    /// Fill `out` with unique (i, j) pairs where i < j from the 27-cell neighbourhood.
    /// Caller must filter by actual distance.
    pub fn candidate_pairs_into(&self, n: usize, out: &mut Vec<(usize, usize)>) {
        out.clear();
        let gd = self.grid_dim as isize;

        for cz in 0..gd {
        for cy in 0..gd {
        for cx in 0..gd {
            let ci = ((cz * gd + cy) * gd + cx) as usize;
            let i_start = self.cell_start[ci] as usize;
            let i_count = self.cell_count[ci] as usize;
            if i_count == 0 { continue; }
            let i_end = i_start + i_count;

            for dz in -1isize..=1 {
            for dy in -1isize..=1 {
            for dx in -1isize..=1 {
                let nx = cx + dx;
                let ny = cy + dy;
                let nz = cz + dz;
                if nx < 0 || ny < 0 || nz < 0 || nx >= gd || ny >= gd || nz >= gd {
                    continue;
                }
                let nci = ((nz * gd + ny) * gd + nx) as usize;
                let j_start = self.cell_start[nci] as usize;
                let j_count = self.cell_count[nci] as usize;
                if j_count == 0 { continue; }
                let j_end = j_start + j_count;

                for ii in i_start..i_end {
                    let i = self.particle_idx[ii] as usize;
                    for jj in j_start..j_end {
                        let j = self.particle_idx[jj] as usize;
                        if i < j {
                            out.push((i, j));
                        }
                    }
                }
            }}}
        }}}

        let _ = n; // n used implicitly via particle_idx length
    }
}
