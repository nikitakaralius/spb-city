/** Снимает станции, адреса и ответы поиска старой игры: node --import ./client/scripts/wgsl-hook.ts game/tools/places-reference.ts */
import { readFileSync, writeFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import { standIn } from './lib/stand-ins.ts';

const client = new URL('../../client/', import.meta.url);
const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));
const city = decodeCity(pack, false);

const nothing = () => {};
const player = { x: 0, y: 0, yaw: 0, g: 0, eyeHeight: 1.87 };
const tileStreamingState = { city };
const tiles = { tileStreamingState, detailTiles: new Map() };
const metroModeState = { metroStations: [] as [string, number, number][] };
standIn('city/ground-height.ts', {
  '../boot/page-context.ts': { queryElement: nothing },
  '../tiles/tile-streaming.ts': tiles,
  '../player/placement.ts': { placePlayer: nothing, placementState: {}, player, setPlayerMode: nothing },
  '../ui/hud.ts': { showToast: nothing },
  '../render/street-lights.ts': { streetLightsState: {}, towerLightSpots: [] },
  '../places/river-festival.ts': { launchShip: nothing, riverFestivalState: {} },
});
standIn('player/collision.ts', {
  '../../../game.ts': { hooks: { crash: { block: nothing } } },
  '../people/tram-passengers.ts': { TRAM_DOOR_Z: [-3.3, 1.9] },
  '../tiles/tile-streaming.ts': tiles,
  '../traffic/street-traffic.ts': { streetTrafficState: { trams: [] } },
  './placement.ts': { player },
  '../water/flood.ts': { floodState: { waterLevel: -2.2 } },
  './tram-mode.ts': { boardTram: nothing, salonPosition: [0, 0] },
});
standIn('ui/place-search.ts', {
  '../tiles/tile-streaming.ts': tiles,
  '../traffic/street-traffic.ts': { startMotorcade: nothing },
  '../player/placement.ts': { goToNearestFind: nothing, goToPlace: nothing, player },
  '../player/roof-mode.ts': { climbColonnade: nothing },
  './hud.ts': { hudState: { placeScenes: { entries: [] } } },
  '../player/tram-mode.ts': { rideNearestTram: nothing },
  '../player/metro-mode.ts': { enterMetro: nothing, metroModeState },
  '../places/river-festival.ts': { startScarletSails: nothing, toggleFireworks: nothing },
});
const { tilesAlongRoad } = await import('../../client/src/engine/page/boot/startup/road-tiles.ts');
const ground = await import('../../client/src/engine/page/city/ground-height.ts');
const { listMetroStations } = await import('../../client/src/engine/page/traffic/metro-data.ts');
const { projectLonLat } = await import('../../client/src/engine/shared/city/grid.ts');
const { getAddressLocator, searchPlaces } = await import('../../client/src/engine/page/ui/place-search.ts');

for (const road of city.roads) {
  for (const tile of tilesAlongRoad(road.points)) {
    for (const [index, isHere] of [[ground.roadsByTile, true], [ground.elevatedRoadsByTile, road.isBridge || road.z]] as const) {
      if (!isHere) continue;
      if (!index.has(tile)) index.set(tile, []);
      index.get(tile)!.push(road);
    }
  }
}

metroModeState.metroStations = listMetroStations(city) as [string, number, number][];
for (const [name, longitude, latitude] of [['Фрунзенская', 30.31748, 59.90628], ['Парк Победы', 30.32182, 59.86633]] as const) {
  if (!metroModeState.metroStations.some((station) => station[0] === name)) {
    metroModeState.metroStations.push([name, ...(projectLonLat(longitude, latitude) as [number, number])]);
  }
}

const queries = [
  '', 'н', 'не', 'нев', 'невский', 'невский 28', 'невский проспект 28', 'Невский пр., 100', 'улица Рубинштейна 23', 'рубинштейна', 'садовая 2',
  'типанова 22', 'блюхера 57 корпус 3', 'блюхера 57к3', 'маршала блюхера, 57, к.3', '5 линия 10', '5-я линия', '7 советская 20', 'красноармейская',
  'метро', 'м', 'метро невский', 'м авт', 'метр', 'петроградская', 'чёрная речка', 'черная', 'салют', 'фейерверк', 'парус', 'алые', 'трамвай', 'прокат',
  'колоннада', 'исаакий', 'исаакиевский собор', 'финэк', 'финэка', 'спбгуэф', 'кортеж', 'полиция', 'эрмитаж', 'лахта', 'газпром', 'арена', 'московский 7',
  'московский проспект 212', 'ленина 1', 'большой проспект 50', 'наб фонтанки 30', 'набережная реки фонтанки', 'дворцовая', 'дворцовая площадь 2',
  'литейный 999', 'невский 9999', 'ленинский проспект 120', 'театр', 'вокзал', 'школа', 'абракадабра', '57', 'гороховая 2/6', 'думская 4', 'марата 86',
  'комендантский проспект 9', 'энгельса 154', 'большая морская 24', 'малая конюшенная', 'площадь восстания', 'восстания 1', 'улица восстания 1',
  'каменноостровский 1', 'лиговский 30', 'лиговский 30 лит а', 'Просвещения 19', 'дыбенко', 'славы 40',
];
const searches = queries.map((query) => [query, searchPlaces(query).map(({ title, b, station, viewpoint }) => [title, b ?? station?.[0] ?? viewpoint?.[0] ?? ''])]);

const { isInsideBuilding } = await import('../../client/src/engine/page/player/collision.ts');
const { vectorLength } = await import('../../client/src/engine/shared/math/vector-length.ts');
const { clamp } = await import('../../client/src/engine/shared/math/scalar.ts');
/** Модуль перемещений тянет за собой всю игру, поэтому из него берётся одна эта функция. */
const placement = readFileSync(new URL('src/engine/page/player/placement.ts', client), 'utf8');
const body = placement.slice(placement.indexOf('export function goToBuilding')).replace('export ', '');
const parts = {
  race: {}, placementState: {}, updateHud: nothing, tileStreamingState, getAddressLocator, isInsideBuilding, vectorLength, clamp,
  roadsNear: ground.roadsNear, groundHeightAt: ground.groundHeightAt, player,
  jumpWhenReady: (x: number, y: number, done: () => void) => done(),
  placePlayer: (x: number, y: number, heading: number) => Object.assign(player, { x, y, yaw: (heading * Math.PI) / 180 }),
};
const goToBuilding = new Function(...Object.keys(parts), `${stripTypeScriptTypes(body)}; return goToBuilding;`)(...Object.values(parts));
const standAt = (building: number) => {
  goToBuilding(building);
  return [player.x, player.y, player.yaw, (player as { pitch?: number }).pitch];
};

const locator = getAddressLocator();
const numbered = [...Array(city.buildings.count).keys()].filter((building) => city.buildings.houseNumberIndex[building] >= 0);
const spots = [];
for (let at = 0; at < numbered.length; at += 211) {
  const spot = locator.spot(numbered[at]);
  spots.push([numbered[at], spot && [spot.x, spot.y, spot.facadeX, spot.facadeY, spot.distance], standAt(numbered[at])]);
}
const target = new URL('../crates/app/tests/places.json', import.meta.url);
const rows = (list: unknown[]) => `[\n${list.map((row) => JSON.stringify(row)).join(',\n')}\n]`;
writeFileSync(target, `{"stations": ${rows(metroModeState.metroStations)},\n"searches": ${rows(searches)},\n"spots": ${rows(spots)}}\n`);
console.log(`станций ${metroModeState.metroStations.length}, запросов ${searches.length}, домов ${spots.length}`);
