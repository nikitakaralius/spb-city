import { BufferAttribute, BufferGeometry, Mesh } from 'three';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import fountainPoolFragment from './shaders/fountain-pool.frag.wgsl';
import fountainPoolVertex from './shaders/fountain-pool.vert.wgsl';
import fountainVertex from './shaders/fountain.vert.wgsl';
import sprayFragment from './shaders/spray.frag.wgsl';
import type { AddPoints } from './points.ts';
import type { CreateMaterial } from '../../render/materials.ts';
import type { Fountain } from '../../../shared/city/fountains.ts';
import type { Player } from '../../player/placement.ts';
import type { Scene } from 'three';

const JET_PARTICLES = 7800;

/** чаши всех фонтанов одним мешем */
const buildPoolGeometry = (fountains: Fountain[]) => {
  const poolPositions: number[] = [];
  const poolRadii: number[] = [];
  const poolIndices: number[] = [];
  for (const { x, y, r: radius, outline: polygon, w: isWide } of fountains) {
    const firstVertex = poolRadii.length;
    const sides = polygon ? polygon.length : 32;
    for (let i = 0; i <= sides; i++) {
      const angle = (i * Math.PI) / 16;
      if (polygon) {
        poolPositions.push(x, y, i ? polygon[i - 1][0] : 0, i ? polygon[i - 1][1] : 0);
      } else {
        poolPositions.push(x, y, i ? Math.cos(angle) * (radius - 0.03) : 0, i ? Math.sin(angle) * (radius - 0.03) : 0);
      }
      poolRadii.push(isWide ? 400 : polygon ? radius * 1.2 : radius);
      if (i) {
        poolIndices.push(firstVertex, firstVertex + i, firstVertex + (i < sides ? i + 1 : 1));
      }
    }
  }
  const poolGeometry = new BufferGeometry()
    .setAttribute('position', new BufferAttribute(new Float32Array(poolPositions), 4))
    .setAttribute('aR', new BufferAttribute(new Float32Array(poolRadii), 1));
  poolGeometry.setIndex(poolIndices);
  return poolGeometry;
};

/** струи и чаши фонтанов; частицы достаются восьми ближайшим */
interface FountainsParts {
  fountains: Fountain[];
  /** струи: x, y, радиус, вид */
  getFountainJets: (fountain: Fountain) => number[][];
  extraJets: number[][];
  addPoints: AddPoints;
  makeShader: CreateMaterial;
  scene: Scene;
  player: Player;
}

export function createFountains({ fountains, getFountainJets, extraJets, addPoints, makeShader, scene, player }: FountainsParts) {
  const jetPositions = new Float32Array(JET_PARTICLES * 4);
  const jetParams = new Float32Array(JET_PARTICLES * 4);
  let lastX = 1000000000;
  let lastY = 0;
  const fountainPoints = addPoints(
    new BufferGeometry()
      .setAttribute('position', new BufferAttribute(jetPositions, 4))
      .setAttribute('aV', new BufferAttribute(jetParams, 4)),
    fountainVertex,
    sprayFragment,
    4,
  );
  const pools = new Mesh(buildPoolGeometry(fountains), makeShader(fountainPoolVertex, fountainPoolFragment, {}, {}));
  pools.frustumCulled = false;
  pools.visible = false;
  scene.add(pools);
  const findNearbyJets = () => {
    const nearby: [distance: number, fountain: Fountain][] = [];
    for (const fountain of fountains) {
      const distance = vectorLength(fountain.x - player.x, fountain.y - player.y);
      if (distance < 170 + (fountain.w ? 20 : 0)) {
        nearby.push([fountain.w ? distance - fountain.r - 20 : distance, fountain]);
      }
    }
    nearby.sort((a, b) => a[0] - b[0]);
    const jets: number[][] = [];
    for (const [, fountain] of nearby.slice(0, 8)) {
      jets.push(...getFountainJets(fountain));
    }
    for (const jet of extraJets) {
      if (vectorLength(jet[0] - player.x, jet[1] - player.y) < 170) {
        jets.push(jet);
      }
    }
    return jets;
  };
  const refreshFountains = () => {
    if (vectorLength(player.x - lastX, player.y - lastY) < 12) {
      return;
    }
    lastX = player.x;
    lastY = player.y;
    const jets = findNearbyJets();
    let totalWeight = 0;
    for (const jet of jets) {
      totalWeight += jet[3] ? 1 : 6;
    }
    const perWeight = Math.min(200, (JET_PARTICLES / (totalWeight || 1)) | 0);
    let offset = 0;
    for (const [x, y, radius, kind] of jets) {
      for (let i = 0, count = kind ? perWeight : perWeight * 6; i < count; i++, offset += 4) {
        const isColumn = kind || i % 4 == 3;
        jetPositions.set([x, y, radius, kind == 1 ? 1 : 0], offset);
        jetParams.set([isColumn ? Math.random() * 6.283 : (i % 10) * 0.6283, Math.random(), +isColumn, Math.random()], offset);
      }
    }
    fountainPoints.geometry.setDrawRange(0, offset / 4);
    fountainPoints.geometry.attributes.position.needsUpdate = fountainPoints.geometry.attributes.aV.needsUpdate = true;
    fountainPoints.any = offset > 0;
  };
  return { fountainPoints, pools, refreshFountains };
}
