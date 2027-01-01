---
name: add-weapon
description: Добавить в игру новое оружие с моделью, звуками, иконкой, модулями и поддержкой в бою. Использовать, когда просят новый ствол или меняют состав арсенала.
---

# Новое оружие

Образец целиком: `git show 0cdff0a --stat` (шесть стволов сразу). Все места одного ствола: `grep -rni vityaz client/src client/scripts client/tests server/src --include='*.ts' --include='*.rs'`. Новому имени нужны строки там же.

## 1. Модель и звук

- Модель `.glb` в `client/models/`. Источник и лицензию записать в `client/models/README.md`. Подходит CC0, у другой лицензии прочитать условия. До скачивания спросить человека.
- Цвета и сборка: `client/scripts/gun-models.ts`. Ставить голое оружие: прицел, глушитель и рукоять это модули.
- Звуки в `client/sounds/`: `<имя>-shot-1.m4a` и `-2`, с глушителем `<имя>-quiet-1.m4a` и `-2`. Две записи, чтобы очередь не звучала одинаково. Источники в `client/sounds/README.md`.

## 2. Сервер

- `server/src/protocol.rs`: имя в `Weapon` и новая `VERSION`. Затем `cargo run --locked --bin protocol`: он обновит `client/src/net/protocol.ts`.
- `server/src/weapons.rs`: урон, темп, дальность.
- `server/src/battle/stock.rs`: как часто попадается в ящиках боя.
- `server/src/battle/bots/gun.rs`: как с ним обращаются боты.

## 3. Клиент

Всё в `client/src/weapon/`, если не сказано иное:

| Файл | Что |
|---|---|
| `catalog.ts` | название, магазин, урон, темп. Урон и темп те же, что на сервере: совпадение проверяет тест |
| `models/guns.ts` | сборка модели и место рук |
| `aim.ts`, `accuracy.ts`, `hipfire.ts` | вид в прицеле, разброс в прицеле и от бедра |
| `recoil/profiles.ts` | отдача |
| `gun-sound/table.ts`, `shells.ts` | звуки и гильзы |
| `icons.ts` | иконка: силуэт этой же модели сбоку, повёрнут как соседние |
| `modules/catalog.ts`, `modules/mounts.ts` | какие модули встают и куда |
| `sprint/pose.ts` | как держат на бегу |
| `crates/grid.ts` | попадается ли в ящиках города |
| `../net/guns.ts`, `../net/body/arms.ts` | как оружие выглядит в руках других игроков |

Модуль не меняет урон, темп и дальность: их проверяет сервер. Первым в каждом ряду модулей идёт то, с чем оружие находят, у магазина это самый маленький.

## 4. Тесты

- Добавить имя в списки в `tests/weapon/` и `tests/support/subjects/weapon.ts`.
- `tests/weapon/balance.test.ts` решает, кто на какой дистанции сильнее. Новое оружие должно занять своё место, а не стать лучшим везде.
- `npm run test:record` запишет эталоны новой модели и отдачи. В `git diff` не должны измениться эталоны старых стволов.

## 5. Посмотреть

    npm run play -- gun:<имя> snap:бедро aim:on snap:мушка aim:off fire:300 state key:KeyX wait:1000 snap:модули key:KeyX wait:400 key:KeyR wait:800 snap:перезарядка
    npm run play -- --no-build gun:<имя> fit:sight=collimator fit:muzzle=suppressor snap:обвес aim:on snap:прицел

На снимках проверить: точка прицела в центре экрана, мушка и целик на одной линии, модули касаются оружия, руки держат его, иконка справа похожа на модель. Звук и отдачу оценивает человек.

Дальше по скиллу `feature`, с шага «Отправить».
