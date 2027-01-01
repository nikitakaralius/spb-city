import { BufferAttribute, BufferGeometry, DynamicDrawUsage } from 'three';
import { sea } from '../waves.ts';
import sprayFragment from './shaders/spray.frag.wgsl';
import sprayVertex from './shaders/spray.vert.wgsl';
import type { AddPoints } from './points.ts';

/** капли и всплески: до 3600 капель, новые вытесняют старые */
export type Drops = ReturnType<typeof createDrops>;

export function createDrops({ addPoints }: { addPoints: AddPoints }) {
  const dropPositions = new Float32Array(14400).fill(-9000);
  const dropVelocities = new Float32Array(3600 * 4);
  const dropGeometry = new BufferGeometry()
    .setAttribute('position', new BufferAttribute(dropPositions, 4).setUsage(DynamicDrawUsage))
    .setAttribute('aV', new BufferAttribute(dropVelocities, 4).setUsage(DynamicDrawUsage));
  const drops = addPoints(dropGeometry, sprayVertex, sprayFragment, 4);
  let nextDrop = 0;
  let lastDropTime = -9;
  let isDirty = false;
  const rand = Math.random;
  const addDrop = (x: number, height: number, y: number, vx: number, vy: number, vz: number, size: number) => {
    const offset = nextDrop * 4;
    dropPositions[offset] = x;
    dropPositions[offset + 1] = height;
    dropPositions[offset + 2] = -y;
    dropPositions[offset + 3] = sea.time;
    dropVelocities[offset] = vx;
    dropVelocities[offset + 1] = vy;
    dropVelocities[offset + 2] = -vz;
    dropVelocities[offset + 3] = size;
    nextDrop = (nextDrop + 1) % 3600;
    isDirty = true;
    lastDropTime = sea.time;
  };
  const burst = (x: number, y: number, height: number, power = 1, dirX = 0, dirY = 0) => {
    for (let i = 0; i < 20 + power * 14; i++) {
      const angle = rand() * 6.283;
      const speed = rand() * 1.5 * power;
      const isBigDrop = i % 5 == 0;
      const radius = rand() * power * 0.9;
      addDrop(
        x + Math.cos(angle) * radius,
        height,
        y + Math.sin(angle) * radius,
        Math.cos(angle) * speed + dirX * power,
        (isBigDrop ? 2.8 + rand() * 4.2 : 3.6 + rand() * rand() * 7) * Math.sqrt(power),
        Math.sin(angle) * speed + dirY * power,
        isBigDrop ? 0.6 + rand() * 0.95 : 0.04 + rand() * 0.09,
      );
    }
  };
  const areFlying = () => sea.time - lastDropTime < 3;
  const upload = () => {
    if (isDirty) {
      dropGeometry.attributes.position.needsUpdate = dropGeometry.attributes.aV.needsUpdate = true;
      isDirty = false;
    }
  };
  return { drops, addDrop, burst, areFlying, upload };
}
