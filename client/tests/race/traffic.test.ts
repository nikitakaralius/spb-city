import type { Road } from '../../src/engine/shared/city/decode/roads-and-water.ts';
import type { RoadRules } from '../../src/engine/shared/driving/road-traffic.ts';
import type { RaceTraffic } from '../../src/engine/page/race/mode.ts';
import type { TrafficCar } from '../../src/engine/page/traffic/cars/car-record.ts';

type TestCar=RaceTraffic['pilots'][number]&{yaw:number;eyeHeight:number};
type Options={car?:TestCar;city?:object;signals?:object;still?:object[];near?:Road[]};
const rules=(patch:Partial<RoadRules>):RoadRules=>({
  id:0,direction:null,forward:null,backward:null,turnForward:null,turnBackward:null,
  psvForward:0,psvBackward:0,lines:null,allowForward:true,allowBackward:true,nodes:[],...patch,
});
import {test} from 'node:test';
import assert from 'node:assert/strict';
const {createCarTraffic,nodeKey}=await import('../../src/engine/page/traffic/cars.ts');
const {roadNet}=await import('../../src/engine/shared/driving/roads.ts');
function setupTraffic(roads:Road[], field:RaceTraffic, options:Options={}) {
  const car = options.car ?? {x:field.x,y:field.y,a:field.yaw,yaw:field.yaw,g:.15,eyeHeight:2,speed:0,sideSpeed:0};
  const cars:TrafficCar[]=[], state:{field:RaceTraffic|null;time:number} = {field,time:0}, nodeIx=new Map<number,[Road,number][]>();
  for(const road of roads)for(let k=0;k<road.points.length;k+=2){
    const id=nodeKey(road.points[k],road.points[k+1]);
    if(!nodeIx.has(id))nodeIx.set(id,[]);
    nodeIx.get(id)!.push([road,k/2]);
  }
  field.elapsed=()=>state.time;
  const traffic=createCarTraffic({
    city:options.city??{streetNodes:[],roads,names:[],tram:[]},trafficSignals:options.signals??{list:[],at:new Map()},nodeIx,
    cars,people:[],still:options.still??[],player:car,trams:()=>[],tramPassengers:()=>null,playerCar:()=>car,
    getConditions:()=>({night:0,win:0,wet:0}),time:()=>state.time,walk:()=>false,shut:()=>false,densityFactor:()=>1,
    roads:()=>options.near??roads,kind:()=>0,race:()=>state.field,
  } as unknown as Parameters<typeof createCarTraffic>[0]);
  const tick=(dt=1/30)=>{state.time+=dt;traffic.step(dt)};
  return {cars,car,traffic,state,tick};
}
function fieldAt(x=0,y=0,yaw=Math.PI/2,seed=921):RaceTraffic{
  return {x,y,yaw,round:1,elapsed:()=>0,goal:{radius:30,x:x+2600*Math.sin(yaw),y:y+2600*Math.cos(yaw)},seed,pilots:[]};
}
const avenue=(i:number,p:number[],lanes=4):Road=>({ index:i,points:new Float32Array(p),isBridge:false,isOverWater:false,z:null,w:lanes*3.5,roadClass:1,isOneWay:false,laneCount:lanes,nameIndex:1 });

function corridor(reverse=false) {
  const road=avenue(0,[-1500,0,1500,0]);
  if (reverse) {
    road.isOneWay=true;
    road.rules=rules({allowForward:false,allowBackward:true,forward:0,backward:4,psvBackward:1});
  }
  const link=avenue(1,[1500,0,3500,0,3500,3500,-3500,3500,-3500,0,-1500,0]);
  return setupTraffic([road,link],fieldAt());
}

