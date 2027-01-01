import {
  BufferAttribute,
  BufferGeometry,
  CanvasTexture,
  DoubleSide,
  InstancedBufferAttribute,
  InstancedBufferGeometry,
  Matrix4,
  Mesh,
  PerspectiveCamera,
  RawShaderMaterial,
  Scene,
  Vector2,
  Vector3,
  Vector4,
} from 'three';
import { createStationRandom, metroStationState, trainDoorPositions } from './metro-station/kit.ts';

export const threeClasses = {
  PerspectiveCamera,
  BufferGeometry,
  BufferAttribute,
  Mesh,
  InstancedBufferGeometry,
  InstancedBufferAttribute,
  RawShaderMaterial,
  DoubleSide,
  Vector2,
  Vector3,
  Matrix4,
  Vector4,
  CanvasTexture,
  Scene,
};

metroStationState.stationRandom = createStationRandom();

for (let car = 0; car < 6; car++) {
  for (const doorOffset of [-7.05, -2.35, 2.35, 7.05]) {
    trainDoorPositions.push((car - 2.5) * 19.6 + doorOffset);
  }
}
