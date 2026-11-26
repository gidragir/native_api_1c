# AGENTS.md

## 1. Проект

`native_api_1c` — Rust-библиотека для разработки внешних компонент 1С:Предприятие по технологии Native API. Самостоятельный форк `Sebekerga/native_api_1c`; синхронизация с upstream не ведётся.

## 2. Курс проекта

- **Модернизация Rust:** workspace переведён на edition 2024 и `resolver = "3"`, MSRV 1.88 зафиксирован в `[workspace.package]`. Новые изменения сохраняют чистый `clippy -D warnings`; зависимости обновляются в `[workspace.dependencies]`.
- **Безопасность FFI:** устранение неопределённого поведения на границе FFI и проверка `core` тестами с моками и под Miri.
- **Развитие 1С Native API:** расширение поддерживаемых типов данных, свойств, методов и возможностей новых версий платформы 1С.
- **Правило совместимости:** правки «ради совместимости с upstream» запрещены. Ломающие изменения публичного API допустимы при согласованном повышении версии (см. скилл `crate-release`).

## 3. Карта крейтов

Workspace (edition 2024, `resolver = "3"`, MSRV 1.88, `[patch.crates-io]` на локальные пути). Общие поля пакетов, зависимости и линты наследуются из корневого `Cargo.toml` (`[workspace.package]`, `[workspace.dependencies]`, `[workspace.lints]`); `Cargo.lock` не коммитится.

```text
native_api_1c/
├── native_api_1c/         # Фасад (0.11.0): реэкспорт core и macro (feature `macro` по умолчанию)
├── native_api_1c_core/    # Ядро (0.10.0): AddInWrapper, ParamValue, FFI vtable и MemoryManager
├── native_api_1c_macro/   # Proc-macro (0.11.0): #[derive(AddIn)], extern_functions!
└── sample_addin_rs/       # Пример cdylib-компоненты (publish = false)
```

Сгенерированный макросом код ссылается на абсолютные пути `native_api_1c::native_api_1c_core::...` и `utf16_lit::utf16_null!`. Потребитель обязан зависеть от фасада `native_api_1c` и `utf16_lit`. С `default-features = false` фасад не подключает `native_api_1c_macro`.

## 4. Как устроен derive-макрос

Конвейер `#[derive(AddIn)]`:
1. **Parse:** `native_api_1c_macro/src/derive_addin/props/parse.rs` и `functions/parse.rs` разбирают поля с атрибутами `#[add_in_con]`, `#[add_in_prop]`, `#[add_in_func]`, `#[arg]`, `#[returns]`.
2. **Collectors:** `*/collectors/*.rs` — отдельный коллектор на каждый метод `AddInWrapper`, собирается через `FromIterator` + `.release()`.
3. **Generate:** `native_api_1c_macro/src/derive_addin/mod.rs::build_impl_block` объединяет фрагменты в `impl AddInWrapper`.

**Маппинг типов** задан в `constants.rs` (`Bool`, `Int`, `Float`, `Str`, `Date`, `Blob`, `None`) и **задублирован** в `parsers.rs::ParamType` и `functions/mod.rs::FuncParamType` (`TryFrom` + `ToTokens`). При изменении типов обновлять оба перечисления.

`#[derive(FromMeta)]`-структуры атрибутов вынесены в `derive_addin/darling_meta.rs`. Ошибки макроса возвращаются через `darling::Error`, `syn::Error` или генерируемый `compile_error!`, а не паникой.

`extern_functions!` (`native_api_1c_macro/src/extern_functions/mod.rs`) генерирует FFI-экспорты `GetClassObject`, `DestroyObject`, `GetAttachType`, `GetClassNames` (до 50 компонентов, алиасы `0-9A-Ta-t`). `GetClassObject` проверяет `name` и `component` на `null` и сравнивает имя с алиасом целиком; выражения-конструкторы выполняются вне `unsafe`-контекста.

## 5. Инварианты FFI

