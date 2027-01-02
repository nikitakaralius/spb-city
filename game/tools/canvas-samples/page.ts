import { drawBig, drawMini } from '../../../client/src/battle/zone/maps.ts';
import { drawDashboardAtlas } from '../../../client/src/engine/page/player/car-interior.ts';
import { metroStationStyles, paintStationArt } from '../../../client/src/engine/page/traffic/metro-art.ts';
import { paintClothAtlas } from '../../../client/src/engine/page/props/cloth/atlas.ts';
import { buildFacadeAtlas } from '../../../client/src/engine/worker/props/shop-windows.ts';
import { buildFoliageAtlas } from '../../../client/src/engine/worker/props/trees.ts';
import { drawTile } from '../../../client/src/shared/map-tile.ts';
import { record } from './recorder.ts';

type Context = OffscreenCanvasRenderingContext2D;

/** Холст в памяти, как у города: вывески рисует процессор, а не видеокарта. */
const open = (width: number, height: number) => new OffscreenCanvas(width, height).getContext('2d', { willReadFrequently: true })!;

const art = (kind: string, width: number, height: number) => {
  for (const station of Object.keys(metroStationStyles)) {
    const style = metroStationStyles[station] as Record<string, unknown>;
    if (!style[kind]) continue;
    samples[`metro-${kind}-${station}`] = () => {
      const canvas = Object.assign(document.createElement('canvas'), { width, height });
      canvas.getContext('2d', { willReadFrequently: true });
      paintStationArt(station, canvas, kind);
    };
  }
};

const shapes = () => {
  const ctx = open(512, 512);
  ctx.fillStyle = '#d8d4c8';
  ctx.fillRect(0, 0, 512, 512);
  ctx.fillStyle = 'rgba(200,40,30,.6)';
  ctx.fillRect(10.3, 10.6, 60.5, 40.25);
  ctx.fillStyle = 'hsl(210 60% 40%)';
  ctx.beginPath();
  ctx.arc(120, 40, 28, 0, 7);
  ctx.fill();
  ctx.beginPath();
  ctx.arc(190, 40, 28, 0.4, 4);
  ctx.closePath();
  ctx.fill();
  ctx.beginPath();
  ctx.arc(260, 40, 28, 0.4, 4, true);
  ctx.lineWidth = 5;
  ctx.stroke();
  ctx.beginPath();
  ctx.ellipse(340, 40, 40, 18, 0.5, 0, 7);
  ctx.fill();
  ctx.strokeStyle = '#111';
  ctx.beginPath();
  ctx.roundRect(400, 12, 90, 56, 14);
  ctx.stroke();
  for (const [i, width] of [0.4, 0.8, 1, 1.5, 2, 3].entries()) {
    ctx.lineWidth = width;
    ctx.beginPath();
    ctx.moveTo(10, 90 + i * 9);
    ctx.lineTo(150, 84 + i * 9);
    ctx.stroke();
  }
  ctx.lineWidth = 12;
  for (const [i, join] of (['miter', 'round', 'bevel'] as const).entries()) {
    ctx.lineJoin = join;
    ctx.lineCap = (['butt', 'round', 'square'] as const)[i];
    ctx.beginPath();
    ctx.moveTo(180 + i * 100, 140);
    ctx.lineTo(210 + i * 100, 95);
    ctx.lineTo(240 + i * 100, 140);
    ctx.stroke();
  }
  ctx.lineCap = 'butt';
  ctx.lineWidth = 3;
  ctx.setLineDash([9, 7]);
  ctx.strokeRect(20, 170, 120, 60);
  ctx.setLineDash([]);
  ctx.save();
  ctx.translate(220, 200);
  ctx.rotate(0.35);
  ctx.scale(2, 0.6);
  ctx.lineWidth = 6;
  ctx.strokeRect(-30, -30, 60, 60);
  ctx.fillStyle = '#2b7';
  ctx.fillRect(-15, -15, 30, 30);
  ctx.clearRect(-5, -5, 10, 10);
  ctx.restore();
  ctx.save();
  ctx.beginPath();
  ctx.rect(300, 160, 180, 90);
  ctx.arc(390, 205, 30, 0, 7);
  ctx.clip('evenodd');
  ctx.beginPath();
  ctx.arc(390, 205, 70, 0, 7);
  ctx.clip();
  const sky = ctx.createLinearGradient(300, 160, 480, 250);
  sky.addColorStop(0, 'rgba(255,0,0,.2)');
  sky.addColorStop(0.5, '#ffe070');
  sky.addColorStop(1, '#2040a0');
  ctx.fillStyle = sky;
  ctx.fillRect(290, 150, 200, 110);
  ctx.restore();
  ctx.fillStyle = '#806020';
  ctx.fillRect(20, 270, 120, 80);
  ctx.globalCompositeOperation = 'lighten';
  ctx.fillStyle = 'rgb(20,120,200)';
  ctx.fillRect(60, 290, 120, 80);
  ctx.globalCompositeOperation = 'source-over';
  ctx.globalAlpha = 0.5;
  ctx.fillStyle = 'black';
  ctx.beginPath();
  ctx.moveTo(220, 280);
  ctx.bezierCurveTo(360, 240, 200, 380, 330, 350);
  ctx.quadraticCurveTo(360, 300, 300, 270);
  ctx.fill();
};

