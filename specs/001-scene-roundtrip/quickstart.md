# Приёмочный прогон v0.1
Сценарий US1–US4 проверен на Linux. Требуются Rust, Cargo и файловая система с поддержкой жёстких ссылок. Выполнять из корня репозитория.

## Автоматический прогон Linux

Для проверки нужны Python с venv и libseccomp.so.2. Сборка и установка зависимостей могут использовать сеть.

~~~sh
cargo build --workspace --locked
python3 -m venv target/acceptance-env
target/acceptance-env/bin/python -m pip install mcp==1.30.0 Pillow==13.0.0
timeout 60 target/acceptance-env/bin/python tools/acceptance.py
~~~

Клиент включает seccomp до запуска приложений. При невозможности включить фильтр проверка завершается ошибкой. Ожидается PASS, код 0. В напечатанном каталоге для каждого интерфейса остаются responses.json, кадр US1, проект и два кадра в папке «Мои планы».

## Ручной пример PowerShell

Для ручной проверки отдельно отключите сеть для процессов приложения. Синтаксис PowerShell в прогоне Linux не проверялся.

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
