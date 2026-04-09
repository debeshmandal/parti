import * as THREE from 'three';
import { EffectComposer }  from 'three/addons/postprocessing/EffectComposer.js';
import { RenderPass }      from 'three/addons/postprocessing/RenderPass.js';
import { UnrealBloomPass } from 'three/addons/postprocessing/UnrealBloomPass.js';

// ── Vertex Shader ─────────────────────────────────────────────────────────────
const VERT = /* glsl */`
  attribute vec3 instanceColor;   // .r = normalised speed [0..1]
  varying   float vSpeed;
  varying   vec3  vNormal;

  void main() {
    vSpeed  = instanceColor.r;
    vNormal = normalize(normalMatrix * normal);
    vec4 worldPos = instanceMatrix * vec4(position, 1.0);
    gl_Position   = projectionMatrix * viewMatrix * worldPos;
  }
`;

// ── Fragment Shader ───────────────────────────────────────────────────────────
const FRAG = /* glsl */`
  varying float vSpeed;
  varying vec3  vNormal;

  vec3 speedColor(float t) {
    vec3 c0 = vec3(0.02, 0.05, 0.35);  // slow  — deep blue
    vec3 c1 = vec3(0.0,  0.55, 0.95);  // med   — cyan
    vec3 c2 = vec3(1.0,  0.65, 0.05);  // fast  — amber
    vec3 c3 = vec3(1.0,  1.0,  1.0);   // v.fast — white (blooms brightest)
    float s = clamp(t, 0.0, 1.0);
    if (s < 0.33)      return mix(c0, c1, s / 0.33);
    else if (s < 0.66) return mix(c1, c2, (s - 0.33) / 0.33);
    else               return mix(c2, c3, (s - 0.66) / 0.34);
  }

  void main() {
    vec3  color = speedColor(vSpeed);
    // Simple diffuse shading from a fixed light direction
    float diff  = max(dot(vNormal, normalize(vec3(0.5, 1.0, 0.8))), 0.15);
    // Emissive boost so bloom picks up fast particles
    float emiss = 0.5 + vSpeed * 1.2;
    gl_FragColor = vec4(color * (diff + emiss), 1.0);
  }
`;

export function createRenderer(n, boxSize) {
  const W = window.innerWidth, H = window.innerHeight;

  const renderer = new THREE.WebGLRenderer({ antialias: false });
  renderer.setSize(W, H);
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
  renderer.toneMapping         = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.1;
  document.body.appendChild(renderer.domElement);

  const scene  = new THREE.Scene();
  scene.background = new THREE.Color(0x000008);

  const camera = new THREE.PerspectiveCamera(60, W / H, 0.1, 10000);
  const half   = boxSize / 2;
  camera.position.set(half, half, boxSize * 2.0);
  camera.lookAt(half, half, half);

  // Box wireframe — spatial reference
  const boxEdge = new THREE.EdgesGeometry(new THREE.BoxGeometry(boxSize, boxSize, boxSize));
  const boxLine = new THREE.LineSegments(
    boxEdge,
    new THREE.LineBasicMaterial({ color: 0x1a3a5c, transparent: true, opacity: 0.5 }),
  );
  boxLine.position.set(half, half, half);
  scene.add(boxLine);

  // ── InstancedMesh ─────────────────────────────────────────────────────────
  const sphereGeo = new THREE.SphereGeometry(0.5, 8, 6);
  const material  = new THREE.ShaderMaterial({
    vertexShader:   VERT,
    fragmentShader: FRAG,
  });

  const mesh = new THREE.InstancedMesh(sphereGeo, material, n);
  mesh.instanceMatrix.setUsage(THREE.DynamicDrawUsage);

  // Initialise instanceColor buffer (required before setting needsUpdate)
  const colorBuf = new THREE.InstancedBufferAttribute(new Float32Array(n * 3), 3);
  sphereGeo.setAttribute('instanceColor', colorBuf);

  // Initialise all matrices to identity (at origin — will be updated first frame)
  const arr = mesh.instanceMatrix.array;
  for (let i = 0; i < n; i++) {
    const mi = i * 16;
    arr[mi   ] = 1; arr[mi+1 ] = 0; arr[mi+2 ] = 0; arr[mi+3 ] = 0;
    arr[mi+4 ] = 0; arr[mi+5 ] = 1; arr[mi+6 ] = 0; arr[mi+7 ] = 0;
    arr[mi+8 ] = 0; arr[mi+9 ] = 0; arr[mi+10] = 1; arr[mi+11] = 0;
    arr[mi+12] = 0; arr[mi+13] = 0; arr[mi+14] = 0; arr[mi+15] = 1;
  }
  scene.add(mesh);

  // ── Post-processing: Bloom ────────────────────────────────────────────────
  const composer   = new EffectComposer(renderer);
  const bloomPass  = new UnrealBloomPass(
    new THREE.Vector2(W, H),
    /*strength*/  0.9,
    /*radius*/    0.5,
    /*threshold*/ 0.25,
  );
  composer.addPass(new RenderPass(scene, camera));
  composer.addPass(bloomPass);

  // ── Resize ────────────────────────────────────────────────────────────────
  window.addEventListener('resize', () => {
    const w = window.innerWidth, h = window.innerHeight;
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    renderer.setSize(w, h);
    composer.setSize(w, h);
  });

  return { renderer, scene, camera, composer, mesh, bloomPass, colorBuf };
}

// ── Per-frame update ─────────────────────────────────────────────────────────
// Writes positions directly into instanceMatrix.array (fastest path).
// Writes normalised speed into the instanceColor attribute.
export function updateMesh(mesh, colorBuf, positions, velocities, n, maxSpeed) {
  const matArr   = mesh.instanceMatrix.array;
  const colorArr = colorBuf.array;

  for (let i = 0; i < n; i++) {
    const b  = i * 3;
    const mi = i * 16;

    // Translation-only column-major 4x4 matrix
    matArr[mi   ] = 1; matArr[mi+1 ] = 0; matArr[mi+2 ] = 0; matArr[mi+3 ] = 0;
    matArr[mi+4 ] = 0; matArr[mi+5 ] = 1; matArr[mi+6 ] = 0; matArr[mi+7 ] = 0;
    matArr[mi+8 ] = 0; matArr[mi+9 ] = 0; matArr[mi+10] = 1; matArr[mi+11] = 0;
    matArr[mi+12] = positions[b  ];
    matArr[mi+13] = positions[b+1];
    matArr[mi+14] = positions[b+2];
    matArr[mi+15] = 1;

    const vx = velocities[b  ];
    const vy = velocities[b+1];
    const vz = velocities[b+2];
    const speedN = Math.min(Math.sqrt(vx*vx + vy*vy + vz*vz) / maxSpeed, 1.0);

    colorArr[b  ] = speedN; // r = speed
    colorArr[b+1] = 0;
    colorArr[b+2] = 0;
  }

  mesh.instanceMatrix.needsUpdate = true;
  colorBuf.needsUpdate = true;
}
