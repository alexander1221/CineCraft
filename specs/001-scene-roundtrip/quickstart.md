# Приёмочный прогон v0.1
Проект команд. Приложение пока отсутствует. Все шаги NOT_RUN. Требуются Rust, Cargo, доступные зависимости для сборки и два пустых каталога с правом записи. Сборку выполнять в корне. После сборки отключить сеть для процессов приложения.

~~~powershell
cargo build --workspace --locked
$root = New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))
$cli = '.\target\debug\cinecraft-cli.exe'
@'
{"op":"create","args":{}}
{"op":"inspect","args":{}}
{"op":"render","args":{"file":"first.png"}}
{"op":"save","args":{"file":"take.cinecraft"}}
{"op":"set_focal","args":{"focal_mm":0}}
{"op":"inspect","args":{}}
'@ | & $cli --root $root.FullName
$LASTEXITCODE
@'
{"op":"open","args":{"file":"take.cinecraft"}}
{"op":"inspect","args":{}}
{"op":"render","args":{"file":"again.png"}}
'@ | & $cli --root $root.FullName
$LASTEXITCODE
~~~

Первый процесс должен вернуть 1 из-за ошибки validation. Последнее чтение показывает 18 мм, те же ID и координаты. Второй процесс возвращает 0. Сравнить оба декодированных PNG с [эталоном](mathematics.md). Для US1 отдельно выполнить первые три команды первого сеанса в пустом каталоге, ожидая код 0.

Повторить через MCP-клиент, запустив target/debug/cinecraft-mcp.exe --root с другим пустым каталогом. Установить сессию, запросить tools/list, вызвать инструменты через tools/call в порядке примера. После save и отрицательной проверки перезапустить процесс и повторно инициализировать клиента. Сравнить ответы по [контракту](contracts/commands.md), между проектами сопоставлять сущности по роли. Сохранить оба журнала и результаты независимого декодирования.
