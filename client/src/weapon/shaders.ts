import weaponVertex from './shaders/weapon.vert.wgsl';
import weaponFragment from './shaders/weapon.frag.wgsl';
/** Детали оружия и рука: свет солнца, неба, земли и вспышки. */
export const SOLID = { vertex: weaponVertex, fragment: weaponFragment };
