# Откуда продолжить
Указатель по состоянию на 28 декабря 2026 года. В GitHub проверяй фактическое состояние перед началом работы.

При приёмке milestone запусти `gh workflow run ci.yml --ref main -f milestone=true` на согласованном кандидате. Сверь SHA и результаты всех трёх ОС, приложи ссылку к сводной задаче до закрытия milestone. Обычный запуск проверяет Linux и Windows. 28 декабря 2026 года обе проверки обязательны в правилах main.

- [Milestone v0.1](https://github.com/alexander1221/CineCraft/milestone/1) и [сводная задача #3](https://github.com/alexander1221/CineCraft/issues/3) ведут ход работ. [Roadmap](../ROADMAP.md) определяет объём.
- В main через [PR #7](https://github.com/alexander1221/CineCraft/pull/7) принят первый CPU-прототип. [CI](https://github.com/alexander1221/CineCraft/actions/runs/52161749076) прошёл на трёх ОС для коммита 272b3169. Это результат конкретного запуска.
- [SPEC-001](../specs/001-scene-roundtrip/spec.md) · [задачи](../specs/001-scene-roundtrip/tasks.md) · [проверки](../specs/001-scene-roundtrip/verification.md) · [сценарий запуска](../specs/001-scene-roundtrip/quickstart.md).
- Правила продолжения приняты в [PR #9](https://github.com/alexander1221/CineCraft/pull/9). [CI main](https://github.com/alexander1221/CineCraft/actions/runs/52172233298) прошёл на трёх ОС.

## Ближайшая работа
- В main через [PR #11](https://github.com/alexander1221/CineCraft/pull/11) принят независимый сценарий CLI и MCP. На 0d73713 прошли [три ОС](https://github.com/alexander1221/CineCraft/actions/runs/52186485055) и локальная приёмка Linux с seccomp. После изменений кода повторить приёмку на итоговом SHA.
- [PR #22](https://github.com/alexander1221/CineCraft/pull/22) принят в main. T004 завершена, ADR-0001–0005 согласованы.
- [#23 · T019](https://github.com/alexander1221/CineCraft/issues/23) — [сценарий PowerShell](../tools/quickstart.ps1) проверен локально на Linux. [Windows CI](https://github.com/alexander1221/CineCraft/actions/runs/52196101094) проверил все пять PNG на 016c30d. После слияния выполнить приёмку milestone на итоговом SHA и обновить #3.

## Границы проверки
Сетевая изоляция проверена на Linux. Утверждение конституции, выпуск, GPU и GUI остаются открытыми.
