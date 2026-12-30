# Откуда продолжить

Указатель на 30 декабря 2026 года. Сверяй состояние [milestone v0.1 Foundation](https://github.com/alexander1221/CineCraft/milestone/1), [сводной задачи #3](https://github.com/alexander1221/CineCraft/issues/3) и открытых PR с GitHub.

## Приёмка v0.1 Foundation

Кандидат — 9b34e76 после [PR #24](https://github.com/alexander1221/CineCraft/pull/24). Согласованы ADR-0001–0005, сверены T001–T020. [Отчёт](../specs/001-scene-roundtrip/verification.md#foundation) содержит результаты SC-001–006, команды и ограничения. [CI main](https://github.com/alexander1221/CineCraft/actions/runs/52196826575) прошёл. [Отдельный прогон milestone](https://github.com/alexander1221/CineCraft/actions/runs/52196932793) — PASS на Linux, Windows и macOS для 9b34e76.

- [SPEC-001](../specs/001-scene-roundtrip/spec.md) · [задачи](../specs/001-scene-roundtrip/tasks.md) · [сценарий запуска](../specs/001-scene-roundtrip/quickstart.md)
- Сетевая изоляция проверена на Linux. Установка на учебные ПК, утверждение конституции и выпуск требуют отдельных решений.
- Обычный CI проверяет Linux и Windows. При приёмке этапа запусти `gh workflow run ci.yml --ref main -f milestone=true` на согласованном кандидате. Сверь SHA, результаты трёх ОС и приложи ссылку к сводной задаче.

## v0.2 Scene Core · T008 на проверке

[Этап #28](https://github.com/alexander1221/CineCraft/issues/28) · [milestone v0.2](https://github.com/alexander1221/CineCraft/milestone/2) · [проектирование #29](https://github.com/alexander1221/CineCraft/issues/29) · [PR #30](https://github.com/alexander1221/CineCraft/pull/30). v0.1 закрыта.

1. Владелец согласовал [SPEC-002](../specs/002-scene-core/spec.md) и ADR-0006–0009 в редакции fda44d1. [Лист согласования](../specs/002-scene-core/clarifications.md) фиксирует обязательства и предварительные пределы.
2. PR #40 слит, [CI main d7be996](https://github.com/alexander1221/CineCraft/actions/runs/52640754750) прошёл. T008 · [#41](https://github.com/alexander1221/CineCraft/issues/41) · [PR #42](https://github.com/alexander1221/CineCraft/pull/42). Проверить CI и ревью. После ручного слияния сверить main и #28, открыть отдельную задачу T009 от актуальной main.
3. [Проверки T008](../specs/002-scene-core/verification.md#t008) включают G13 в обоих профилях. Для приёмки повторить на чистой сборке, завершить матрицу SPEC-001/002 и сквозной M7. До измерений [G11](../specs/002-scene-core/verification.md#g11) согласовать целевую машину и бюджеты времени и памяти. Прогон milestone на трёх ОС выполнить на согласованном кандидате.
