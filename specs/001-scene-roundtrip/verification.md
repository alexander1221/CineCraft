# SPEC-001 · Приёмка и журнал проверок

## Foundation

28 декабря 2026 года · [#3](https://github.com/alexander1221/CineCraft/issues/3) · [9b34e769cd9e4b4f0870f661ce9f437518919e63](https://github.com/alexander1221/CineCraft/commit/9b34e769cd9e4b4f0870f661ce9f437518919e63) после PR #24. Проверены T001–T020 и [чек-лист требований](checklists/requirements.md). Записи ниже этого раздела отражают предыдущие этапы.

[CI main](https://github.com/alexander1221/CineCraft/actions/runs/52196826575) — PASS, Linux и Windows. [Приёмка milestone](https://github.com/alexander1221/CineCraft/actions/runs/52196932793) — Linux и Windows прошли. На момент подготовки отчёта macOS ожидала runner. Окончательный статус для этого SHA см. в [#3](https://github.com/alexander1221/CineCraft/issues/3).

| Проверка | Ожидание | Получено |
|---|---|---|
| FR-001 / SC-001 | Камера и куб с разными ID | PASS · camera-1 и cube-1 в обоих интерфейсах |
| FR-002 / SC-002 | Центр точно (320, 180), угол 90° ± 6 × 10⁻¹⁴° | PASS · (320, 180), 90°. В копии ядра удаление множителя 2 перед half_angle нарушило full_horizontal_angle, оригинал прошёл |
| FR-003 / SC-003 | PNG RGB8 640 × 360, 25 600 белых пикселей | PASS · FFmpeg независимо проверил 6 кадров CLI/MCP и 5 PowerShell. Ноль расхождений по всем каналам каждого кадра |
| FR-004 / SC-004 | Новый процесс восстанавливает параметры и ID | PASS · снимки совпали, повторный кадр прошёл проверку |
| FR-005 / SC-005 | Отказ 0 мм без изменения сцены и файла | PASS · validation, focal_mm, остались 18 мм и исходные байты |
| FR-006 / SC-006 | Одинаковые результаты и ошибки | PASS · журналы CLI и MCP SDK совпали |

### Как проверяли

Linux x86_64, Rust 1.100.1, debug. Извлечён git archive указанного SHA в пустой каталог без target. Использован кеш зависимостей с Cargo.lock. Все команды прошли, 18 тестов Rust успешны.

~~~sh
cargo fmt --all -- --check
cargo check --workspace --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo build --workspace --locked --offline
cargo test --workspace --locked --offline
pwsh -NoProfile -File ./tools/quickstart.ps1
~~~

[Независимый прогон](quickstart.md) с mcp 1.30.0 и Pillow 13.0.0 прошёл под seccomp. Ядро отклонило создание сокетов IPv4 и IPv6 с EPERM. PowerShell 7.7.1 проверил US1, README и повторное открытие отдельно. FFmpeg 8.0.1 декодировал каждый PNG через `ffmpeg -v error -i FILE -f rawvideo -pix_fmt rgb24 -`. Проверены 691 200 байт на кадр по [аналитической маске](mathematics.md). SHA-256 всех 11 локальных PNG в этом запуске — `d8c6ddadc195e52cd7c1666e6642eee70c62dd053f7c56b8ece8ab25fc4890de`. Для приёмки сравниваются пиксели.

Сетевая изоляция проверена только на Linux. Установка на учебные ПК, GUI, GPU, публикация релиза и утверждение конституции в этот прогон не входят.

## Локальный прогон 27 декабря 2026 года

Windows x64, Cargo 1.99.1, Rust 1.99.1. Использован локальный кеш зависимостей.

- PASS — cargo test --workspace --offline --locked. Пять проверок ядра и две проверки адаптеров. Два запуска CLI и два сеанса MCP stdio в разных временных каталогах. Проверены сохранение, чтение, отказ 0 мм, успешная правка 24 мм, конфликт имён, отклонение выхода из каталога, совпадение снимков и PNG.
- PASS — независимое декодирование первого PNG через FFmpeg в RGB24. Для каждого пикселя проверены три канала. Белые только столбцы 240–399 в строках 100–259. Все 230 400 пикселей совпали. Измерены 90° и (320, 180).
- PASS — cargo clippy --workspace --offline --locked --all-targets -- -D warnings.
- NOT_RUN — независимый внешний клиент MCP, проверка всех численных границ, отключение сети на уровне ОС, полная приёмка и выпуск. Для публикации новых файлов используется hard link на локальной файловой системе. Доверенный корень и отсутствие конкурентной подмены путей — предпосылки прототипа.

## 28 декабря 2026 · [#4](https://github.com/alexander1221/CineCraft/issues/4) · T018

- PASS — Linux x86_64, actionlint 1.7.12, `actionlint .github/workflows/ci.yml` без замечаний. В правиле main 30654801 обязательны Rust / ubuntu-latest и Rust / windows-latest. Остальные параметры после обновления совпали.
- PASS — после push рабочей ветки 0 запусков push, при открытии PR [один запуск на двух ОС](https://github.com/alexander1221/CineCraft/actions/runs/52185740553). Следующий коммит в том же PR отменяет незавершённый предыдущий запуск. У main отдельная группа. Ручные запуски изолированы по ID.
- NOT_RUN — проверка отмены при одновременных запусках и новая ручная матрица на трёх ОС. При приёмке выполнить [инструкцию](../../docs/STATUS.md) и записать результат для SHA кандидата.

## Сверка после PR #7
[GitHub Actions 52161749076](https://github.com/alexander1221/CineCraft/actions/runs/52161749076) для 272b3169 — PASS на ubuntu-latest, windows-latest и macos-latest. Установка на пользовательских машинах не проверена.

- T002, T018 — Cargo.lock, три пакета и CI. T003, T009 — эталоны заданы аналитически в control_scene.rs. T005, T010, T011, T013–017 — общая сессия и проверка процессов через parity.rs и mcp.rs. В первой реализации модули объединены в lib.rs.
- T001, T004 — согласование ADR и расхождение границ модулей. Типы сцены пока в app. T006–008 — тест угла есть, обоснование границы для atan, направленная мутация и независимый регрессионный тест декодирования требуют проверки.
- T012 — конфликт имени и повторное открытие проверены. Обрыв файла и неизвестная версия остаются в [#5](https://github.com/alexander1221/CineCraft/issues/5). T019–020 — повторить примеры и завершить [независимую приёмку](https://github.com/alexander1221/CineCraft/issues/6).

## 28 декабря 2026 · [#5](https://github.com/alexander1221/CineCraft/issues/5)

Linux x86_64, rustc 1.100.1, debug. После cargo fetch --locked проверены команды стандарта с --offline.

- PASS — cargo fmt --all -- --check, cargo check, cargo clippy (--all-targets -- -D warnings), cargo build и cargo test с --workspace --locked для последних четырёх команд. Девять тестов.
- FR-004/006 · T012 · PASS — rejected_projects_leave_session_empty в parity.rs использует отдельный JSON и процессы CLI и MCP. Обрыв, повтор или строковый тип версии, неверная структура и 65 537 байт дают validation. Версия 2 даёт unsupported_version. До исправления повтор версии давал unsupported_version. Типизированный заголовок выявляет повтор до чтения Scene. После каждого отказа inspect возвращает state. Затем открывается файл ровно 64 КиБ. Конфликт save сохраняет исходные байты и новую оптику в памяти.
- FR-002 · T006 · PASS — atan_one_satisfies_adr_0001 проверяет соседние f64 вокруг π/4 (0,78539816339744830961566…), шаг 2⁻⁵³. По формуле предложенного ADR-0001 обе границы при подстановке ±2⁻⁵³ в рациональной арифметике меньше 5 × 10⁻¹⁴°, допуск 6 × 10⁻¹⁴°. Проверено только для atan(1) в этой сборке.
- T008 · PASS — временно убран множитель 2 перед half_angle в fov_deg. cargo test --locked --offline --test control_scene full_horizontal_angle обнаружил отклонение от 90°. После восстановления тест прошёл.
- NOT_RUN локально — другие ОС, внешний клиент и изоляция сети (#6). T007, T019 и T020 остаются открытыми.

## 28 декабря 2026 · [#6](https://github.com/alexander1221/CineCraft/issues/6) · T007, T019, T020

Linux x86_64, Rust 1.100.1, debug из d2c3617, Python 3.14.4, mcp 1.30.0, Pillow 13.0.0. [Команды](quickstart.md) и [независимый клиент](../../tools/acceptance.py). Сборка cargo build --workspace --locked --offline использовала кеш. Прогон ограничен 60 с. Фильтр seccomp запрещает socket, connect и io_uring_setup, наследуется дочерними процессами. Контроль IPv4 и IPv6 дал EPERM до старта приложений. Ограничение относится к процессам проверки, сеть хоста не менялась.

| Критерий | Ожидание и результат для CLI и MCP |
|---|---|
| SC-001 · FR-001 | PASS. Два различных ID, параметры камеры и куба совпали с контрактом проекта. |
| SC-002 · FR-002 | PASS. Центр (320, 180) точно, угол 90° с допуском 6 × 10⁻¹⁴° по ADR-0001. Мутация проверена в #5. |
| SC-003 · FR-003 | PASS. Pillow декодировал 6 PNG RGB8 640 × 360. Для каждого интерфейса проверены отдельный кадр US1, первый и повторный кадры. Белые столбцы 240–399 в строках 100–259, остальное чёрное. Различий 0 из 230 400 пикселей на кадр. |
| SC-004 · FR-004 | PASS. В новом процессе совпали снимок сцены, ID и данные take.cinecraft в каталоге «Мои планы». |
| SC-005 · FR-005 | PASS. При 0 мм получены validation и focal_mm, прежний снимок с 18 мм и те же байты файла. |
| SC-006 · FR-006 | PASS. SDK согласовал 2025-03-26 и обнаружил шесть инструментов. Журналы ответов совпали после замены ID на роли. Коды CLI по сеансам 0, 1, 0. |

NOT_RUN — PowerShell и независимый прогон на других ОС. Приложение и формат не менялись. Измерения производительности и сравнение GPU вне задачи.

## T001

28 декабря 2026 · [#13](https://github.com/alexander1221/CineCraft/issues/13) · [SPEC-001](spec.md) · [Критерии v0.1](../../ROADMAP.md#приёмка-v01)

ADR-0001 согласован 28 декабря для контрольных сцен SPEC-001. Численные допуски сохранены. Вопросы будущих спецификаций не входят в приёмку v0.1. ADR-0002 согласован 28 декабря. ADR-0003 согласован 28 декабря. ADR-0004 согласован 28 декабря. [ADR-0005](../../docs/adr/0005-render-strategy.md) согласован 27 декабря. В v0.1 применяется его CPU-вариант. Выбор версий библиотек для GPU остаётся открытым.

| Требование и критерий | Решение для v0.1 | Свидетельство |
|---|---|---|
| FR-001 / SC-001 | [ADR-0003](../../docs/adr/0003-workspace.md), одна сцена с двумя различными ID | acceptance.py проверяет роли, ID и параметры. [Перенос типов в core](#t004) |
| FR-002 / SC-002 | [ADR-0001](../../docs/adr/0001-coordinates.md), камера смотрит по −Z, f64 | optical_axis_and_shifted_points проверяет координаты точно, full_horizontal_angle проверяет 90° ± 6 × 10⁻¹⁴°. Мутация описана в #5 |
| FR-003 / SC-003 | [ADR-0002](../../docs/adr/0002-renderer.md), один луч на центр пикселя | analytic_masks для двух положений. Pillow проверяет все каналы RGB8 основной сцены. Метаданные sRGB не проверялись |
| FR-004 / SC-004 | ADR-0001 и [ADR-0004](../../docs/adr/0004-commands.md), JSON v1 и канонические нули | roundtrip_and_protocol_parity сравнивает ID и снимки после перезапуска, open_and_save_canonicalize_signed_zero проверяет биты |
| FR-005 / SC-005 | ADR-0004, проверка кандидата до изменения | acceptance.py проверяет validation, прежние 18 мм и байты проекта после отказа |
| FR-006 / SC-006 | ADR-0004, одна сессия на процесс | acceptance.py сравнивает ответы CLI и MCP SDK по ролям |

### Расхождения и проверки

- По ADR-0003 зависимости идут от adapters к app и от app к core. В app ещё находятся Scene, Camera, Cube и формирование ошибок JSON. В T004 перенести правила модели и ошибки в core, оставить сериализацию и преобразование ошибок в app. Повторить parity.rs и независимый прогон без изменения формата v1.
- До исправления cargo test --offline --locked --test parity open_and_save_canonicalize_signed_zero дал FAIL. Первый ноль имел биты 0x8000000000000000. После проверки фиксированной позы загрузчик восстанавливает канонические координаты. Теперь обе операции CLI и MCP дают биты 0 для нулевых координат и сохраняют глубину −2,5 м.
- PASS — Linux x86_64, Rust 1.100.1, debug. cargo tree --workspace --depth 1 и cargo tree -p cinecraft-app --depth 1 подтвердили граф. cargo fmt --all -- --check, cargo check, cargo clippy (--all-targets -- -D warnings), cargo build, cargo test с --workspace --locked --offline для последних четырёх команд. Прошли 10 тестов. [Независимый прогон](quickstart.md) дал PASS SC-001–006, шесть точных масок, IPv4 и IPv6 запрещены.
- NOT_RUN — ручной PowerShell и повторная приёмка на трёх ОС для нового коммита. [Предыдущая приёмка](https://github.com/alexander1221/CineCraft/actions/runs/52186485055) относится к 0d73713.

## 28 декабря 2026 · [#15](https://github.com/alexander1221/CineCraft/issues/15) · FR-003 · T001, T009

Linux x86_64, Rust 1.100.1, debug. Изменены документы и тест ядра. Состав workspace и поведение приложения сохранены.

- PASS — [оценка интервалов](../../docs/adr/0002-renderer.md#границы-ошибки). Проверка в Python через `Fraction(float(t)) - t` для рациональных t = 2/320 и 3/320 дала соответственно +1/2882303761517117440 и −1/2882303761517117440. Ошибка сравнения по X или Y с Z меньше 1,68 × 10⁻¹⁶ при запасе не менее 1/320².
- PASS — `cargo test --locked --offline --test control_scene`. Обе полные маски точны. В visible_side_extends_beyond_front_face на строке 179 белые только столбцы 373–559.
- PASS — в отдельной копии ядра вместо hits_cube проверено попадание в квадрат на глубине 2 м по точке (2dx/Fₓ, 2dy/Fₓ). С этой подменой analytic_masks прошёл, новый тест выявил чёрный пиксель вместо белого в столбце 373. Проверка охватывает одну строку дополнительной позы.
- PASS — cargo fmt --all -- --check, cargo check, cargo clippy (--all-targets -- -D warnings), cargo build и cargo test с --workspace --locked --offline для последних четырёх команд. Прошли 11 тестов. [Независимый прогон](quickstart.md) с seccomp прошёл SC-001–006, шесть масок совпали.
- NOT_RUN — измерения CPU Draft на учебном оборудовании. Решение о реализации и поддержке отложено.

## 28 декабря 2026 · [#17](https://github.com/alexander1221/CineCraft/issues/17) · T001 и границы T004

- PASS — Linux x86_64, Rust 1.100.1, код f7a0ac4. `cargo tree --locked --offline --workspace --depth 1 --no-dedupe` показал ожидаемые внутренние зависимости adapters → app → core. У core нет внешних зависимостей. Все три манифеста наследуют редакцию 2024 и запрет unsafe.
- PASS — `cargo build --locked --offline -p <пакет>` для cinecraft-core, cinecraft-app и cinecraft-adapters. Каждый пакет собрался без GUI с локальным кешем.
- Граф проверен локально. Отдельная автоматическая проверка границ в CI предусмотрена принципами ADR-0003. Результаты последующего переноса приведены в [T004](#t004).

## ADR-0004

28 декабря 2026 · [#19](https://github.com/alexander1221/CineCraft/issues/19) · FR-001–006 · T001, T005, T010. Linux x86_64, Rust 1.100.1, debug.

- PASS — `cargo test --locked --offline -p cinecraft-app cleanup_failure`. До исправления после успешного создания ссылки и имитации PermissionDenied при очистке получена ошибка io. После исправления получен успех с предупреждением. При конфликте и сбое очистки первичным остаётся conflict, исходные байты сохранены.
- PASS — publication_warning_is_additive проверяет JSON результата. В отдельной временной сборке вместо удаления временного имени возвращался PermissionDenied. Реальные процессы CLI и MCP выполнили create, save, render, inspect. Оба файла созданы, обе операции вернули cleanup_failed в успешном результате, CLI завершился с кодом 0, снимок сцены не изменился. Подмена отсутствует в рабочей сборке.
- PASS — unavailable_operation_precedes_invalid_argument_value проверяет прежний приоритет state над ошибкой значения для недоступной команды в обоих интерфейсах.
- PASS — cargo fmt --all -- --check, cargo check, cargo clippy (--all-targets -- -D warnings), cargo build и cargo test с --workspace --locked --offline для последних четырёх команд. Прошли 14 тестов. [Независимый прогон](quickstart.md) с seccomp прошёл SC-001–006, шесть масок совпали.
- NOT_RUN — повторная приёмка на трёх ОС для итогового SHA. Подключение к активному редактору вне SPEC-001.

## T004

28 декабря 2026 · [#21](https://github.com/alexander1221/CineCraft/issues/21) · FR-001–006 · Linux x86_64, Rust 1.100.1, debug.

- PASS — [Scene](../../crates/cinecraft-core/src/scene.rs) проверяет ID, геометрию, сенсор и фокус. После отказа set_focal оставляет прежнюю оптику. Проекция и рендер получают положение куба относительно камеры из одной модели. При 36 мм масштаб равен 640 пикселям, передняя грань на глубине 2 м покрывает [160, 480) × [20, 340). model_edit_drives_projection_and_mask сверил каждый пиксель.
- PASS — projection_and_render_use_the_same_geometry использует внутреннюю пробу с другим сенсором, положением камеры, центром и ребром куба. Ожидаемые границы [260, 420) × [100, 260) получены по подобию треугольников. В отдельной копии ядра подстановка CENTER вместо центра модели нарушила тест. Проекты v1 по-прежнему ограничены контрольной позой.
- PASS — [ProjectFileV1](../../crates/cinecraft-app/src/project.rs) сохраняет формат v1. `cargo test --locked --offline --test parity legacy_project` прошёл до и после переноса. Проект с кириллицей в ID и фокусом 36 мм открыт, сохранён под другим именем и прочитан другим интерфейсом в новом процессе. Снимки, ID и PNG совпали. Отдельно проверены отказы при совпадении ID, неверных размерах сенсора и куба и нулевом фокусе.
- PASS — локальное сравнение бинарников d71fd26 и новой сборки. В обе стороны через CLI и MCP выполнены открытие проекта 36 мм, inspect, отказ 0 мм, inspect, сохранение копии и рендер. Ответы, байты файлов проекта и PNG совпали. Pillow подтвердил ожидаемую маску.
- PASS — cargo fmt --all -- --check, cargo check, cargo clippy (--all-targets -- -D warnings), cargo build, cargo test с --workspace --locked --offline для последних четырёх команд. Прошли 18 тестов. `cargo tree -p cinecraft-core --locked --offline` подтвердил отсутствие зависимостей. [Независимый прогон](quickstart.md) с seccomp прошёл SC-001–006, шесть масок совпали.
- NOT_RUN — ручной PowerShell и повторная проверка итогового SHA на трёх ОС.

## T019

28 декабря 2026 · [#23](https://github.com/alexander1221/CineCraft/issues/23) · SPEC-001 FR-001–005. Linux x86_64, Rust 1.100.1, PowerShell 7.7.1. Код приложения из 8f241a2.

- PASS — `cargo build --workspace --locked --offline`, затем `pwsh -NoProfile -File ./tools/quickstart.ps1`. В отдельных каталогах с пробелами и кириллицей выполнены US1, [README](../../README.md) и [quickstart](quickstart.md). Коды процессов 0, 0/0 и 1/0. При 0 мм получены validation и focal_mm. Снимки совпали после отказа и перезапуска, сохранились ID, 18 мм, 90° и центр (320, 180).
- PASS — отдельно декодированы пять PNG в Pillow 13.0.0. Во всех кадрах RGB8 640 × 360 белые только столбцы 240–399 в строках 100–259. Расхождений нет.
- PASS — actionlint 1.7.12 проверил .github/workflows/ci.yml. В Windows сценарий использует System.Drawing для проверки каждого пикселя. Результат этого шага относится к запуску CI для конкретного SHA.
- PowerShell не отключает сеть. Независимую проверку CLI и MCP с seccomp выполняет tools/acceptance.py на Linux.
- PASS — [Windows CI для 016c30d](https://github.com/alexander1221/CineCraft/actions/runs/52196101094). PowerShell выполнил примеры, System.Drawing проверил все пять масок. Локальный повтор с установленным pwsh 7.7.1 на Linux прошёл. В отдельном прогоне tools/acceptance.py подтверждены SC-001–006 с seccomp.
