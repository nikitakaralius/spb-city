import island from './island.json' with { type: 'json' };
import center from './center.json' with { type: 'json' };
import type { Buildings } from '../../shared/city/decode/buildings.ts';
import type { TileMeshBuilder } from '../tiles/tile-geometry.ts';
import type { Vec2, Vec3 } from '../../shared/math/vec3.ts';

/** грань фасада: точки вдоль стены, вверх и от стены, цвет, детальность 0, 1 или 2 */
type EmitFace = (points: number[][], color: number[], lod?: number) => unknown;

/** где арка проезда вдоль фасада; нет её: null или undefined */
type PassageAt = number | null | undefined;

/** рисует фасад и возвращает высоту верха */
type DrawFacade = (house: FacadeHouse, width: number, height: number, passage: PassageAt, emit: EmitFace) => number;

/** обмеренные тяги и окна по этажам, низ и верх окна в долях этажа */
interface FacadeProfile {
  courses: [bottom: number, top: number, depth: number, color: number[], level: number][];
  levels: [bottom: number, top: number, width: number, depth: number, glass: number[], frame: number[]][];
}

interface StreetStyle {
  kind?: Record<number, string>;
  gate?: number | null;
  plaques: number[];
  narrow: boolean;
  harbour?: string;
  north?: boolean;
}

/** обмеренный дом; доли x и y от ширины и высоты фасада, поля после address есть не у всех */
export interface FacadeHouse {
  address: string;
  /** концы фасада на карте */
  front: number[][];
  portal: (number | string)[];
  x: number[];
  y: number[];
  surface: string;
  pattern: string;
  trim: number[];
  wall: number[];
  base: number[];
  doors: number[];
  balconies: number[][];
  double?: number[];
  bays?: number[];
  wide?: number[];
  crown?: string;
  avenueStudy?: boolean;
  lowHeight?: number;
  street?: StreetStyle;
  compact?: boolean;
  /** ярусы под лепнину: низ, верх, предел и номер ряда */
  fit?: number[][];
  /** ряды мест: середина, половина ширины, маска */
  fitSlots: number[][];
  fitH: number;
  west?: string;
  east?: boolean;
  entry?: Record<string, string>;
  /** надстройка: прежняя стена остаётся под фасадом */
  stockRise?: number;
  study12?: boolean;
  inset?: boolean;
  narrow?: boolean;
  gate?: number | null;
  profile: FacadeProfile;
  ends: number[][];
  returnWall?: boolean;
  kind: string;
  part: string;
  axes: number[][];
  entries: number[];
  levels: number[];
  returns: number[];
  cap?: number[][];
  projection?: number[];
  blind?: number[];
  /** перерисовывает низкую часть дома на углу */
  update?: (width: number, height: number, emit: EmitFace) => void;
}

/** фасад, найденный на контуре дома */
export interface FacadeRun {
  house: FacadeHouse;
  start: number[];
  end: number[];
  width: number;
  /** рёбра контура, которые он закрывает */
  edges: number[];
  passage?: PassageAt;
  facade?: BaseLayer;
  /** подробности боковой стены, видны вблизи */
  close?: BaseLayer;
  covered?: boolean;
  /** фасады дома по первому ребру */
  starts?: Map<number, FacadeRun>;
  byEdge?: Map<number, FacadeRun>;
  /** фасады углового дома по порядку */
  runs?: FacadeRun[];
  custom?: boolean;
  refine?: boolean;
  minLod?: number;
  host?: number;
}

interface FacadeReturn {
  house: FacadeHouse;
  width: number;
  edges: number[];
  narrow: boolean;
  roofLod: number;
  passage?: number;
}

/** строка island.json: дом карты и его фасад */
interface FacadeRow {
  house: FacadeHouse;
  tile: number;
  host: number;
  height: number;
  width: number;
  minLod?: number;
  special?: boolean;
  passage?: number;
  /** с какой по какую детальность рисовать вторую копию */
  extra?: number[];
  returns?: FacadeReturn[];
  narrow?: boolean;
  /** дом, без которого этот фасад не показывается */
  partner?: number;
  roofLod?: number;
  covered?: boolean;
}

/** стена дома, какой её застали при обмере */
interface WallRef {
  id: number;
  tile: number;
  edge: number;
  points: number[][];
  width: number;
  height: number;
  flags: number;
  passage: number | null;
  style: number;
}

/** строка center.json */
interface CornerRow {
  house: FacadeHouse;
  host: WallRef;
  low: WallRef | null;
  minLod: number;
  /** какая доля стены обмерена */
  fraction: number;
  cap?: WallRef & { min: number };
}

/** фасады, которыми владеют дома, и рисование одного из них */
interface BaseLayer {
  owner(table: Buildings, id: number, ring: number[], edge?: number): FacadeRun | null | undefined;
  add(mesh: TileMeshBuilder, originX: number, originY: number, height: number, run: FacadeRun): number;
}

export interface FacadeLayer extends BaseLayer {
  compact(tile: number, mesh: TileMeshBuilder): void;
  append(tile: number, table: Buildings, mesh: TileMeshBuilder, originX: number, originY: number): void;
  trim(part: BaseLayer, mesh: TileMeshBuilder, originX: number, originY: number, height: number, run: FacadeRun): void;
}

/** выступ фасада: с оси i по k, с этажа lo до hi, вынос */
interface FacadeBay {
  i: number;
  k: number;
  lo: number;
  hi: number;
  z: number;
  /** левый и правый край без скосов */
  l: number;
  r: number;
}

/** обмеренная часть стены дома на углу; low: дом пониже, который её продолжает */
interface CornerSide {
  facade: BaseLayer;
  member: WallRef;
  host: WallRef;
  low: WallRef | null;
  minLod: number;
}

/** копит лепнину: точка, высота, ширина, масштаб */
type PlaceTrim = (x: number, y: number, height: number, width: number, scale: number) => void;

/** строка с готовым слоем своего дома */
type HostRow = FacadeRow & { facade: BaseLayer };

type PaintFacade = (special: boolean | undefined, house: FacadeHouse, width: number, height: number, passage: PassageAt, emit: EmitFace, compact?: boolean) => number;

type CombineLayers = (rows: FacadeRow[], layer: MakeLayer, paint: PaintFacade) => BaseLayer;

/** боковые стены дома и вторая копия его фасада */
interface HostDetail {
  list: (FacadeReturn & { far: BaseLayer; close: BaseLayer })[];
  extra: BaseLayer | undefined;
  row: FacadeRow;
}

type MakeLayer = (rows: FacadeHouse[], draw: DrawFacade) => BaseLayer;

// Only replace a measured street edge when the full host and its passage still match.
const facadeLayer = (function facadeLayer(rows: FacadeHouse[], draw: DrawFacade) {
  const endpoints=rows.flatMap((h: FacadeHouse)=>h.front);
  const xs=endpoints.map((p)=>p[0]), ys=endpoints.map((p)=>p[1]);
  const bounds=[Math.min(...xs)-110,Math.max(...xs)+110,Math.min(...ys)-110,Math.max(...ys)+110];
  function locate(ring: number[], arches: number[][] | undefined, house: FacadeHouse) {
    const [[a,b],[c,d]]=house.front;
    const length=Math.hypot(c-a,d-b);
    const near=(i: number,x: number,y: number)=>Math.hypot(ring[i]-x,ring[i+1]-y)<.24;
    const hits=[];
    for (let i=0;i<ring.length;i+=2) {
      if (!near(i,a,b)) continue;
      const edges: number[]=[];
      let j=i, along=0;
      do {
        edges.push(j);
        j=(j+2)%ring.length;
        const x=ring[j]-a, y=ring[j+1]-b;
        const u=(x*(c-a)+y*(d-b))/length;
        if (u<=along || u>length+.24 || Math.abs(x*(d-b)-y*(c-a))/length>.24) break;
        along=u;
        if (near(j,c,d)) {
          const start=[ring[i],ring[i+1]], end=[ring[j],ring[j+1]];
          const width=Math.hypot(end[0]-start[0],end[1]-start[1]);
          const openings=(arches||[]).filter(([edge])=>edges.includes(2*edge));
          if (openings.length!==Number(house.portal[1]!=='gate')) break;
          const passage=openings.map(([edge,u])=>
            u+Math.hypot(ring[edge*2]-start[0],ring[edge*2+1]-start[1]))[0];
          if (passage!=null && (passage<1.8 || passage>width-1.8)) break;
          hits.push({house,start,end,width,edges,passage});
          break;
        }
      } while (j!==i);
    }
    return hits.length===1 ? hits[0] : null;
  }

  const nearby=(ring: number[])=>ring[0]>=bounds[0] && ring[0]<=bounds[1] && ring[1]>=bounds[2] && ring[1]<=bounds[3];
  function match(ring: number[], arches: number[][] | undefined) {
    if (!nearby(ring)) return null;
    const matches=rows.map((h: FacadeHouse)=>locate(ring,arches,h)).filter(Boolean);
    return matches.length===1 ? matches[0] : null;
  }

  // The wall and detail jobs can run in either order, even in different
  // workers. Derive ownership from the decoded building in both jobs.
  // Cache only the small neighbourhood, including failed matches.
  const maps=new WeakMap<Buildings, Map<number, FacadeRun | null>>();
  function owner(table: Buildings,id: number,ring: number[],edge: number) {
    if (!nearby(ring) || table.baseHeightQuarters[id] || !table.heightQuarters[id] || (table.flags[id]&2)) return null;
    let runs=maps.get(table);
    if (!runs) maps.set(table,runs=new Map());
    if (!runs.has(id)) runs.set(id,match(ring,table.arch.get(id)));
    const run=runs.get(id);
    return edge===undefined || run?.edges.includes(edge) ? run : null;
  }

  function add(mesh: TileMeshBuilder, ox: number, oy: number, height: number, run: FacadeRun) {
    const {house,start:[x,y],end,width,passage}=run;
    const dx=(end[0]-x)/width, dy=(end[1]-y)/width;
    const lod=mesh.voLod??=[];
    return draw(house,width,height,passage,(points: number[][],color: number[],level?: number)=>{
      const [a,b,c]=points;
      const cross=(u: number,v: number)=>(b[u]-a[u])*(c[v]-a[v])-(b[v]-a[v])*(c[u]-a[u]);
      const p=cross(1,2), q=cross(2,0), r=cross(0,1);
      const len=Math.hypot(p,q,r);
      if (len<1e-6) return;
      const normal=[(dx*p+dy*r)/len,q/len,(dx*r-dy*p)/len];
      const first=mesh.vertexCount;
      for (const [u,h,z] of points)
        mesh.addVertex(x-ox+dx*u+dy*z,h,oy-y-dy*u+dx*z,9,...(normal as Vec3),...(color as Vec3));
      for (let i=2;i<points.length;i++) {
        // Host distances cull bins 0 and 1 successively. Preserve the
        // silhouette and large panes even when an arch splits a wall.
        lod.push(mesh.indices.count/3,level!);
        mesh.indices.pushTriangle(first,first+i-1,first+i);
      }
    });
  }
  return {match,owner,add};
});

