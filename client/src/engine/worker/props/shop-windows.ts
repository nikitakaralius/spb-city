import { vectorLength } from '../../shared/math/vector-length.ts';
import {
  blossomColors,
  goodsColors,
  paintBookshelves,
  paintBouquet,
  paintDress,
  paintEllipse,
  paintRect,
  pickRandom,
  shopArtRandom,
  shopWindowPainters,
  shopWindowsState,
} from '../../shared/props/shop-windows.ts';
import { clampUnit, fract } from '../../shared/math/scalar.ts';
import type { FacadeGrid } from '../geometry/facades.ts';

export const noShopfrontZones = [[769, -484, 9]];

const channelToLinear = (channel: number) => channel * channel * (channel * 0.3 + 0.7);

/** ставит деталь наличника: вид, место вдоль стены, высота, ширина, цвет */
export type AddTrim = (kind: string, along: number, y: number, scaleX: number, packedColor: number, scaleY?: number) => void;

interface TrimmedFacade {
  facadeLength: number;
  style: number;
  baseY: number;
  houseSeed: number;
  g: FacadeGrid;
  col: number[];
  shop: unknown;
  ok: (x: number, floor: number, halfWidth: number) => unknown;
}

/** рисует одну витрину в своей ячейке атласа */
export type ShopPainter = (ctx: OffscreenCanvasRenderingContext2D) => void;

/** расставляет наличники, сандрики и замки по окнам фасада */
export const addWindowTrim = (addTrim: AddTrim, { facadeLength, style, baseY, houseSeed, g: grid, col: wallColor, shop: isShop, ok: isFree }: TrimmedFacade) => {
  const { floorCount, floorHeight, firstFloorY, bayCount, bayWidth } = grid;
  if (houseSeed <= 0.12 || bayCount < 1) {
    return;
  }
  const halfOpening = style == 1 ? 0.7 : 0.56 + 0.17 * fract(houseSeed * 11.3);
  const heightShare = 0.55 + 0.08 * fract(houseSeed * 5.7);
  const frameWidth = 0.1 + 0.09 * fract(houseSeed * 23.1);
  const hasCentreAccent = baseY < 1 && bayCount > 6 && bayCount % 2 > 0 && fract(houseSeed * 3.3) < 0.6;
  const styleSeed = fract(houseSeed * 41.3);
  const hasPediment = houseSeed > 0.62;
  const tintMix = 0.35 + 0.45 * fract(houseSeed * 19.1);
  const whiteMix = fract(houseSeed * 53.9) >= 0.62 ? 0.7 : 0;
  const wallLinear = wallColor.map((channel: number) => channelToLinear(channel / 255));
  const whiteLinear = [0.88, 0.86, 0.8].map(channelToLinear);
  const trimLinear = wallLinear.map((channel: number, i: number) => {
    const paleTone = whiteLinear[i] * (1 - whiteMix) + (channel * 1.35 + 0.05) * whiteMix;
    return channel * 1.05 * (1 - tintMix) + paleTone * tintMix;
  });
  const packedColor = trimLinear.reduce((packed: number, channel: number) => packed * 256 + Math.min(255, Math.round(Math.sqrt(channel) * 255)), 0);
  for (let floor = 0; floor < floorCount; floor++) {
    for (let bay = 0; bay < bayCount; bay++) {
      let halfWidth = halfOpening;
      if (hasCentreAccent && Math.abs(bay - bayCount * 0.5 + 0.5) < 1.6) {
        halfWidth *= 1.12;
      }
      const fittedHalf = Math.min(halfWidth, bayWidth * 0.3);
      const x = (bay + 0.5) * bayWidth;
      const floorY = firstFloorY + floor * floorHeight;
      const pattern = (floor + Math.floor(styleSeed * 3)) % 3;
      if (!isFree(x, floor, fittedHalf)) {
        continue;
      }
      if (floor == 0) {
        if (isShop || bayCount < 5.5 || (bay + Math.floor(houseSeed * 6)) % 6 == 3) {
          continue;
        }
        addTrim('windowSill', x, floorY + 1, 2 * (fittedHalf + frameWidth) + 0.1, packedColor);
        continue;
      }
      let windowHeight = floorHeight * heightShare;
      if (floor == 1) {
        windowHeight = floorHeight * 0.66;
      }
      if (floor == floorCount - 1 && floorCount > 3) {
        windowHeight = floorHeight * 0.5;
      }
      const topY = floorY + 0.72 + windowHeight;
      const headWidth = 2 * (fittedHalf + frameWidth + 0.17);
      addTrim('windowSill', x, floorY + 0.72, 2 * (fittedHalf + frameWidth) + 0.16, packedColor);
      if (floor == 1 && floorCount > 2) {
        addTrim(
          hasPediment ? 'triangularPediment' : styleSeed < 0.45 ? 'curvedPediment' : 'straightPediment',
          x,
          topY,
          headWidth,
          packedColor,
        );
      } else if (floor < floorCount - 1 || floorCount < 4) {
        if (pattern < 1) {
          addTrim('straightPediment', x, topY - 0.1, headWidth, packedColor);
        } else if (styleSeed < 0.65) {
          addTrim('mascaron', x, topY, 0.95, packedColor);
        } else {
          addTrim('keystone', x, topY, 0.85, packedColor, 0.75);
        }
      }
    }
  }
};

const smoothStepBetween = (from: number, to: number, x: number) => {
  x = clampUnit((x - from) / (to - from));
  return x * x * (3 - 2 * x);
};

const safeSqrt = (x: number) => Math.sqrt(Math.max(0, x));

const domeHeight = (x: number, y: number, radiusX: number, radiusY: number) => safeSqrt(1 - (x / radiusX) ** 2 - (y / radiusY) ** 2);

const reliefAspect = 0.72;

