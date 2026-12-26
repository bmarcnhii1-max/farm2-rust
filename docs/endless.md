Endless-цели, награды EndlessStars и гэги

- [x] Сгенерирован `src/endless_data.rs` из веб `LevelsRecords.xml`:
      188 целей (`typ`, `val`, `EndlessStars`) с повторами, как в
      `createEndlessGoals()`.
- [x] Стартовые 4 цели (`addGoals` при endless): уникальные типы, типы 2..16
      (продукты домов) исключены, `EndlessStars <= 20 || <= totalStars`.
      Поэтому стартовый набор всегда Egg / Chicken / Flour / MeatPack
      в разных вариантах значений.
- [x] Замена после выполнения (`addEndlessGoal`): новый тип не повторяет
      активные; для домов требуется `openingCost = OpeningCosts.Item[4..15][0]`
      ≤ звёзд за забег (`field.stars`): DriedEggs 15, Cake 20,
      FlouryCake 40, Meat 150, MeatSpice 200, MeatPacket 400,
      SourCream 1000, Butter 1250, Cheese 1500, Fan 2000, PlumedHat 2500,
      CarnivalDress 3000; награда `EndlessStars <= 20 || <= totalStars`.
- [x] Звёзды теперь начисляются только за выполненные цели
      (`endless_stars += reward`, `endless_total_stars += reward`), а не +1
      за каждый продукт на складе. Панель HUD показывает 4 текущие цели
      и сумму звёзд.
- [x] Гэги: в вебе `gags.length = 15`, `checkAwards()` считает 19 слотов и
      сравнивает `o == gags.length`, то есть награда 3 выдаётся после всех
      15 реально существующих гэгов. В Rust 4 отсутствующих слота
      инициализированы `true` — `all()` даёт то же условие.
- [x] Тест `web_endless_goals_and_rewards`: 188 записей, стартовые 4 типа,
      награда Flour-цели 5 звёзд (не 1 за продукт), фильтр CarnivalDress
      (нужно 3000 звёзд забега и 6000 ≤ totalStars), запрет дублей типа.
- [x] Тест `web_animation_rates_and_avia_cart` и
      `web_imports_timers_and_endless_costs` покрывают отдельные коробки,
      отмену коробки, скорость полёта 7 px/s, приземление груза.

## Двухшаговые звёздные апгрейды endless

Сверено с `game.js`: `starButtons[s].onmouseup` (оплата звёздами
`OpeningCosts` → `starUp.visible=false, up.visible=true`), затем
`upButtons[s].onmouseup` (`Costs` → `upgrade()` → `up.visible=false,
starUp.visible=true` для следующего уровня). Поля `tool_opened[4]` и
`house_opened[12]` хранят состояние «открыто за звёзды, ждёт денег».

- Шаг 1 — открытие: `endless_star_cost(slot)` берёт
  `STAR_TOOL_COSTS[slot][lvl]` / `STAR_HOUSE_COSTS[h][lvl]`;
  `buy_endless_star` списывает только звёзды и открывает денежную кнопку,
  эффекта ещё нет. Повторное открытие того же слота невозможно.
- Шаг 2 — денежное улучшение: `endless_money_cost(slot)` возвращает
  `TOOL_MONEY_COSTS` (300/150/300/300 на 1 ур.) или
  `HOUSE_COSTS[h][lvl]`; `buy_endless_money` списывает деньги, повышает
  `star_tools[slot]`/`star_houses[h]` и снова открывает звёздную кнопку
  следующего уровня. При нехватке денег открытие сохраняется, кнопка
  остаётся денежной.
- Инструменты ограничены `access == 3` (Well/Depot/Car/Airplane.xml
  определяют Up0..Up3): 3 двухшаговых апгрейда, четвёртая запись
  OpeningCosts/Costs не используется. Дома — до `HouseKind::max_level()`
  (3 или 4 апгрейда).
