import { releaseBuffer } from '../../../shared/geometry/mesh-unpack.ts';
import type { SignWall } from './walls.ts';
import type { TileSigns } from '../shop-signs.ts';

export const ATLAS_SIZE = 2048;
export const ROW_HEIGHT = 40;

/** первое свободное место атласа */
export interface SignAtlas {
  x: number;
  row: number;
}

export interface AtlasSlot {
  left: number;
  top: number;
  width: number;
}

/** место под картинку в атласе вывесок, null если атлас кончился */
export const claimAtlasSlot = (atlas: SignAtlas, width: number, advance: number) => {
  if (atlas.x + width > ATLAS_SIZE) {
    atlas.x = 0;
    atlas.row++;
  }
  if ((atlas.row + 1) * ROW_HEIGHT > ATLAS_SIZE) {
    return null;
  }
  const slot = { left: atlas.x, top: atlas.row * ROW_HEIGHT, width };
  atlas.x += advance;
  return slot;
};

/** прямоугольник с картинкой из атласа вдоль стены */
export const addWallBoard = ({ mesh, originX, originY }: TileSigns, wall: SignWall, center: number, boardWidth: number, baseY: number, boardHeight: number, outShift: number, slot: AtlasSlot) => {
  const nx = wall.dy;
  const ny = -wall.dx;
  const pointAt = (along: number) => [
    wall.startX + wall.dx * along + nx * outShift - originX,
    wall.startY + wall.dy * along + ny * outShift - originY,
  ];
  const start = pointAt(center - boardWidth / 2);
  const end = pointAt(center + boardWidth / 2);
  const corner = (point: number[], y: number, texU: number, texV: number) => mesh.addVertex(point[0], y, -point[1], 24, nx, 0, -ny, 200, 200, 200, texU / 2, texV / 2, 255);
  mesh.quad(
    corner(start, baseY, slot.left, slot.top + ROW_HEIGHT - 1),
    corner(end, baseY, slot.left + slot.width, slot.top + ROW_HEIGHT - 1),
    corner(end, baseY + boardHeight, slot.left + slot.width, slot.top + 1),
    corner(start, baseY + boardHeight, slot.left, slot.top + 1),
  );
};

/** картинка атласа, сжатая до четырёх бит на канал */
export const packSignAtlas = ({ context, atlas }: TileSigns) => {
  const usedHeight = Math.min(ATLAS_SIZE, (atlas.row + 1) * ROW_HEIGHT);
  const pixels = new Uint32Array(context.getImageData(0, 0, ATLAS_SIZE, usedHeight).data.buffer);
  const packed = new Uint16Array(pixels.length);
  for (let i = 0; i < packed.length; i++) {
    const rgba = pixels[i];
    packed[i] = (((rgba >>> 4) & 15) << 12) | (((rgba >>> 12) & 15) << 8) | (((rgba >>> 20) & 15) << 4) | (rgba >>> 28);
  }
  releaseBuffer(pixels.buffer);
  return { packed, usedHeight };
};
