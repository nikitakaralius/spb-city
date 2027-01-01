// Создано из server/src/protocol.rs командой cargo run --bin protocol, руками не править.
import { angle, bool, choice, createDecoder, createEncoder, f32, f64, list, record, text, u16, u8 } from './wire.ts';
import type { MessageOf, ValueOf } from './wire.ts';

export const VERSION = 28;

const Game = choice(['city', 'battle']);
export type Game = ValueOf<typeof Game>;
const Hello = record({ version: u16, name: text, game: Game, ticket: text });
export type Hello = ValueOf<typeof Hello>;
const Mode = choice(['walk', 'car', 'boat', 'tram', 'fly', 'sub', 'plane', 'glide', 'fall', 'jet']);
export type Mode = ValueOf<typeof Mode>;
const Stance = choice(['stand', 'crouch', 'slide', 'ride']);
export type Stance = ValueOf<typeof Stance>;
const Weapon = choice(['empty', 'rifle', 'pistol', 'shotgun', 'beretta', 'mp9', 'apc9', 'scar', 'aa12', 'mrad', 'barrett', 'ak12', 'akm', 'vityaz', 'pp2000', 'saiga', 'svch']);
export type Weapon = ValueOf<typeof Weapon>;
const Motion = record({ at: f64, mode: Mode, stance: Stance, weapon: Weapon, x: f32, y: f32, height: f32, yaw: angle, pitch: angle, vx: f32, vy: f32, spin: f32 });
export type Motion = ValueOf<typeof Motion>;
const Ping = record({ stamp: f64 });
export type Ping = ValueOf<typeof Ping>;
const Caliber = choice(['own', 'light', 'heavy', 'slug', 'auto']);
export type Caliber = ValueOf<typeof Caliber>;
const Barrel = choice(['usual', 'short', 'long']);
export type Barrel = ValueOf<typeof Barrel>;
const Ray = record({ x: f32, y: f32, height: f32, target: u16, officer: u8 });
export type Ray = ValueOf<typeof Ray>;
const Shot = record({ weapon: Weapon, caliber: Caliber, barrel: Barrel, quiet: bool, rays: list(Ray) });
export type Shot = ValueOf<typeof Shot>;
const Harm = record({ left: u8 });
export type Harm = ValueOf<typeof Harm>;
const Daytime = choice(['dawn', 'day', 'dusk', 'autumn', 'white', 'night', 'winter', 'frost']);
export type Daytime = ValueOf<typeof Daytime>;
const Weather = choice(['clear', 'cloud', 'rain', 'storm', 'snow', 'aurora']);
export type Weather = ValueOf<typeof Weather>;
const Scene = record({ daytime: Daytime, weather: Weather, flooded: bool, raised: bool });
export type Scene = ValueOf<typeof Scene>;
const Change = record({ scene: Scene, salute: bool });
export type Change = ValueOf<typeof Change>;
const Officer = record({ number: u8, health: u8, motion: Motion });
export type Officer = ValueOf<typeof Officer>;
const Force = record({ officers: list(Officer) });
export type Force = ValueOf<typeof Force>;
const Reply = record({ number: u8, ray: Ray });
export type Reply = ValueOf<typeof Reply>;
const Wanted = record({ stars: u8 });
export type Wanted = ValueOf<typeof Wanted>;
const Ram = record({ car: u8, target: u16, officer: u8, x: f32, y: f32, spin: f32 });
export type Ram = ValueOf<typeof Ram>;
const Take = record({ column: u16, row: u16 });
export type Take = ValueOf<typeof Take>;
const Ready = record({ ready: bool });
export type Ready = ValueOf<typeof Ready>;
const Board = record({ number: u8 });
export type Board = ValueOf<typeof Board>;
const Park = record({ x: f32, y: f32, height: f32, yaw: angle });
export type Park = ValueOf<typeof Park>;
const Heal = record({ amount: u8 });
export type Heal = ValueOf<typeof Heal>;
const Module = choice(['dot', 'holographic', 'magnifier', 'scope', 'suppressor', 'compensator', 'vertical', 'angled', 'pointer', 'standard', 'long', 'light', 'compact', 'marksman', 'silent', 'folding', 'steady', 'drum', 'small', 'heavy']);
export type Module = ValueOf<typeof Module>;
const Pack = record({ weapons: list(Weapon), kits: u8, modules: list(Module) });
export type Pack = ValueOf<typeof Pack>;
const Lift = record({ number: u16, pack: Pack, left: Weapon });
export type Lift = ValueOf<typeof Lift>;
const Mount = record({ number: u8 });
export type Mount = ValueOf<typeof Mount>;
const Finish = record({  });
export type Finish = ValueOf<typeof Finish>;
const Seat = record({ driver: u16, seat: u8, model: u8 });
export type Seat = ValueOf<typeof Seat>;
const Rope = record({ held: bool, x: f32, y: f32, height: f32 });
export type Rope = ValueOf<typeof Rope>;
const Person = record({ id: u16, name: text, bot: bool, kills: u8 });
export type Person = ValueOf<typeof Person>;
const City = record({ by: u16, scene: Scene, salute: f64 });
export type City = ValueOf<typeof City>;
const Taken = record({ column: u16, row: u16, by: u16, until: f64 });
export type Taken = ValueOf<typeof Taken>;
const Welcome = record({ id: u16, time: f64, tick: u16, back: bool, people: list(Person), city: list(City), crates: list(Taken) });
export type Welcome = ValueOf<typeof Welcome>;
const Left = record({ id: u16 });
export type Left = ValueOf<typeof Left>;
const Neighbor = record({ id: u16, health: u8, stars: u8, motion: Motion });
export type Neighbor = ValueOf<typeof Neighbor>;
const Snapshot = record({ time: f64, neighbors: list(Neighbor) });
export type Snapshot = ValueOf<typeof Snapshot>;
const Dot = record({ id: u16, mode: Mode, x: f32, y: f32 });
export type Dot = ValueOf<typeof Dot>;
const Overview = record({ dots: list(Dot) });
export type Overview = ValueOf<typeof Overview>;
const Pong = record({ stamp: f64, time: f64 });
export type Pong = ValueOf<typeof Pong>;
const Reason = choice(['version', 'full']);
export type Reason = ValueOf<typeof Reason>;
const Refused = record({ reason: Reason });
export type Refused = ValueOf<typeof Refused>;
const Fired = record({ id: u16, weapon: Weapon, caliber: Caliber, quiet: bool, rays: list(Ray) });
export type Fired = ValueOf<typeof Fired>;
const Struck = record({ by: u16, left: u8 });
export type Struck = ValueOf<typeof Struck>;
const Died = record({ id: u16, by: u16, weapon: Weapon });
export type Died = ValueOf<typeof Died>;
const Patrol = record({ id: u16, officers: list(Officer) });
export type Patrol = ValueOf<typeof Patrol>;
const Replied = record({ id: u16, number: u8, ray: Ray });
export type Replied = ValueOf<typeof Replied>;
const Wounded = record({ by: u16, number: u8, damage: u8 });
export type Wounded = ValueOf<typeof Wounded>;
const Rammed = record({ by: u16, car: u8, target: u16, officer: u8, x: f32, y: f32, spin: f32 });
export type Rammed = ValueOf<typeof Rammed>;
const Phase = choice(['gathering', 'flight', 'fight', 'over']);
export type Phase = ValueOf<typeof Phase>;
const Circle = record({ x: f32, y: f32, radius: f32 });
export type Circle = ValueOf<typeof Circle>;
const Flight = record({ x: f32, y: f32, height: f32, vx: f32, vy: f32, since: f64, until: f64 });
export type Flight = ValueOf<typeof Flight>;
const Zone = record({ stage: u8, from: Circle, to: Circle, since: f64, until: f64, harm: u8 });
export type Zone = ValueOf<typeof Zone>;
const Round = record({ phase: Phase, until: f64, place: text, camp: Circle, flight: Flight, zone: Zone, fighters: u8, left: u8, waiting: u8 });
export type Round = ValueOf<typeof Round>;
const Placed = record({ id: u16, place: u8, kills: u8 });
export type Placed = ValueOf<typeof Placed>;
const Parked = record({ number: u8, x: f32, y: f32, height: f32, yaw: angle, driver: u16 });
export type Parked = ValueOf<typeof Parked>;
const Cars = record({ cars: list(Parked) });
export type Cars = ValueOf<typeof Cars>;
const Bag = record({ number: u16, pack: Pack, x: f32, y: f32, height: f32 });
export type Bag = ValueOf<typeof Bag>;
const Bags = record({ bags: list(Bag) });
export type Bags = ValueOf<typeof Bags>;
const Healed = record({ left: u8 });
export type Healed = ValueOf<typeof Healed>;
const Lifted = record({ number: u16, by: u16, pack: Pack, left: Weapon });
export type Lifted = ValueOf<typeof Lifted>;
const Scooter = record({ place: Parked, charge: f32 });
export type Scooter = ValueOf<typeof Scooter>;
const Scooters = record({ scooters: list(Scooter) });
export type Scooters = ValueOf<typeof Scooters>;
const Stock = record({ number: u16, cell: Take, pack: Pack });
export type Stock = ValueOf<typeof Stock>;
const Crates = record({ crates: list(Stock) });
export type Crates = ValueOf<typeof Crates>;
const Occupant = record({ id: u16, driver: u16, seat: u8, model: u8 });
export type Occupant = ValueOf<typeof Occupant>;
const Seats = record({ rows: list(Occupant) });
export type Seats = ValueOf<typeof Seats>;
const Roped = record({ id: u16, rope: Rope });
export type Roped = ValueOf<typeof Roped>;

