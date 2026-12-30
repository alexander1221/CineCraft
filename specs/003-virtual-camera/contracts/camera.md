# CLI и MCP · профиль Virtual Camera

Запуск cinecraft-cli или cinecraft-mcp с --root и существующим каталогом, один необязательный флаг --virtual-camera либо --scene-core перед или после пары --root и каталога. Повтор флага, два профиля или неверный каталог — отказ старта, код 2 до сессии. Без флага 6 операций, --scene-core 13, без изменений схем и порядка ошибок. Далее только --virtual-camera.

CLI JSON Lines UTF-8 по stdin, запрос строго {op,args}, ответ {result} либо {error}. Код завершения 0, при отклонённых командах 1. MCP stdio после initialize, tools/list объявляет ровно [23 схемы inputSchema JSON Schema 2020-12](tools.json) по имени, tools/call получает name и arguments вместо op и args. Успех возвращает текстовый JSON результата, ошибка команды — isError и тот же объект code, field, message текстовым JSON. Сравнивать code и field. Ошибки транспорта и JSON-RPC отделять от ошибок команды. Запросы последовательны. Пакет не транзакция. Протоколы наследуют [SPEC-001](../../001-scene-roundtrip/contracts/commands.md) и [SPEC-002](../../002-scene-core/contracts/commands.md) в части прежних операций.

## Схемы

Поля обязательны, кроме помеченных ?. Объекты закрытые. ID и file — строки. P — тройка конечных f64 в метрах, Q — четвёрка XYZW. Transform содержит translation_m P, rotation_xyzw Q, scale положительное число по Scene Core. parent_id — строка или null. size_px — пара [Nx,Ny] целых. snapshot — объект файла текущей версии, без обёртки scene. В tools.json каждому имени соответствует непосредственно значение inputSchema. Для всех целых пар использовать целые JSON-числа без дробной части и показателя. При отсутствии camera_id использовать активную камеру там, где он необязателен. Явный ID имеет приоритет, не меняет выбор, кроме операций управления коллекцией по их собственным правилам.

| № | op | args | result и смысл |
|---|---|---|---|
| 1 | create | {} | snapshot v1 исходной сцены |
| 2 | inspect | camera_id?, size_px? | Inspection указанного вида |
| 3 | set_focal | focal_mm, camera_id? | snapshot, частный случай set_optics |
| 4 | render | file, camera_id?, size_px? | {file,width,height}, PNG указанной камеры |
| 5 | save | file | {file}, новый .cinecraft |
| 6 | open | file | snapshot прочитанной версии |
| 7 | add_group | id, parent_id | snapshot, группа с единичной позой |
| 8 | add_cube | id, parent_id, transform | snapshot, единичный куб |
| 9 | remove_node | id | snapshot, пустая группа или не последний куб |
| 10 | set_local | id, transform | snapshot, локальная поза узла |
| 11 | reparent | id, parent_id, mode | snapshot, keep_local или keep_world |
| 12 | undo | {} | snapshot предыдущего состояния |
| 13 | redo | {} | snapshot следующего состояния |
| 14 | set_optics | camera_id?, sensor_preset?, sensor_mm?, recording_mm?, lens_mm?, focal_mm?, frame_preset?, frame_ratio? | snapshot, одна атомарная правка согласно правилам ниже |
| 15 | set_camera_pose | position_m, rotation_xyzw, camera_id? | snapshot, абсолютные P и Q |
| 16 | set_camera_angles | pan_deg, tilt_deg, roll_deg, camera_id? | snapshot, абсолютные углы без переноса |
| 17 | rotate_camera | space, pan_deg, tilt_deg, roll_deg, camera_id? | snapshot, относительные углы |
| 18 | move_camera | space, dolly_m, truck_m, pedestal_m, camera_id? | snapshot, относительные метры |
| 19 | look_at | target_m, up, camera_id? | snapshot, мировая точка P и вектор из трёх чисел |
| 20 | add_camera | id | snapshot, новая активная камера со стартовыми параметрами |
| 21 | duplicate_camera | id, camera_id? | snapshot, id новый, источник camera_id либо активная, копия активируется |
| 22 | remove_camera | camera_id | snapshot, удалить указанную камеру |
| 23 | select_camera | camera_id | {active_camera_id}, без истории |

space обязателен ровно для двух относительных команд, значения stage или camera. Числа, порядок, вырождения и повтор — [ADR-0013](../../../docs/adr/0013-camera-controls.md). Новая камера имеет t = 0, единичную ориентацию, сенсор и запись 36 × 20,25, f = 18, использует формат документа. Правила выбора — [модель](../data-model.md). Для open/create нужна пустая сессия, для остальных — открытый документ. Сохранены предупреждение warning.code = cleanup_failed после публикации, защита имён, суффиксов и отказ от перезаписи.

## Оптика

set_optics требует хотя бы один параметр кроме camera_id. Пропущенные группы сохраняются. Предварительно развернуть [таблицы пресетов](../../../docs/adr/0010-camera-sensor.md), проверить кандидата целиком.

