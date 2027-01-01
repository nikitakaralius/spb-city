import litePeopleSource from './lite/lite-people.frag.glsl';
import liteLightGlsl from './lite/lite-light.glsl';
import liteFoliageSource from './lite/lite-foliage.frag.glsl';
import { fillSlots } from '../../shared/glsl.ts';

export const litePeopleFragment = fillSlots(litePeopleSource, { light: liteLightGlsl });

/** строит лёгкий шейдер листвы из обычного */
export const makeLiteFoliageFragment = (source: string) => source.slice(0, source.indexOf('/* fr:')) + '\n' + liteFoliageSource;
