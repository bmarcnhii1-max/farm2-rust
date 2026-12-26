Колодец и полив по Well.xml / game.js

Источник: `data/houses/Well.xml` (Up0..Up3), `data/Grass.xml`,
`game.js` (`Well.prototype.fill/update/tick/switchToAutoFill`,
`GameField.prototype.addGrass`, `ProductionPet.prototype.eatGrass`).

## Параметры Up0..Up3

| Уровень | DeltaWater (расход на полив) | ReloadTime (с) | FillWellCost | Спрайт |
|---|---|---|---|---|
| 0 | 20 | 3 | 19 | `houses/well_step/house_well_step_1` 64×50, 16 кадров |
| 1 | 15 | 4 | 17 | `..._2` 66×60, 16 кадров |
| 2 | 10 | 3 | 15 | `..._3` 88×76, 8 кадров (2 слоя) |
| 3 | 1 | 4 | 7 | `..._4` 84×74, 8 кадров (2 слоя), autoFill |

Виртуальный кадр 900×600 = веб-кадр ×1: одна ступень stage-единиц ×1.875.
Позиция колодца `250 80` → центр virtual (418.75, 150); спрайт
масштабируется ×1.875. Индикатор `misc/indicator_water` (6×26, 27 кадров,
кадр 0 = полный бак, 26 = пустой) рисуется на virtual (468, 124) 11.25×48.75
и скрыт на Up3 (`indicator.visible=false`).

## Модель воды

- `water` 0..100 (`ProgressMaxValue=100, ProgressCurrentValue=100`),
  стартует со 100. Свободной регенерации нет (`well_regen` удалён).
- Клик по колодцу (`well_click`, `Well.onmouseup`):
  - уровень < 3: если `water <= 0 && !water_reloading` — списать
    `FillWellCost` и включить `water_reloading` (при нехватке денег —
    «Not enough money!» / звук ошибки); иначе ничего.
  - уровень 3: `auto_fill = !auto_fill` (`switchToAutoFill`), звук
    `Sounds_action_well_auto.wav` при включении.
- `update` (`Well.tick`): при `water_reloading` вода растёт линейно
  `water += 100·dt / ReloadTime` до 100, затем `water_reloading=false`
  (анимация колодца 16/8 кадров по 0.7 с крутится, пока идёт заливка).
- `add_grass` (`GameField.addGrass(e)`): на уровне < 3 и при
  `water > 0 && !water_reloading` списывает `DeltaWater` и вызывает
  `spawn_grass`; при 0 воды возвращает код 2 («Not enough water!»),
  при заливке — 0 (как в вебе: `0==waterActual||reloading → return`).
- `spawn_grass`: сетка 3×3 (`a,r ∈ 0..3`, пропуск `r==2 && a!=1`) с шагом
  5 stage-единиц вокруг точки: `dx = a==1 ? -5+5r : -8+5r`, `dy = -5+5a`
  (×1.875 px); центральная клетка — `misc/water_drops` (21 кадр, ~30 fps,
  удаляется после последнего) и трава с ростом до кадра 6, остальные 6
  кустов — до кадра 2 (`misc/grass_new`, 15 кадров, 48×40 → 90×75 px).
  Каждый полив создаёт `Patch{id}` (еда для животных); когда животные
  съедают патч, его кусты удаляются в `prune_patches`.

## Up3 autoFill (endless)

- `buy_endless_money(0)` при достижении 3-го уровня включает `auto_fill`
  (как `Well.prototype.upgrade`: `3==curUp && switchToAutoFill()`).
- В `update` при `auto_fill` и `money >= FillWellCost` копится
  `auto_fill_t`: каждые 1000 мс списывается `FillWellCost`, поливается
  случайная точка поля (`t=120..395, s=115..245` stage → virtual
  x 175..690, y 216..459), `water -= DeltaWater` (не ниже 0). Если денег
  меньше `FillWellCost` — `auto_fill` выключается (`switchToAutoFill`).
- Ручной клик по полю на Up3 игнорируется (`3!=curUp && addGrass(e)`).

## Проверка

