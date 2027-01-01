import particleVertex from './shaders/particle.vert.wgsl';
import particleFragment from './shaders/particle.frag.wgsl';
import { BufferAttribute, BufferGeometry, DynamicDrawUsage, Points } from 'three';
import type { CreateMaterial } from './materials.ts';
import type { Scene } from 'three';

/** брызги, искры, снег: общие точечные частицы */
interface ParticleParts {
  scene: Scene;
  createMaterial: CreateMaterial;
  ground?: unknown;
  getWaterLevel?: () => number;
  /** ниже этой высоты частицы гаснут */
  floorY: () => number;
}

export type Particles = ReturnType<typeof createParticles>;

/** круги на воде подключает тот, кто завёл частицы */
interface WaterRings {
  ring?: (x: number, y: number, strength: number) => void;
}

export function createParticles({ scene, createMaterial: makeShader, ground, getWaterLevel, floorY: getFloorY }: ParticleParts) {
  const positionSizes = new Float32Array(1680);
  const colors = new Float32Array(420 * 4);
  const velocities = new Float32Array(420 * 3);
  const lifeData = new Float32Array(420 * 3);
  const geometry = new BufferGeometry();
  const positionAttribute = new BufferAttribute(positionSizes, 4);
  const colorAttribute = new BufferAttribute(colors, 4);
  positionAttribute.setUsage(DynamicDrawUsage);
  colorAttribute.setUsage(DynamicDrawUsage);
  geometry.setAttribute('aX', positionAttribute);
  geometry.setAttribute('aK', colorAttribute);
  geometry.setAttribute('position', positionAttribute);
  let particleCount = 0;
  geometry.setDrawRange(0, 0);
  const pointScale = {
    value: 900,
  };
  const points = new Points(
    geometry,
    makeShader(
      particleVertex,
      particleFragment,
      {
        uPH: pointScale,
      },
      {
        transparent: true,
        depthWrite: false,
      },
    ),
  );
  points.frustumCulled = false;
  points.renderOrder = 6;
  points.visible = false;
  scene.add(points);
  const particles = {
    get count() {
      return particleCount;
    },
    emit(count: number, x: number, y: number, z: number, vx: number, vy: number, vz: number, spread: number, size: number, life: number, gravity: number, r: number, g: number, b: number, alpha: number) {
      for (let i = 0; i < count; i++) {
        const slot = particleCount < 420 ? particleCount++ : (Math.random() * 420) | 0;
        const u = Math.random();
        const angle = Math.random() * 6.283;
        const vertical = Math.random() * 2 - 1;
        const radial = Math.sqrt(1 - vertical * vertical) * spread * u;
        positionSizes[slot * 4] = x;
        positionSizes[slot * 4 + 1] = y;
        positionSizes[slot * 4 + 2] = z;
        positionSizes[slot * 4 + 3] = size * (0.6 + Math.random() * 0.9);
        velocities[slot * 3] = vx * (0.6 + u * 0.6) + Math.cos(angle) * radial;
        velocities[slot * 3 + 1] = vy * (0.5 + u * 0.7) + vertical * spread * u * 0.6;
        velocities[slot * 3 + 2] = vz * (0.6 + u * 0.6) + Math.sin(angle) * radial;
        colors[slot * 4] = r;
        colors[slot * 4 + 1] = g;
        colors[slot * 4 + 2] = b;
        colors[slot * 4 + 3] = alpha;
        lifeData[slot * 3] = life * (0.6 + Math.random() * 0.7);
        lifeData[slot * 3 + 1] = gravity;
        lifeData[slot * 3 + 2] = alpha;
      }
    },
    splash(x: number, y: number, z: number, strength: number) {
      const power = Math.sqrt(strength);
      particles.emit(
        (8 + strength * 16) | 0,
        x,
        y,
        z,
        0,
        2.2 + 4.2 * power,
        0,
        0.7 + 1.1 * power,
        0.05 + 0.03 * power,
        0.9,
        9.8,
        0.82,
        0.87,
        0.9,
        0.85,
      );
      particles.emit((6 + strength * 16) | 0, x, y, z, 0, 1.3 + 1.8 * power, 0, 1.8 + 2.6 * power, 0.045, 0.7, 9.8, 0.82, 0.87, 0.9, 0.8);
      particles.emit((3 + strength * 6) | 0, x, y + 0.1, z, 0, 0.7, 0, 0.7 + power, 0.3 + 0.3 * power, 0.7, 1.5, 0.8, 0.85, 0.88, 0.22);
      if ((particles as unknown as WaterRings).ring) {
        (particles as unknown as WaterRings).ring!(x, -z, strength);
      }
    },
    step(dt: number, viewHeight: number, fov: number) {
      pointScale.value = viewHeight / (2 * Math.tan((fov * Math.PI) / 360));
      for (let i = 0; i < particleCount; i++) {
        if ((lifeData[i * 3] -= dt) <= 0) {
          particleCount--;
          if (i < particleCount) {
            for (let k = 0; k < 4; k++) {
              positionSizes[i * 4 + k] = positionSizes[particleCount * 4 + k];
              colors[i * 4 + k] = colors[particleCount * 4 + k];
            }
            for (let k = 0; k < 3; k++) {
              velocities[i * 3 + k] = velocities[particleCount * 3 + k];
              lifeData[i * 3 + k] = lifeData[particleCount * 3 + k];
            }
          }
          i--;
          continue;
        }
        const i3 = i * 3;
        const i4 = i * 4;
        const damping = Math.exp(-dt * (lifeData[i3 + 1] < 4 ? 1.6 : 0.35));
        velocities[i3] *= damping;
        velocities[i3 + 2] *= damping;
        velocities[i3 + 1] = velocities[i3 + 1] * damping - lifeData[i3 + 1] * dt;
        positionSizes[i4] += velocities[i3] * dt;
        positionSizes[i4 + 1] += velocities[i3 + 1] * dt;
        positionSizes[i4 + 2] += velocities[i3 + 2] * dt;
        if (lifeData[i3 + 1] < 4) {
          positionSizes[i4 + 3] += dt * 0.35;
        }
        colors[i4 + 3] = lifeData[i3 + 2] * Math.min(1, lifeData[i3] * 3.5);
        if (positionSizes[i4 + 1] < getFloorY() && velocities[i3 + 1] < 0) {
          lifeData[i3] = Math.min(lifeData[i3], 0.03);
        }
      }
      points.visible = particleCount > 0;
      if (particleCount) {
        geometry.setDrawRange(0, particleCount);
        positionAttribute.clearUpdateRanges();
        colorAttribute.clearUpdateRanges();
        positionAttribute.addUpdateRange(0, particleCount * 4);
        colorAttribute.addUpdateRange(0, particleCount * 4);
        positionAttribute.needsUpdate = colorAttribute.needsUpdate = true;
      }
    },
  };
  return particles as typeof particles & WaterRings;
}
