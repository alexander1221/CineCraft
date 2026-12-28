# Откуда продолжить

Указатель на 28 декабря 2026 года. Сверяй состояние [milestone v0.1 Foundation](https://github.com/alexander1221/CineCraft/milestone/1), [сводной задачи #3](https://github.com/alexander1221/CineCraft/issues/3) и открытых PR с GitHub.

## Приёмка v0.1 Foundation

Кандидат — 9b34e76 после [PR #24](https://github.com/alexander1221/CineCraft/pull/24). Согласованы ADR-0001–0005, сверены T001–T020. [Отчёт](../specs/001-scene-roundtrip/verification.md#foundation) содержит результаты SC-001–006, команды и ограничения. [CI main](https://github.com/alexander1221/CineCraft/actions/runs/52196826575) прошёл. [Отдельный прогон milestone](https://github.com/alexander1221/CineCraft/actions/runs/52196932793) — Linux и Windows прошли. На момент подготовки отчёта macOS ожидала runner. Окончательный статус для этого SHA см. в [#3](https://github.com/alexander1221/CineCraft/issues/3).

- [SPEC-001](../specs/001-scene-roundtrip/spec.md) · [задачи](../specs/001-scene-roundtrip/tasks.md) · [сценарий запуска](../specs/001-scene-roundtrip/quickstart.md)
- Сетевая изоляция проверена на Linux. Установка на учебные ПК, утверждение конституции и выпуск требуют отдельных решений.
- Обычный CI проверяет Linux и Windows. При приёмке этапа запусти `gh workflow run ci.yml --ref main -f milestone=true` на согласованном кандидате. Сверь SHA, результаты трёх ОС и приложи ссылку к сводной задаче.

## Следующий этап

После закрытия #3 и сверки PR с отчётом перейти к [v0.2 Scene Core](../ROADMAP.md#последующие-версии). Начать с подготовки спецификации для иерархии трансформаций, отмены правки и повторного открытия сцены. Учесть [вопросы ADR-0001](adr/0001-coordinates.md#вопросы-для-следующих-спецификаций) и [границы ADR-0004](adr/0004-commands.md). До создания задач проверить существующие Issues и milestones.