- `web_well_model_and_grass`: параметры Up0/Up1, 7 кустов + 1 всплеск,
  сетка смещений, рост до кадров 2/6, удаление всплеска, 5 кликов до 0,
  возврат кода 2 при пустом баке, отсутствие бесплатной регенерации,
  оплата 19 и заливка за 3 с (50 на 1.5 с), запрет полива при заливке,
  нехватка денег, удаление кустов вместе с патчем.
- `web_well_autofill_up3`: тумблер Up3, игнор клика по полю, оплата
  раз в секунду (7 денег, `water -= 1`), выключение при нехватке денег,
  включение autoFill после звёздного апгрейда колодца в endless.
- Кадры: `docs/grass-after.png` (два полива: 7+7 кустов, всплеск, бак 60),
  `docs/play13-after.png` / `docs/endless-after.png` (спрайт Up0 и
  индикатор). Всего тестов: 39 passed.

Ограничение: звук `action_watering` при autoFill (раз в секунду из
`Well.tick`) не проигрывается; куст/всплеск рисуются в одном слое с
другими эффектами без z-index веб-сцены; расход воды животными при
поедании травы не детализирован до уровня `ProductionPet.life`.

## Сверка с farm2.exe (дизассемблер)

- cWell::process (`0x470033`): вода хранится в Progress `well+0x2d4`
  (`+0x230` max=100, `+0x234` current). Флаг «можно залить» `well+0x2e4`
  выставляется при `water <= 1e-5 && !reloading`; `well+0x2e5` — идёт
  заливка, `well+0x2e6` — autoFill, `well+0x2dc` — ArrowPointer,
  `well+0x2d8` — CostText (виден при пустом баке), `well+0x2e8` —
  `ClickWellAutoSound`.
- cWell::clicked (`0x46ec03`): при уровне 3 переключает `well+0x2e6` и
  всегда (вкл и выкл) играет `ClickWellAutoSound`; таймер autoFill
  `game+0x2a0` кликом не сбрасывается. При уровне < 3 требуется флаг
  `well+0x2e4` (вода <= 1e-5), списывается `FillWellCost[level]`
  (`well+level*0x34+0x2f4`) и `0x46e7d0` ставит `2e5=1, 3c=1` — старт
  заливки.
- Заливка: `water += dt * 100 / ReloadTime[level]` (`+0x2ec`), пока
  `water < 100`; `setWater` (`0x40fba0`) ограничивает только сверху.
- cWell::load (`0x470fd0`, вызывается из `0x4346ba`): `well+0x2e6 = 1` —
  колодец при загрузке уровня создаётся с включённым autoFill (в Rust при
  старте кампании с `profile.upgrades[0] >= 3`).
- Авто-полив (`cGame::process`, `0x42b700..0x42b991`, уровень 3 и
  `well+0x2e6 != 0`): `game+0x2a0 += dt`; при `timer > GrassAppearanceTime`
  (`game+0x29c`, Game.xml = 1 с, строго `>`) и `money >= FillWellCost`:
  деньги списываются, `timer = 0`, точка выбирается `0x43b4a0` отбраковкой
  в `MovingZone` OutsideRect `175 185 615 445` (октагон со срезами
  `240 230 / 550 230 / 550 380 / 220 380`, проверка `0x43ac30`) и
  зажимается полями `Grass@a=50`, `Grass@b=35` → x `225..565`,
  y `220..410`; затем `0x425420` (addGrass). Вода не расходуется;
  при нехватке денег autoFill остаётся включённым, таймер продолжает
  расти и оплата пройдёт сразу при достатке денег. При выключенном
  autoFill таймер замирает (не сбрасывается).
- `0x425420` (addGrass): играет `GrassSound` (`game+0x5c4`), но пропускает
  его при уровне колодца 3 — при авто-поливе звука `action_watering` нет.
- Ручной полив (`0x42b9aa..0x42ba43`): при `water > 0` и `!reloading`
  списывает `DeltaWater[level]` (`well+level*0x34+0x2f0`) через
  `setWater` без нижнего ограничения (при Up1 вода может стать -5),
  затем `0x425420` играет `GrassSound`.

Тесты: `web_well_autofill_up3`,
`exe_well_water_goes_negative_and_empty_threshold`,
`exe_moving_zone_octagon_and_autofill_grass_bounds`. Всего 114 passed.
