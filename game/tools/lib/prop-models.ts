/** Готовые модели предметов старой игры по именам. */
import { buildPropGeometry } from '../../../client/src/engine/page/props/build-shape.ts';
import * as balconies from '../../../client/src/engine/page/props/prop-catalog/balconies.ts';
import * as courtyard from '../../../client/src/engine/page/props/prop-catalog/courtyard-furniture.ts';
import * as metro from '../../../client/src/engine/page/props/prop-catalog/metro-entrances.ts';
import * as monuments from '../../../client/src/engine/page/props/prop-catalog/monuments.ts';
import * as road from '../../../client/src/engine/page/props/prop-catalog/road-furniture.ts';
import * as roof from '../../../client/src/engine/page/props/prop-catalog/roof-details.ts';
import * as lamps from '../../../client/src/engine/page/props/prop-catalog/street-lamps.ts';
import { drawTourBoat } from '../../../client/src/engine/page/props/prop-catalog/tour-boat.ts';
import { buildParapetPost, buildParapetPostFar } from '../../../client/src/engine/page/props/parapet-posts.ts';
import { playgroundBuilders } from '../../../client/src/engine/page/props/structures.ts';
import { installRoadSigns, roadArrow } from '../../../client/src/engine/shared/driving/road-render-signs.ts';
import { facadeTrimBuilders } from '../../../client/src/engine/shared/geometry/facade-trim.ts';

export const models: any = {
  post: buildPropGeometry(buildParapetPost),
  postLo: buildPropGeometry(buildParapetPostFar),
  lampNev: buildPropGeometry(lamps.drawNevskyLamp),
  lampNvL: buildPropGeometry(lamps.drawNevskyLampFar),
  lampLo: buildPropGeometry(lamps.drawOldLampFar),
  lampOld: buildPropGeometry(lamps.drawOldLamp),
  lampNew: buildPropGeometry(lamps.drawModernLamp),
  dorm: buildPropGeometry(roof.drawDormer),
  antenna: buildPropGeometry(roof.drawAntenna),
  chim: buildPropGeometry(roof.drawChimney),
  ironBalconyLo: buildPropGeometry(balconies.drawIronBalconyFar),
  ironBalcony: buildPropGeometry(balconies.drawIronBalcony),
  panelBalcony: buildPropGeometry(balconies.drawPanelBalcony),
  glazedBalcony: buildPropGeometry(balconies.drawGlazedBalcony),
  panelBalconyLo: buildPropGeometry(balconies.drawPanelBalconyFar),
  glazedBalconyLo: buildPropGeometry(balconies.drawGlazedBalconyFar),
  trafficLight: buildPropGeometry(road.drawTrafficLight),
  crossingSign: buildPropGeometry(road.drawCrossingSign),
  stop: buildPropGeometry(road.drawBusStop),
  mdoor: buildPropGeometry(metro.drawMetroDoors),
  metroStairs: buildPropGeometry(metro.drawMetroStairs),
  metro: buildPropGeometry(metro.drawMetroSign),
  stat: buildPropGeometry(monuments.drawStatue),
  bust: buildPropGeometry(monuments.drawBust),
  porch: buildPropGeometry(courtyard.drawPorch),
  bench: buildPropGeometry(courtyard.drawBench),
  boat: buildPropGeometry(drawTourBoat),
};
for (const builders of [facadeTrimBuilders, playgroundBuilders]) {
  for (const kind in builders) models[kind] = buildPropGeometry(builders[kind]);
}
installRoadSigns(models, buildPropGeometry, roadArrow);
