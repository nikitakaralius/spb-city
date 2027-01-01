import { hooks } from '../../../game.ts';
import { addMesh } from '../render/mesh-registry.ts';
import { BufferAttribute, InstancedBufferAttribute, InstancedBufferGeometry } from 'three';
import { walkers, walkersState } from './walkers/kit.ts';
import { tramModeState } from '../player/tram-mode.ts';
import { player } from '../player/placement.ts';
import { isPlazaSpotFree, updateSitters } from './sitters.ts';
import { crowdFactor } from '../traffic/density.ts';
import { currentSky } from '../weather/day-state.ts';
import { gs } from '../ui/graphics-settings.ts';
import { propGeometriesState } from '../props/prop-geometries.ts';
import { isInSight } from '../render/draw-pass/in-sight.ts';
import type { CrowdPerson } from './walkers/kit.ts';

/** чем части вокруг движка добавляют в город свои сетки */
export const renderTools = {
  add: (...mesh: Parameters<typeof addMesh>) => addMesh(...mesh),
  Geometry: InstancedBufferGeometry,
  Attribute: BufferAttribute,
  InstancedAttribute: InstancedBufferAttribute,
  isInSight,
};

export function drawPeople(dt: number) {
  hooks.drawWorld(renderTools);
  walkersState.crowd.draw(
    hooks
      .showCrowd(tramModeState.tramPassengers ? (walkers as CrowdPerson[]).concat(tramModeState.tramPassengers.people) : walkers)
      .concat(
        player.eyeHeight < 70 && !hooks.battle ? updateSitters() : [],
        walkersState.crowd.plaza(dt, crowdFactor('man', currentSky) * gs.crowd, isPlazaSpotFree),
        walkersState.crowd.extraPeople,
      ),
    propGeometriesState.instanceOrigin,
  );
}
