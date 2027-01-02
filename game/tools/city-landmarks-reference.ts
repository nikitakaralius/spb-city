/** Снимает отпечатки памятников города, каждый отдельно. Кладёт в crates/city/tests/city_landmarks.json. */
import { readFileSync, writeFileSync } from 'node:fs';
import { packedMetroData } from '../../client/src/engine/page/traffic/metro.ts';
import { projectLonLat } from '../../client/src/engine/shared/city/grid.ts';
import { MeshBuilder } from '../../client/src/engine/shared/geometry/mesh-builder.ts';
import { makeHeightProfile } from '../../client/src/engine/worker/geometry/mesh-processing.ts';
import { isAtNewStationSite } from '../../client/src/engine/worker/landmarks/city-landmarks.ts';
import { addAcademyOfArts } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/academy-of-arts.ts';
import { addAdmiralty } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/admiralty.ts';
import { addAlexandrinskyFacade } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/alexandrinsky-facade.ts';
import { addAnichkovHorseTamers } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/anichkov-horse-tamers.ts';
import { addAuroraCruiser } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/aurora-cruiser.ts';
import { addBaltiyskyStation } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/baltiysky-station.ts';
import { addBolsheokhtinskyBridge } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/bolsheokhtinsky-bridge.ts';
import { addCableStayedBridges } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/cable-stayed-bridges.ts';
import { addCathedralMosque } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/cathedral-mosque.ts';
import { createChariotBuilder } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/chariot.ts';
import { addChizhikPyzhik } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/chizhik-pyzhik.ts';
import { monumentBronze } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/colors.ts';
import * as equestrian from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/equestrian-monuments.ts';
import { addFinlyandskyStationSign } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/finlyandsky-station-sign.ts';
import { addGeneralStaff } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/general-staff.ts';
import { addAtriumRoofs, addSkylights } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/glass-roofs.ts';
import { addGorodGeroySign } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/gorod-geroy-sign.ts';
import { addKrestovskyStadium } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/krestovsky-stadium.ts';
import { addLakhtaTower } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/lakhta-tower.ts';
import { addOktyabrskyConcertHall } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/oktyabrsky-concert-hall.ts';
import { addPalmHouse } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/palm-house.ts';
import { addParkedRailCars } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/parked-rail-cars.ts';
import { addPetrovskyStadium } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/petrovsky-stadium.ts';
import { addPreobrazhenskyCathedral } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/preobrazhensky-cathedral.ts';
import { addPulkovoAirport } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/pulkovo-airport.ts';
import { addPushkinskayaStation } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/pushkinskaya-station.ts';
import { addSaintIsaacsCathedral } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/saint-isaacs-cathedral.ts';
import { createSignWriter } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/sign-text.ts';
import { addSingerDome } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/singer-dome.ts';
import { addSingerHouse } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/singer-house.ts';
import { addSkaArena } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/ska-arena.ts';
import { addLeninMonument, addPushkinMonument } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/standing-monuments.ts';
import { addSummerGardenFence } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/summer-garden-fence.ts';
import { addTelevisionTower } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/television-tower.ts';
import { addUniversitetskayaSphinxes } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/universitetskaya-sphinxes.ts';
import { addVictorySquare } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/victory-square.ts';
import { addCityLandmarks } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks.ts';
import type { CityLandmarkOptions } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks.ts';
import { addNewMetroSites } from '../../client/src/engine/worker/landmarks/city-landmarks/add-new-metro-sites.ts';
import { addVosstaniyaStation } from '../../client/src/engine/worker/landmarks/city-landmarks/add-vosstaniya-station.ts';
import { buildOutskirtsSites } from '../../client/src/engine/worker/landmarks/city-landmarks/build-outskirts-sites.ts';
import { buildPalaceBridge } from '../../client/src/engine/worker/landmarks/city-landmarks/build-palace-bridge.ts';
import { buildScarletSailsShip } from '../../client/src/engine/worker/landmarks/city-landmarks/build-scarlet-sails-ship.ts';
import { addStrokeText } from '../../client/src/engine/worker/landmarks/city-landmarks/kit.ts';
import { addElaginPalace } from '../../client/src/engine/worker/landmarks/elagin-palace.ts';
import { addKonstantinovskyPalace } from '../../client/src/engine/worker/landmarks/konstantinovsky-palace.ts';
import { addLakhtaPodiums } from '../../client/src/engine/worker/landmarks/lakhta-center.ts';
import { addPetrogradMonument } from '../../client/src/engine/worker/landmarks/petrograd-monument.ts';
import { addIslandLandmarks } from '../../client/src/engine/worker/landmarks/petrogradsky-islands.ts';
import { addTallMasts } from '../../client/src/engine/worker/landmarks/tall-masts.ts';
import { decodeDistrictSync } from '../../client/src/engine/worker/tiles/district-helpers.ts';
import { createDice, createDigest } from './lib/digest.ts';

