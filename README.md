# Parti

A real-time 3D particle physics simulation running in the browser. The physics engine is written in Rust and compiled to WebAssembly; the frontend uses Three.js with post-processing bloom.

## Features

- N-body soft-sphere collision simulation (spring + damping contact model)
- Spatial hash grid for O(N) broad-phase collision detection
- Zero-copy position/velocity readback via direct WASM memory pointers
- Interactive mouse force (attract/repel) projected onto the simulation plane
- Live GUI controls: particle count, time step, spring stiffness, damping, temperature, bloom

## Project layout

```
parti/
├── physics/          Rust crate — compiled to WASM via wasm-pack
│   └── src/
│       ├── lib.rs          wasm-bindgen entry point (SimulationHandle)
│       ├── simulation.rs   integrator + collision loop
│       ├── forces.rs       force kernels
│       └── spatial_hash.rs broad-phase spatial hash grid
├── pkg/              wasm-pack output (committed, so no build step needed for web-only dev)
│   ├── parti_physics.js
│   ├── parti_physics_bg.wasm
│   └── …
└── web/              Vite + Three.js frontend
    └── src/
        ├── main.js         app entry: GUI, animation loop, mouse handling
        ├── sim_bridge.js   thin wrapper around the WASM module
        └── renderer.js     Three.js scene, instanced mesh, bloom composer
```

## Quick start

See [BUILD.md](BUILD.md) for full prerequisites. Once they are met:

```bash
# Build WASM and start the dev server in one shot
make dev

# Or, separately:
make wasm   # compile Rust → WASM into pkg/
make serve  # start Vite dev server
```

Then open <http://localhost:5173>.
