Сверка баланса с веб-оригиналом

Источник: публичный веб-файл `data/LevelsRecords.xml` (сохранён в
`tools/LevelsRecords.xml`), а также `data/Game.xml`, `data/GameUI.xml`,
`data/houses/*.xml`, `data/products/*.xml`.
Инструменты: `tools/gen_levels.py` (генерация `src/levels.rs`) и
`tools/compare_levels.py` (сравнение всех 90 записей).

Найдено и исправлено:
- Level 11: стартовые деньги `0` -> `190` (веб `StartMoney="190"`).
- Level 65: золотое время `70` -> `80`, серебро `120`.
- Level 79: золотое время `130` -> `150`, серебро `240`.
- `src/levels.rs` перегенерирован из веб-XML: стартовые деньги, GoldTime,
  SilverTime, Prize/SilverPrize/GoldPrize, StartPets, Goals (порядок и типы,
  включая денежные условия), Houses с PosIndex/Upgrade, BearTimes с точными
  долями секунды (60.1, 160.2 и т.д.), AccessProduct (импорт самолётом).
- `Kind::price`: Dog/Cat/Ostrich были 2500/70000/2600, теперь
  2600/2500/70000 как `GameUI.xml` (Chicken 100, Pig 1000, Cow 10000).
  Раньше клик по иконке списывал не ту цену, что напечатана на ленте.
- Дома: деньги `Game.xml/Costs` items 4..15 совпадают с `HouseKind::cost`;
  время производства из `houses/*.xml`: мясорезка 4 ур. = 7 с (было 8),
  остальные 8 с; шесть домов (Fan, FlouryCake, MeatPacket, MeatSpice,
  PlumedHat, SourCream) имеют только Up0..Up3 — добавлен `max_level()=3`.
- Ценности продуктов сверены с 25 `products/*.xml`: все `Cost` совпадают
  (Egg 10, DriedEggs 40, Cake 80, FlouryCake 200, Meat 200, Sirloin 250,
  Bacon 350, Packet 500, Milk 1000, SourCream 1500, Butter 2500, Cheese 5000,
  Plume 7000, Fan 14000, PlumedHat 30000, CarnivalDress 60000, Flour 10,
  MeatPack 20, CheeseFerment 30, Hat 35, Textile 40, CagedBear 60/120/180/240).
- Период производства животных `ProductionPeriod=20` у Chicken/Pig/Cow/Ostrich
  совпадает с `Kind::period`.

Проверка:
`python tools/compare_levels.py` -> `counts 90 90`, `mismatched levels 0`.
Тест `web_key_levels_balance_match` фиксирует ключевые значения (Level 1,
11, 13, 65, 79), цены животных, время домов и ценность Cake.
Всего тестов: 29 passed.

## Импорт, таймеры и бесконечный режим

- Импорт самолётом: `src/levels.rs` теперь хранит не накопленный, а
  поуровневый `AccessProduct` из `LevelsRecords.xml`: 21 уровень — только
  Flour, 20 — Flour+MeatPack, 17 — +CheeseFerment, 1 — +Hat, 16 — все 5,
  15 — пусто. Endless предлагает все 5 продуктов (`game.js`,
  `AviaMenu.createMenu`). Цены совпадают с `Cost`: 10/20/30/35/40.
  `draw_plane_panel` и `plane_click` используют `import_list(g)`.
- Таймеры `noHouseDestroyTimer`/`noPetKillTimer` в `Field.preTick`
  уменьшаются только при `this.endless`; в `Game::update` теперь так же.
- Цены звёздных кнопок endless: порядок `xmlNameToUp()` точно
  Well=item0, Depot=item1, Car=item2, Avia=item3, затем 12 домов
  (items 4..15). Значения совпадают с `Game.xml/EndlessMode/OpeningCosts`.
- Сверка импорта добавлена в `tools/compare_levels.py`:
  `counts 90 90`, `mismatched levels 0`.
- Тест `web_imports_timers_and_endless_costs`: Level 13 продаёт только
  Flour (строка 1 отсутствует), endless продаёт CheeseFerment, таймеры
  уменьшаются только в endless, первые цены инструментов 30/15/30/30 и
  дома 15..3000.
- Всего тестов: 30 passed.

Ещё не сверено полностью: анимации производства/падения, визуальные
панели импорта (AviaMenu) и некоторые эффекты бесконечного режима.

## Задержки падения домов и животных (подтверждено)

`cGame::loadXML` (`0x423cf4`, `0x423d38`, `0x423d7c`) читает из `Game.xml`
пары `HousesFallDelay="0 2"`, `PetFallDelay="1 3"`, `BearFallDelay="0 2"`
в диапазоны `game+0x734`, `game+0x73c`, `game+0x744`. При создании
домов/животных (`0x42a3f6` и др.) задержка выбирается равномерно из
соответствующего диапазона. В Rust ранее стояли суженные диапазоны
`0.4..1.2` для домов и `1.0..2.2` для животных; исправлено на `0..2` и
`1..3`. Тест `house_and_pet_fall_delay_use_game_xml_ranges`.

## Время производства домов Up4 (подтверждено по Data.pack)

