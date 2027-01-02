/** Места уличных сценок: где плитка не ставит деревьев и откуда на сценку смотрят. Кладёт в crates/world/src/town/places.json. */
import { writeFileSync } from 'node:fs';
import { allPlaces } from '../../client/src/engine/page/places/registry.ts';

const viewSpotOf = (place: any) => {
  const yaw = ((place.yaw || 0) * Math.PI) / 180;
  const distance = place.dist || 9;
  return place.from?.slice(0, 2) ?? [place.x + Math.sin(yaw) * distance, place.y + Math.cos(yaw) * distance];
};

const onGround = allPlaces.filter((place: any) => !place.z);
const clearings = onGround.filter((place: any) => place.clear).map((place: any) => [place.x, place.y, place.clear]);
const corridors = onGround.filter((place: any) => !place.roof).map((place: any) => [place.x, place.y, ...viewSpotOf(place)]);
const rows = (list: number[][]) => list.map((row) => '    ' + JSON.stringify(row)).join(',\n');
writeFileSync(
  new URL('../crates/world/src/town/places.json', import.meta.url),
  `[\n  [\n${rows(clearings)}\n  ],\n  [\n${rows(corridors)}\n  ]\n]\n`,
);
