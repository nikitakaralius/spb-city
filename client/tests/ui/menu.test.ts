import assert from 'node:assert/strict';
import { test } from 'node:test';

import { createDesktop } from '../support/life-page.ts';

const WALK_HINT = 'WASD — идти, Shift — бежать, Space — прыгнуть, Q — действие, H — помощь, E — войти, C — присесть, J — взлететь, L — подписи';

test('Start_WithoutMouse_LeavesPageUntouched', async () => {
  // Arrange
  const desktop = await createDesktop({ mouse: false });

  // Act
  const event = desktop.press('Tab');

  // Assert
  assert.equal(desktop.find('#menu'), null);
  assert.equal(desktop.isOpen(), false);
  assert.equal(event.defaultPrevented, false);
});

test('Start_Page_MovesSearchAndButtonsIntoMenu', async () => {
  // Arrange
  const queries = ['#q', '#res', '#mm', '#mv', '#ma', '#bq'];

  // Act
  const desktop = await createDesktop();

  // Assert
  assert.deepEqual(queries.filter((query) => desktop.find('#menu').contains(desktop.find(query))), queries);
  assert.equal(desktop.isOpen(), false);
});

test('Tab_MenuClosed_OpensMenuAndHidesKeyFromGame', async () => {
  // Arrange
  const desktop = await createDesktop();
  let heard = false;
  desktop.body.addEventListener('keydown', () => (heard = true));

  // Act
  const event = desktop.press('Tab');

  // Assert
  assert.equal(desktop.isOpen(), true);
  assert.equal(event.defaultPrevented, true);
  assert.equal(heard, false);
});

test('Tab_MenuOpen_ClosesAndCapturesCursor', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.press('Tab');

  // Act
  desktop.press('Tab');

  // Assert
  assert.equal(desktop.isOpen(), false);
  assert.equal(desktop.cursor.requests, 1);
});

test('Tab_HeldDown_TogglesOnce', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.press('Tab');

  // Act
  desktop.press('Tab', { repeat: true });

  // Assert
  assert.equal(desktop.isOpen(), true);
});

for (const modifier of ['ctrlKey', 'metaKey', 'altKey'])
  test(`Tab_With${modifier}_IsLeftToBrowser`, async () => {
    // Arrange
    const desktop = await createDesktop();

    // Act
    const event = desktop.press('Tab', { [modifier]: true });

    // Assert
    assert.equal(desktop.isOpen(), false);
    assert.equal(event.defaultPrevented, false);
  });

test('Tab_GameNotStarted_DoesNothing', async () => {
  // Arrange
  const desktop = await createDesktop({ playing: false });

  // Act
  const event = desktop.press('Tab');

  // Assert
  assert.equal(desktop.isOpen(), false);
  assert.equal(event.defaultPrevented, false);
});

for (const screen of ['gpon', 'mapon', 'bare'])
  test(`Tab_On${screen}Screen_DoesNotOpenMenu`, async () => {
    // Arrange
    const desktop = await createDesktop();
    desktop.body.classList.add(screen);

    // Act
    desktop.press('Tab');
    desktop.menu.open();

    // Assert
    assert.equal(desktop.isOpen(), false);
  });

test('Escape_MenuClosed_OpensMenu', async () => {
  // Arrange
  const desktop = await createDesktop();

  // Act
  desktop.press('Escape');

  // Assert
  assert.equal(desktop.isOpen(), true);
});

for (const [ms, open] of [[290, true], [310, false]] as const)
  test(`Escape_${ms}MsAfterOpening_${open ? 'KeepsMenuOpen' : 'ClosesWithoutCapture'}`, async () => {
    // Arrange
    const desktop = await createDesktop();
    desktop.press('Tab');
    desktop.wait(ms);

    // Act
    desktop.press('Escape');

    // Assert
    assert.equal(desktop.isOpen(), open);
    assert.equal(desktop.cursor.requests, 0);
  });

test('Escape_WhileTyping_IsLeftToSearch', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.press('Slash');
  desktop.wait(400);

  // Act
  const event = desktop.pressIn('#q', 'Escape');

  // Assert
  assert.equal(desktop.isOpen(), true);
  assert.equal(event.defaultPrevented, false);
});

for (const code of ['Slash', 'Enter'])
  test(`${code}_MenuClosed_OpensMenuWithSearch`, async () => {
    // Arrange
    const desktop = await createDesktop();

    // Act
    const event = desktop.press(code);

    // Assert
    assert.equal(desktop.isOpen(), true);
    assert.equal(document.activeElement, desktop.find('#q'));
    assert.equal(event.defaultPrevented, true);
  });

