import {
  BELOW_GROUND,
  RADIANS_PER_DEGREE,
  actorToWorldSpace,
  headingDegrees,
  mirrorHandPose,
  poseWithHands,
  sceneHash,
  setBoneToHand,
  shiftHandPose,
} from '../scene-kit.ts';
import { handPoses } from '../scene-kit/hand-poses.ts';
import { makeHandPose } from '../scene-kit/kit.ts';
import { blendPoses, makeWalkPose, namedPoses } from '../../people/pose-library.ts';
import { smoothStepPose } from '../../people/pose-math.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { fract, lerp } from '../../../shared/math/scalar.ts';
import type { Scene } from '../scene-engine.ts';
import type { Bone, PersonSpec } from '../scene-engine/stage.ts';
import type { PosedPerson } from '../../people/figure.ts';

/** ловит деньги вокруг своего места */
interface Catcher extends PosedPerson {
  homeX?: number;
  homeZ?: number;
}

/** сценка: самолётики из пятитысячных из башни Дома Зингера */
export const zingerMoneyScene: Scene = {
  id: 'money',
  title: 'Деньги из башни Зингера',
  words: 'дом зингера дом книги пятитысячные купюры самолётики невский',
  x: 567.5,
  y: -388.5,
  yaw: 155,
  near: 85,
  see: 260,
  r: 64,
  clear: 9,
  size: 36,
  from: [584.5, -399.5, 314, 13],
  note: 'Май 2012-го, День города. Из башни Дома Зингера на набережную летели самолётики с пятитысячными, внизу за них дрались. Всё так и было.',
  build(stage) {
    const noteTexture = stage.paintTexture(300, 140, (painter, canvasWidth: number, canvasHeight: number) => {
      painter.fillStyle = '#c8431f';
      painter.fillRect(0, 0, canvasWidth, canvasHeight);
      painter.fillStyle = '#ee7a45';
      painter.fillRect(9, 9, canvasWidth - 18, canvasHeight - 18);
      painter.fillStyle = '#f6b98a';
      painter.beginPath();
      painter.arc(66, 70, 40, 0, 7);
      painter.fill();
      painter.fillStyle = '#d9572c';
      painter.fillRect(122, 96, 150, 8);
      painter.fillRect(122, 110, 110, 8);
      painter.fillStyle = '#8c1f10';
      painter.font = '900 70px Arial,sans-serif';
      painter.fillText('5000', 112, 84);
    });
    const [towerX, towerZ] = stage.at(566.3, -377.6);
    const [aheadX, aheadZ] = stage.at(566.3 + Math.sin(112.5 * RADIANS_PER_DEGREE), -377.6 + Math.cos(112.5 * RADIANS_PER_DEGREE));
    const dirX = aheadX - towerX;
    const dirZ = aheadZ - towerZ;
    const facingYaw = headingDegrees(dirX, dirZ);
    const windowDistance = 5.02;
    const windowX = towerX + dirX * windowDistance;
    const windowZ = towerZ + dirZ * windowDistance;
    const windowHeight = 28.5;
    const atWindow = (forward: number, sideways = 0) => ({
      x: windowX + dirX * forward - dirZ * sideways,
      z: windowZ + dirZ * forward + dirX * sideways,
    });
    stage.mesh(
      {
        ...atWindow(0.3),
        y: windowHeight,
        a: facingYaw,
        scale: 1.25,
      },
      (frameMesh) => {
        const frameColor = [0.05, 0.09, 0.08, 0.1];
        frameMesh.box(0, 0.05, 0, 2.1, 2.5, 0.06, [0.8, 0.62, 0.36, 0.7]);
        for (const side of [-1, 1]) {
          frameMesh.box(side * 1.05, 0, 0.05, 0.12, 2.6, 0.16, frameColor);
        }
        frameMesh.box(0, 2.5, 0.05, 2.22, 0.12, 0.16, frameColor);
        frameMesh.box(0, -0.06, 0.18, 2.3, 0.12, 0.5, frameColor);
        frameMesh.box(0, -0.75, 0.62, 2.1, 1.47, 0.05, frameColor);
        frameMesh.box(0, -0.75, 0.34, 2.1, 0.05, 0.56, frameColor);
        for (const side of [-1, 1]) {
          frameMesh.box(side * 1.03, -0.75, 0.34, 0.05, 1.47, 0.56, frameColor);
        }
        frameMesh.box(-0.6, 0.1, 0.035, 0.5, 1.6, 0.02, [0.2, 0.13, 0.09, 0]);
        frameMesh.box(0.6, 1.3, 0.035, 0.6, 0.5, 0.02, [0.12, 0.2, 0.3, 0.7]);
      },
    );
    for (const sashSide of [-1, 1]) {
      stage.mesh(
        {
          ...atWindow(0.4, sashSide * 1.35),
          y: windowHeight + 0.05,
          a: facingYaw + sashSide * 68,
          scale: 1.25,
        },
        (sashMesh) => {
          const sashColor = [0.05, 0.09, 0.08, 0.1];
          const sashCenter = sashSide * 0.5;
          sashMesh.box(sashCenter, 0, 0, 1, 0.08, 0.06, sashColor);
          sashMesh.box(sashCenter, 2.36, 0, 1, 0.08, 0.06, sashColor);
          sashMesh.box(sashCenter - 0.48, 0, 0, 0.07, 2.4, 0.06, sashColor);
          sashMesh.box(sashCenter + 0.48, 0, 0, 0.07, 2.4, 0.06, sashColor);
          sashMesh.box(sashCenter, 0.06, 0, 0.92, 2.3, 0.02, [0, 0, 0, 0.3]);
        },
      );
    }
    const thrower = stage.man({
      ...atWindow(0.72),
      a: facingYaw,
      y: windowHeight - 0.7,
      top: '#08080a',
      pants: '#08080a',
      hair: '#15100c',
      height: 2.75,
      solid: false,
    });
    const noteCount = 76;
    const planeCount = 10;
    const noteBones: Bone[] = [];
    const planeBones: Bone[] = [];
    const planeColor = stage.color('#ff8a4a');
    const planeShade = stage.color('#d9552a');
    for (let i = 0; i < noteCount; i++) {
      const noteBone = stage.bone(BELOW_GROUND);
      stage.panel(
        {
          bone: noteBone,
          y: -0.17,
          z: 0.004,
        },
        0.74,
        0.34,
        noteTexture,
      );
      stage.panel(
        {
          bone: noteBone,
          y: -0.17,
          z: -0.004,
          a: 180,
        },
        0.74,
        0.34,
        noteTexture,
      );
      noteBones.push(noteBone);
    }
    for (let i = 0; i < planeCount; i++) {
      const planeBone = stage.bone(BELOW_GROUND);
      stage.mesh(
        {
          bone: planeBone,
        },
        (planeMesh) => {
          const addTriangle = (tipA: number[], tipB: number[], tipC: number[], color: number[]) => {
            const normal = [0, 1, 0];
            const vertexIds = [tipA, tipB, tipC].map((point) => planeMesh.addVertex(point, normal, [...color, 0]));
            planeMesh.indices.push(vertexIds[0], vertexIds[1], vertexIds[2]);
          };
          addTriangle([0, 0, 0.42], [-0.3, 0.1, -0.34], [-0.03, 0.05, -0.34], planeColor);
          addTriangle([0, 0, 0.42], [0.03, 0.05, -0.34], [0.3, 0.1, -0.34], planeColor);
          addTriangle([0, 0, 0.42], [-0.03, 0.05, -0.34], [0, -0.14, -0.34], planeShade);
          addTriangle([0, 0, 0.42], [0, -0.14, -0.34], [0.03, 0.05, -0.34], planeShade);
        },
      );
      planeBones.push(planeBone);
    }
    const addCatcher = (x: number, z: number, look: PersonSpec) => {
      const catcher: Catcher = stage.man({
        x,
        z,
        pose: 'up',
        ...look,
      });
      catcher.homeX = x;
      catcher.homeZ = z;
      return catcher;
    };
    const jumpers = [
      addCatcher(-4.6, 0.6, {
        top: '#8a2b22',
        pants: '#2b3a55',
        a: 200,
      }),
      addCatcher(-1.7, 1.9, {
        isFemale: 1,
        top: '#d8a13a',
        long: 1,
        a: 170,
      }),
      addCatcher(3.9, 1.2, {
        top: '#2f6f8f',
        hat: 'cap',
        hatc: '#1b1b1f',
        a: 190,
      }),
      addCatcher(1.2, -1.5, {
        top: '#e9e4d8',
        pants: '#1d1f26',
        a: 180,
      }),
    ];
    const tugLeft = addCatcher(-0.75, 2.3, {
      top: '#3f7a45',
      fat: 0.5,
      bald: 1,
      a: -90,
    });
    const tugRight = addCatcher(0.65, 2.3, {
      top: '#22242c',
      coat: 1,
      a: 90,
    });
    const boxerLeft = addCatcher(5.6, 1.9, {
      top: '#5a2f6b',
      a: -90,
    });
    const boxerRight = addCatcher(6.7, 1.9, {
      top: '#c9c3b5',
      a: 90,
    });
    const collector = addCatcher(-3.1, 2.6, {
      isFemale: 1,
      top: '#b8486a',
      pants: '#22242c',
      a: 150,
    });
    const oldWoman = addCatcher(-6.6, 2.4, {
      isFemale: 1,
      top: '#6a5a8a',
      skirt: 2,
      skirtc: '#3b3550',
      hat: 'hood',
      hatc: '#d9d2c4',
      height: 1.55,
      a: 180,
      rightHandPose: 1,
    });
    const filmer = addCatcher(7.8, 0.2, {
      phone: 1,
      top: '#e07b2c',
      hat: 'beanie',
      hatc: '#222a38',
      a: 140,
    });
    const umbrella = stage.bone();
    stage.mesh(
      {
        bone: umbrella,
      },
      (umbrellaMesh) => {
        umbrellaMesh.cylinder(
          0,
          -0.12,
          0,
          [
            [0.014, 0],
            [0.014, 0.95],
          ],
          [0.05, 0.05, 0.06, 0.1],
          6,
        );
        umbrellaMesh.cylinder(
          0,
          0.35,
          0,
          [
            [0.03, 0],
            [0.34, 0.16],
            [0.6, 0.42],
          ],
          [0.45, 0.03, 0.12, 0],
          10,
        );
      },
    );
    const tornNote = stage.bone();
    stage.panel(
      {
        bone: tornNote,
        y: -0.14,
        two: 1,
      },
      0.6,
      0.28,
      noteTexture,
    );
    const spareNote = stage.bone(BELOW_GROUND);
    stage.panel(
      {
        bone: spareNote,
        y: -0.14,
        two: 1,
      },
      0.6,
      0.28,
      noteTexture,
    );
    const windupPose = {
      torso: [20, -26, 0],
      rightArm: [128, 28, 0],
      rightElbow: 84,
      leftArm: [52, 18, 0],
      leftElbow: 26,
      head: [16, 0, 0],
      free: 1,
      leftLeg: [-34, 0],
      rightLeg: [-34, 0],
    };
    const releasePose = {
      torso: [42, 22, 0],
      rightArm: [78, 14, 0],
      rightElbow: 4,
      leftArm: [40, 30, 0],
      leftElbow: 30,
      head: [20, 0, 0],
      free: 1,
      leftLeg: [-34, 0],
      rightLeg: [-34, 0],
    };
    return {
      tick(time: number) {
        const isRunning = time >= 0;
        const elapsed = Math.max(0, time);
        {
          const cycle = fract(elapsed / 1.7);
          thrower.pose(
            isRunning
              ? blendPoses(windupPose, releasePose, cycle < 0.5 ? smoothStepPose(cycle, 0.2, 0.42) : 1 - smoothStepPose(cycle, 0.6, 0.95))
              : blendPoses(windupPose, releasePose, 0.6),
          );
        }
        noteBones.forEach((noteBone, i) => {
          const noteTime = isRunning ? elapsed + 6 - (i / noteCount) * 15 * 0.92 : -1;
          if (noteTime < 0) {
            return noteBone.set(BELOW_GROUND);
          }
          const round = Math.floor(noteTime / 15);
          const age = noteTime - round * 15;
          const seed = i + round * noteCount;
          const noise = (salt: number) => sceneHash(seed, salt);
          const fallSpeed = 2.55 + noise(3) * 0.8;
          const height = 31 - fallSpeed * age;
          const flightTime = Math.min(age, 30.97 / fallSpeed);
          const drift = smoothStepPose(flightTime, 0.8, 10.8);
          const launchReach = 1.9 + 6 * smoothStepPose(flightTime, 0, 1.7);
          const landing =
            noise(9) < 0.6 ? stage.at(575 + noise(1) * 9.5, -374 - noise(4) * 18) : [(noise(1) - 0.5) * 15, -2.4 + noise(4) * 6];
          const noteX =
            lerp(windowX + dirX * launchReach, landing[0], drift) +
            0.7 * Math.sin(flightTime * 1.5 + noise(2) * 6) * Math.min(1, flightTime);
          const noteZ =
            lerp(windowZ + dirZ * launchReach, landing[1], drift) +
            0.35 * Math.sin(flightTime * 1.9 + noise(5) * 6) * Math.min(1, flightTime);
          const fade = age > 15 - 0.5 ? (15 - age) * 2 : Math.min(1, age * 3 + 0.2);
          if (height > 0.03) {
            noteBone.set({
              x: noteX,
              y: height,
              z: noteZ,
              pitch: age * (90 + noise(6) * 160),
              roll: 40 * Math.sin(age * 2.1 + noise(7) * 6),
              a: noise(8) * 360 + age * 70,
              scale: fade * 1.35,
            });
          } else {
            noteBone.set({
              x: noteX,
              y: 0.03 + i * 0.0008,
              z: noteZ,
              pitch: -90,
              a: noise(8) * 360,
              scale: Math.max(0.0001, fade),
            });
          }
        });
        planeBones.forEach((planeBone, i) => {
          const planeTime = isRunning ? elapsed + 5 - i * 1.35 : -1;
          if (planeTime < 0) {
            return planeBone.set(BELOW_GROUND);
          }
          const round = Math.floor(planeTime / 12.5);
          const age = planeTime - round * 12.5;
          const seed = i + round * planeCount;
          const flightPoint = (t: number) => {
            const swirlRadius = 5 + sceneHash(seed, 1) * 4;
            const turnRate = (sceneHash(seed, 2) < 0.5 ? -1 : 1) * (0.55 + sceneHash(seed, 3) * 0.3);
            const drift = smoothStepPose(t, 0.8, 11.5);
            const launchReach = 2 + 7 * smoothStepPose(t, 0, 1.8);
            return [
              lerp(windowX + dirX * launchReach, 8, drift) + swirlRadius * Math.sin(turnRate * t) * smoothStepPose(t, 0, 2.5),
              31 - 2.4 * t - 0.25 * t * Math.sin(t * 1.7) * 0.3,
              lerp(windowZ + dirZ * launchReach, 0, drift) +
                (3 + swirlRadius * 0.6) * (1 - Math.cos(turnRate * t * 0.9)) * smoothStepPose(t, 0, 1.5) * 0.6,
            ];
          };
          const point = flightPoint(age);
          const nextPoint = flightPoint(age + 0.06);
          const height = Math.max(0.1, point[1]);
          planeBone.set({
            x: point[0],
            y: height,
            z: point[2],
            a: headingDegrees(nextPoint[0] - point[0], nextPoint[2] - point[2]),
            pitch:
              height > 0.11
                ? Math.atan2(point[1] - nextPoint[1], vectorLength(nextPoint[0] - point[0], nextPoint[2] - point[2])) / RADIANS_PER_DEGREE
                : 0,
            roll: height > 0.11 ? 22 * Math.sin(age * 1.3 + i) : 80,
            scale: age > 12.5 - 0.4 ? (12.5 - age) * 4.5 + 0.0001 : 1.9,
          });
        });
        jumpers.forEach((jumper, i) => {
          if (!isRunning) {
            return jumper.at(jumper.homeX!, jumper.homeZ!, 180).pose('up');
          }
          const cycle = fract(elapsed / (1.05 + i * 0.13) + i * 0.3);
          const hop = cycle > 0.3 && cycle < 0.8 ? (cycle - 0.3) * (0.8 - cycle) * 8 : 0;
          const lookUpPose = {
            torso: [16, 0, 0],
            leftKnee: 48,
            rightKnee: 48,
            leftLeg: [30, 4],
            rightLeg: [30, 4],
            leftArm: [-20, 14, 0],
            rightArm: [-20, 14, 0],
            head: [-40, 0, 0],
          };
          jumper
            .at(
              jumper.homeX! + 0.5 * Math.sin(elapsed * 0.5 + i * 2),
              jumper.homeZ! + 0.4 * Math.cos(elapsed * 0.6 + i),
              180 + 50 * Math.sin(elapsed * 0.7 + i * 2),
            )
            .pose({
              ...blendPoses(
                lookUpPose,
                i % 2
                  ? namedPoses.reach
                  : {
                      ...namedPoses.reach,
                      leftArm: [60, 30, 0],
                      leftKnee: 30,
                      leftLeg: [24, 6],
                    },
                smoothStepPose(cycle, 0.12, 0.36) * (1 - smoothStepPose(cycle, 0.78, 0.98)),
              ),
              dy: hop * 0.9,
            });
        });
        {
          const tug = Math.sin(elapsed * 4.2) * (isRunning ? 1 : 0);
          const gripHand = {
            root: 1,
            handPoint: [-0.05, 1.2, 0.4],
            fingerDirection: [0.1, 0.05, 1],
            palmNormal: [1, 0, -0.1],
            elbowDirection: [-0.6, -1, -0.2],
          };
          const pullPose = {
            rightGrip: gripHand,
            leftGrip: mirrorHandPose(gripHand),
            leftLeg: [26, 8],
            rightLeg: [-22, 8],
            leftKnee: 22,
            rightKnee: 16,
          };
          tugLeft.at(-0.78 + tug * 0.22, 2.3, -90).pose({
            ...pullPose,
            torso: [-10 - 14 * tug, 0, 0],
            head: [-6, 0, 10 * tug],
          });
          tugRight.at(0.66 + tug * 0.22, 2.3, 90).pose({
            ...pullPose,
            torso: [-10 + 14 * tug, 0, 0],
            head: [-6, 0, 10 * tug],
          });
          const leftGrip = actorToWorldSpace(tugLeft, [0, 1.2, 0.4]);
          const rightGrip = actorToWorldSpace(tugRight, [0, 1.2, 0.4]);
          tornNote.set({
            x: (leftGrip[0] + rightGrip[0]) / 2,
            y: (leftGrip[1] + rightGrip[1]) / 2,
            z: (leftGrip[2] + rightGrip[2]) / 2,
            scale: 1.35,
          });
        }
        {
          const cycle = fract(elapsed / 1.5);
          const leftPunch = isRunning ? smoothStepPose(cycle, 0.1, 0.26) * (1 - smoothStepPose(cycle, 0.4, 0.7)) : 0;
          const rightRecoil = isRunning ? smoothStepPose(cycle, 0.24, 0.32) * (1 - smoothStepPose(cycle, 0.5, 0.95)) : 0;
          const otherCycle = fract(elapsed / 1.5 + 0.5);
          const rightPunch = isRunning ? smoothStepPose(otherCycle, 0.1, 0.26) * (1 - smoothStepPose(otherCycle, 0.4, 0.7)) : 0;
          const leftRecoil = isRunning ? smoothStepPose(otherCycle, 0.24, 0.32) * (1 - smoothStepPose(otherCycle, 0.5, 0.95)) : 0;
          boxerLeft.at(5.75, 1.9, -90).pose({
            ...blendPoses(
              blendPoses(namedPoses.guard, namedPoses.punch, leftPunch),
              {
                ...namedPoses.guard,
                torso: [-22, 20, 8],
                head: [-26, 20, 0],
              },
              leftRecoil,
            ),
          });
          boxerRight.at(6.62, 1.9, 90).pose({
            ...blendPoses(
              blendPoses(namedPoses.guard, namedPoses.punch, rightPunch),
              {
                ...namedPoses.guard,
                torso: [-22, -20, -8],
                head: [-26, -20, 0],
              },
              rightRecoil,
            ),
          });
        }
        collector.at(-3.1 + 0.5 * Math.sin(elapsed * 0.4), 2.6, 150 + 40 * Math.sin(elapsed * 0.9)).pose(
          isRunning
            ? {
                ...namedPoses.kneel,
                torso: [52, 14 * Math.sin(elapsed * 3), 0],
                leftArm: [70 + 24 * Math.sin(elapsed * 6), 14, 0],
                rightArm: [70 - 24 * Math.sin(elapsed * 6), 14, 0],
                leftElbow: 16,
                rightElbow: 16,
              }
            : 'up',
        );
        {
          const walkPhase = elapsed * 0.9;
          const womanX = -6.4 + (isRunning ? 1.1 * Math.sin(walkPhase) : 0);
          const womanZ = 1.7 + (isRunning ? 0.7 * Math.cos(walkPhase) : 0);
          oldWoman.at(womanX, womanZ, 180 + 30 * Math.sin(walkPhase)).pose(
            poseWithHands(
              {
                ...(isRunning ? makeWalkPose(elapsed * 0.9, 0.5) : namedPoses.relax),
                head: [-34, 0, 0],
                torso: [-6, 0, 0],
              },
              makeHandPose('R', [-0.17, 1.5, 0.36], [0.16 * Math.sin(elapsed * 2.3), 1, 0.12 + 0.1 * Math.cos(elapsed * 2)]),
              mirrorHandPose(handPoses.handOnHip),
            ),
          );
          setBoneToHand(umbrella, oldWoman, 'R', {
            y: 0.02,
          });
        }
        filmer.at(7.8, 0.2, 140).pose(
          poseWithHands(
            {
              ...namedPoses.relax,
              head: [-24 + 3 * Math.sin(elapsed), 6 * Math.sin(elapsed * 0.7), 0],
              torso: [-14, 0, 0],
            },
            shiftHandPose(handPoses.cameraGripRight, 0, 0.06, 0),
            shiftHandPose(handPoses.cameraGripLeft, 0, 0.06, 0),
          ),
        );
        spareNote.set(BELOW_GROUND);
      },
    };
  },
};