- Эффекты после денежного шага: колодец — Well.xml `DeltaWater`
  20/15/10/1, `ReloadTime` 3/4/3/4, `FillWellCost` 19/17/15/7 (см.
  `docs/well.md`), на 3-м уровне включается autoFill; склад — `Depot.xml`
  Capacity 60/100/200/800; машина — `10/20/30/50` (`market.rs`); самолёт —
  `HorsePeriod` 20/15/10/5 (скорость мини-самолёта `140 / HorsePeriod`);
  дома — уже построенные дома этого типа получают `level += 1` и новый
  `overload`, новые строятся с `star_houses[h]`.
- В endless отключена кампанийная кнопка «Up $N» у выбранного дома —
  апгрейд только через два шага, как в вебе.
- В обычных уровнях по-прежнему используются `profile.upgrades`/
  `house_upgrades`; эффекты endless в кампанию не протекают.

## Пустые места домов (HousePlace) на поле в endless

Сверено с веб-кадром `docs/web-endless-web.png` (получен запуском
`startUnlockedLevel(100, true)` в браузере). `addStartPlaces()` создаёт
6 мест; на каждом два подслота: тип `e` (sub 0) и тип `e+6` (sub 1):
spot 0 — DriedEggs(15) + SourCream(1000), spot 1 — Cake(20) + Butter(1250),
spot 2 — FlouryCake(40) + Cheese(1500), spot 3 — Meat(150) + Fan(2000),
spot 4 — MeatSpice(200) + PlumedHat(2500), spot 5 — MeatPacket(400) +
CarnivalDress(3000).

Геометрия (data/Game.xml BuildingPlaces, `stage → virtual`:
`x·1.875 − 50, y·1.875`, как у колодца; сверено шаблонным поиском
`houses/places/place_*` по веб-кадру):

- `backs/place{si+1}` — земляная площадка, центр
  `(.6·position[0], .533·position[1])` stage (например spot 0 →
  virtual 158.1, 194.9), размер из библиотеки (119×53 … 115×82) ×1.875.
- `places[e][t+1]` = `BordPos1` / `BordPos2` — центр таблички
  `houses/places/place_<house>` (30×49 stage → 56.25×91.88 px).
- Кнопка `starUp`/`up` — `addSprite(..., 20, height/2 − 12)` от центра
  таблички → +(37.5, 23.44) px, размер 34×34 stage → 63.75 px;
  `but_star.png` / `button_upgrade_money.png` (3 кадра: 0 — синяя
  доступна, 2 — серая недоступна).
- Цена — `numbersGold(cost, 0, 15, 1, button, align centre)` →
  `hud::gold_digits` в (button.x, button.y + 28.125).

Клик по кнопке (`endless_place_hit` + `place_click`):
- `starUp` (шаг 1): списывает `STAR_HOUSE_COSTS[h][0]` (OpeningCosts
  c[0]), ставит `place_opened[si][sub] = true`; кнопка становится
  молотком с `HOUSE_COSTS[h][0]`.
- `up` (шаг 2): списывает `HOUSE_COSTS[h][0]`, строит дом
  `HouseKind::ALL[si + 6·sub]` на месте `si` (уровень
  `star_houses[h]`, перегрузка по уровню), оба `place_opened` места
  сбрасываются — знаки и кнопки исчезают.
- Нехватка звёзд/денег — «Not enough stars!» / «Not enough money!»,
  ничего не списывается. В endless клик по кружку-заглушке панель
  постройки не открывает; панель осталась только для кампании.

Старт endless как в вебе (`addUI`: `if(!this.endless)`): 0 денег, без
стартовых животных и домов.

Кадр endless: `docs/endless-after.png` (знаки, кнопки и цены 15/1000,
20/1250, 40/1500, 150/2000, 200/2500, 400/3000; кнопки инструментов
30/15/30/30; счётчик звёзд 40) против `docs/web-endless-web.png`.
Всего тестов: 39 passed (`web_endless_star_effects`,
`web_endless_goals_and_rewards`, `web_missing_award_mechanics`,
`web_endless_house_place_two_step`, `web_production_pet_hunger_and_eating`,
`web_well_model_and_grass`, `web_well_autofill_up3`).
`python tools/compare_levels.py` → `counts 90 90`, `mismatched levels 0`.

Ограничение: звёздная кнопка открытия пустого места показана в панели
постройки, а не прямо на поле поверх арта `backs/place*`.
