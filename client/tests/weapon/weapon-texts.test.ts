import { test } from 'node:test';

import { matchesGolden } from '../support/golden.ts';
import { startRig } from '../support/weapon-rig.ts';

test('Start_StylesAndIcons_TextAsBefore', async () => {
  // Arrange
  // Act
  const { document, weapon } = await startRig();

  // Assert
  matchesGolden('weapon/weapon-texts', { style: document.head.innerHTML, page: document.body.innerHTML, icons: weapon.icons });
});