export const voFit=(function place(busy: Set<string>,run: FacadeRun,edge: number[],along: number,floor: number,kind: string,width: number,emit: PlaceTrim) {
  const plan=run.house.fit;
  if(!plan||floor<1) return;
  const {start,end,width:w}=run;
  const dx=(end[0]-start[0])/w,dy=(end[1]-start[1])/w;
  const u=(edge[0]-start[0])*dx+(edge[1]-start[1])*dy+along;
  const tier=plan[floor-1];
  if(!tier) return;
  const [sill,head,limit,index]=tier;
  const slots=run.house.fitSlots[index];
  const rail=kind==='ironBalcony',low=kind==='windowSill';
  let best=null,delta=.76;
  for(let i=0;i<slots.length;i+=3) {
    const x=slots[i],radius=slots[i+1],mask=slots[i+2];
    if(Math.abs(x-u)>=delta||!(mask&(rail?1:low?2:4))) continue;
    best=[x,radius];delta=Math.abs(x-u);
  }
  if(!best) return;
  const [x,radius]=best;
  const key=run.house.address+'@'+floor+'/'+x+(low||rail?'L':'H');
  if(busy.has(key)) return;
  // Close props are separate instances. Keep the base against the wall,
  // clear of the glass, side returns and the first-floor cornice.
  let y,scale=1,depth=.055;
  if(rail) {
    if(width>2.6||radius<.52) return;
    if(run.passage!=null&&Math.abs(x-run.passage)<width/2+2&&sill<4.65) return;
    if(sill-run.house.y[floor]*run.house.fitH<.55) return;
    y=sill-.15;depth=.03;
  } else if(low) {
    width=2*radius+.25;y=sill-.025;
  } else {
    y=head+.12;
    const full=kind==='triangularPediment'||kind==='curvedPediment'?1.06:.58;
    scale=Math.min(1,(limit-y-.23)/full);
    if(scale<.47) return;
    if(kind!=='mascaron'&&kind!=='keystone') width=2*radius+.42;
  }
  if(x-width*.54<.10||x+width*.54>w-.10) return;
  busy.add(key);
  emit(start[0]+x*dx+depth*dy,start[1]+x*dy-depth*dx,y,width,scale);
});
export const voLayer=(function withCorners(combined: CombineLayers,layer: MakeLayer,paint: PaintFacade,draw: DrawFacade,rows: FacadeRow[],weld: (mesh: TileMeshBuilder)=>void): FacadeLayer {
  const primary=combined(rows,layer,paint),groups=new Map<number, HostDetail>(),detail=new Map<number, number[]>();
  for(const row of rows) {
    if(!row.returns&&!row.extra) continue;
    const list=[];
    for(const child of row.returns||[]) {
      const {house:h}=child;
      const make=(near: boolean)=>layer([h],(h: FacadeHouse,w: number,H: number,p,emit: EmitFace)=>draw(h,w,H,p,(q: number[][],c: number[],lod?: number)=>{
        if((lod!<child.roofLod)===near) emit(q,c,lod);
      }));
      list.push({...child,far:make(false),close:make(true)});
    }
    const extra=row.extra&&layer([row.house],(h: FacadeHouse,w: number,H: number,p,emit: EmitFace)=>paint(row.special,h,w,H,p,(q: number[][],c: number[],lod?: number)=>{
      if(lod!>=row.extra![0]&&lod!<row.extra![1]) emit(q,c,lod);
    }));
    groups.set(row.host,{list,extra,row});
    if(!detail.has(row.tile)) detail.set(row.tile,[]);
    detail.get(row.tile)!.push(row.host);
  }
  const cache=new WeakMap<Buildings, Map<number, FacadeRun>>();
  function resolve(table: Buildings,id: number,ring: number[]) {
    let runs=cache.get(table);
    if(!runs) cache.set(table,runs=new Map());
    if(runs.has(id)) return runs.get(id);
    const main=primary.owner(table,id,ring);
    if(!main) return null;
    const starts=new Map([[main.edges[0],main]]),byEdge=new Map(main.edges.map((k)=>[k,main]));
    for(const child of groups.get(id)?.list||[]) {
      const match=child.far.owner(table,id,ring);
      if(!match||match.width!==child.width||match.passage!==child.passage||
         match.edges.length!==child.edges.length||match.edges.some((k,i)=>byEdge.has(k)||child.edges[i]!==k)) continue;
      const narrow=!!table.arch.get(id)?.some(([k,,n])=>n&&match.edges.includes(k*2));
      if(narrow!==child.narrow) continue;
      const run={...match,facade:child.far,close:child.close};
      starts.set(run.edges[0],run);
      for(const k of run.edges) byEdge.set(k,run);
    }
    const result={...main,starts,byEdge,edges:[...byEdge.keys()]};
    runs.set(id,result);
    return result;
  }
  return {
    compact(t: number,mesh: TileMeshBuilder) {if(detail.has(t)&&mesh.vertexCount>64500) weld(mesh);},
    owner(table: Buildings,id: number,ring: number[],edge?: number) {
      if(!groups.has(id)) return primary.owner(table,id,ring,edge);
      const group=resolve(table,id,ring);
      return edge===undefined?group:group?.byEdge!.get(edge);
    },
    add:primary.add,
    append(t: number,table: Buildings,mesh: TileMeshBuilder,x: number,y: number) {
      // This opaque local mesh uses exactly the building vertex format
      // and the same material 9. Never touch its original prefix or any
      // map, collision, elevation, land-mask or road buffers.
      for(const id of detail.get(t)||[]) {
        const k=table.firstRing[id],ring=[];
        for(let j=table.ring[k];j<table.ring[k+1];j++) ring.push(table.pointX[j],table.pointY[j]);
        const group=resolve(table,id,ring);
        if(!group) continue;
        const {row,extra}=groups.get(id)!;
        for(const run of group.starts!.values()) {
          const part=run.close||extra;
          if(part) this.trim(part,mesh,x,y,row.height,run);
        }
      }
    },
    trim(part: BaseLayer,mesh: TileMeshBuilder,x: number,y: number,height: number,run: FacadeRun) {part.add(mesh,x,y,height,run);}
  };
})((function combined(rows: FacadeRow[],layer: MakeLayer,paint: PaintFacade) {
  const hosts=new Map<number, HostRow>();
  for(const row of rows) {
    const {host,house,minLod,special}=row;
    const limited=(h: FacadeHouse,w: number,y: number,p: PassageAt,emit: EmitFace)=>{
      const output=(points: number[][],c: number[],lod?: number)=>{if(lod!>=(row.roofLod??minLod)!) emit(points,c,lod);};
      return paint(special,h,w,y,p,output);
    };
    hosts.set(host,{...row,facade:layer([house],limited)});
  }
  function resolve(table: Buildings,r: HostRow,id: number,ring: number[],edge?: number) {
    if(id<table.firstInTile[r.tile] || id>=table.firstInTile[r.tile]+table.countInTile[r.tile] ||
       table.heightQuarters[id]/4!==r.height) return null;
    const match=r.facade.owner(table,id,ring,edge);
    if(!match || match.width!==r.width || match.passage!==r.passage) return null;
    if(r.narrow!=null) {
      const narrow=Boolean(table.arch.get(id)?.some(([k,,n])=>n&&match.edges.includes(2*k)));
      if(narrow!==r.narrow) return null;
    }
    return match;
  }
  function owner(table: Buildings,id: number,ring: number[],edge?: number) {
    const r=hosts.get(id);
    if(!r) return null;
    const match=resolve(table,r,id,ring,edge);
    if(!match) return null;
    if(r.partner!=null) {
      // Check the partner even when the lower wall is processed first.
      // If either geometry changed, both walls must fall back together.
      const other=hosts.get(r.partner), outer=[], k=table.firstRing[r.partner];
      for(let i=table.ring[k];i<table.ring[k+1];i++) outer.push(table.pointX[i],table.pointY[i]);
      if(!resolve(table,other!,r.partner,outer)) return null;
    }
    return {...match,facade:r.facade,covered:r.covered};
  }
  return {owner,add(mesh: TileMeshBuilder,x: number,y: number,height: number,run: FacadeRun){
    if(run.covered) return height;
    return run.facade!.add(mesh,x,y,height,run);
  }};
}),facadeLayer,(function painters(draw: DrawFacade,custom,street: DrawFacade,entry,west,study,north,east,harbour,written) {
  const drawWest=west(draw),drawHarbour=harbour(street);
  return (special: boolean | undefined,h: FacadeHouse,w: number,y: number,p,emit: EmitFace,compact=h.compact)=>{
    // On an overfull tile, move only the flat upper window surrounds of
    // generic templates to the near bin. Never remove the glass itself,
    // structural trim, door surrounds or any part of the ground floor.
    if(compact) {
      const output=emit,depth=h.street?.kind ? .085 : h.pattern==='entrance' ? .13 : .08;
      emit=(pts: number[][],c: number[],lod?: number)=>{
        const [a,b,,d]=pts;
        const frame=lod===1 && d && a[1]>h.y[1]*y && b[0]-a[0]<2.6 &&
          d[1]-a[1]>1 && pts.every((q: number[])=>q[2]===depth);
        output(pts,c,frame?0:lod);
      };
    }
    if(h.study12) return written(h,w,y,p,emit);
    if(h.avenueStudy) return study(h,w,y,p,emit);
    if(h.east) return east(h,w,y,p,emit);
    if(h.street?.north) return north(street,h,w,y,p,emit);
    if(h.street?.harbour) return drawHarbour(h,w,y,p,emit);
    if(h.street) return street(h,w,y,p,emit);
    if(h.entry) return entry(h,w,y,p,emit,h.entry);
    if(h.west) return drawWest(h,w,y,p,emit);
    return special?custom(draw,h,w,y,p,emit):draw(h,w,y,p,emit);
  };
})((function elevation(house: FacadeHouse, width: number, height: number, passage: PassageAt, emit: EmitFace) {
  const {pattern, surface, trim, wall, base, portal, crown} = house;
  const X=house.x.map((x: number)=>x*width), Y=house.y.map((y: number)=>y*height);
  const last=X.length-1, levels=Y.length-1;
  const at=(i: number)=>(X[Math.floor(i)]*(1-i%1)+X[Math.ceil(i)]*(i%1));
  const shade=(c: number[],k: number)=>c.map((x: number)=>Math.min(255,Math.round(x*k)));
  const dark=shade(trim,.54), light=shade(trim,1.08), iron=[53,53,52], wood=[91,61,49];
  const brick=surface==='brick', rust=surface==='rusticated';
  const face=(points: number[][],c: number[],lod=0)=>emit(points,c,lod);
  function rect(a: number,b: number,y: number,t: number,z: number,c: number[],lod=0) {
    if (b-a<.05 || t-y<.05) return;
    face([[a,y,z],[b,y,z],[b,t,z],[a,t,z]],c,lod);
  }
  // Projecting string courses, cornices and balcony slabs have real
  // undersides, including when viewed from right below the window.
  function shelf(a: number,b: number,y: number,t: number,d: number,c: number[],z=0,lod=0) {
    rect(a,b,y,t,d,c,lod);
    face([[a,t,d],[b,t,d],[b,t,z],[a,t,z]],light,lod);
    face([[a,y,z],[b,y,z],[b,y,d],[a,y,d]],dark,lod);
    for (const [x,front,back] of [[a,z,d],[b,d,z]])
      face([[x,y,front],[x,y,back],[x,t,back],[x,t,front]],c,lod);
  }
  function peak(x: number,y: number,r: number,h: number,z: number,c: number[],lod=1) {
    face([[x-r,y,z],[x+r,y,z],[x,y+h,z]],c,lod);
  }
  // A segmental moulding, optionally with a solid tympanum.
  function bow(x: number,y: number,r: number,h: number,z: number,c: number[],fill=false,lod=0) {
    const arc=(i: number,R: number,H: number)=>[x-R*Math.cos(i*Math.PI/10),y+H*Math.sin(i*Math.PI/10),z];
    for (let i=0;i<10;i++) {
      if (fill) face([[x,y,z],arc(i+1,r,h),arc(i,r,h)],c,lod);
      else face([arc(i,r-.14,h-.14),arc(i+1,r-.14,h-.14),arc(i+1,r,h),arc(i,r,h)],c,lod);
    }
  }
  function roundel(x: number,y: number,r: number,z: number) {
    const point=(i: number)=>[x+r*Math.cos(i*Math.PI/4),y+r*Math.sin(i*Math.PI/4),z];
    for (let i=1;i<7;i++) face([point(0),point(i),point(i+1)],trim);
    rect(x-r*.43,x+r*.43,y-r*.43,y+r*.43,z+.09,dark);
  }

  const gate=portal[1]==='gate';
  const center=passage??at(portal[0] as number);
  const radius=Math.min(gate?1.52:1.75,center-.22,width-center-.22);
  const left=center-radius, right=center+radius;
  const apex=Math.min(3.95,Y[1]-.12);
  const rise=portal[1]==='flat' ? 0 : portal[1]==='segment' ? .51 : 1.03;
  const spring=apex-rise;
  // The host collision opening is authoritative. Never paint across it.
  function ground(y: number,t: number,d: number,c: number[],lod=0) {
    rect(0,left,y,t,d,c,lod);
    rect(right,width,y,t,d,c,lod);
  }
  rect(0,width,Y[1],height,0,wall,2);
  ground(0,Y[1],0,base,2);
  rect(left,right,apex,Y[1],0,base,2);
  if (rise) {
    const arch=(i: number)=>[center-radius*Math.cos(i*Math.PI/10),spring+rise*Math.sin(i*Math.PI/10),0];
    for (let i=0;i<10;i++) {
      const a=arch(i),b=arch(i+1);
      const points=[a,b];
      if (i!==4) points.push([b[0],apex,0]);
      if (i!==5) points.push([a[0],apex,0]);
      face(points,base,1);
      face([[a[0],a[1],-.55],[b[0],b[1],-.55],b,a],dark,1);
    }
    bow(center,spring,radius+.16,rise+.16,.17,trim,false,1);
  } else rect(left-.15,right+.15,apex,apex+.16,.18,trim,1);
  for (const x of [left,right]) {
    const sign=x===left?-1:1;
    rect(Math.min(x,x+.2*sign),Math.max(x,x+.2*sign),0,spring,.18,trim,1);
    const f=sign===1 ? -.55 : .18, b=sign===1 ? .18 : -.55;
    face([[x,0,f],[x,0,b],[x,spring,b],[x,spring,f]],dark,1);
  }
  if (gate) {
    rect(left,right,0,apex,-.3,[44,47,45],2);
    for (let x=left+.15;x<right;x+=.21) rect(x,x+.07,0,spring,-.12,shade(trim,.62));
    rect(left,right,2.1,2.2,-.12,iron);
  }
  ground(0,.64,.09,shade(base,.71),1);
  if (rust || pattern==='knoll') {
    for(let y=.8;y<Y[1]-.25;y+=.42) ground(y,y+.065,.09,shade(base,.78));
    for(let y=Y[1]+.3;y<height-.4;y+=.46) rect(0,width,y,y+.06,.08,shade(wall,.89));
  }
  for(let j=1;j<levels;j++) {
    if (brick && j>1 && j!==levels-1 && pattern!=='gedike') continue;
    rect(0,width,Y[j]-.21,Y[j],.1,dark,1);
    rect(0,width,Y[j],Y[j]+(j===1 ? .2 : .1),.18,trim,1);
  }
  shelf(0,width,height-.36,height,.47,trim,0,1);
  rect(0,width,height-.55,height-.37,.15,dark,1);
  rect(0,width,height,height+.13,.45,[83,83,78],1);
  for(let k=.34;k<width-.18;k+=brick ? .65 : .91)
    rect(k-.09,k+.09,height-.57,height-.28,.29,light);
  const bayDepth=(i: number,j: number)=>house.bays?.includes(i) && j>=(pattern==='dolgopolov'?2:1)
    && !(j===levels-1 && pattern==='trambitsky') ? .82 : 0;
  const pitch=(i: number)=>Math.min(i?X[i]-X[i-1]:2*X[i],i<last?X[i+1]-X[i]:2*(width-X[i]));
  for (const i of house.bays||[]) {
    const x=X[i], r=Math.min(pitch(i)*.56, x-.06,width-x-.06);
    const y=Y[pattern==='dolgopolov'?2:1], t=pattern==='trambitsky'?Y[levels-1]:height;
    const inset=r*.65;
    rect(x-inset,x+inset,y,t,.82,trim,1);
    for (const s of [-1,1]) {
      const side=[[x+s*inset,y,.82],[x+s*r,y,0],[x+s*r,t,0],[x+s*inset,t,.82]];
      face(s===1?side:side.reverse(),shade(trim,.88),1);
    }
    shelf(x-r,x+r,y-.19,y+.08,.99,dark,0,1);
    shelf(x-r,x+r,t-.21,t,.99,trim,0,1);
  }

  const arcade=pattern==='vrevsky' || pattern==='geschwend';
  function windowPane(x: number,y: number,w: number,h: number,z: number,door: boolean,arch: boolean,frame: number[],j: number) {
    const a=x-w/2,b=x+w/2,t=y+h;
    const glass=door?wood:[46+j*4,55+j*6,63+j*7];
    const sill=door?0:.1;
    rect(a-.13,b+.13,y-sill,t+.12,z+.08,frame,1);
    rect(a,b,y,t,z+.16,glass,2);
    // Transoms catch the sky. A deep head and two projecting jambs
    // conceal the return where the opening meets the plaster.
    const cross=t-h*(pattern==='dolgopolov' ? .22 : door ? .23 : .32);
    if (!door) rect(a,b,cross,t-.16,z+.24,shade(glass,1.31));
    rect(a,b,t-.16,t,z+.24,shade(glass,.63));
    rect(x-.045,x+.045,y,t-.16,z+.33,door?dark:frame);
    rect(a,b,cross,cross+.09,z+.33,door?dark:frame);
    if (!door) rect(a-.2,b+.2,y-.13,y,z+.34,light);
    if (brick || pattern==='radus' || pattern==='krakau') {
      for (const [s,d,f] of [[a,.35,.08],[b,.08,.35]])
        face([[s,y,d+z],[s,y,f+z],[s,t,f+z],[s,t,d+z]],dark);
      rect(a-.13,a,y,t,z+.35,frame);
      rect(b,b+.13,y,t,z+.35,frame);
    }
    if (arch) {
      bow(x,t,w/2+.18,.58,z+.26,light,true,1);
      bow(x,t,w/2,.45,z+.37,glass,true,1);
    }
  }
  for(let j=0;j<levels;j++) {
    const dy=Y[j+1]-Y[j];
    for(let i=0;i<X.length;i++) {
      const x=X[i], z=bayDepth(i,j), p=pitch(i);
      if (!j && (arcade || Math.abs(center-x)<radius+Math.min(.78,p*.285)+.14)) continue;
      const isDoor=!j && house.doors?.includes(i);
      const balcony=house.balconies.some(([axis,f])=>axis===i && f===j);
      const double=house.double?.includes(i) && j>0;
      const wide=house.wide?.includes(i);
      const arch=pattern==='voevodsky' && j===1;
      const y=isDoor ? .12 : Y[j]+(balcony ? .14 : dy*(j ? .21 : .24));
      const t=Y[j]+dy*(j===levels-1 ? .78 : .8)-(arch ? .32 : 0);
      const w=Math.min(z?p*.56:p*.57,wide||z?2.16:1.55);
      const frame=pattern==='semenov' || pattern==='trambitsky' ? shade(trim,.48) :
        pattern==='dolgopolov' ? shade(trim,.64) : trim;
      if (pattern==='dolgopolov' && j>=2 && !z) {
        rect(x-w*.62,x+w*.62,Y[j],Y[j+1]-.12,.06,trim,1);
        rect(x-w*.6,x+w*.6,Y[j]+.1,Y[j]+.26,.17,dark);
      }
      if (pattern==='radus' && j>=2 && j<levels-1)
        bow(x,t+.06,p*.39,.69,z+.38,dark);
      if (double) {
        for(const s of [-1,1]) windowPane(x+p*.19*s,y,p*.29,t-y,z,false,arch,frame,j);
      } else windowPane(x,y,w,t-y,z,isDoor,arch,frame,j);
      if(j && !z) {
        if ((pattern==='knoll' && j===2 && i===3) ||
            (pattern==='gedike' && j===2 && double) ||
            (pattern==='orphanage' && Math.abs(i-10)<=1))
          peak(x,t+.1,double?1.55:w*.71,.46,.39,light);
        else if ((pattern==='krakau' && j===2 && Math.abs(i-3)<=1) ||
                 (pattern==='semenov' && j===1 && i===6))
          bow(x,t+.05,w*.77,.66,.42,dark);
        else if ((!brick && j===1) || (pattern==='gedike' && j===2))
          rect(x-w*.66,x+w*.66,t+.09,t+.22,.36,light);
        if(pattern==='zadler' && j===1) roundel(x,Y[j]+.49,.18,.28);
        if(pattern==='dolgopolov' && j===3) roundel(x,Y[j]+.23,.22,.33);
      }
    }
  }
  // The two street fronts with an arcade have a different ground rhythm.
  if (arcade) {
    const counts=pattern==='vrevsky'?[4,4]:[3,2];
    for(const [a,b,n] of [[0,left,counts[0]],[right,width,counts[1]]]) {
      const w=(b-a)/n;
      for(let i=0;i<n;i++) {
        const x=a+w*(i+.5);
        windowPane(x,.39,w*.72,Y[1]-1.59,.08,false,true,trim,0);
      }
    }
  }
  for(const [i,j,span=1] of house.balconies) {
    const x=at(i), y=Y[j]+.08, d=bayDepth(i,j)+1.08;
    const r=Math.min(1.34*span,x-.08,width-x-.08);
    shelf(x-r,x+r,y-.17,y,d,trim,0,1);
    rect(x-r,x+r,y+.87,y+.98,d,iron,1);
    rect(x-r,x+r,y+.19,y+.27,d,iron);
    for(const side of [-1,1]) {
      const a=x+side*r;
      const end=[[a,y+.87,d],[a,y+.87,0],[a,y+.98,0],[a,y+.98,d]];
      face(side===1?end:end.reverse(),iron);
    }
    for(let u=x-r+.06;u<x+r;u+=.24) rect(u,u+.075,y,y+.9,d,iron);
  }
  if(pattern==='knoll') for(const i of [2,3])
    roundel((X[i]+X[i+1])/2,(Y[3]+height)/2,.39,.2);
  if(pattern==='knoll') for(const side of [-1,1]) {
    const x=X[3]+side*1.72;
    rect(x-.17,x+.17,Y[1],Y[2],.24,dark,1);
    rect(x-.29,x+.29,Y[2]-.43,Y[2],.44,trim);
  }
  if(pattern==='vrevsky') {
    for (const i of [4.5,8.5]) rect(at(i)-.12,at(i)+.12,Y[1],height,.28,trim,1);
    for (let i=5;i<=8;i++) {
      const x=X[i];
      peak(x,height-.87,.88,.48,.34,light);
      rect(x-.72,x+.72,Y[1]+.28,Y[1]+.68,.22,dark);
    }
    for(const i of [2,11]) for(const j of [2,3])
      roundel(at(i+.5),Y[j]+.46,.36,.22);
  }
  if(pattern==='gedike' || pattern==='krakau') {
    const inset=pattern==='krakau' ? .27 : .22;
    for(const k of [.025,inset,1-inset,.975]) {
      const x=k*width;
      rect(x-.24,x+.24,Y[1],height-.32,.18,trim,1);
      for(let y=Y[1];y<height-.6;y+=.58) rect(x-.25,x+.25,y,y+.08,.25,dark);
    }
  }
  if(crown==='bow') {
    bow(center,Y[1]+.25,1.91,2.24,.49,trim,false,1);
    for(const i of [2.5,3.5]) {
      rect(at(i)-.29,at(i)+.29,Y[2]+.32,height-.69,.19,trim,1);
      roundel(at(i),Y[2]+2,.25,.3);
    }
    bow(width*.5,height,width*.25,2.44,.15,trim,true,2);
    bow(width*.5,height,width*.25,2.44,.29,dark,false,1);
    rect(width*.5-.7,width*.5+.7,height+.46,height+1.35,.27,iron,1);
  }
  if(crown==='attic') {
    for(const i of [0,6,12]) {
      const x=X[i],r=Math.min(i===6?2.25:1.53,x,width-x);
      rect(x-r,x+r,height,height+1.5,.52,wall,2);
      peak(x,height+1.5,r,.55,.52,wall,2);
      for(const k of [-1,0,1]) rect(x+k*.55-.18,x+k*.55+.18,height+.24,height+1.05,.64,dark,1);
    }
  }
  if(crown==='pediment'||crown==='paired'||crown==='gable') {
    const gable=crown==='gable';
    for (const i of crown==='paired'?[0,last]:[gable?3:10]) {
      const x=X[i], r=Math.min(gable?2.7:4.7,x,width-x), h=gable?4.05:r*.49;
      const front=crown==='paired'?1:.5;
      peak(x,height,r,h,front,trim,2);
      peak(x,height+.09,r*.79,h*.76,front+.11,wall,1);
      if (gable) for (const s of [-1,0,1]) roundel(x+s*.55,height+(s?1:1.6),.48,.76);
      if (crown==='pediment') rect(x-.27,x+.27,height+.34,height+.96,.71,dark);
    }
  }
  return height+(crown==='gable'?4.1:crown?2.6:.2);
}),(function variation(draw: DrawFacade,h: FacadeHouse,w: number,H: number,passage: PassageAt,emit: EmitFace) {
  const lab=h.pattern==='laboratory', pair=h.pattern==='makovkina';
  if(!lab && !pair && h.pattern!=='entrance') return draw(h,w,H,passage,emit);
  const split=pair?w*.44109:w, top=pair?h.lowHeight!:H;
  if(pair&&h.update)h.update(split,H,emit);else{const x=h.x.slice(0,pair?10:h.x.length).map((s: number)=>s*w);
  const y=pair?[0,h.y[1]*H,.751*top,top]:h.y.map((s: number)=>s*H);
  const wall=pair?[225,178,74]:h.wall;
  const base=pair?[156,122,67]:h.base;
  const trim=h.trim, glass=[60,73,81], shadow=trim.map((c: number)=>Math.round(c*.6));
  function rect(l: number,r: number,a: number,b: number,d: number,c: number[],lod=0) {
    if(r>l && b>a) emit([[l,a,d],[r,a,d],[r,b,d],[l,b,d]],c,lod);
  }
  rect(0,split,0,y[1],0,base,2);
  rect(0,split,y[1],top,0,wall,2);
  if(pair) {
    // Bridge the stepped eaves to the existing, taller host roof. This is
    // an inferred sheet-metal apron. Never overwrite the host roof mesh.
    emit([[0,top,0],[split,top,0],[split,H,-.5],[0,H,-.5]],[104,105,101],2);
  }
  if(h.surface==='rusticated' || lab) {
    for(let j=.73;j<y[1]-.28;j+=.4) rect(0,split,j,j+.06,.06,shadow);
  }
  for(const level of y.slice(1)) {
    const d=level===top ? .38 : .19;
    rect(0,split,level-.31,level-.21,.11,shadow,1);
    rect(0,split,level-.21,level,d,trim,1);
    emit([[0,level-.21,0],[split,level-.21,0],[split,level-.21,d],[0,level-.21,d]],shadow,1);
  }
  const last=x.length-1;
  for(let i=0;i<x.length;i++) {
    const u=x[i], pitch=Math.min(i?u-x[i-1]:u*2,i<last?x[i+1]-u:2*(split-u));
    const r=Math.min(pitch*.28,.83);
    for(let j=0;j<y.length-1;j++) {
      const door=!pair&&!j&&i===h.portal[0];
      const arch=lab&&!j;
      const dh=y[j+1]-y[j];
      const a=door ? .1 : y[j]+dh*.21, b=y[j]+dh*.77-(arch?r:0);
      const c=pair&&i===2?wall:door?[54,44,37]:glass;
      rect(u-r-.13,u+r+.13,a-.08,b+.1,.13,trim,1);
      rect(u-r,u+r,a,b,.21,c,2);
      if(arch) for(const [radius,depth,color] of [[r+.12,.18,trim],[r,.27,c]] as [number, number, number[]][]) {
        const edge=(k: number)=>[u+radius*Math.cos(k*Math.PI/8),b+radius*Math.sin(k*Math.PI/8),depth];
        for(let k=0;k<8;k++) emit([[u,b,depth],edge(k),edge(k+1)],color,1);
      }
      if(pair&&i===2) continue;
      const bar=arch?b-.08:a+(b-a)*.69;
      rect(u-r,u+r,bar,bar+.09,.31,trim);
      rect(u-.04,u+.04,a,b,.31,trim);
      if(!door) rect(u-r-.16,u+r+.16,a-.14,a,.29,trim);
      if(j===1) rect(u-r-.17,u+r+.17,b+.1,b+.23,.32,trim);
    }
  }
  }if(!pair) return H+.2;
  const right={...h,x:h.x.slice(10).map((s: number)=>(w*s-split)/(w-split)),pattern:'plain',
    portal:[0,'segment'],doors:[4],wide:[0,4,8],balconies:h.balconies.map(([i,j,s])=>[i-10,j,s])};
  return draw(right,w-split,H,passage!-split,(points: number[][],c: number[],lod?: number)=>
    emit(points.map(([u,v,z])=>[u+split,v,z]),c,lod));
}),(function streetElevation(house: FacadeHouse,width: number,height: number,passage: PassageAt,emit: EmitFace) {
  const {wall,base,trim,street:{kind,plaques,gate,narrow}}=house as FacadeHouse & {street: StreetStyle};
  const X=house.x.map((u: number)=>u*width), Y=house.y.map((v: number)=>v*height);
  const shade=(c: number[],k: number)=>c.map((v: number)=>Math.max(0,Math.min(255,Math.round(v*k))));
  const ink=[50,53,55], shadow=shade(base,.61), light=shade(trim,1.08);
  const rect=(a: number,b: number,y: number,t: number,z: number,c: number[],lod=0)=>{
    if(b-a>.004 && t-y>.004) emit([[a,y,z],[b,y,z],[b,t,z],[a,t,z]],c,lod);
  };
  function course(a: number,b: number,y: number,t: number,z: number,c: number[],lod=1) {
    if(b-a<.02) return;
    rect(a,b,y,t,z,c,lod);
    emit([[a,t,z],[b,t,z],[b,t,0],[a,t,0]],light,lod);
    emit([[a,y,0],[b,y,0],[b,y,z],[a,y,z]],shadow,lod);
    for(const [x,p,q] of [[a,0,z],[b,z,0]])
      emit([[x,y,p],[x,y,q],[x,t,q],[x,t,p]],c,lod);
  }

  // Match the opening in the original shader. Tangent chords circumscribe
  // the half ellipse, so the mesh cannot close a corner of the passage.
  const open=passage!=null, center=passage??(gate==null?null:gate*width);
  const radius=open?(narrow?1.2:1.8):1.5, rise=radius*.55;
  const apex=open?(narrow?3:3.9):Math.min(3.55,Y[1]-.3);
  const spring=apex-rise;
  const band=(y: number,t: number,z: number,c: number[],lod: number)=>{
    if(center==null) rect(0,width,y,t,z,c,lod);
    else {
      rect(0,center-radius,y,t,z,c,lod);
      rect(center+radius,width,y,t,z,c,lod);
    }
  };
  rect(0,width,Y[1],height,0,wall,2);
  band(0,Y[1],0,base,2);
  band(.02,.53,.055,shadow,1);
  band(.52,.63,.1,base,1);
  if(house.surface==='brick') {
    // Restrict course shading to the one explicitly tagged brick front.
    for(let y=.74;y<height-.4;y+=.16) {
      if(y<Y[1]) band(y,y+.014,.021,shade(base,.86),0);
      else rect(0,width,y,y+.014,.021,shade(wall,.89));
    }
  }
  if(center!=null) {
    const n=10, a=Math.PI/n, scale=1/Math.cos(a/2);
    const arc=(i: number,offset: number,z: number)=>{
      const t=(i-.5)*a;
      return [center-(radius+offset)*Math.cos(t)*scale,spring+(rise+offset)*Math.sin(t)*scale,z];
    };
    for(let i=1;i<n;i++) {
      const p=arc(i,0,0), q=arc(i+1,0,0);
      emit([p,q,[q[0],Y[1],0],[p[0],Y[1],0]],base,2);
      emit([arc(i,0,.13),arc(i+1,0,.13),arc(i+1,.15,.13),arc(i,.15,.13)],trim,1);
      emit([arc(i,0,-.26),arc(i+1,0,-.26),arc(i+1,0,.13),arc(i,0,.13)],shadow,1);
    }
    const foot=spring+rise*Math.tan(a/2);
    for(const sign of [-1,1]) {
      const x=center+sign*radius;
      const span=Math.min(.15,sign<0?x:width-x);
      const left=Math.min(x,x+sign*span),right=Math.max(x,x+sign*span);
      rect(left,right,0,foot,.13,trim,1);
      const [p,q]=sign===1?[-.26,.13]:[.13,-.26];
      emit([[x,0,p],[x,0,q],[x,foot,q],[x,foot,p]],shadow,1);
    }
    if(!open) {
      rect(center-radius,center+radius,0,apex+.01,-.2,ink,2);
      for(let j=-6;j<=6;j++) {
        const x=center+j*.21;
        rect(x-.031,x+.031,0,spring,-.09,shade(base,.8));
      }
      for(const y of [.5,spring-.3])
        rect(center-radius,center+radius,y,y+.09,-.08,shadow);
    }
  }

  // Openings on unmeasured floors use the game's rhythm between fixed
  // survey landmarks. The main, stair and shop doors stay distinct.
  for(let j=0;j<Y.length-1;j++) {
    const dy=Y[j+1]-Y[j];
    if(j) {
      rect(0,width,Y[j]-.17,Y[j]-.08,.08,shadow,1);
      if(j===1) course(0,width,Y[j]-.08,Y[j]+.06,.19,trim);
      else rect(0,width,Y[j]-.08,Y[j]+.04,.12,trim,1);
    }
    for(const [i,x] of X.entries()) {
      const type=j?null:kind![i];
      const pitch=Math.min(x-(X[i-1]??-x),(X[i+1]??2*width)-x);
      const shop=type==='shop',stair=type==='staircase',main=type==='main';
      const margin=!j&&center!=null?Math.abs(center-x)-radius-.21:Infinity;
      const r=Math.min(pitch*(shop ? .38 : .30),shop?1.23:main ? .93 : .79,margin-.12);
      if(r<.28) continue;
      const a=x-r,b=x+r,s=type ? .07 : Y[j]+.225*dy,t=Y[j]+.77*dy;
      const c=type?(shop?[53,79,88]:stair?[78,66,55]:[89,68,56]):[49+j*3,62+j*4,71+j*5];
      const frame=type?trim:shade(trim,.94);
      rect(a-.11,b+.11,Math.max(0,s-.11),t+.11,.085,frame,1);
      rect(a,b,s,t,.155,c,2);
      const h=t-(t-s)*(type ? .22 : .29);
      rect(a,b,h,t-.07,.19,shade(shop||type?[69,90,98]:c,1.28));
      rect(a,b,h-.04,h+.04,.25,frame);
      rect(x-.038,x+.038,s,h-.04,.25,frame);
      if(type) {
        const inner=shop?[89,119,124]:shade(c,.75);
        for(const [u,z,d] of [[a,.31,.155],[b,.155,.31]]) {
          emit([[u,s,z],[u,s,d],[u,t,d],[u,t,z]],shadow,0);
          const v=u===a?u-.105:u+.105;
          rect(Math.min(u,v),Math.max(u,v),s,t,.31,trim);
        }
        for(const [l,u] of [[a+.105,x-.1],[x+.1,b-.105]]) {
          rect(l,u,s+.22,h-.13,.208,inner,1);
          if(!shop) rect(l+.03,u-.03,s+.29,s+.73,.235,shade(c,1.15));
        }
        rect(x+.07,x+.124,s+.87,s+1.23,.29,[198,171,118]);
        course(a-.1,b+.1,.01,.085,.29,shadow,1);
        course(a-.12,b+.12,t+.09,t+(main ? .29 : .21),main ? .34 : .24,frame,1);
      } else {
        rect(a-.145,b+.145,s-.12,s-.02,.27,light);
      }
    }
  }
  // Plaques have no inscription. Only the location is mapped.
  for(const u of plaques) {
    const x=u*width, r=Math.min(.36,x-.02,width-x-.02), y=Y[1]*.83;
    rect(x-r,x+r,y,y+.36,.26,ink,1);
    rect(x-r+.035,x+r-.035,y+.035,y+.325,.29,[159,143,111]);
  }
  course(0,width,height-.28,height,.39,trim,1);
  rect(0,width,height-.43,height-.28,.14,shadow,1);
  return height;
}),(function entryElevation(h: FacadeHouse,w: number,height: number,passage: PassageAt,emit: EmitFace,types: Record<string, string>) {
  if(passage!=null) throw Error('Entry template cannot cover a passage');
  const {wall,trim,base}=h;
  const shade=(c: number[],k: number)=>c.map((v: number)=>Math.min(255,Math.round(v*k)));
  const shadow=shade(base,.73), light=shade(trim,1.05), iron=[53,60,65];
  function rect(a: number,b: number,y: number,t: number,z: number,c: number[],lod: number) {
    if(b>a&&t>y) emit([[a,y,z],[b,y,z],[b,t,z],[a,t,z]],c,lod);
  }
  function sill(a: number,b: number,y: number,t: number,z: number,c: number[],lod: number) {
    rect(a,b,y,t,z,c,lod);
    emit([[a,y,0],[b,y,0],[b,y,z],[a,y,z]],shadow,lod);
    emit([[a,t,z],[b,t,z],[b,t,0],[a,t,0]],light,lod);
  }
  const X=h.x.map((x: number)=>w*x),Y=h.y.map((y: number)=>height*y);
  rect(0,w,0,Y[1],0,base,2);
  rect(0,w,Y[1],height,0,wall,2);
  rect(0,w,0,.49,.08,shadow,1);
  sill(0,w,Y[1]-.11,Y[1]+.09,.21,trim,1);
  for(let j=2;j<Y.length-1;j++) {
    rect(0,w,Y[j]-.12,Y[j],.1,shade(wall,.88),1);
    rect(0,w,Y[j],Y[j]+.09,.17,trim,1);
  }
  rect(0,w,height-.51,height-.29,.15,shadow,1);
  sill(0,w,height-.29,height,.4,trim,1);
  for(let i=0;i<X.length;i++) {
    const x=X[i], pitch=Math.min(i?x-X[i-1]:2*x,i<X.length-1?X[i+1]-x:2*(w-x));
    for(let j=0;j<Y.length-1;j++) {
      const door=!j&&types[i], shop=door==='shop', main=door==='main'||door==='staircase';
      const floor=Y[j+1]-Y[j];
      const y=door ? .06 : Y[j]+.215*floor;
      const t=Y[j]+Math.min(.78*floor,floor-(j===Y.length-2 ? .7 : .35));
      const r=Math.min(pitch*(door ? .315 : .26),main ? 1.01 : shop ? .97 : door ? .73 : .79);
      const a=x-r,b=x+r;
      const frame=main?light:trim;
      const pane=door&&!shop?[83,62,49]:[51+j*3,67+j*4,78+j*5];
      rect(a-.13,b+.13,door?0:y-.1,t+.13,.13,frame,1);
      rect(a,b,y,t,.21,pane,2);
      const bar=t-(t-y)*(door ? .225 : .31);
      rect(a,b,bar,t-.1,.26,door?iron:shade(pane,1.26),0);
      rect(a,b,t-.1,t,.26,shade(pane,.67),0);
      rect(x-.041,x+.041,y,bar,.33,door?iron:frame,0);
      rect(a,b,bar-.035,bar+.055,.33,door?iron:frame,0);
      if(!door) {
        rect(a-.18,b+.18,y-.13,y,.3,light,0);
      } else {
        rect(a,b,.055,.2,.3,iron,0);
        if(main) {
          sill(a-.24,b+.24,t+.13,t+.27,.37,trim,1);
          for(const d of [a,b]) {
            const z=d===a ? .32 : .21;
            emit([[d,y,z],[d,y,.53-z],[d,t,.53-z],[d,t,z]],shadow,1);
          }
        }
      }
    }
  }
  return height;
}),(function makeDraw(pilot: DrawFacade) {
  return function drawWest(h: FacadeHouse,w: number,hgt: number,passage: PassageAt,emit: EmitFace) {
    if (!h.west || h.west==='kamskaya') return pilot(h,w,hgt,passage,emit);
    const school=h.west==='school', frank=h.west==='frank', kollan=h.west==='kollan';
    const corner=h.west==='borhovCorner', brick=h.west==='borhov';
    const university=h.west==='university',demidov=h.west==='demidov';
    const {wall,trim,base}=h,glass=[50,62,73],wood=[92,68,53],iron=[84,83,77];
    const scale=(c: number[],k: number)=>c.map((v: number)=>Math.min(255,Math.round(v*k)));
    const shadow=scale(trim,.57),dark=scale(base,.74),light=scale(trim,1.08);
    const X=h.x.map((x: number)=>x*w),Y=h.y.map((y: number)=>y*hgt),last=X.length-1,levels=Y.length-1;
    const rect=(a: number,b: number,y: number,t: number,z: number,c: number[],lod=0)=>{
      if(b-a>.025 && t-y>.025) emit([[a,y,z],[b,y,z],[b,t,z],[a,t,z]],c,lod);
    };
    function shelf(a: number,b: number,y: number,t: number,z: number,c: number[],lod=1) {
      rect(a,b,y,t,z,c,lod);
      emit([[a,y,0],[b,y,0],[b,y,z],[a,y,z]],shadow,lod);
      emit([[a,t,z],[b,t,z],[b,t,0],[a,t,0]],light,lod);
    }
    function fan(x: number,y: number,r: number,rise: number,z: number,c: number[],lod=1,steps=6) {
      const arc=(k: number)=>[x-r*Math.cos(Math.PI*k/steps),y+rise*Math.sin(Math.PI*k/steps),z];
      for(let k=0;k<steps;k++) emit([[x,y,z],arc(k+1),arc(k)],c,lod);
    }
    const p=passage??0,opening=passage!=null;
    const radius=opening?Math.min(1.75,p-.22,w-p-.22):0;
    const l=p-radius,r=p+radius;
    const ground=(y: number,t: number,z: number,c: number[],lod: number)=>{
      if(opening) rect(0,l,y,t,z,c,lod);
      rect(r,w,y,t,z,c,lod);
    };
    ground(0,Y[1],0,base,2);
    ground(0,kollan?1.8:.61,.075,kollan?[131,131,127]:dark,1);
    rect(0,w,Y[1],hgt,0,wall,2);
    if(opening) {
      const apex=Math.min(3.95,Y[1]-.12),spring=apex-(school||demidov?.92:0);
      const reveal=brick?[235,224,210]:dark;
      rect(l,r,apex,Y[1],0,base,2);
      for(const x of [l,r]) {
        const [a,b]=x===l?[.16,-.54]:[-.54,.16];
        emit([[x,0,a],[x,0,b],[x,spring,b],[x,spring,a]],reveal,1);
      }
      if(school||demidov) {
        const arc=(k: number)=>[p-radius*Math.cos(Math.PI*k/8),spring+.92*Math.sin(Math.PI*k/8),0];
        for(let k=0;k<8;k++) {
          const a=arc(k),b=arc(k+1),pts=[a,b];
          if (k!==3) pts.push([b[0],apex,0]);
          if (k!==4) pts.push([a[0],apex,0]);
          emit(pts,base,2);
          emit([[a[0],a[1],-.54],[b[0],b[1],-.54],b,a],reveal,1);
        }
      } else {
        emit([[l,apex,-.54],[r,apex,-.54],[r,apex,0],[l,apex,0]],reveal,1);
        rect(l-.14,r+.14,apex,apex+.16,.17,trim,1);
      }
      rect(l-.16,l,0,spring,.16,trim,1);
      rect(r,r+.16,0,spring,.16,trim,1);
    }
    if (frank||school||demidov) {
      for(let y=.8;y<Y[1]-.14;y+=.42) ground(y,y+.055,.085,dark,0);
      if(frank) for(let y=Y[1]+.3;y<Y[2]-.25;y+=.42) rect(0,w,y,y+.06,.08,scale(wall,.8));
    }
    for (let j=1;j<levels;j++) {
      if(j!==1 && !(university||(frank&&j===2)||((demidov||school)&&j===4))) continue;
      rect(0,w,Y[j]-.18,Y[j],.1,shadow,1);
      rect(0,w,Y[j],Y[j]+.15,.18,trim,1);
    }
    if (corner) rect(0,w,hgt-.93,hgt-.29,.12,[81,125,105],2);
    if (demidov) rect(0,w,Y[4],hgt-.64,.067,[128,62,69],2);
    if (university) {
      const x=X[1];
      shelf(x-1.21,x+1.21,.835*Y[1],.835*Y[1]+.14,1.08,iron);
      for (let u=.3;u<w-.2;u+=.52) rect(u-.08,u+.08,hgt-.54,hgt-.29,.27,light);
    }
    shelf(0,w,hgt-.3,hgt,h.inset ? .26 : .41,trim);
    rect(0,w,hgt,hgt+.1,h.inset ? .29 : .44,iron,1);
    if (school) {
      for (const [i,j] of [[4,4],[8,10],[14,14]]) {
        for(const x of [X[i]-1.4,X[j]+1.4]) {
          rect(x-.2,x+.2,Y[2],Y[4]-.14,.19,trim,1);
          shelf(x-.29,x+.29,Y[4]-.42,Y[4]-.2,.28,light,0);
        }
      }
    }
    const pitch=(i: number)=>Math.min(i?X[i]-X[i-1]:X[i]*2,i===last?(w-X[i])*2:X[i+1]-X[i]);
    const depth=Array.from({length:levels},()=>X.map(()=>0));
    function bay(a: number,b: number,j: number,k: number,curve=false) {
      const left=Math.max(0,X[a]-pitch(a)*.5),right=Math.min(w,X[b]+pitch(b)*.5);
      const y=Y[j],t=Y[k],d=.8;
      const side=Math.min((right-left)*.21,.66);
      rect(left+side,right-side,y,t,d,trim,2);
      for(const sign of [-1,1]) {
        const edge=sign===1?right:left;
        const pts=curve?[[edge,0],[edge-sign*side*.32,d*.56],[edge-sign*side,d]]:
          [[edge,0],[edge-sign*side,d]];
        for(let s=1;s<pts.length;s++) {
          const [u,z]=pts[s-1],[v,q]=pts[s];
          const vertices=[[u,y,z],[v,y,q],[v,t,q],[u,t,z]];
          emit(sign===1?vertices.reverse():vertices,scale(trim,.86),2);
        }
      }
      for(let f=j;f<k;f++) for(let i=a;i<=b;i++) depth[f][i]=d;
      shelf(left,right,y-.19,y+.04,d+.12,trim);
      shelf(left,right,t-.18,t,d+.12,iron);
    }
    if(frank) {bay(0,0,2,5);bay(last,last,2,5);}
    if(kollan) {bay(2,2,2,4,true);bay(12,12,2,4,true);bay(6,8,1,3);}
    if(demidov) {
      bay(2,2,1,6,true);
      bay(9,9,2,5);
      shelf(X[9]-1.4,X[9]+1.4,Y[5]-.08,Y[5]+.05,1,trim);
      rect(X[9]-1.4,X[9]+1.4,Y[5],Y[5]+.91,1,trim,1);
      for(const i of [2,9]) {
        rect(X[i]-1.5,X[i]+1.5,hgt,hgt+1.54,.41,wall,2);
        rect(X[i]-.86,X[i]+.86,hgt+.14,hgt+1.27,.53,glass,2);
        shelf(X[i]-1.58,X[i]+1.58,hgt+1.39,hgt+1.59,.66,trim);
      }
    }
    for(let j=0;j<levels;j++) for(let i=0;i<X.length;i++) {
      const x=X[i],z=depth[j][i],s=pitch(i);
      const door=!j&&h.doors.includes(i);
      const d=Math.min(s*.27,z?.65:corner&&!j?1.12:.79);
      if(!j&&opening&&Math.abs(x-p)<radius+d+.2) continue;
      const dy=Y[j+1]-Y[j];
      const arch=school&&(!j||((i===4||i===14)&&j===1));
      const y=door?.1:Y[j]+dy*(j?.215:.245);
      const top=Y[j]+dy*(j===levels-1?.755:.79)-(arch?.37:0);
      const a=x-d,b=x+d,frame=brick||frank?wood:trim;
      rect(a-.105,b+.105,door?0:y-.09,top+.11,z+.11,frame,1);
      rect(a,b,y,top,z+.17,door?wood:glass,2);
      if(arch) {
        fan(x,top,d+.1,.56,z+.14,frame,1);
        fan(x,top,d,.44,z+.2,door?wood:glass,1);
      }
      if(kollan&&!j&&!door) fan(x,top,d,.36,z+.22,glass,1,2);
      const bar=top-(top-y)*.29;
      if(!door) {
        rect(a,b,bar,top-.08,z+.21,scale(glass,1.32));
        rect(a-.14,b+.14,y-.135,y,z+.27,light);
      }
      rect(x-.042,x+.042,y,top,z+.28,frame);
      rect(a,b,bar,bar+.079,z+.29,frame);
      if(frank && j===2) rect(a-.15,b+.15,top+.11,top+.24,z+.32,light);
      if(brick && j===2 && i<last) rect(x+s*.46,x+s*.54,Y[j],Y[j+1],.1,base,1);
    }
    if (frank) for (const [x,d] of [[X[0],1.3],[w/2,4.3],[X[last],1.3]]) {
      const r=Math.min(d,x,w-x);
      rect(x-r,x+r,hgt,hgt+1.23,.26,wall,2);
      shelf(x-r,x+r,hgt+1.12,hgt+1.32,.46,trim);
    }
    if(school) for (const i of [4,9,14]) {
      const x=X[i],r=i===9?5.1:2.55,rise=i===9?2.45:1.75;
      fan(x,hgt,r,rise,.29,trim,2,2);
      fan(x,hgt+.06,r*.86,rise*.82,.36,wall,1,2);
      if(i===9) fan(x,hgt+.12,.87,.8,.47,glass);
      else {
        const point=(k: number)=>[x+.35*Math.cos(k*Math.PI/4),hgt+.59+.35*Math.sin(k*Math.PI/4),.46];
        for(let k=1;k<7;k++) emit([point(0),point(k),point(k+1)],glass,1);
      }
    }
    return hgt+(school?2.45:frank?1.32:demidov?1.59:.1);
  };
}),(function avenue(h: FacadeHouse,w: number,H: number,passage: PassageAt,emit: EmitFace) {
  const ornate=h.pattern==='wunderlich';
  const {wall,trim,base}=h, dark=trim.map((v: number)=>Math.round(v*.61)),iron=[62,55,49];
  const Y=h.y.map((t: number)=>t*H);
  // Correct lateral perspective drift at the tall through-opening.
  const pivot=h.x[5];
  const X=h.x.map((t: number)=>!ornate?w*t:t<=pivot?passage!*t/pivot:passage!+(w-passage!)*(t-pivot)/(1-pivot));
  const l=passage!-1.8,r=passage!+1.8;
  const apex=ornate?Y[2]-.82:Math.max(Y[1]-.91,3.98);
  const rect=(a: number,b: number,y: number,t: number,z: number,c: number[],lod=0)=>{
    if(a<b && y<t) emit([[a,y,z],[b,y,z],[b,t,z],[a,t,z]],c,lod);
  };
  function band(y: number,t: number,z: number,c: number[],lod: number) {
    if(y>=apex) return rect(0,w,y,t,z,c,lod);
    rect(0,l,y,t,z,c,lod);
    rect(r,w,y,t,z,c,lod);
    if(t>apex) rect(l,r,apex,t,z,c,lod);
  }
  function slab(a: number,b: number,y: number,t: number,z: number,c: number[]) {
    rect(a,b,y,t,z,c,1);
    emit([[a,y,0],[b,y,0],[b,y,z],[a,y,z]],dark,1);
    emit([[a,t,z],[b,t,z],[b,t,0],[a,t,0]],trim,1);
    for(const [x,p,q] of [[a,0,z],[b,z,0]]) emit([[x,y,p],[x,y,q],[x,t,q],[x,t,p]],c,1);
  }
  band(0,Y[1],0,base,2);
  band(Y[1],H,0,wall,2);
  band(.04,.44,.07,dark,1);
  if(ornate) for(let y=.74;y<Y[2]-.44;y+=.38) band(y,y+.048,.06,dark,0);
  for(let j=1;j<Y.length-1;j++) {
    if(!ornate && j!==1 && j!==3) continue;
    band(Y[j]-.16,Y[j]-.08,.11,dark,1);
    band(Y[j]-.08,Y[j]+.06,.18,trim,1);
  }
  slab(0,w,H-.21,H,.42,trim);
  rect(0,w,H-.34,H-.22,.13,dark,1);
  for(const [x,p,q] of [[l,.16,-.45],[r,-.45,.16]]) {
    emit([[x,0,p],[x,0,q],[x,apex,q],[x,apex,p]],dark,1);
    const a=x===l?x-.15:x;
    rect(a,a+.15,0,apex,.16,base,1);
  }
  emit([[l,apex,-.45],[r,apex,-.45],[r,apex,.16],[l,apex,.16]],dark,1);
  rect(l-.15,r+.15,apex,apex+.13,.16,base,1);
  if(ornate) {
    // Radial joints in the flat lintel below the middle balcony.
    for(let i=-5;i<=5;i++) {
      const x=passage!+i*.29, s=passage!+i*.38;
      rect(x-.02,x+.02,apex+.015,apex+.12,.21,dark);
      emit([[x-.02,apex+.12,.21],[x+.02,apex+.12,.21],
        [s+.02,Y[2]-.21,.21],[s-.02,Y[2]-.21,.21]],dark,0);
    }
  }
  function pane(x: number,a: number,b: number,radius: number,arch: boolean,door: boolean) {
    const glass=door?[69,58,50]:[55,68,77];
    const t=b-(arch?radius*.82:0);
    rect(x-radius-.106,x+radius+.106,a-.07,t+.07,.11,trim,1);
    rect(x-radius,x+radius,a,t,.19,glass,2);
    if(arch) for(const [rad,z,c] of [[radius+.115,.18,trim],[radius,.24,glass]] as [number, number, number[]][]) {
      const p=(i: number)=>[x+rad*Math.cos(i*Math.PI/8),t+rad*.82*Math.sin(i*Math.PI/8),z];
      for(let i=0;i<8;i++) emit([[x,t,z],p(i),p(i+1)],c,1);
    }
    const bar=arch?t-.075:t-(t-a)*.29;
    rect(x-radius,x+radius,bar,bar+.075,.29,trim);
    rect(x-.037,x+.037,a,bar,.29,trim);
    if(!door) rect(x-radius-.13,x+radius+.13,a-.105,a,.31,trim);
    else rect(x+.08,x+.15,a+.8,a+1.05,.32,[171,147,97]);
  }
  for(const [i,x] of X.entries()) {
    const pitch=Math.min(x-(X[i-1]??-x),(X[i+1]??2*w-x)-x);
    const flank=i===0||i===X.length-1;
    for(let j=0;j<Y.length-1;j++) {
      const clearance=Y[j]<apex?Math.abs(x-passage!)-1.8-.22:Infinity;
      const radius=Math.min(.29*pitch,ornate && (flank||i===5)?1.05:.79,clearance);
      if(radius<.34) continue;
      const door=!j&&h.doors.includes(i), balcony=h.balconies.some(([a,b])=>i===a&&j===b);
      const dh=Y[j+1]-Y[j];
      const y=Y[j]+(door ? .1 : balcony ? .14 : dh*.215),top=Y[j]+dh*.75;
      const arch=ornate && ((flank && j<3)||(i===5&&j===2));
      if(ornate && i===5 && j===3) {
        for(const d of [-1,1]) pane(x+d*.52,y,top,.33,false,false);
      } else pane(x,y,top,radius,arch,door);
      if(ornate&&j===3) rect(x-.13,x+.13,top+.09,top+.23,.22,trim);
      if(!ornate&&j===1&&i>=1&&i<=3) slab(x-radius-.21,x+radius+.21,top+.07,top+.22,.36,trim);
    }
  }
  for(const [index,floor,scale=1] of h.balconies) {
    const x=X[index],y=Y[floor]+.04,d=1.02;
    const radius=Math.min(x-.1,w-x-.1,1.3*scale);
    slab(x-radius,x+radius,y-.19,y,d,trim);
    rect(x-radius,x+radius,y+.86,y+.95,d,iron,1);
    rect(x-radius,x+radius,y+.14,y+.2,d,iron);
    for(let s=x-radius;s<x+radius-.04;s+=.185) rect(s,s+.047,y,y+.86,d,iron);
    for(const [u,a,b] of [[x-radius,0,d],[x+radius,d,0]]) {
      emit([[u,y+.86,a],[u,y+.86,b],[u,y+.95,b],[u,y+.95,a]],iron,1);
    }
  }
  return H+.1;
}),(function renderStreet(street: DrawFacade,h: FacadeHouse,w: number,H: number,passage: PassageAt,emit: EmitFace) {
  if(!h.street?.north) return street(h,w,H,passage,emit);
  const {pattern,wall,trim,base}=h;
  const X=h.x.map((u: number)=>u*w), Y=h.y.map((v: number)=>v*H), C=w/2;
  const ink=[49,54,55], glass=[54,73,82], ice=[90,116,124], wood=[98,69,55];
  const shade=(c: number[],k: number)=>c.map((x: number)=>Math.min(255,Math.round(k*x)));
  const shadow=shade(base,.74), cap=shade(trim,1.08);
  const rect=(a: number,b: number,y: number,t: number,z: number,c: number[],lod=0)=>{
    if(a+.018<b&&y+.018<t) emit([[a,y,z],[b,y,z],[b,t,z],[a,t,z]],c,lod);
  };
  function shelf(a: number,b: number,y: number,t: number,z: number,c: number[],lod=1,d=0) {
    rect(a,b,y,t,z,c,lod);
    emit([[a,t,z],[b,t,z],[b,t,d],[a,t,d]],cap,lod);
    emit([[a,y,d],[b,y,d],[b,y,z],[a,y,z]],shadow,lod);
    for(const [x,p,q] of [[a,d,z],[b,z,d]])
      emit([[x,y,p],[x,y,q],[x,t,q],[x,t,p]],c,lod);
  }
  function disk(x: number,y: number,r: number,dy: number,z: number,c: number[],lod=1,full=false) {
    const point=(i: number)=>[x+r*Math.cos(i*Math.PI/8),y+dy*Math.sin(i*Math.PI/8),z];
    for(let i=0;i<(full?16:8);i++) emit([[x,y,z],point(i),point(i+1)],c,lod);
  }
  function gable(x: number,r: number,y: number,t: number,z: number,c: number[],lod=2) {
    emit([[x-r,y,z],[x+r,y,z],[x,t,z]],c,lod);
    emit([[x-r,y,z+.03],[x,t,z+.03],[x,t+.15,z+.03],[x-r,y+.15,z+.03]],cap,1);
    emit([[x,t,z+.03],[x+r,y,z+.03],[x+r,y+.15,z+.03],[x,t+.15,z+.03]],cap,1);
  }
  function pane(x: number,r: number,y: number,t: number,z=0,arc=0,frame=trim,bars=wood) {
    const spring=t-arc;
    rect(x-r-.12,x+r+.12,y-.12,spring+(arc?0:.12),z+.11,frame,1);
    rect(x-r,x+r,y,spring,z+.2,glass,2);
    if(arc) {
      disk(x,spring,r+.12,arc+.12,z+.11,frame);
      disk(x,spring,r,arc,z+.2,ice,2);
    } else rect(x-r,x+r,t-.54,t,z+.27,ice);
    const bar=arc?spring:t-.54;
    rect(x-r,x+r,bar-.055,bar+.055,z+.36,bars,1);
    rect(x-.05,x+.05,y,bar-.055,z+.36,bars,1);
    rect(x-r-.18,x+r+.18,y-.16,y-.06,z+.33,cap,1);
  }
  // Procedural ceramic rosette. Use a single diamond silhouette at distance.
  function tile(x: number,y: number,r: number,poppy: boolean,z: number) {
    const bg=poppy?[37,116,113]:[42,107,92], petal=poppy?[179,64,70]:[229,164,58];
    rect(x-r,x+r,y-r*.64,y+r*.64,z,bg,2);
    rect(x-r*.88,x+r*.88,y-r*.5,y+r*.5,z+.075,poppy?[66,145,144]:[88,143,129],1);
    const n=poppy?5:8;
    const ring=(i: number,s: number)=>[x+r*s*Math.cos(i*2*Math.PI/n),y+r*s*Math.sin(i*2*Math.PI/n),z+.15];
    for(let i=0;i<n;i++) emit([[x,y,z+.15],ring(i-.48,.26),ring(i,.55),ring(i+.48,.26)],petal,1);
    rect(x-r*.15,x+r*.15,y-r*.15,y+r*.15,z+.22,poppy?ink:wood);
    for(const sign of [-1,1]) {
      const u=x+sign*.65*r;
      emit([[u-.18*r,y-.32*r,z+.16],[u,y-.34*r,z+.16],[u+.18*r,y+.32*r,z+.16],[u,y+.18*r,z+.16]],[160,180,99],0);
    }
  }

  if(pattern==='kudryavtsev') {
    // Use the common shader-matched arch and mapped door up to the belt.
    const granite=[139,89,80], ash=[163,149,137], grey=[172,169,160];
    street({...h,base:ash,trim:granite},w,H,passage,(pts: number[][],c: number[],lod?: number)=>{
      if(pts.some((p: number[])=>p[1]<Y[1]-.18)&&pts.every((p: number[])=>p[1]<=Y[1])) emit(pts,c,lod);
    });
    const door=X[h.doors[0]];
    const piers=[[0,door-1.08],[door+1.08,passage!-2],[passage!+2,w]];
    for(const [a,b] of piers) {
      rect(a,b,0,.54,.19,granite,1);
      for(let y=.71;y<Y[1]-.35;y+=.48) rect(a,b,y,y+.056,.065,shadow,1);
    }
    rect(0,w,Y[1],H,0,wall,2);
    shelf(0,w,Y[1]-.19,Y[1]+.09,.36,grey);
    for(let y=Y[1]+.23;y<H-.5;y+=.21) rect(0,w,y,y+.024,.06,shade(wall,.89));
    const top=Y[5];
    for(const i of [1,8]) {
      const u=(X[i]+X[i+1])/2,r=(X[i+1]-X[i])*.81;
      const a=u-r,b=u+r,y=Y[1]+.09,d=1.02;
      for(const [l,f,q,g] of [[a,0,a+.66,d],[a+.66,d,b-.66,d],[b-.66,d,b,0]]) {
        emit([[l,y,f],[q,y,g],[q,top,g],[l,top,f]],f===g?wall:shade(wall,.85),2);
      }
      emit([[a,y,0],[b,y,0],[b-.66,y,d],[a+.66,y,d]],shadow,2);
      for(let j=1;j<=4;j++) {
        const lo=Y[j]+.64,hi=Y[j+1]-.69;
        for(const offset of [-.79,0,.79]) pane(u+offset,.24,lo,hi,d,0,grey,ink);
        rect(a+.67,b-.67,Y[j]+.17,Y[j]+.32,d+.18,[33,119,108],1);
      }
      shelf(a+.29,b-.29,top-.17,top+.07,1.34,grey,2);
      const left=a+.34,right=b-.34;
      rect(left,right,top+.91,top+1.03,1.31,ink,2);
      for(let k=0;k<=12;k++) {
        const x=left+(right-left)*k/12;
        rect(x-.035,x+.035,top+.07,top+.91,1.31,ink,1);
      }
      for(const x of [left,right]) emit([[x,top+.91,0],[x,top+.91,1.31],[x,top+1.03,1.31],[x,top+1.03,0]],ink,1);
    }
    for(let j=1;j<6;j++) {
      for(const [i,x] of X.entries()) {
        if(j<5&&[1,2,8,9].includes(i)) continue;
        const arc=i===5?.42:0;
        pane(x,.7,Y[j]+.83,Y[j+1]-.64,0,arc,j>=3?grey:trim);
        if(j===2||j===4) tile(x,Y[j]+.18,.69,j===4,.16);
      }
    }
    shelf(0,w,H-.37,H,.48,grey);
    gable(C,4.35,H,H+2.56,.12,wall);
    disk(C,H+.31,1.55,1.27,.23,grey);
    disk(C,H+.31,1.38,1.1,.32,glass,2);
    for(const x of [C-.55,C+.55]) rect(x-.06,x+.06,H+.31,H+1.31,.41,grey,1);
    return H+2.72;
  }
  if(pattern==='bremme') {
    const y=Y[1],e=H-1.62,a=C-w*.214,b=w-a;
    const siding=shade(wall,.96),roof=[89,101,99];
    rect(0,w,0,H,0,siding,2);
    rect(0,w,0,.68,.09,base,2);
    for(let v=.76;v<e;v+=.22) rect(v<y?0:a,v<y?w:b,v,v+.035,.075,shade(siding,.83));
    // Keep the worker's roof line. Recessed eave shadows and sloping
    // sheet-metal cheeks frame the attic without opening the real wall.
    for(const [l,r] of [[0,a],[b,w]]) {
      emit([[l,y,.53],[r,y,.53],[r,H,.08],[l,H,.08]],roof,2);
      for(let u=l+.42;u<r;u+=.81) emit([[u,y,.61],[u+.06,y,.61],[u+.06,H,.16],[u,H,.16]],shade(roof,1.28),0);
    }
    for(const x of X) {
      pane(x,.72,1.13,y-.93,.03,0,trim,roof);
      shelf(x-.99,x+.99,y-.75,y-.59,.36,cap);
    }
    shelf(0,w,y-.27,y,.57,trim,2);
    for(const x of [C-1.16,C+1.16]) pane(x,.68,y+.34,e-.34,.06,.68,trim,roof);
    for(const x of [a+.72,b-.72]) tile(x,(y+e)/2,.59,x<C,.18);
    for(const x of [a,b]) rect(x-.13,x+.13,y,e,.42,trim,1);
    shelf(a-.2,b+.2,e-.12,e+.07,.52,trim);
    rect(a,b,e+.07,H,.09,roof,2);
    gable(C,C-a+.12,e+.07,H,.19,base);
    disk(C,e+.67,.48,.48,.28,trim,1,true);
    disk(C,e+.67,.34,.34,.36,glass,2,true);
    return H+.16;
  }
  if(pattern==='pallizen') {
    const a=X[2]-1.74,b=w-a,stone=[171,157,138];
    rect(0,w,0,H,0,wall,2);
    rect(a,b,0,H,.39,shade(wall,1.04),2);
    for(const [x,p,q] of [[a,0,.39],[b,.39,0]])
      emit([[x,0,p],[x,0,q],[x,H,q],[x,H,p]],base,2);
    for(const [l,r,d] of [[0,a,0],[a,b,.39],[b,w,0]]) {
      rect(l,r,0,.86,d+.09,stone,2);
      shelf(l,r,Y[1]-.24,Y[1]+.08,d+.3,trim);
      shelf(l,r,H-.28,H,d+.38,trim,2);
    }
    for(const x of X) {
      const d=x>a&&x<b?.39:0;
      pane(x,.86,1.19,Y[1]-.77,d);
      if(x===X[3]||x===X[4]) continue;
      pane(x,.88,Y[1]+.69,H-.89,d);
    }
    for(const x of [C-.85,C+.85]) pane(x,.67,Y[1]+.57,H-1.09,.39);
    gable(C,1.93,H-.94,H-.48,.71,trim,1);
    for(const x of [a+.18,a+.71,(X[2]+C)*.5,(X[5]+C)*.5,b-.71,b-.18]) {
      shelf(x-.17,x+.17,Y[1]+.08,H-.28,.67,trim,1,.39);
    }
    rect(a,b,H,H+.78,.34,base,2);
    shelf(a,b,H+.78,H+.88,.45,ink);
    for(const x of [a+.44,C,b-.44]) gable(x,.34,H+.88,H+1.22,.39,trim,1);
    return H+1.38;
  }
  if(pattern==='derviz') {
    const y=Y[1],brick=[159,85,62],stone=[189,172,140];
    rect(0,w,0,y,0,wall,2);
    rect(0,w,y,H,0,brick,2);
    rect(0,w,0,.65,.1,stone,2);
    for(let v=.7;v<y-.34;v+=.42) rect(0,w,v,v+.052,.066,base,1);
    for(let v=y+.16;v<H-.4;v+=.16) rect(0,w,v,v+.03,.062,shade(brick,.81));
    for(const [i,x] of X.entries()) {
      if(i) pane(x,.71,1.04,y-.6,0,.71);
      else {
        rect(x-.86,x+.86,.1,y-.46,.14,stone,2);
        rect(x-.73,x+.73,.14,y-.6,.24,wood,2);
        for(const u of [x-.34,x+.34]) for(const v of [.47,1.92])
          rect(u-.23,u+.23,v,v+1.2,.34,shade(wood,.76),1);
      }
      pane(x,.68,y+.82,H-.79,0,0,wall);
      rect(x-.96,x+.96,H-.69,H-.54,.29,trim,1);
    }
    shelf(0,w,y-.19,y+.08,.28,trim);
    shelf(0,w,H-.39,H,.41,trim,2);
    return H;
  }
  // Only sites with an explicit OSM architectural style get extra trim.
  // This is a style cue, not documentation of any specific ornament.
  // Keep the masonry rhythm legible at the middle distance when the
  // worker's vertex budget drops close trim. Replace (do not duplicate)
  // the thin mortar pass for the two OSM brick fronts.
  const brick=h.surface==='brick';
  const top=street(brick?{...h,surface:'render'}:h,w,H,passage,emit);
  if(brick) {
    for(let i=0,y=.71;y<H-.44;y+=.19,i++) {
      if(Y.some((level: number)=>Math.abs(level-y)<.24)) continue;
      rect(0,w,y,y+.041,.055,shade(y<Y[1]?base:wall,.84),i%2?0:1);
    }
  }
  if(pattern==='art_nouveau') {
    for(const [i,x] of X.entries()) {
      const r=Math.min(.59,(X[i+1]??w)-x,x);
      disk(x,H-(H-Y.at(-2)!)*.23,r,.21,.23,shade(base,.81),1);
    }
  } else if(pattern==='eclectic'||pattern==='stalinist_neoclassicism') {
    for(const x of X) rect(x-.91,x+.91,Y[2]-(Y[2]-Y[1])*.16,Y[2]-(Y[2]-Y[1])*.12,.32,cap,1);
    if(pattern==='stalinist_neoclassicism') shelf(0,w,H-.67,H-.55,.24,trim);
  }
  return top;
}),(function eastElevation(h: FacadeHouse,w: number,H: number,passage: PassageAt,emit: EmitFace) {
  const {wall,trim,base}=h, s=h.pattern.slice(4);
  const x=h.x.map((v: number)=>v*w), y=h.y.map((v: number)=>v*H), band=y[1];
  const shade=(c: number[],k: number)=>c.map((v: number)=>Math.min(255,Math.round(v*k)));
  const shadow=shade(trim,.66), stone=shade(base,.85), iron=[53,58,60], wood=[82,60,46];
  const academy=s==='academy', portico=academy||s==='customs', arcade=s==='arcade';
  const archRow=['cadets','stores','customs'].includes(s), brick=s==='strauss', library=s==='library';
  const dark=[47,56,62], glass=[63,78,87], frame=brick?shade(wall,.77):trim;
  const cut=passage!=null, half=1.72;
  function rect(l: number,r: number,b: number,t: number,d: number,c: number[],lod=0) {
    if(r>l&&t>b) emit([[l,b,d],[r,b,d],[r,t,d],[l,t,d]],c,lod);
  }
  function box(l: number,r: number,b: number,t: number,z: number,d: number,c: number[],lod=1) {
    rect(l,r,b,t,d,c,lod);
    const side=shade(c,.84);
    emit([[l,b,z],[l,b,d],[l,t,d],[l,t,z]],side,lod);
    emit([[r,b,d],[r,b,z],[r,t,z],[r,t,d]],side,lod);
    emit([[l,t,d],[r,t,d],[r,t,z],[l,t,z]],c,lod);
    emit([[l,b,z],[r,b,z],[r,b,d],[l,b,d]],shade(c,.7),lod);
  }
  function low(b: number,t: number,d: number,c: number[],lod=0) {
    if(!cut) return rect(0,w,b,t,d,c,lod);
    rect(0,passage-half,b,t,d,c,lod);
    rect(passage+half,w,b,t,d,c,lod);
  }

  low(0,band,0,base,2);
  rect(0,w,band,H,0,wall,2);
  low(0,.35,.08,stone,1);
  if(cut) {
    // The short lintel stays above car height even at the shallowest band.
    const bottom=Math.min(3.08,band-.74), rise=.39;
    const edge=(i: number,r: number,z: number)=>[passage+r*(i-4)/4,bottom+rise*(1-((i-4)/4)**2)+(r-half),z];
    for(let i=0;i<8;i++) {
      const l=edge(i,half,0),r=edge(i+1,half,0);
      emit([l,r,[r[0],band,0],[l[0],band,0]],base,2);
      emit([edge(i,half,.2),edge(i+1,half,.2),edge(i+1,half+.17,.2),edge(i,half+.17,.2)],trim,1);
      emit([edge(i,half,-.52),edge(i+1,half,-.52),edge(i+1,half,.2),edge(i,half,.2)],stone,1);
    }
    for(const dir of [-1,1]) {
      const a=passage+dir*half;
      box(a+(dir<0?-.17:0),a+(dir>0?.17:0),0,bottom,-.52,.2,trim,1);
    }
  }
  if(h.surface==='rusticated'||brick||s==='bays') {
    for(let v=.54;v<band-.38;v+=brick?.29:.48) low(v,v+.06,.07,stone);
    if(arcade||brick) for(let v=band+.34;v<y.at(-1)!-.4;v+=brick?.29:.55)
      rect(0,w,v,v+.06,.08,shade(wall,.84));
  }
  for(const a of y.slice(1)) {
    if(a!==band&&a!==H&&['museum','arts','customs','bryullov'].includes(s)) continue;
    const large=a===H||arcade&&a===y[2];
    rect(0,w,a-(large?.48:.29),a-.18,.1,shadow,1);
    box(0,w,a-(large?.27:.16),a,.02,large?.5:.23,trim,large?2:1);
    if(large) rect(0,w,a-.42,a-.34,.24,trim);
  }
  function arched(u: number,r: number,b: number,t: number,color: number[],detail: boolean) {
    const n=detail?10:6, spring=t-r;
    const arc=(i: number,R: number,d: number)=>[u+R*Math.cos(i*Math.PI/n),spring+R*Math.sin(i*Math.PI/n),d];
    const d=detail?.54:.17;
    rect(u-r,u+r,b,spring,.21,color,2);
    for(let i=0;i<n;i++) {
      emit([[u,spring,.21],arc(i,r,.21),arc(i+1,r,.21)],color,2);
      emit([arc(i,r,d),arc(i,r+.17,d),arc(i+1,r+.17,d),arc(i+1,r,d)],trim,1);
      if(detail) emit([arc(i,r,.21),arc(i,r,d),arc(i+1,r,d),arc(i+1,r,.21)],shadow,1);
    }
    for(const sign of [-1,1]) {
      const l=u+sign*r-(sign<0?.17:0);
      if(detail) box(l,l+.17,b,spring,.12,d,trim);
      else rect(l,l+.17,b,spring,d,trim,1);
    }
    if(!detail) {
      rect(u-r,u+r,spring-.08,spring,.3,trim);
      rect(u-.04,u+.04,b,t,.3,trim);
    } else {
      rect(u-r+.31,u+r-.31,b,spring,.31,shade(color,1.45),1);
      rect(u-.06,u+.06,b,spring,.41,stone);
      rect(u-r,u+r,spring-.13,spring,.36,shadow);
    }
  }

  function balcony(l: number,r: number,a: number) {
    const z=1.22;
    box(l,r,a-.21,a,0,z,trim);
    box(l,r,a+.89,a+.98,z-.09,z+.04,iron,1);
    for(const u of [l,r]) {
      box(u-.04,u+.04,a+.89,a+.98,.1,z-.09,iron);
      box(u-.04,u+.04,a,a+.89,z-.08,z+.01,iron);
    }
    const count=Math.ceil((r-l)/.31);
    for(let i=1;i<count;i++) {
      const u=l+(r-l)*i/count;
      rect(u-.035,u+.035,a,a+.89,z-.02,iron,1);
      if(i%2) rect(u-.1,u+.1,a+.4,a+.49,z+.06,iron);
    }
    for(const v of [.18,.69]) rect(l,r,a+v,a+v+.07,z+.07,iron);
    for(let i=0;i<3;i++) {
      const u=l+.32+i*(r-l-.64)/2;
      for(const d of [-.08,.08]) {
        const tri=[[u+d,a-.95,.12],[u+d,a-.21,1.04],[u+d,a-.21,.12]];
        emit(d>0?tri.reverse():tri,iron,0);
      }
    }
  }
  function oriel(u: number) {
    const b=y[1],t=y.at(-2)!;
    box(u-1.6,u+1.6,b-.18,b,.1,1.16,shadow,1);
    const p=[[u-1.6,.02],[u-1,1.07],[u+1,1.07],[u+1.6,.02]];
    for(let i=0;i<3;i++) {
      const [l,z]=p[i],[r,d]=p[i+1];
      const at=(f: number,v: number,dz: number)=>[l+(r-l)*f,v,z+(d-z)*f+dz];
      const face=(a: number,c: number,f: number,g: number,dz: number,color: number[],lod: number)=>emit([at(a,f,dz),at(c,f,dz),at(c,g,dz),at(a,g,dz)],color,lod);
      face(0,1,b,t,0,shade(wall,i===1?1.06:.92),2);
      for(let j=1;j<y.length-2;j++) {
        const bot=y[j]+.73,top=y[j+1]-.76;
        face(.12,.88,bot,top,.09,glass,2);
        face(.08,.92,bot-.15,bot,.16,trim,0);
        face(.12,.88,top-.62,top-.53,.18,trim,1);
        if(i===1) face(.47,.53,bot,top,.18,trim,0);
      }
    }
    balcony(u-1.6,u+1.6,t);
  }

  for(let i=0;i<x.length;i++) {
    const center=x[i], pitch=Math.min(i?center-x[i-1]:2*center,i<x.length-1?x[i+1]-center:2*(w-center));
    const bay=h.bays!.includes(i);
    if(bay) oriel(center);
    for(let j=0;j<y.length-1;j++) {
      if(bay&&j>0&&j<y.length-2 || !j&&cut&&i===h.portal[0]) continue;
      const gate=!j&&(s==='gate'||s==='keys')&&i===h.portal[0];
      const door=!j&&h.doors.includes(i), shop=door&&h.wide!.includes(i);
      const u=j&&s==='customs'?w*(i+1)/8:center;
      const dy=y[j+1]-y[j], square=arcade&&j===2;
      const tall=library||s==='ott';
      const bottom=door||gate||!j&&arcade?.07:y[j]+dy*(tall?.13:square?.26:.205);
      const top=Math.min(y[j+1]-dy*(tall?.205:square?.26:.235),
        H-(portico||s==='bryullov'?1.21:.61));
      const spacing=j&&s==='customs'?w/8:pitch;
      const r=gate?1.32:Math.min(spacing*(arcade&&!j?.39:library?.195:shop||s==='bays'&&!j?.34:.27),
        s==='museum'&&(i===0||i===x.length-1)?.64:Infinity,
        arcade&&!j?1.93:square?(top-bottom)/2:shop?1.02:door?.59:academy?1.12:.9,
        !j&&cut?Math.abs(passage-u)-half-.39:Infinity);
      const l=u-r, right=u+r;
      if(!j&&!door&&(archRow||arcade)) {
        arched(u,r,bottom,top,arcade?[38,40,41]:glass,arcade);
        continue;
      }
      const c=gate?dark:door&&!shop?wood:shade(glass,.9+.2*y[j]/H);
      if(!academy) rect(l-.125,right+.125,Math.max(0,bottom-.1),top+.14,.14,trim,1);
      rect(l,right,bottom,top,.22,c,2);
      if(gate) {
        for(let v=l+.12;v<right;v+=.25) rect(v,v+.06,bottom,top,.32,stone);
        rect(l,right,top-.69,top-.59,.41,stone,1);
        continue;
      }
      const line=bottom+(top-bottom)*.7;
      if(door&&!shop) {
        rect(l+.08,right-.08,line,top-.08,.31,dark,1);
        rect(l+.1,right-.1,bottom+.14,line-.12,.31,shade(wood,1.32));
        rect(right-.19,right-.11,bottom+1,bottom+1.24,.39,trim);
      } else {
        rect(l,right,line,line+.085,.32,frame);
        rect(u-.04,u+.04,bottom,top,.32,frame,s==='bays'?1:0);
        if(!academy&&!door) rect(l-.16,right+.16,bottom-.14,bottom,.33,trim,s==='bays'?0:1);
        if(portico||['arts','bryullov','museum','ott','keys','library'].includes(s)) {
          rect(l,right,line+.085,top,.25,shade(c,1.21));
          rect(l-.1,right+.1,top-.08,top,.3,shade(wall,.58));
        }
      }
      if(s==='keys') emit([[u-.13,top],[u+.13,top],[u+.22,top+.39],[u-.22,top+.39]]
        .map((p)=>[...p,.34]),trim,1);
      if(brick) {
        box(l-.19,right+.19,top+.09,top+.24,.08,.28,trim,1);
        for(let k=0;k<4;k++) for(const a of [l-.13,right])
          rect(a,a+.13,bottom+.51*k,bottom+.51*k+.21,.23,wall);
      }
    }
  }
  for(const [i,j] of h.balconies) balcony(x[i-1]-1,x[i+1]+1,y[j]);

  function pilaster(u: number,r: number,b: number,t: number,d: number) {
    box(u-r,u+r,b,t,.02,d,trim,1);
    for(const a of [b,t-.31]) {
      box(u-r-.13,u+r+.13,a,a+.18,.05,d+.16,trim,1);
      rect(u-r-.09,u+r+.09,a+.18,a+.31,d+.09,shadow);
    }
    if(s==='bryullov') {
      // Simplified flared capital, with leaf relief on the near pass.
      emit([[u-r,t-.77,d+.09],[u+r,t-.77,d+.09],[u+r+.13,t-.29,d+.09],
        [u-r-.13,t-.29,d+.09]],trim,1);
      for(const f of [-1,0,1]) {
        const v=u+f*r*.65;
        emit([[v-.09,t-.35,d+.18],[v,t-.71,d+.18],[v+.09,t-.35,d+.18]],shadow,0);
      }
    }
  }
  if(['arts','museum','library'].includes(s)) {
    const every=library?1:2;
    const start=s==='museum'?.42:band;
    for(let i=every;i<x.length;i+=every) pilaster((x[i-1]+x[i])/2,library?.26:.41,start,H-.51,.32);
    for(const u of [.49,w-.49]) pilaster(u,.32,start,H-.51,.32);
  }
  if(s==='bryullov'||portico) {
    const d=portico?1.36:.52, l=portico?.24:w*.246, r=w-l;
    const apex=H+Math.min(3.77,(r-l)*.136);
    if(portico) {
      // Eight tapered shafts with stepped bases and
      // paired spiral ends suggested by concentric discs on the abacus.
      const radius=w*.019;
      for(let i=0;i<8;i++) {
        const u=(i+.5)*w/8, bottom=band+.34, top=H-1.42;
        const arc=(k: number,r: number,y: number)=>[u-r*Math.cos(k*Math.PI/8),y,.98+r*Math.sin(k*Math.PI/8)];
        for(let k=0;k<16;k++) emit([arc(k,radius,bottom),arc(k+1,radius,bottom),
          arc(k+1,radius*.84,top),arc(k,radius*.84,top)],shade(trim,.83+.17*Math.sin((k+.5)*Math.PI/8)),2);
        for(const [a,b,size] of [[band-.1,bottom,1.32],[top,top+.25,1.08],[top+.25,top+.56,1.38]]) {
          const R=radius*size;
          box(u-R,u+R,a,b,.1,.98+R,trim,2);
        }
        for(const side of [-1,1]) {
          const v=u+radius*side,t=top+.25;
          for(const [rad,z,c] of [[.22,1.96,shadow],[.12,2.04,trim]] as [number, number, number[]][]) {
            const point=(i: number)=>[v+rad*Math.cos(i*Math.PI/4),t+rad*Math.sin(i*Math.PI/4),z];
            for(let k=0;k<8;k++) emit([[v,t,z],point(k),point(k+1)],c,0);
          }
        }
      }
      box(l,r,band-.21,band,.03,1.8,base,2);
    } else for(let i=2;i<=5;i++) pilaster(w*i/7,.36,band,H-.86,.41);
    box(l,r,H-.86,H-.32,.02,d,shade(trim,.9),2);
    box(l-.16,r+.16,H-.32,H+.06,.02,d+.29,trim,2);
    const top=[w/2,apex,d], left=[l,H+.06,d], right=[r,H+.06,d];
    emit([left,right,top],wall,2);
    // Closed sloping tympanum returns make the silhouette legible from a car.
    for(const [a,b] of [[left,top],[top,right]]) {
      const shift=([u,v]: number[],dy: number,z: number)=>[u,v+dy,z];
      emit([shift(a,0,d+.24),shift(b,0,d+.24),shift(b,.24,d+.24),shift(a,.24,d+.24)],trim,2);
      emit([shift(a,.24,d+.24),shift(b,.24,d+.24),shift(b,.24,0),shift(a,.24,0)],stone,2);
      emit([shift(a,0,d),shift(b,0,d),shift(b,0,d+.24),shift(a,0,d+.24)],shadow,1);
    }
    return apex+.24;
  }
  return H;
}),(function harbourDraw(street: DrawFacade) {
  return function harbour(h: FacadeHouse,w: number,H: number,pass: PassageAt,emit: EmitFace) {
    const style=h.street?.harbour;
    if(!style) return street(h,w,H,pass,emit);
    const {wall,trim,base}=h;
    const X=h.x.map((x: number)=>x*w),Y=h.y.map((y: number)=>y*H);
    const shade=(c: number[],k: number)=>c.map((x: number)=>Math.max(0,Math.min(255,Math.round(x*k))));
    const dark=shade(base,.74),light=shade(trim,1.08),face=shade(wall,1.09);
    function rect(a: number,b: number,s: number,t: number,z: number,c: number[],lod=0) {
      if(b-a>.025&&t-s>.025) emit([[a,s,z],[b,s,z],[b,t,z],[a,t,z]],c,lod);
    }
    function course(a: number,b: number,y: number,t: number,z: number,c: number[],lod=1) {
      rect(a,b,y,t,z,c,lod);
      emit([[a,t,z],[b,t,z],[b,t,.01],[a,t,.01]],light,lod);
      emit([[a,y,.01],[b,y,.01],[b,y,z],[a,y,z]],dark,lod);
      for(const [x,p,q] of [[a,.01,z],[b,z,.01]])
        emit([[x,y,p],[x,y,q],[x,t,q],[x,t,p]],c,lod);
    }
    // Preserve all documented ground entrances. No speculative sashes on a
    // short return. Expanded glazing is used only on unmeasured axes.
    const modern=['modern','colour','retail'].includes(style);
    const custom=(modern||['industrial','ribbon','podium','bay','end','tall'].includes(style))&&!h.doors.length;
    const shell={...h,surface:'render',x:custom?[]:h.x};
    street(shell,w,H,pass,emit);
    if(style==='end') {
      // Keep side panels quiet and suggest only the floor breaks.
      for(let i=1;i<X.length;i++) {
        const x=(X[i]+X[i-1])/2;
        rect(x-.04,x+.04,Y[1]+.09,H-.5,.085,shade(wall,.89),0);
      }
      for(const x of [.32,w-.64]) course(x,x+.32,Y[1]+.11,H-.49,.17,face,1);
      return H;
    }
    if(custom) {
      const bay=style==='bay',factory=style==='industrial';
      const podium=style==='podium',ribbon=style==='ribbon';
      const pitch=w/X.length;
      const jamb=shade(trim,.95),glint=[98,130,142];
      const first=Y[1],last=H-.54;
      // The book confirms a bay but not its position or dimensions.
      // Keep it off the signage course and give it real side returns.
      if(bay) {
        course(pitch*1.12,w-pitch*1.12,first+.34,last-.15,.72,face,2);
        course(pitch,w-pitch,first+.08,first+.34,.86,trim,1);
        course(pitch,w-pitch,last-.2,last,.87,trim,1);
      }
      if(podium||factory||modern) {
        for(let i=0;i<=X.length;i++) {
          const x=i*pitch,r=podium ? .36:factory ? .18 : .09;
          const a=Math.max(0,x-r),b=Math.min(w,x+r);
          if(podium) {
            course(a,b,.12,first*.8,.32,face);
            course(a,b,first+.09,last,.21,trim);
          } else if(factory||!(i%3)) course(a,b,first+.1,last,.18,factory?base:trim);
        }
      }
      for(let j=0;j<Y.length-1;j++) {
        const dy=Y[j+1]-Y[j];
        const shop=style==='retail'&&j===0;
        const s=Y[j]+dy*(shop ? .07:modern ? .13:factory ? .19 : .23),t=Y[j]+dy*(j ? .81 : .765);
        if(ribbon) rect(.24,w-.24,s-.07,t+.07,.08,shade(wall,.68),1);
        if(podium) {
          const from=j?Y[j]+.1 : .7;
          for(let y=from;y<t;y+=.57) rect(0,w,y,y+.056,.075,shade(j?wall:base,.8));
        }
        for(const [i,x] of X.entries()) {
          const centre=bay && j && i>0 && i<X.length-1;
          const z=centre ? .72:0;
          const ceiling=j===0&&pass!=null?Math.abs(x-pass)-(h.street!.narrow?1.2:1.8)-.36:Infinity;
          const r=Math.min(pitch*(shop ? .45:factory ? .367:ribbon ? .41:podium ? .32:modern ? .337 : .3),ceiling);
          if(r<.34) continue;
          const a=x-r,b=x+r;
          const glass=shop?[53,79,88]:factory?[66,82,84]:[51+j*2,69+j*3,80+j*3];
          if(style==='colour'&&j) {
            const accent=[[203,117,72],[80,138,150],[232,188,109],face][(i+Math.floor(j/3))%4];
            rect(x-pitch*.46,x+pitch*.46,Y[j]+.1,Y[j+1]-(j===Y.length-2 ? .49 : .2),.08,accent,1);
          }
          rect(a-.09,b+.09,s-.1,t+.1,z+.13,factory?dark:jamb,1);
          rect(a,b,s,t,z+.19,glass,2);
          rect(a,b,t-(t-s)*.27,t-.065,z+.25,glint);
          rect(x-.04,x+.04,s,t,z+.3,jamb,1);
          if(factory||podium) for(const d of [-.5,.5])
            rect(x+r*d-.035,x+r*d+.035,s,t,.3,jamb);
          if(factory||bay) rect(a,b,t-(t-s)*.32,t-(t-s)*.32+.08,z+.29,jamb);
          if(modern&&j) rect(a,b,Y[j]+.075,s-.1,.15,shade(wall,.78));
          if(centre) rect(a-.15,b+.15,s-.17,s-.07,z+.34,light,1);
        }
      }
      return H;
    }
    if(style==='classic'||style==='cornice') {
      // A restrained cornice profile. Avoid randomly placed projections,
      // balcony railings, inscriptions and changes to the stock skyline.
      course(0,w,H-.56,H-.44,.23,face,1);
      rect(0,w,H-.63,H-.56,.1,dark);
      if(style==='classic'&&Y.length>3) {
        for(const x of [.12,w-.46]) {
          course(x,x+.34,Y[1]+.15,H-.8,.17,face,1);
          course(x-.075,x+.415,H-.8,H-.66,.24,trim,0);
        }
      }
    }
    if(style==='nouveau'||style==='tiles') {
      for(let j=1;j<Y.length-2;j++) {
        const y=Y[j+1],dy=y-Y[j];
        // Under-window panels, above the sill of the previous storey.
        for(const [i,x] of X.entries()) {
          const r=Math.min(.59,(x-(X[i-1]??0))*.28,((X[i+1]??w)-x)*.28);
          rect(x-r,x+r,y-dy*.23+.14,y-.2,.105,face,1);
          rect(x-r*.69,x+r*.69,y-dy*.23+.21,y-.28,.17,shade(wall,.91));
        }
      }
      if(style==='tiles') {
        for(let i=1;i<X.length;i++) {
          const x=(X[i]+X[i-1])/2;
          for(let j=1;j<Y.length-1;j++) {
            const start=Y[j]+.11,top=Y[j+1]-(j===Y.length-2 ? .5 : .2);
            rect(x-.21,x+.21,start,top,.09,shade(wall,.86),1);
            for(let y=start+.08;y<top-.33;y+=.39)
              rect(x-.16,x+.16,y,y+.31,.16,face);
          }
        }
      }
    }
    if(style==='brick'||style==='cladding') {
      // The packed position grid is 5 cm. Model broad masonry courses
      // rather than individual mortar joints which would round to zero.
      for(let j=1;j<Y.length-1;j++) {
        const top=Y[j+1]-(j===Y.length-2 ? .47 : .19);
        for(let y=Y[j]+.18;y<top-.06;y+=style==='cladding' ? .65 : .37)
          rect(0,w,y,y+.054,.065,shade(wall,.88));
      }
    }
    return H;
  };
}),(function documented(h: FacadeHouse,w: number,H: number,passage: PassageAt,emit: EmitFace) {
  const {pattern:p,wall,base,trim}=h;
  const pet=p==='petrov',shi=p==='shirvindt',bar=p==='baryshev',man=p==='mansion';
  const press=p==='press',reich=p==='reichel',vor=p==='voronin',ere=p==='eremeev';
  const corner=p==='corner',factory=p==='factory',mill=corner||factory;
  const X=h.x.map((x: number)=>w*x),Y=h.y.map((y: number)=>H*y),last=X.length-1,levels=Y.length-1;
  const shade=(c: number[],f: number)=>c.map((x: number)=>Math.min(255,Math.round(x*f)));
  const dark=shade(base,.72),stone=shade(trim,.86),metal=[75,80,81],iron=[55,52,48];
  const wood=[96,65,49],glass=[55,71,79],brick=[158,93,67],tile=[113,141,137];
  const rect=(l: number,r: number,b: number,t: number,z: number,c: number[],lod=0)=>{
    if(r>l+.003 && t>b+.003) emit([[l,b,z],[r,b,z],[r,t,z],[l,t,z]],c,lod);
  };
  function slab(l: number,r: number,b: number,t: number,z: number,c: number[],lod=1,back=0) {
    rect(l,r,b,t,z,c,lod);
    emit([[l,b,back],[r,b,back],[r,b,z],[l,b,z]],dark,lod);
    emit([[l,t,z],[r,t,z],[r,t,back],[l,t,back]],trim,lod);
    for(const [x,a,d] of [[l,back,z],[r,z,back]])
      emit([[x,b,a],[x,b,d],[x,t,d],[x,t,a]],c,lod);
  }
  function bow(x: number,y: number,r: number,rise: number,z: number,c: number[],lod=1,full=false) {
    // Convex cap with paired triangles. Shallow arches need just four
    // segments and neither shape needs a vertex at its centre.
    const segments=full?12:rise<.5?4:6;
    const n=full?segments-1:segments;
    const point=(i: number)=>{
      const a=i*Math.PI*(full?2:1)/segments;
      return [x+r*Math.cos(a),y+rise*Math.sin(a),z];
    };
    for(let i=1;i<n;i+=2) {
      const q=[point(0),point(i),point(i+1)];
      if(i+2<=n) q.push(point(i+2));
      emit(q,c,lod);
    }
  }
  const peak=(x: number,y: number,r: number,d: number,z: number,c: number[],lod=1)=>emit([[x-r,y,z],[x+r,y,z],[x,y+d,z]],c,lod);
  // Return a roof edge to the original roof plane for oblique street
  // views. Do not extend the geometry into the next facade.
  function returnEdge(x: number,y: number,u: number,t: number,z: number,c: number[]) {
    emit([[x,y,z],[u,t,z],[u,t,-.42],[x,y,-.42]],c,1);
  }
  function attic(l: number,r: number,y: number,z: number,c: number[]) {
    rect(l,r,H,y,z,c,2);
    returnEdge(l,H,l,y,z,c);
    returnEdge(l,y,r,y,z,c);
    returnEdge(r,y,r,H,z,c);
  }
  function archReturn(x: number,y: number,r: number,rise: number,z: number,c: number[]) {
    const edge=(i: number)=>[x-r*Math.cos(i*Math.PI/6),y+rise*Math.sin(i*Math.PI/6)];
    for(let i=0;i<6;i++) returnEdge(...(edge(i) as Vec2),...(edge(i+1) as Vec2),z,c);
  }
  const mid=(a: number,b: number)=>(X[a]+X[b])*.5;
  const radius=corner?1.26:1.86;
  const cutoff=corner?Y[2]:Y[1],apex=corner?cutoff-.59:3.98;
  const rise=corner?radius:.98,spring=apex-rise;
  const opening=passage!=null,left=passage!-radius,right=passage!+radius;
  const band=(b: number,t: number,z: number,c: number[],lod=0)=>{
    if(!opening||b>=apex+.16) return rect(0,w,b,t,z,c,lod);
    rect(0,left,b,t,z,c,lod);
    rect(right,w,b,t,z,c,lod);
  };
  band(0,Y[1],0,base,2);
  if(corner) band(Y[1],cutoff,0,wall,2);
  if(shi) {
    rect(0,w,cutoff,Y[4],0,wall,2);
    rect(0,w,Y[4],Y[5],0,tile,2);
    rect(0,w,Y[5],H,0,wall,2);
  } else rect(0,w,cutoff,H,0,wall,2);
  band(.02,.49,.06,dark,1);
  if(opening) {
    // Circumscribed elliptical chords leave the entire engine passage
    // open, even after 5 cm vertex packing. No simulated door in the gap.
    const n=8,step=Math.PI/n,scale=1/Math.cos(step/2);
    function arc(i: number,border: number,z: number) {
      const t=(i-.5)*step;
      return [passage!-(radius+border)*Math.cos(t)*scale,spring+(rise+border)*Math.sin(t)*scale,z];
    }
    const sill=arc(1,0,0)[1];
    for(let i=1;i<n;i++) {
      const a=arc(i,0,0),b=arc(i+1,0,0);
      emit([a,b,[b[0],cutoff,0],[a[0],cutoff,0]],corner?wall:base,2);
      emit([arc(i,0,.2),arc(i+1,0,.2),arc(i+1,.16,.2),arc(i,.16,.2)],trim,1);
      emit([arc(i,0,-.52),arc(i+1,0,-.52),arc(i+1,0,.2),arc(i,0,.2)],dark,1);
    }
    for(const [x,a,b,d] of [[left,.2,-.52,-1],[right,-.52,.2,1]]) {
      emit([[x,0,a],[x,0,b],[x,sill,b],[x,sill,a]],dark,1);
      rect(x+Math.min(0,d*.16),x+Math.max(0,d*.16),0,sill,.2,trim,1);
      if(pet) {
        const u=x+d*.27;
        slab(u-.09,u+.09,.15,4.07,.59,iron);
        for(const y of [.04,.32,3.69,3.94]) rect(u-.16,u+.16,y,y+.14,.68,iron);
      }
    }
    if(pet) slab(left-.49,right+.49,4.07,4.25,.68,iron);
  }
  // The repeated grooves remain behind the window surrounds at every LOD.
  for(let j=0;j<levels;j++) {
    if((pet&&j<4)||(vor?j===1:!j&&!ere&&!shi)||(mill&&j===1))
      for(let y=Y[j]+.61;y<Y[j+1]-.28;y+=.42) band(y,y+.058,.065,shade(j?wall:base,.81));
    if(j && (!mill||j===2||j===4)) {
      band(Y[j]-.16,Y[j]-.08,mill ? .15 : .085,dark,1);
      band(Y[j]-.08,Y[j]+.075,mill ? .23 : .16,trim,1);
    }
  }
  slab(0,w,H-.22,H,.45,trim,1);
  rect(0,w,H-.38,H-.23,.16,dark,1);
  if(shi) {
    for(let y=Y[4]+.28;y<Y[5]-.24;y+=.28) rect(0,w,y,y+.055,.065,shade(tile,.84));
  }
  if(mill) {
    // Brick spandrel strips and staggered upper piers. Keep the low
    // arch of the production block and tall corner opening independent.
    for(let i=1;i<X.length;i++) {
      const x=mid(i-1,i),r=(X[i]-X[i-1])*.155;
      const raised=factory&&(i===5||i===6);
      rect(x-r,x+r,Y[2]+.08,H-.44,raised ? .39 : .07,brick,1);
      if(factory && [1,4,7,10].includes(i))
        slab(x-.26,x+.26,Y[2]+.1,H-.4,.55,stone);
    }
    if(corner) for(let i=0;i<16;i++) {
      const x=i*w/16,b=Y[4]-.31,d=w/32;
      emit([[x,b,.32],[x+d,b+.11,.32],[x+d,b+.19,.32],[x,b+.08,.32]],trim,1);
      emit([[x+d,b+.11,.32],[x+2*d,b,.32],[x+2*d,b+.08,.32],[x+d,b+.19,.32]],trim,1);
    }
  }
  // Each projected bay is a closed mass. Its glazing is drawn in the same
  // pass as the flat windows, at a single depth selected for that axis.
  const bays: FacadeBay[]=[];
  function bay(i: number,k: number,lo: number,hi: number,z: number,splay: number) {
    const l=i?mid(i-1,i)+.06:.13,r=k<last?mid(k,k+1)-.06:w-.13;
    const a=Y[lo]+.01,b=Y[hi]-.18;
    const outside=[[l,.01],[l+splay,z],[r-splay,z],[r,.01]];
    for(let j=1;j<outside.length;j++) {
      const [x,A]=outside[j-1],[u,B]=outside[j];
      emit([[x,a,A],[u,a,B],[u,b,B],[x,b,A]],j===2?wall:shade(wall,.89),2);
    }
    const cap=(y: number)=>outside.map(([x,d])=>[x,y,d]);
    emit(cap(a).reverse(),dark,2);
    emit(cap(b),trim,2);
    for(let j=lo+1;j<hi;j++) rect(l+splay,r-splay,Y[j]-.1,Y[j]+.06,z+(mill ? .15 : .075),trim,1);
    if(!mill) {
      for(const x of [l+splay+.13,r-splay-.13]) {
        emit([[x-.09,a-.42,.08],[x+.09,a-.42,.08],[x+.09,a,z-.08],[x-.09,a,z-.08]],stone,1);
      }
    }
    bays.push({i,k,lo,hi,z,l:l+splay,r:r-splay});
  }
  if(pet) {bay(0,1,1,3,.78,.1);bay(13,14,1,3,.78,.1);}
  if(shi) {bay(1,1,3,5,.9,.29);bay(5,6,2,3,.94,.46);bay(9,9,3,5,.9,.29);}
  if(man) bay(0,1,1,2,.81,.82);
  if(factory) {
    bay(0,0,1,6,.32,.11);bay(4,6,1,6,.32,.11);bay(10,10,1,6,.32,.11);
  }
  function pane(x: number,r: number,y: number,t: number,z: number,arch: number,door: boolean,six: boolean) {
    const cap=t-arch,c=door?wood:glass;
    const frame=bar||mill||vor?wood:stone;
    rect(x-r-.116,x+r+.116,y-.09,cap+(arch?0:.1),z+.14,trim,1);
    rect(x-r,x+r,y,cap,z+.21,c,2);
    if(arch) {
      bow(x,cap,r+.116,arch+.12,z+.14,trim);
      bow(x,cap,r,arch,z+.21,c,2);
    }
    const barY=arch?cap-.09:cap-(cap-y)*.34;
    rect(x-r,x+r,barY,barY+.078,z+.29,frame);
    if(six) {
      for(const d of [-1,1]) rect(x+d*r/3-.037,x+d*r/3+.037,y,cap,z+.29,frame);
    } else rect(x-.037,x+.037,y,barY,z+.29,frame);
    if(!door) rect(x-r-.14,x+r+.14,y-.135,y-.03,z+.31,trim,reich?1:0);
    else if(p!=='reichel') rect(x+.14,x+.23,y+.8,y+1.09,z+.31,[175,139,92]);
  }
  for(let j=0;j<levels;j++) for(let i=0;i<X.length;i++) {
    const depth=bays.find((b)=>j>=b.lo&&j<b.hi&&i>=b.i&&i<=b.k);
    const z=depth?.z||0,center=shi&&i===5&&j===2;
    if(shi&&i===6&&j===2) continue;
    const x=center?mid(5,6):X[i];
    const clearance=opening && Y[j]<cutoff?Math.abs(x-passage)-radius-(pet ? .46 : .2):Infinity;
    const half=Math.min(i?(x-X[i-1])*.5:x,i<last?(X[i+1]-x)*.5:w-x);
    const space=depth?Math.min(x-depth.l,depth.r-x)-.12:Infinity;
    const r=Math.min(clearance,space,center ? .9 : half*(factory ? .67 : .56),mill?1.16:.83);
    if(r<.32) continue;
    const door=!j&&h.doors.includes(i);
    const exit=(bar&&j===2&&i===3)||(pet&&((j===2&&i===7)||(j===3&&(i===1||i===13))))||
      (shi&&((j===5&&(i===1||i===9))||(j===3&&i===5)))||(press&&j===1&&i===12);
    const dh=Y[j+1]-Y[j];
    const y=Y[j]+(door||exit ? .13 : dh*(vor&&j===1 ? .26 : .215)),t=Y[j]+dh*(j ? .758 : .74);
    const arch=(pet&&!j&&(i===0||i===last))||(bar&&j===1&&i===3)||
      (ere&&j===2)||(press&&!j&&(i<10||i>14))||(man&&j===1&&i>=4&&i<=6);
    if(factory&&j<2) {
      for(const d of [-1,1]) pane(x+d*r*.54,r*.37,y,t,z,0,false,false);
    } else pane(x,r,y,t,z,arch?r:factory&&j>=4 ? .34 : 0,door||exit,bar||vor||mill);
    if((reich&&j===1)||(factory&&j===4)||(pet&&(j===1||j===3))||(corner&&j===1))
      rect(x-.114,x+.114,t+.065,t+.32,z+.26,stone);
    if(bar&&j===2&&i>=2&&i<=4 || press&&j===1&&i%2===1) {
      rect(x-r-.18,x+r+.18,t+.1,t+.21,z+.28,trim,1);
      peak(x,t+.21,r+.2,.34,z+.23,trim,1);
    }
    if(reich&&j===2) bow(x,t+.12,r+.13,.245,z+.245,trim,0);
    if(vor&&j===1) bow(x,y-.47,.21,.21,.18,stone,0,true);
    if(vor&&j===2 || press&&j===1&&!(i%2)) rect(x-r-.2,x+r+.2,t+.12,t+.26,.25,trim);
    if(mill&&j>=2) rect(x-r+.07,x+r-.07,y-.55,y-.24,z+.15,shade(wall,.89));
  }
  if(vor) for(let i=1;i<X.length;i+=2) {
    const x=mid(i-1,i);
    rect(x-.22,x+.22,.52,Y[2]-.16,.25,stone,1);
  }
  if(reich) for(const j of [2,3]) for(let i=1;i<X.length;i++) {
    const x=mid(i-1,i);
    rect(x-.21,x+.21,Y[j]+.94,Y[j+1]-.99,.1,base);
  }
  function balcony(x: number,y: number,r: number,style?: string) {
    const d=1.16,l=x-r,u=x+r;
    slab(l,u,y-.19,y,d,trim,1);
    const parapet=style==='stone',color=parapet?stone:iron;
    const width=parapet ? .16 : .09;
    rect(l,u,y+.93-width,y+.93,d,color,1);
    rect(l,u,y+.07,y+.07+width,d,color,1);
    if(style==='rings') {
      // Open wrought rings, not painted discs on a solid fence.
      for(let i=-3;i<=3;i++) {
        const a=x+i*.35;
        const pt=(j: number,k: number)=>[a+Math.cos(j*Math.PI/4)*k,y+.49+Math.sin(j*Math.PI/4)*k,d+.07*(i&1)];
        for(let j=0;j<8;j++) emit([pt(j,.31),pt(j+1,.31),pt(j+1,.246),pt(j,.246)],iron,0);
      }
      for(const a of [l+.31,u-.31])
        emit([[a-.09,y-.91,0],[a+.09,y-.91,0],[a+.09,y-.19,d-.12],[a-.09,y-.19,d-.12]],iron,1);
    } else {
      const n=Math.round(2*r/(parapet ? .39 : .24));
      for(let i=0;i<=n;i++) {
        const a=l+(2*r-width)*i/n;
        rect(a,a+width,y+.07+width,y+.93-width,d,color,parapet||i===n||i%3===0?1:0);
      }
      if(parapet) rect(l,u,y+.42,y+.58,d+.06,stone,1);
    }
    for(const [a,b,c] of [[l,0,d],[u,d,0]]) emit([[a,y+.93-width,b],[a,y+.93-width,c],
      [a,y+.93,c],[a,y+.93,b]],color,1);
  }
  if(bar) balcony(X[3],Y[2]+.025,1.39,'rings');
  if(shi) {
    for(const i of [1,9]) balcony(X[i],Y[5]+.02,1.08);
    balcony(mid(5,6),Y[3]+.02,1.95,'stone');
  }
  if(pet) {
    balcony(passage!,Y[2]+.04,2.38);
    for(const i of [0,13]) balcony(mid(i,i+1),Y[3]+.025,1.96);
  }
  if(press) balcony(X[12],Y[1]+.05,3.8);

  let high=H;
  if(pet) {
    for(const [i,k] of [[0,1],[6,8],[13,14]]) {
      const a=i?X[i]-.99:.12,b=k===last?w-.12:X[k]+.99;
      attic(a,b,H+1.04,.1,trim);
      rect(a+.22,b-.22,H+.16,H+.83,.18,wall,1);
      rect(a-.09,b+.09,H+1.04,H+1.21,.26,stone,1);
    }
    high=H+1.21;
  }
  if(reich) {
    for(const [x,rise] of [[mid(0,1),1.2],[mid(13,14),2.56]]) {
      bow(x,H,2.56,rise,.065,trim,2);
      archReturn(x,H,2.56,rise,.065,trim);
      bow(x,H,2.28,rise-.26,.14,wall,1);
    }
    high=H+2.56;
  }
  if(shi||ere) {
    const x=shi?X[1]:w*.5,r=shi?2.54:1.55,h=shi?2.13:1.24;
    rect(x-r,x+r,H,H+.7,.11,wall,2);
    returnEdge(x-r,H,x-r,H+.7,.11,wall);
    returnEdge(x+r,H+.7,x+r,H,.11,wall);
    bow(x,H+.7,r,h,.11,wall,2);
    archReturn(x,H+.7,r,h,.11,wall);
    bow(x,H+.7,r*.55,h*.78,.18,trim,1);
    bow(x,H+.7,r*.46,h*.64,.25,shi?base:glass,1);
    rect(x-r*.43,x+r*.43,H,H+.7,.25,shi?base:glass,1);
    high=H+.7+h;
  }
  if(mill) {
    // Limit the mansard to a shallow street return. Preserve the city roof.
    emit([[0,H,.04],[w,H,.04],[w,H+1.5,-.51],[0,H+1.5,-.51]],metal,2);
    const c=corner?4:5;
    for(const [i,k] of [[0,0],[c-1,c+1],[last,last]]) {
      const l=X[i]-1.29,r=X[k]+1.29;
      attic(l,r,H+1.9,.13,wall);
      rect(l,r,H+1.9,H+2.06,.22,trim,1);
      for(let j=i;j<=k;j++) pane(X[j],.56,H+.14,H+1.57,.14,.27,false,false);
    }
    high=H+2.06;
  }
  if(press) {
    const x=X[12],r=w*.11;
    rect(x-r,x+r,H,H+2.48,.06,wall,2);
    returnEdge(x-r,H,x-r,H+2.48,.06,wall);
    returnEdge(x+r,H+2.48,x+r,H,.06,wall);
    for(let i=10;i<=14;i++) pane(X[i],.56,H+.29,H+2.14,.08,0,false,false);
    for(const a of [-1,-.2,.2,1]) {
      const u=x+a*(r-.18);
      slab(u-.24,u+.24,Y[1]+.06,H+2.42,.51,trim,1);
      rect(u-.48,u+.48,H+2.16,H+2.45,.64,trim);
    }
    slab(x-r-.18,x+r+.18,H+2.42,H+2.61,.64,trim);
    peak(x,H+2.61,r+.25,1.42,.24,trim,2);
    peak(x,H+2.64,r-.78,1.1,.32,wall,1);
    returnEdge(x-r-.25,H+2.61,x,H+4.03,.24,trim);
    returnEdge(x,H+4.03,x+r+.25,H+2.61,.24,trim);
    high=H+4.03;
  }
  if(man) {
    const x=mid(0,1);
    // Shallow, faceted dome. Meridians meet above the projecting bay.
    const point=(i: number,j: number)=>{
      const a=i*Math.PI/8,b=j*Math.PI/6;
      return [x-2.99*Math.cos(a)*Math.cos(b),H+2.55*Math.sin(b),.12+.84*Math.sin(a)*Math.cos(b)];
    };
    for(let i=0;i<8;i++) for(let j=0;j<3;j++) {
      const q=[point(i,j),point(i+1,j),point(i+1,j+1)];
      if(j<2) q.push(point(i,j+1));
      emit(q,metal,2);
    }
    for(const d of [-1,0,1]) {
      const z=d ? .94 : 1.04;
      bow(x+d*1.52,H+.94,.46,.46,z,trim,1,true);
      bow(x+d*1.52,H+.94,.32,.32,z+.09,glass,1,true);
    }
    for(let i=4;i<=7;i++) {
      const u=mid(i-1,i);
      slab(u-.19,u+.19,Y[1]+.11,H-.25,.29,trim,1);
    }
    rect(X[4]-1.5,X[6]+1.5,H,H+.81,.1,trim,2);
    bow(X[5],H+.81,1.22,1.1,.1,trim,2);
    bow(X[5],H+.87,.61,.61,.23,base,1,true);
    high=H+2.55;
  }
  return high;
})),(function returnElevation(h: FacadeHouse,w: number,H: number,passage: PassageAt,emit: EmitFace) {
  const {wall,base,trim,profile:{levels,courses},ends}=h;
  const Y=h.y.map((v: number)=>v*H),X=h.x.map((v: number)=>v*w);
  const shade=(c: number[],k: number)=>c.map((x: number)=>Math.min(255,Math.round(k*x)));
  const shadow=shade(base,.65),light=shade(trim,1.08);
  function rect(l: number,r: number,b: number,t: number,d: number,c: number[],lod=0) {
    if(r-l>.035&&t-b>.035) emit([[l,b,d],[r,b,d],[r,t,d],[l,t,d]],c,lod);
  }
  rect(0,w,Y[1],H,0,wall,2);
  const open=passage!=null,center=open?passage:h.gate==null?null:h.gate*w;
  // Extra 6 cm clears the 5 cm packing grid, including diagonal walls.
  const radius=open?(h.narrow?1.26:1.86):center==null?0:Math.min(1.38,center-.12,w-center-.12);
  function band(b: number,t: number,d: number,c: number[],lod=0) {
    if(center==null) rect(0,w,b,t,d,c,lod);
    else {
      rect(0,center-radius,b,t,d,c,lod);
      rect(center+radius,w,b,t,d,c,lod);
    }
  }
  band(0,Y[1],0,base,2);
  band(.04,.44,.085,shadow);
  band(.44,.55,.13,trim);
  if(center!=null) {
    const rise=radius*.55,top=open?(h.narrow?3.06:3.96):Math.min(3.35,Y[1]-.28);
    const spring=top-rise,n=10;
    const arc=(i: number,d: number,k=0)=>{
      const a=(i-.5)*Math.PI/n,scale=1/Math.cos(Math.PI/(2*n));
      return [center-(radius+k)*scale*Math.cos(a),spring+(rise+k)*scale*Math.sin(a),d];
    };
    const pad=Math.min(.17,center-radius,w-center-radius);
    for(let i=1;i<n;i++) {
      const a=arc(i,0),b=arc(i+1,0);
      emit([a,b,[b[0],Y[1],0],[a[0],Y[1],0]],base,2);
      emit([arc(i,0),arc(i+1,0),arc(i+1,.18),arc(i,.18)],shadow,1);
      emit([arc(i,.18),arc(i+1,.18),arc(i+1,.18,pad),arc(i,.18,pad)],trim,1);
    }
    for(const s of [-1,1]) {
      const x=center+s*radius;
      rect(Math.min(x,x+s*pad),Math.max(x,x+s*pad),0,arc(1,0)[1],.18,trim,1);
    }
    if(!open) {
      rect(center-radius,center+radius,.01,top+.02,-.16,[73,58,51],2);
      rect(center-.045,center+.045,0,top-.12,-.07,shadow);
    }
  }
  // A bevel closes the outside gap at a shared convex corner. Project
  // the measured depth of the matching band onto the other face normal.
  for(const [b,t,d,c,level] of courses) {
    if(open&&b<(h.narrow?3.06:3.96)) continue;
    rect(0,w,b,t,d,c,level===0?0:1);
    for(const [end,along,out] of ends) {
      const x=end?w:0,u=x+along*d,z=out*d;
      const q=[[x,b,d],[u,b,z],[u,t,z],[x,t,d]];
      emit(end?q:q.reverse(),c,level===0?0:1);
    }
  }
  if(!courses.length) rect(0,w,H-.27,H,.29,trim,1);
  if(h.surface==='rusticated')
    for(let b=.9;b<Y[1]-.34;b+=.45) band(b,b+.065,.065,shade(base,.74));
  for(let j=0;j<levels.length;j++) {
    const [bottom,top,width,d,glass,frame]=levels[j],dy=Y[j+1]-Y[j];
    for(let i=0;i<X.length;i++) {
      const x=X[i],door=!j&&h.doors.includes(i);
      const pitch=Math.min(x-(X[i-1]??-x),(X[i+1]??2*w-x)-x);
      const gap=!j&&center!=null?Math.abs(x-center)-radius-.32:Infinity;
      const r=Math.min(pitch*.32,width/2,gap,x-.23,w-.23-x);
      if(r<.28) continue;
      const a=x-r,b=x+r,s=door?.1:Y[j]+bottom*dy;
      const t=Y[j]+top*dy,bar=t-(t-s)*(door?.23:.31);
      const color=door?[88,65,50]:glass;
      rect(a-.12,b+.12,s-.09,t+.12,d-.08,frame,1);
      rect(a,b,s,t,d,color,2);
      rect(a,b,bar+.055,t-.07,d+.075,shade(glass,1.26));
      rect(a,b,bar-.045,bar+.045,d+.16,frame);
      rect(x-.043,x+.043,s,bar-.045,d+.16,frame);
      if(door) {
        rect(a-.16,b+.16,.015,.1,d+.18,shadow);
        rect(a-.16,b+.16,t+.11,t+.26,d+.14,light);
      } else {
        rect(a-.15,b+.15,s-.15,s-.025,d+.13,light);
        if(j===1&&h.surface!=='brick') rect(a-.17,b+.17,t+.11,t+.235,d+.14,light);
      }
    }
  }
  return H+.35;
}),island as unknown as FacadeRow[],(function weldPacked(mesh: TileMeshBuilder) {
  const {positions: P,normals: N,colors: K,uvs: T,indices: I,vertexCount: n}=mesh;
  const words=(a: ArrayBufferView,stride: number)=>new Uint32Array(a.buffer,a.byteOffset,n*stride);
  const p=words(P,2),normal=words(N,1),tint=words(K,1),uv=words(T,1);
  const map=new Uint32Array(n),table=new Uint32Array(2**Math.ceil(Math.log2(n*2)));
  const mask=table.length-1;
  let count=0;
  for(let i=0;i<n;i++) {
    const a=p[2*i],b=p[2*i+1],c=normal[i],d=tint[i],e=uv[i];
    let h=Math.imul(a,73856093)^Math.imul(b,19349663)^Math.imul(c,83492791)^Math.imul(d,92821)^e;
    let slot=(h^(h>>>16))&mask;
    for(;;slot=(slot+1)&mask) {
      const j=table[slot]-1;
      if(j<0) {
        p[2*count]=a;p[2*count+1]=b;normal[count]=c;tint[count]=d;uv[count]=e;
        map[i]=count;
        table[slot]=++count;
        break;
      }
      if(p[2*j]===a&&p[2*j+1]===b&&normal[j]===c&&tint[j]===d&&uv[j]===e) {
        map[i]=j;
        break;
      }
    }
  }
  for(let i=0;i<I.count;i++) I.a[i]=map[I.a[i]];
  mesh.vertexCount=count;
}));

