---
directory: native_api_1c_core/src/ffi/provided_types.rs
source:
  kind: git
  blob_sha: 8a019ebf4e910313c1df40bd4413b624a1d3e71b
  commit_sha: cccd7a82af01affb8a3d2b4533bebaaf841ed833
generated_by:
  component: context-init
  role: llm
  model: local
freshness:
  total_entries: 1
  sampled_entries: 1
  unsampled_entries: 0
  pending_child_changes: 0
---

# Подсистема: Native Api 1c Core Ffi Provided Types (L1)

Подсистема FFI для предоставления типов данных, используемых в API 1С, такие как Tm, ReturnValue и другие.

> **Идентификатор:** `native_api_1c_core_ffi_provided_types`
> **Теги:** 1c, ffi, rust, types

## 📁 Точки входа и структура файлов

| Файл | Статус |
| :--- | :--- |
| `native_api_1c_core/src/ffi/provided_types.rs` | Исходный код |

## 🔑 Ключевой контракт и экспорты
```text
pub struct Tm
pub struct ReturnValue<'a>
pub enum VariantType
pub struct RawVariantType
pub struct DataStr
pub struct DataBlob
pub struct TVariant
```

## 🧪 Запуск и тестирование
```bash
rtk cargo test -p native_api_1c_core
```