/** рельеф маскарона: лицо и волосы */
const mascaronRelief = (x: number, y: number, size: number, hairStyle = 1) => {
  x /= size;
  y /= size;
  const distance = vectorLength(x * 1.2, y);
  const angle = Math.atan2(x, y);
  let depth = domeHeight(x, y, 0.78, 1);
  if (depth > 0) {
    depth -= 0.3 * Math.exp(-((Math.abs(x) - 0.3) ** 2 + (y - 0.12) ** 2) / 0.014);
    depth += 0.32 * Math.exp(-(x * x) / 0.012) * smoothStepBetween(-0.3, -0.2, y) * smoothStepBetween(0.3, 0.05, y);
    depth += 0.12 * Math.exp(-((Math.abs(x) - 0.3) ** 2) / 0.03 - (y - 0.3) ** 2 / 0.008);
    depth -= 0.2 * Math.exp(-(x * x) / 0.05 - (y + 0.42) ** 2 / 0.004);
    depth += 0.1 * Math.exp(-((Math.abs(x) - 0.42) ** 2 + (y + 0.15) ** 2) / 0.03);
  }
  const hairRadius = hairStyle == 2 ? 1.7 : 1.35;
  if (distance > 0.68 && distance < hairRadius) {
    const hair = smoothStepBetween(hairRadius, 0.8, distance) * smoothStepBetween(0.66, 0.85, distance);
    depth = Math.max(depth, hair * (0.62 + 0.3 * Math.sin(angle * (hairStyle == 2 ? 13 : 9) + distance * 7)));
  }
  if (hairStyle == 1 && y < -0.4 && Math.abs(x) < 0.6 && y > -1.7) {
    depth = Math.max(depth, smoothStepBetween(1.7, 0.9, -y) * (0.7 - Math.abs(x)) * (1 + 0.35 * Math.sin(x * 26 + y * 6)));
  }
  return clampUnit(depth, 0, 1.2);
};

/** рельеф провисающей гирлянды с лентами */
const garlandRelief = (x: number, y: number, halfSpan: number, sag: number) => {
  const u = x / halfSpan;
  if (Math.abs(u) > 1.06) {
    return 0;
  }
  const centreY = -sag * (1 - u * u);
  const thickness = 0.035 + 0.05 * (1 - u * u);
  const across = (y - centreY) / thickness;
  let depth =
    Math.abs(u) < 1
      ? safeSqrt(1 - across * across) * (0.62 + 0.38 * Math.abs(Math.sin(u * halfSpan * 48) * Math.cos(across * 3.1 + u * halfSpan * 30)))
      : 0;
  const fromEnd = Math.abs(Math.abs(u) - 1);
  depth = Math.max(
    depth,
    smoothStepBetween(0.1, 0.04, vectorLength(fromEnd * halfSpan, y)) * 0.9,
    smoothStepBetween(0.035, 0.015, Math.abs(fromEnd * halfSpan - 0.03 * Math.sin(y * 22))) *
      smoothStepBetween(-0.3, -0.24, y) *
      stepBelow(y, 0.02) *
      0.6,
  );
  return depth;
};

const stepBelow = (x: number, edge: number) => (x <= edge ? 1 : 0);

const consoleRelief = (x: number, y: number, offsetX: number) => {
  const distance = Math.abs(Math.abs(x) - offsetX);
  return distance < 0.05 && y > 0.03 && y < 0.32 ? 0.06 + 0.13 * smoothStepBetween(0.03, 0.3, y) + 0.02 * Math.cos(distance * 90) : 0;
};

const corniceRelief = (x: number, y: number, halfWidth = 0.88) =>
  Math.abs(x) < halfWidth && y > 0.32 && y < 0.5
    ? 0.13 + 0.03 * stepBelow(0.36, y) + 0.05 * stepBelow(0.41, y) + 0.03 * stepBelow(0.46, y)
    : 0;

