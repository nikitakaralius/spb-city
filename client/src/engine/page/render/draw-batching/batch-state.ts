import type { BufferGeometry, Vector3 } from 'three';
import type { EngineMaterial, LazyMaterial } from '../materials.ts';
import type { Uniform } from '../shared-uniforms.ts';
import type { EngineMesh } from '../draw-batching.ts';

/** Одна группа треугольников геометрии three. */
export type GeometryGroup = BufferGeometry['groups'][number];

/** состояние меша для рисования; все поля заведены сразу, чтобы у объектов была одна форма */
export class BatchState {
  /** рисовать ли сетку */
  declare on: boolean;
  /** 0: ещё не отправлена в видеокарту */
  declare up: number | undefined;
  declare mainMaterial: EngineMaterial;
  declare depthMaterial: EngineMaterial | null;
  declare liteMaterial: EngineMaterial | null;
  declare farMaterial: EngineMaterial | null | undefined;
  declare alternateMaterial: EngineMaterial | null | undefined;
  declare weakMaterial: LazyMaterial | undefined;
  /** начало координат сетки, uniform uO */
  declare uO: Vector3 | undefined;
  declare originUniform: Uniform<Vector3>;
  declare sortRank: number;
  declare refl: boolean;
  declare near: number;
  /** расстояние до игрока */
  declare z: number;
  declare lastShadowCascade: number | undefined;
  declare sky: number | undefined;
  declare isHidden: boolean | undefined;
  /** своя проверка видимости: проход, каскад тени, плоскости взгляда */
  declare cut: ((pass: string, cascadeIndex: number, planes: Float64Array) => boolean | number) | undefined;
  declare reflectionDistance: number;
  /** ящик вокруг сетки: от и до по x, по высоте, по z */
  declare bounds: number[] | undefined;
  declare drawEnd: number | undefined;
  declare midRangeStart: number;
  declare farRangeStart: number;
  declare compactRange: number[] | undefined;
  declare isMaterialSwapped: boolean | number | undefined;
  declare blockStarts: ArrayLike<number> | undefined;
  declare blockDetails: Uint8Array;
  declare center: number[];
  declare groupPool: GeometryGroup[];
  declare top: number;
  declare hasInstanceData: boolean | undefined;
  declare isInstanced: boolean | undefined;
  declare dead: number | undefined;
  declare lod: number | undefined;
  declare visibleDistance: number;
  declare snow: number | undefined;
  declare isProp: boolean | undefined;
  declare mainIndexCount: number;
  declare live: boolean | undefined;
  declare prepassMesh: EngineMesh | undefined;
  declare occlusionProbe: { begin(): void; end(): void } | undefined;
  declare isMergedBatch: boolean | number | undefined;
  declare isGround: boolean | number | undefined;
  declare skipsFarReflection: boolean | number | undefined;
  /** сколько экземпляров помещается и сколько из них видно */
  declare cap: number;
  declare visibleCount: number;
  /** 1: движется, 2: человек, 0: стоит на месте */
  declare casterKind: number | undefined;
  declare shadowJobId: number | undefined;
  declare shadowJobPart: number;

  constructor(fields: Partial<BatchState>) {
    this.on = true;
    this.up =
      this.mainMaterial =
      this.depthMaterial =
      this.liteMaterial =
      this.uO =
      this.sortRank =
      this.refl =
      this.near =
      this.z =
      this.lastShadowCascade =
      this.sky =
      this.isHidden =
      this.cut =
      this.reflectionDistance =
      this.bounds =
      this.drawEnd =
      this.isMaterialSwapped =
      this.alternateMaterial =
      this.blockStarts =
      this.center =
      this.blockDetails =
      this.groupPool =
      this.top =
      this.hasInstanceData =
      this.isInstanced =
      this.dead =
      this.lod =
      this.visibleDistance =
      this.snow =
      this.originUniform =
      this.live =
      this.prepassMesh =
      this.occlusionProbe =
      this.compactRange =
      this.isMergedBatch =
      this.farMaterial =
      this.isGround =
      this.weakMaterial =
        undefined!;
    Object.assign(this, fields);
  }
}
