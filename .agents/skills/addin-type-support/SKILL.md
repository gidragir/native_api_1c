---
name: addin-type-support
description: Use when adding a new 1C type or modifying an existing type mapping for AddIn arguments, return values, default values, out-parameters, or properties across core, macro, tests, and docs.
---

# Добавление или изменение типа 1С

Маппинг типов распределён между `native_api_1c_core` и `native_api_1c_macro` и **задублирован** в двух перечислениях макроса. Проходи чеклист сверху вниз, ничего не пропуская.

## Чеклист изменений

1. **Ядро (`native_api_1c_core`):**
   - `native_api_1c_core/src/interface.rs`: добавить вариант в `enum ParamValue`, метод-сеттер (`set_<type>`) и ветку в `PartialEq for ParamValue`.
   - `native_api_1c_core/src/ffi/provided_types.rs`: реализовать конвертацию `TVariant ↔ ParamValue` (включая выделение памяти через `MemoryManager`, если тип ссылочный/буферный).
   - `native_api_1c_core/src/ffi/lang_extender.rs`: проверить передачу `ParamValue` при вызове `call_as_func` / `call_as_proc` / `get_param_def_value` / `get_prop_val` / `set_prop_val` и обновить при необходимости.

2. **Константы и парсеры макроса (`native_api_1c_macro`):**
   - `native_api_1c_macro/src/derive_addin/constants.rs`: объявить константу `<TYPE>_TYPE` и добавить её в `ALL_ARG_TYPES` и/или `ALL_RETURN_TYPES`.
   - `native_api_1c_macro/src/derive_addin/parsers.rs`: обновить `enum ParamType`, `TryFrom<&str>` и `ToTokens`.
   - `native_api_1c_macro/src/derive_addin/functions/mod.rs`: **синхронно** обновить `enum FuncParamType`, `TryFrom<&str>` и `ToTokens` (это дубль `ParamType`).

3. **Генерация кода макроса (`native_api_1c_macro`):**
   - `native_api_1c_macro/src/derive_addin/functions/parse.rs`: проверить разбор `#[arg]` (в т.ч. `default` и `out_param`) и `#[returns]`.
   - `native_api_1c_macro/src/derive_addin/functions/generate.rs`: проверить извлечение аргументов из `ParamValues` и упаковку возвращаемого значения.
   - `native_api_1c_macro/src/derive_addin/functions/collectors/get_param_def_value.rs`: добавить поддержку значения по умолчанию (либо явную ошибку компиляции, если `default` не поддерживается).
   - `native_api_1c_macro/src/derive_addin/utils.rs`: обновить вспомогательные функции маппинга типов, если они используются для нового типа.

4. **Тесты и документация:**
   - Добавить `trybuild`-кейсы в `native_api_1c_macro/tests/trybuild/to_build/functions/` (обычный вызов, `result/`, `out_params/`, `defaults/`) и, если тип поддерживается для свойств, в `props.rs`.
   - Зарегистрировать все новые `.rs` файлы в `native_api_1c_macro/tests/trybuild/tests.rs` (`t.pass` или `t.compile_fail`). Для `compile_fail` сгенерировать и проревьюить `.stderr` (см. скилл `macro-trybuild-tests`).
   - Добавить тест в `native_api_1c_macro/tests/interface/functions.rs` (и `props.rs`, если применимо).
   - Обновить таблицы типов аргументов, возвращаемых значений и свойств в `README.md`.

## Проверка

```bash
rtk mise run test:macro
rtk mise run sample
rtk mise run lint
```
