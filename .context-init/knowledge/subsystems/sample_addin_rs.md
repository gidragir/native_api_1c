---
directory: sample_addin_rs
source:
  kind: git
  blob_sha: e7196c5f823e164d667b940c2ca300e631a7a6eb
  commit_sha: 62ecb200a2c85f7ffc2b853a238b49633091491f
generated_by:
  component: context-init
  role: llm
  model: local
freshness:
  total_entries: 2
  sampled_entries: 2
  unsampled_entries: 0
  pending_child_changes: 0
---

# Подсистема: Sample Addin Rs (L1)

Пример реализации компонента 1С на языке Rust.

> **Идентификатор:** `sample_addin_rs`
> **Теги:** Rust (Cargo), sample_addin_rs

## 📁 Точки входа и структура файлов

| Файл | Статус |
| :--- | :--- |
| `sample_addin_rs/Cargo.toml` | ⭐ Точка входа |
| `sample_addin_rs/src/lib.rs` | ⭐ Точка входа |

## 🔑 Ключевой контракт и экспорты
```text
pub struct SampleAddIn
```

## 🧪 Запуск и тестирование
```bash
rtk cargo test -p sample_addin_rs
```
