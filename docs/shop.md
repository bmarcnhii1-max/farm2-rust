Магазин по веб-версии

- [x] Сверить `Shop.xml` и `createScene()` (STATE_SHOP) из `game.js`.
- [x] Скачать ресурсы `images/2/shop/*`, `buttons/button_star`, `help/tips_simple`.
- [x] Переписать рендер магазина в `src/shop.rs` на точные координаты веба.
- [x] Проверить тестами, фоновым кадром, звуком и сохранением профиля.

Веб-раскладка (логическая сцена 480×320 → кадр 900×600, множитель 1.875):
- фон `shop/shop_back1` 480×320 в центре;
- заголовок `Shop` (bold, коричневая обводка) в (240,20);
- анимированная звезда `shop_star` в (240,0.533·450), число звёзд битмапом
  `shop_numbers` по центру (240,0.533·490);
- кнопка Ok `button_5` в (0.6·400, 0.533·555−5), 64×24;
- карточки: `shop_layer` 68×42 в центре (0.6·x, 0.533·(y+4)), подпись
  Futura 10 в (.6·0, .533·−45−2) относительно карточки, анимированная иконка
  по центру карточки с масштабом 0.6/0.533 от XML-смещения, кнопка
  `button_star` 44×18 в (0, 0.533·38−1), цена серебряными цифрами.
- цены из `Shop.xml`: Well 200/400/8000, Warehouse 150/300/2000,
  Cage 100/500/5000, Truck 100/500/2000, Plane 100/500/2000,
  Dog 100/500/5000, Cat 100/500/5000.
- первое открытие показывает подсказку `help/tips_simple` 145×104 в центре.
- максимум (3 покупки) — иконка без подложки и `shop_ok` (галочка).

## 12 карточек производственных домов

- [x] Добавить `src/access.rs` из веб `data/LevelsRecords.xml` (90 записей
      `Accessibility` CritID/Value).
- [x] Реализовать `Profile::access_houses()` по `getAccesses()`: старт с
      уровня 0, дети завершённых уровней (`ROUTE[i].2` — предыдущая дуга),
      затем максимум `Accessibility[CritID]`.
- [x] Добавить 12 карточек домов из `Shop.xml`: позиции (156/280/406/530 по x,
      142/254/367 по y), иконки `shop/shop_*_house` (5 кадров), подписи из
      `en.json` (Powdered, Bakery, Confectionery, Meat Cutter, Smokehouse,
      Meat Packing, Seperator, Butter Mill, Cheese Factory, Fan Factory,
      Hat studio, Atelier), цены 5 уровней, подложка `shop_layer`, кнопка
      `button_star`, красная стрелка `misc/red_arrow` при
      `upgrades < accessHouses[i]`, максимум — иконка уровня 4 и `shop_ok`.
- [x] Карточка скрыта при `accessHouses[i] == 0` (как в `createScene()`).
- [x] Уровни домов хранятся в `Profile.house_upgrades[12]`, сериализуются
      в `profile.json` ключом `house_up` и загружаются обратно.
- [x] Тест `web_shop_houses_access_and_purchase`: доступ по завершённым
      уровням, все 5 при полном прохождении, покупка Powdered за
      100/120/130/140/150 (итого 640 звёзд), максимум и отказ после него.

Кадр Rust: `docs/shop-after.png`; веб-эталон: `docs/web-shop-web.png`.
Кадр первого открытия с подсказкой: `docs/shop-hint.png`.
