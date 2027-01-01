import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_SIZE, tileIndexAt } from '../../../shared/city/grid.ts';
import { groundHeightAt, groundHeightState, isWaterAt, roadDeckHeightAt, roadsNear } from '../../city/ground-height.ts';
import crowdFragment from '../../people/crowd/create-crowd/shaders/crowd.frag.glsl';
import crowdVertex from '../../people/crowd/create-crowd/shaders/crowd.vert.glsl';
import personFragment from '../../people/shaders/person.frag.glsl';
import personVertex from '../../people/shaders/person.vert.glsl';
import { walkers } from '../../people/walkers/kit.ts';
import { boatObstacles } from '../../player/boat-mode.ts';
import {
  collideWithParkedCars,
  collideWithTrams,
  isInsideBuilding,
  prepareWallSegments,
  pushOutOfWalls,
  wallSegmentsOf,
} from '../../player/collision.ts';
import { movementState } from '../../player/movement.ts';
import { createPlayerMovement } from '../../player/on-foot.ts';
import { placementState, player } from '../../player/placement.ts';
import { citySound, soundPan } from '../../player/surroundings.ts';
import { carState } from '../../player/vehicle-modes.ts';
import { createLooseProps } from '../../props/loose-bodies/create-loose-props.ts';
import { buildPropGeometry, propGeometries } from '../../props/prop-geometries.ts';
import { createMaterial } from '../../render/materials.ts';
import { addMesh, scene } from '../../render/mesh-registry.ts';
import { createParticles } from '../../render/particles.ts';
import { renderFrameState } from '../../render/render-frame.ts';
import { requestShader } from '../../render/shader-queue.ts';
import { sharedUniforms } from '../../render/shared-uniforms.ts';
import { isMobile } from '../../render/renderer.ts';
import { detailTiles, tileStreamingState, tiles } from '../../tiles/tile-streaming.ts';
import { movingCars, standingCars, streetTrafficState } from '../../traffic/street-traffic.ts';
import { gs } from '../../ui/graphics-settings.ts';
import { hudState, showToast } from '../../ui/hud.ts';
import { floodState } from '../../water/flood.ts';
import { currentSky } from '../../weather/day-state.ts';
import { sampleWind, windSample } from '../../weather/wind.ts';
import { updateScheduler } from '../quality-level.ts';

/** ходьба, свободные предметы и частицы вокруг игрока */
export function setUpPlayerMovement() {
  movementState.effects = createParticles({
    scene,
    createMaterial,
    getWaterLevel: () => floodState.waterLevel,
    floorY: () => (isWaterAt(player.x, player.y) || player.g < 0 ? floodState.waterLevel - 0.02 : 0.02),
  });
  const worldContext = {
    job: updateScheduler.job,
    add: addMesh,
    scene,
    createMaterial,
    proto: buildPropGeometry,
    propGeometries,
    city: tileStreamingState.city,
    player,
    detailTiles,
    tiles,
    segs: wallSegmentsOf,
    segsUp: prepareWallSegments,
    water: isWaterAt,
    ground: groundHeightAt,
    deck: roadDeckHeightAt,
    roadsNear,
    tileOf: tileIndexAt,
    tileSize: TILE_SIZE,
    cityMinX: CITY_MIN_X,
    cityMinY: CITY_MIN_Y,
    tileColumns: TILE_COLUMNS,
    cars: movingCars,
    still: standingCars,
    people: walkers,
    trams: () => streetTrafficState.trams,
    citySound,
    getConditions: () => currentSky,
    waterLevel: () => floodState.waterLevel,
    qualityLevel: () => gs.phys,
    mode: () => placementState.playerMode,
    isInsideBuilding,
    particles: movementState.effects,
    toast: showToast,
    pan: soundPan,
    carState: () => (placementState.playerMode == 'car' ? carState : null),
    wind: (x: number, y: number) => sampleWind(x, y, sharedUniforms.uTime.value),
    windSample,
    time: () => sharedUniforms.uTime.value,
    push: pushOutOfWalls,
    collideWithParkedCars,
    pushFromTrams: collideWithTrams,
    getScenes: () => hudState.placeScenes,
    wet: (x: number, y: number) => groundHeightState.isInsidePier(x, y),
    things: () => movementState.looseProps,
    hulls: boatObstacles,
  };
  movementState.locomotion = createPlayerMovement(worldContext);
  movementState.looseProps = createLooseProps(worldContext);
  movementState.effects!.ring = (x: number, y: number, strength: number) =>
    renderFrameState.waterEffects && renderFrameState.waterEffects.splash && renderFrameState.waterEffects.splash(x, y, strength);
}

/** шейдеры людей, которых ещё не видно */
export function requestPeopleShaders() {
  requestShader(personVertex, personFragment, '').want(isMobile ? 2 : 2.5);
  if (isMobile) {
    requestShader(crowdVertex, crowdFragment, '').want(2.4);
  }
}
