---
directory: native_api_1c_core/src/ffi/lang_extender.rs
source:
  kind: git
  blob_sha: 72586aab764d140642a37b67a98788151c77ffa0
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

# Подсистема: Native Api 1c Core Ffi Lang Extender (L1)

Подсистема FFI для расширения языка 1С, предоставляющая базовые структуры для работы с расширениями языка.

> **Идентификатор:** `native_api_1c_core_ffi_lang_extender`
> **Теги:** 1c, ffi, lang_extender, rust

## 📁 Точки входа и структура файлов

| Файл | Статус |
| :--- | :--- |
| `native_api_1c_core/src/ffi/lang_extender.rs` | Исходный код |

## 🔑 Ключевой контракт и экспорты
```text
pub struct LanguageExtenderBaseVTable<T: AddInWrapper + 'static>
```

## 🧪 Запуск и тестирование
```bash
rtk cargo test -p native_api_1c_core
```
