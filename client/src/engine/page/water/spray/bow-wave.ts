import { BufferAttribute, BufferGeometry, Mesh, Vector4 } from 'three';
import { waveHeight } from '../waves.ts';
import bowWaveFragment from './shaders/bow-wave.frag.wgsl';
import bowWaveVertex from './shaders/bow-wave.vert.wgsl';
import type { CreateMaterial } from '../../render/materials.ts';
import type { Drops } from './drops.ts';
import type { Player } from '../../player/placement.ts';
import type { Scene } from 'three';

const buildBowGeometry = () => {
  const bowPositions: number[] = [];
  const bowIndices: number[] = [];
  for (const side of [-1, 1]) {
    for (let i = 0; i < 30; i++) {
      for (let j = 0; j < 8; j++) {
        const a = bowPositions.length / 3;
        bowPositions.push(i / 29, j / 7, side);
        if (i < 29 && j < 7) {
          bowIndices.push(a, a + 1, a + 8, a + 1, a + 9, a + 8);
        }
      }
    }
  }
  const bowGeometry = new BufferGeometry().setAttribute('position', new BufferAttribute(new Float32Array(bowPositions), 3));
  bowGeometry.setIndex(bowIndices);
  return bowGeometry;
};

const hullHalfWidth = (z: number) => 1.24 * Math.sqrt(Math.max(0, Math.min(1, (3.8 - z) / 3)));

/** бурун и брызги у носа катера */
export function createBowWave({
  makeShader,
  scene,
  player,
  addDrop,
}: {
  makeShader: CreateMaterial;
  scene: Scene;
  player: Player;
  addDrop: Drops['addDrop'];
}) {
  const boatPlace = {
    value: new Vector4(),
  };
  const boatShape = {
    value: new Vector4(),
  };
  const bowWave: Mesh & { on?: boolean } = new Mesh(
    buildBowGeometry(),
    makeShader(
      bowWaveVertex,
      bowWaveFragment,
      {
        uB: boatPlace,
        uC: boatShape,
      },
      {
        transparent: true,
        depthWrite: false,
      },
    ),
  );
  bowWave.frustumCulled = false;
  bowWave.renderOrder = 4;
  bowWave.visible = false;
  scene.add(bowWave);
  let lastBoatYaw = 0;
  let smoothTurn = 0;
  let travelled = 0;
  let spawnCarry = 0;
  const rand = Math.random;
  const addSideSpray = (boatSpeed: number, speedShare: number, sinH: number, cosH: number, crestOffset: number, waterY: number, count: number) => {
    const side = rand() < 0.5 + smoothTurn * 0.3 ? -1 : 1;
    const along = 0.12 + rand() * 0.6;
    const z = crestOffset - along * 6.4;
    const isBigDrop = count % 6 == 0;
    const turnBoost = Math.max(0, 1 + side * -smoothTurn * 0.8);
    const offset = hullHalfWidth(z) + (0.55 + 3.1 * along) * speedShare * turnBoost * 0.6;
    const sideX = cosH * side;
    const sideY = -sinH * side;
    const sideSpeed = (1.6 + 2.4 * speedShare) * turnBoost;
    addDrop(
      player.x + sinH * z + sideX * offset,
      waterY + 0.12 + 0.5 * speedShare * turnBoost * (1 - along),
      player.y + cosH * z + sideY * offset,
      sideX * sideSpeed * (0.6 + rand() * 0.8) + sinH * boatSpeed * 0.4,
      (1.2 + rand() * 3.3) * (0.4 + 0.6 * speedShare) * turnBoost,
      sideY * sideSpeed * (0.6 + rand() * 0.8) + cosH * boatSpeed * 0.4,
      isBigDrop ? 0.2 + rand() * 0.3 : 0.014 + rand() * rand() * 0.05,
    );
  };
  const addSternSpray = (boatSpeed: number, waterLevel: number, sinH: number, cosH: number) => {
    const across = (rand() - 0.5) * 1.1;
    addDrop(
      player.x - sinH * 4 + cosH * across,
      waterLevel + 0.1,
      player.y - cosH * 4 - sinH * across,
      -sinH * 1.2 + sinH * boatSpeed * 0.25,
      1 + rand() * 1.7,
      -cosH * 1.2 + cosH * boatSpeed * 0.25,
      rand() < 0.4 ? 0.2 + rand() * 0.25 : 0.03 + rand() * 0.05,
    );
  };
  const sail = (dt: number, waterLevel: number, boatSpeed: number) => {
    const heading = player.boatYaw!;
    const sinH = Math.sin(heading);
    const cosH = Math.cos(heading);
    const speedShare = Math.min(1, (boatSpeed - 2.5) / 11);
    const planing = Math.min(1, Math.max(0, (boatSpeed - 4) / 9));
    const turnRate = Math.atan2(Math.sin(heading - lastBoatYaw), Math.cos(heading - lastBoatYaw)) / (dt || 1);
    lastBoatYaw = heading;
    smoothTurn += (Math.max(-1, Math.min(1, turnRate)) - smoothTurn) * Math.min(1, dt * 5);
    travelled = (travelled + boatSpeed * dt) % 977;
    const crestOffset = 2.5 - planing * 1.5;
    const waterY = waterLevel + waveHeight(player.x + sinH * crestOffset, player.y + cosH * crestOffset);
    boatPlace.value.set(player.x, -player.y, heading, travelled);
    boatShape.value.set(speedShare, smoothTurn, crestOffset, waterY);
    spawnCarry += dt * (20 + 230 * speedShare);
    let count = Math.min(18, spawnCarry | 0);
    for (spawnCarry -= count | 0; count > 0; count--) {
      addSideSpray(boatSpeed, speedShare, sinH, cosH, crestOffset, waterY, count);
    }
    if (speedShare > 0.5 && rand() < dt * 26) {
      addSternSpray(boatSpeed, waterLevel, sinH, cosH);
    }
  };
  const rest = () => {
    lastBoatYaw = player.boatYaw || 0;
  };
  return { bowWave, sail, rest };
}