/** функции высоты для лепных наличников и замков */
const ornamentReliefs = [
  (x: number, y: number) => {
    let depth = Math.max(consoleRelief(x, y, 0.6), corniceRelief(x, y));
    const gableHeight = (0.9 - Math.abs(x)) * 0.47;
    if (y >= 0.48 && y - 0.48 < gableHeight) {
      const underGable = gableHeight - (y - 0.48);
      depth = Math.max(
        depth,
        underGable < 0.1
          ? 0.2 + 0.04 * stepBelow(underGable, 0.05)
          : 0.05 + 0.13 * mascaronRelief(x, y - 0.66, 0.1) + 0.05 * garlandRelief(Math.abs(x) - 0.3, y - 0.56, 0.16, 0.03),
      );
    }
    return depth;
  },
  (x: number, y: number) => {
    let depth = Math.max(consoleRelief(x, y, 0.6), corniceRelief(x, y));
    const archHeight = 0.42 * safeSqrt(1 - (x / 0.9) ** 2);
    if (y >= 0.48 && y - 0.48 < archHeight) {
      const underArch = archHeight - (y - 0.48);
      depth = Math.max(
        depth,
        underArch < 0.09
          ? 0.2 + 0.04 * stepBelow(underArch, 0.045)
          : 0.05 +
              0.12 *
                Math.max(
                  domeHeight(x, y - 0.66, 0.13, 0.16),
                  0.7 * domeHeight(Math.abs(x) - 0.27, y - 0.6 + Math.abs(x) * 0.1, 0.16, 0.05) * (1 + 0.4 * Math.sin(x * 60)),
                ),
      );
    }
    return depth;
  },
  (x: number, y: number) =>
    Math.max(
      consoleRelief(x, y, 0.6),
      corniceRelief(x, y),
      y > 0.06 && y < 0.3 && Math.abs(x) < 0.5 ? 0.03 + 0.07 * garlandRelief(((x + 0.5) % 0.334) - 0.167, y - 0.25, 0.15, 0.11) : 0,
    ),
  (x: number, y: number) => {
    const halfWidth = 0.14 + y * 0.2;
    return Math.max(
      y < 0.56 && Math.abs(x) < halfWidth ? 0.07 + 0.14 * mascaronRelief(x, y - 0.27, 0.17, 2) : 0,
      y > 0.52 && y < 0.6 && Math.abs(x) < 0.27 ? 0.2 : 0,
      0.09 * garlandRelief(Math.abs(x) - 0.5, y - 0.4, 0.26, 0.14),
    );
  },
  (x: number, y: number) => {
    const halfWidth = 0.12 + y * 0.18;
    return Math.max(
      y < 0.5 && Math.abs(x) < halfWidth ? 0.07 + 0.14 * mascaronRelief(x, y - 0.25, 0.15) : 0,
      y > 0.47 && y < 0.54 && Math.abs(x) < 0.23 ? 0.2 : 0,
      0.08 * garlandRelief(Math.abs(x) - 0.45, y - 0.36, 0.23, 0.15),
    );
  },
  (x: number, y: number) => {
    const halfWidth = 0.1 + y * 0.2;
    return y < 0.36 && Math.abs(x) < halfWidth
      ? 0.11 + 0.02 * stepBelow(Math.abs(x), halfWidth - 0.035)
      : y > 0.34 && y < 0.41 && Math.abs(x) < halfWidth + 0.05
        ? 0.15
        : 0;
  },
  (x: number, y: number) =>
    Math.max(
      0.1 * garlandRelief(x, y - 0.42, 0.72, 0.24),
      0.1 * domeHeight(x, y - 0.46, 0.09, 0.12) * (1 + 0.3 * Math.cos(Math.atan2(x, y - 0.46) * 8)),
    ),
  (x: number, y: number) =>
    y > 0.2 && y < 0.4 && Math.abs(x) < 0.88
      ? 0.1 + 0.05 * stepBelow(0.27, y) + 0.05 * stepBelow(0.34, y)
      : consoleRelief(x, y * 1.5, 0.62) * 0.8,
  (x: number, y: number) => {
    if (Math.abs(x) > 0.68) {
      return 0;
    }
    if (y > 0.86 || y < 0.12) {
      return 0.075;
    }
    const localX = Math.abs(((((x / 0.17) % 1) + 1.5) % 1) - 0.5) * 0.17;
    const t = (y - 0.12) / 0.74;
    const radius =
      0.018 +
      0.04 * smoothStepBetween(0, 0.3, t) * smoothStepBetween(0.75, 0.3, t) +
      0.02 * smoothStepBetween(0.12, 0, t) +
      0.02 * smoothStepBetween(0.88, 1, t) +
      0.012 * Math.exp(-((t - 0.8) ** 2) / 0.002);
    return localX < radius ? -0.045 + 0.1 * safeSqrt(1 - (localX / radius) ** 2) : -0.05;
  },
  (x: number, y: number) => {
    const inset = Math.min(0.66 - Math.abs(x), Math.min(y - 0.1, 0.88 - y) * 0.62);
    return inset < 0
      ? 0
      : inset < 0.05
        ? 0.06 * smoothStepBetween(0, 0.012, inset)
        : inset < 0.075
          ? 0.015
          : 0.022 +
            0.07 *
              Math.max(
                0,
                domeHeight(x, (y - 0.49) * 0.62, 0.12, 0.12) * (1 + 0.35 * Math.cos(Math.atan2(x, (y - 0.49) * 0.62) * 8)),
                0.8 * domeHeight(Math.abs(x) - 0.3, (y - 0.49) * 0.62 - 0.03 * Math.sin(x * 22), 0.17, 0.045),
              );
  },
  (x: number, y: number) => (Math.abs(Math.abs(x) - 0.58) < 0.06 && y > 0.35 ? 0.05 + 0.09 * smoothStepBetween(0.35, 0.95, y) : 0),
  (x: number, y: number) => {
    x *= 1.05;
    y = (y - 0.5) * 2;
    const radius = vectorLength(x, y);
    return radius < 0.52
      ? 0.035 + 0.12 * mascaronRelief(x - 0.02, y + 0.02, 0.36)
      : radius < 0.68
        ? 0.1 + 0.035 * Math.cos((radius - 0.6) * 36) + 0.02 * Math.sin(Math.atan2(x, y) * 22)
        : Math.max(0.09 * garlandRelief(x, y + 0.62, 0.5, 0.2), 0.1 * domeHeight(Math.abs(x) - 0.12, y - 0.78, 0.16, 0.09));
  },
  (x: number, y: number) => {
    const fromTop = 1 - y;
    const halfWidth = 0.16 + 0.2 * fromTop * (1 - fromTop) * 4;
    return y > 0.93 && Math.abs(x) < 0.3
      ? 0.08
      : Math.abs(x) < halfWidth
        ? 0.09 * safeSqrt(1 - (x / halfWidth) ** 2) * (0.6 + 0.4 * Math.abs(Math.sin(x * 22) * Math.cos(fromTop * 21)))
        : 0;
  },
  (x: number, y: number) => {
    const absX = Math.abs(x);
    let depth = 0.03;
    for (const [leafBaseY, leafCount, phase] of [
      [0.02, 3.5, 0],
      [0.3, 3.5, 0.5],
    ]) {
      const t = (y - leafBaseY) / 0.38;
      const u = (((((x / 0.7) * leafCount + phase) % 1) + 1.5) % 1) - 0.5;
      if (t > 0 && t < 1 && Math.abs(u) < 0.48 * safeSqrt(1 - t * t) + 0.05) {
        depth = Math.max(depth, 0.05 + 0.07 * smoothStepBetween(0.2, 1, t) + 0.02 * Math.cos(u * 24));
      }
    }
    const voluteDistance = vectorLength(absX - 0.55, y - 0.76);
    if (voluteDistance < 0.22) {
      depth = Math.max(depth, 0.12 + 0.03 * Math.cos(voluteDistance * 45));
    }
    if (y > 0.9) {
      depth = 0.16;
    }
    return absX < 0.72 + 0.12 * stepBelow(0.88, y) ? depth : 0;
  },
  (x: number, y: number) => {
    if (y > 0.46 && !(Math.abs(x) < 0.24 && y < 0.56)) {
      return 0;
    }
    const fanX = x / (1 + y * 0.7);
    const flute = Math.abs(((((fanX / 0.26) % 1) + 1.5) % 1) - 0.5) * 0.26;
    const halfWidth = 0.13 + y * 0.13;
    return Math.abs(x) < halfWidth && y < 0.56
      ? y > 0.48
        ? 0.2
        : 0.1 + 0.11 * mascaronRelief(x, y - 0.24, 0.14, 2)
      : Math.abs(x) < 0.95 && y < 0.44
        ? 0.05 * smoothStepBetween(0, 0.025, 0.13 - flute)
        : 0;
  },
  (x: number, y: number) => {
    const cellX = ((((x / 0.45) % 1) + 1) % 1) - 0.5;
    return (
      0.02 +
      0.05 *
        Math.max(
          domeHeight(cellX, y - 0.35, 0.12, 0.3),
          domeHeight(Math.abs(cellX) - 0.22, y - 0.3, 0.08, 0.22),
          0.8 * domeHeight(Math.abs(cellX) - 0.45, y - 0.25, 0.07, 0.16),
          stepBelow(0.86, y),
          stepBelow(y, 0.08),
        )
    );
  },
];

