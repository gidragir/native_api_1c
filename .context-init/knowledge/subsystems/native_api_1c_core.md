---
directory: native_api_1c_core
source:
  kind: git
  blob_sha: b5e8b9fe4a55b5423d6cb95e853b8c612eb85126
  commit_sha: cccd7a82af01affb8a3d2b4533bebaaf841ed833
generated_by:
  component: context-init
  role: llm
  model: local
freshness:
  total_entries: 4
  sampled_entries: 4
  unsampled_entries: 0
  pending_child_changes: 0
---

# Подсистема: Native Api 1c Core (L1)

Ядро библиотеки для работы с API 1С, предоставляющее основные структуры и интерфейсы для взаимодействия с платформой 1С.

> **Идентификатор:** `native_api_1c_core`
> **Теги:** 1c, api, rust

## 📁 Точки входа и структура файлов

| Файл | Статус |
| :--- | :--- |
| `native_api_1c_core/Cargo.toml` | ⭐ Точка входа |
| `native_api_1c_core/README.md` | Исходный код |
| `native_api_1c_core/src/interface.rs` | Исходный код |
| `native_api_1c_core/src/lib.rs` | ⭐ Точка входа |

## 🔑 Ключевой контракт и экспорты
```text
pub enum ParamValue
pub struct ParamValues
pub type AddInWrapperResult<T> = Result<T,()>
pub trait AddInWrapper
```

## 🧪 Запуск и тестирование
```bash
rtk cargo test -p native_api_1c_core
```
