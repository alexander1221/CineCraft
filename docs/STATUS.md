# Откуда продолжить
Указатель по состоянию на 28 декабря 2026 года. В GitHub проверяй фактическое состояние перед началом работы.

При приёмке milestone запусти `gh workflow run ci.yml --ref main -f milestone=true` на согласованном кандидате. Сверь SHA и результаты всех трёх ОС, приложи ссылку к сводной задаче до закрытия milestone. Обычный запуск проверяет Linux и Windows. 28 декабря 2026 года обе проверки обязательны в правилах main.

- [Milestone v0.1](https://github.com/alexander1221/CineCraft/milestone/1) и [сводная задача #3](https://github.com/alexander1221/CineCraft/issues/3) ведут ход работ. [Roadmap](../ROADMAP.md) определяет объём.
- В main через [PR #7](https://github.com/alexander1221/CineCraft/pull/7) принят первый CPU-прототип. [CI](https://github.com/alexander1221/CineCraft/actions/runs/52161749076) прошёл на трёх ОС для коммита 272b3169. Это результат конкретного запуска.
- [SPEC-001](../specs/001-scene-roundtrip/spec.md) · [задачи](../specs/001-scene-roundtrip/tasks.md) · [проверки](../specs/001-scene-roundtrip/verification.md) · [сценарий запуска](../specs/001-scene-roundtrip/quickstart.md).
- Правила продолжения приняты в [PR #9](https://github.com/alexander1221/CineCraft/pull/9). [CI main](https://github.com/alexander1221/CineCraft/actions/runs/52172233298) прошёл на трёх ОС.

## Ближайшая работа
- В main через [PR #11](https://github.com/alexander1221/CineCraft/pull/11) принят независимый сценарий CLI и MCP. На 0d73713 прошли [три ОС](https://github.com/alexander1221/CineCraft/actions/runs/52186485055) и локальная приёмка Linux с seccomp. После изменений кода повторить приёмку на итоговом SHA.
- [#13 · T001](https://github.com/alexander1221/CineCraft/issues/13) — проверить [сверку ADR](../specs/001-scene-roundtrip/verification.md#t001) и нормализацию нуля. [ADR-0001](adr/0001-coordinates.md) и ADR-0005 согласованы. На обсуждении ADR-0002–0004. Статус решений обновлять по факту согласования.
- T004 — вынести модель сцены и ошибки предметной области в core. Сохранить JSON и файловые операции в app. T019 — проверить PowerShell из quickstart.md.

## Границы проверки
Сетевая изоляция проверена на Linux. Утверждение конституции, выпуск, GPU и GUI остаются открытыми.