const paintFramedPicture = (ctx: OffscreenCanvasRenderingContext2D, x: number, y: number, width: number, height: number) => {
  paintRect(ctx, pickRandom(['#8a6a2c', '#3a2618', '#c8b98c']), x - 2, y - 2, width + 4, height + 4);
  const sky = ctx.createLinearGradient(0, y, 0, y + height);
  sky.addColorStop(0, pickRandom(['#a9b8bd', '#c7a77c', '#5a7383']));
  sky.addColorStop(1, pickRandom(['#4c5a3a', '#6b4630', '#29384a']));
  ctx.fillStyle = sky;
  ctx.fillRect(x, y, width, height);
  paintEllipse(ctx, pickRandom(goodsColors), x + width * shopArtRandom(), y + height * 0.7, width * 0.2, height * 0.22);
};

const paintSofa = (ctx: OffscreenCanvasRenderingContext2D, x: number, width: number, color: string) => {
  ctx.fillStyle = color;
  ctx.beginPath();
  ctx.roundRect(x, 90, width, 34, 6);
  ctx.fill();
  ctx.fillStyle = 'rgba(255,255,255,.12)';
  ctx.fillRect(x + 6, 102, width - 12, 3);
  for (const armX of [x - 4, x + width - 8]) {
    ctx.beginPath();
    ctx.fillStyle = color;
    ctx.roundRect(armX, 98, 12, 26, 5);
    ctx.fill();
  }
  for (let i = 0; i < 3; i++) {
    paintEllipse(ctx, pickRandom(goodsColors), x + 14 + shopArtRandom() * (width - 28), 102, 7, 6);
  }
};

const paintWardrobe = (ctx: OffscreenCanvasRenderingContext2D, x: number, width: number) => {
  const woodColor = pickRandom(['#6b4527', '#d9d2c2', '#8b7355']);
  paintRect(ctx, woodColor, x, 38, width, 88);
  paintRect(ctx, 'rgba(0,0,0,.45)', x + width / 2 - 0.6, 40, 1.2, 84);
  paintRect(ctx, 'rgba(255,255,255,.18)', x + 3, 42, width / 2 - 6, 78);
  paintEllipse(ctx, '#c9a54a', x + width / 2 - 3, 84, 1.2);
  paintEllipse(ctx, '#c9a54a', x + width / 2 + 3, 84, 1.2);
};

/** растение в горшке с поникшими листьями */
const paintPottedPlant = (ctx: OffscreenCanvasRenderingContext2D, x: number, y: number, size: number, leafColor = '#3d6b2f') => {
  paintRect(ctx, '#a5583a', x - size * 0.13, y - size * 0.22, size * 0.26, size * 0.22);
  for (let i = 0; i < 16; i++) {
    const angle = shopArtRandom() * 3.1 + 3.2;
    const reach = size * (0.35 + 0.45 * shopArtRandom());
    ctx.strokeStyle = leafColor;
    ctx.lineWidth = size * 0.05;
    ctx.beginPath();
    ctx.moveTo(x, y - size * 0.2);
    ctx.quadraticCurveTo(
      x + Math.cos(angle) * reach * 0.5,
      y - size * 0.3 + Math.sin(angle) * reach * 0.9,
      x + Math.cos(angle) * reach,
      y - size * 0.25 + Math.sin(angle) * reach,
    );
    ctx.stroke();
    paintEllipse(ctx, leafColor, x + Math.cos(angle) * reach, y - size * 0.25 + Math.sin(angle) * reach, size * 0.07, size * 0.05);
  }
};

/** новогодняя ёлка с игрушками и звездой */
const paintFirTree = (ctx: OffscreenCanvasRenderingContext2D, x: number, groundY: number, height: number) => {
  for (let tier = 0; tier < 5; tier++) {
    const halfWidth = height * (0.12 + 0.075 * tier);
    const tierY = groundY - height + height * 0.17 * tier;
    ctx.fillStyle = tier & 1 ? '#1d4a28' : '#245a30';
    ctx.beginPath();
    ctx.moveTo(x, tierY - height * 0.06);
    ctx.lineTo(x + halfWidth, tierY + height * 0.24);
    ctx.lineTo(x - halfWidth, tierY + height * 0.24);
    ctx.fill();
  }
  for (let i = 0; i < 34; i++) {
    const t = shopArtRandom();
    const spread = height * (0.05 + 0.4 * t);
    paintEllipse(
      ctx,
      pickRandom(['#ffd04a', '#ff4a3a', '#4ab0ff', '#fff2c0', '#ff7ad0']),
      x + (shopArtRandom() - 0.5) * spread * 1.6,
      groundY - height * 0.95 + t * height * 0.86,
      height * 0.018,
    );
  }
  paintEllipse(ctx, '#ffe070', x, groundY - height * 1.03, height * 0.035);
  paintRect(ctx, '#4a2f1c', x - height * 0.03, groundY - height * 0.09, height * 0.06, height * 0.09);
};

