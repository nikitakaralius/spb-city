import { createCrowd } from '../../people/crowd/create-crowd.ts';
import crowdFragment from '../../people/crowd/create-crowd/shaders/crowd.frag.wgsl';
import crowdVertex from '../../people/crowd/create-crowd/shaders/crowd.vert.wgsl';
import { threeClasses } from '../metro-station.ts';
import { createMaterial } from './materials.ts';
import { createVisiblePeople } from './visible-people.ts';
import type { Crowd } from '../../people/crowd/create-crowd.ts';
import type { EngineGeometry, EngineMesh } from '../../render/draw-batching.ts';
import type { UniformMap } from '../../render/three-internals.ts';
import type { MetroContext, MetroPlace } from '../metro-ride.ts';
import type { CrowdShaders } from './crowd-shaders.ts';
import type { Passenger } from './passengers.ts';
import type { MetroStage } from './stage.ts';

interface CrowdDrawingParts {
  context: MetroContext;
  metro: MetroPlace;
  stage: MetroStage;
  crowdShaders: CrowdShaders;
  crowd: Passenger[];
}

/** рисует людей в метро теми же фигурами, что и прохожих в городе */
export const createCrowdDrawing = ({ context, metro, stage, crowdShaders, crowd }: CrowdDrawingParts) => {
  const { player, sharedUniforms } = context;
  const viewer = {
    x: 0,
    y: 0,
    yaw: 0,
    eyeHeight: 1.62,
  };
  const crowdMeshes: EngineMesh[] = [];
  const collectVisiblePeople = createVisiblePeople({ metro, stage, crowd });
  let peopleRenderer: Crowd;
  let lastPeopleTime = 0;

  const addCrowdMesh = (geometry: EngineGeometry, vertexSource: string, fragmentSource: string, crowdUniforms: UniformMap): EngineMesh => {
    const crowdMesh = new threeClasses.Mesh(
      geometry,
      createMaterial(crowdShaders.vertex(vertexSource), crowdShaders.fragment(fragmentSource), {
        ...stage.uniforms,
        uTime: sharedUniforms.uTime,
        ...crowdUniforms,
      }),
    ) as unknown as EngineMesh;
    crowdMesh.frustumCulled = false;
    stage.scene.add(crowdMesh);
    crowdMeshes.push(crowdMesh);
    return crowdMesh;
  };

  /** невидимый меш, чтобы шейдер толпы собрался вместе с остальными */
  const addShaderSample = () => {
    addCrowdMesh(new threeClasses.BufferGeometry() as EngineGeometry, crowdVertex, crowdFragment, {}).visible = false;
    crowdMeshes.pop();
  };

  const start = () => {
    peopleRenderer = createCrowd({
      add: addCrowdMesh,
      player: viewer,
      time: () => sharedUniforms.uTime.value,
      winter: context.winter || (() => false),
      rain: () => 0,
      night: () => 1,
      qual: context.qual || (() => 1),
      dry: 1,
    });
  };

  const drawPeople = (dt: number) => {
    const visibleActors = collectVisiblePeople(peopleRenderer, dt);
    viewer.x = metro.x;
    viewer.y = -metro.z;
    viewer.yaw = player.yaw;
    peopleRenderer.draw(visibleActors, [0, 0]);
    for (const peopleMesh of crowdMeshes) {
      peopleMesh.visible = !!peopleMesh.userData.on;
    }
  };

  const animatePeople = () => {
    const now = sharedUniforms.uTime.value;
    const dt = Math.min(0.1, Math.max(0, now - lastPeopleTime));
    lastPeopleTime = now;
    drawPeople(dt);
  };

  return { start, addShaderSample, animatePeople };
};
