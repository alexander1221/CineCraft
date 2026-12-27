# Задачи SPEC-001
Все проверки приложения NOT_RUN. [P] означает разные файлы и возможность параллельной работы после выполнения зависимостей фазы. Сначала написать тесты и увидеть ожидаемый отказ, затем реализовать поведение.

## 1. Подготовка
- [ ] T001 Зафиксировать решения из docs/adr/ и сверить specs/001-scene-roundtrip/spec.md с критериями приёмки.
- [ ] T002 Проверить зависимости, создать Cargo.toml и три пакета crates/ по ADR-0003, сгенерировать Cargo.lock через Cargo.

## 2. Основание
- [ ] T003 [P] Подготовить независимые прямоугольные маски и ожидаемые состояния в crates/cinecraft-adapters/tests/fixtures/.
- [ ] T004 [P] Задать типы сцены и ошибки в crates/cinecraft-core/src/scene.rs.
- [ ] T005 Описать состояния сессии и границы команд в crates/cinecraft-app/src/session.rs.

## 3. US1 • первый кадр • FR-001–003
- [ ] T006 [P] [US1] Проверить угол, смещённый центр и погрешность atan в crates/cinecraft-core/tests/projection.rs.
- [ ] T007 [P] [US1] Проверить CLI create, inspect и render, независимое декодирование и маску в crates/cinecraft-adapters/tests/first_frame.rs.
- [ ] T008 [US1] Реализовать проекцию и мутационную проверку множителя 2 в crates/cinecraft-core/src/camera.rs.
- [ ] T009 [US1] Реализовать пересечение лучей с кубом в crates/cinecraft-core/src/render.rs.
- [ ] T010 [US1] Подключить PNG и безопасную запись нового файла в crates/cinecraft-app/src/png.rs.
- [ ] T011 [US1] Реализовать команды первой истории в crates/cinecraft-app/src/session.rs и crates/cinecraft-adapters/src/bin/cinecraft-cli.rs. Проверить один кадр без сохранения проекта.

## 4. US2 • перезапуск • FR-004
- [ ] T012 [US2] Проверить повторное открытие новым CLI, неизвестную версию, обрыв файла и конфликт имени в crates/cinecraft-adapters/tests/reopen.rs.
- [ ] T013 [US2] Реализовать open и save в crates/cinecraft-app/src/project.rs и подключить в session.rs. Сравнить ID и оба кадра в чистом каталоге.

## 5. US3 • отклонение правки • FR-005
- [ ] T014 [US3] Проверить отказ 0 мм и сохранность памяти и файла в crates/cinecraft-app/tests/reject.rs. Включить контрольную успешную правку 24 мм.
- [ ] T015 [US3] Реализовать set_focal с проверкой кандидата в crates/cinecraft-app/src/session.rs. Выполнить отрицательный CLI-сценарий из quickstart.md.

## 6. US4 • эквивалентность • FR-006
- [ ] T016 [US4] Подготовить клиентский тест двух процессов и сравнение результатов по ролям в crates/cinecraft-adapters/tests/parity.rs.
- [ ] T017 [US4] Реализовать stdio MCP и шесть инструментов в crates/cinecraft-adapters/src/bin/cinecraft-mcp.rs. Прогнать US1–US3 через клиент.

## 7. Сквозная проверка
- [ ] T018 [P] Добавить проверку чистой сборки и применимые проверки Rust в .github/workflows/ci.yml.
- [ ] T019 [P] Описать команды и ограничения в README.md. Проверить примеры specs/001-scene-roundtrip/quickstart.md.
- [ ] T020 Собрать результаты SC-001–006, проверки путей с кириллицей, мутаций, сборки и независимой приёмки в specs/001-scene-roundtrip/verification.md.

## Зависимости и остановки
Фазы 1 → 2 → US1 → US2 → US3 → US4 → приёмка. После US1 доступен первый демонстрационный кадр. Примеры независимых пар задач — T003 и T004, T006 и T007, T018 и T019. Версия требует прохождения всех четырёх историй.