/** рисунки витрин с мебелью и интерьерами */
const furnitureWindows = [
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintBookshelves(ctx, 14, 30, 84, 96, 6);
    paintSofa(ctx, 122, 96, '#7a4436');
    paintFramedPicture(ctx, 140, 44, 54, 34);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintWardrobe(ctx, 20, 62);
    paintFramedPicture(ctx, 104, 48, 30, 36);
    paintFramedPicture(ctx, 146, 42, 60, 40);
    paintSofa(ctx, 120, 100, '#3f5560');
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintRect(ctx, '#e4dfd2', 10, 34, 150, 30);
    for (let i = 0; i < 4; i++) {
      paintRect(ctx, 'rgba(0,0,0,.3)', 10 + i * 37.5, 34, 1, 30);
    }
    paintRect(ctx, '#cfd4d2', 10, 64, 150, 20);
    paintRect(ctx, '#d9d2c2', 10, 88, 150, 38);
    paintRect(ctx, '#5b4630', 10, 84, 150, 5);
    paintRect(ctx, '#f2f2ee', 178, 30, 40, 96);
    paintRect(ctx, '#999', 212, 60, 2, 20);
    paintEllipse(ctx, '#c0392b', 50, 80, 6, 5);
    paintRect(ctx, '#555', 90, 72, 14, 12);
    paintEllipse(ctx, '#e8a33a', 130, 80, 5, 4);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintRect(ctx, '#2a1a10', 40, 78, 88, 48);
    paintRect(ctx, '#f4f0e4', 44, 92, 80, 5);
    for (let i = 0; i < 16; i++) {
      paintRect(ctx, '#111', 47 + i * 5, 92, 2, 3);
    }
    paintFramedPicture(ctx, 58, 34, 46, 34);
    paintPottedPlant(ctx, 160, 126, 62);
    paintFramedPicture(ctx, 186, 46, 34, 44);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintFirTree(ctx, 60, 126, 92);
    paintSofa(ctx, 120, 100, '#7b6a4a');
    paintFramedPicture(ctx, 146, 40, 40, 46);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintRect(ctx, '#3a2618', 40, 104, 120, 20);
    paintRect(ctx, '#0a0c10', 56, 58, 88, 46);
    paintBookshelves(ctx, 186, 30, 54, 96, 5);
    paintPottedPlant(ctx, 20, 126, 50);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let i = 0; i < 7; i++) {
      paintFramedPicture(ctx, 14 + i * 33, 30 + shopArtRandom() * 22, 20 + shopArtRandom() * 8, 18 + shopArtRandom() * 22);
    }
    for (let i = 0; i < 5; i++) {
      paintFramedPicture(ctx, 20 + i * 44, 84 + shopArtRandom() * 6, 30, 36);
    }
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintWardrobe(ctx, 180, 54);
    paintRect(ctx, '#8a5b32', 20, 96, 120, 6);
    paintRect(ctx, '#5c3a1f', 24, 102, 5, 24);
    paintRect(ctx, '#5c3a1f', 130, 102, 5, 24);
    paintRect(ctx, '#20242a', 58, 70, 38, 24);
    paintRect(ctx, '#6aa7d8', 60, 72, 34, 19);
    paintEllipse(ctx, '#ffcf6a', 118, 80, 8, 6);
    paintFramedPicture(ctx, 40, 36, 50, 26);
  },
];

/** манекен в одежде с выбранной позой рук */
const paintMannequin = (ctx: OffscreenCanvasRenderingContext2D, x: number, clothColor: string, hairStyle = 1, pose = 0) => {
  const skinColor = '#b98a6a';
  paintRect(ctx, '#22252c', x - 10, 70, 20, 58);
  ctx.fillStyle = clothColor;
  ctx.beginPath();
  ctx.roundRect(x - 15, 29, 30, 48, 9);
  ctx.fill();
  ctx.lineWidth = 8;
  ctx.lineCap = ctx.lineJoin = 'round';
  ctx.strokeStyle = clothColor;
  const strokePath = (...points: number[]) => {
    ctx.beginPath();
    ctx.moveTo(points[0], points[1]);
    for (let i = 2; i < points.length; i += 2) {
      ctx.lineTo(points[i], points[i + 1]);
    }
    ctx.stroke();
  };
  strokePath(x - 13, 36, x - 18, 56, x - 15, 74);
  if (pose == 1) {
    strokePath(x + 13, 36, x + 21, 52, x + 11, 40);
  } else if (pose == 2) {
    strokePath(x + 13, 36, x + 24, 50, x + 30, 38);
  } else {
    strokePath(x + 13, 36, x + 18, 56, x + 14, 74);
  }
  paintRect(ctx, skinColor, x - 4, 20, 8, 12);
  paintEllipse(ctx, skinColor, x, 14, 8, 10);
  paintEllipse(ctx, hairStyle > 1 ? '#5a3a1f' : '#2a1d14', x, 9, 9, hairStyle > 1 ? 8 : 6);
  if (hairStyle > 1) {
    paintRect(ctx, '#5a3a1f', x - 9, 9, 4, 20);
    paintRect(ctx, '#5a3a1f', x + 5, 9, 4, 20);
  }
  if (pose == 1) {
    paintRect(ctx, '#eee', x + 6, 34, 7, 8);
  }
};

const paintFloorPlant = (ctx: OffscreenCanvasRenderingContext2D, x: number, size: number, leafColor?: string) => paintPottedPlant(ctx, x, 127, size, leafColor);

const paintFlowerVase = (ctx: OffscreenCanvasRenderingContext2D, x: number, vaseColor: string) => {
  paintEllipse(ctx, vaseColor, x, 114, 8, 12);
  paintRect(ctx, vaseColor, x - 4, 98, 8, 8);
  for (let i = 0; i < 5; i++) {
    paintEllipse(ctx, pickRandom(['#d8404a', '#f2c14e', '#f3f0ea', '#c46ac8']), x - 16 + i * 8, 78 + Math.abs(i - 2) * 5, 6);
    ctx.strokeStyle = '#3d6b2f';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(x, 100);
    ctx.lineTo(x - 16 + i * 8, 82 + Math.abs(i - 2) * 5);
    ctx.stroke();
  }
};

