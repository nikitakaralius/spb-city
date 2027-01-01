import { Color, WebGLRenderTarget } from 'three';
import type { Camera, Object3D } from 'three';
import type { Engine } from './engine.ts';

/** Что холсту нужно от рисования игры. */
interface Host {
  sortObjects: boolean;
  isBusy(): boolean;
  clear(): void;
  render(scene: Object3D, camera: Camera): void;
  setRenderTarget(target: WebGLRenderTarget | null, layer?: number): void;
  getRenderTarget(): WebGLRenderTarget | null;
  setClearColor(color: Color | number, alpha?: number): void;
  getClearColor(to: Color): Color;
  getClearAlpha(): number;
}

interface Parts {
  engine: Engine;
  renderer: Host;
  canvas: HTMLCanvasElement;
  present(target: WebGLRenderTarget, screen: number): void;
}

export type Overlay = ReturnType<typeof createOverlay>;

/** Прозрачный сглаженный холст поверх игры. Рисует в том порядке, в каком сетки лежат в сцене. */
export const createOverlay = ({ engine, renderer, canvas, present }: Parts) => {
  const screen = engine.overlay(canvas);
  const target = new WebGLRenderTarget(canvas.width, canvas.height, { samples: 4 });
  const trial = new WebGLRenderTarget(2, 2, { samples: 4 });
  const wasColor = new Color();

  const draw = (to: WebGLRenderTarget, scene: Object3D, camera: Camera) => {
    const { sortObjects } = renderer;
    const wasTarget = renderer.getRenderTarget();
    const wasAlpha = renderer.getClearAlpha();
    renderer.getClearColor(wasColor);
    renderer.sortObjects = false;
    renderer.setRenderTarget(to);
    renderer.setClearColor(0, 0);
    renderer.clear();
    renderer.render(scene, camera);
    renderer.setRenderTarget(wasTarget);
    renderer.setClearColor(wasColor, wasAlpha);
    renderer.sortObjects = sortObjects;
  };

  return {
    setSize: (width: number, height: number) => {
      if (canvas.width === width && canvas.height === height) return;
      Object.assign(canvas, { width, height });
      engine.resize(screen, width, height);
      target.setSize(width, height);
    },
    render: (scene: Object3D, camera: Camera) => {
      draw(target, scene, camera);
      present(target, screen);
    },
    /** Собирает шейдеры сцены, ничего не показывая. true: всё готово. */
    prepare: (scene: Object3D, camera: Camera) => {
      draw(trial, scene, camera);
      return !renderer.isBusy();
    },
  };
};
