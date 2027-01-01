import { installRoadSigns, roadArrow } from '../../shared/driving/road-render-signs.ts';
import { TILE_SIZE } from '../../shared/city/grid.ts';
import { buildParapetPost, buildParapetPostFar } from './parapet-posts.ts';
import { playgroundBuilders } from './structures.ts';
import { facadeTrimBuilders } from '../../shared/geometry/facade-trim.ts';
import { createGreenery } from './greenery.ts';
import { sharedUniforms } from '../render/shared-uniforms.ts';
import { isMobile, renderer } from '../render/webgl-renderer.ts';
import { createMaterial } from '../render/materials.ts';
import { qualityLevel } from '../boot/quality-level.ts';
import { addMesh, withBoundingSphere } from '../render/mesh-registry.ts';
import { detailTiles, tileStreamingState, tiles } from '../tiles/tile-streaming.ts';
import { instancedGeometry } from '../tiles/visibility.ts';
import { player } from '../player/placement.ts';
import { buildPropGeometry, grassField, propGeometries } from './prop-geometries.ts';
import { postPipeline, postProcessingState } from '../render/post-processing.ts';
import {
  drawGlazedBalcony,
  drawGlazedBalconyFar,
  drawIronBalcony,
  drawIronBalconyFar,
  drawPanelBalcony,
  drawPanelBalconyFar,
} from './prop-catalog/balconies.ts';
import { drawBench, drawPorch } from './prop-catalog/courtyard-furniture.ts';
import { drawMetroDoors, drawMetroSign, drawMetroStairs } from './prop-catalog/metro-entrances.ts';
import { drawBust, drawStatue } from './prop-catalog/monuments.ts';
import { drawBusStop, drawCrossingSign, drawTrafficLight } from './prop-catalog/road-furniture.ts';
import { drawAntenna, drawChimney, drawDormer } from './prop-catalog/roof-details.ts';
import { drawModernLamp, drawNevskyLamp, drawNevskyLampFar, drawOldLamp, drawOldLampFar } from './prop-catalog/street-lamps.ts';
import { drawTourBoat } from './prop-catalog/tour-boat.ts';

/** создаёт деревья и сетки фонарей, балконов, светофоров, остановок, метро, катера */
export function buildPropCatalog() {
  for (const kind in facadeTrimBuilders) {
    propGeometries[kind] = buildPropGeometry(facadeTrimBuilders[kind]);
  }
  for (const kind in playgroundBuilders) {
    propGeometries[kind] = buildPropGeometry(playgroundBuilders[kind]);
  }
  tileStreamingState.treeField = createGreenery({
    add: addMesh,
    createMaterial,
    sphere: withBoundingSphere,
    inst: instancedGeometry,
    renderer,
    sharedUniforms,
    player,
    tiles,
    small: isMobile || (qualityLevel < 1 && innerWidth < 900),
    isMultisampled: () => postProcessingState.usesInlineGrade || (postPipeline.sceneTarget && postPipeline.sceneTarget.samples > 0),
    detailTiles,
    city: () => tileStreamingState.city,
    tileSize: TILE_SIZE,
    lawn: (x: number, y: number) => grassField.lawn(x, y),
  });
  propGeometries.post = buildPropGeometry(buildParapetPost);
  propGeometries.postLo = buildPropGeometry(buildParapetPostFar);
  propGeometries.lampNev = buildPropGeometry(drawNevskyLamp);
  propGeometries.lampNvL = buildPropGeometry(drawNevskyLampFar);
  propGeometries.lampLo = buildPropGeometry(drawOldLampFar);
  propGeometries.lampOld = buildPropGeometry(drawOldLamp);
  propGeometries.lampNew = buildPropGeometry(drawModernLamp);
  propGeometries.dorm = buildPropGeometry(drawDormer);
  propGeometries.antenna = buildPropGeometry(drawAntenna);
  propGeometries.chim = buildPropGeometry(drawChimney);
  propGeometries.ironBalconyLo = buildPropGeometry(drawIronBalconyFar);
  propGeometries.ironBalcony = buildPropGeometry(drawIronBalcony);
  propGeometries.panelBalcony = buildPropGeometry(drawPanelBalcony);
  propGeometries.glazedBalcony = buildPropGeometry(drawGlazedBalcony);
  propGeometries.panelBalconyLo = buildPropGeometry(drawPanelBalconyFar);
  propGeometries.glazedBalconyLo = buildPropGeometry(drawGlazedBalconyFar);
  installRoadSigns(propGeometries, buildPropGeometry, roadArrow);
  propGeometries.trafficLight = buildPropGeometry(drawTrafficLight);
  propGeometries.crossingSign = buildPropGeometry(drawCrossingSign);
  propGeometries.stop = buildPropGeometry(drawBusStop);
  propGeometries.mdoor = buildPropGeometry(drawMetroDoors);
  propGeometries.metroStairs = buildPropGeometry(drawMetroStairs);
  propGeometries.metro = buildPropGeometry(drawMetroSign);
  propGeometries.stat = buildPropGeometry(drawStatue);
  propGeometries.bust = buildPropGeometry(drawBust);
  propGeometries.porch = buildPropGeometry(drawPorch);
  propGeometries.bench = buildPropGeometry(drawBench);
  propGeometries.boat = buildPropGeometry(drawTourBoat);
}
