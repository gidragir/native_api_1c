---
directory: native_api_1c_macro/tests
source:
  kind: git
  blob_sha: 48d918c9d3838092b55f072601d9b5345623a525
  commit_sha: cccd7a82af01affb8a3d2b4533bebaaf841ed833
generated_by:
  component: context-init
  role: llm
  model: local
freshness:
  total_entries: 15
  sampled_entries: 15
  unsampled_entries: 0
  pending_child_changes: 0
---

# Подсистема: Native Api 1c Macro Tests (L1)

Тесты для макросов, обеспечивающие корректную работу генератора кода для взаимодействия с API 1С.

> **Идентификатор:** `native_api_1c_macro_tests`
> **Теги:** 1c, rust, tests

## 📁 Точки входа и структура файлов

| Файл | Статус |
| :--- | :--- |
| `native_api_1c_macro/tests/extern_functions_runtime.rs` | Исходный код |
| `native_api_1c_macro/tests/interface/functions.rs` | Исходный код |
| `native_api_1c_macro/tests/interface/props.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/tests.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/blob_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/bool_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/date_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/defaults/blob_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/defaults/bool_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/out_params/blob_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/out_params/bool_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/out_params/float_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/out_params/int_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/out_params/str_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/props.rs` | Исходный код |

## 🧪 Запуск и тестирование
```bash
rtk cargo test -p native_api_1c_macro
```
