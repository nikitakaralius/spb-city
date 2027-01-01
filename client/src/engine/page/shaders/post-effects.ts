import atmosphereCompositeSource from './post-effects/atmosphere-composite.frag.wgsl';
import compositeSource from './post-effects/composite.frag.wgsl';
import { fillSlots } from '../../shared/shader-text.ts';

/** строит сборку кадра с эффектами */
export const makeAtmosphereCompositeFragment = (defines: string) => fillSlots(atmosphereCompositeSource, { effects: defines });

/** фрагментный шейдер финальной сборки кадра */
export const compositeFragment = (defines: string) => fillSlots(compositeSource, { effects: defines });