/** узкие витрины: манекены, ёлка, цветы, свечи */
const fashionWindows = [
  (ctx: OffscreenCanvasRenderingContext2D) => paintMannequin(ctx, 64, '#7c2f35', 2),
  (ctx: OffscreenCanvasRenderingContext2D) => paintMannequin(ctx, 64, '#3b5168', 1, 1),
  (ctx: OffscreenCanvasRenderingContext2D) => paintMannequin(ctx, 60, '#c8bfae', 2, 2),
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintMannequin(ctx, 42, '#40533c');
    paintMannequin(ctx, 86, '#a8654a', 2, 1);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => paintMannequin(ctx, 64, '#d6d2c8'),
  (ctx: OffscreenCanvasRenderingContext2D) => paintFirTree(ctx, 64, 127, 112),
  (ctx: OffscreenCanvasRenderingContext2D) => paintPottedPlant(ctx, 64, 127, 110),
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintRect(ctx, '#3a2c20', 63, 40, 3, 86);
    ctx.fillStyle = '#ffd9a0';
    ctx.beginPath();
    ctx.moveTo(48, 42);
    ctx.lineTo(80, 42);
    ctx.lineTo(73, 18);
    ctx.lineTo(55, 18);
    ctx.fill();
    paintRect(ctx, '#3a2c20', 52, 124, 24, 4);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintFloorPlant(ctx, 24, 46, '#3d6b2f');
    paintFloorPlant(ctx, 62, 60, '#54803a');
    paintFloorPlant(ctx, 102, 40, '#2f5a34');
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintFloorPlant(ctx, 50, 72, '#3d6b2f');
    paintFloorPlant(ctx, 104, 44);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintFlowerVase(ctx, 40, '#4d7a8c');
    for (let i = 0; i < 4; i++) {
      paintRect(ctx, pickRandom(goodsColors), 72, 122 - i * 6, 34 - i * 2, 5);
    }
  },
  (ctx: OffscreenCanvasRenderingContext2D) => paintFloorPlant(ctx, 64, 92, '#2f5a34'),
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintFloorPlant(ctx, 30, 70, '#4a7a3a');
    paintRect(ctx, '#c9d6d8', 70, 100, 16, 28);
    paintRect(ctx, '#8c5a2a', 92, 96, 10, 32);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let i = 0; i < 3; i++) {
      const x = 34 + i * 30;
      const candleHeight = [16, 24, 11][i];
      paintRect(ctx, '#f0ead8', x - 4, 120 - candleHeight, 8, candleHeight);
      paintEllipse(ctx, '#ffc860', x, 115 - candleHeight, 2.6, 5);
    }
    ctx.fillStyle = '#b8923a';
    ctx.beginPath();
    ctx.moveTo(6, 120);
    ctx.lineTo(122, 120);
    ctx.lineTo(100, 127);
    ctx.lineTo(28, 127);
    ctx.fill();
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintFlowerVase(ctx, 88, '#a8505a');
    paintFloorPlant(ctx, 34, 52);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let i = 0; i < 4; i++) {
      const x = 20 + i * 29;
      paintEllipse(ctx, '#b8d0c8', x, 114, 8, 13);
      paintRect(ctx, '#c8a040', x - 6, 99, 12, 4);
    }
  },
];

const paintShelf = (ctx: OffscreenCanvasRenderingContext2D, x: number, y: number, width: number, color: string) => {
  paintRect(ctx, 'rgba(0,0,0,.35)', x, y + 2, width, 3);
  paintRect(ctx, color, x, y, width, 2.5);
};

const paintBottle = (ctx: OffscreenCanvasRenderingContext2D, x: number, bottomY: number, height: number, color: string) => {
  paintRect(ctx, color, x, bottomY - height * 0.7, 4, height * 0.7);
  paintRect(ctx, color, x + 1.2, bottomY - height, 1.6, height * 0.35);
  paintRect(ctx, 'rgba(255,255,255,.55)', x + 0.6, bottomY - height * 0.45, 2.6, height * 0.2);
};

const paintBreadLoaf = (ctx: OffscreenCanvasRenderingContext2D, x: number, y: number, radius: number) => {
  paintEllipse(ctx, pickRandom(['#b8752e', '#d29a4a', '#8f5522']), x, y - radius * 0.45, radius, radius * 0.5);
  ctx.strokeStyle = 'rgba(255,230,180,.7)';
  ctx.lineWidth = 1;
  for (const cut of [-0.4, 0, 0.4]) {
    ctx.beginPath();
    ctx.moveTo(x + cut * radius - 1, y - radius * 0.7);
    ctx.lineTo(x + cut * radius + 2, y - radius * 0.35);
    ctx.stroke();
  }
};

const bottleColors = ['#2f5a34', '#7a3b1e', '#c9a24a', '#5b1f2a', '#a8c4b8', '#2a3f5e'];