const CLIENT = {
  hello: [1, Hello],
  move: [2, Motion],
  ping: [3, Ping],
  shoot: [4, Shot],
  harm: [5, Harm],
  change: [6, Change],
  police: [7, Force],
  reply: [8, Reply],
  wanted: [9, Wanted],
  ram: [10, Ram],
  take: [11, Take],
  ready: [12, Ready],
  board: [13, Board],
  park: [14, Park],
  heal: [15, Heal],
  lift: [16, Lift],
  pack: [22, Pack],
  mount: [24, Mount],
  dismount: [25, Park],
  finish: [26, Finish],
  seat: [27, Seat],
  rope: [28, Rope],
} as const;
const SERVER = {
  welcome: [1, Welcome],
  joined: [2, Person],
  left: [3, Left],
  snapshot: [4, Snapshot],
  overview: [5, Overview],
  pong: [6, Pong],
  refused: [7, Refused],
  fired: [8, Fired],
  struck: [9, Struck],
  died: [10, Died],
  city: [11, City],
  police: [12, Patrol],
  replied: [13, Replied],
  wounded: [14, Wounded],
  rammed: [15, Rammed],
  taken: [16, Taken],
  round: [17, Round],
  placed: [18, Placed],
  cars: [19, Cars],
  bags: [20, Bags],
  healed: [22, Healed],
  lifted: [23, Lifted],
  scooters: [24, Scooters],
  crates: [25, Crates],
  seats: [26, Seats],
  roped: [27, Roped],
} as const;

export type ClientMessage = MessageOf<typeof CLIENT>;
export type ServerMessage = MessageOf<typeof SERVER>;

export const encode = createEncoder(CLIENT);
export const decode = createDecoder(SERVER);
