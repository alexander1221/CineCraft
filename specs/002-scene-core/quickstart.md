# Приёмочный сценарий · проект, NOT_RUN

Эти команды v0.2 пока недоступны. После реализации собрать workspace с Cargo.lock. Повторить [прежний прогон](../001-scene-roundtrip/quickstart.md) без новых флагов. Затем изолировать сеть, подготовить отдельные чистые каталоги с пробелами и кириллицей. Запускать процессы с --root и --scene-core.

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
