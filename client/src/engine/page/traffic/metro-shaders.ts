import metroVertexSource from './shaders/metro.vert.wgsl';
import metroFragmentSource from './shaders/metro.frag.wgsl';
import { withDefines } from '../../shared/shader-text.ts';
import { ESCALATOR_SLOPE } from './metro-station/kit.ts';

export const metroVertexHighp = withDefines(metroVertexSource, { ESCALATOR_SLOPE });

export const metroFragment = withDefines(metroFragmentSource, { ESCALATOR_SLOPE });
