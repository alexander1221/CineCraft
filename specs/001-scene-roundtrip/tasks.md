# Задачи SPEC-001
T001–T020 сверены 28.12.2026 для [#3](https://github.com/alexander1221/CineCraft/issues/3). [Итоговая проверка 9b34e76](verification.md#foundation). См. [результаты](verification.md) и [следующий шаг](../../docs/STATUS.md). [P] означает разные файлы и возможность параллельной работы после выполнения зависимостей фазы. Сначала написать тесты и увидеть ожидаемый отказ, затем реализовать поведение.

## 1. Подготовка
- [x] T001 Зафиксировать решения из docs/adr/ и сверить SPEC-001 с критериями приёмки. [Сверка и статус предложений](verification.md#t001). ADR-0001–0004 согласованы 28 декабря.
- [x] T002 Проверить зависимости, создать Cargo.toml и три пакета crates/ по ADR-0003, сгенерировать Cargo.lock через Cargo.

## 2. Основание
- [x] T003 [P] Подготовить независимые прямоугольные маски и ожидаемые состояния в crates/cinecraft-core/tests/control_scene.rs.
- [x] T004 [P] Перенести Scene, Camera, Cube, правила модели и типизированные предметные ошибки в cinecraft-core по [ADR-0003](../../docs/adr/0003-workspace.md). Отделить ProjectFileV1 в cinecraft-app от Scene.
  - Проверить, что inspect и render используют геометрию и оптику из одной модели.
  - Открыть существующий проект v1, сохранить копию и повторно открыть её. Сравнить ID и параметры. Проверить ответы, ошибки и сохранность состояния через CLI и MCP по FR-001–006.
- [x] T005 Реализовать типизированные команды, запросы, результаты и ошибки сессии по ADR-0004 в crates/cinecraft-app/src/lib.rs.

## 3. US1 • первый кадр • FR-001–003
- [x] T006 [P] [US1] Проверить угол, смещённый центр и погрешность atan в crates/cinecraft-core/tests/control_scene.rs.
- [x] T007 [P] [US1] Проверить CLI create, inspect и render, независимое декодирование и маску в tools/acceptance.py.
- [x] T008 [US1] Реализовать проекцию и мутационную проверку множителя 2 в crates/cinecraft-core/src/lib.rs.
- [x] T009 [US1] Реализовать пересечение лучей с кубом в crates/cinecraft-core/src/lib.rs. Проверить видимую боковую грань в control_scene.rs ([#15](https://github.com/alexander1221/CineCraft/issues/15)).
- [x] T010 [US1] Подключить PNG и безопасную запись нового файла в crates/cinecraft-app/src/lib.rs. Проверить успех с предупреждением при сбое очистки после публикации и сохранение исходной ошибки до публикации ([#19](https://github.com/alexander1221/CineCraft/issues/19)).
- [x] T011 [US1] Реализовать команды первой истории в crates/cinecraft-app/src/lib.rs и crates/cinecraft-adapters/src/bin/cinecraft-cli.rs. Проверить один кадр без сохранения проекта.

## 4. US2 • перезапуск • FR-004
- [x] T012 [US2] Проверить повторное открытие новым CLI, неизвестную версию, обрыв файла и конфликт имени в crates/cinecraft-adapters/tests/parity.rs.
- [x] T013 [US2] Реализовать open и save в crates/cinecraft-app/src/lib.rs. Сравнить ID и оба кадра в чистом каталоге.

## 5. US3 • отклонение правки • FR-005
- [x] T014 [US3] Проверить отказ 0 мм и сохранность памяти и файла в crates/cinecraft-adapters/tests/parity.rs. Включить контрольную успешную правку 24 мм.
- [x] T015 [US3] Реализовать set_focal с проверкой кандидата в crates/cinecraft-app/src/lib.rs. Выполнить отрицательный CLI-сценарий из quickstart.md.

## 6. US4 • эквивалентность • FR-006
- [x] T016 [US4] Подготовить клиентский тест двух процессов и сравнение результатов по ролям в crates/cinecraft-adapters/tests/parity.rs.
- [x] T017 [US4] Реализовать stdio MCP и шесть инструментов в crates/cinecraft-adapters/src/bin/cinecraft-mcp.rs. Прогнать US1–US3 через клиент.

## 7. Сквозная проверка
По #4 для T018 проверять Linux и Windows автоматически, macOS при приёмке milestone.
- [x] T018 [P] Добавить проверку чистой сборки и применимые проверки Rust в .github/workflows/ci.yml.
- [x] T019 [P] Описать команды и ограничения в README.md. Проверить примеры specs/001-scene-roundtrip/quickstart.md. Примеры проверены через [PowerShell](../../tools/quickstart.ps1) на Linux. Повторять в Windows CI.
- [x] T020 Собрать результаты SC-001–006, проверки путей с кириллицей, мутаций, сборки и независимой приёмки в specs/001-scene-roundtrip/verification.md.

## Зависимости и остановки
Фазы 1 → 2 → US1 → US2 → US3 → US4 → приёмка. После US1 доступен первый демонстрационный кадр. Примеры независимых пар задач — T003 и T004, T006 и T007, T018 и T019. Версия требует прохождения всех четырёх историй.
