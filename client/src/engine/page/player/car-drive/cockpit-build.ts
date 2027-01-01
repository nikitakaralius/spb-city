import { buildCarCockpitGeometry } from '../car-cockpit.ts';
import { drawDashboardAtlas } from '../car-interior.ts';
import cabinFragment from '../shaders/cabin.frag.wgsl';
import cabinVertex from '../shaders/cabin.vert.wgsl';
import type { BufferGeometry, DataTexture, Mesh, Texture } from 'three';
import type { EngineMaterial } from '../../render/materials.ts';
import type { ThreeLibrary } from '../car-cockpit/cockpit-mesh.ts';
import type { CarGame, PlayerCar } from '../car-drive.ts';
import type { DashboardAtlas } from '../car-interior.ts';
import type { WallsOffRoads } from './wall-gaps.ts';

const createCockpitInputs = (THREE: ThreeLibrary) => ({
  parts: { value: Array.from({ length: 10 }, () => new THREE.Matrix4()) },
  viewProjection: { value: new THREE.Matrix4() },
  atlas: { value: null as Texture | null },
  dashLights: { value: new THREE.Vector4() },
  mirrorCars: { value: [0, 1, 2].map(() => new THREE.Vector4()) },
  wiper: { value: new THREE.Vector4(-1, 1, 0, 0) },
  time: { value: 0 },
  speed: { value: 0 },
});

/** салон: что видит шейдер, сетка и подготовка по частям */
export interface Cockpit {
  inputs: ReturnType<typeof createCockpitInputs>;
  geometry: BufferGeometry | null;
  rainGlassMesh: Mesh | null;
  setVisible: (isVisible: boolean) => void;
  prepare: (budgetMs?: number) => boolean;
  buildTime: () => number;
}

/** готовит салон по частям, чтобы не задержать кадр: геометрия, приборы, меш, стены вокруг, шейдер */
export function createCockpit({ game, car, getWallsOffRoads }: { game: CarGame; car: PlayerCar; getWallsOffRoads: WallsOffRoads }) {
  const { THREE, player } = game;
  const inputs = createCockpitInputs(THREE);
  const cockpit = { inputs, geometry: null, rainGlassMesh: null } as unknown as Cockpit;
  let warmupStep = 0;
  let buildSteps: Generator<undefined, BufferGeometry | DashboardAtlas | undefined> | null = null;
  let atlasTexture: DataTexture | null = null;
  let cockpitMaterial: EngineMaterial | null = null;
  let prepareStartedAt = 0;
  cockpit.setVisible = (isVisible: boolean) => {
    if (car.mesh) {
      car.mesh.userData.on = isVisible;
    }
    if (cockpit.rainGlassMesh && !isVisible) {
      cockpit.rainGlassMesh.visible = false;
    }
  };
  const cabinInputs = () => ({
    uK: inputs.parts,
    uVR: inputs.viewProjection,
    uAt: inputs.atlas,
    uDl: inputs.dashLights,
    uRv: inputs.mirrorCars,
  });
  const buildGeometry = (startedAt: number, budgetMs: number) => {
    buildSteps ||= buildCarCockpitGeometry(THREE);
    do {
      const buildStep = buildSteps!.next();
      if (buildStep.done) {
        cockpit.geometry = buildStep.value as BufferGeometry;
        buildSteps = null;
      }
    } while (!cockpit.geometry && performance.now() - startedAt < budgetMs);
  };
  const drawAtlas = (startedAt: number, budgetMs: number) => {
    buildSteps ||= drawDashboardAtlas();
    let atlas: DashboardAtlas | undefined;
    do {
      const atlasStep = buildSteps!.next();
      if (atlasStep.done) {
        atlas = atlasStep.value as DashboardAtlas;
      }
    } while (!atlas && performance.now() - startedAt < budgetMs * 0.6);
    if (atlas) {
      buildSteps = null;
      atlasTexture = new THREE.DataTexture(atlas.data, atlas.w, atlas.h);
      atlasTexture.colorSpace = THREE.NoColorSpace;
      atlasTexture.magFilter = THREE.LinearFilter;
      atlasTexture.minFilter = THREE.LinearMipmapLinearFilter;
      atlasTexture.generateMipmaps = true;
      atlasTexture.anisotropy = 4;
      atlasTexture.needsUpdate = true;
      inputs.atlas.value = atlasTexture;
      game.up(atlasTexture);
    }
  };
  const addMesh = () => {
    const mesh = (car.mesh = game.add(cockpit.geometry!, cabinVertex, cabinFragment, cabinInputs(), '', {
      noShadow: true,
      refl: false,
    }));
    mesh.userData.on = false;
    mesh.userData.sortRank = 0;
  };
  const prepareWalls = () => {
    const warmupX = player.x + (warmupStep & 1 ? 130 : -130);
    const warmupY = player.y + (warmupStep & 2 ? 130 : -130);
    warmupStep++;
    getWallsOffRoads(game.tileOf(warmupX, warmupY), warmupX, warmupY);
  };
  cockpit.prepare = (budgetMs = 5) => {
    if (car.isReady) {
      return true;
    }
    prepareStartedAt ||= performance.now();
    if (!cockpitMaterial) {
      cockpitMaterial = game.createMaterial(cabinVertex, cabinFragment, cabinInputs());
      cockpitMaterial.userData.ok.want(4);
    }
    cockpitMaterial.userData.ok.see(4);
    const startedAt = performance.now();
    if (!cockpit.geometry) {
      buildGeometry(startedAt, budgetMs);
      return false;
    }
    if (!atlasTexture) {
      drawAtlas(startedAt, budgetMs);
      return false;
    }
    if (!car.mesh) {
      addMesh();
      return false;
    }
    if (warmupStep < 4) {
      prepareWalls();
      return false;
    }
    if (!cockpitMaterial.userData.ok.r && performance.now() - prepareStartedAt < 6000) {
      return false;
    }
    car.isReady = true;
    return true;
  };
  cockpit.buildTime = () => (prepareStartedAt ? performance.now() - prepareStartedAt : 0);
  return cockpit;
}
