# Agents and Skills Scaffolding Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

Context packed: — (`.context-init/` в репозитории ещё нет; его создаёт Task 6)

**Goal:** Создать базовую агентную инфраструктуру для самостоятельного форка `native_api_1c`: `mise.toml`, `AGENTS.md` (+ `CLAUDE.md`), 5 проектных скиллов и базу знаний `.context-init/knowledge/`.

**Architecture:** Документация и скиллы строятся вокруг 4 крейтов workspace (`native_api_1c`, `native_api_1c_core`, `native_api_1c_macro`, `sample_addin_rs`) без изменений рабочего кода (кроме удаления одного хвостового пробела для починки `cargo fmt`).

**Tech Stack:** Rust (edition 2021, rustc 1.99.1), `mise`, `context-init`, `trybuild`, `rstest`.

**Spec:** [2026-11-25-agents-and-skills-design.md](file:///data/projects/native_api_1c/docs/superpowers/specs/2026-11-25-agents-and-skills-design.md)

## Global Constraints

- Описательный текст на русском; идентификаторы, команды, имена файлов и frontmatter `name` на английском; `description` скиллов начинается с `Use when ...` на английском.
- `CLAUDE.md` — симлинк на `AGENTS.md`.
- Запрещены правки ради совместимости с upstream.
- Внутри `mise.toml` префикс `rtk` не ставится; в шелле все команды с `rtk`.
- Никакого рабочего кода крейтов не менять, кроме удаления хвостового пробела в `native_api_1c_macro/src/derive_addin/props/collectors/find_prop.rs:29`.

## Review Focus

- `cargo fmt --all --check` должен проходить чисто после правки `find_prop.rs:29`.
- Все пути к файлам и символам в `AGENTS.md` и скиллах должны существовать в репозитории.
- У каждого из 5 скиллов `name` во frontmatter совпадает с именем директории, есть `description`.
- `context-init init` не должен повредить ручные разделы `AGENTS.md`.
- `rtk mise run ship` должен завершаться успешно в конце Task 6.

---

### Task 1: Записать дизайн и план

**Files:**
- Create: `docs/superpowers/specs/2026-11-25-agents-and-skills-design.md`
- Create: `docs/superpowers/plans/2026-11-25-agents-and-skills.md`

- [ ] **Step 1:** Создать `docs/superpowers/specs/2026-11-25-agents-and-skills-design.md` и `docs/superpowers/plans/2026-11-25-agents-and-skills.md`.
- [ ] **Step 2:** Проверить `rtk git status` и закоммитить: `docs(agents): add design and plan for agent scaffolding`.

### Task 2: `mise.toml` и починка базового линта

**Files:**
- Create: `mise.toml`
- Modify: `native_api_1c_macro/src/derive_addin/props/collectors/find_prop.rs:29`

- [ ] **Step 1:** Создать `mise.toml` с задачами `build`, `test`, `test:macro`, `trybuild:overwrite`, `fmt`, `lint`, `sample`, `ship`.
- [ ] **Step 2:** Удалить хвостовой пробел в `find_prop.rs:29`.
- [ ] **Step 3:** Проверить `rtk mise run lint` и `rtk mise run test` (69 passed, fmt без ошибок).
- [ ] **Step 4:** Закоммитить: `chore(tooling): add mise tasks and fix fmt trailing whitespace`.

### Task 3: `AGENTS.md` + `CLAUDE.md`

**Files:**
- Create: `AGENTS.md`
- Create: `CLAUDE.md` (symlink -> `AGENTS.md`)

- [ ] **Step 1:** Прочитать `writing-for-agents/SKILL.md` и написать `AGENTS.md` (~120–180 строк) с 9 обязательными разделами.
- [ ] **Step 2:** Создать симлинк `ln -s AGENTS.md CLAUDE.md`.
- [ ] **Step 3:** Проверить `readlink CLAUDE.md` и существование всех упомянутых путей.
- [ ] **Step 4:** Закоммитить: `docs(agents): add project AGENTS.md`.

### Task 4: Скиллы для изменений кода (3 шт.)

**Files:**
- Create: `.agents/skills/addin-type-support/SKILL.md`
- Create: `.agents/skills/macro-trybuild-tests/SKILL.md`
- Create: `.agents/skills/ffi-core-changes/SKILL.md`

- [ ] **Step 1:** Прочитать `writing-skills/SKILL.md` и `writing-for-agents/SKILL-MECHANICS.md`.
- [ ] **Step 2:** Создать 3 скилла с чеклистами и точными путями.
- [ ] **Step 3:** Закоммитить: `docs(agents): add code-change skills`.

### Task 5: Скиллы для модернизации и релиза (2 шт.)

**Files:**
- Create: `.agents/skills/modernize-crate/SKILL.md`
- Create: `.agents/skills/crate-release/SKILL.md`

- [ ] **Step 1:** Создать `modernize-crate` и `crate-release`.
- [ ] **Step 2:** Проверить frontmatter всех 5 скиллов (`rtk rg -n "^name: |^description: " .agents/skills/*/SKILL.md`).
- [ ] **Step 3:** Закоммитить: `docs(agents): add modernization and release skills`.

### Task 6: `context-init`

**Files:**
- Create: `.context-init/**`
- Modify: `AGENTS.md`

- [ ] **Step 1:** Выполнить `rtk context-init init . --deep --with-rtk --exclude 'target/**'`.
- [ ] **Step 2:** Проверить `rtk git diff AGENTS.md` и `rtk context-init check .`.
- [ ] **Step 3:** Добавить в `AGENTS.md` правило поиска/упаковки через `context-init` перед чтением файлов > 50 строк.
- [ ] **Step 4:** Выполнить `rtk mise run ship` и убедиться в отсутствии ошибок и секретов.
- [ ] **Step 5:** Закоммитить: `chore(agents): initialize context-init knowledge base`.
