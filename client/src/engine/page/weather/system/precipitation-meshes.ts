import lightningFragment from '../../shaders/precipitation/lightning.frag.wgsl';
import lightningVertex from '../../shaders/precipitation/lightning.vert.wgsl';
import rainFragment from '../../shaders/precipitation/rain.frag.wgsl';
import rainSplashFragment from '../../shaders/precipitation/rain-splash.frag.wgsl';
import rainSplashVertex from '../../shaders/precipitation/rain-splash.vert.wgsl';
import rainVertex from '../../shaders/precipitation/rain.vert.wgsl';
import snowFragment from '../../shaders/precipitation/snow.frag.wgsl';
import snowVertex from '../../shaders/precipitation/snow.vert.wgsl';
import type { BufferAttribute, BufferGeometry, Mesh, Points } from 'three';
import type { EngineMaterial } from '../../render/materials.ts';
import type { WeatherParts } from '../system.ts';
import type { Flag } from '../../../shared/math/scalar.ts';

/** меши дождя, брызг, снега и молнии: создаются один раз скрытыми */
/** осадки: движок сам решает, показывать ли их (`on`), и плавно вводит дальние облака (`a`) */
export type PrecipitationMesh = (Mesh<BufferGeometry, EngineMaterial> | Points<BufferGeometry, EngineMaterial>) & {
  on?: Flag;
  a?: number;
};

export type PrecipitationMeshes = ReturnType<typeof createPrecipitationMeshes>['meshes'];

export function createPrecipitationMeshes({ three, makeMaterial, scene }: Pick<WeatherParts, 'three' | 'makeMaterial' | 'scene'>) {
  const meshes = {
    rain: undefined as PrecipitationMesh | undefined,
    splash: undefined as PrecipitationMesh | undefined,
    snow: undefined as PrecipitationMesh | undefined,
    aerial: undefined as PrecipitationMesh | undefined,
    lightning: undefined as PrecipitationMesh | undefined,
    boltPositions: undefined as BufferAttribute | undefined,
    boltEnds: undefined as BufferAttribute | undefined,
  };
  const precipitationNearUniform = {
    value: 0,
  };
  const makeQuadGeometry = (vertexCount: number, fill: (vertices: Float32Array) => void) => {
    const vertices = new Float32Array(vertexCount * 4);
    fill(vertices);
    return new three.BufferGeometry().setAttribute('position', new three.BufferAttribute(vertices, 4));
  };
  function buildPrecipitation() {
    const blending = {
      transparent: true,
      depthWrite: false,
      blending: three.CustomBlending,
      blendSrc: three.SrcAlphaFactor,
      blendDst: three.OneMinusSrcAlphaFactor,
      blendSrcAlpha: three.OneFactor,
      blendDstAlpha: three.OneFactor,
    };
    const addHidden = (mesh: PrecipitationMesh, order: number) => {
      mesh.frustumCulled = false;
      mesh.renderOrder = order;
      mesh.visible = false;
      scene.add(mesh);
      return mesh;
    };
    const random = Math.random;
    {
      const geometry = makeQuadGeometry(20800, (vertices: Float32Array) => {
        for (let i = 0; i < 5200; i++) {
          const x = random();
          const y = random();
          const z = random();
          for (let corner = 0; corner < 4; corner++) {
            vertices.set([x, y, z, corner], (i * 4 + corner) * 4);
          }
        }
      });
      const indices = new Uint16Array(5200 * 6);
      for (let i = 0; i < 5200; i++) {
        indices.set(
          [0, 1, 2, 2, 1, 3].map((index) => index + i * 4),
          i * 6,
        );
      }
      geometry.setIndex(new three.BufferAttribute(indices, 1));
      meshes.rain = addHidden(
        new three.Mesh(
          geometry,
          makeMaterial(
            rainVertex,
            rainFragment,
            {
              uNr: precipitationNearUniform,
            },
            blending,
          ),
        ),
        6,
      );
    }
    {
      const geometry = makeQuadGeometry(2800, (vertices: Float32Array) => {
        for (let i = 0; i < 700; i++) {
          for (let corner = 0; corner < 4; corner++) {
            vertices.set([(corner % 2) * 2 - 1, (corner >> 1) * 2 - 1, 0, i + 0.5], (i * 4 + corner) * 4);
          }
        }
      });
      const indices = new Uint16Array(700 * 6);
      for (let i = 0; i < 700; i++) {
        indices.set(
          [0, 1, 2, 2, 1, 3].map((index) => index + i * 4),
          i * 6,
        );
      }
      geometry.setIndex(new three.BufferAttribute(indices, 1));
      meshes.splash = addHidden(new three.Mesh(geometry, makeMaterial(rainSplashVertex, rainSplashFragment, {}, blending)), 6);
    }
    {
      const positions = new Float32Array(90000).map(random);
      meshes.snow = addHidden(
        new three.Points(
          new three.BufferGeometry().setAttribute('position', new three.BufferAttribute(positions, 3)),
          makeMaterial(
            snowVertex,
            snowFragment,
            {
              uNr: precipitationNearUniform,
            },
            blending,
          ),
        ),
        5,
      );
    }
    {
      const geometry = new three.BufferGeometry();
      meshes.boltPositions = new three.BufferAttribute(new Float32Array(420 * 16), 4);
      meshes.boltEnds = new three.BufferAttribute(new Float32Array(420 * 16), 4);
      for (const attribute of [meshes.boltPositions, meshes.boltEnds]) {
        attribute.setUsage(three.DynamicDrawUsage);
      }
      const indices = new Uint16Array(420 * 6);
      for (let i = 0; i < 420; i++) {
        indices.set(
          [0, 1, 2, 2, 1, 3].map((index) => index + i * 4),
          i * 6,
        );
      }
      geometry.setAttribute('position', meshes.boltPositions);
      geometry.setAttribute('aB', meshes.boltEnds);
      geometry.setIndex(new three.BufferAttribute(indices, 1));
      meshes.lightning = addHidden(
        new three.Mesh(
          geometry,
          makeMaterial(
            lightningVertex,
            lightningFragment,
            {},
            {
              ...blending,
              blending: three.AdditiveBlending,
            },
          ),
        ),
        4,
      );
    }
  }
  return { meshes, precipitationNearUniform, buildPrecipitation };
}

/** включает осадки, молнию и облака под игроком для прохода рисования */
export const showPrecipitation = (meshes: PrecipitationMeshes, isShown: boolean) => {
  if (meshes.rain) {
    meshes.rain.visible = isShown && !!meshes.rain.on;
    meshes.splash!.visible = isShown && !!meshes.splash!.on;
    meshes.snow!.visible = isShown && !!meshes.snow!.on;
    meshes.lightning!.visible = !!meshes.lightning!.on;
  }
  if (meshes.aerial) {
    meshes.aerial.visible = isShown && !!meshes.aerial.on;
  }
};
