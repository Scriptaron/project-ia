# F7.1 Leitura Autorizada Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Permitir anexar um arquivo ao chat com confirmação explícita do caminho e leitura confinada.

**Architecture:** Função pura de validação no domínio, comandos `file_pick`/`file_read` na infra com diálogo nativo, anexo com confirmação no frontend.

**Tech Stack:** Tauri 2, Rust, React/TypeScript, Vitest, `rfd`.

**Spec:** `docs/superpowers/specs/2026-12-23-f7-1-leitura-autorizada-design.md`

## Global Constraints

- Somente leitura; nenhuma escrita, execução ou controle de janela.
- O modelo nunca dispara a leitura; só o usuário pelo botão + confirmação.
- Limite de 256 KiB; bloqueio de `.env`, `*.key`, `*.pem`, `id_rsa`, `*.p12`, `*.pfx`, `credentials*`.
- Logs registram só o caminho, nunca o conteúdo.
- Todo comportamento novo com teste que falha antes da implementação.

## Review Focus

- Arquivo acima de 256 KiB é rejeitado antes da leitura.
- Nome sensível é rejeitado mesmo dentro de pasta comum.
- Confirmação mostra caminho completo antes de qualquer leitura.
- Conteúdo nunca entra no log.
- Cancelar o diálogo ou a confirmação não anexa nada.

---

### Task 1: Domínio `FileGuard`

**Files:** Create `src-tauri/src/domain/file_access.rs`; modify `domain/mod.rs`
**Interfaces:** Produces `FileError`, `validate_file(path: &Path, size: u64) -> Result<(), FileError>`.

- [ ] **Step 1: Testes FAIL** para limite, nomes sensíveis e caminho válido.
- [ ] **Step 2: Rodar `cargo test --lib`; FAIL.**
- [ ] **Step 3: Implementar** validação pura por componentes do caminho.
- [ ] **Step 4: PASS.**
- [ ] **Step 5: Commit** `feat: validacao pura de leitura de arquivo`.

### Task 2: Comandos `file_pick` e `file_read`

**Files:** Create `src-tauri/src/commands/file_access.rs`; modify `commands/mod.rs`, `lib.rs`, `Cargo.toml`
**Interfaces:** Produces `file_pick() -> Result<Option<PickedFile>, String>`, `file_read(path: String) -> Result<String, String>`.

- [ ] **Step 1: Testes FAIL** para `file_read_impl` com arquivo válido e sensível.
- [ ] **Step 2: Rodar; FAIL.**
- [ ] **Step 3: Implementar** com `rfd`, `FileGuard`, log de caminho.
- [ ] **Step 4: PASS.**
- [ ] **Step 5: Commit** `feat: comandos de leitura autorizada`.

### Task 3: Anexo e confirmação na UI

**Files:** Modify `src/lib/ipc.ts`, `src/lib/ipc.test.ts`, `src/App.tsx`, `src/App.css`

- [ ] **Step 1: Testes FAIL** no contrato IPC.
- [ ] **Step 2: Rodar; FAIL.**
- [ ] **Step 3: Implementar** botão "anexar", modal de confirmação com caminho, anexo visual e concatenação na mensagem.
- [ ] **Step 4: `pnpm test:all` e `pnpm build` PASS.**
- [ ] **Step 5: Commit** `feat: anexa arquivo com confirmacao`.

### Task 4: Validação

- [ ] **Step 1: Smoke:** anexar arquivo comum, confirmar caminho, enviar e ver o modelo responder sobre ele; cancelar e confirmar que nada anexa; tentar `.env` e ver rejeição.
- [ ] **Step 2: Rodar `cargo test`, `pnpm test:all`, `pnpm build`, `cargo fmt --check`.**
- [ ] **Step 3: TRACKING + post; commit.**