const fonts = () => {
  const ctx = open(1024, 760);
  ctx.fillStyle = '#f4f5f3';
  ctx.fillRect(0, 0, 1024, 760);
  ctx.fillStyle = '#1d3f7a';
  ctx.textBaseline = 'middle';
  const names = [
    '600 26px Arial', '700 26px Georgia', '700 27px "Trebuchet MS"', '800 25px Verdana', '700 28px "Arial Narrow"', '600 19px Arial',
    '700 32px Arial', '800 40px Unbounded,"Arial Black",Arial,sans-serif', '700 30px "Segoe UI",system-ui,sans-serif', '600 12px system-ui', '800 11px system-ui', '900 30px system-ui',
    '600 24px system-ui', 'italic 700 32px "Segoe Print","Comic Sans MS",cursive', '14px Arial', '20px serif',
  ];
  for (const [i, font] of names.entries()) {
    ctx.font = font;
    ctx.fillText('Аптека № 7, Литейный пр. AVATAR fi ★', 20, 24 + i * 46);
  }
};

const places = () => {
  const ctx = open(512, 256);
  ctx.fillStyle = '#35424e';
  ctx.fillRect(0, 0, 512, 256);
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.lineJoin = 'round';
  ctx.strokeStyle = '#1b1d20';
  ctx.lineWidth = 4;
  ctx.fillStyle = '#fff';
  for (const [i, name] of ['Невский проспект', 'Сенная площадь', 'Технологический институт'].entries()) {
    ctx.font = '600 12px system-ui';
    ctx.strokeText(name, 130, 30 + i * 30);
    ctx.fillText(name, 130, 30 + i * 30);
  }
  ctx.textBaseline = 'alphabetic';
  ctx.textAlign = 'right';
  ctx.font = '700 32px Arial';
  ctx.fillText('Большая Конюшенная улица', 500, 60, 210);
  ctx.save();
  ctx.translate(380, 150);
  ctx.rotate(-0.3);
  ctx.textAlign = 'left';
  ctx.fillText('Наискосок', -80, 0);
  ctx.restore();
  for (const [i, name] of (['gun', 'kit', 'module', 'bag'] as const).entries()) drawTile(ctx as unknown as CanvasRenderingContext2D, [40 + i * 40, 200], name);
};

const images = () => {
  const source = open(200, 200);
  for (let i = 0; i < 100; i++) {
    source.fillStyle = `hsl(${i * 37},70%,${30 + (i % 5) * 10}%)`;
    source.fillRect((i % 10) * 20, Math.floor(i / 10) * 20, 20, 20);
    source.fillStyle = '#fff';
    source.fillRect((i % 10) * 20 + 4, Math.floor(i / 10) * 20 + 9, 12, 2);
  }
  const ctx = open(700, 420);
  ctx.drawImage(source.canvas, 0, 0);
  ctx.drawImage(source.canvas, 210, 0, 70, 70);
  ctx.drawImage(source.canvas, 30, 40, 60, 60, 300, 0, 180, 180);
  ctx.imageSmoothingQuality = 'high';
  ctx.drawImage(source.canvas, 210, 80, 70, 70);
  ctx.drawImage(source.canvas, 30, 40, 60, 60, 500, 0, 180, 180);
  ctx.save();
  ctx.translate(120, 310);
  ctx.rotate(0.6);
  ctx.globalAlpha = 0.7;
  ctx.drawImage(source.canvas, 100, 100, 200, 200, -70, -70, 140, 140);
  ctx.restore();
};

const maps = () => {
  const ctx = open(512, 512);
  ctx.fillStyle = '#23262a';
  ctx.fillRect(0, 0, 512, 512);
  const view = {
    player: { x: 40, y: 60, yaw: 0.6 }, circle: { x: 100, y: 30, radius: 260 }, next: { x: 160, y: -20, radius: 120 }, way: { x: 200, y: 100 },
    plane: { x: -40, y: 90, yaw: 1 }, flight: { x: -300, y: 200, vx: 30, vy: -10, since: 0, until: 20000 },
  };
  const toMap = (x: number, y: number) => [256 + x * 0.6, 256 - y * 0.6];
  drawBig({ canvas: ctx, toMap, scale: 0.6 } as never, view as never);
  ctx.translate(380, 380);
  drawMini(ctx as never, view as never, 0.4, 110);
};

const samples: Record<string, () => void> = {
  shapes, fonts, places, images, maps,
  foliage: () => void buildFoliageAtlas(1024),
  facades: () => void buildFacadeAtlas(),
  dashboard: () => void [...drawDashboardAtlas()],
  cloth: () => void [...paintClothAtlas()],
};
art('end', 1024, 512);
art('wall', 2048, 256);
art('medallion', 1024, 512);

export const names = Object.keys(samples);

export const take = (name: string) => {
  const { calls, picture } = record(samples[name]);
  const { width, height, data } = picture;
  let bytes = '';
  for (let at = 0; at < data.length; at += 32768) bytes += String.fromCharCode(...data.subarray(at, at + 32768));
  return { name, width, height, calls, pixels: btoa(bytes) };
};