/** широкие витрины: книги, пекарня, бар, цветы, сувениры, аптека */
const storeWindows = [
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintBookshelves(ctx, 4, 20, 120, 106, 7);
    paintBookshelves(ctx, 132, 20, 120, 106, 7);
    paintRect(ctx, '#c8922e', 4, 12, 248, 6);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintRect(ctx, '#c9a54a', 10, 40, 150, 2);
    for (let i = 0; i < 20; i++) {
      paintDress(ctx, 16 + i * 7.4, 42, 34 + shopArtRandom() * 18, pickRandom(goodsColors.concat(blossomColors)));
    }
    paintRect(ctx, '#c9a54a', 10, 100, 150, 2);
    for (let i = 0; i < 14; i++) {
      paintRect(ctx, pickRandom(goodsColors.concat(blossomColors)), 12 + i * 10.5, 104, 9, 14);
    }
    paintRect(ctx, '#8a6a2c', 178, 26, 40, 98);
    paintRect(ctx, '#c6d6de', 181, 29, 34, 92);
    paintRect(ctx, '#e9eef2', 190, 34, 5, 80);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let shelf = 0; shelf < 4; shelf++) {
      paintShelf(ctx, 8, 48 + shelf * 22, 150, '#8a5b32');
      for (let i = 0; i < 13; i++) {
        paintBreadLoaf(ctx, 16 + i * 11, 48 + shelf * 22, 5.4);
      }
    }
    paintRect(ctx, '#1d2422', 170, 30, 76, 52);
    for (let i = 0; i < 6; i++) {
      paintRect(ctx, i ? '#e8e2d0' : '#f2c14e', 176, 36 + i * 7.5, 30 + shopArtRandom() * 32, 2.4);
    }
    paintRect(ctx, '#5c3a1f', 166, 94, 84, 34);
    paintRect(ctx, '#c9cfd2', 206, 74, 26, 20);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintRect(ctx, '#ffcf86', 14, 26, 150, 66);
    for (let shelf = 0; shelf < 3; shelf++) {
      paintShelf(ctx, 14, 48 + shelf * 21, 150, '#3a2414');
      for (let i = 0; i < 24; i++) {
        paintBottle(ctx, 16 + i * 6.1, 48 + shelf * 21, 13 + shopArtRandom() * 5, pickRandom(bottleColors));
      }
    }
    paintRect(ctx, '#4a2a18', 6, 98, 190, 30);
    paintRect(ctx, '#c9a54a', 6, 96, 190, 3);
    for (let i = 0; i < 4; i++) {
      paintRect(ctx, '#c9cfd2', 60 + i * 12, 82, 3, 14);
      paintRect(ctx, pickRandom(blossomColors), 59 + i * 12, 76, 5, 8);
    }
    paintFramedPicture(ctx, 206, 40, 36, 44);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let row = 0; row < 3; row++) {
      for (let column = 0; column < 9; column++) {
        const x = 16 + column * 28;
        const y = 56 + row * 30;
        paintRect(ctx, pickRandom(['#6b7a80', '#a5583a', '#cfd4d2']), x - 6, y + 4, 12, 13);
        paintBouquet(ctx, x, y - 3, 11, pickRandom(blossomColors));
      }
    }
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let shelf = 0; shelf < 4; shelf++) {
      paintShelf(ctx, 8, 46 + shelf * 24, 240, '#8a5b32');
      for (let i = 0; i < 17; i++) {
        const x = 16 + i * 14;
        const shelfY = 46 + shelf * 24;
        const color = pickRandom(blossomColors);
        if (shelf % 2) {
          paintEllipse(ctx, color, x, shelfY - 6, 4.6, 6);
          paintEllipse(ctx, color, x, shelfY - 14, 3.4, 3.6);
          paintEllipse(ctx, '#f0d0b0', x, shelfY - 14, 2, 2.2);
          paintEllipse(ctx, '#f2c14e', x, shelfY - 5, 2);
        } else {
          paintRect(ctx, color, x - 4, shelfY - 11, 8, 10);
          ctx.strokeStyle = color;
          ctx.lineWidth = 1.5;
          ctx.beginPath();
          ctx.arc(x + 5, shelfY - 6, 3, -1.5, 1.5);
          ctx.stroke();
        }
      }
    }
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let shelf = 0; shelf < 5; shelf++) {
      paintShelf(ctx, 8, 42 + shelf * 19, 168, '#dfe3e3');
      for (let x = 10; x < 172;) {
        const width = 5 + shopArtRandom() * 6;
        paintRect(ctx, pickRandom(blossomColors.concat(bottleColors)), x, 42 + shelf * 19 - 8 - shopArtRandom() * 6, width - 1, 14);
        paintRect(ctx, '#efe9da', x, 42 + shelf * 19, ((168 - x > 0) as boolean, 0), 0);
        x += width;
      }
    }
    paintRect(ctx, '#d7e6ee', 186, 24, 62, 102);
    for (let row = 0; row < 4; row++) {
      for (let column = 0; column < 8; column++) {
        paintBottle(ctx, 190 + column * 7, 50 + row * 23, 16, pickRandom(bottleColors));
      }
    }
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let shelf = 0; shelf < 4; shelf++) {
      paintShelf(ctx, 8, 48 + shelf * 23, 240, '#6b4527');
      for (let i = 0; i < 14; i++) {
        const x = 18 + i * 17;
        const shelfY = 48 + shelf * 23;
        if ((i + shelf) % 3) {
          paintRect(ctx, pickRandom(['#1d5a3a', '#8a2a2a', '#c9a24a', '#2a3f6e']), x - 5, shelfY - 14, 10, 14);
          paintRect(ctx, '#e8dcc0', x - 3.5, shelfY - 10, 7, 5);
        } else {
          paintEllipse(ctx, '#f3f0ea', x, shelfY - 6, 6.5, 6);
          paintRect(ctx, '#2f5bb7', x - 6, shelfY - 7, 12, 2);
          paintEllipse(ctx, '#f3f0ea', x + 8, shelfY - 7, 2.5, 1.2);
        }
      }
    }
  },
];

const paintDressForm = (ctx: OffscreenCanvasRenderingContext2D, x: number, dressColor: string, scale = 1) => {
  paintEllipse(ctx, '#e6ddd0', x, 16, 6, 8);
  paintDress(ctx, x, 26, 74, dressColor);
  ctx.lineWidth = 6;
  ctx.lineCap = 'round';
  ctx.strokeStyle = '#e6ddd0';
  for (const side of [-1, 1]) {
    ctx.beginPath();
    ctx.moveTo(x + side * 9, 30);
    ctx.lineTo(x + side * 15, 54);
    ctx.lineTo(x + side * 10, 66);
    ctx.stroke();
  }
  paintRect(ctx, '#8a8a8a', x - 1.5, 98, 3, 28);
  paintRect(ctx, '#8a8a8a', x - 10, 124, 20, 3);
};

const paintCakeStand = (ctx: OffscreenCanvasRenderingContext2D, x: number, topY: number, width: number) => {
  paintRect(ctx, '#c9a54a', x - width / 2, topY, width, 2.5);
  paintRect(ctx, '#c9a54a', x - 1.5, topY, 3, 127 - topY);
  paintRect(ctx, '#c9a54a', x - 8, 124, 16, 3);
};

