const LOCAL = new Set(['localhost', '127.0.0.1']);
const PUBLIC = 'wss://nikitakaralius-spb-city-a1b9.twc1.net/play';

/** Игра открыта на своём компьютере, а не на сайте. */
export const isLocal = ({ hostname }: Pick<Location, 'hostname'>) => LOCAL.has(hostname);

/** Адрес сервера: из ссылки ?server=…, на своём компьютере местный, на сайте общий. Пустой адрес выключает мультиплеер. */
export const chooseServer = ({ hostname, search }: { hostname: string; search: string }) => {
  const asked = new URLSearchParams(search).get('server');
  if (asked !== null) return /^wss?:\/\//.test(asked) ? asked : '';
  return LOCAL.has(hostname) ? `ws://${hostname}:5190/play` : PUBLIC;
};