test('Enter_OnFocusedButton_PressesButtonOnly', async () => {
  // Arrange
  const desktop = await createDesktop();

  // Act
  const event = desktop.pressIn('#bmap', 'Enter');

  // Assert
  assert.equal(desktop.isOpen(), false);
  assert.equal(event.defaultPrevented, false);
});

test('Slash_WhileTyping_IsTyped', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.press('Slash');

  // Act
  const event = desktop.pressIn('#q', 'Slash');

  // Assert
  assert.equal(event.defaultPrevented, false);
});

test('Enter_InSearchWithResults_ClosesMenuAndCapturesCursor', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.press('Slash');
  desktop.find('#res').innerHTML = '<button></button>';

  // Act
  desktop.pressIn('#q', 'Enter');
  const rightAway = desktop.isOpen();
  desktop.wait(1);

  // Assert
  assert.deepEqual([rightAway, desktop.isOpen()], [true, false]);
  assert.equal(desktop.cursor.requests, 1);
});

test('Enter_InSearchWithoutResults_KeepsMenuOpen', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.press('Slash');

  // Act
  desktop.pressIn('#q', 'Enter');
  desktop.wait(100);

  // Assert
  assert.equal(desktop.isOpen(), true);
});

test('OtherKey_MenuOpen_IsLeftToGame', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.press('Tab');

  // Act
  const event = desktop.press('KeyT');

  // Assert
  assert.equal(desktop.isOpen(), true);
  assert.equal(event.defaultPrevented, false);
});

test('Close_AfterSearch_TakesFocusFromSearch', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.press('Slash');

  // Act
  desktop.menu.close();

  // Assert
  assert.notEqual(document.activeElement, desktop.find('#q'));
});

test('Open_CursorCaptured_ReleasesCursor', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.captureCursor(desktop.find('#c'));

  // Act
  desktop.menu.open();

  // Assert
  assert.equal(desktop.menu.isOpen(), true);
  assert.equal(desktop.cursor.releases, 1);
});

test('Open_CursorFree_DoesNotReleaseCursor', async () => {
  // Arrange
  const desktop = await createDesktop();

  // Act
  desktop.menu.open();

  // Assert
  assert.equal(desktop.cursor.releases, 0);
});

test('Cursor_Captured_ClosesMenu', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.press('Tab');

  // Act
  desktop.captureCursor(desktop.find('#c'));

  // Assert
  assert.equal(desktop.isOpen(), false);
});

test('Cursor_Released_OpensMenuAfterShortDelay', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.captureCursor(desktop.find('#c'));

  // Act
  desktop.captureCursor(null);
  desktop.wait(50);
  const early = desktop.isOpen();
  desktop.wait(20);

  // Assert
  assert.deepEqual([early, desktop.isOpen()], [false, true]);
});

test('Cursor_ReleasedForMap_DoesNotOpenMenu', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.captureCursor(desktop.find('#c'));

  // Act
  desktop.captureCursor(null);
  desktop.body.classList.add('mapon');
  desktop.wait(100);

  // Assert
  assert.equal(desktop.isOpen(), false);
});

test('Start_ButtonGo_CapturesCursor', async () => {
  // Arrange
  const desktop = await createDesktop({ playing: false });

  // Act
  desktop.click('#go');

  // Assert
  assert.equal(desktop.cursor.requests, 1);
});

test('Click_OnTip_OpensMenuAndMarksItSeen', async () => {
  // Arrange
  const desktop = await createDesktop();
  const isNew = () => desktop.find('#more').classList.contains('new');
  const before = isNew();

  // Act
  desktop.click('#more');

  // Assert
  assert.equal(desktop.isOpen(), true);
  assert.deepEqual([before, isNew()], [true, false]);
});

for (const [name, query, captures] of [
  ['MoveMode', '#mm button', 1],
  ['Event', '#bfw', 1],
  ['Map', '#bmap', 0],
  ['Settings', '#bq', 0],
] as const)
  test(`Click_On${name}_ClosesMenu${captures ? 'AndCapturesCursor' : 'WithFreeCursor'}`, async () => {
    // Arrange
    const desktop = await createDesktop();
    desktop.press('Tab');

    // Act
    desktop.click(query);

    // Assert
    assert.equal(desktop.isOpen(), false);
    assert.equal(desktop.cursor.requests, captures);
  });

for (const [name, query] of [['GapBetweenModes', '#mm'], ['EventsHeader', '#mv .mb'], ['GapBetweenActions', '#ma'], ['Sound', '#bsnd']] as const)
  test(`Click_On${name}_KeepsMenuOpen`, async () => {
    // Arrange
    const desktop = await createDesktop();
    desktop.press('Tab');

    // Act
    desktop.click(query);

    // Assert
    assert.equal(desktop.isOpen(), true);
  });

