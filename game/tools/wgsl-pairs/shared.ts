import { describeValue } from '../../../client/src/engine/page/gpu/values.ts';
import { placeShared } from '../../../client/src/engine/page/gpu/wgsl/compose.ts';
import { KINDS } from '../../../client/src/engine/page/gpu/wgsl/numbers.ts';
import { sharedUniforms, startSharedUniforms } from '../../../client/src/engine/page/render/shared-uniforms.ts';

export const TYPES_OF: { [kind: string]: string } = Object.fromEntries(Object.entries(KINDS).map(([type, kind]) => [kind, type]));

/** Общие значения игры: настоящие, из shared-uniforms.ts. */
export const placeAll = () => {
  startSharedUniforms();
  const described = Object.entries(sharedUniforms).flatMap(([name, { value }]) => describeValue(name, value) ?? []);
  return { fields: placeShared(described), values: described.map(({ name, kind, count }) => [name, TYPES_OF[kind], count]) };
};
