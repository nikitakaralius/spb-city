import { layoutByStation, metroLines } from '../metro-data.ts';
import { buildMetroStation, stationLiftByLayout } from '../metro-station/build-metro-station.ts';
import { transfersFrom } from './route.ts';
import type { Player } from '../../player/placement.ts';
import type { MetroContext, MetroPlace } from '../metro-ride.ts';
import type { MetroMaterials } from './materials.ts';
import type { MetroSigns } from './signs.ts';
import type { MetroStage } from './stage.ts';

export const layoutOf = (stationName: string, lineIndex: number) => layoutByStation[stationName] || layoutByStation[stationName + '@' + lineIndex];

interface StationSwitchParts {
  metro: MetroPlace;
  stage: MetroStage;
  materials: MetroMaterials;
  applyStationStyle: (stationName: string, layout: string) => void;
  signs: MetroSigns;
  player: Player;
  findEntrance: MetroContext['findEntrance'];
}

export type SetStation = (lineIndex: number, stationIndex: number) => void;

/** смена станции: зал, облик, вывески, пересадки и место игрока в городе */
export const createStationSwitch = ({ metro, stage, materials, applyStationStyle, signs, player, findEntrance }: StationSwitchParts) => {
  const { stationMeshes, uniforms } = stage;

  const ensureStationMesh = (layout: string) => {
    if (stationMeshes[layout]) {
      return;
    }
    const stationModel = buildMetroStation(layout);
    stationMeshes[layout] = materials.addMesh(stationModel, stage.placementUniforms(1));
    stationMeshes[layout].ppl = stationModel.people || [];
  };

  const showHall = (layout: string) => {
    metro.layout = layout;
    ensureStationMesh(layout);
    for (const layoutKey in stationMeshes) {
      stationMeshes[layoutKey].visible = layoutKey == layout;
    }
    metro.trackShift = stationLiftByLayout[layout] || 0;
    uniforms.uSh.value = metro.trackShift;
    uniforms.uOne.value = layout == 'one' ? 1 : 0;
    uniforms.uOut.value = layout == 'gnd' ? 1 : 0;
    metro.out = layout == 'gnd' ? 1 : 0;
  };

  return function setStation(lineIndex: number, stationIndex: number) {
    metro.lineIndex = lineIndex;
    metro.stationIndex = stationIndex;
    metro.name = metroLines[lineIndex][stationIndex];
    const layout = layoutOf(metro.name, lineIndex) || 'col';
    showHall(layout);
    applyStationStyle(metro.name, layout);
    signs.show(metro);
    metro.transfers = transfersFrom(metro.name, lineIndex);
    const surfaceEntrance = findEntrance(metro.name);
    if (surfaceEntrance) {
      player.x = surfaceEntrance[1];
      player.y = surfaceEntrance[2];
    }
  };
};
