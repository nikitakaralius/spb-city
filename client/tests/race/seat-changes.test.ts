import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createWorld } from '../support/world.ts';
import { createCrew, offlineCrew } from '../../src/net/crew.ts';
import { createCars } from '../../src/net/cars.ts';
import { crew } from '../../src/engine/page/driving/cabin.ts';
import { createTargets } from '../../src/people/targets.ts';
import { createGarage } from '../../src/battle/garage/garage.ts';
import type { Game } from '../../src/engine/page/boot/startup/game-object.ts';
import type { GridSlot } from '../../src/engine/page/race/mode.ts';

const driver={id:1,driver:1,seat:0,model:0};
const rider={id:2,driver:1,seat:1,model:0};
const anchor={...driver,seat:3};
const next=[{...anchor,driver:2},{...rider,driver:2,seat:0}];
const motion={id:1,x:12,y:15,yaw:.52,height:.15,vx:0,vy:0,spin:0};
function fixture(driving=true) {
  createWorld();
  document.body.classList.add('play');
  const sent:number[][]=[], notices:string[]=[];
  const game={
    mode:driving?'car':'walk',player:{x:12,y:15,g:.15,yaw:0},
    playerCar:{on:driving,carState:{x:12,y:15,a:.52,g:.15,speed:0,sideSpeed:0},
      takeWheel(car:GridSlot) {
        this.on=true;
        Object.assign(this.carState,{x:car.x,y:car.y,a:car.yaw,g:car.height});
      },changeVehicle(){},drop(){this.on=false;},leave(){this.on=false;},
      stand:({x,y,g}: {x:number;y:number;g:number})=>[x+2,y,g]},
    cabinMode(this:{mode:string},on:boolean){this.mode=on?'car':'walk';},say:(s:string)=>notices.push(s)
  } as unknown as Game;
  const key=(code:string,shiftKey=false)=>window.dispatchEvent(new window.KeyboardEvent('keydown',{code,shiftKey}));
  const choose=(slot:number)=>{key('KeyF',true);key('Digit'+slot);};
  return {game,sent,notices,key,choose};
}
test('driver moves to the back seat, stops driving, can retake the wheel or yield it to a seated player',()=>{
  const {game,sent,choose,notices}=fixture();
  const net=createCrew(game,(...args)=>sent.push(args));
  net.welcome(1); net.update([driver,rider]); net.frame([],1);
  game.playerCar.carState.speed=19;
  choose(3);
  assert.equal(sent.length,0); assert.equal(notices.length,1);
  game.playerCar.carState.speed=0;
  net.panel.querySelector<HTMLButtonElement>('[data-seat="3"]')!.click();
  assert.deepEqual(sent,[[1,3,0]]);
  assert.equal(game.mode,'car');
  net.update([anchor,rider]); net.frame([],2);
  assert.equal(game.mode,'walk'); assert(crew.riding);
  assert.equal(crew.bodies.find(p=>p.id===1)?.head.x,game.player.x);
  choose(0); assert.deepEqual(sent.at(-1),[1,0,0]);
  net.update([driver,rider]); net.frame([],3);
  assert.equal(game.mode,'car'); assert(!crew.riding && game.playerCar.on);
  net.update([anchor,rider]); net.frame([],4);
  net.update(next); net.frame([{...motion,id:2}],5);
  assert(crew.riding && !game.playerCar.on);
  assert.equal(crew.current,2);
  assert.equal(crew.cars.size,1);
  net.drop();
});
test('passenger can change seats and take the empty wheel in place, never an occupied wheel',()=>{
  const {game,sent,choose}=fixture(false);
  const net=createCrew(game,(...args)=>sent.push(args));
  net.welcome(2); net.update([driver,rider]);net.frame([motion],1);
  choose(0);
  assert.equal(sent.length,0);
  net.panel.querySelector<HTMLButtonElement>('[data-seat="4"]')!.click();
  assert.deepEqual(sent.at(-1),[1,4,0]);
  net.update([anchor,{...rider,seat:4}]);
  const cars=createCars({still:[]});
  for(let n=0;n<8;n++){
    const shown=net.visible([{...motion,mode:'car'},{...motion,id:2,mode:'walk'}]);
    assert.deepEqual(shown.map(p=>p.id),[1]);
    net.frame(shown,2+n*50);
    cars.show(shown);
    assert.equal(cars.all().length,1);
    assert.equal(crew.cars.size,1);
    assert.equal(crew.bodies.length,2);
    assert(!crew.bodies.some(p=>p.seat===0));
  }
  choose(0);
  assert.deepEqual(sent.at(-1),[1,0,0]);
  net.update(next);
  assert(game.playerCar.on && game.mode==='car' && !crew.riding);
  const {x,y,a}=game.playerCar.carState;
  assert.deepEqual([x,y,a],[12,15,.52]);
  net.drop();
});
test('offline city uses the same shift-F picker, wheel and exit',()=>{
  const {game,choose,key}=fixture();
  const tick=offlineCrew(game);
  tick(0);choose(4);tick(10);
  assert.equal(crew.own?.seat,4);
  choose(0);tick(20);
  assert.equal(crew.own?.seat,0);
  choose(1);tick(30);key('KeyF');tick(40);
  assert(!crew.own&&!game.playerCar.on);
  crew.clear();
});
test('the actual people contact query sees each occupied seat by ID, and the car shell and empty seats belong to the driver',()=>{
  crew.me=9;
  const game={still:[],sceneManager:{entries:[]}} as unknown as Game;
  const cars=createCars(game);
  const targets=createTargets(game,{crowd:()=>[],fallen:new Map(),guests:cars.occupants} as unknown as Parameters<typeof createTargets>[1]);
  for(let model=0;model<5;model++) for (const yaw of [0,.9,Math.PI,-Math.PI/2]){
    const pose={...motion,yaw};
    crew.rows=[{...driver,model},{...rider,model,seat:4}];
    crew.project([pose]);cars.show([pose]);
    assert.equal(game.still.length,1);
    assert.equal(cars.occupants().length,6);
    for(const body of crew.bodies){
      for(const point of [body.head,body.chest,body.knees]){
        const {x,y,height}=point;
        assert.equal(cars.ownerAt([x,height,-y]),body.id);
        const touch=targets.trace([x,height+.17,-y],[0,-1,0],.2);
        assert.equal(touch?.target.kind==='player' && touch.target.id,body.id);
      }
    }
    for (const offset of [-1.6,0,1.65]){
      const x=pose.x+Math.sin(yaw)*offset,z=-pose.y-Math.cos(yaw)*offset;
      assert.equal(cars.ownerAt([x,1.13,z]),driver.id);
      assert.equal(targets.trace([x,2,z],[0,-1,0],2.1),null);
    }
    const empty={...rider,model,seat:1};
    const gap=crew.bodies[0].head;
    const dx=Math.cos(yaw)*.74, dy=-Math.sin(yaw)*.74;
    assert.equal(cars.ownerAt([gap.x+dx,gap.height,-gap.y-dy]),driver.id);
    crew.rows.push({...empty,id:3});crew.project([pose]);
    assert.equal(cars.ownerAt([gap.x+dx,gap.height,-gap.y-dy]),3);
  }
  cars.show([]);crew.clear();
});
test('battle fleet keeps a transferred car while waiting for the seat acknowledgement',()=>{
  let driving=false,driven=0,parks=0;
  const garage=createGarage({fleet:{set(){},board:()=>false,isBeside:()=>false,placeOf:()=>null,
    handoff:n=>{driven=n;},get driven(){return driven;}},
    driving:()=>driving,getOut(){},send:{board(){},park(){parks++;}},say(){},now:()=>1});
  garage.receive({type:'welcome',id:2,back:false} as Parameters<typeof garage.receive>[0]);
  for(const driver of [1,2]){
    garage.receive({type:'cars',cars:[{number:8,driver,x:12,y:15,height:.15,yaw:0}]});
    garage.step();
  }
  driving=true;garage.step();
  assert.deepEqual([driven,parks],[8,0]);
});
test('landing screen offers memory race directly next to Play and Battle Royale, including touch',async()=>{
  const source=readFileSync(new URL('../../page/index.html',import.meta.url),'utf8');
  const html=source.slice(source.indexOf('<canvas id="c"'),source.indexOf('</body>')).split('<script')[0];
  const {document}=createWorld({html,touch:true});
  const assigned:string[]=[];
  Object.assign(globalThis,{location:{search:'?battle',href:'https://test.invalid/spb-city/?battle',assign:(s:string)=>assigned.push(s)}});
  const {addRaceButton}=await import('../../src/race/panel.ts');
  addRaceButton(null);
  const start=document.querySelector<HTMLButtonElement>('#gos > #go-race')!;
  assert.equal(start.previousElementSibling?.id,'gbr');assert.match(start.textContent,/Гонки по памяти/);
  start.click();
  assert.equal(assigned[0],'https://test.invalid/spb-city/?race=NEVA');
});
