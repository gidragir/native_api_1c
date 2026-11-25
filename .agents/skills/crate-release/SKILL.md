---
name: crate-release
description: Use when bumping crate versions across the workspace, updating CHANGELOG.md, running cargo publish --dry-run, or tagging a release of native_api_1c.
---

# Релиз и согласованное версионирование крейтов

В workspace публикуются 3 крейта: `native_api_1c_core`, `native_api_1c_macro` и фасад `native_api_1c` (`sample_addin_rs` не публикуется).

## Правила версионирования (SemVer)

1. При любом изменении `native_api_1c_core` или `native_api_1c_macro` **обязательно повышай версию фасада `native_api_1c`**.
2. Для ломающих изменений публичного API повышай `minor` (пока версия `0.x.y`) или `major` (после `1.0.0`).
3. Синхронизируй версии в `Cargo.toml` зависимостей по `path` (если `native_api_1c/Cargo.toml` указывает версию `core`/`macro`).

## Чеклист релиза

1. Убедись, что ветка чистая и все проверки проходят:
   ```bash
   rtk mise run ship
   rtk mise run sample
   ```
2. Обнови `version` в соответствующих `Cargo.toml`.
3. Обнови `CHANGELOG.md` в корне репозитория в формате Keep a Changelog (если файла ещё нет — создай при первом релизе).
4. Проверь сборку пакетов в строгом порядке зависимостей:
   ```bash
   rtk cargo publish --dry-run -p native_api_1c_core
   rtk cargo publish --dry-run -p native_api_1c_macro
   rtk cargo publish --dry-run -p native_api_1c
   ```
   *(Учитывай `[patch.crates-io]` в корневом `Cargo.toml`: для проверки публикации зависимости должны разрешаться корректно.)*
5. Закоммить релиз (`chore(release): bump version to vX.Y.Z`) и поставь аннотированный тег `v<facade-version>`.

## Ограничение

Реальные `cargo publish` и `git push --tags` выполняй **только по явной просьбе пользователя**.
