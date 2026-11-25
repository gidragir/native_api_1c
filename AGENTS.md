# AGENTS.md

## 1. Проект

`native_api_1c` — Rust-библиотека для разработки внешних компонент 1С:Предприятие по технологии Native API. Самостоятельный форк `Sebekerga/native_api_1c`; синхронизация с upstream не ведётся.

## 2. Курс проекта

- **Модернизация Rust:** переход на edition 2024, фиксация актуального MSRV в `[workspace.package]`, обновление `syn`, `darling`, `chrono`, `trybuild`, `rstest` и устранение clippy-предупреждений.
- **Развитие 1С Native API:** расширение поддерживаемых типов данных, свойств, методов и возможностей новых версий платформы 1С.
- **Правило совместимости:** правки «ради совместимости с upstream» запрещены. Ломающие изменения публичного API допустимы при согласованном повышении версии (см. скилл `crate-release`).

## 3. Карта крейтов

Workspace (edition 2021, `[patch.crates-io]` на локальные пути):

```text
native_api_1c/
├── native_api_1c/         # Фасад (0.10.7): реэкспорт core и macro (feature `macro` по умолчанию)
├── native_api_1c_core/    # Ядро (0.9.4): AddInWrapper, ParamValue, FFI vtable и MemoryManager
├── native_api_1c_macro/   # Proc-macro (0.10.5): #[derive(AddIn)], extern_functions!
└── sample_addin_rs/       # Пример cdylib-компоненты
```

Сгенерированный макросом код ссылается на абсолютные пути `native_api_1c::native_api_1c_core::...` и `utf16_lit::utf16_null!`. Потребитель обязан зависеть от фасада `native_api_1c` и `utf16_lit`.

## 4. Как устроен derive-макрос

Конвейер `#[derive(AddIn)]`:
1. **Parse:** `native_api_1c_macro/src/derive_addin/props/parse.rs` и `functions/parse.rs` разбирают поля с атрибутами `#[add_in_con]`, `#[add_in_prop]`, `#[add_in_func]`, `#[arg]`, `#[returns]`.
2. **Collectors:** `*/collectors/*.rs` — отдельный коллектор на каждый метод `AddInWrapper`, собирается через `FromIterator` + `.release()`.
3. **Generate:** `native_api_1c_macro/src/derive_addin/mod.rs::build_impl_block` объединяет фрагменты в `impl AddInWrapper`.

**Маппинг типов** задан в `constants.rs` (`Bool`, `Int`, `Float`, `Str`, `Date`, `Blob`, `None`) и **задублирован** в `parsers.rs::ParamType` и `functions/mod.rs::FuncParamType` (`TryFrom` + `ToTokens`). При изменении типов обновлять оба перечисления.

`extern_functions!` (`native_api_1c_macro/src/extern_functions/mod.rs`) генерирует FFI-экспорты `GetClassObject`, `DestroyObject`, `GetAttachType`, `GetClassNames` (до 50 компонентов, алиасы `0-9A-Ta-t`).

## 5. Инварианты FFI

- **Раскладка памяти `Component<T>`:** в `native_api_1c_core/src/ffi/mod.rs` структура `#[repr(C)] Component<T>` хранит 4 vtable-указателя в фиксированном порядке (`offset::INIT_DONE = 0`, `LANG_EXTENDER = 1`, `LOCALE = 2`, `USER_LANG = 3`). `This<OFFSET, T>::get_component` вычисляет адрес по смещению `OFFSET * size_of::<usize>()`. В `destroy_component` структура `ComponentWrapper` обязана повторять первые 4 `vptr` и поле `destroy`.
- **Порядок методов vtable:** таблицы методов в `init_done.rs`, `lang_extender.rs`, `locale_base.rs`, `user_lang_base.rs`, `memory_manager.rs`, `connection.rs` должны строго совпадать с C++-заголовками 1С (`ComponentBase.h`, `AddInDefBase.h`, `IMemoryManager.h`).
- **Строки:** на границе FFI — только UTF-16 с нулевым терминатором (`string_utils.rs`).
- **Память:** буферы, передаваемые во владение 1С (строки, blob), выделяются только через `MemoryManager`.
- **ABI и паники:** vtable-методы используют `extern "system"`, экспорты DLL/SO — `extern "C"`. Паника не должна пересекать границу FFI.
- **Документирование `unsafe`:** каждый новый `unsafe`-блок или `unsafe fn` сопровождается комментарием `// SAFETY: ...`.

## 6. Команды

Запуск через `mise` (в шелле с префиксом `rtk`):

| Команда | Назначение |
|---|---|
| `rtk mise run build` | Сборка всех крейтов workspace |
| `rtk mise run test` | Запуск всех тестов workspace |
| `rtk mise run test:macro` | Тесты процедурного макроса |
| `rtk mise run trybuild:overwrite` | Перезапись эталонных `.stderr` для `trybuild` |
| `rtk mise run fmt` | Форматирование всего workspace |
| `rtk mise run lint` | Проверка `cargo fmt --check` и `cargo clippy` |
| `rtk mise run sample` | Release-сборка `sample_addin_rs` (`cdylib`) |
| `rtk mise run ship` | Финальная проверка: `lint` + `test` + `context-init update` |

