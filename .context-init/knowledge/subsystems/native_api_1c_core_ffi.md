---
directory: native_api_1c_core/src/ffi
source:
  kind: git
  blob_sha: af579e7f680360dae086694cf70e1dd7f5cf2189
  commit_sha: 25fa45cde6e547ae0cba83f7b7974b8307164401
generated_by:
  component: context-init
  role: llm
  model: local
freshness:
  total_entries: 8
  sampled_entries: 8
  unsampled_entries: 0
  pending_child_changes: 0
---

# Подсистема: Native Api 1c Core Ffi (L1)

Подсистема FFI для взаимодействия с API 1С, предоставляющая низкоуровневые интерфейсы для создания и уничтожения компонентов, а также обработку сообщений.

> **Идентификатор:** `native_api_1c_core_ffi`
> **Теги:** 1c, ffi, rust

## 📁 Точки входа и структура файлов

| Файл | Статус |
| :--- | :--- |
| `native_api_1c_core/src/ffi/connection.rs` | Исходный код |
| `native_api_1c_core/src/ffi/init_done.rs` | Исходный код |
| `native_api_1c_core/src/ffi/locale_base.rs` | Исходный код |
| `native_api_1c_core/src/ffi/memory_manager.rs` | Исходный код |
| `native_api_1c_core/src/ffi/mod.rs` | ⭐ Точка входа |
| `native_api_1c_core/src/ffi/panic.rs` | Исходный код |
| `native_api_1c_core/src/ffi/string_utils.rs` | Исходный код |
| `native_api_1c_core/src/ffi/user_lang_base.rs` | Исходный код |

## 🔑 Ключевой контракт и экспорты
```text
pub enum AttachType
pub unsafe fn create_component<T: AddInWrapper + 'static>(component: * mut * mut c_void, addin: T, ) -> c_long
pub unsafe fn destroy_component(component: * mut * mut c_void) -> c_long
pub enum MessageCode
pub(super) struct ConnectionVTable
pub struct Connection
pub struct InitDoneBaseVTable<T: AddInWrapper + 'static>
pub struct LocaleBaseVTable<T: AddInWrapper + 'static>
pub(super) struct MemoryManagerVTable
pub struct MemoryManager
```

## 🧪 Запуск и тестирование
```bash
rtk cargo test -p native_api_1c_core
```
