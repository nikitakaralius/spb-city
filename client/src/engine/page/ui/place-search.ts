import { vectorLength } from '../../shared/math/vector-length.ts';
import { createAddressLocator } from '../city/addresses.ts';
import { VIEWPOINTS } from '../city/viewpoints.ts';
import { tileStreamingState } from '../tiles/tile-streaming.ts';
import { startMotorcade } from '../traffic/street-traffic.ts';
import { goToNearestFind, goToPlace, player } from '../player/placement.ts';
import { isInsideBuilding, isInsideLandmark } from '../player/collision.ts';
import { groundHeightAt, isWaterAt, roadsNear } from '../city/ground-height.ts';
import { climbColonnade } from '../player/roof-mode.ts';
import { hudState } from './hud.ts';
import { rideNearestTram } from '../player/tram-mode.ts';
import { enterMetro, metroModeState } from '../player/metro-mode.ts';
import { startScarletSails, toggleFireworks } from '../places/river-festival.ts';
import type { MetroStation } from '../player/metro-mode.ts';
import type { Viewpoint } from '../city/viewpoints.ts';

const normalizeAddress = (address: string) =>
  address
    .toLowerCase()
    .replace(/ё/g, 'е')
    .replace(/[.,]/g, ' ')
    .replace(/(^|\s)(улица|ул|проспект|просп|пр-т|пр|набережная|наб|переулок|пер|площадь|пл|линия|дом|д|шоссе|ш|бульвар|бул)(?=\s|$)/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();

/** строка подсказки: у неё есть одно из `run`, `station`, `viewpoint` или номер дома `b` */
export interface SearchOption {
  title: string;
  run?: () => unknown;
  station?: MetroStation;
  viewpoint?: Viewpoint;
  b?: number;
}

let buildingsByStreet: Map<number, number[]> | undefined;

let addressLocator: ReturnType<typeof createAddressLocator> | undefined;

export const getAddressLocator = () =>
  (addressLocator ||= createAddressLocator({
    city: tileStreamingState.city,
    roadsNear,
    isInBuilding: isInsideBuilding,
    inSol: isInsideLandmark,
    ground: groundHeightAt,
    water: isWaterAt,
  }));

/** подбирает улицы, дома, станции, места и действия по запросу */
export function searchPlaces(queryText: string) {
  const query = normalizeAddress(
    queryText
      .replace(/(\d)\s*,?\s*(?:корпус|корп|к)\.?\s*(\d+)\s*$/i, '$1 к$2')
      .replace(/(\d+)(?:-?[яй])?\s+(?=лини|советск|красноарм)/gi, '$1-я '),
  );
  if (!buildingsByStreet) {
    buildingsByStreet = new Map();
    const buildings = tileStreamingState.city.buildings;
    for (let buildingIndex = 0; buildingIndex < buildings.count; buildingIndex++) {
      if (buildings.houseNumberIndex[buildingIndex] >= 0) {
        let streetBuildings = buildingsByStreet.get(buildings.street[buildingIndex]);
        if (!streetBuildings) {
          buildingsByStreet.set(buildings.street[buildingIndex], (streetBuildings = []));
        }
        streetBuildings.push(buildingIndex);
      }
    }
  }
  let closestHouses: SearchOption[] = [];
  let insertAt = 0;
  const results: SearchOption[] = [];
  const sailsOption = {
    title: 'Алые паруса',
    run: startScarletSails,
  };
  const tramOption = {
    title: 'Прокатиться на трамвае',
    run: rideNearestTram,
  };
  if ('прокатиться на трамвае'.startsWith(query) || /^трамва/.test(query)) {
    results.push(tramOption);
  }
  const colonnadeOption = {
    title: 'Подняться на колоннаду Исаакия',
    run: () => climbColonnade(),
  };
  if (/^(колонна|исаак|подня|смотров)/.test(query)) {
    results.push(colonnadeOption);
  }
  const motorcadeOption = {
    title: 'Кортеж',
    run: startMotorcade,
  };
  if (/^(корт|сирен|мигал|полиц|депут)/.test(query)) {
    results.push(motorcadeOption);
  }
  const metroOption = {
    title: 'Спуститься в метро',
    run: () =>
      enterMetro(
        metroModeState.metroStations
          .slice()
          .sort(
            (stationA, stationB) =>
              vectorLength(stationA[1] - player.x, stationA[2] - player.y) - vectorLength(stationB[1] - player.x, stationB[2] - player.y),
          )[0][0],
      ),
  };
  if (/^(метро?$|спуст|эскал)/.test(query)) {
    results.push(metroOption);
  }
  for (const scene of hudState.placeScenes.entries) {
    if (
      !scene.description.hidden &&
      query.length > 1 &&
      [scene.description.title]
        .concat(scene.description.words || [])
        .some(
          (sceneWord) =>
            (' ' + normalizeAddress(sceneWord!)).includes(' ' + query) ||
            (query.length > 6 && !/\d/.test(query) && (' ' + normalizeAddress(sceneWord!)).includes(' ' + query.slice(0, -2))),
        ) &&
      results.length < 6
    ) {
      results.push({
        title: scene.description.title!,
        run: () => goToPlace(scene.description),
      });
    }
  }
  const fireworksOption = {
    title: 'Салют',
    run: toggleFireworks,
  };
  if (/^(салют|фейерв|новый год|праздн)/.test(query)) {
    results.push(fireworksOption);
  }
  const nearestFindOption = {
    title: 'Находка рядом',
    run: goToNearestFind,
  };
  if (/^наход/.test(query)) {
    results.push(nearestFindOption);
  }
  if (query.length < 2) {
    return [
      nearestFindOption,
      sailsOption,
      fireworksOption,
      tramOption,
      motorcadeOption,
      colonnadeOption,
      metroOption,
      ...VIEWPOINTS.map((viewpoint, unusedIndex) => ({
        title: viewpoint[0],
        viewpoint,
      })),
    ];
  }
  if ('алые паруса'.startsWith(query) || /^парус|^бриг/.test(query)) {
    results.push(sailsOption);
  }
  const matchesQuery = (title: string) => (' ' + normalizeAddress(title).replace(/[«»"-]/g, ' ')).includes(' ' + query);
  for (const viewpoint of VIEWPOINTS) {
    if (matchesQuery(viewpoint[0]) || (viewpoint[5] && matchesQuery(viewpoint[5]))) {
      if (normalizeAddress(viewpoint[0]).startsWith(query)) {
        results.splice(insertAt++, 0, {
          title: viewpoint[0],
          viewpoint,
        });
      } else {
        results.push({
          title: viewpoint[0],
          viewpoint,
        });
      }
    }
  }
  if (/^метро$|^м$/.test(query)) {
    return [
      metroOption,
      ...metroModeState.metroStations.map((station) => ({
        title: 'Метро «' + station[0] + '»',
        station,
      })),
    ];
  }
  {
    const stationQuery = query.replace(/^метро |^м /, '');
    for (const station of metroModeState.metroStations) {
      if (normalizeAddress(station[0]).startsWith(stationQuery) && results.length < 4) {
        results.push({
          title: 'Метро «' + station[0] + '»',
          station,
        });
      }
    }
  }
  const numberMatch = query.match(/^(.*?)\s*((?!\d+-[яй])\d+[^\s]*(?:\s*(?:к|корп|лит|с)?\s*[\dа-я]*)?)$/);
  const streetQuery = numberMatch && numberMatch[1] ? numberMatch[1] : query;
  const houseQuery = numberMatch && numberMatch[1] ? numberMatch[2].replace(/\s+/g, '') : '';
  const streetMatches: [order: number, nameIndex: number, streetBuildings: number[]][] = [];
  const streetKind = queryText.toLowerCase().match(/улица|проспект|набережная|переулок|площадь|шоссе|бульвар/);
  for (const [nameIndex, streetBuildings] of buildingsByStreet) {
    const normalizedName = normalizeAddress(tileStreamingState.city.names[nameIndex - 1]);
    const matchPosition = normalizedName.indexOf(streetQuery);
    if (matchPosition >= 0) {
      const firstPoint = tileStreamingState.city.buildings.ring[tileStreamingState.city.buildings.firstRing[streetBuildings[0]]];
      streetMatches.push([
        (normalizedName == streetQuery ? -9 : matchPosition + normalizedName.length * 0.01) -
          Math.min(5, streetBuildings.length / 60) +
          (normalizedName == streetQuery
            ? vectorLength(tileStreamingState.city.buildings.pointX[firstPoint], tileStreamingState.city.buildings.pointY[firstPoint]) /
              4000
            : 0) -
          (streetKind && tileStreamingState.city.names[nameIndex - 1].toLowerCase().includes(streetKind[0]) ? 4 : 0),
        nameIndex,
        streetBuildings,
      ]);
    }
  }
  streetMatches.sort((matchA, matchB) => matchA[0] - matchB[0]);
  for (const [, nameIndex, streetBuildings] of streetMatches.slice(0, houseQuery ? 4 : 7)) {
    if (houseQuery) {
      const matchingHouses = streetBuildings
        .map((buildingIndex: number): [number, string] => [
          buildingIndex,
          tileStreamingState.city.nums[tileStreamingState.city.buildings.houseNumberIndex[buildingIndex]],
        ])
        .map(([buildingIndex, houseNumber]): [number, string, string] => [buildingIndex, houseNumber, houseNumber.toLowerCase().replace(/[\s,]/g, '')])
        .filter((house) => house[2].startsWith(houseQuery));
      for (const { b: buildingIndex, houseNumber } of getAddressLocator().pick(matchingHouses, houseQuery)) {
        results.splice(insertAt++, 0, {
          title: tileStreamingState.city.names[nameIndex - 1] + ', ' + houseNumber,
          b: buildingIndex,
        });
      }
      if (!matchingHouses.length && !results.length) {
        const wantedNumber = parseInt(houseQuery);
        closestHouses = closestHouses.concat(
          streetBuildings
            .map((buildingIndex: number): [string, number] => [
              tileStreamingState.city.nums[tileStreamingState.city.buildings.houseNumberIndex[buildingIndex]],
              buildingIndex,
            ])
            .sort((houseA, houseB) => Math.abs(parseInt(houseA[0]) - wantedNumber) - Math.abs(parseInt(houseB[0]) - wantedNumber))
            .slice(0, 3)
            .map(([houseNumber, buildingIndex]) => ({
              title: tileStreamingState.city.names[nameIndex - 1] + ', ' + houseNumber + ' (рядом)',
              b: buildingIndex,
            })),
        );
      }
    } else {
      results.push({
        title: tileStreamingState.city.names[nameIndex - 1],
        b: streetBuildings[streetBuildings.length >> 1],
      });
    }
  }
  if (results.length < 4) {
    for (const [buildingIndex, nameIndex] of tileStreamingState.city.buildings.name!) {
      const buildingName = tileStreamingState.city.names[nameIndex - 1];
      if (
        normalizeAddress(buildingName).includes(query) &&
        (results.push({
          title: buildingName,
          b: buildingIndex,
        }),
        results.length > 7)
      ) {
        break;
      }
    }
  }
  return (results.length ? results : closestHouses).slice(0, 9);
}
