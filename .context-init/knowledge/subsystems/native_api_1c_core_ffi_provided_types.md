---
directory: native_api_1c_core/src/ffi/provided_types.rs
source:
  kind: git
  blob_sha: e0e86b7cded0b023fc5b92a00368201a9d645d82
  commit_sha: 25fa45cde6e547ae0cba83f7b7974b8307164401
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
