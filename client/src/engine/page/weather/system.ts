import type { WebGL3DRenderTarget } from 'three';
import { cityGraphics } from '../driving/graphics.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { cloudParamsByTimeOfDay } from './sky.ts';
import { createCloudState } from './system/cloud-state.ts';
import { createWeatherMaterials } from './system/weather-materials.ts';
import { createLiteClouds } from './system/lite-clouds.ts';
import { createVolumeClouds } from './system/volume-clouds.ts';
import { createCloudShadow } from './system/cloud-shadow.ts';
import { createCloudNoise } from './system/cloud-noise.ts';
import { skyUnderWeather } from './system/weather-sky.ts';
import { createPrecipitationMeshes, showPrecipitation } from './system/precipitation-meshes.ts';
import { createPrecipitation } from './system/precipitation.ts';
import { createLightning, lightByFlash } from './system/lightning.ts';
import { createLensDrops } from './system/lens-drops.ts';
import { createAerialClouds } from './system/aerial-clouds.ts';
import type { CitySound } from '../audio/city-sound.ts';
import type { CreateMaterial, EngineMaterial, MaterialOptions } from '../render/materials.ts';
import type { Flag } from '../../shared/math/scalar.ts';
import type { GraphicsSettings } from '../ui/graphics-settings.ts';
import type { Player } from '../player/placement.ts';
import type { PrecipitationMeshes } from './system/precipitation-meshes.ts';
import type { Scene, Vector3, WebGLRenderTarget } from 'three';
import type { SharedUniforms } from '../render/shared-uniforms.ts';
import type { Sky } from '../render/time-of-day.ts';
import type { ThreeLibrary } from '../player/car-cockpit/cockpit-mesh.ts';
import type { WeatherKind } from './sky.ts';
import type { WeatherMaterials } from './system/weather-materials.ts';
import type { CloudUniforms } from './system/cloud-state.ts';
import type { Renderer } from '../gpu/renderer.ts';

/** погода: облака, дождь, снег, гроза, капли, обновление света */
export interface WeatherOptions {
  /** эти шейдеры собрать раньше прочих */
  first?: (materials: EngineMaterial[]) => void;
  three: ThreeLibrary;
  createMaterial: CreateMaterial;
  sharedUniforms: SharedUniforms;
  renderer: Renderer;
  /** нарисовать весь экран материалом; без материала залить чёрным */
  pass: (material: EngineMaterial | null, target: WebGLRenderTarget | WebGL3DRenderTarget, layer?: number) => void;
  fullscreenVertex: string;
  graphicsSettings: GraphicsSettings;
  qualityLevel: () => number;
  citySound: CitySound;
  scene: Scene;
  waterLevel: () => number;
  player: Player;
  say?: unknown;
  lite?: () => boolean;
  getBakesLeft?: () => number;
}

export type WeatherStep = (dt: number, eye: Vector3) => void;

/** облако шейдера на прошлом и новом небе */
export type DomeCapture = CloudState['domeCaptures']['older'];

type CloudState = ReturnType<typeof createCloudState>;

export interface Weather {
  car: boolean;
  now: WeatherKind;
  cloudHeight: number;
  /** яркость вспышки молнии, 0..1 */
  flash: number;
  bow: number;
  aurora: number;
  pour: number;
  snow: number;
  /** сколько секунд ещё сохнет после дождя */
  dry: number;
  /** сколько секунд ещё видна радуга */
  bowT?: number;
  timeOfDay?: string;
  nextBoltDelay?: number;
  flashAge?: number;
  isFlashing?: Flag;
  /** не ждать плавных переходов */
  fast?: Flag;
  isFrozen?: Flag;
  /** держать вспышку на этой яркости */
  hold?: number;
  cloudProximity?: number;
  lastStepTime?: number;
  cloudParams: number[];
  day?: (cloudUniforms: CloudUniforms) => void;
  redo?: () => void;
  lite: WeatherStep;
  init(): void;
  hot(frames?: number): void;
  goal(preset: Sky): Sky;
  set(kind: WeatherKind): void;
  bolt(azimuthDegrees?: number, distance?: number, strikeX?: number, strikeZ?: number): void;
  step: WeatherStep;
  lit?: () => void;
  show?: (isShown: boolean) => void;
}

/** чем пользуются части погоды */
export interface WeatherParts extends CloudState {
  three: ThreeLibrary;
  makeMaterial: CreateMaterial;
  compileFirst: WeatherOptions['first'];
  uniforms: SharedUniforms;
  pass: WeatherOptions['pass'];
  fullscreenVertex: string;
  noDepth: MaterialOptions;
  settings: GraphicsSettings;
  qualityLevel: () => number;
  skyVariant: () => number;
  scene: Scene;
  waterLevel: () => number;
  player: Player;
  weather: Weather;
  materials: WeatherMaterials;
  meshes: PrecipitationMeshes;
}