- **Раскладка памяти `Component<T>`:** в `native_api_1c_core/src/ffi/mod.rs` структура `#[repr(C)] Component<T>` начинается с 4 указателей `&'static` на vtable в фиксированном порядке (`offset::INIT_DONE = 0`, `LANG_EXTENDER = 1`, `LOCALE = 2`, `USER_LANG = 3`), поле `destroy` — строго 5-е. `ComponentWrapper` повторяет эти пять полей; совпадение смещения `destroy` проверяется в `create_component` через `const`-assert с `offset_of!`. `This<OFFSET, T>::get_component` принимает `*mut This`, для `null` возвращает `None` и находит начало компоненты смещением назад на `OFFSET * size_of::<usize>()` (`byte_sub`).
- **Порядок методов vtable:** таблицы методов в `init_done.rs`, `lang_extender.rs`, `locale_base.rs`, `user_lang_base.rs`, `memory_manager.rs`, `connection.rs` должны строго совпадать с C++-заголовками 1С (`ComponentBase.h`, `AddInDefBase.h`, `IMemoryManager.h`).
- **Указатели и индексы:** vtable-методы принимают сырые указатели и проверяют их на `null` до разыменования; `c_long`-индексы и размеры преобразуются через `usize::try_from`.
- **`TVariant`:** поле `vt` имеет тип `RawVariantType` (прозрачный `u16`), чтение типа — через `TVariant::variant_type()`; неизвестный дискриминант даёт `ParamValue::Empty`. Размеры и смещения `Tm`/`TVariant` закреплены `const`-проверками в `provided_types.rs`.
- **Строки:** на границе FFI — UTF-16 (`string_utils.rs`). Имена компонент, свойств и методов и строки `add_error`/`external_event` передаются с нулевым терминатором (`os_string_nil`). Возвращаемые значения функций и значения параметров по умолчанию сгенерированный код отдаёт с терминатором внутри длины только под Windows; это поведение не проверено в 1С.
- **Память:** буферы, передаваемые во владение 1С (строки, blob), выделяются только через `MemoryManager`. Освобождается только буфер активного `WStr`/`Blob`; ошибка аллокации возвращается платформе как `false`, а не игнорируется.
- **ABI и паники:** vtable-методы используют `extern "system"`, экспорты DLL/SO — `extern "C"`. Паника не должна пересекать границу FFI: vtable-методы, `destroy`, `create_component` и `destroy_component` обёрнуты в `catch_ffi` (`ffi/panic.rs`), экспорты `extern_functions!` — в `catch_export`. Профили `dev` и `release` используют `panic = "unwind"`. Перехват работает только при `panic = "unwind"` в профиле самой компоненты-потребителя: профили этого workspace на потребителей не распространяются, с `panic = "abort"` паника завершает процесс хоста.
- **Документирование `unsafe`:** каждый новый `unsafe`-блок или `unsafe fn` сопровождается комментарием `// SAFETY: ...`.
- **Линты:** `[workspace.lints]` запрещает `unsafe_op_in_unsafe_fn`, `undocumented_unsafe_blocks` и паникующие/печатающие конструкции (`unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `print_stdout`, `print_stderr`, `dbg_macro`); послабления для тестов — в `clippy.toml`. Подавлять эти линты в библиотечном коде нельзя; единственное исключение — `#![expect(clippy::unreachable)]` в `darling_meta.rs` (код генерирует `darling`).

## 6. Команды

Запуск через `mise` (в шелле с префиксом `rtk`); версии инструментов закреплены в `[tools]` файла `mise.toml`:

| Команда | Назначение |
|---|---|
| `rtk mise run build` | Сборка всех крейтов workspace |
| `rtk mise run test` | Все тесты workspace: `cargo nextest` и doctests |
| `rtk mise run test:macro` | Тесты процедурного макроса |
| `rtk mise run trybuild:overwrite` | Перезапись эталонных `.stderr` для `trybuild` |
| `rtk mise run fmt` | Проверка форматирования (`cargo fmt --all --check`), файлы не меняет |
| `rtk mise run lint` | `cargo clippy -D warnings` по workspace и по фасаду без default-features |
| `rtk mise run lint:win` | Кросс-проверка clippy под Windows MSVC (`x86_64`, `i686`) через `cargo-xwin` |
| `rtk mise run miri` | Тесты `core` под Miri (нужен nightly с компонентом `miri`) |
| `rtk mise run deny` | `cargo deny check`: advisories, лицензии, bans, sources |
| `rtk mise run secrets` | Поиск секретов (`gitleaks`) |
| `rtk mise run sample` | Release-сборка `sample_addin_rs` (`cdylib`) |
| `rtk mise run check` | Гейты `fmt`, `lint`, `lint:win`, `test`, `deny`, `secrets` |
| `rtk mise run ship` | Финальная проверка: `check` + `context-init update` |

Форматирование кода — `rtk cargo fmt --all`. `check` и `ship` не включают `miri` и `sample`. `lint:win` при первом запуске скачивает MSVC CRT в кэш `cargo-xwin`.

## 7. Тесты

- **`native_api_1c_core`:** модульные тесты в `src/ffi/`. FFI-харнесс `ffi/test_harness.rs` содержит `MockMemoryManager`, `MockConnection`, тестовые компоненты и `RawComponent` (вызовы через реальные vtable); сценарии жизненного цикла, `null`/граничных значений и паник — в `ffi/mod.rs`; property-тесты на `proptest`. Те же тесты выполняются под Miri.
- **`native_api_1c_macro`:**
  - `tests/trybuild/tests.rs` — компиляционные `pass`/`compile_fail` кейсы в `tests/trybuild/to_build/` (`props`, `functions`, `extern_functions`).
  - `tests/interface/props.rs` и `functions.rs` — тесты сгенерированного `AddInWrapper` на `rstest` (фикстура `TestAddIn`).
  - `tests/extern_functions_runtime.rs` — вызовы экспортов `extern_functions!`.
  - модульные тесты в `src/derive_addin/`.
- Эталоны `.stderr` зависят от версии компилятора: пин Rust в `mise.toml` и в `.github/workflows/ci.yml` меняется синхронно.

Моки и Miri не заменяют проверку в 1С: поведение в информационной базе 1С автотестами не проверяется (поведение OneScript отличается от 1С). При правках в `core` обязательный минимум проверки — `rtk mise run check ::: miri ::: sample`.

### CI

`.github/workflows/ci.yml` запускается на pull request и push в `main`:

| Джоба | Проверки |
|---|---|
| `linux-check` | `fmt --check`, `clippy -D warnings` (включая фасад без default-features), `nextest`, doctests, release-сборка `sample_addin_rs` |
| `msrv` | `cargo +1.88 check --workspace --all-targets` |
| `miri` | `cargo +nightly miri test -p native_api_1c_core` |
| `deny` | `cargo deny check` |
| `windows-msvc` | `clippy`, тесты и сборка `sample_addin_rs` под `x86_64`; `clippy` и сборка `core` и `sample_addin_rs` под `i686` |

Windows собирается только с MSVC ABI.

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
- **Версии крейтов:** обновлять по чеклисту `crate-release`. При повышении версии `native_api_1c_core` или `native_api_1c_macro` обязательно обновить поле `version` в `path`-зависимостях фасада (`native_api_1c/Cargo.toml`). Изменения версий фиксируются в `CHANGELOG.md`.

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
- `native_api_1c_core` (Native Api 1c Core) — Ядро библиотеки для работы с API 1С, предоставляющее основные структуры и интерфейсы для взаимодействия с платформой 1С.
- `native_api_1c_core_ffi` (Native Api 1c Core Ffi) — Подсистема FFI для взаимодействия с API 1С, предоставляющая низкоуровневые интерфейсы для создания и уничтожения компонентов, а также обработку сообщений.
- `native_api_1c_core_ffi_lang_extender` (Native Api 1c Core Ffi Lang Extender) — Подсистема FFI для расширения языка 1С, предоставляющая базовые структуры для работы с расширениями языка.
- `native_api_1c_core_ffi_provided_types` (Native Api 1c Core Ffi Provided Types) — Подсистема FFI для предоставления типов данных, используемых в API 1С, такие как Tm, ReturnValue и другие.
- `native_api_1c_core_ffi_test_harness` (Native Api 1c Core Ffi Test Harness) — Подсистема FFI для тестирования, предоставляющая моки для работы с памятью и другими ресурсами.
- `native_api_1c_macro` (Native Api 1c Macro) — Макросы для генерации кода для взаимодействия с API 1С, позволяющие легко определять свойства и методы компонентов.
- `native_api_1c_macro_derive_addin` (Native Api 1c Macro Derive Addin) — Модуль для автоматического генерирования кода для взаимодействия с компонентами 1С.
- `native_api_1c_macro_tests` (Native Api 1c Macro Tests) — Тесты для макросов, обеспечивающие корректную работу генератора кода для взаимодействия с API 1С.
- `sample_addin_rs` (Sample Addin Rs) — Пример модуля для взаимодействия с платформой 1С, демонстрирующий использование API.
