---
name: ffi-core-changes
description: Use when modifying FFI bindings, vtables, Component layout, MemoryManager, Connection, string conversion, or provided_types in native_api_1c_core/src/ffi/.
---

# Правки FFI-слоя в native_api_1c_core

Слой `native_api_1c_core/src/ffi/` реализует бинарный интерфейс C++ Native API 1С:Предприятие. Любое нарушение раскладки или владения памятью приводит к UB внутри процесса 1С и не ловится юнит-тестами Rust.

## Жёсткие инварианты

1. **Раскладка `Component<T>` (`native_api_1c_core/src/ffi/mod.rs`):**
   - `#[repr(C)] struct Component<T>` хранит 4 `Box<*VTable<T>>` в строгом порядке: `offset::INIT_DONE = 0`, `LANG_EXTENDER = 1`, `LOCALE = 2`, `USER_LANG = 3`.
   - `This<OFFSET, T>::get_component` вычисляет указатель через `sub(OFFSET * size_of::<usize>())`.
   - `ComponentWrapper` внутри `destroy_component` обязан точно повторять первые 4 `vptr` и поле `destroy`.
2. **Порядок и сигнатуры vtable:**
   - Таблицы в `init_done.rs`, `lang_extender.rs`, `locale_base.rs`, `user_lang_base.rs`, `memory_manager.rs`, `connection.rs` должны 1-в-1 соответствовать C++-заголовкам 1С (`ComponentBase.h`, `AddInDefBase.h`, `IMemoryManager.h`).
   - Документация 1С Native API: <https://its.1c.ru/db/metod8dev/content/3221/hdoc>.
3. **ABI и паники:**
   - Методы vtable: `extern "system"`; экспортируемые функции компоненты: `extern "C"`.
   - Паника не должна пересекать границу FFI.
4. **Строки и память:**
   - Строки на границе 1С — только UTF-16 с нулевым терминатором (`string_utils.rs`).
   - Буферы, передаваемые во владение 1С, выделяются только через `MemoryManager` (`memory_manager.rs`), а не стандартным аллокатором Rust.
5. **Безопасность:** каждый новый `unsafe`-блок и `unsafe fn` сопровождается комментарием `// SAFETY: ...`.

## Проверка

1. Автоматическая проверка (обязательный минимум):
   ```bash
   rtk mise run lint
   rtk mise run test
   rtk mise run sample
   ```
2. **Ограничение:** реальные FFI-вызовы без информационной базы 1С не тестируются (OneScript отличается по поведению). Не заявляй, что FFI-поведение проверено в 1С.
3. После автоматических проверок сформулируй для пользователя пошаговый ручной сценарий проверки изменённого метода/типа в файловой базе 1С (сборка `sample_addin_rs`, подключение через `ПодключитьВнешнююКомпоненту`, вызов из BSL).
