// Воркер: та же игра, но вместо окна у неё просьбы страницы.
import init, { serve } from './spb.js';

onmessage = async ({ data: { module, city, routes, isMobile } }) => {
  onmessage = null;
  await init({ module_or_path: module });
  serve(city, routes, isMobile);
};
