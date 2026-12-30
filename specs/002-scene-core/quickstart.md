# Приёмочный сценарий Scene Core

[Прогон T008](verification.md#t008) выполнен на Linux. Собрать workspace с Cargo.lock и подготовить тестовое окружение по [инструкции v0.1](../001-scene-roundtrip/quickstart.md). Из корня запустить дополнительный сценарий.

~~~sh
timeout 60 target/acceptance-env/bin/python -B tools/scene_core.py
~~~

Клиент изолирует сеть, выполняет команды ниже, проверяет ответы и все каналы 12 изображений через Pillow. В напечатанном каталоге остаются ответы, проекты и кадры. Для ручной проверки выбрать пустой каталог с поддержкой жёстких ссылок. Запускать каждый процесс отдельно.

~~~sh
target/debug/cinecraft-cli --root "Мои планы" --scene-core
target/debug/cinecraft-mcp --root "Мои планы" --scene-core
~~~

Без флага остаются шесть операций и чтение v1. Расширенный профиль поддерживает 13 операций и чтение v1/v2. Флаги истории доступны в inspect для обеих версий. Сохранение не переносит историю в файл.

## Изменить и отменить

Передать в cinecraft-cli по одной строке. Идентификатор cube-1 относится к стандартной create.

~~~json
{"op":"create","args":{}}
{"op":"add_group","args":{"id":"A","parent_id":null}}
{"op":"reparent","args":{"id":"cube-1","parent_id":"A","mode":"keep_local"}}
{"op":"set_local","args":{"id":"A","transform":{"translation_m":[0.25,0.125,0],"rotation_xyzw":[0,0,0,1],"scale":1}}}
{"op":"inspect","args":{}}
{"op":"render","args":{"file":"shift.png"}}
{"op":"undo","args":{}}
{"op":"inspect","args":{}}
{"op":"render","args":{"file":"base.png"}}
{"op":"save","args":{"file":"План 1.cinecraft"}}
{"op":"redo","args":{}}
{"op":"inspect","args":{}}
~~~

Ожидается код 0. Центры (352,164), (320,180), (352,164). Обе маски сверить с M4. Файл фиксирует состояние после отмены. Redo не меняет его.

## Новый процесс

~~~json
{"op":"open","args":{"file":"План 1.cinecraft"}}
{"op":"inspect","args":{}}
{"op":"render","args":{"file":"again.png"}}
{"op":"undo","args":{}}
~~~

Центр (320,180), родитель куба A, ID прежние, again.png совпадает по RGB с base.png. Оба флага истории false. Последняя команда возвращает state / op, поэтому код CLI равен 1.

Отдельный клиент MCP начинает с initialize и notifications/initialized, сверяет tools/list, передаёт каждую строку как tools/call с name = op и arguments = args. Повторить в отдельном корне, затем обменяться копиями проектов между интерфейсами. Проверить isError для пустой истории. Сохранить ответы, версии инструментов, SHA, маски и отличия. Исключить из сравнения только протокольные обёртки.

## US5 · отдельный процесс в расширенном режиме

~~~json
{"op":"create","args":{}}
{"op":"add_group","args":{"id":"A","parent_id":null}}
{"op":"add_group","args":{"id":"B","parent_id":null}}
{"op":"reparent","args":{"id":"cube-1","parent_id":"A","mode":"keep_local"}}
{"op":"set_local","args":{"id":"B","transform":{"translation_m":[0.25,0.125,0],"rotation_xyzw":[0,0,0,1],"scale":1}}}
{"op":"add_cube","args":{"id":"cube-2","parent_id":"B","transform":{"translation_m":[0,0,-2.5],"rotation_xyzw":[0,0,0,1],"scale":1}}}
{"op":"inspect","args":{}}
{"op":"render","args":{"file":"union.png"}}
{"op":"remove_node","args":{"id":"B"}}
{"op":"remove_node","args":{"id":"cube-2"}}
{"op":"render","args":{"file":"single.png"}}
{"op":"remove_node","args":{"id":"B"}}
{"op":"undo","args":{}}
{"op":"undo","args":{}}
{"op":"inspect","args":{}}
{"op":"render","args":{"file":"restored.png"}}
~~~

Сопоставить результаты с [файлом M5](contracts/project.md#фикстура-двух-ветвей-m5). Первое удаление B даёт validation / id, итог CLI 1. Числа белых пикселей 34 400 → 25 600 → 34 400. Сравнить scene и world обоих inspect, can_redo после восстановлений true. Повторить через MCP. В первом сценарии M4 брать center_px из world для cube-1.