/** узкие витрины: книги, платья, торты, вино, матрёшки, фрукты */
const boutiqueWindows = [
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (const [x, stackHeight] of [
      [22, 4],
      [62, 6],
      [100, 3],
    ]) {
      for (let i = 0; i < stackHeight; i++) {
        paintRect(ctx, pickRandom(goodsColors), x - 16 + shopArtRandom() * 4, 120 - i * 7, 32 - shopArtRandom() * 5, 6.4);
      }
    }
    for (let i = 0; i < 4; i++) {
      ctx.save();
      ctx.translate(18 + i * 30, 74);
      ctx.rotate(-0.12 + 0.08 * i);
      paintRect(ctx, pickRandom(goodsColors), -11, -17, 22, 32);
      paintRect(ctx, '#e8dcc0', -7, -11, 14, 3);
      ctx.restore();
    }
    paintRect(ctx, '#6b4527', 2, 90, 124, 3);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintDressForm(ctx, 36, '#7c2f35');
    paintDressForm(ctx, 88, '#2f4b5e');
    paintRect(ctx, '#c8892a', 108, 112, 14, 14);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintCakeStand(ctx, 30, 88, 44);
    paintCakeStand(ctx, 92, 72, 52);
    paintEllipse(ctx, '#f3e6d0', 30, 80, 17, 9);
    paintEllipse(ctx, '#d8404a', 30, 71, 3);
    paintEllipse(ctx, '#7a4426', 92, 64, 20, 9);
    for (let i = 0; i < 5; i++) {
      paintEllipse(ctx, '#f3e6d0', 78 + i * 7, 56, 2.6);
    }
    for (let i = 0; i < 8; i++) {
      paintBreadLoaf(ctx, 10 + i * 15.5, 125, 8);
    }
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let i = 0; i < 9; i++) {
      paintBottle(ctx, 8 + i * 13, 126, 44 + shopArtRandom() * 16, pickRandom(bottleColors));
    }
    paintEllipse(ctx, '#8a5b32', 104, 60, 18, 20);
    for (const offsetY of [-9, 0, 9]) {
      paintRect(ctx, '#3a2414', 86, 59 + offsetY, 36, 2);
    }
    paintRect(ctx, '#5c3a1f', 80, 80, 48, 4);
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let i = 0; i < 5; i++) {
      const x = 14 + i * 25;
      paintRect(ctx, pickRandom(['#6b7a80', '#a5583a', '#cfd4d2']), x - 8, 100, 16, 26);
      paintBouquet(ctx, x, 84 - (i & 1) * 10, 16, blossomColors[i]);
    }
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let i = 0; i < 4; i++) {
      const scale = 1 - 0.18 * i;
      const x = 20 + i * 27;
      paintEllipse(ctx, '#c0392b', x, 126 - 19 * scale, 13 * scale, 19 * scale);
      paintEllipse(ctx, '#c0392b', x, 126 - 42 * scale, 9 * scale, 10 * scale);
      paintEllipse(ctx, '#f0d0b0', x, 126 - 42 * scale, 5.5 * scale, 6 * scale);
      paintEllipse(ctx, '#f2c14e', x, 126 - 18 * scale, 7 * scale, 9 * scale);
    }
    paintRect(ctx, '#8a5b32', 8, 58, 112, 3);
    for (let i = 0; i < 6; i++) {
      paintRect(ctx, pickRandom(blossomColors), 14 + i * 18, 44, 12, 14);
    }
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    for (let shelf = 0; shelf < 3; shelf++) {
      paintRect(ctx, '#8a5b32', 4 + shelf * 8, 102 - shelf * 22, 120 - shelf * 16, 3);
      for (let i = 0; i < 9 - shelf; i++) {
        paintEllipse(ctx, pickRandom(['#d8404a', '#e88a3a', '#7aa03a', '#f2c14e']), 12 + shelf * 8 + i * 13, 96 - shelf * 22, 6);
      }
    }
    for (let i = 0; i < 6; i++) {
      paintRect(ctx, pickRandom(blossomColors), 6 + i * 20, 108, 17, 18);
    }
  },
  (ctx: OffscreenCanvasRenderingContext2D) => {
    paintEllipse(ctx, '#c9a54a', 64, 84, 20, 24);
    paintRect(ctx, '#c9a54a', 50, 54, 28, 8);
    paintEllipse(ctx, '#c9a54a', 64, 50, 9, 7);
    paintRect(ctx, '#8a6a2c', 54, 106, 20, 18);
    paintRect(ctx, '#8a6a2c', 84, 90, 10, 3);
    for (const x of [20, 106]) {
      paintEllipse(ctx, '#f3f0ea', x, 116, 14, 11);
      paintRect(ctx, '#2f5bb7', x - 14, 113, 28, 3);
      paintEllipse(ctx, '#f3f0ea', x, 103, 4);
    }
  },
];

/** текстурный атлас: витрины и карты глубины лепнины */
export const buildFacadeAtlas = () => {
  const canvas = new OffscreenCanvas(1024, 1024);
  const ctx = canvas.getContext('2d', {
    willReadFrequently: true,
  })!;
  ctx.lineCap = 'round';
  const paintCell = (painter: ShopPainter, index: number, cellWidth: number, rowTop: number) => {
    const perRow = 1024 / cellWidth;
    shopWindowsState.shopArtSeed = index * 7919 + 13;
    ctx.save();
    ctx.beginPath();
    ctx.rect((index % perRow) * cellWidth, rowTop + ((index / perRow) | 0) * 128, cellWidth, 128);
    ctx.clip();
    ctx.translate((index % perRow) * cellWidth, rowTop + ((index / perRow) | 0) * 128);
    painter(ctx);
    ctx.restore();
  };
  furnitureWindows.forEach((painter, i) => paintCell(painter, i, 256, 0));
  fashionWindows.forEach((painter, i) => paintCell(painter, i, 128, 256));
  storeWindows.forEach((painter, i) => paintCell(painter, i, 256, 512));
  boutiqueWindows.forEach((painter, i) => paintCell(painter, i, 128, 768));
  shopWindowPainters.forEach((painter, i) => paintCell(painter, i, 128, 896));
  const atlas = new Uint8Array(1024 * 1536 * 4);
  const pixels = ctx.getImageData(0, 0, 1024, 1024).data;
  canvas.width = canvas.height = 1;
  for (let row = 0; row < 8; row++) {
    for (let line = 0; line < 128; line++) {
      const source = (row * 128 + 127 - line) * 1024 * 4;
      atlas.set(pixels.subarray(source, source + 1024 * 4), (512 + row * 128 + line) * 1024 * 4);
    }
  }
  ornamentReliefs.forEach((relief, reliefIndex) => {
    const cellX = (reliefIndex % 4) * 256;
    const cellY = (reliefIndex >> 2) * 128;
    for (let py = 0; py < 128; py++) {
      for (let px = 0; px < 256; px++) {
        const depth = relief(((px + 0.5) / 128 - 1) * 1.35 * reliefAspect, (py + 0.5) / 128);
        const offset = ((cellY + py) * 1024 + cellX + px) * 4;
        atlas[offset] = atlas[offset + 1] = atlas[offset + 2] = clampUnit((depth + 0.05) / 0.35) * 255;
        atlas[offset + 3] = 255;
      }
    }
  });
  return atlas;
};