type Digest = ReturnType<typeof createDigest>;
type Mesh = InstanceType<typeof MeshBuilder>;

/** отпечатки при трёх настройках: без дальней сетки, с ней, с грубой и только рядом с точкой near */
const references: Record<string, { near: number[]; prints: string[] }> = {};
const prints: Record<string, string> = {};

const digestMesh = (digest: Digest, mesh: Mesh) => {
  const { positions, normals, colors, uvs, indices } = mesh.packGeometry('subarray');
  for (const numbers of [positions, normals, colors, uvs, indices]) digest.numbers(numbers);
  const far = mesh.indices.farIndices;
  if (far) digest.numbers(far.a.subarray(0, far.length));
  for (const solid of mesh.solids) digest.numbers(solid);
};

const withSettings = <Result>(near: number[] | null, far: false | number, run: () => Result) => {
  MeshBuilder.near = near;
  MeshBuilder.farDetailFactor = far;
  try {
    return run();
  } finally {
    MeshBuilder.near = null;
    MeshBuilder.farDetailFactor = false;
  }
};

const recordBuilt = (name: string, build: () => Mesh) => {
  const plain = build();
  const near = [Math.round(plain.originX), Math.round(plain.originY), 120];
  const meshes = [plain, withSettings(null, 1, build), withSettings(near, 3, build)];
  references[name] = {
    near,
    prints: meshes.map((mesh) => {
      const digest = createDigest();
      digestMesh(digest, mesh);
      return digest.hex;
    }),
  };
  console.log(name, 'вершин:', meshes.map((mesh) => mesh.vertexCount).join(' '));
};

const record = (name: string, draw: (mesh: Mesh) => unknown) =>
  recordBuilt(name, () => {
    const mesh = new MeshBuilder();
    draw(mesh);
    return mesh;
  });

