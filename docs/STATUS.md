# Откуда продолжить

Указатель на 28 декабря 2026 года. Сверяй состояние [milestone v0.1 Foundation](https://github.com/alexander1221/CineCraft/milestone/1), [сводной задачи #3](https://github.com/alexander1221/CineCraft/issues/3) и открытых PR с GitHub.

## Приёмка v0.1 Foundation

Кандидат — 9b34e76 после [PR #24](https://github.com/alexander1221/CineCraft/pull/24). Согласованы ADR-0001–0005, сверены T001–T020. [Отчёт](../specs/001-scene-roundtrip/verification.md#foundation) содержит результаты SC-001–006, команды и ограничения. [CI main](https://github.com/alexander1221/CineCraft/actions/runs/52196826575) прошёл. [Отдельный прогон milestone](https://github.com/alexander1221/CineCraft/actions/runs/52196932793) — PASS на Linux, Windows и macOS для 9b34e76.

- [SPEC-001](../specs/001-scene-roundtrip/spec.md) · [задачи](../specs/001-scene-roundtrip/tasks.md) · [сценарий запуска](../specs/001-scene-roundtrip/quickstart.md)
- Сетевая изоляция проверена на Linux. Установка на учебные ПК, утверждение конституции и выпуск требуют отдельных решений.
- Обычный CI проверяет Linux и Windows. При приёмке этапа запусти `gh workflow run ci.yml --ref main -f milestone=true` на согласованном кандидате. Сверь SHA, результаты трёх ОС и приложи ссылку к сводной задаче.

## v0.2 Scene Core · проектирование

[Этап #28](https://github.com/alexander1221/CineCraft/issues/28) · [milestone v0.2](https://github.com/alexander1221/CineCraft/milestone/2) · [проект #29](https://github.com/alexander1221/CineCraft/issues/29). PR #25 и #27 слиты, v0.1 закрыта. Ветка подготовки от 3601fd0.

1. Прочитать [SPEC-002](../specs/002-scene-core/spec.md), [варианты](../specs/002-scene-core/research.md) и [лист согласования](../specs/002-scene-core/clarifications.md).
2. ADR-0006–0009 предложены. Обновлённый вариант включает несколько кубов и удаление листьев. Лимиты 16 кубов и 128 сущностей требуют измерений. В ADR-0007 уточнены положительные подобия и область применения XYZW. [Опыт M7](../specs/002-scene-core/verification.md#m7) проверяет предварительный бюджет в плоскости. В [ADR-0008](adr/0008-edit-history.md) описаны линейная история и проверки H1–H6. Подтвердить 32 перехода по G11. В ADR-0009 разделены профиль процесса и версия документа. [Сверка решений](../specs/002-scene-core/verification.md#сверка-решений) выявила превышение 64 КиБ при записи граничного v1 в 9b34e76. Согласовать компактную запись и атомарный отказ для непредставимой правки, затем подтвердить пакет и предварительные пределы. До явного согласования остановиться на T002, код не менять.
3. [План](../specs/002-scene-core/plan.md) · [задачи](../specs/002-scene-core/tasks.md) · [математика](../specs/002-scene-core/mathematics.md) · [проверки](../specs/002-scene-core/verification.md).