## 7. Тесты

Тесты сосредоточены в `native_api_1c_macro`:
- `tests/trybuild/tests.rs` — компиляционные `pass`/`compile_fail` кейсы в `tests/trybuild/to_build/`.
- `tests/interface/props.rs` и `functions.rs` — модульные тесты сгенерированного `AddInWrapper` на `rstest` (фикстура `TestAddIn`).

Реальные FFI-вызовы в `native_api_1c_core` без информационной базы 1С не тестируются (поведение OneScript отличается от 1С). При правках в `core` обязательный минимум проверки — `rtk mise run lint test sample`.

## 8. Скиллы проекта

| Скилл | Когда использовать | Файл |
|---|---|---|
| `addin-type-support` | Добавление или изменение типа аргумента, возврата или свойства | [.agents/skills/addin-type-support/SKILL.md](.agents/skills/addin-type-support/SKILL.md) |
| `macro-trybuild-tests` | Написание `trybuild`/interface-тестов и обновление `.stderr` | [.agents/skills/macro-trybuild-tests/SKILL.md](.agents/skills/macro-trybuild-tests/SKILL.md) |
| `ffi-core-changes` | Правки FFI, vtable, `MemoryManager` и `provided_types` в `core` | [.agents/skills/ffi-core-changes/SKILL.md](.agents/skills/ffi-core-changes/SKILL.md) |
| `modernize-crate` | Миграция на edition 2024, обновление зависимостей, clippy/CI | [.agents/skills/modernize-crate/SKILL.md](.agents/skills/modernize-crate/SKILL.md) |
| `crate-release` | Согласованный bump версий, `CHANGELOG.md`, `publish --dry-run` | [.agents/skills/crate-release/SKILL.md](.agents/skills/crate-release/SKILL.md) |

## 9. Процесс

- **Навигация по коду:** перед чтением исходников длиннее 50 строк выполнять `rtk context-init search <query>` или `rtk context-init pack <subsystem_id> --compress`.
- **Коммиты:** Conventional Commits на английском одной строкой (`<type>(<scope>): <subject>`). Допустимые scope: `core`, `macro`, `facade`, `sample`, `tooling`, `agents`, `docs`.
- **Перед коммитом:** выполнить `rtk mise run ship`.
- **Версии крейтов:** обновлять по чеклисту `crate-release`.

## 🗺 Архитектурная карта и навигация (OpenViking L0-L2)

Проект `native_api_1c` описан трехуровневой базой знаний context-init (L0-L2), которая лежит в `.context-init/knowledge/` и коммитится вместе с кодом. Людям можно читать её напрямую; агентам — предпочитать MCP/`pack` ниже: это компактнее и учитывает бюджет токенов. После структурных изменений запустите `context-init update` и закоммитьте изменения базы в том же PR.

### ⚡ MCP-First Protocol (context-init)

Во все вызовы передавайте `"path": "<repo_root>"`.

1. `context_get_subsystems` — карта подсистем проекта (L0).
2. `context_get_subsystem(subsystem_id)` — компактная L1-карточка подсистемы.
3. `context_pack(subsystem_id, mode="toc")` — символы со строками; `context_pack(subsystem_id, compress=true)` — AST-сжатый код (`style="compact"` по умолчанию).
4. `context_pack(subsystem_id, files=["<file>"], compress=false)` — точный код нужных файлов.
5. `context_check` — проверка архитектурного дрейфа перед сдачей задачи.

Ответ с `truncated: true` — повторите вызов с `cursor` из футера или сузьте `files`.

Без доступа к MCP (субагенты, скрипты): `rtk context-init pack <subsystem_id> --compress --max-lines 200` (`--toc`, `--files <f> --no-compress`, `--cursor "cur_..."`) и `rtk context-init check --compact`.

### 📦 Доступные подсистемы:
- `docs` (Документация) — Содержит документацию и спецификации для проекта native_api_1c.
- `native_api_1c` (Native Api 1c) — Основной модуль проекта, содержащий основные функции и структуры для взаимодействия с платформой 1С.
- `native_api_1c_core` (Native Api 1c Core) — Ядро API для взаимодействия с платформой 1С, предоставляющее низкоуровневые функции и структуры.
- `native_api_1c_macro` (Native Api 1c Macro) — Макросы для автоматизации процесса создания и взаимодействия с компонентами 1С.
- `native_api_1c_macro_derive_addin` (Native Api 1c Macro Derive Addin) — Модуль для автоматического генерирования кода для взаимодействия с компонентами 1С.
- `sample_addin_rs` (Sample Addin Rs) — Пример модуля для взаимодействия с платформой 1С, демонстрирующий использование API.