record('academy_of_arts', addAcademyOfArts);
record('admiralty', addAdmiralty);
record('alexandrinsky_facade', (mesh) => addAlexandrinskyFacade(createChariotBuilder(mesh), mesh));
record('anichkov_horse_tamers', addAnichkovHorseTamers);
record('aurora_cruiser', addAuroraCruiser);
record('baltiysky_station', addBaltiyskyStation);
record('bolsheokhtinsky_bridge', addBolsheokhtinskyBridge);
record('cable_stayed_bridges', addCableStayedBridges);
record('cathedral_mosque', addCathedralMosque);
record('chariots', (mesh) => {
  const addChariot = createChariotBuilder(mesh);
  addChariot(100, 50, 30, 2, 20, 6, 1.4, { isFanned: 1, bronzeColor: [90, 120, 80] });
  addChariot(140, 50, -70, 1, 3, 3, 0.8, {});
});
record('chizhik_pyzhik', addChizhikPyzhik);
record('peter_monument', (mesh) => equestrian.addPeterMonument(mesh, monumentBronze));
record('alexander_third_monument', (mesh) => equestrian.addAlexanderThirdMonument(mesh, monumentBronze));
record('alexander_nevsky_monument', (mesh) => equestrian.addAlexanderNevskyMonument(mesh, monumentBronze));
record('finlyandsky_station_sign', (mesh) => addFinlyandskyStationSign(mesh, createSignWriter(mesh)));
record('general_staff', addGeneralStaff);
record('atrium_roofs', addAtriumRoofs);
record('skylights', addSkylights);
record('gorod_geroy_sign', (mesh) => addGorodGeroySign(mesh, createSignWriter(mesh)));
record('krestovsky_stadium', addKrestovskyStadium);
record('lakhta_tower', addLakhtaTower);
record('oktyabrsky_concert_hall', addOktyabrskyConcertHall);
record('palm_house', addPalmHouse);
record('parked_rail_cars', addParkedRailCars);
record('petrovsky_stadium', addPetrovskyStadium);
record('preobrazhensky_cathedral', addPreobrazhenskyCathedral);
record('pulkovo_airport', addPulkovoAirport);
record('pushkinskaya_station', addPushkinskayaStation);
record('saint_isaacs_cathedral', addSaintIsaacsCathedral);
record('singer_dome', (mesh) => addSingerDome({} as CityLandmarkOptions, mesh));
record('singer_house', (mesh) => addSingerHouse(mesh, createSignWriter(mesh)));
record('ska_arena', addSkaArena);
record('pushkin_monument', (mesh) => addPushkinMonument(mesh, monumentBronze));
record('lenin_monument', addLeninMonument);
record('summer_garden_fence', addSummerGardenFence);
record('television_tower', addTelevisionTower);
record('universitetskaya_sphinxes', addUniversitetskayaSphinxes);
record('victory_square', addVictorySquare);
record('new_metro_sites', addNewMetroSites);
record('vosstaniya_station', addVosstaniyaStation);
record('elagin_palace', addElaginPalace);
record('konstantinovsky_palace', addKonstantinovskyPalace);
record('lakhta_podiums', addLakhtaPodiums);
record('petrograd_monument', addPetrogradMonument);
record('island_landmarks', addIslandLandmarks);
record('tall_masts', addTallMasts);

const LETTERS = 'АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ- 1a';
record('texts', (mesh) => {
  mesh.at(300, -200, 25);
  addStrokeText(mesh, LETTERS, 1, 2, 3, 1.5, 1.2, 0.1, 19, [200, 100, 50]);
  addStrokeText(mesh, LETTERS, 1, 5, 3, 1.5, 1.2, 0.1, 19, [200, 100, 50], -1);
  createSignWriter(mesh)(LETTERS, 8, 1, 2, 1.7, 0.2, 17, [10, 20, 30]);
});
recordBuilt('scarlet_sails_ship', buildScarletSailsShip);
recordBuilt('outskirts_sites', () => buildOutskirtsSites(decodeDistrictSync(packedMetroData)));

const { bridgeProfile, win: winter } = JSON.parse(readFileSync(new URL('../../client/tests/engine/requests/landmarks.json', import.meta.url), 'utf8'));
recordBuilt('city_landmarks', () => addCityLandmarks({ projectLonLat, winter }));
for (const [name, profile] of [
  ['palace_bridge_with_profile', bridgeProfile],
  ['palace_bridge_without_profile', []],
] as const) {
  const digest = createDigest();
  const bridge = buildPalaceBridge(makeHeightProfile(profile)) as Exclude<ReturnType<typeof buildPalaceBridge>, { half: number }>;
  for (const mesh of [bridge.fixedSpan, bridge.startLeaf, bridge.endLeaf]) digestMesh(digest, mesh);
  for (const numbers of [bridge.startHinge, bridge.endHinge, bridge.axis, bridge.startBank, bridge.endBank]) digest.numbers(numbers);
  digest.numbers([bridge.bridgeLength, bridge.leafStart, bridge.leafEnd]);
  prints[name] = digest.hex;
}

{
  const digest = createDigest();
  const dice = createDice(40);
  for (const [x, y] of [[-3066, -751], [-4748, -8915], [2512, -834], [0, 0]]) {
    for (let i = 0; i < 50; i++) digest.number(isAtNewStationSite(x + dice.between(-9, 9), y + dice.between(-9, 9)) ? 1 : 0);
  }
  prints.new_station_site = digest.hex;
}

const target = new URL('../crates/city/tests/city_landmarks.json', import.meta.url);
writeFileSync(target, `${JSON.stringify({ meshes: references, prints }, null, 1)}\n`);
