import type { MetroContext, MetroPlace } from '../metro-ride.ts';
import type { MetroStage } from './stage.ts';

/** подготовка шейдеров метро до спуска */
export type ShaderWarmup = ReturnType<typeof createShaderWarmup>;

interface WarmupParts extends Pick<MetroContext, 'renderer'> {
  metro: MetroPlace;
  stage: MetroStage;
  build: () => void;
  addShaderSample: () => void;
}

/** готовит шейдеры всей сцены разом, пока игрок ещё на улице */
export const createShaderWarmup = ({ metro, stage, renderer, build, addShaderSample }: WarmupParts) => {
  let preparing: Promise<void> | null = null;
  const prepare = () => {
    build();
    addShaderSample();
    return Promise.race([renderer.compileAsync(stage.scene), new Promise((resolve) => setTimeout(resolve, 25000))])
      .catch(() => {})
      .then(() => {
        metro.ready = true;
      });
  };
  return { prep: () => (preparing ||= prepare()) };
};
