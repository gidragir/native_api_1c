---
directory: sample_addin_rs
source:
  kind: git
  blob_sha: 939ebb935cd8395e0e2bb3a179548f05e9e0fe59
  commit_sha: cccd7a82af01affb8a3d2b4533bebaaf841ed833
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

Пример модуля для взаимодействия с платформой 1С, демонстрирующий использование API.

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
