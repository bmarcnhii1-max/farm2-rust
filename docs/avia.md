Панель импорта самолётом (AviaMenu) и анимации

- [x] Сверить `Depot.createMenuAvia`, `drawAviaProducts`, `addAviaBox`,
      `AirplaneUI.xml` и веб-кадр.
- [x] Скачать `images/2/avia/*`, `buttons/button_no`, `buttons/button_ok`,
      `buttons/button_3`, `depot/depot_menu_numbers`, `products_box/box_*`.
- [x] Переписать панель в `src/avia.rs` на точные координаты веба.
- [x] Корзина самолёта: +1/+5 добавляют товар в заказ (ёмкости Flour 5,
      MeatPack 10, CheeseFerment 15, Hat 3, Textile 5), долг считается по
      `Cost`; Ok списывает деньги и выкладывает товары на поле, Cancel
      очищает заказ. Доступные строки — `import_list(g)` (уровень или все 5
      в endless).
- [x] Визуал: `back_avia` 570×320, `avia_menu` 198×285 в child (−120,0),
      самолёт `avia_menu_plane1..4` в (100,40), подложка `avia_box1..4`
      в (−120,55) с масштабом 1.5, подписи Futura жёлтые по центру,
      цены/долг битмапами `numbers_depot`/`numbers_gold`, кнопки
      `button_no` (150,120) и `button_ok` (60,120).
- [x] Анимации: дом 16 кадров 0.7 с (было 3 кадра/с → стало 22.86),
      животные idle 16 кадров 2 с, движение 16 кадров 0.7 с; падение
      дома 0.4–1.2 с, животного 1.0–2.2 с (веб `FallingTime`, PetFallDelay).

Кадр Rust: `docs/avia-after.png`; веб-эталон: `docs/web-avia-web.png`.
Тест `web_animation_rates_and_avia_cart` проверяет частоту кадров,
ёмкости, долг, отмену заказа. Всего тестов: 39 passed.

## Перегрузка домов, звёздные кнопки и машина

- Перегрузка домов приведена к `Houses/*.xml`/`House.tick`/`overloadProduction`:
  `DeltaTimePart` 0.25/0.3/0.5/0.7/1.0, `ClicksNumMax`
  150/130/110/90/70 (MeatSpice и MeatPacket с 1 ур. — 150),
  `RecoverySpeed` 2/4/6/8/10 (исключения 6); каждый клик по занятому дому
  уменьшает `overload` на 1 и добавляет `overloadClick` к прогрессу,
  при `<=0` дом разрушается; в простое перегрузка восстанавливается.
- Бесконечный режим: `star_tools`/`star_houses` стартуют с уровней
  `profile.upgrades` (Well, Depot, Car, Avia) и `house_upgrades`, цены
  берутся из `EndlessMode/OpeningCosts` по текущему уровню.
- Машина: `Car.xml position="160 290"` → `Car.x=140` logical → центр
  web `(262.5, 543.75)`. В Rust `CAR_PARK_Y=481.75` (центр 543.75);
  было 469 (на 12.75 px выше). Сравнение `docs/truck-compare.png`.
- Тесты: `web_truck_parked_position`, `web_animation_rates_and_avia_cart`,
  `web_missing_award_mechanics` (перегрузка 150 кликов). Всего 39 passed.

## Отдельные коробки и полёт самолёта

- Корзина хранится как `Vec<AviaBox>{prod,num}`: число коробок ограничено
  `carLen` [2,3,5,7] по уровню самолёта; каждый +1/+5 создаёт/дополняет
  коробку до ёмкости товара (Flour 5, MeatPack 10, CheeseFerment 15,
  Hat 3, Textile 5). Клик по коробке на подложке удаляет только её
  (`avia_remove_box`), остальные сдвигаются, долг пересчитывается.
