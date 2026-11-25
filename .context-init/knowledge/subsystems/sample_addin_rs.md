---
directory: sample_addin_rs
source:
  kind: git
  blob_sha: e7196c5f823e164d667b940c2ca300e631a7a6eb
  commit_sha: 8129b1cf47bb9acd4e073e5cd10fbedc5db60645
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
