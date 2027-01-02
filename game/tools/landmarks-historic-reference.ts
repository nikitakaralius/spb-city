/** Снимает отпечатки храмов, дворцов, вокзалов и дальних памятников. Кладёт в crates/city/tests/landmarks_historic.json. */
import { writeFileSync } from 'node:fs';
import { MeshBuilder } from '../../client/src/engine/shared/geometry/mesh-builder.ts';
import { addBankBridge } from '../../client/src/engine/worker/landmarks/economics-university/add-bank-bridge.ts';
import { addEconomicsUniversity } from '../../client/src/engine/worker/landmarks/economics-university/add-economics-university.ts';
import { createSignWriter } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/sign-text.ts';
import * as famous from '../../client/src/engine/worker/landmarks/famous-buildings.ts';
import { buildAmusementPark } from '../../client/src/engine/worker/landmarks/famous-buildings/build-amusement-park.ts';
import { buildAnichkovPalace } from '../../client/src/engine/worker/landmarks/famous-buildings/build-anichkov-palace.ts';
import { buildBolshoyDom } from '../../client/src/engine/worker/landmarks/famous-buildings/build-bolshoy-dom.ts';
import { buildGostinyDvor } from '../../client/src/engine/worker/landmarks/famous-buildings/build-gostiny-dvor.ts';
import { buildHeroCityObelisk } from '../../client/src/engine/worker/landmarks/famous-buildings/build-hero-city-obelisk.ts';
import { buildMariinskyTheatre } from '../../client/src/engine/worker/landmarks/famous-buildings/build-mariinsky-theatre.ts';
import { buildMikhailovskyCastle } from '../../client/src/engine/worker/landmarks/famous-buildings/build-mikhailovsky-castle.ts';
import { buildMoscowStation } from '../../client/src/engine/worker/landmarks/famous-buildings/build-moscow-station.ts';
import { buildVitebskyStation } from '../../client/src/engine/worker/landmarks/famous-buildings/build-vitebsky-station.ts';
import { addBuddhistDatsan } from '../../client/src/engine/worker/landmarks/historic-buildings/add-buddhist-datsan.ts';
import { addChesmeChurch } from '../../client/src/engine/worker/landmarks/historic-buildings/add-chesme-church.ts';
import { addDumaTower } from '../../client/src/engine/worker/landmarks/historic-buildings/add-duma-tower.ts';
import { addMosqueMinarets } from '../../client/src/engine/worker/landmarks/historic-buildings/add-mosque-minarets.ts';
import { addNewHollandArch } from '../../client/src/engine/worker/landmarks/historic-buildings/add-new-holland-arch.ts';
import { addRedCathedral } from '../../client/src/engine/worker/landmarks/historic-buildings/add-red-cathedral.ts';
import { addTolstoySquareHouse } from '../../client/src/engine/worker/landmarks/historic-buildings/add-tolstoy-square-house.ts';
import * as atlantes from '../../client/src/engine/worker/landmarks/historic-buildings/build-historic-landmarks/atlantes.ts';
import { addChoralSynagogue } from '../../client/src/engine/worker/landmarks/historic-buildings/build-historic-landmarks/choral-synagogue.ts';
import { addFinlandStation } from '../../client/src/engine/worker/landmarks/historic-buildings/build-historic-landmarks/finland-station.ts';
import { addMosquePortal } from '../../client/src/engine/worker/landmarks/historic-buildings/build-historic-landmarks/mosque-portal.ts';
import * as nevsky from '../../client/src/engine/worker/landmarks/historic-buildings/build-historic-landmarks/nevsky-churches.ts';
import { addOrthodoxChurches } from '../../client/src/engine/worker/landmarks/historic-buildings/build-historic-landmarks/orthodox-churches.ts';
import * as palaces from '../../client/src/engine/worker/landmarks/historic-buildings/build-historic-landmarks/palaces.ts';
import { addPrinceVladimirCathedral } from '../../client/src/engine/worker/landmarks/historic-buildings/build-historic-landmarks/prince-vladimir-cathedral.ts';
import { addSteepleChurches } from '../../client/src/engine/worker/landmarks/historic-buildings/build-historic-landmarks/steeple-churches.ts';
import { addSummerPalace } from '../../client/src/engine/worker/landmarks/historic-buildings/build-historic-landmarks/summer-palace.ts';
import { addIoannovskyConvent } from '../../client/src/engine/worker/landmarks/ioannovsky-convent.ts';
import { addNakhimovSchool } from '../../client/src/engine/worker/landmarks/nakhimov-school.ts';
import { addLadozhskyStation } from '../../client/src/engine/worker/landmarks/outer-landmarks/add-ladozhsky-station.ts';
import { addNationalLibrary } from '../../client/src/engine/worker/landmarks/outer-landmarks/add-national-library.ts';
import { addSeaTerminal } from '../../client/src/engine/worker/landmarks/outer-landmarks/add-sea-terminal.ts';
import { addSevkabelPort } from '../../client/src/engine/worker/landmarks/outer-landmarks/add-sevkabel-port.ts';
import { printLandmark } from './lib/landmark-prints.ts';
import type { Mesh } from './lib/landmark-prints.ts';

