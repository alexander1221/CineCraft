# Откуда продолжить
Указатель по состоянию на 28 декабря 2026 года. В GitHub проверяй фактическое состояние перед началом работы.

- [Milestone v0.1](https://github.com/alexander1221/CineCraft/milestone/1) и [сводная задача #3](https://github.com/alexander1221/CineCraft/issues/3) ведут ход работ. [Roadmap](../ROADMAP.md) определяет объём.
- В main через [PR #7](https://github.com/alexander1221/CineCraft/pull/7) принят первый CPU-прототип. [CI](https://github.com/alexander1221/CineCraft/actions/runs/52161749076) прошёл на трёх ОС для коммита 272b3169. Это результат конкретного запуска.
- [SPEC-001](../specs/001-scene-roundtrip/spec.md) · [задачи](../specs/001-scene-roundtrip/tasks.md) · [проверки](../specs/001-scene-roundtrip/verification.md) · [сценарий запуска](../specs/001-scene-roundtrip/quickstart.md).
- Правила продолжения приняты в [PR #9](https://github.com/alexander1221/CineCraft/pull/9). [CI main](https://github.com/alexander1221/CineCraft/actions/runs/52172233298) прошёл на трёх ОС.

## Приёмка milestone
[CI](../.github/workflows/ci.yml) проверяет Linux и Windows в PR и после обновления main. Для приёмки запусти `gh workflow run ci.yml --ref main -f milestone=true` на согласованном кандидате. Сверь SHA, результаты всех трёх ОС и приложи ссылку к сводной задаче до закрытия milestone. Обычный ручной запуск пропускает macOS.

## Ближайшая работа по коду
1. [#5](https://github.com/alexander1221/CineCraft/issues/5) — локальные проверки прошли. Сверить CI ветки work/5-project-boundaries на трёх ОС и замечания ревью перед слиянием.
2. [#6](https://github.com/alexander1221/CineCraft/issues/6) — независимый клиент MCP и проверка без сети. Сравнить с CLI в отдельных каталогах. Флаг Cargo --offline не отключает сеть приложения.

## Что пока не заявляем
Полная приёмка, выпуск, поддержка GPU и GUI впереди. Утверждение конституции ожидается. 28 декабря 2026 года в правилах main проверены обязательные статусы Linux и Windows. При переходе на следующую версию заменить этот указатель, сохранив историю в Git.
