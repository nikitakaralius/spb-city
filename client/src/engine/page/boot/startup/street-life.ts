import { hooks } from '../../../../game.ts';
import { DynamicDrawUsage, Vector3 } from 'three';
import { tileIndexAt } from '../../../shared/city/grid.ts';
import { groundHeightAt, isWaterAt } from '../../city/ground-height.ts';
import { createCrowd } from '../../people/crowd/create-crowd.ts';
import { walkersState } from '../../people/walkers/kit.ts';
import { makeWayForPlayer } from '../../people/walkers/step-walker.ts';
import { createParkAnimals } from '../../places/park-animals/create-park-animals.ts';
import { allPlaces } from '../../places/registry.ts';
import { createSceneManager } from '../../places/scene-engine.ts';
import { hasNoScenes } from '../../places/mode.ts';
import { isInsideBuilding, isInsideLandmark } from '../../player/collision.ts';
import { placementState, player } from '../../player/placement.ts';
import { surroundingsState } from '../../player/surroundings.ts';
import { buildGrassTuft } from '../../props/grass.ts';
import grassFragment from '../../props/shaders/grass.frag.wgsl';
import grassVertex from '../../props/shaders/grass.vert.wgsl';
import { buildPropGeometry, grassField, propGeometries, propGeometriesState } from '../../props/prop-geometries.ts';
import { addMesh } from '../../render/mesh-registry.ts';
import { postPipeline } from '../../render/post-processing.ts';
import { camera } from '../../render/render-frame.ts';
import { makeUniform, sharedUniforms } from '../../render/shared-uniforms.ts';
import { isMobile } from '../../render/renderer.ts';
import { detailTiles, isWeakAndLow, tiles } from '../../tiles/tile-streaming.ts';
import { instancedGeometry } from '../../tiles/visibility.ts';
import { hudState, showToast } from '../../ui/hud.ts';
import { floodState } from '../../water/flood.ts';
import { currentSky, dayStateState, weather } from '../../weather/day-state.ts';
import { isLightDesktop, qualityLevel, requestedQuality, updateScheduler } from '../quality-level.ts';
import { addDynamicInstances } from './instanced-meshes.ts';
import type { BufferAttribute } from 'three';
import type { SceneTools } from '../../places/scene-engine.ts';

/** прохожие */
export function setUpCrowd() {
  walkersState.crowd = createCrowd({
    job: updateScheduler.job,
    add: addMesh,
    player,
    time: () => sharedUniforms.uTime.value,
    winter: () => currentSky.win > 0.4,
    rain: () => sharedUniforms.uPour.value,
    night: () => currentSky.night,
    dodge: makeWayForPlayer,
    qual: () => (isLightDesktop() ? 0 : Math.max(qualityLevel, requestedQuality > 2 ? 3 : 0)),
    go: (...programArgs: Parameters<typeof postPipeline.go>) => postPipeline.go(...programArgs),
  });
}

/** чайки */
export function setUpGulls() {
  surroundingsState.gullMesh = addDynamicInstances(propGeometries.gull, 12, '');
}

/** трава вокруг игрока */
export function setUpGrass() {
  const grassBladeCount = isMobile ? 3600 : 14400;
  const originUniform = makeUniform(new Vector3());
  const grassGeometry = instancedGeometry(
    buildPropGeometry((shape) => buildGrassTuft(shape, isMobile)),
    new Float32Array(grassBladeCount * 4),
    new Float32Array(grassBladeCount * 4),
    0,
  );
  (grassGeometry.attributes.iA as BufferAttribute).setUsage(DynamicDrawUsage);
  (grassGeometry.attributes.iB as BufferAttribute).setUsage(DynamicDrawUsage);
  propGeometriesState.grassMesh = addMesh(
    grassGeometry,
    grassVertex,
    grassFragment,
    {
      uO: originUniform,
      uR: makeUniform(20),
    },
    '',
    {
      noShadow: true,
      refl: false,
    },
  );
  propGeometriesState.grassMesh.userData.originUniform = originUniform;
  propGeometriesState.grassMesh.userData.on = false;
}

/** сценки на улицах */
export function setUpPlaceScenes() {
  hudState.placeScenes = createSceneManager({
    lite: () => !requestedQuality,
    weak: isWeakAndLow,
    job: updateScheduler.job,
    fov: () => camera.fov,
    list: hooks.battle || hasNoScenes(location) ? [] : allPlaces,
    add: addMesh,
    proto: buildPropGeometry,
    propGeometries,
    player,
    ground: groundHeightAt as SceneTools['groundAt'],
    time: () => dayStateState.timeOfDayKey,
    getWeather: () => weather.now,
    go: (...programArgs: Parameters<typeof postPipeline.go>) => postPipeline.go(...programArgs),
  });
}

/** звери в парках */
export function setUpParkAnimals() {
  hudState.parkAnimals = createParkAnimals({
    add: addMesh,
    proto: buildPropGeometry,
    player,
    sharedUniforms,
    tiles,
    tileOf: tileIndexAt,
    ground: groundHeightAt,
    lawn: Object.assign((x: number, y: number) => grassField.lawn(x, y), {
      ready: (x: number, y: number) => detailTiles.has(tileIndexAt(x, y)),
    }),
    water: isWaterAt,
    isInsideBuilding,
    inSol: isInsideLandmark,
    waterLevel: () => floodState.waterLevel,
    win: () => currentSky.win,
    qual: () => qualityLevel,
    mode: () => placementState.playerMode,
    toast: showToast,
    trackMotion: (...programArgs: Parameters<typeof postPipeline.go>) => postPipeline.go(...programArgs),
  });
}