Проверены все 12 `Game/Houses/*House.xml`: у всех `Up0..Up3` времена
15/14/13/11 с, а `Up4` различается: Meat — 7 с;
Fan, FlouryCake, MeatPacket, MeatSpice, PlumedHat, SourCream — 7.5 с;
Butter, Cake, CarnivalDress, Cheese, DriedEggs — 8 с. В Rust ранее для
всех домов кроме Meat стояло 8 с; исправлено в `HouseKind::prod_time`.
Тест `all_house_prod_times_match_pack_upgrades`. Параметры перегрузки
(DeltaTimePart/ClicksNumMax/RecoverySpeed) сверены с XML и совпадают,
включая особые случаи MeatSpice и MeatPacket.

Дополнительно по `cProductionHouse::clicked` (`0x460773`) и
`cProductionHouse::process` (`0x45f1a3`) подтверждён механизм ускорения:
`Game.xml/ProductionHouses` задаёт `OverloadLastClickTimeMax="0.5"` и
`OverloadAnimSpeedUp="1.5"`. Повторный клик по работающему дому не позже
0.5 с после предыдущего поднимает флаг `house+0x318`; пока он активен,
`OverloadAnimSpeedUp` умножает только анимацию (`house+0x1a8`,
`0x45f231..0x45f243`, `0x45f2a6`), а прогресс производства
(`house+0x2f4`, `0x45f2ba`) и таймер `house+0x314` (`0x45f303`) идут от
реального `dt`. Таймер растёт только пока дом производит
(`house+0x2f8 && +0x2f9`), флаг сбрасывается при `timer >= 0.5`
(`0x45f319..0x45f332`).

Уточнение по `loadUpgrade` (`0x45e573..0x45e7c3`): `Overload@ClicksNum`
(50 у всех 12 домов) — это лимит кликов за одну партию и делитель при
масштабировании `DeltaTimePart`: в `0x45e79f` сохраняется
`DeltaTimePart * MaxProductionTime / ClicksNum`. Поэтому один клик по
работающему дому добавляет к прогрессу `0.075/0.084/0.13/0.154/0.16` с
для Cake Up0..Up4 (Up4 зависит от времени дома: Meat 0.14, FlouryCake
0.15). Счётчик кликов `house+0x310` при достижении `ClicksNum` (50)
блокирует дальнейшие клики в этой партии (`0x4607fc..0x460819`) и
сбрасывается в `0x45dce0` при старте следующей. `Overload@ClicksNumMax`
(150/130/110/90/70; MeatPacket Up1+ и MeatSpice — 150) задаёт максимум
шкалы перегруза (`0x45de00` → `0x45b390`): каждый клик снимает 1, при
`<= 0` дом разрушается (`0x4608a3..0x4608b9`), поэтому для разрушения
нужно 150 кликов в нескольких партиях без восстановления. В Rust
добавлены `House.clicks`, масштабирование дельты и тесты
`rapid_house_clicks_speed_up_production_and_animation`,
`exe_house_click_cap_and_scaled_delta_per_level`.

Завершение партии (`0x45f2e2..0x45f2f9`): прогресс сравнивается строго
`progress > MaxProductionTime`, затем ограничивается максимумом и
сбрасывается `anim_loop` (`house+0x3c = 0`). После этого кадр ждёт, пока
анимация дойдёт до конца (`anim_length=0.7` у всех домов; при выключенном
цикле базовый апдейт `0x5384b0` зажимает `anim_time` на `0.7`), и на
следующем кадре при точном равенстве `anim_time == anim_length`
вызывается `finishProduce` (`0x45f257..0x45f277`). В покое дом
сбрасывается на кадр 0 через `setFrame(0)` (`0x45f33b` → `0x53b800`) и
восстанавливает шкалу перегруза со скоростью `RecoverySpeed` (только при
`house+0x2f8 == 0`, `0x45f356`). В Rust добавлено поле `House.finishing`
и тест `exe_house_finishing_waits_for_animation_end`.

## Старт производства кликом из склада

По `cProductionHouse::clicked` (`0x4608f1`) клик по простаивающему дому
берёт из `cDepot` по каждому входному продукту
`count = min(ProductionNum, depot[input1], depot[input2])`; при `count > 0`
списывает его и запускает партию из `count` единиц (частичный запуск
разрешён), после чего прогресс идёт по `MaxProductionTime`. В Rust добавлен
`Game::start_house_from_depot`, вызываемый при клике по дому до выбора дома
для панели улучшения; тест `house_click_starts_production_from_depot_like_exe`.
Старая модель `stored`-входов, доставки полевых продуктов в дом и
автозапуска полностью удалена: `Dest::House`, поля `House.stored/ready` и
ветка выбора дома для приёма продуктов убраны. По `finishProduce`
(`0x45c473`) завершённая партия спавнит `batch_size` выходных продуктов
рядом с домом на поле; их нужно кликнуть и отправить на склад, как в
оригинале. Тесты `floury_cake_multi_input_cycle`,
`dried_eggs_single_input_cycle` и `level13_clicks_to_depot` переписаны под
эту механику. Рецептуры всех 12 домов сверены с конструкторами
`c*House` (`+0x2d0/+0x2d4/+0x2d8`): DriedEggs, Cake, FlouryCake, Meat,
MeatSpice, MeatPacket, SourCream, Butter, Cheese, Fan, PlumedHat,
CarnivalDress совпадают с `HouseKind::inputs/output`; тест
`all_house_recipes_match_exe_constructors`.
