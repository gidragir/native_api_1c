---
directory: native_api_1c_core/src/ffi/lang_extender.rs
source:
  kind: git
  blob_sha: 70847cbf532bbc82661c019369a7deb26664ac89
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
