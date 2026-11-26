# 🗺 Карта архитектуры: native_api_1c (L0)

> **Стек:** Rust (Cargo) | **Обновлено:** 2026-11-26
> **Описание:** >Гайд по использованию на русском языке можно посмотреть

## 🚪 Точки входа (Root Entrypoints)
- `Cargo.toml`
- `mise.toml`

## ⚡️ Быстрые команды
```bash
# Сборка
rtk mise run build

# Тесты
rtk mise run test

# Линтер
rtk mise run lint

```

## 🧩 Каталог подсистем (L1)

| Подсистема | Роль / Назначение | Точки входа | L1 Карточка |
| :--- | :--- | :--- | :--- |
| **Документация** | Содержит документацию и спецификации для проекта native_api_1c. | `-` | [subsystems/docs.md](subsystems/docs.md) |
| **Native Api 1c** | Основной модуль проекта, содержащий основные функции и структуры для взаимодействия с платформой 1С. | `native_api_1c/Cargo.toml, native_api_1c/src/lib.rs` | [subsystems/native_api_1c.md](subsystems/native_api_1c.md) |
| **Native Api 1c Core** | Ядро библиотеки для работы с API 1С, предоставляющее основные структуры и интерфейсы для взаимодействия с платформой 1С. | `native_api_1c_core/Cargo.toml, native_api_1c_core/src/lib.rs` | [subsystems/native_api_1c_core.md](subsystems/native_api_1c_core.md) |
| **Native Api 1c Core Ffi** | Подсистема FFI для взаимодействия с API 1С, предоставляющая низкоуровневые интерфейсы для создания и уничтожения компонентов, а также обработку сообщений. | `native_api_1c_core/src/ffi/mod.rs` | [subsystems/native_api_1c_core_ffi.md](subsystems/native_api_1c_core_ffi.md) |
| **Native Api 1c Core Ffi Lang Extender** | Подсистема FFI для расширения языка 1С, предоставляющая базовые структуры для работы с расширениями языка. | `-` | [subsystems/native_api_1c_core_ffi_lang_extender.md](subsystems/native_api_1c_core_ffi_lang_extender.md) |
| **Native Api 1c Core Ffi Provided Types** | Подсистема FFI для предоставления типов данных, используемых в API 1С, такие как Tm, ReturnValue и другие. | `-` | [subsystems/native_api_1c_core_ffi_provided_types.md](subsystems/native_api_1c_core_ffi_provided_types.md) |
| **Native Api 1c Core Ffi Test Harness** | Подсистема FFI для тестирования, предоставляющая моки для работы с памятью и другими ресурсами. | `-` | [subsystems/native_api_1c_core_ffi_test_harness.md](subsystems/native_api_1c_core_ffi_test_harness.md) |
| **Native Api 1c Macro** | Макросы для генерации кода для взаимодействия с API 1С, позволяющие легко определять свойства и методы компонентов. | `native_api_1c_macro/Cargo.toml, native_api_1c_macro/src/extern_functions/mod.rs, native_api_1c_macro/src/lib.rs` | [subsystems/native_api_1c_macro.md](subsystems/native_api_1c_macro.md) |
| **Native Api 1c Macro Derive Addin** | Модуль для автоматического генерирования кода для взаимодействия с компонентами 1С. | `native_api_1c_macro/src/derive_addin/functions/collectors/mod.rs, native_api_1c_macro/src/derive_addin/functions/mod.rs, native_api_1c_macro/src/derive_addin/mod.rs, native_api_1c_macro/src/derive_addin/props/collectors/mod.rs, native_api_1c_macro/src/derive_addin/props/mod.rs` | [subsystems/native_api_1c_macro_derive_addin.md](subsystems/native_api_1c_macro_derive_addin.md) |
| **Native Api 1c Macro Tests** | Тесты для макросов, обеспечивающие корректную работу генератора кода для взаимодействия с API 1С. | `-` | [subsystems/native_api_1c_macro_tests.md](subsystems/native_api_1c_macro_tests.md) |
| **Sample Addin Rs** | Пример модуля для взаимодействия с платформой 1С, демонстрирующий использование API. | `sample_addin_rs/Cargo.toml, sample_addin_rs/src/lib.rs` | [subsystems/sample_addin_rs.md](subsystems/sample_addin_rs.md) |

## 📋 Инварианты и правила проекта
- Все внешние крейты и зависимости строго объявляются в Cargo.toml.
- Код должен проходить `rtk cargo clippy --all-targets` и `rtk cargo fmt --check` без ошибок.
- Использование `unsafe` запрещено без исчерпывающего комментария безопасности `// SAFETY:`.
- Публичные структуры и функции должны сопровождаться docstring (`///`).
