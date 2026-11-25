---
directory: native_api_1c_core
source:
  kind: git
  blob_sha: 6d17140bfc2cb8db5a850856a1188b391c2344bb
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

# Подсистема: Native Api 1c Core (L1)

Ядро API для взаимодействия с платформой 1С, предоставляющее низкоуровневые функции и структуры.

> **Идентификатор:** `native_api_1c_core`
> **Теги:** Rust (Cargo), native_api_1c_core

## 📁 Точки входа и структура файлов

| Файл | Статус |
| :--- | :--- |
| `native_api_1c_core/Cargo.toml` | ⭐ Точка входа |
| `native_api_1c_core/README.md` | Исходный код |
| `native_api_1c_core/rustfmt.toml` | Исходный код |
| `native_api_1c_core/src/ffi/connection.rs` | Исходный код |
| `native_api_1c_core/src/ffi/init_base.rs` | Исходный код |
| `native_api_1c_core/src/ffi/init_done.rs` | Исходный код |
| `native_api_1c_core/src/ffi/lang_extender.rs` | Исходный код |
| `native_api_1c_core/src/ffi/locale_base.rs` | Исходный код |
| `native_api_1c_core/src/ffi/memory_manager.rs` | Исходный код |
| `native_api_1c_core/src/ffi/mod.rs` | ⭐ Точка входа |
| `native_api_1c_core/src/ffi/provided_types.rs` | Исходный код |
| `native_api_1c_core/src/ffi/string_utils.rs` | Исходный код |
| `native_api_1c_core/src/ffi/user_lang_base.rs` | Исходный код |
| `native_api_1c_core/src/interface.rs` | Исходный код |
| `native_api_1c_core/src/lib.rs` | ⭐ Точка входа |

## 🔑 Ключевой контракт и экспорты
```text
pub enum AttachType
pub unsafe fn create_component<T: AddInWrapper>(component: * mut * mut c_void, addin: T, ) -> c_long
pub unsafe fn destroy_component(component: * mut * mut c_void) -> c_long
pub enum MessageCode
pub struct Connection
pub fn add_error(&self, code: MessageCode, source: &str, description: &str, ) -> bool
pub fn external_event(&self, caller: &str, name: &str, data: &str) -> bool
pub fn set_event_buffer_depth(&self, depth: c_long) -> bool
pub fn get_event_buffer_depth(&self) -> c_long
pub struct InitDoneBaseVTable<T: AddInWrapper>
pub struct LanguageExtenderBaseVTable<T: AddInWrapper>
pub struct LocaleBaseVTable<T: AddInWrapper>
pub struct MemoryManager
pub struct AllocationError
pub fn alloc_blob(&self, size: usize, ) -> Result<NonNull<u8>, AllocationError>
pub fn alloc_str(&self, size: usize, ) -> Result<NonNull<u16>, AllocationError>
pub fn free_memory(&self, ptr: &mut * mut c_void)
pub struct Tm
pub struct ReturnValue<'a>
pub fn new(mem: &'a MemoryManager, variant: &'a mut TVariant, result: &'a mut bool, ) -> Self
pub fn set_empty(self)
pub fn set_i32(self, val: i32)
pub fn set_bool(self, val: bool)
pub fn set_f64(self, val: f64)
pub fn set_date(self, val: Tm)
pub fn set_str(self, val: &[u16])
pub fn set_blob(self, val: &[u8])
pub enum VariantType
pub struct DataStr
pub struct DataBlob
```

## 🧪 Запуск и тестирование
```bash
rtk cargo test -p native_api_1c_core
```
