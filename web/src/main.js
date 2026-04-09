import * as THREE from 'three';
import GUI from 'lil-gui';
import {
  initWasm, step, getPositions, getVelocities,
  reinit, setSpringK, setDamping, rescaleVelocities, getBoxSize,
} from './sim_bridge.js';
import { createRenderer, updateMesh } from './renderer.js';

// ── Parameters ────────────────────────────────────────────────────────────────
const params = {
  particleCount:  2000,
  subSteps:       5,
  dt:             0.004,
  springK:        500,
  damping:        5,
  mouseStrength:  300,
  maxSpeed:       10,
  bloomStrength:  0.9,
  paused:         false,
};

const BOX_SIZE = 40.0;

// ── Boot ──────────────────────────────────────────────────────────────────────
await initWasm(params.particleCount, BOX_SIZE);

const { renderer, camera, composer, mesh, bloomPass, colorBuf } =
  createRenderer(params.particleCount, BOX_SIZE);

// ── GUI ───────────────────────────────────────────────────────────────────────
const gui = new GUI();
gui.add(params, 'particleCount', 200, 10000, 100).name('Particles').onFinishChange(n => {
  reinit(n, BOX_SIZE);
});
gui.add(params, 'subSteps',      1, 20, 1)   .name('Sub-steps / frame');
gui.add(params, 'dt',       0.001, 0.01, 0.001).name('Time step (dt)');
gui.add(params, 'springK',     50, 2000, 50)  .name('Spring stiffness').onChange(setSpringK);
gui.add(params, 'damping',      0, 50,   1)   .name('Damping').onChange(setDamping);
gui.add(params, 'mouseStrength', -1000, 1000) .name('Mouse force');
gui.add(params, 'maxSpeed',      1, 50)       .name('Max speed (colour)');
gui.add(bloomPass, 'strength',   0,  3, 0.05) .name('Bloom strength');
gui.add(params, 'paused')                     .name('Paused');

// Temperature control: rescale all velocities
const tempControl = { temperature: 1.0 };
gui.add(tempControl, 'temperature', 0.1, 5.0).name('Temperature').onFinishChange(t => {
  // Rescale velocities so avg KE matches target temperature
  // Measure current avg speed²
  const vel  = getVelocities();
  const n    = params.particleCount;
  let ke = 0;
  for (let i = 0; i < n * 3; i++) ke += vel[i] * vel[i];
  const currentT = ke / (3 * n); // avg KE per DOF
  const factor   = currentT > 1e-6 ? Math.sqrt(t / currentT) : 1.0;
  rescaleVelocities(factor);
});

// ── Mouse interaction ─────────────────────────────────────────────────────────
const mouse      = { x: 0, y: 0, z: 0, active: false };
const raycaster  = new THREE.Raycaster();
const ndcMouse   = new THREE.Vector2();
const mousePlane = new THREE.Plane(new THREE.Vector3(0, 0, 1), -BOX_SIZE / 2);
const target3D   = new THREE.Vector3();

renderer.domElement.addEventListener('mousemove', e => {
  ndcMouse.x = (e.clientX / window.innerWidth)  *  2 - 1;
  ndcMouse.y = (e.clientY / window.innerHeight) * -2 + 1;
  mouse.active = true;

  raycaster.setFromCamera(ndcMouse, camera);
  if (raycaster.ray.intersectPlane(mousePlane, target3D)) {
    mouse.x = target3D.x;
    mouse.y = target3D.y;
    mouse.z = target3D.z;
  }
});
renderer.domElement.addEventListener('mouseleave', () => { mouse.active = false; });

// ── Animation loop ────────────────────────────────────────────────────────────
function animate() {
  requestAnimationFrame(animate);

  if (!params.paused) {
    for (let s = 0; s < params.subSteps; s++) {
      step(
        params.dt,
        mouse.x, mouse.y, mouse.z,
        mouse.active,
        params.mouseStrength,
      );
    }
  }

  updateMesh(
    mesh, colorBuf,
    getPositions(), getVelocities(),
    params.particleCount, params.maxSpeed,
  );

  composer.render();
}

animate();
