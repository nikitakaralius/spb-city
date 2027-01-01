import { writeFileSync } from 'node:fs';
import { createGround } from './battlefields/ground.ts';
import { BATTLE, keyOf } from '../src/weapon/crates/grid.ts';
import { SEALED } from '../src/weapon/crates/sealed.ts';
import { readArenas } from './battlefields/arenas.ts';
import { openTown } from '../tests/support/real-town.ts';

const SIZE = 50;

const town = await openTown();
const sealed = new Set<string>();
(SEALED as Set<string>).clear();

for (const { name, x, y, radius } of readArenas()) {
  const ground = createGround(town as unknown as Parameters<typeof createGround>[0], { x, y, radius });
  const crates = BATTLE.cellsAround(x, y, Math.ceil(radius / SIZE) + 1)
    .map((cell) => BATTLE.placeCrate(town, cell))
    .filter((crate) => crate !== null)
    .filter((crate) => Math.hypot(crate.x - x, crate.y - y) < radius);
  const closed = crates.filter((crate) => !ground.isReachable(crate.x, crate.y));
  for (const crate of closed) sealed.add(keyOf(crate));
  console.log(`${name}: ящиков ${crates.length}, из них в глухих дворах ${closed.length}`);
}

writeFileSync(
  new URL('../src/weapon/crates/sealed.ts', import.meta.url),
  `/** Клетки боя, где случайное место попало в глухой двор. Создано командой node --import ./scripts/wgsl-hook.ts scripts/sealed-yards.ts, руками не править. */
export const SEALED: ReadonlySet<string> = new Set('${[...sealed].sort().join(' ')}'.split(' '));
`,
);
