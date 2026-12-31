import { decode, encode, VERSION } from './protocol.ts';
import type { Change, Game, Motion, Officer, Pack, Park, Ram, Reply, Rope, ServerMessage, Shot, Take, Weapon } from './protocol.ts';

interface LinkOptions {
  url: string;
  name: string;
  game?: Game;
  open?: (address: string) => WebSocket;
  onMessage: (message: ServerMessage) => void;
  onClose: () => void;
}

export type Link = ReturnType<typeof createLink>;

const FIRST_PAUSE = 1000;
const LONGEST_PAUSE = 4000;
const FULL_PAUSE = 15000;
const LONGEST_GREETING = 4000;
/** С этим кодом игрок уходит насовсем. После любого другого обрыва сервер держит его место в бою. */
const FAREWELL = 1000;
const CLOGGED = 4096;
const LONGEST_SILENCE = 5000;

/** Пропуск, по которому сервер узнаёт вернувшегося. */
const createTicket = () => [...crypto.getRandomValues(new Uint8Array(16))].map((byte) => byte.toString(16).padStart(2, '0')).join('');

/** Соединение с сервером: здоровается, переподключается после обрыва, не копит устаревшие положения. */
export const createLink = ({ url, name, game = 'city', open = (address: string) => new WebSocket(address), onMessage, onClose }: LinkOptions) => {
  let socket: WebSocket | null = null;
  let pause = FIRST_PAUSE;
  let ready = false;
  let heard = 0;
  let ticket = createTicket();

  const receive = ({ data }: MessageEvent<ArrayBuffer>) => {
    heard = performance.now();
    const message = decode(data);
    if (message.type === 'refused') pause = message.reason === 'version' ? Infinity : FULL_PAUSE;
    if (message.type === 'welcome') [ready, pause] = [true, FIRST_PAUSE];
    onMessage(message);
  };

  /** Не ждёт, пока браузер сам признает соединение мёртвым. */
  const cut = (code?: number) => {
    const current = socket!;
    (current.onclose as () => void)();
    current.close(code);
  };

  const connect = () => {
    const current = open(url);
    socket = current;
    setTimeout(() => socket === current && !ready && cut(), LONGEST_GREETING);
    socket.binaryType = 'arraybuffer';
    socket.onopen = () => socket!.send(encode.hello({ version: VERSION, name, game, ticket: "crew1:"+ticket }));
    socket.onmessage = receive;
    socket.onclose = () => {
      if (socket !== current) return;
      socket = null;
      ready = false;
      onClose();
      if (pause === Infinity) return;
      setTimeout(connect, pause);
      pause = Math.max(FIRST_PAUSE, Math.min(pause * 2, Math.max(pause, LONGEST_PAUSE)));
    };
  };
  connect();

  return {
    get ready() {
      return ready;
    },
    seat: (driver:number, seat:number, model:number) => ready && socket!.send(encode.seat({driver,seat,model})),
    move: (motion: Motion) => ready && socket!.bufferedAmount < CLOGGED && socket!.send(encode.move(motion)),
    shoot: (shot: Shot) => ready && socket!.send(encode.shoot(shot)),
    change: (city: Change) => ready && socket!.send(encode.change(city)),
    police: (officers: Officer[]) => ready && socket!.bufferedAmount < CLOGGED && socket!.send(encode.police({ officers })),
    reply: (shot: Reply) => ready && socket!.send(encode.reply(shot)),
    ram: (blow: Ram) => ready && socket!.send(encode.ram(blow)),
    rope: (rope: Rope) => ready && socket!.send(encode.rope(rope)),
    wanted: (stars: number) => ready && socket!.send(encode.wanted({ stars })),
    take: (cell: Take) => ready && socket!.send(encode.take(cell)),
    harm: (left: number) => ready && socket!.send(encode.harm({ left })),
    vote: (go: boolean) => ready && socket!.send(encode.ready({ ready: go })),
    finish: () => ready && socket!.send(encode.finish({})),
    board: (number: number) => ready && socket!.send(encode.board({ number })),
    park: (place: Park) => ready && socket!.send(encode.park(place)),
    mount: (number: number) => ready && socket!.send(encode.mount({ number })),
    dismount: (place: Park) => ready && socket!.send(encode.dismount(place)),
    heal: (amount: number) => ready && socket!.send(encode.heal({ amount })),
    lift: (number: number, pack: Pack, left: Weapon) => ready && socket!.send(encode.lift({ number, pack, left })),
    pack: (pack: Pack) => ready && socket!.send(encode.pack(pack)),
    /** Отключается и сразу здоровается заново: так игрок попадает в следующий бой. */
    again() {
      if (!socket) return;
      ticket = createTicket();
      pause = 0;
      cut(FAREWELL);
    },
    /** Заодно замечает, что сервер давно молчит, и подключается заново. */
    ping() {
      if (!ready) return;
      if (performance.now() - heard < LONGEST_SILENCE) {
        socket!.send(encode.ping({ stamp: performance.now() }));
        return;
      }
      cut();
    },
  };
};
