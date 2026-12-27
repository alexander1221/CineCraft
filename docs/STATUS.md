# Откуда продолжить
Указатель по состоянию на 28 декабря 2026 года. В GitHub проверяй фактическое состояние перед началом работы.

При приёмке milestone запусти `gh workflow run ci.yml --ref main -f milestone=true` на согласованном кандидате. Сверь SHA и результаты всех трёх ОС, приложи ссылку к сводной задаче до закрытия milestone. Обычный запуск проверяет Linux и Windows. 28 декабря 2026 года обе проверки обязательны в правилах main.

- [Milestone v0.1](https://github.com/alexander1221/CineCraft/milestone/1) и [сводная задача #3](https://github.com/alexander1221/CineCraft/issues/3) ведут ход работ. [Roadmap](../ROADMAP.md) определяет объём.
- В main через [PR #7](https://github.com/alexander1221/CineCraft/pull/7) принят первый CPU-прототип. [CI](https://github.com/alexander1221/CineCraft/actions/runs/52161749076) прошёл на трёх ОС для коммита 272b3169. Это результат конкретного запуска.
- [SPEC-001](../specs/001-scene-roundtrip/spec.md) · [задачи](../specs/001-scene-roundtrip/tasks.md) · [проверки](../specs/001-scene-roundtrip/verification.md) · [сценарий запуска](../specs/001-scene-roundtrip/quickstart.md).
- Правила продолжения приняты в [PR #9](https://github.com/alexander1221/CineCraft/pull/9). [CI main](https://github.com/alexander1221/CineCraft/actions/runs/52172233298) прошёл на трёх ОС.

## Ближайшая работа по коду
1. [#5](https://github.com/alexander1221/CineCraft/issues/5) принята в [PR #10](https://github.com/alexander1221/CineCraft/pull/10). [CI PR](https://github.com/alexander1221/CineCraft/actions/runs/52181892213) прошёл на трёх ОС.
2. [#6](https://github.com/alexander1221/CineCraft/issues/6) — SC-001–006 прошли на Linux с seccomp. Проверить ревью и CI ветки work/6-offline-acceptance, после слияния сверить #3. Стандартный CI запускает Rust-тесты, отдельный прогон описан в quickstart.md.
3. Остаются T019 (PowerShell), согласование ADR и границ модулей (T001, T004).

## Что пока не заявляем
Условия выпуска, поддержка GPU и GUI, утверждение конституции остаются открытыми. Сетевую изоляцию на Windows и macOS не проверяли. Не считать защиту ветки и обязательность CI включёнными без проверки настроек.
