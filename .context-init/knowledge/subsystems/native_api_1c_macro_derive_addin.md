---
directory: native_api_1c_macro/src/derive_addin
source:
  kind: git
  blob_sha: 0ce5a01473cef1af5311fc368ef6d66303d9915f
  commit_sha: 8060584985d0e39cce2197a128b4d353399fff20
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

# Подсистема: Native Api 1c Macro Derive Addin (L1)

Модуль для автоматического генерирования кода для взаимодействия с компонентами 1С.

> **Идентификатор:** `native_api_1c_macro_derive_addin`
> **Теги:** Rust (Cargo), native_api_1c_macro_derive_addin

## 📁 Точки входа и структура файлов

| Файл | Статус |
| :--- | :--- |
| `native_api_1c_macro/src/derive_addin/functions/collectors/call_as_func.rs` | Исходный код |
| `native_api_1c_macro/src/derive_addin/functions/collectors/get_method_name.rs` | Исходный код |
| `native_api_1c_macro/src/derive_addin/functions/collectors/get_param_def_value.rs` | Исходный код |
| `native_api_1c_macro/src/derive_addin/functions/collectors/mod.rs` | ⭐ Точка входа |
| `native_api_1c_macro/src/derive_addin/functions/generate.rs` | Исходный код |
| `native_api_1c_macro/src/derive_addin/functions/mod.rs` | ⭐ Точка входа |
| `native_api_1c_macro/src/derive_addin/functions/parse.rs` | Исходный код |
| `native_api_1c_macro/src/derive_addin/mod.rs` | ⭐ Точка входа |
| `native_api_1c_macro/src/derive_addin/parsers.rs` | Исходный код |
| `native_api_1c_macro/src/derive_addin/props/collectors/get_prop_val.rs` | Исходный код |
| `native_api_1c_macro/src/derive_addin/props/collectors/mod.rs` | ⭐ Точка входа |
| `native_api_1c_macro/src/derive_addin/props/collectors/set_prop_val.rs` | Исходный код |
| `native_api_1c_macro/src/derive_addin/props/mod.rs` | ⭐ Точка входа |
| `native_api_1c_macro/src/derive_addin/props/parse.rs` | Исходный код |
| `native_api_1c_macro/src/derive_addin/utils.rs` | Исходный код |

## 🔑 Ключевой контракт и экспорты
```text
pub fn derive(input: proc_macro :: TokenStream) -> proc_macro :: TokenStream
```

## 🧪 Запуск и тестирование
```bash
rtk cargo test -p native_api_1c_macro
```
