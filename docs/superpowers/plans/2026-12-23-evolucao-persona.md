# Evolução da Persona Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Usar `tone` no prompt, tornar a escrita de `persona.json` atômica e permitir editar a persona na UI.

**Architecture:** Função pura de composição de prompt no domínio, `JsonPersonaStore` com temporário+rename, formulário no painel de histórico reaproveitando `persona_get`/`persona_set`.

**Tech Stack:** Tauri 2, Rust, React/TypeScript, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-23-evolucao-persona-design.md`

## Global Constraints

- Persona é dado, nunca código; sem permissões ou autoautorização.
- Nenhuma dependência nova; todo behavior com teste que falha antes da implementação.

## Review Focus

- `tone` vazio não produz linha "Tom: ".
- `instructions` vazio mas `tone` presente ainda produz system.
- Ambos vazios → `None`, nenhuma mensagem `system`.
- Escrita atômica não deixa `.tmp` após sucesso nem falha.
- Formulário inválido (nome vazio) mostra erro sem apagar a persona atual.

---

### Task 1: `tone` no system prompt

**Files:** Modify `src-tauri/src/domain/persona.rs`, `src-tauri/src/commands/chat.rs`

**Interfaces:** Produces `system_prompt(&Persona) -> Option<String>`; `chat_send`/`chat_send_stream` passam a usá-la.

- [ ] **Step 1: Testes FAIL** para os quatro casos do Review Focus.
- [ ] **Step 2: Rodar `cargo test --lib`; FAIL.**
- [ ] **Step 3: Implementar** função e trocar `system_from_instructions` nos dois comandos.
- [ ] **Step 4: PASS.**
- [ ] **Step 5: Commit** `feat: usa tom da persona no prompt`.

### Task 2: Escrita atômica

**Files:** Modify `src-tauri/src/infra/json_persona.rs`

- [ ] **Step 1: Teste FAIL** de que não sobra `.tmp` após `save`.
- [ ] **Step 2: Rodar; FAIL.**
- [ ] **Step 3: Implementar** temp+rename com limpeza em caso de erro.
- [ ] **Step 4: PASS.**
- [ ] **Step 5: Commit** `fix: escrita atomica de persona.json`.

### Task 3: Formulário na UI

**Files:** Modify `src/App.tsx`, `src/App.css`

- [ ] **Step 1: Implementar** painel colapsável "editar persona" dentro de `conversa`, com `PersonaDraft`, validação local e `personaSet`.
- [ ] **Step 2: `pnpm test:all` e `pnpm build` PASS.**
- [ ] **Step 3: Commit** `feat: edita persona na UI`.

### Task 4: Validação

- [ ] **Step 1: Smoke:** editar nome/tom, salvar, conferir que o modelo recebe o novo tom e que o nome muda na barra.
- [ ] **Step 2: Rodar `cargo test`, `pnpm test:all`, `pnpm build`, `cargo fmt --check`.**
- [ ] **Step 3: TRACKING + post; commit.**