type Draw = (mesh: Mesh) => unknown;

/** кусок памятника рядом с игроком: остальное в сетку не попадает */
const NEAR_RADIUS = 25;

const withLettering = (build: (mesh: Mesh, addLettering: ReturnType<typeof createSignWriter>) => unknown) => (mesh: Mesh) => build(mesh, createSignWriter(mesh));

const landmarks: Record<string, Draw> = {
  addOrthodoxChurches,
  addSteepleChurches,
  ...nevsky,
  addChoralSynagogue,
  addDumaTower,
  addRedCathedral,
  addTolstoySquareHouse,
  addSummerPalace,
  addMosquePortal,
  addBuddhistDatsan,
  addChesmeChurch,
  addMosqueMinarets,
  addNewHollandArch,
  ...atlantes,
  addPrinceVladimirCathedral,
  addNakhimovSchool,
  addIoannovskyConvent,
  ...palaces,
  addFinlandStation,
  buildHotelMoskva: withLettering(famous.buildHotelMoskva),
  buildPribaltiyskayaHotel: withLettering(famous.buildPribaltiyskayaHotel),
  buildLighthouseColumn: famous.buildLighthouseColumn,
  buildAmusementPark,
  buildAnichkovPalace,
  buildBolshoyDom,
  buildGostinyDvor,
  buildHeroCityObelisk,
  buildMariinskyTheatre,
  buildMikhailovskyCastle,
  buildMoscowStation: withLettering(buildMoscowStation),
  buildVitebskyStation,
  addBankBridge,
  addEconomicsUniversity,
  addLadozhskyStation,
  addNationalLibrary,
  addSeaTerminal,
  addSevkabelPort: (mesh) => addSevkabelPort(mesh, new MeshBuilder()),
  addSevkabelYard: (mesh) => addSevkabelPort(new MeshBuilder(), mesh),
};

/** первая точка карты, куда памятник переносит построитель */
const findPlace = (draw: Draw) => {
  const mesh = new MeshBuilder();
  const at = mesh.at;
  let place: number[] | undefined;
  mesh.at = (x, y, degrees) => {
    if (!place && (x || y)) place = [x, y];
    return at.call(mesh, x, y, degrees);
  };
  draw(mesh);
  return place!;
};

const prints = Object.entries(landmarks).map(([name, draw]) => {
  const [x, y] = findPlace(draw);
  const near = [x, y, NEAR_RADIUS];
  return { name: name.replace(/^(add|build)/, ''), near, print: printLandmark(draw, near) };
});
writeFileSync(new URL('../crates/city/tests/landmarks_historic.json', import.meta.url), `${JSON.stringify(prints, null, 2)}\n`);
console.log(`памятников ${prints.length}`);