(function attach(layer: FacadeLayer,rows: CornerRow[],make: MakeLayer,draw: DrawFacade,seen?: (part: unknown)=>void) {
  const own=layer.owner,add=layer.add,groups=new Map<number, CornerSide[]>();
  const line=rows.find((r)=>r.house.part==='line');
  const upper=rows.find((r)=>r.cap);
  for(const {house,host,low,minLod,fraction} of rows) {
    if(fraction!==1)continue;
    const facade=make([house],(h: FacadeHouse,w: number,H: number,p,emit: EmitFace)=>draw(h,w,H,p,(q: number[][],c: number[],l?: number)=>{if(l!>=minLod)emit(q,c,l);}));
    for(const member of ([host,low].filter(Boolean) as WallRef[])) {
      if(!groups.has(member.id))groups.set(member.id,[]);
      groups.get(member.id)!.push({facade,member,host,low,minLod});
    }
  }
  const rings=(table: Buildings,id: number)=>{
    const k=table.firstRing[id],ring=[];
    for(let i=table.ring[k];i<table.ring[k+1];i++)ring.push(table.pointX[i],table.pointY[i]);
    return ring;
  };
  function resolve(table: Buildings,ring: number[],ref: WallRef,facade: BaseLayer) {
    const {id,tile,edge,width,height,passage}=ref;
    if(id<table.firstInTile[tile]||id>=table.firstInTile[tile]+table.countInTile[tile]||
      table.heightQuarters[id]/4!==height||table.flags[id]!==ref.flags||table.style[id]!==ref.style)return;
    const run=facade.owner(table,id,ring,edge);
    if(!run||run.edges.length!==1||Math.abs(run.width-width)>.001||
      (run.passage??null)!==passage)return;
    return run;
  }
  function capValid(table: Buildings,ref: NonNullable<CornerRow['cap']>) {
    const {id,tile,edge,height,flags,style,points,min}=ref,v=rings(table,id);
    if(id<table.firstInTile[tile]||id>=table.firstInTile[tile]+table.countInTile[tile]||
      table.heightQuarters[id]/4!==height||table.baseHeightQuarters[id]/4!==min||table.flags[id]!==flags||
      table.style[id]!==style||table.arch.get(id)?.length)return false;
    return points.flat().every((value,i)=>v[(edge+i)%v.length]===value);
  }
  layer.owner=(table: Buildings,id: number,ring: number[],edge: number)=>{
    const sides=groups.get(id),previous=own(table,id,ring,edge);
    if(upper&&(id===upper.host.id||id===upper.cap!.id)){
      const {cap,host,house}=upper as Required<CornerRow>,f=groups.get(host.id)![0].facade;
      if(previous||!capValid(table,cap)||!resolve(table,rings(table,host.id),host,f))return previous;
      if(id===cap.id)return edge==null||edge===cap.edge?
        {edges:[cap.edge],runs:[],house,covered:true} as unknown as FacadeRun:previous;
    }
    if(!sides||previous&&edge!=null)return previous;
    const runs=previous?[previous]:[],edges=new Set(previous?.edges);
    for(const {member,host,low,facade,minLod} of sides) {
      const match=resolve(table,ring,member,facade);
      if(!match||edges.has(member.edge))return previous;
      if(low) {
        const partner=member===host?low:host;
        const other=own(table,partner.id,rings(table,partner.id));
        const same=own(table,id,ring),base=(member===host?same:other)!;
        if(!line||!same||!other||same.house.address!=='8-19'||other.house.address!=='8-19'||
          base.house.pattern!=='makovkina'||base.house.lowHeight!==low.height||
          Math.abs(base.width-line.host.width)>.001||base.passage!==line.host.passage||
          base.edges.length!==1||base.edges[0]!==line.host.edge||line.host.id!==host.id||
          base.start.some((v,i: number)=>v!==match.end[i])||
          !resolve(table,rings(table,partner.id),partner,facade))return previous;
        if(member===host&&edge==null)runs[0]={...previous!,refine:true};
      }
      edges.add(member.edge);
      runs.push({...match,custom:true,facade,minLod,host:id,covered:member!==host});
    }
    return edge==null?{edges:[...edges],runs,house:runs[0].house} as unknown as FacadeRun:runs.find((r)=>r.edges.includes(edge));
  };
  layer.add=(mesh: TileMeshBuilder,x: number,y: number,H: number,run: FacadeRun)=>{
    if(!run.runs)return add(mesh,x,y,H,run);
    let top=H;
    for(const part of run.runs) {
      if(part.covered)continue;
      const first=mesh.vertexCount;
      if(part.refine) {
        // Only the measured low segment changes. Keep the final 667
        // renderer, original boundary, passage and balcony layout beyond.
        const update=(w: number,h: number,emit: EmitFace)=>{
          draw(line!.house,w,h,null,(p,c,l)=>{if(l!>=line!.minLod)emit(p,c,l);});
          if(seen)seen({...part,first,stop:mesh.vertexCount,height:h,house:line!.house,host:line!.host.id,
            passage:null,width:w,end:part.start.map((v: number,i: number)=>v+(part.end[i]-v)*line!.fraction)});
        };
        top=Math.max(top,add(mesh,x,y,H,{...part,house:{...part.house,update}}));
        continue;
      }
      const t=part.custom?part.facade!.add(mesh,x,y,H,part):add(mesh,x,y,H,part);
      if(part.custom&&seen)seen({...part,first,stop:mesh.vertexCount,height:H});
      top=Math.max(top,t);
    }
    return top;
  };
})(voLayer,center as unknown as CornerRow[],facadeLayer,(function study(h: FacadeHouse,w: number,H: number,passage: PassageAt,emit: EmitFace) {
  const {kind,part,axes,levels:Y,trim,base,wall}=h;
  const bank=kind==='bank',chap=kind==='chap',mak=kind==='mak',waw=kind==='waw';
  const bevel=part==='chamfer',corner=part==='corner',north=part==='north';
  const avenue=mak&&part==='newSide',wood=[83,61,44];
  const union=kind==='union',bosse=kind==='bosse';
  const T=Y.at(-1)!,dark=base.map((v: number)=>Math.round(v*.69)),ink=[50,48,44],glass=[51,70,79];
  const shade=(c: number[])=>c.map((x: number)=>Math.round(x*.83)),stone=shade(trim);
  const rect=(a: number,b: number,l: number,u: number,d: number,c: number[],k=0)=>{
    if(a+.008<b&&l+.008<u)emit([[a,l,d],[b,l,d],[b,u,d],[a,u,d]],c,k);
  };
  function ledge(a: number,b: number,l: number,u: number,d: number,c: number[],k=1) {
    rect(a,b,l,u,d,c,k);
    emit([[a,l,0],[b,l,0],[b,l,d],[a,l,d]],dark,k);
    emit([[a,u,d],[b,u,d],[b,u,0],[a,u,0]],trim,k);
    for(const [x,p,q] of [[a,0,d],[b,d,0]])emit([[x,l,p],[x,l,q],[x,u,q],[x,u,p]],c,k);
  }
  function course(l: number,u: number,d: number,c=trim) {
    const a=h.returns[0]*d,b=w+h.returns[1]*d;
    rect(a,b,l,u,d,c,1);
    emit([[0,l,0],[w,l,0],[b,l,d],[a,l,d]],dark,1);
    if(!mak||d!==.11)emit([[a,u,d],[b,u,d],[w,u,0],[0,u,0]],trim,1);
  }
  function arch(x: number,y: number,r: number,v: number,d: number,c: number[],k=1) {
    const pt=(i: number)=>[x-r*Math.cos(i*Math.PI/8),y+v*Math.sin(i*Math.PI/8),d];
    for(let i=0;i<4;i++) {
      const q=[pt(i),pt(8-i),pt(7-i)];
      if(i<3)q.push(pt(i+1));
      emit(q,c,k);
    }
  }
  const peak=(x: number,y: number,r: number,v: number,d: number,c: number[],k=1)=>emit([[x-r,y,d],[x+r,y,d],[x,y+v,d]],c,k);
  const open=passage!=null,L=passage!-1.87,R=passage!+1.87;
  function band(y: number,t: number,z: number,c: number[],k=0) {
    if(!open||y>=4.07)rect(0,w,y,t,z,c,k);
    else {rect(0,L,y,t,z,c,k);rect(R,w,y,t,z,c,k);}
  }
  band(0,Y[1],0,waw?wall:base,2);
  if(bank||chap)rect(0,w,Y[1],Y[2],0,base,2);
  rect(0,w,bank||chap?Y[2]:Y[1],bosse?Y[3]:T,0,wall,2);
  if(bosse) {
    // Three-window mezzanine. The sloping side infills are recessed,
    // preserving the existing ridge while keeping the shoulders low.
    const [[a,d],[b,e]]=h.cap!;
    emit([[a,Y[3],d],[b,Y[3],e],[b,T,e],[a,T,d]],wall,2);
    emit([[a,Y[3],0],[b,Y[3],0],[b,Y[3],e],[a,Y[3],d]],wall,1);
    for(const [x,u] of [[0,a],[b,w]]){
      emit([[x,Y[3],0],[u,Y[3],0],[u,H,-.5],[x,H,-.5]],[93,101,107],2);
    }
    ledge(a-.16,b+.16,T-.16,T,.41,trim);
    arch((a+b)*.5,T,(b-a)*.53,1.48,.13,trim,2);
    arch((a+b)*.5,T,(b-a)*.46,1.21,.21,wall,1);
    for(const x of [w*.2,w*.8]) {
      peak(x,Y[3],4.7,1.62,.16,trim,2);
      peak(x,Y[3]+.15,3.8,1.19,.25,wall);
    }
  }
  if(union&&open) {
    rect(L,R,4.12,Y[1],0,base,2);
    rect(L-.16,R+.16,4.12,4.29,.19,trim,1);
    emit([[L,4.12,-.45],[R,4.12,-.45],[R,4.12,.19],[L,4.12,.19]],dark,1);
    for(const x of [L,R]) {
      const d=x===L?-.18:.18;
      rect(Math.min(x,x+d),Math.max(x,x+d),0,4.12,.19,trim,1);
      emit([[x,0,-.45],[x,0,.19],[x,4.12,.19],[x,4.12,-.45]],dark,1);
    }
  }else if(open) {
    // Circumscribed vault, including tolerance for the game's 5 cm grid.
    const delta=Math.PI/10,point=(i: number,r: number,z: number)=>{
      const t=delta*(i-.5),s=1/Math.cos(delta/2);
      return [passage-(1.87+r)*Math.cos(t)*s,3+(1+r)*Math.sin(t)*s,z];
    };
    for(let i=1;i<10;i++) {
      const a=point(i,0,0),b=point(i+1,0,0);
      emit([a,b,[b[0],Y[1],0],[a[0],Y[1],0]],base,2);
      emit([point(i,0,.19),point(i+1,0,.19),point(i+1,.18,.19),point(i,.18,.19)],trim,1);
      emit([point(i,0,-.45),point(i+1,0,-.45),point(i+1,0,.19),point(i,0,.19)],dark,1);
    }
    const s=point(1,0,0)[1];
    for(const [x,u,v] of [[L,.19,-.45],[R,-.45,.19]]) {
      emit([[x,0,u],[x,0,v],[x,s,v],[x,s,u]],dark,1);
      rect(x===L?x-.18:x,x===L?x:x+.18,0,s,.19,trim,1);
    }
  }
  if(mak)course(.02,.52,.08,dark);
  else band(.02,.52,.06,dark,1);
  if(union) {
    for(let y=.81;y<T-.35;y+=.42){
      if(Y.some((v: number)=>Math.abs(v-y)<.27))continue;
      if(y<Y[1])band(y,y+.07,.07,shade(base));
      else {
        rect(0,w*.16,y,y+.07,.07,base);
        rect(w*.848,w,y,y+.07,.07,base);
      }
    }
  }
  if(bosse)for(let y=Y[1]+.36;y<Y[2]-.36;y+=.42)
    rect(0,w,y,y+.069,.07,shade(wall));
  if(chap||mak||bank) {
    let row=0;
    for(let y=mak?Y[1]+.45:.74;y<Y[2]-.37;y+=chap ? .45 :.49) {
      if(Math.abs(y-Y[1])<.24)continue;
      if(mak){
        const z=.065;
        rect(h.returns[0]*z,w+h.returns[1]*z,y,y+.065,z,base);
        for(let x=++row%2?.59:1.18;x<w-.1;x+=1.18)
          rect(x,x+.061,y-.42,y,z,base);
      }else band(y,y+.065,.065,shade(base));
    }
  }
  for(const [l,u,d] of h.profile.courses)course(l,u,d,mak&&d===.11?stone:trim);
  if(!mak) {
    rect(0,w,Y[2]-.26,Y[2]-.08,.12,dark,1);
    rect(0,w,Y[2]-.08,Y[2]+.11,.25,trim,1);
  }
  if(mak) {
    // Both sides use the same mitre even on the recessed flashing.
    const [a,b]=h.returns;
    emit([[0,T,0],[w,T,0],[w-.5*b,H,-.5],[-.5*a,H,-.5]],[104,105,101],2);
  }
  function column(x: number,a: number,b: number,r: number,z: number,c: number[]) {
    for(let i=0;i<6;i++) {
      const pt=(j: number,y: number)=>[x-r*Math.cos(j*Math.PI/6),y,z+r*Math.sin(j*Math.PI/6)];
      emit([pt(i,a),pt(i+1,a),pt(i+1,b),pt(i,b)],i<2?shade(c):c,1);
    }
    for(const y of [a,b-.19])ledge(x-r-.096,x+r+.096,y,y+.19,z+r+.08,trim);
    if(waw)for(let y=a+.4;y<b-.3;y+=.54)
      rect(x-r-.035,x+r+.035,y,y+.105,z+r+.076,stone);
  }
  function balcony(a: number,b: number,y: number,rounded=false) {
    const z=1.09;
    const points=rounded?[[a,.15],[a+.12,.7],[a+.5,z],[b-.5,z],[b-.12,.7],[b,.15]]:[[a,z],[b,z]];
    for(let i=1;i<points.length;i++) {
      const [x,A]=points[i-1],[u,B]=points[i];
      const strip=(l: number,t: number,c: number[])=>emit([[x,l,A],[u,l,B],[u,t,B],[x,t,A]],c,1);
      strip(y-.17,y,trim);
      strip(y+.83,y+.92,ink);
      emit([[x,y-.17,0],[u,y-.17,0],[u,y-.17,B],[x,y-.17,A]],dark,1);
      emit([[x,y,A],[u,y,B],[u,y,0],[x,y,0]],trim,1);
      const n=Math.max(1,Math.round((u-x)/.18));
      const post=(f: number,h: number)=>[x+(u-x)*f,h,A+(B-A)*f];
      for(let j=0;j<n;j++)
        emit([post(j/n,y),post((j+.36)/n,y),post((j+.36)/n,y+.83),post(j/n,y+.83)],ink,j%3?0:1);
    }
    for(const [x,d] of [[a,.35],[b,-.35]]) {
      const u=x+d;
      emit([[u-.114,y-.78,.13],[u+.114,y-.78,.13],[u+.114,y-.175,.84],[u-.114,y-.175,.84]],stone,1);
    }
  }
  function pane(x: number,r: number,l: number,t: number,cap: number,door: boolean,rich=false) {
    const c=door?(mak&&!avenue?[69,67,61]:[70,57,46]):glass;
    const d=t-cap;
    rect(x-r-.11,x+r+.11,l-.06,d+(cap?0:.1),.15,trim,1);
    rect(x-r,x+r,l,d,.23,c,2);
    if(mak&&door&&avenue)rect(x-r+.09,x+r-.09,l+(t-l)*.41,d-.09,.31,glass,1);
    if(cap) {
      arch(x,d,r+.11,cap+.11,.15,trim,1);
      arch(x,d,r,cap,.23,c,2);
    }
    const transom=cap?d-.09:l+(d-l)*.71;
    if(mak){
      if(!door||avenue){
        const low=door?l+(t-l)*.41:l;
        rect(x-.042,x+.042,low,d,.4,wood);
        for(const v of (door?[.55]:[.34,.69])){
          const y=low+(d-low)*v;
          rect(x-r,x-.042,y,y+.073,.4,wood);
          rect(x+.042,x+r,y,y+.073,.4,wood);
        }
      }
      if(!door)rect(x-r-.15,x+r+.15,l-.13,l-.05,.32,trim,1);
      return;
    }
    rect(x-r,x+r,transom,transom+.076,.31,stone,0);
    rect(x-.037,x+.037,l,transom,.31,stone,0);
    if(rich)for(const sign of [-1,1]) {
      const u=x+sign*r*.58;
      rect(u-.036,u+.036,l,d,.31,stone,0);
    }
    if(!door)rect(x-r-.15,x+r+.15,l-.13,l-.05,.32,trim,1);
  }
  const entryAxes=h.entries.filter((t: number)=>t>.04&&t<.96).map((t: number)=>[axes[0].reduce((best: number,v: number,i)=>
    Math.abs(t-v)<Math.abs(t-axes[0][best])?i:best,0),t]);
  for(let j=0;j<axes.length;j++) {
    const row=axes[j],dh=Y[j+1]-Y[j];
    for(let i=0;i<row.length;i++) {
      const door=!j&&(mak?h.doors.includes(i)&&[i,row[i]]:entryAxes.find(([k])=>k===i));
      const x=w*(door?door[1]:row[i]);
      const half=Math.min(x-(i?row[i-1]*w:-x),(i+1<row.length?row[i+1]*w:2*w-x)-x);
      const margin=open&&!j?Math.abs(x-passage)-2.11:Infinity;
      const r=Math.min(margin,half*(bank&&j<2||bosse&&!j ? .357 :waw ? .307 :.271),waw?1.32:1.39);
      if(r<.34)continue;
      const bay=union&&j&&i===row.length-1;
      if(bay&&j<3)continue;
      const pair=waw&&part==='south'&&j>=3;
      const lobby=waw&&(!j&&((corner&&i>=1&&i<=3)||(part==='south'&&i===0)));
      const terrace=(waw&&j===3&&north&&i===5)||(corner&&j===1&&i>0&&i<4)||
        (avenue&&j===1&&h.balconies.some(([a,b])=>2*i===a+b))||(chap&&!bevel&&j===2&&2*i===row.length-1)||bay;
      const a=Y[j]+(door||lobby||terrace ? .12 :dh*.2),t=Y[j]+dh*(j ? .776 :.742);
      const arc=waw&&j<2||bank&&j===1;
      if(mak&&h.blind?.includes(i)) {
        rect(x-r-.11,x+r+.11,a-.06,t+.1,.15,trim,1);
        rect(x-r,x+r,a,t,.23,wall,2);
      }else if(pair)for(const sign of [-1,1])pane(x+sign*r*.566,r*.38,a,t,0,false);
      else pane(x,r,a,t,arc?Math.min(r*.85,dh*.29):0,(door||terrace||lobby) as boolean,bank&&j<2||bosse&&!j);
      if(bosse&&j===2) {
        rect(x-r-.17,x+r+.17,t+.11,t+.26,.25,trim,1);
        rect(x-.18,x+.18,t-.06,t+.31,.35,trim);
        for(const s of [-1,1]) {
          const v=x+s*(r+.18);
          rect(v-.058,v+.058,a-.1,t+.27,.25,trim);
        }
      }
      if(union&&j>0&&j<3&&i>=1&&i<row.length-2){
        const v=w*(row[i]+row[i+1])/2;
        rect(v-.126,v+.126,Y[j]+.19,Y[j+1]-.17,.13,trim,1);
        rect(v-.183,v+.183,Y[j+1]-.32,Y[j+1]-.15,.23,trim,1);
        rect(x-r,x+r,a-.51,a-.28,.12,stone);
      }
      if(mak&&!j&&!door)rect(x-r,x+r,.59,a-.21,.14,stone,0);
      if(chap&&j===2&&!bevel) {
        rect(x-r-.2,x+r+.2,t+.12,t+.26,.25,trim,1);
        if(i%2===0)peak(x,t+.26,r+.22,.31,.23,trim,1);
      }
      if(waw&&j===2) {
        rect(x-r-.17,x+r+.17,t+.11,t+.26,.28,trim,1);
        rect(x-r*.68,x+r*.68,a-.55,a-.28,.13,stone);
      }
      if(mak&&j===1)rect(x-r-.1,x+r+.1,t+.13,t+.25,.22,trim);
      if(half>1.6&&!door&&j===0&&bank)rect(x-.17,x+.17,t+.095,t+.29,.25,stone);
    }
  }
  let top=bosse?T+1.48:H;
  if(waw) {
    // Measured axis counts in the act differ between the five floors.
    const n=corner?5:north?12:9;
    for(let i=1;i<n;i++) {
      const x=w*i/n;
      column(x,.53,Y[2]-.26,.22,.21,wall);
      if(corner) {
        rect(x-.2,x+.2,Y[2]+.11,Y[4],.15,stone,1);
        arch(x,Y[4],.37,.46,.24,trim,1);
      }
    }
    if(north) {
      balcony(w*.442,w*.558,Y[3]+.025,true);
      const x=w*.5;
      arch(x,T,4.7,1.66,.08,wall,2);
      arch(x,T,2.1,1.32,.16,stone,1);
      peak(x,T,.83,1.06,.24,trim);
      top=T+1.66;
    } else if(corner) {
      for(let i=1;i<4;i++) {
        const x=w*(i+.5)/5;
        balcony(x-1.23,x+1.23,Y[1]+.01);
      }
      rect(.21,w-.21,T,T+1.48,.06,wall,2);
      rect(.1,w-.1,T+1.48,T+1.63,.19,trim,1);
      for(const x of [.48,w-.48])rect(x-.17,x+.17,T,T+1.46,.21,stone,1);
      arch(w*.5,T,1.14,1.23,.18,stone,1);
      top=T+1.63;
    }
  } else if(union) {
    const x=passage!;
    for(let j=1;j<=2;j++){
      const r=j===1?1.57:1.12,z=j===1?1.06:1.18;
      const a=Y[j]+.22,b=Y[j+1]-.15;
      rect(x-r,x+r,a,b,z,wall,2);
      for(const s of [-1,1]){
        const v=x+s*1.57,u=x+s*r;
        emit([[v,a,0],[u,a,z],[u,b,z],[v,b,0]],stone,1);
        rect(u-.113,u+.113,a,b,z+.09,trim,1);
        const t=x+s*.47;
        rect(t-.38,t+.38,a+.43,b-.38,z+.09,glass,2);
        rect(t-.039,t+.039,a+.43,b-.38,z+.18,trim);
        rect(t-.38,t+.38,b-.99,b-.91,z+.18,trim);
      }
      emit([[x-1.57,a,0],[x+1.57,a,0],[x+r,a,z],[x-r,a,z]],dark,1);
      ledge(x-r-.15,x+r+.15,b,Y[j+1],z+.15,trim);
    }
    balcony(x-1.64,x+1.64,Y[3]+.2,true);
    for(let u=.33;u<w-.1;u+=.81)rect(u-.11,u+.11,T-.5,T-.29,.33,trim);
  } else if(chap&&!bevel) {
    const x=w*.5,r=w*.233;
    peak(x,T,r,2.82,.13,trim,2);
    peak(x,T+.13,r-1.6,2.25,.214,wall,1);
    ledge(x-r-.17,x+r+.17,T,T+.19,.53,trim);
    balcony(x-2.41,x+2.41,Y[2]+.025);
    top=T+2.82;
  } else if(bank) {
    const right=part==='right',towards=(d: number)=>right?w-d:d;
    for(let j=0;j<10;j++) {
      const x=towards(j*w/10+.25);
      if(j<3)column(x,Y[3]+.02,T-.32,.18,.22,trim);
      else rect(x-.145,x+.145,Y[3],T-.31,.19,trim,1);
    }
    const a=towards(.28),b=towards(w*.222);
    balcony(Math.min(a,b),Math.max(a,b),Y[3]+.025,true);
    rect(0,w,T+.58,T+.73,.14,trim,1);
    for(let i=0;i<36;i++) {
      const x=(i+.5)*w/36;
      rect(x-.085,x+.085,T,T+.58,.14,stone,i%3?0:1);
    }
    top=T+.73;
  } else if(avenue) {
    for(const [a,b] of h.balconies) {
      balcony(w*axes[1][a]-.47,w*axes[1][b]+.47,Y[1]+.022);
    }
    const left=h.projection![0],right=h.projection!.at(-1)!,q=axes[1];
    const A=w*(q[left-1]+q[left])*.5,B=w*(q[right]+q[right+1])*.5;
    const x=(A+B)*.5,r=(B-A)*.5;
    for(const u of [A,B])for(let j=0;j<3;j++){
      const l=j?Y[j]:.53,t=Y[j+1]-.31;
      rect(u-.23,u+.23,l,t,.16,wall,1);
      rect(u-.18,u+.18,l+.24,t-.25,.25,j?stone:base);
      for(const y of [l,t-.19])rect(u-.29,u+.29,y,y+.19,.28,trim,1);
    }
    arch(x,T,r,1.33,.14,trim,2);
    arch(x,T,r-.36,1.09,.21,wall,1);
    rect(A-.1,B+.1,T,T+.17,.31,trim,1);
    for(let i=-1;i<=1;i++) {
      const u=x+i*r*.48,z=i?.63:.94;
      rect(u-r*.18,u+r*.18,T+.22,T+z,.31,stone,1);
      rect(u-r*.18+.1,u+r*.18-.1,T+.29,T+z-.08,.4,wall);
    }
    for(let i=-10;i<=10;i++) {
      const t=i/11,u=x+t*r,y=T+1.2*Math.sqrt(1-t*t);
      rect(u-.087,u+.087,y-.1,y+.04,.31,trim);
    }
  }
  return top;
}));
