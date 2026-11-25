# ADR 0001: Начальная архитектура и топология native_api_1c

- **Статус:** Принято
- **Дата:** 2026-11-25
- **Стек:** Rust (Cargo)

## Контекст
Инициализация кодовой базы `native_api_1c`. Для обеспечения надежной автономной навигации ИИ-ассистентов зафиксирована трехуровневая модель контекста (OpenViking L0-L2).

## Архитектурные границы подсистем
- **Docs** (`docs`): Модуль и компоненты директории `docs` (2 файлов)
- **Native Api 1c** (`native_api_1c`): Подсистема `native_api_1c` с ключевыми точками входа: native_api_1c/Cargo.toml, native_api_1c/src/lib.rs
- **Native Api 1c Core** (`native_api_1c_core`): Подсистема `native_api_1c_core` с ключевыми точками входа: native_api_1c_core/Cargo.toml, native_api_1c_core/src/ffi/mod.rs, native_api_1c_core/src/lib.rs
- **Native Api 1c Macro** (`native_api_1c_macro`): Подсистема `native_api_1c_macro` с ключевыми точками входа: native_api_1c_macro/Cargo.toml, native_api_1c_macro/src/extern_functions/mod.rs, native_api_1c_macro/src/lib.rs
- **Native Api 1c Macro Derive Addin** (`native_api_1c_macro_derive_addin`): Подсистема `native_api_1c_macro/src/derive_addin` с ключевыми точками входа: native_api_1c_macro/src/derive_addin/functions/collectors/mod.rs, native_api_1c_macro/src/derive_addin/functions/mod.rs, native_api_1c_macro/src/derive_addin/mod.rs, native_api_1c_macro/src/derive_addin/props/collectors/mod.rs, native_api_1c_macro/src/derive_addin/props/mod.rs
- **Sample Addin Rs** (`sample_addin_rs`): Подсистема `sample_addin_rs` с ключевыми точками входа: sample_addin_rs/Cargo.toml, sample_addin_rs/src/lib.rs


## Решение
1. `L0_index.json` и `L0_index.md` служат единой точкой входа (Mental Map) с минимальным потреблением токенов.
2. Каждая подсистема изолирована в карточке L1 (`subsystems/*.md`) с перечислением точек входа и сигнатур.
3. Справочник команд L2 (`cli/commands.md`) фиксирует фактические команды сборки и верификации.

## Последствия
- Устраняется необходимость рекурсивного сканирования всего репозитория при каждом промпте.
- Агенты обращаются к точечным карточкам L1 по мере необходимости.
