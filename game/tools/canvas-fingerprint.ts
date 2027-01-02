/**
 * Отпечаток вызовов настоящего FakeCanvas для crates/canvas/tests/fingerprint.rs.
 * node game/tools/canvas-fingerprint.ts
 */
import { readFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';

const source = readFileSync(new URL('../../client/scripts/worker-in-node.ts', import.meta.url), 'utf8');
const body = source.match(/^class FakeCanvas \{.*?^\}/ms)![0];
const FakeCanvas = new Function(`${stripTypeScriptTypes(body)}; return FakeCanvas;`)();

const canvas = new FakeCanvas(300, 200);
const ctx = canvas.getContext('2d');
const steps: [string, () => void][] = [
  ['числа', () => {
    ctx.setTransform(0.125, 0, 0, -0.375, -1234.565, 1e-9);
    ctx.fillRect(-0, -0.001, 1.005, 2.675);
    ctx.lineWidth = 2.5;
    ctx.globalAlpha = 0.3;
  }],
  ['контуры', () => {
    ctx.save();
    ctx.beginPath();
    ctx.moveTo(1, 2);
    ctx.lineTo(3, 4);
    ctx.quadraticCurveTo(1, 2, 3, 4);
    ctx.bezierCurveTo(1, 2, 3, 4, 5, 6);
    ctx.arc(1, 2, 3, 0, 7);
    ctx.arc(1, 2, 3, 0, 7, true);
    ctx.ellipse(1, 2, 3, 4, 0.5, 0, 7);
    ctx.rect(1, 2, 3, 4);
    ctx.roundRect(1, 2, 3, 4, 5);
    ctx.closePath();
    ctx.fill();
    ctx.fill('evenodd');
    ctx.clip();
    ctx.clip('evenodd');
    ctx.stroke();
    ctx.setLineDash([1, 2]);
    ctx.translate(1, 2);
    ctx.rotate(0.3);
    ctx.scale(2, -2);
    ctx.strokeRect(1, 2, 3, 4);
    ctx.clearRect(1, 2, 3, 4);
    ctx.restore();
  }],
  ['краски', () => {
    ctx.fillStyle = ctx.strokeStyle = 'rgb(0,255,0)';
    const sky = ctx.createLinearGradient(0, 1, 2, 3);
    sky.addColorStop(0, '#fff');
    ctx.fillStyle = sky;
    ctx.lineCap = ctx.lineJoin = 'round';
    ctx.globalCompositeOperation = 'lighten';
    ctx.imageSmoothingQuality = 'high';
  }],
  ['надписи', () => {
    ctx.font = '700 25px Georgia';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText('Булочная 😀', ctx.measureText('Булочная 😀').width, 2);
    ctx.fillText('Булочная', 1, 2, 210);
    ctx.strokeText('Булочная', 1, 2);
  }],
  ['картинки', () => {
    const image = new FakeCanvas(8, 8);
    ctx.drawImage(image, 1, 2);
    ctx.drawImage(image, 1, 2, 3, 4);
    ctx.drawImage(image, 1, 2, 3, 4, 5, 6, 7, 8);
    ctx.putImageData(ctx.getImageData(0, 0, 2, 2), 1, 2);
    canvas.width = canvas.height = 1;
  }],
];
for (const [name, run] of steps) {
  run();
  console.log(name, JSON.stringify([...ctx.getImageData(0, 0, 7, 1).data]));
}
