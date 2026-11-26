---
directory: native_api_1c_macro
source:
  kind: git
  blob_sha: b4df2ec2417fc1ad5f1dde2ac0e16ce623b32dea
  commit_sha: bc50506da1c958af946110eba2d9edbd16bb1a16
generated_by:
  component: context-init
  role: llm
  model: local
freshness:
  total_entries: 5
  sampled_entries: 5
  unsampled_entries: 0
  pending_child_changes: 0
---

# Подсистема: Native Api 1c Macro (L1)

Макросы для генерации кода для взаимодействия с API 1С, позволяющие легко определять свойства и методы компонентов.

> **Идентификатор:** `native_api_1c_macro`
> **Теги:** 1c, macro, rust

## 📁 Точки входа и структура файлов

| Файл | Статус |
| :--- | :--- |
| `native_api_1c_macro/Cargo.toml` | ⭐ Точка входа |
| `native_api_1c_macro/README.md` | Исходный код |
| `native_api_1c_macro/src/extern_functions/mod.rs` | ⭐ Точка входа |
| `native_api_1c_macro/src/extern_functions/parse.rs` | Исходный код |
| `native_api_1c_macro/src/lib.rs` | ⭐ Точка входа |

## 🔑 Ключевой контракт и экспорты
```text
pub fn extern_functions(input: proc_macro :: TokenStream, ) -> proc_macro :: TokenStream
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
