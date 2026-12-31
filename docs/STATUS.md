# Откуда продолжить

Указатель на 31 декабря 2026 года. Сверяй состояние [milestone v0.3 Virtual Camera](https://github.com/alexander1221/CineCraft/milestone/3), [сводной задачи #45](https://github.com/alexander1221/CineCraft/issues/45) и открытых PR с GitHub.

## Приёмка v0.1 Foundation

Кандидат — 9b34e76 после [PR #24](https://github.com/alexander1221/CineCraft/pull/24). Согласованы ADR-0001–0005, сверены T001–T020. [Отчёт](../specs/001-scene-roundtrip/verification.md#foundation) содержит результаты SC-001–006, команды и ограничения. [CI main](https://github.com/alexander1221/CineCraft/actions/runs/52196826575) прошёл. [Отдельный прогон milestone](https://github.com/alexander1221/CineCraft/actions/runs/52196932793) — PASS на Linux, Windows и macOS для 9b34e76.

- [SPEC-001](../specs/001-scene-roundtrip/spec.md) · [задачи](../specs/001-scene-roundtrip/tasks.md) · [сценарий запуска](../specs/001-scene-roundtrip/quickstart.md)
- Сетевая изоляция проверена на Linux. Установка на учебные ПК, утверждение конституции и выпуск требуют отдельных решений.
- Обычный CI проверяет Linux и Windows. При приёмке этапа запусти `gh workflow run ci.yml --ref main -f milestone=true` на согласованном кандидате. Сверь SHA, результаты трёх ОС и приложи ссылку к сводной задаче.

## v0.2 Scene Core · приёмка SPEC-002

[Этап #28](https://github.com/alexander1221/CineCraft/issues/28) · [milestone v0.2](https://github.com/alexander1221/CineCraft/milestone/2) · [проектирование #29](https://github.com/alexander1221/CineCraft/issues/29) · [PR #30](https://github.com/alexander1221/CineCraft/pull/30). v0.1 закрыта.

1. Владелец согласовал [SPEC-002](../specs/002-scene-core/spec.md) и ADR-0006–0009 в редакции fda44d1. [Лист согласования](../specs/002-scene-core/clarifications.md) фиксирует обязательства и предварительные пределы.
2. T001–T008 слиты. [PR #42](https://github.com/alexander1221/CineCraft/pull/42) · [CI ветки](https://github.com/alexander1221/CineCraft/actions/runs/52641852255) · main 8d7148f.
3. [T009 #43](https://github.com/alexander1221/CineCraft/issues/43) · [PR #44](https://github.com/alexander1221/CineCraft/pull/44) · [итоговый отчёт](../specs/002-scene-core/acceptance/report.md). Техническое и архитектурное принятие PASS для SPEC-002. G1 принят после повтора, G7 дополнен проверкой мировых поз групп. Бюджеты G11 подтверждены на одной конфигурации Windows. G12 N/A.
4. [Milestone второй сессии](https://github.com/alexander1221/CineCraft/actions/runs/52648607233) относится к 0f04c8e. Точные SHA финального PR и main и соответствующие результаты CI следует сверять по [#28](https://github.com/alexander1221/CineCraft/issues/28). Публикация релиза, тег и бинарные файлы требуют отдельного решения владельца.

## v0.3 Virtual Camera · T002 завершена

v0.2 принята и интегрирована в [b09993e](https://github.com/alexander1221/CineCraft/commit/b09993e5ca45bda4fc4098bb8efb3aa6cc4cf2f6). [Итоги и CI](https://github.com/alexander1221/CineCraft/issues/28#issuecomment-8219996320). Milestone закрыт, выпуск отложен владельцем.

[Milestone v0.3](https://github.com/alexander1221/CineCraft/milestone/3) · [этап #45](https://github.com/alexander1221/CineCraft/issues/45) · [проектирование #46](https://github.com/alexander1221/CineCraft/issues/46) · [SPEC-003](../specs/003-virtual-camera/spec.md).

30 декабря 2026 года владелец утвердил [9d541d0bcb52f5446ba9184e0349d665a0182098](https://github.com/alexander1221/CineCraft/commit/9d541d0bcb52f5446ba9184e0349d665a0182098). [Итог ревью](../specs/003-virtual-camera/review.md) — APPROVED. ADR-0010–0014 приняты. [PR #47](https://github.com/alexander1221/CineCraft/pull/47) фиксирует документацию. Связи с задачами и результаты интеграции см. в [#45](https://github.com/alexander1221/CineCraft/issues/45).

31 декабря владелец утвердил [G1.1–G1.6](g1/README.md) с v0.3. Методология интегрирована в [PR #56](https://github.com/alexander1221/CineCraft/pull/56). Первая попытка FAIL. [G1-R2](../specs/003-virtual-camera/verification.md#передача-g1) выполнена субагентами с разрешённой процедурной изоляцией. SA1 — G1.5 FAIL по сводке. SA2 — независимая проверка поправки после раскрытия PASS. Владелец согласовал применение SA2 только к этой поставке. [Комплектность](g1/linked.md) проверена. Владелец выдал [G1.6 PASS](https://github.com/alexander1221/CineCraft/issues/45#issuecomment-8252482392) для FR/SC-001–009, T003–T009 при неизменных входах. [T003 #48](https://github.com/alexander1221/CineCraft/issues/48) — [оптика и проекция в core](../specs/003-virtual-camera/verification.md#t003) проверены локально в work/48-camera-optics. Проверить CI и решение владельца по PR перед T004. G11 и приёмка v0.3 — NOT_RUN. Этап и milestone открыты.
