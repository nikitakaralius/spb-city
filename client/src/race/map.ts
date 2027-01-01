import type { Point,Finish } from './messages.ts';
type Painter = (context:CanvasRenderingContext2D,x:number,y:number,right:number,top:number)=>void;
type Car = Point & {a:number};
import { CITY_MIN_X, CITY_MIN_Y, TILE_SIZE } from '../engine/shared/city/grid.ts';

// North stays up. The viewport is independent of the destination and screen DPI.
export function localView({x, y}:Point, size:number) {
  const scale = size / 420;
  return {x, y, scale, project: (p:Point) => [size/2 + (p.x-x)*scale, size/2 + (y-p.y)*scale]};
}

function dot(ctx:CanvasRenderingContext2D, x:number, y:number, radius:number, color:string) {
  ctx.fillStyle = color;
  ctx.beginPath();
  ctx.arc(x, y, radius, 0, Math.PI * 2);
  ctx.fill();
}

export function markers(ctx:CanvasRenderingContext2D, project:(p:Point)=>number[], car:Car, goal:Finish, ratio:number, scale:number) {
  const [x,y] = project(goal), [cx,cy] = project(car);
  ctx.save();
  if (Math.max(Math.abs(x-cx), Math.abs(y-cy)) <= cx) {
    ctx.setTransform(ratio, 0, 0, ratio, x, y);
    dot(ctx, 0, 0, goal.radius * scale / ratio, 'rgba(190,249,110,.21)');
    ctx.strokeStyle = '#bdf47f';
    ctx.lineWidth = 1.5;
    ctx.stroke();
    // Turn the fabric towards the inside so the flag also fits at the corners.
    ctx.scale(x > cx ? -1 : 1, y < 24*ratio ? -1 : 1);
    ctx.fillStyle = '#10191f';
    ctx.fillRect(-2,-24,20,14);
    ctx.fillRect(-2,-24,4,25);
    for (let i=0; i<4; i++) for (let j=0; j<3; j++) {
      ctx.fillStyle = (i+j)%2 ? '#0d211d' : '#c4ff7d';
      ctx.fillRect(i*4,-23+j*4,4,4);
    }
    ctx.fillStyle = '#c4ff7d';
    ctx.fillRect(-1,-23,2,23);
    dot(ctx,0,0,4,'#c4ff7d');
  } else {
    // Only the approximate compass sector is visible outside the neighbourhood.
    const sector = Math.round(Math.atan2(y-cy,x-cx)*4/Math.PI) * Math.PI/4;
    const dx = Math.round(Math.cos(sector)), dy = Math.round(Math.sin(sector));
    const r = cx - ratio * (dx && dy ? 10 : 7);
    ctx.setTransform(ratio,0,0,ratio,cx+r*dx,cy+r*dy);
    ctx.rotate(sector);
    ctx.fillStyle = '#10191f';
    ctx.fillRect(-4,-8,8,16);
    ctx.fillStyle = '#c4ff7d';
    ctx.fillRect(-2,-6,4,12);
  }
  ctx.setTransform(ratio, 0, 0, ratio, cx, cy);
  ctx.rotate(car.a);
  ctx.beginPath();
  ctx.moveTo(0,-11);
  ctx.lineTo(8,9);
  ctx.lineTo(0,6);
  ctx.lineTo(-8,9);
  ctx.closePath();
  ctx.lineJoin = 'round';
  ctx.lineWidth = 4;
  ctx.strokeStyle = '#0e1b31';
  ctx.stroke();
  ctx.fillStyle = '#009bff';
  ctx.fill();
  ctx.lineWidth = 1.5;
  ctx.strokeStyle = '#fff';
  ctx.stroke();
  ctx.restore();
}

export function createRaceMap(game:{playerCar:{on:boolean|number; carState:Car}}) {
  const mini = document.querySelector<HTMLCanvasElement>('#mini')!;
  document.querySelector<HTMLButtonElement>('#bmap')!.disabled = true;
  mini.title = '';
  mini.setAttribute('aria-label', 'Окрестности машины. Треугольник показывает направление, флаг — финиш');
  let goal:Finish|null=null, round:number|undefined, painter:Painter|null=null, lastPaint=-Infinity;
  let cache:(Point & {scale:number;half:number;image:HTMLCanvasElement})|null=null;
  function show(next:Finish|null, id?:number) {
    if (goal && (!next || round !== id)) {
      mini.width = mini.height = 1;
      cache = painter = null;
    }
    goal = next;
    round = id;
    document.body.classList.toggle('race-mapped', !!goal);
  }
  show(null);
  addEventListener('pagehide', () => show(null), {once:true});
  return {
    show,
    get active() { return !!goal && !!game.playerCar.on; },
    // HUD captions tick only every 220 ms. Reuse the cached streets for
    // responsive steering feedback between those slower HUD refreshes.
    tick(at:number) {
      if (painter && at-lastPaint >= 50) this.mini(painter,at);
    },
    mini(paintTiles:Painter, at = performance.now()) {
      if (!this.active || !goal) return;
      const car = game.playerCar.carState;
      const width = mini.clientWidth;
      if (!width) return;
      painter = paintTiles;
      lastPaint = at;
      const size = Math.round(width * Math.min(devicePixelRatio, 2));
      if (mini.width !== size) mini.width = mini.height = size;
      const ratio = size / width;
      const area = localView(car,size);
      const half = size / (2 * area.scale);
      if (!cache || area.scale !== cache.scale ||
          Math.max(Math.abs(area.x-cache.x),Math.abs(area.y-cache.y)) + half > cache.half) {
        const image = cache?.image ?? document.createElement('canvas');
        const side = Math.ceil(size * 1.35);
        if (image.width !== side) image.width = image.height = side;
        const {x,y,scale} = area;
        const extent = side / (2 * scale);
        cache = {image,x,y,scale,half:extent};
        const back = image.getContext('2d')!;
        back.setTransform(1,0,0,1,0,0);
        back.fillStyle = '#23262a';
        back.fillRect(0,0,side,side);
        back.setTransform(scale,0,0,-scale,side/2-x*scale,side/2+y*scale);
        const tile = (edge:number) => Math.floor(edge/TILE_SIZE);
        paintTiles(back,tile(x-extent-CITY_MIN_X),tile(y-extent-CITY_MIN_Y),
          tile(x+extent-CITY_MIN_X),tile(y+extent-CITY_MIN_Y));
      }
      const ctx = mini.getContext('2d')!;
      const [x,y] = area.project(cache);
      const span = 2 * cache.half * area.scale;
      ctx.drawImage(cache.image,x-span/2,y-span/2,span,span);
      markers(ctx,area.project,car,goal,ratio,area.scale);
    },
  };
}
