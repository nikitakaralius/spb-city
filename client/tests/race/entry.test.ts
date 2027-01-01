import type { Game } from '../../src/engine/page/boot/startup/game-object.ts';
import type { PlayerCar } from '../../src/engine/page/player/car-drive.ts';
import '../../scripts/race-wasm.ts';
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createWorld } from '../support/world.ts';

const flush = () => new Promise(resolve=>setImmediate(resolve));
const source=readFileSync(new URL('../../page/index.html',import.meta.url),'utf8');
const html=source.slice(source.indexOf('<canvas id="c"'),source.indexOf('</body>')).split('<script')[0];

test('Solo menu, grid, countdown, vehicle telemetry and road return use the same client entry as the page', async () => {
  const {document,clock}=createWorld({html,touch:true});
  Object.assign(globalThis,{location:new URL('http://127.0.0.1:5214/?server=&race=SOLO')});
  const {loadCourses}=await import('../../race/course.ts');
  const {goals,roads}=loadCourses();
  const gets:string[]=[];
  globalThis.fetch=async f=>{
    gets.push(String(f));
    if(f==='practice.json')return Response.json(goals);
    if(f==='race-roads.bin')return new Response(roads.bytes);
    throw Error('Unexpected request');
  };
  const {startMenu}=await import('../../src/ui/menu.ts');
  const {startRace}=await import('../../src/race/index.ts');
  const {race,gridJump}=await import('../../src/engine/page/race/mode.ts');
  const {createGrid}=await import('../../src/engine/page/race/grid.ts');
  const {createCarState,createDrivingState}=await import('../../src/engine/page/player/car-drive/state.ts');
  const {createCarPlacement}=await import('../../src/engine/page/player/car-drive/car-placement.ts');
  const carState=createCarState();
  const placement:Parameters<typeof createGrid>[0]['placement']={playerMode:'intro',pressedKeys:{KeyW:true}};
  const playerCar={carState,on:false,prep:()=>true} as PlayerCar;
  let sounds=0;
  const game={playerCar,get mode(){return placement.playerMode;},player:{},cars:[],still:[],
    ground:()=>.15, citySound:{start(){sounds++;}}} as unknown as Game;
  const driver=createCarPlacement({game,car:playerCar,driving:createDrivingState(),
    view:{syncPlayerToCar(){}},cockpit:{setVisible(){}},sound:{update(){}}} as unknown as Parameters<typeof createCarPlacement>[0]);
  playerCar.grid=(key,slot)=>key===gridJump && driver.grid(slot,()=>true);
  playerCar.recover=(key,p)=>{
    assert.equal(key,gridJump);
    driver.resetCarAt([p.x,p.y,p.yaw,p.height]);
  };
  game.grid=createGrid({enter(){document.body.classList.add('play');},jump(x,y,ready,key){
    assert.equal(key,gridJump);ready();
  },settled:()=>true,vehicle:playerCar,placement,refresh(){},frame:clock.requestFrame});
  startMenu(game);
  startRace(game);
  await flush();
  assert.deepEqual(gets,['practice.json','race-roads.bin']);
  const button=document.querySelector<HTMLButtonElement>('.race-panel .primary')!;
  assert.equal(button.textContent,'Старт');
  button.click();
  await flush();
  assert.equal(sounds,1);
  assert(playerCar.on && game.mode==='car' && race.map?.active);
  assert.equal(race.driving,false);
  assert.equal(document.querySelector<HTMLButtonElement>('#bmap')!.disabled,true);
  assert(roads.surface(carState.x,carState.y,carState.g));
  for (let n=0;n<149;n++) {clock.frame(100); await flush();}
  assert(!race.driving);
  assert.equal(document.querySelector<HTMLElement>('.preview-clock b')!.textContent,'1');
  assert(document.body.classList.contains('memorizing'));
  clock.frame(100); await flush();
  assert(race.driving);
  assert(!document.body.classList.contains('memorizing'));
  assert.equal(document.querySelector('.race-preview'),null);
  assert(race.map?.active);
  assert.equal(race.traffic!.pilots.length,1);
  const x=carState.x,y=carState.y;
  carState.speed=12;carState.sideSpeed=1.5;
  for(let n=0;n<2;n++){clock.frame(100);await flush();}
  assert(Math.abs(race.traffic!.pilots[0].speed-12)<.001);
  assert(Math.abs(race.traffic!.pilots[0].sideSpeed-1.5)<.001);
  for(let i=0;i<32;i++){
    const dx=Math.cos(i*Math.PI/16),dy=Math.sin(i*Math.PI/16);
    if(![30,31,32,33,34,35,36,37].every(d=>!roads.surface(x+d*dx,y+d*dy,.15)))continue;
    for(let d=2;d<=38 && race.driving;d+=2){
      carState.x=x+d*dx;carState.y=y+d*dy;
      clock.frame(100);await flush();
    }
    break;
  }
  assert(!race.driving && carState.speed===0);
  assert(roads.surface(carState.x,carState.y,carState.g));
  clock.frame(900);await flush();
  assert(race.driving);
  assert.match(document.querySelector<HTMLElement>('.race-panel')!.textContent,/ВОЗВРАТ НА ДОРОГУ/);
  dispatchEvent(new Event('pagehide'));
  assert(!race.driving && !race.map?.active && race.traffic===null);
});