export function createWeather({
  first: compileFirst,
  three,
  createMaterial: makeMaterial,
  sharedUniforms: uniforms,
  renderer,
  pass,
  fullscreenVertex,
  graphicsSettings: settings,
  qualityLevel,
  citySound: sounds,
  scene,
  waterLevel,
  player,
  say,
  lite: isLite = () => false,
  getBakesLeft: skyVariant = () => 0,
}: WeatherOptions): Weather {
  const noDepth = {
    depthTest: false,
    depthWrite: false,
  };
  const state = createCloudState({ three, uniforms });
  const { cloudParams, clouds } = state;
  const weather: Weather = {
    car: false,
    now: 'clear',
    cloudHeight: 1670,
    flash: 0,
    bow: 0,
    aurora: 0,
    pour: 0,
    snow: 0,
    dry: 0,
    cloudParams,
    lite(dt: number, eye: Vector3) {
      stepLiteClouds(dt, eye);
    },
    init() {
      buildMaterials();
      if (!meshes.rain) {
        buildPrecipitation();
      }
    },
    hot(frames = 2) {
      clouds.urgentFrames = Math.max(clouds.urgentFrames, frames);
    },
    goal(preset: Sky) {
      if (preset.win) {
        weather.dry = weather.bowT = 0;
      }
      if (preset.title != weather.timeOfDay) {
        weather.timeOfDay = preset.title;
        clouds.offset = cloudParamsByTimeOfDay[preset.title]?.[1] || [0, 0];
        clouds.urgentFrames = Math.max(clouds.urgentFrames, 4);
        outdateCloudShadow();
      }
      return skyUnderWeather(preset, weather.now, weather.dry > 0);
    },
    set(kind: WeatherKind) {
      if (kind == weather.now) {
        return;
      }
      const previous = weather.now;
      const wasRainy = previous == 'rain' || previous == 'storm';
      weather.now = kind;
      clouds.urgentFrames = 4;
      weather.nextBoltDelay = 2.5;
      weather.dry = wasRainy && (kind == 'clear' || kind == 'cloud') ? 75 : 0;
      weather.bowT = weather.dry && kind == 'clear' ? 70 : 0;
    },
    bolt(azimuthDegrees?: number, distance = 2600, strikeX?: number, strikeZ?: number) {
      const azimuth =
        (azimuthDegrees ?? (Math.random() < 0.7 ? player.yaw * 57.3 + (Math.random() - 0.5) * 70 : Math.random() * 360)) / 57.3;
      if (strikeX === undefined) {
        strikeX = player.x + Math.sin(azimuth) * distance;
        strikeZ = -player.y - Math.cos(azimuth) * distance;
      }
      strikeLightning(strikeX, strikeZ!);
      weather.flashAge = 0;
      weather.isFlashing = 1;
      uniforms.uBolt.value.x = (strikeX - player.x) / vectorLength(strikeX - player.x, strikeZ! + player.y);
      uniforms.uBolt.value.z = (strikeZ! + player.y) / vectorLength(strikeX - player.x, strikeZ! + player.y);
      if (sounds.thunder) {
        sounds.thunder(vectorLength(strikeX - player.x, strikeZ! + player.y));
      }
    },
    step(dt: number, eye: Vector3) {
      // No cloud or rain resources on a clear launch. Once weather is selected
      // let the normal system finish transitions and dry the roads.
      if (cityGraphics && !settings.clouds && weather.now === 'clear' && !materials.noise && !meshes.rain) return;
      if (isLite() && weather.now != 'aurora') {
        return weather.lite(dt, eye);
      }
      if (!materials.noise) {
        weather.init();
      }
      stepPrecipitation(dt, eye);
      if (!materials.noise!.userData.ok.isReady || !materials.dome!.userData.ok.isReady) {
        return;
      }
      stepVolumeClouds(dt, eye);
    },
  };
  const { materials, buildMaterials } = createWeatherMaterials({
    three,
    makeMaterial,
    compileFirst,
    uniforms,
    cloudUniforms: state.cloudUniforms,
    fullscreenVertex,
    noDepth,
  });
  const { meshes, precipitationNearUniform, buildPrecipitation } = createPrecipitationMeshes({ three, makeMaterial, scene });
  const shared = {
    ...state,
    three,
    makeMaterial,
    compileFirst,
    uniforms,
    pass,
    fullscreenVertex,
    noDepth,
    settings,
    qualityLevel,
    skyVariant,
    scene,
    waterLevel,
    player,
    weather,
    materials,
    meshes,
  };
  const { updateCloudShadow, outdateCloudShadow } = createCloudShadow(shared);
  const strikeLightning = createLightning(shared);
  const updateLensDrops = createLensDrops(shared);
  const updateAerialClouds = createAerialClouds(shared);
  const stepPrecipitation = createPrecipitation({ ...shared, precipitationNearUniform, updateLensDrops, updateAerialClouds });
  const stepLiteClouds = createLiteClouds({ ...shared, buildPrecipitation, stepPrecipitation });
  const stepVolumeClouds = createVolumeClouds({ ...shared, isBakingNoise: createCloudNoise(shared), updateCloudShadow });
  weather.lit = () => lightByFlash(uniforms, weather.flash);
  weather.show = (isShown: boolean) => showPrecipitation(meshes, isShown);
  return weather;
}
