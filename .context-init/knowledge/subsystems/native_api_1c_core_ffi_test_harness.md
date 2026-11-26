---
directory: native_api_1c_core/src/ffi/test_harness.rs
source:
  kind: git
  blob_sha: 267fc33824ff9ab2951f734b7dbfa04fc9956fdf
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

# Подсистема: Native Api 1c Core Ffi Test Harness (L1)

Подсистема FFI для тестирования, предоставляющая моки для работы с памятью и другими ресурсами.

> **Идентификатор:** `native_api_1c_core_ffi_test_harness`
> **Теги:** 1c, ffi, rust, test

## 📁 Точки входа и структура файлов

| Файл | Статус |
| :--- | :--- |
| `native_api_1c_core/src/ffi/test_harness.rs` | Исходный код |

## 🔑 Ключевой контракт и экспорты
```text
pub(crate) struct MockMemoryManager
pub(crate) struct MockError
pub(crate) struct MockEvent
pub(crate) struct MockConnection
pub(crate) fn wstr_variant(memory: &MockMemoryManager, s: &str) -> TVariant
pub(crate) fn blob_variant(memory: &MockMemoryManager, data: &[u8], ) -> TVariant
pub(crate) fn free_variant(memory: &MockMemoryManager, variant: &mut TVariant)
pub(crate) fn free_wstr(memory: &MockMemoryManager, s: * const u16) -> String
pub(crate) struct TestAddIn
pub(crate) struct PanickingAddIn
```

## 🧪 Запуск и тестирование
```bash
rtk cargo test -p native_api_1c_core
```
