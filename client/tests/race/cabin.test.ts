import type { VehicleKit } from '../../src/engine/page/driving/vehicle-render.ts';
import type { PlayerCar } from '../../src/engine/page/player/car-drive.ts';
import test from 'node:test';
import assert from 'node:assert/strict';
import { compiled } from '../../scripts/race-wasm.ts';
import { createCrew } from '../../src/net/crew.ts';
import { createWorld } from '../support/world.ts';
import { packVehicles } from '../../scripts/car-models.ts';
import { vehicles } from '../../src/engine/shared/driving/vehicles.ts';
import { vehicleRender } from '../../src/engine/page/driving/vehicle-render.ts';
import { seatedPlayer } from '../../src/engine/page/driving/seated-player.ts';
import { cabins, volumes, seatOf, crew, sitting } from '../../src/engine/page/driving/cabin.ts';
import { classicBody, separatePanes, interior } from '../../src/engine/page/driving/cabin-geometry.ts';
import { InstancedBufferGeometry, BufferAttribute } from 'three';
const packed=packVehicles(new URL('../../',import.meta.url));

// Intersections of a line through the occupant's head with the packed shell.
function cross(pos:ArrayLike<number>,index:ArrayLike<number>,fx:ArrayLike<number>,z:number,y:number,side=true) {
 const out=[]; const p=(j:number)=>[pos[j*3+(side?2:0)]-z,pos[j*3+1]-y,pos[j*3+(side?0:2)]];
 for(let i=0;i<index.length;i+=3){let [a,b,c]=[p(index[i]),p(index[i+1]),p(index[i+2])],ab=b[0]-a[0],ac=c[0]-a[0],h=b[1]-a[1],j=c[1]-a[1],d=ab*j-ac*h;if(Math.abs(d)<1e-10)continue;let u=(ac*a[1]-j*a[0])/d,v=(h*a[0]-ab*a[1])/d;if(u<0||v<0||u+v>1)continue;out.push([+(a[2]+u*(b[2]-a[2])+v*(c[2]-a[2])).toFixed(2),fx[index[i]*4+3]])}
 return out.sort(([a],[b])=>a-b).map(a=>a.join(':')).join(' ');
}

test('seat geometry is shared with native code and never turns the shell into one avatar', () => {
  const wasm = new WebAssembly.Instance(compiled).exports as {exchange(op:number):number;memory:WebAssembly.Memory;output():number};
  const n = wasm.exchange(3);
  const meta = JSON.parse(new TextDecoder().decode(new Uint8Array(wasm.memory.buffer,wasm.output(),n)));
  assert.deepEqual(meta.models,cabins.map(row=>row.map(Math.fround)));
  assert.deepEqual(meta.volumes,volumes.map(row=>row.map(Math.fround)));
  assert.equal(meta.count,5);
  assert.equal(meta.capacity,6);
  assert.equal(vehicles.length,cabins.length);
  for (const [model,spec] of vehicles.entries()) {
    const hull = [...spec.hull];
    crew.rows = Array.from({length:5}, (_,seat)=>({id:seat+1,driver:1,seat,model}));
    for (const yaw of [0,Math.PI/2,Math.PI,-Math.PI/2]) {
      crew.project([{id:1,x:24,y:-8,height:.15,yaw}]);
      assert.equal(crew.bodies.length,5);
      for (const body of crew.bodies) {
        for(const p of [body.head,body.chest,body.knees]) {
          assert.deepEqual(crew.touching(p.x,p.y,p.height,.005).map(b=>b.id), [body.id]);
        }
      }
      assert.equal(crew.touching(24,-8,3,.2).length,0);
      assert.deepEqual(spec.hull,hull);
    }
  }
  crew.clear();
});

for (const spec of vehicles) {
  test(spec.id+' has real transparent window sections, separate seats and a single opaque shell', () => {
    const body = spec.stock ? classicBody(spec) : vehicleRender.unpack(spec,packed[spec.id]);
    const {solid,glass}=separatePanes(body);
    assert.equal(solid.length+glass.length,body.index.length);
    assert.ok(glass.length>0 && solid.length>0);
    for(const i of glass) assert.equal(body.color[4*i+3],2);
    for(const i of solid) assert.notEqual(body.color[4*i+3],2);
    for(const seat of [1,3]){
      const {forward,up}=seatOf(spec,seat);
      assert.equal(cross(body.position,solid,body.color,forward,up+.69),'');
      const panes=cross(body.position,glass,body.color,forward,up+.69).split(' ').map(row=>parseFloat(row));
      assert.ok(panes[0]<-.5 && panes.at(-1)!>.5);
    }
    const {right,up}=seatOf(spec,0);
    assert.ok(cross(body.position,glass,body.color,right,up+.69,false).split(' ').some(i=>parseFloat(i)>.4));
    const cabin=interior(spec);
    // Seats and trim are separate from the avatar pool. Fiesta ships its own trim.
    assert.equal(cabin.index.length>0,spec.id!=='fiesta');
    assert(cabin.color.every((n,i)=>i%4!==3 || n===0));
  });
}

