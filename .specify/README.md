# GitHub Spec Kit 1.5.1

Интеграция Codex с девятью навыками и PowerShell подготовлена 27 декабря 2026 года в отдельной папке и перенесена с сохранением существующей конституции. Команда инициализации для пустой папки:

    specify init CineCraft-speckit-151 --integration codex --integration-options="--skills" --script ps --non-interactive

После клонирования для работы над SPEC-001 задайте в PowerShell:

    $env:SPECIFY_FEATURE_DIRECTORY = 'specs/001-scene-roundtrip'
    ./.specify/scripts/powershell/check-prerequisites.ps1 -PathsOnly -Json

Вместо переменной можно локально создать .specify/feature.json с содержимым {"feature_directory":"specs/001-scene-roundtrip"}. Не добавляйте этот файл в Git. Проверка путей не проверяет готовность реализации.

Источник шаблонов и сценариев — дистрибутив specify-cli 1.5.1, https://github.com/github/spec-kit . LICENSE.spec-kit относится к материалам Spec Kit.
