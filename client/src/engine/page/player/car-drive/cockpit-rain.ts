import { buildWindshieldGlassGeometry } from '../car-cockpit.ts';
import { WINDSHIELD_TILT, WIPER_PIVOTS } from '../car-interior.ts';
import windshieldFragment from '../shaders/windshield.frag.wgsl';
import windshieldVertex from '../shaders/windshield.vert.wgsl';
import type { Matrix4 } from 'three';
import type { CarGame } from '../car-drive.ts';
import type { Cockpit } from './cockpit-build.ts';

/** дворники и капли на лобовом стекле; после дождя стекло сохнет 25 секунд */
export function createCockpitRain({ game, cockpit, setPartMatrix }: {
  game: CarGame;
  cockpit: Cockpit;
  setPartMatrix: (target: Matrix4, pivotX: number, pivotY: number, pivotZ: number, tiltAngle: number, spinAngle: number) => Matrix4;
}) {
  const { THREE, sharedUniforms: uniforms } = game;
  const { inputs } = cockpit;
  let rainAmount = 0;
  let wiperPeriod = 0;
  let wiperTime = 0;
  let dryingTimer = 0;
  const moveWipers = (dt: number) => {
    const pouring = uniforms.uPour.value;
    rainAmount = Math.max(pouring, uniforms.uSnow.value * 0.6);
    const isRaining = rainAmount > 0.02;
    wiperPeriod = rainAmount > 0.6 ? 1.05 : 1.6;
    if (isRaining || wiperTime > 0) {
      wiperTime += dt;
      if (wiperTime >= wiperPeriod) {
        wiperTime = isRaining ? wiperTime % wiperPeriod : 0;
      }
      if (!isRaining && wiperTime < dt * 1.5) {
        wiperTime = 0;
      }
    }
    const wiperPhase = (wiperTime / wiperPeriod) * 2;
    const pingPong = wiperPhase < 1 ? wiperPhase : 2 - wiperPhase;
    const wiperAngle = pingPong * pingPong * (3 - 2 * pingPong) * 1.95;
    for (let wiperIndex = 0; wiperIndex < 2; wiperIndex++) {
      setPartMatrix(
        inputs.parts.value[5 + wiperIndex],
        WIPER_PIVOTS[wiperIndex][0],
        WIPER_PIVOTS[wiperIndex][1],
        WIPER_PIVOTS[wiperIndex][2],
        WINDSHIELD_TILT,
        0.02 + wiperAngle,
      );
    }
  };
  const addRainGlass = () => {
    const rainMaterial = game.createMaterial(
      windshieldVertex,
      windshieldFragment,
      {
        uK0: {
          value: inputs.parts.value[0],
        },
        uVR: inputs.viewProjection,
        uW: inputs.wiper,
        uWp: {
          value: WIPER_PIVOTS.map((wiperPivot) => new THREE.Vector2(wiperPivot[0], 0)),
        },
        uRt: inputs.time,
        uRs: inputs.speed,
      },
      {
        transparent: true,
        depthWrite: false,
      },
    );
    cockpit.rainGlassMesh = new THREE.Mesh(buildWindshieldGlassGeometry(THREE), rainMaterial);
    cockpit.rainGlassMesh.frustumCulled = false;
    cockpit.rainGlassMesh.renderOrder = 40;
    game.scene.add(cockpit.rainGlassMesh);
  };
  const showRainOnGlass = (dt: number) => {
    if (rainAmount > 0.03 || dryingTimer > 0) {
      if (!cockpit.rainGlassMesh) {
        addRainGlass();
      }
      dryingTimer = rainAmount > 0.03 ? 25 : dryingTimer - dt;
      cockpit.rainGlassMesh!.visible = true;
      inputs.wiper.value.set(
        wiperTime > 0 ? wiperTime : -1,
        wiperPeriod,
        rainAmount > 0.03 ? 0.35 + 0.65 * rainAmount : (0.35 * dryingTimer) / 25,
        0,
      );
    } else if (cockpit.rainGlassMesh) {
      cockpit.rainGlassMesh.visible = false;
    }
  };
  return { moveWipers, showRainOnGlass };
}
