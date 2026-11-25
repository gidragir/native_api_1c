---
directory: native_api_1c_macro
source:
  kind: git
  blob_sha: 8c82f8f86603520a3f360d7602f2dc3296dc957e
  commit_sha: 8129b1cf47bb9acd4e073e5cd10fbedc5db60645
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

# Подсистема: Native Api 1c Macro (L1)

Макросы для автоматизации процесса создания и взаимодействия с компонентами 1С.

> **Идентификатор:** `native_api_1c_macro`
> **Теги:** Rust (Cargo), native_api_1c_macro

## 📁 Точки входа и структура файлов

| Файл | Статус |
| :--- | :--- |
| `native_api_1c_macro/Cargo.toml` | ⭐ Точка входа |
| `native_api_1c_macro/README.md` | Исходный код |
| `native_api_1c_macro/src/extern_functions/mod.rs` | ⭐ Точка входа |
| `native_api_1c_macro/src/extern_functions/parse.rs` | Исходный код |
| `native_api_1c_macro/src/lib.rs` | ⭐ Точка входа |
| `native_api_1c_macro/tests/interface/functions.rs` | Исходный код |
| `native_api_1c_macro/tests/interface/props.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/tests.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/blob_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/out_params/blob_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/out_params/bool_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/out_params/float_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/out_params/int_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/functions/out_params/str_type.rs` | Исходный код |
| `native_api_1c_macro/tests/trybuild/to_build/props.rs` | Исходный код |

## 🔑 Ключевой контракт и экспорты
```text
pub fn extern_functions(input: proc_macro :: TokenStream) -> proc_macro :: TokenStream
pub fn derive(input: proc_macro :: TokenStream) -> proc_macro :: TokenStream
pub struct MyAddIn
pub some_prop: i32, /// Property, readable from 1C but not writable #[add_in_prop(...)] pub protected_prop: i32, /// Function, taking one or two arguments and returning a result /// In 1C it can be called as: /// ```bsl /// ComponentObject.MyFunction(10, 15); // 2nd argument =...
pub my_function: fn(...) -> Result<i32, ()>, /// Function, taking no arguments and returning nothing #[add_in_func(name = "MyProcedure", name_ru = "МояПроцедура")] #[returns(ty = Str)] pub my_procedure: fn(&mut Self) -> String, /// Private field, not visible from 1...
pub struct ExternAddInsDesc
pub struct ExternAddInComponentDesc
```

## 🧪 Запуск и тестирование
```bash
rtk cargo test -p native_api_1c_macro
```
