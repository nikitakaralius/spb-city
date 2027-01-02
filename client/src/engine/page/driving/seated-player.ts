import { Vector3 } from 'three';
import { makeSkin, PosedPerson } from '../people/skeleton.ts';
import { LOOKS } from '../people/player-looks.ts';
import type { BodyData } from './cabin-geometry.ts';

// Use the same meshes, face, hair, clothes and joints as the walking players.
// Bake once per outfit and pose. No CPU skinning is needed while driving.
export const lookIndex = (id:number) => (Math.max(0,id) % LOOKS.length);

export function seatedPlayer(index:number, driver:boolean):BodyData {
  const look = LOOKS[index];
  const [mesh, palette] = makeSkin({
    ...look, x:index, shoes:'#15161a', leftHandPose:driver?1:0, rightHandPose:driver?1:0,
  }, 1);
  // Hip at the cushion origin. Hands at the rim for the driver, on the lap
  // for riders. A fixed pelvis keeps the free feet from shifting the torso.
  const arm = driver ? [38,-8,0] : [12,-13,0];
  const actor = new PosedPerson({set() {}}, {
    height:1.66+(look.height-1.77)*.42,
    pose:{free:true, dy:-.925,torso:[-3,0,0],head:[3,0,0],
      leftLeg:[105,2],rightLeg:[104,2],leftKnee:73,rightKnee:71,
      leftArm:arm,rightArm:arm,leftElbow:driver?76:69,rightElbow:driver?76:68},
  });
  const position=new Float32Array(mesh.positions.length);
  const normal=new Float32Array(position.length);
  const color=new Float32Array(mesh.paint.length);
  const aHub=new Float32Array(position.length);
  // Raw hand bones 20/21 use the pose's left and right wrist matrices.
  const bone=(i:number)=>actor.boneMatrices[i===20 ? 13 : i===21 ? 14 : i];
  const p=new Vector3(), q=new Vector3();
  for(let i=0,j=0;i<position.length;i+=3,j+=4){
    const first=bone(mesh.b[i]), second=bone(mesh.b[i+1]), blend=mesh.b[i+2];
    p.fromArray(mesh.positions,i).applyMatrix4(first);
    if(blend) p.lerp(q.fromArray(mesh.positions,i).applyMatrix4(second),blend);
    // The avatar's local left is the vehicle's negative right.
    position[i]=-p.x; position[i+1]=p.y; position[i+2]=p.z;
    p.fromArray(mesh.normals,i).transformDirection(first);
    if(blend) p.lerp(q.fromArray(mesh.normals,i).transformDirection(second),blend).normalize();
    normal[i]=-p.x; normal[i+1]=p.y; normal[i+2]=p.z;
    const rgb=palette[mesh.paint[j]] ?? palette[0]!;
    const shade=mesh.paint[j+2];
    color[j]=rgb[0]*shade; color[j+1]=rgb[1]*shade; color[j+2]=rgb[2]*shade;
  }
  // The coordinate reflection changes winding.
  const indexBuffer=new Uint32Array(mesh.indices);
  for(let i=0;i<indexBuffer.length;i+=3) {
    const b=indexBuffer[i+1];
    indexBuffer[i+1]=indexBuffer[i+2]; indexBuffer[i+2]=b;
  }
  return {position,normal,color,aHub,index:indexBuffer};
}