test('Pointer_OnSearchResult_ClosesMenuAfterChoice', async () => {
  // Arrange
  const desktop = await createDesktop();
  desktop.press('Slash');
  desktop.find('#res').innerHTML = '<button></button>';

  // Act
  desktop.pointAt('#res button');
  desktop.wait(150);
  const early = desktop.isOpen();
  desktop.wait(20);

  // Assert
  assert.deepEqual([early, desktop.isOpen()], [true, false]);
  assert.equal(desktop.cursor.requests, 1);
});

for (const [name, query, open] of [['Inside', '#mm', true], ['Outside', '#c', false]] as const)
  test(`Pointer_${name}Menu_${open ? 'KeepsItOpen' : 'ClosesIt'}`, async () => {
    // Arrange
    const desktop = await createDesktop();
    desktop.press('Tab');

    // Act
    desktop.pointAt(query);

    // Assert
    assert.equal(desktop.isOpen(), open);
    assert.equal(desktop.cursor.requests, 0);
  });

test('Tips_OnFoot_ShowShortListForOneRow', async () => {
  // Arrange
  const hint = WALK_HINT;

  // Act
  const desktop = await createDesktop({ hint });

  // Assert
  assert.deepEqual(desktop.keysIn('#tips'), ['Shift', 'Пробел', 'C', 'ПКМ', 'F']);
});

test('Menu_OnFoot_ListsAllKeysExceptModeButtons', async () => {
  // Arrange
  const hint = WALK_HINT;

  // Act
  const desktop = await createDesktop({ hint });

  // Assert
  assert.deepEqual(desktop.keysIn('#menu'), ['WASD', 'Shift', 'Пробел', 'Q', 'H', 'E', 'C', 'L', 'Shift', 'Shift', 'C', 'ЛКМ', 'ПКМ', 'ПКМ', 'Shift', 'R', 'X', '1', '2', 'E', 'T', 'P', 'V', '−', '+', 'O', '/']);
});

for (const [mode, armed] of [['walk', true], ['roof', true], ['top', true], ['boat', true], ['car', false], ['fly', false], ['tram', false], ['sub', false]] as const)
  test(`Menu_In${mode}Mode_${armed ? 'Lists' : 'Omits'}WeaponKeys`, async () => {
    // Arrange
    const weaponKeys = ['ЛКМ', 'ПКМ', 'ПКМ', 'Shift', 'R', 'X', '1', '2', 'E'];

    // Act
    const desktop = await createDesktop({ mode, hint: 'WASD — двигаться' });

    // Assert
    assert.deepEqual(desktop.keysIn('#menu'), ['WASD', ...(mode === 'walk' ? ['Shift', 'Shift', 'C'] : []), ...(mode === 'walk' || mode === 'roof' ? ['Q'] : []), ...(armed ? weaponKeys : []), 'T', 'P', 'V', '−', '+', 'O', '/']);
    assert.deepEqual(desktop.keysIn('#tips'), mode === 'walk' ? ['Shift', 'Пробел', 'C', 'ПКМ', 'F'] : []);
  });

test('Tips_CombinedKeys_AreShownSeparately', async () => {
  // Arrange
  const hint = 'A и D — руль, Space или Backspace — тормоз, W + E — трюк, F и K — оба режима';

  // Act
  const desktop = await createDesktop({ mode: 'car', hint });

  // Assert
  assert.deepEqual(desktop.keysIn('#tips'), ['A', 'D', 'Пробел', '⌫', 'W', 'E', 'F', 'K']);
});

test('Tips_HintWithSentences_KeepsOnlyKeys', async () => {
  // Arrange
  const hint = 'WASD — идти, мышь — смотреть, L — подписи. Когда откроются двери, заходи в вагон';

  // Act
  const desktop = await createDesktop({ mode: 'sub', hint });

  // Assert
  assert.deepEqual(desktop.keysIn('#tips'), ['L']);
});

test('Tips_HintWithoutKeys_StayEmpty', async () => {
  // Arrange
  const hint = '1 из 12';

  // Act
  const desktop = await createDesktop({ mode: 'fly', hint });

  // Assert
  assert.deepEqual(desktop.keysIn('#tips'), []);
});

test('Tips_EngineChangesHint_FollowNewMode', async () => {
  // Arrange
  const desktop = await createDesktop({ hint: WALK_HINT });
  desktop.game.mode = 'car';

  // Act
  await desktop.changeHint('W — газ, S — тормоз');

  // Assert
  assert.deepEqual(desktop.keysIn('#tips'), ['W', 'S']);
  assert.deepEqual(desktop.keysIn('#menu'), ['W', 'S', 'T', 'P', 'V', '−', '+', 'O', '/']);
});
