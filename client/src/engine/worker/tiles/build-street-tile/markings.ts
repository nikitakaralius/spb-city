import { POSITION_SCALE } from '../tile-geometry.ts';
import { TILE_SIZE, tileIndexAt } from '../../../shared/city/grid.ts';
import { isNearPath, liftLinesOntoBridges, cityBridgeCeiling } from '../../geometry/roads.ts';
import { isOnBridgeApproach } from '../../landmarks/nevsky-bridge.ts';
import { buildingHits } from '../ground-mask.ts';
import { YARD_CLEARINGS } from '../exclusions.ts';
import { workerCityState } from '../worker-city.ts';
import { roadArt, postPlan, roadCtl } from '../street.ts';
import type { StreetTileParts } from '../build-street-tile.ts';
import type { PostGroup, PostSite } from '../../../shared/driving/road-posts.ts';
import type { Road } from '../../../shared/city/decode/roads-and-water.ts';
import type { Vec2 } from '../../../shared/math/vec3.ts';

export function addMarkings({tile, roads, tramLines, ground, decals, originX, originY, isInTile, addInstance, instances}: Pick<StreetTileParts, 'tile' | 'roads' | 'tramLines' | 'ground' | 'decals' | 'originX' | 'originY' | 'isInTile' | 'addInstance' | 'instances'>) {
  const ceiling = cityBridgeCeiling();
  const crossings = roadCtl.gaps(roads);
  const index = workerCityState.paintTracks;
  const tracks = !index!.has(tile) ? [] : tramLines?.length === index!.get(tile)!.length
    ? tramLines : liftLinesOntoBridges(tile, roads, index);
  const poles: PostGroup[] = [];
  const onSidewalk=postPlan.sidewalk(ground.positions,ground.indices.a.subarray(0,ground.indices.count),POSITION_SCALE);
  const layer={
    roads, junction:workerCityState.isInTunnel, crossings, tracks,
    // Generate the same site in every overlapping tile. No tile-local
    // obstacles or ordering decisions until after world-space arbitration.
    blocked:(east: number,north: number,height: number) => {
      const owner=tileIndexAt(east,north);
      return owner<0 || height>.3 || roadCtl.onRoad(workerCityState.roadsByTileWorkerCity.get(owner),east,north,height);
    },
    emit(key: string,x: number,y: number,height: number,yaw: number,phase: number,options: PostSite[]) {
      const site={key,x,y,height,yaw,phase};
      if (!options.length) poles.push({...site,options});
      options.push(site);
      return false;
    },
    curb(x: number,y: number,h: number,dx: number,dy: number,pad: number,half: number) {
      if (h>.1 || !isInTile(x,y)) return [-half,half];
      return onSidewalk.span(x-originX,y-originY,dx,dy,pad,half,TILE_SIZE);
    },
    paint(points: number[][], road: Road, divider: boolean | string=false,across?: number[],yellow?: number,anchor?: number[] | string) {
      if (across) {
        if (!isInTile(...(anchor as Vec2))) return;
      } else if (!isInTile(points[0][0],points[0][1])) return;
      const solid = divider === 'solid';
      const indices = points.map(([east,north,h],j) => {
        const height = road.z && road.isBridge && !(road.peakHeight!>2.7) && ceiling ? ceiling(east,north,h) : h;
        if (across) return decals.addVertex(east-originX,height+(road.z ? .15 : .1),originY-north,61,0,1,0,255,255,255,yellow!,across[j]);
        // One extra step of the 5 cm vertex grid above the road decal.
        // Arrows and dashes still use the white band of material 6.
        return decals.addVertex(east-originX, height+(road.z ? .1 : .05)+(solid ? .05 : 0), originY-north, solid ? 60 : 6, 0,1,0, 255,255,255, divider ? 1 : 0,.5);
      });
      for (let j=2; j<indices.length; j++) decals.indices.pushTriangle(indices[0],indices[j-1],indices[j]);
    },
  };
  // Keep the traffic controller's stop position, approach direction and
  // phase. Fit the pole to the verge and reject duplicate signal heads.
  for (const [a,b,h,dx,dy,offset,phase] of workerCityState.stairsByTile.get(tile)||[]) {
    const options: PostSite[]=[];
    for (const extra of [.2,.7,1.2]) {
      const east=a+dy*(offset+extra),north=b-dx*(offset+extra);
      if (layer.blocked(east,north,h)) continue;
      layer.emit('trafficLight',east,north,h,Math.atan2(-dx,dy),phase,options);
    }
  }
  roadCtl.draw(layer);
  roadArt.tile(layer);
  postPlan.select(poles,isInTile,({key,x,y,yaw})=>
    onSidewalk(x-originX,y-originY) &&
    ((key!=='road_noEntry' && key!=='road_oneWay') ||
      onSidewalk(x-originX+.8*Math.cos(yaw),y-originY+.8*Math.sin(yaw))) &&
    !isOnBridgeApproach(x,y,.5) && !isNearPath(tile,x,y,1.75) && !buildingHits.hitsSquare(tile,x,y,.45) &&
    (key!=='trafficLight' || !YARD_CLEARINGS.some((p)=>Math.hypot(x-p[0],y-p[1])<p[2])),
    ({key,x,y,yaw,phase})=>{
      instances[key] ??= [];
      addInstance(key,x,y,.15,yaw,1,1,1,phase);
    });
}