- `Ok` (`avia_dispatch`): списывает долг, раскладывает товары в
  `avia_booking`, скрывает большой самолёт и отправляет мини-самолёт по
  дороге сверху: x=405 → 470 (в путь) и 470 → 405 (обратно), скорость
  `140 / HorsePeriod` logical px/s, `HorsePeriod` 20/15/10/5 для
  `avia_menu_plane1..4`; на дороге рисуется `mini_plane1..4`, деньги на
  борту. По возвращении товары падают с парашютами (`misc/parachute`):
  x=120..395 logical, y=115..245, время 5–7.5 с, затем становятся
  обычными продуктами на поле.
- Тесты: `web_animation_rates_and_avia_cart` (коробки 5+1, отмена первой
  коробки, цена), `web_imports_timers_and_endless_costs` (скорость 7 px/s
  на 1 ур., Level 13 только Flour, полёт и приземление за 30 с).
Всего тестов: 39 passed (включая `web_endless_goals_and_rewards` и `web_endless_star_effects`).

Ограничение: парашютный полёт использует отдельный список `falling_cargo`,
а не поля Production; индивидуальная коробка рисуется без полосы
CountProgress (вместо неё число).

## Сверка с farm2.exe (самолёт и импорт)

- `cAirplane::loadUpgrade` (`0x4647c0`) читает `HorsePeriod` 20/15/10/5 и
  `ScatteringRadius` 0/100/60/20 (`Game/Service/Airplane.xml`).
- Менеджер рейса `[0x6f35b4]` (ctor `0x4e2050`, process `0x4e2aa0`): маршрут
  из `UI/Airplane/Minimap.xml` (`FarmPos 630 14`, `MarketPos 775 14`,
  `BetweenPaths=0` → смещения нет). Таймер идёт `0..HorsePeriod`: первую
  половину мини-самолёт летит `FarmPos → MarketPos`, на развороте
  `0x4692e0` переключает спрайт/анимацию, вторую половину —
  `MarketPos → FarmPos`. Товары сбрасываются только при достижении полного
  `HorsePeriod` (`0x4e2d3e`): снова показывается большой самолёт
  (`0x6f35c4`), играет звук `this+0x280` (`AirplaneFlyinSound`).
- Сброс (`0x4e2e0f..0x4e2f1f`): для каждой пары `(prod, count)` (коробки
  заказа) берётся случайная точка `MovingZone` (`0x43b4a0`, октагон
  `175 185 615 445` со срезами, без отступа `Grass a/b`). При
  `ScatteringRadius=0` (Up0) каждая единица получает собственную новую
  случайную точку; при `> 0` единицы разбрасываются вокруг базовой точки:
  радиус `R * (0.2 + 0.8 * rand)`, угол `rand * 360°` (константы
  `0x66e258`, `0x660a10`, `0x66bbe0`), затем `0x43ada0` зажимает точку в
  `MovingZone`.
- Парашют (`cProduct::onStartFalling` `0x43de90`, process `0x43fbe0`,
  загрузка `0x43d7de..0x43d91e`): стартовая высота `rand(FallingHeight
  300..400)`, цель — `HeightOffset` (Flour 15, MeatPack 9, CheeseFerment
  19, Hat 7, Textile 6); при `FallingSpeed=0` скорость =
  `FallingHeightMin(300) / rand(FallingTime 4..5)` px/с; высота уменьшается
  на `dt * speed` до цели, длительность `(start - HeightOffset) / speed`
  (≈3.8..6.4 с).
- В Rust исправлено: полёт длится ровно `HorsePeriod` (скорость
  `(775-630)/(HorsePeriod/2)`, координаты по Minimap), `avia_booking`
  хранит пары `(Prod, count)` по коробкам, импорт спавнится через
  `random_moving_zone_point` + scatter/clamp, высота/скорость/длительность
  падения считаются по XML продуктов. Тест
  `exe_airplane_flight_horse_period_and_import_drop`; всего 118 passed.
- Машина: `UI/Car/Minimap.xml` (`FarmPos 630 55`, `MarketPos 775 55`) —
  маркер машины теперь движется по этим координатам (первая половина
  `HorsePeriod` — вперёд, вторая — назад).
