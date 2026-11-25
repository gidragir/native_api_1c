---
name: macro-trybuild-tests
description: Use when writing or updating compile-time trybuild tests, regenerating .stderr snapshots, or adding rstest interface tests in native_api_1c_macro.
---

# Тесты макроса: trybuild и interface

Тесты расположены только в `native_api_1c_macro/tests/` и делятся на компиляционные (`trybuild`) и модульные (`interface`).

## Структура тестов

- `native_api_1c_macro/tests/trybuild/tests.rs` — точка входа `trybuild` (`trybuild_props`, `trybuild_functions`).
- `native_api_1c_macro/tests/trybuild/to_build/` — тестовые крейты:
  - `props.rs` — свойства;
  - `functions/*.rs` — базовые аргументы и возвраты;
  - `functions/result/*.rs` — возврат `Result<T, ()>`;
  - `functions/out_params/*.rs` — `out`-параметры;
  - `functions/defaults/*.rs` — значения по умолчанию (включая `compile_fail` с `.stderr`, например `date_type.rs`, `blob_type.rs`).
- `native_api_1c_macro/tests/interface/props.rs` и `functions.rs` — поведенческие тесты `AddInWrapper` на `rstest`.

## Правила работы

1. **TDD:** сначала добавь падающий `trybuild` или `rstest` кейс, убедись в ожидаемом отказе, затем меняй код макроса.
2. **Pass vs Compile-fail:** корректный код регистрируй через `t.pass("...")`, запрещённые комбинации атрибутов/типов — через `t.compile_fail("...")`.
3. **Обновление `.stderr`:**
   - Запусти `rtk mise run trybuild:overwrite`.
   - **Обязательно** проверь `rtk git diff` по файлам `*.stderr`: сообщения `rustc` меняются между версиями компилятора, в диффе должны быть только ожидаемые ошибки.
4. **Шаблон фикстуры `rstest` в `interface/`:**
   - Структура с `#[derive(AddIn)]` обязана содержать поле подключения:
     ```rust
     #[add_in_con]
     connection: Arc<Option<&'static Connection>>,
     ```
   - Проверяй методы `AddInWrapper` (`find_prop`, `get_prop_val`, `call_as_func`, `call_as_proc`, `get_param_def_value` и т.д.) параметризованными кейсами `#[rstest]`.

## Проверка

```bash
rtk mise run test:macro
```
