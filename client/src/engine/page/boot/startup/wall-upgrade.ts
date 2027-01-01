import { placementState, player } from '../../player/placement.ts';
import { LITE_DEFINE, WET_GROUND_DEFINE, swapShaderDefines } from '../../render/materials.ts';
import { requestShader, shaderQueueState } from '../../render/shader-queue.ts';
import { isMobile } from '../../render/renderer.ts';
import genericFragment from '../../shaders/surface/generic.frag.wgsl';
import genericVertex from '../../shaders/surface/generic.vert.wgsl';
import wallFragment from '../../shaders/wall.frag.wgsl';
import wallVertex from '../../shaders/wall.vert.wgsl';
import { isWallShaderFull, tileAssemblyState, upgradeWalls, wallDefines, wallDefinesForQuality } from '../../tiles/tile-assembly.ts';
import { carFragment } from '../../traffic/car-rendering.ts';
import carVertex from '../../traffic/shaders/car.vert.wgsl';
import { joystick } from '../../ui/controls.ts';
import { coverBriefly, isVeilUp } from '../enter-city.ts';
import { qualityLevel } from '../quality-level.ts';

/** переход на полный шейдер стен ждёт остановки игрока, но не дольше трёх попыток */
function upgradeWallsWhenStill(requestedDefines: string, attempt = 0, previousYaw = player.yaw) {
  if (requestedDefines != wallDefinesForQuality() || (isWallShaderFull && wallDefines == requestedDefines)) {
    return;
  }
  const isMoving =
    joystick.pulledSince || Object.values(placementState.pressedKeys).some(Boolean) || Math.abs(previousYaw - player.yaw) > 0.003;
  if (isMoving && attempt < 3) {
    setTimeout(() => upgradeWallsWhenStill(requestedDefines, attempt + 1, player.yaw), 300);
    return;
  }
  if (!isMoving && !isVeilUp && !placementState.pendingJump) {
    coverBriefly();
  }
  upgradeWalls();
}

function requestWallUpgrade() {
  const wallDefines = wallDefinesForQuality();
  const ticket = requestShader(wallVertex, wallFragment, wallDefines);
  ticket.hintPriority = 1.5;
  if (ticket.r) {
    upgradeWallsWhenStill(wallDefines);
  } else {
    ticket.onReady = () => upgradeWallsWhenStill(wallDefines);
  }
}

/** разрешает переход от лёгких шейдеров стен, земли и машин к полным */
export function allowWallUpgrades() {
  tileAssemblyState.onWallUpgradeDrawn = requestWallUpgrade;
  tileAssemblyState.pendingWallUpgrade = () => {
    tileAssemblyState.pendingWallUpgrade = null;
    swapShaderDefines(genericVertex, genericFragment, WET_GROUND_DEFINE, '#define WETR\n', 0.9);
    swapShaderDefines(carVertex, carFragment, LITE_DEFINE, '', 0.8);
    tileAssemblyState.onWallUpgradeDrawn!();
  };
  shaderQueueState.isBootCompile = false;
  if (qualityLevel || !isMobile) {
    tileAssemblyState.pendingWallUpgrade!();
  }
}