function sampleCorridor() {
  const {car:driver,cars,tick,state}=corridor();
  let births=0, closest=Infinity, samples=0;
  const seen=new Set(), totals=[0,0], gaps:number[][]=[[],[]];
  for(let i=0;i<665;i++){
    if(i>=120){driver.speed=27;driver.x+=driver.speed/30;}
    tick();
    for(const c of cars) if(!seen.has(c)){
      seen.add(c);
      if(i>=120 && c.x>driver.x){
        births++;
        closest=Math.min(closest,c.x-driver.x);
      }
    }
    if(i<120 || i%30!==0) continue;
    samples++;
    for(const [j,d] of [-1,1].entries()) for(const lane of [0,1]){
      const group=cars.filter(c=>c.x>driver.x && c.x-driver.x<360 && c.dir===d && c.laneIndex===lane)
        .sort((a,b)=>a.x-b.x);
      totals[j]+=group.length;
      for(let k=1;k<group.length;k++) gaps[j].push(group[k].x-group[k-1].x);
    }
  }
  const density=totals.map(n=>n/(samples*.36*2));
  const median=gaps.map(g=>g.sort((a,b)=>a-b)[Math.floor(g.length/2)]);
  const smallest=gaps.map(g=>Math.min(...g));
  state.field=null;
  tick();
  assert.equal(cars.length,0);
  return {density,median,smallest,births,closest,samples};
}

function intersection(index:number){
  const roads=[
    avenue(0,[-800,0,0,0,800,0]),avenue(1,[0,-800,0,0,0,800],2),
    avenue(2,[800,0,800,800,0,800]),avenue(3,[0,800,-800,800,-800,0]),
    avenue(4,[-800,0,-800,-800,0,-800]),avenue(5,[0,-800,800,-800,800,0]),
  ];
  const field=fieldAt(-180,-5);
  field.pilots=[{x:-93,y:-5,a:Math.PI/2,g:.15,speed:12,sideSpeed:0},{x:93,y:5,a:-Math.PI/2,g:.15,speed:12,sideSpeed:0}];
  const local=field.pilots[index];
  const pl={...local,yaw:local.a,eyeHeight:2};
  return setupTraffic(roads,field,{car:pl,near:roads.slice(0,2)});
}
const snapshot=(cars:TrafficCar[])=>cars.map(c=>[c.spawnId,c.x,c.y,c.speed,c.laneIndex,c.dir,c.kind,c.colorSeed,c.waitReason]);
function checkPair(){
  const a=intersection(0), b=intersection(1);
  let min=1000, comparisons=0,passed=0;
  for(let i=0;i<420;i++){
    if(i===154)b.car.yaw+=Math.PI;
    for(const env of [a,b]) {
      const [left,right]=env.state.field!.pilots;
      if(i>=120){left.x+=.38;right.x-=.38}
      env.car.x=env===a?left.x:right.x;
      env.tick();
    }
    const match=JSON.stringify(snapshot(a.cars))===JSON.stringify(snapshot(b.cars));
    if(!match) throw Error('Diverged at '+i+' '+a.cars.length+' / '+b.cars.length);
    comparisons+=a.cars.length;
    if(i>90)min=Math.min(a.cars.length,min);
    passed+=a.cars.filter(c=>c.currentPath.isConnector&&c.currentPath.cluster).length;
  }
  return {min,comparisons,passed};
}

function crossFixture(kind?:string|null, phase?:number) {
  const east=avenue(0,[-300,0,0,0,300,0]), north=avenue(1,[0,-300,0,0,0,300],2);
  north.roadClass=3;
  if(kind) east.controls={signs:[[9,-14,0,0,0,kind,7.2]]};
  const signals={list:[],at:new Map()};
  if(phase!==undefined) signals.at.set(east,[[1,0,1,12,12,phase]]);
  const env=setupTraffic([east,north],fieldAt(-260,-250),{near:[],signals});
  const {traffic,cars,tick}=env;
  tick();
  function add(road:Road,s:number,v:number) {
    const [before,after]=traffic.edges(road);
    const lane=traffic.lane(traffic.arcOf(before,1),0);
    const car=traffic.add(lane,s,{colorSeed:.5,routeSeed:19421});
    car.next=path=>path===lane?[traffic.arcOf(after,1),0]:null;
    car.speed=v;
    cars.push(car);
    return car;
  }
  return {...env,east,north,add};
}

