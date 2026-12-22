# Persistência da Conversa Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fazer a conversa sobreviver ao reinício, com limite de 50 mensagens e comando para limpar.

**Architecture:** Trait `ConversationStore` no domínio, implementada em SQLite na infra, reaproveitando o `settings.db`. `AppState` guarda o store e um `Mutex<Conversation>` semeado no startup; comandos persistem em cada turno.

**Tech Stack:** Tauri 2, Rust, React/TypeScript, rusqlite, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-21-persistencia-conversa-design.md`

## Global Constraints

- Mesmo `settings.db`; tabela `messages(id INTEGER PRIMARY KEY AUTOINCREMENT, role TEXT NOT NULL, content TEXT NOT NULL)`.
- Limite fixo de 50 mensagens; nenhum limite por token.
- Histórico local sem criptografia; nenhum dado sai da máquina.
- Erro de provider nunca cria resposta de assistente salva.
- Nenhuma dependência nova; todo behavior com teste que falha antes.

## Review Focus

- Banco sem tabela `messages` deve funcionar (first-run).
- Limite de 50 deve manter as últimas mensagens, não as primeiras.
- `conversation_clear` deve zerar tabela e memória.
- Falha do provider deve salvar só a fala do usuário.
- Frontend deve carregar histórico existente no mount.

---

### Task 1: Domínio

**Files:** Modify `src-tauri/src/domain/conversation.rs`
**Interfaces:** Produces `Conversation::from_messages(Vec<Message>)`, `Conversation::clear()`, trait `ConversationStore { load, append, clear }`.

- [ ] **Step 1: Testes FAIL** para `from_messages`, `clear` e trait.
- [ ] **Step 2: Rodar `cargo test --lib`; esperado FAIL.**
- [ ] **Step 3: Implementar** construtor, `clear` e trait com `StoreError`.
- [ ] **Step 4: TEST PASS.**
- [ ] **Step 5: Commit** `feat: modelo de store de conversa`.

### Task 2: SQLite

**Files:** Create `src-tauri/src/infra/sqlite_conversation.rs`; modify `infra/mod.rs`
**Interfaces:** Produces `SqliteConversation::new(path: PathBuf)`.

- [ ] **Step 1: Testes FAIL:** roundtrip, first-run sem tabela, limite de 50.
- [ ] **Step 2: Rodar; esperado FAIL.**
- [ ] **Step 3: Implementar** tabela, `load`, `append` com trim, `clear`.
- [ ] **Step 4: TEST PASS.**
- [ ] **Step 5: Commit** `feat: persiste conversa em SQLite`.

### Task 3: Estado e comandos

**Files:** Modify `state.rs`, `commands/chat.rs`, `commands/mod.rs`, `lib.rs`, testes de `commands/persona.rs` e `settings.rs`.
**Interfaces:** Consumes `ConversationStore`; produces `conversation_get`, `conversation_clear`, `AppState.conversation_store`.

- [ ] **Step 1: Testes FAIL** para comandos get/clear e persistência no chat.
- [ ] **Step 2: Rodar; esperado FAIL.**
- [ ] **Step 3: Implementar** campo no estado, seed no startup, comandos, persistência nos dois caminhos de chat.
- [ ] **Step 4: TEST PASS.**
- [ ] **Step 5: Commit** `feat: comandos de historico da conversa`.

### Task 4: Frontend

**Files:** Modify `src/lib/ipc.ts`, `src/lib/ipc.test.ts`, `src/App.tsx`
**Interfaces:** Produces `conversationGet(): Promise<ChatLine[]>`, `conversationClear(): Promise<void>`.

- [ ] **Step 1: Testes FAIL** no contrato IPC.
- [ ] **Step 2: Rodar; esperado FAIL.**
- [ ] **Step 3: Implementar** funções, carregar no mount, botão "limpar conversa" no histórico.
- [ ] **Step 4: `pnpm test:all` e `pnpm build` PASS.**
- [ ] **Step 5: Commit** `feat: historico persistido na UI`.

### Task 5: Validação

- [ ] **Step 1: Smoke:** enviar mensagem, reiniciar, histórico presente; limpar e conferir.
- [ ] **Step 2: Rodar `cargo test`, `pnpm test:all`, `pnpm build`, `cargo fmt --check`.**
- [ ] **Step 3: Atualizar TRACKING e post; commit.**
