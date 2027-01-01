import waterVertexSource from './shaders/water.vert.wgsl';
import waterFragmentSource from './shaders/water.frag.wgsl';
import lampGlintSource from './shaders/lamp-glint.frag.wgsl';
import { fillSlots } from '../../shared/shader-text.ts';
import { waveShader } from './waves.ts';

export const waterVertex = fillSlots(waterVertexSource, { waves: waveShader });

export const waterFragment = fillSlots(waterFragmentSource, { waves: waveShader });

export const lampGlintFragment = fillSlots(lampGlintSource, { waves: waveShader });