test('actual renderer batches occupants inside one car and excludes the personal parked car',()=>{
  Object.assign(globalThis,{__SPB_MODELS__:packed});
  type TestMesh={userData:{on?:boolean};uniforms:Parameters<VehicleKit['add']>[3];options:Parameters<VehicleKit['add']>[5]};
  const meshes:TestMesh[]=[];
  const frame=vehicleRender.createRenderer({
    Geometry:InstancedBufferGeometry,Attribute:BufferAttribute,isInSight:()=>true,
    add(geometry,vert,frag,uniforms,_,options){
      const mesh={geometry,uniforms,options,vert,frag,userData:{}};
      meshes.push(mesh);
      return mesh as unknown as ReturnType<VehicleKit['add']>;
    },
  });
  const a={id:1,driver:1,seat:0,model:2};
  crew.me=2;
  crew.rows=[a,{...a,id:2,seat:3}];
  const proxy:{isBodyHidden?:boolean|number}={};
  crew.proxies.set(1,proxy);
  crew.project([{id:1,x:1,y:2,height:.15,yaw:1.2}]);
  frame({on:false,parkedCar:{on:1,x:0,y:0,z:0,yaw:0},carState:{slopePitch:0,slopeRoll:0}} as unknown as PlayerCar,vehicles[0],false,{front:0,rear:0},0);
  assert.equal(meshes.length,7);
  const [shell,seats,glass,driver,parked]=meshes;
  assert.ok(proxy.isBodyHidden && seats.userData.on && glass.userData.on && shell.userData.on);
  assert.equal(glass.options.transparent,true);
  assert.equal(glass.options.depthWrite,false);
  assert.ok(!shell.options.transparent);
  assert(driver.userData.on);
  assert.deepEqual(driver.uniforms.uVehicle.value,shell.uniforms.uVehicle.value);
  const {right,up,forward}=seatOf(vehicles[2],0);
  assert.deepEqual([...driver.uniforms.uSeat.value],[right,up,forward,1].map(Math.fround));
  assert.deepEqual([...parked.uniforms.uSeat.value],[0,0,0,0]);
  crew.me=9;
  frame({on:false} as PlayerCar,vehicles[0],false,{front:0,rear:0},0);
  const visible=meshes.filter(m=>m.userData.on && m.uniforms.uSeat.value[3]>0);
  assert.equal(visible.length,2);
  assert.equal(visible[1].uniforms.uSeat.value[2],Math.fround(seatOf(vehicles[2],3).forward));
  crew.rows=[{...a,seat:4}];
  frame({on:false} as PlayerCar,vehicles[0],false,{front:0,rear:0},0);
  assert(!driver.userData.on);
  assert.equal(meshes.filter(m=>m.userData.on && m.uniforms.uSeat.value[3]>0).length,1);
  crew.clear();
  frame({on:false} as PlayerCar,vehicles[0],false,{front:0,rear:0},0);
  assert.ok(meshes.every(m=>!m.userData.on));
  Reflect.deleteProperty(globalThis,'__SPB_MODELS__');
});

test('passenger UI offers only free seats, follows turns, cannot exit at speed, drops on disconnect',()=>{
  createWorld();
  const sent:number[][]=[], notices:string[]=[];
  const game={mode:'walk',player:{x:1,y:0,g:.15},playerCar:{
    on:false,carState:{},stand:({x,y,g}:{x:number;y:number;g:number})=>[x+2,y,g],
  },say:(text:string)=>notices.push(text)} as unknown as Parameters<typeof createCrew>[0];
  const net=createCrew(game,(...args)=>sent.push(args));
  net.welcome(5);
  const owner={id:1,driver:1,seat:0,model:2}, friend={...owner,id:2,seat:2}, me={...owner,id:5,seat:1};
  const car={id:1,x:0,y:0,height:.15,yaw:0,vx:0,vy:0};
  net.update([owner,friend]);
  net.frame([car],100);
  document.body.classList.add('play');
  window.dispatchEvent(new window.KeyboardEvent('keydown',{code:'KeyF',shiftKey:true}));

  const choices=net.panel.querySelectorAll<HTMLButtonElement>('div button');
  assert.equal(choices.length,4);
  assert.ok(choices[1].disabled);
  window.dispatchEvent(new window.KeyboardEvent('keydown',{code:'Digit2'}));
  assert.equal(sent.length,0);
  window.dispatchEvent(new window.KeyboardEvent('keydown',{code:'Digit1'}));
  assert.deepEqual(sent,[[1,1,2]]);
  net.update([owner,friend,me]);
  net.frame([car],110);
  const turn={...car,x:30,y:8,vx:10,yaw:Math.PI/2};
  net.frame([turn],140);
  const {head}=sitting(me,turn);
  assert.equal(game.player.x,head.x);
  assert.equal(game.player.y,head.y);
  assert.equal(game.player.eyeHeight,head.height);
  assert.ok(Math.abs(game.player.yaw-turn.yaw)<.001);
  crew.exit();
  assert.equal(sent.length,1);
  assert.equal(notices.length,1);
  net.frame([{...turn,vx:0}],150);
  window.dispatchEvent(new window.KeyboardEvent('keydown',{code:'KeyF'}));
  assert.deepEqual(sent.at(-1),[1,255,2]);
  net.drop();
  assert.equal(game.player.x,32);
  assert.equal(crew.riding,false);
  assert.ok(net.panel.hidden);
});

test('the eight standard player outfits use jointed seated poses with distinct hand positions',()=>{
  for(let i=0;i<8;i++){
    const driver=seatedPlayer(i,true), rider=seatedPlayer(i,false);
    for(const mesh of [driver,rider]){
      assert(mesh.index.length>10000);
      assert(mesh.index.every(j=>j<mesh.position.length/3));
      assert(mesh.position.every(Number.isFinite) && mesh.normal.every(Number.isFinite) && mesh.color.every(Number.isFinite));
      const y=mesh.position.filter((_,j)=>j%3===1);
      assert(Math.max(...y)<.89 && Math.max(...y)>.76 && Math.min(...y)>-.37);
      assert(mesh.position.some((x,j)=>j%3===0 && Math.abs(x)<.1 && mesh.position[j+1]>.62 && Math.abs(mesh.position[j+2])<.13));
    }
    assert.notDeepEqual(driver.position,rider.position);
  }
});
