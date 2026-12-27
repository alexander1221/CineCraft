# Откуда продолжить
Указатель по состоянию на 27 декабря 2026 года. В GitHub проверяй фактическое состояние перед началом работы.

- [Milestone v0.1](https://github.com/alexander1221/CineCraft/milestone/1) и [сводная задача #3](https://github.com/alexander1221/CineCraft/issues/3) ведут ход работ. [Roadmap](../ROADMAP.md) определяет объём.
- В main через [PR #7](https://github.com/alexander1221/CineCraft/pull/7) принят первый CPU-прототип. [CI](https://github.com/alexander1221/CineCraft/actions/runs/52161749076) прошёл на трёх ОС для коммита 272b3169. Это результат конкретного запуска.
- [SPEC-001](../specs/001-scene-roundtrip/spec.md) · [задачи](../specs/001-scene-roundtrip/tasks.md) · [проверки](../specs/001-scene-roundtrip/verification.md) · [сценарий запуска](../specs/001-scene-roundtrip/quickstart.md).
- [#8](https://github.com/alexander1221/CineCraft/issues/8) — правила работы между сессиями. Если PR ещё открыт, проверь замечания и CI.

## Ближайшая работа по коду
1. [#5](https://github.com/alexander1221/CineCraft/issues/5) — сначала добавить тесты неизвестной версии и обрыва файла. После отказа открыть исправный файл в той же сессии. Сверить [контракт](../specs/001-scene-roundtrip/contracts/project.md) с crates/cinecraft-app/src/lib.rs. Затем проверить численные границы и мутацию формулы по [ADR-0001](adr/0001-coordinates.md).
2. [#6](https://github.com/alexander1221/CineCraft/issues/6) — независимый клиент MCP и проверка без сети. Сравнить с CLI в отдельных каталогах. Флаг Cargo --offline не отключает сеть приложения.

## Что пока не заявляем
Полная приёмка, выпуск, поддержка GPU и GUI впереди. Утверждение конституции ожидается. Не считать защиту ветки и обязательность CI включёнными без проверки настроек. При переходе на следующую версию заменить этот указатель, сохранив историю в Git.
