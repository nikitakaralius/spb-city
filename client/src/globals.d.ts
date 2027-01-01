/** модели машин и оружия, которые подставляет сборщик, см. scripts/bundle.ts */
declare const __SPB_MODELS__: Record<string, { count: number; buffer: string }>;

/** игра на странице, её ставит startup.ts */
declare var __spb: ReturnType<typeof import('./engine/page/boot/startup/game-object.ts').createGameObject> | undefined;

/** части игры, видны только на своём компьютере, см. src/game.ts */
declare var __parts: import('./game.ts').GameParts | undefined;

/** отладка: оставить дома и дороги такими, как в данных */
declare var NOCLEAR: boolean | undefined;

/** обрезка и сдвиг многоугольников, у пакета нет своих типов */
declare module 'clipper-lib' {
  export interface IntPoint {
    X: number;
    Y: number;
  }
  export type Path = IntPoint[];
  export interface ExPolygon {
    outer: Path;
    holes: Path[];
  }
  interface PolyTree {
    Clear(): void;
  }
  const ClipperLib: {
    Clipper: {
      new (): {
        AddPaths(paths: Path[], polyType: number, isClosed: boolean): boolean;
        Execute(operation: number, solution: Path[] | PolyTree, subjectFill: number, clipFill: number): boolean;
      };
      Area(path: Path): number;
    };
    ClipperOffset: new (miterLimit: number, arcTolerance: number) => {
      AddPaths(paths: Path[], joinType: number, endType: number): void;
      Execute(solution: Path[], delta: number): void;
    };
    Paths: new () => Path[];
    PolyTree: new () => PolyTree;
    JS: { PolyTreeToExPolygons(tree: PolyTree): ExPolygon[] };
  };
  export default ClipperLib;
}

/** шейдер: текст файла вместе с подключёнными кусками, см. scripts/wgsl.ts */
declare module '*.wgsl' {
  const source: string;
  export default source;
}

/** ядро гонок, в воркере сайта это уже собранный модуль */
declare module '*.wasm' {
  const compiled: WebAssembly.Module;
  export default compiled;
}

declare module 'gun-models' {
  const models: Record<string, unknown>;
  export default models;
}
