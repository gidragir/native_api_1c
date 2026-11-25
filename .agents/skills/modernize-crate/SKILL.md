---
name: modernize-crate
description: Use when migrating native_api_1c crates to Rust edition 2024, configuring workspace.package and workspace.dependencies, updating dependencies (syn, darling, chrono, trybuild, rstest), enabling clippy -D warnings, or updating CI workflows.
---

# Модернизация workspace (edition 2024, зависимости, clippy, CI)

Выполняй шаги строго по одному. **Один шаг = один коммит.** После каждого шага обязательна проверка:

```bash
rtk mise run lint && rtk mise run test && rtk mise run sample
```

## Порядок миграции

1. **Edition 2024:**
   - Запусти `rtk cargo fix --edition --workspace --all-targets`.
   - Переведи `edition = "2024"` во всех 4 `Cargo.toml` (`native_api_1c`, `native_api_1c_core`, `native_api_1c_macro`, `sample_addin_rs`), добавь `resolver = "2"` (или `"3"`) в корневой `Cargo.toml`.
   - Проверь `lint + test + sample` и закоммить.

2. **Workspace-наследование и MSRV:**
   - Вынеси общие поля (`edition`, `license`, `repository`, `rust-version`) в `[workspace.package]` корневого `Cargo.toml`, а общие зависимости — в `[workspace.dependencies]`.
   - Зафиксируй актуальный `rust-version` (MSRV).
   - **Внимание на `native_api_1c_core/Cargo.toml`:** зависимости `syn` и `quote` в `core` выглядят лишними — проверяй удаление через `cargo machete` / полную сборку workspace, не удаляй вслепую.

3. **Обновление proc-macro стека (`syn`, `quote`, `proc-macro2`, `darling`):**
   - Обнови версии в `native_api_1c_macro` (или `[workspace.dependencies]`).
   - Если изменился формат ошибок компиляции, пересобери `.stderr` через `rtk mise run trybuild:overwrite` и проверь дифф.

4. **Обновление `chrono`, `utf16_lit` и dev-зависимостей (`trybuild`, `rstest`):**
   - Замени устаревшие вызовы (например, `NaiveDateTime::from_timestamp_opt` в тестах `props.rs` на `DateTime::from_timestamp`).

5. **Строгий `clippy -D warnings`:**
   - Сначала устрани все существующие предупреждения (в т.ч. в `extern_functions/parse.rs`, `ffi/mod.rs`, `interface.rs`).
   - Только после чистого `cargo clippy` обнови задачу `lint` в `mise.toml`, добавив `-- -D warnings`.

6. **Обновление CI:**
   - Переведи `.github/workflows/*` на запуск через `mise run lint`, `mise run test`, `mise run sample`.