1. sensor_preset именованного формата исключает sensor_mm даже при равенстве. custom требует sensor_mm. Пара чисел без имени также разрешена. При фактической смене физических размеров без recording_mm по умолчанию взять весь новый сенсор. Повтор текущих размеров сохраняет запись. recording_mm — пара чисел либо строка open_gate, всегда проверяется против итогового сенсора.
2. Одно из lens_mm из набора или ручного focal_mm. При отсутствии обоих оставить f. set_focal(f) эквивалентен set_optics с теми же focal_mm и адресом, включая проверку, версию, тождество, диагностику и Redo. Исключительное f — [правило миграции](project.md).
3. frame_preset и frame_ratio исключают друг друга. Допускается только смена формата через set_optics без замены оптики. Это правка всего документа даже с camera_id. Проверять явно переданный ID. Сократить пару по НОД до сравнения. Все группы вместе дают максимум один переход.

## Inspection

Обязательные верхние поля нового профиля для v1/v2/v3

| Поля | Тип и содержание |
|---|---|
| scene | snapshot соответствующей версии |
| can_undo, can_redo | булевы флаги текущего курсора |
| active_camera_id, camera_id | выбранный и фактически запрошенный ID |
| cameras | массив авторских Camera по ID, также для v1/v2 с восстановленными значениями |
| frame_ratio, size_px, viewport_px | сокращённая пара, пара целых и [0,0,Nx,Ny] |
| sensor_preset, lens_mm, frame_preset | строка пресета либо custom, число из набора либо null, строка пресета либо custom. Для равных ручных значений те же подсказки |
| active_sensor_mm, principal_px, focal_px | пары [w,h], [cx,cy], [F,F] выбранного для расчёта вида |
| horizontal_fov_deg, vertical_fov_deg | два числа в градусах |
| world | массив по ID. Группа {id,transform}, куб {id,transform,projection_status,center_px}. В v1 единственный корневой куб. transform мировой |

projection_status равен projected с парой непрерывных пикселей, nonpositive_depth либо unrepresentable с null. Экранные поля относятся только к camera_id ответа. Для других камер вызвать inspect отдельно. По умолчанию для 16∶9 брать 640 × 360, для прочих a/b брать [ka,kb], k = max(1, floor(640/max(a,b))). Явный size_px приоритетен. Одинаковое правило для render. Ширина и высота — размеры конкретного растра без пересчёта к 640. Пропорция должна совпадать точно. Разрешение сессия не запоминает.

## Примеры

~~~json
{"op":"set_optics","args":{"sensor_preset":"full_frame","recording_mm":[24,13.5],"focal_mm":18.5,"frame_ratio":[32,18]}}
~~~

~~~json
{"name":"move_camera","arguments":{"space":"stage","dolly_m":2,"truck_m":0,"pedestal_m":0}}
~~~

~~~json
{"op":"render","args":{"camera_id":"A","size_px":[1280,720],"file":"a.png"}}
~~~

## Приоритет ошибок

Отказы останавливаются на первом нарушении. Диагностика старых профилей неизменна. В новом профиле для унаследованных команд без расширений сохранять порядок Scene Core. Матрица уточняет новые поля. В tools/list численные ограничения описывают область допустимых вызовов. Диагностику недопустимых значений проверять также прямым tools/call без клиентской фильтрации.

| Очередь | Проверка | code / field |
|---|---|---|
| 1 | Неверный JSON CLI, затем имя операции, объект args, внешние ключи, обязательные и посторонние поля. Нет параметра правки set_optics | validation / request, op либо args. При пустой сессии с отсутствующим ключом побеждает args |
| 2 | Нет документа, занятая сессия при open/create, нет перехода | state / op. При занятом open проверять до пути |
| 3 | camera_id не строка, неизвестен, ID узла или удалённой камеры | validation / camera_id. В duplicate_camera проверять источник раньше нового id |
| 4 | Для строкового нового ID сначала исчерпание резерва, затем занятость или резервирование, затем длина и содержимое | state / op → conflict / id → validation / id |
| 5 | Несуществующая цель узла, попытка править камеру как узел, затем родитель, mode, transform | validation / id, parent_id, mode, transform по Scene Core. Последняя камера — validation / camera_id |
| 6 | Оптика по порядку sensor_preset, sensor_mm, recording_mm, focal_mm, frame_ratio. Конфликт имени с числом или custom без пары | validation / sensor_mm для любого дефекта сенсора, затем recording_mm, focal_mm (включая lens_mm), frame_ratio (включая frame_preset) |
| 7 | Поза, управление, наведение. Сначала space как перечисление, потом компоненты слева направо по таблице операций, потом вырождение и итог | validation / имя аргумента, например position_m перед rotation_xyzw, target_m перед up. Полюс stage — space, выход позиции — position_m |
| 8 | Лимит камер/сущностей, цикл и глубина, недопустимое f при миграции, размер кандидата | validation / scene, для связи parent_id, для старого объектива focal_mm. Ошибка проекции центра не входит в эту проверку |
| 9 | Размеры растра, площадь, пропорция, затем имя файла, внешний предел потока, JSON, version, схема и состояние | validation / size_px, file, version или scene. [Приоритет версии](project.md) |
| 10 | Внешний файл отсутствует или публикация не удалась, занятое имя | io / file, io / png при кодировании либо conflict / file. После успешной публикации возможно предупреждение |

Проверку доступности файла выполнять до разбора содержимого. Комбинировать только относящиеся к операции строки. Проверять отказы в обеих оболочках при доступном Redo и сравнивать неизменность состояния.