test('Rush hour leaves overtaking gaps and replenishes the road beyond the immediate view',()=>{
  const {density,median,smallest,births,closest}=sampleCorridor();
  assert(density[0]>18 && density[1]>6 && density[1]<density[0]*.7);
  assert(median[0]<50 && median[1]>58);
  assert(Math.min(...smallest)>12);
  assert(births>0 && closest>260);
});

test('Two clients at the same junction keep matching cars despite opposite driving directions and camera rotation',()=>{
  const {min,comparisons,passed}=checkPair();
  assert(min>20 && comparisons>5000 && passed>0);
});

test('Reverse one-way lanes never receive wrong-way traffic or private cars in a bus lane',()=>{
  const env=corridor(true);
  for(let i=0;i<120;i++)env.tick();
  assert(env.cars.length>8);
  assert(env.cars.every(c=>c.dir===-1 && c.laneIndex>0 && roadNet.permits(c.r,c.dir)));
});

test('Signal holds the driver until green and allows exit',()=>{
  const {east,add,tick}=crossFixture(null,0);
  const c=add(east,232,10);
  for(let i=0;i<461;i++)tick();
  assert(c.x<0 && c.speed<.5);
  for(let i=0;i<226;i++)tick();
  assert(c.x>0);
});

test('Mapped yield and STOP signs control unsignalized junctions',()=>{
  const {east,north,add,tick}=crossFixture('yield');
  const main=add(east,232,10), side=add(north,245,8);
  let yielded=false;
  for(let i=0;i<410;i++){
    tick();
    if(main.waitReason==='yield' && main.yieldsTo===side)yielded=true;
  }
  assert(yielded && main.x>5 && side.y>5);
  const stop=crossFixture('stop'), car=stop.add(stop.east,232,10);
  let still=0;
  for(let i=0;i<420;i++){
    stop.tick();
    if(car.speed<.15 && car.x<0 && car.x>-16)still++;
  }
  assert(still>=12 && car.x>14);
});

test('A stopped car on the lane prevents driving through it',()=>{
  const {east,add,tick}=crossFixture();
  const car=add(east,100,10), leader=add(east,143,0);
  leader.dwellTime=0;
  for(let i=0;i<330;i++){
    leader.speed=leader.acceleration=0;
    leader.isJammed=1;
    tick();
    assert(leader.x-car.x>leader.halfLength+car.halfLength);
  }
  assert.equal(car.speed,0);
  assert(leader.x-car.x-leader.halfLength-car.halfLength>1.8);
});

test('The race route planner respects a signed only-straight relation',()=>{
  const {east,north,traffic,cars,tick}=crossFixture();
  const node={oneWay:0,noEntry:0,setback:null,id:1,x:0,y:0,restrictions:[{d:1,to:14,restriction:'only_straight_on'}]};
  east.rules=rules({id:14,nodes:[node]});
  north.rules=rules({id:15,nodes:[{...node,restrictions:[]}]});
  const from=traffic.arcOf(traffic.edges(east)[0],1);
  assert(!roadNet.turn(from,traffic.arcOf(traffic.edges(north)[1],1)));
  const c=traffic.add(traffic.lane(from,0),225,{colorSeed:.61,routeSeed:83});
  c.speed=10;
  cars.push(c);
  tick();
  assert.equal(c.route[2].a.r,east);
  assert.equal(c.route[2].a.direction,1);
});

test('Inner lanes of overlapping one-way road widths leave mirror clearance',()=>{
  const north={...avenue(0,[0,-300,0,300],3),isOneWay:true,w:11};
  const south={...avenue(1,[-9,300,-9,-300],3),isOneWay:true,w:11};
  const env=setupTraffic([north,south],fieldAt(0,0,0));
  env.tick();
  const centre=(r:Road)=>{
    const a=env.traffic.arcOf(env.traffic.edges(r)[0],1);
    const lane=env.traffic.lane(a,2);
    return env.traffic.at(lane,lane.len/2)[0];
  };
  assert(centre(north)-centre(south)>2.6);
});
