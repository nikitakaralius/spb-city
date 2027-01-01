import crowdLighting from './shaders/metro-crowd-lighting.wgsl';
import crowdHeader from './shaders/metro-crowd-header.wgsl';
import { withDefines } from '../../../shared/shader-text.ts';
import { ESCALATOR_SLOPE } from '../metro-station/kit.ts';

export type CrowdShaders = ReturnType<typeof createCrowdShaders>;

/** добавляет к шейдерам прохожих свет метро: лампы станции вместо солнца и уличных фонарей */
export const createCrowdShaders = () => {
  const lighting = withDefines(crowdLighting, { ESCALATOR_SLOPE });
  return {
    vertex: (source: string) => crowdHeader + source,
    fragment: (source: string) => crowdHeader + lighting + source,
  };
};
