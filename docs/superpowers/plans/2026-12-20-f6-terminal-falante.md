# F6 Terminal Falante Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Transformar o I.A de um painel de chat num terminal falante com persona trocável por dados, mantendo o streaming e a janela transparente.

**Architecture:** A persona vira um manifesto de dados carregado por um store em JSON no `app_data_dir`, atrás de uma trait no domínio (mesmo padrão de `SettingsStore`). O comando de chat injeta as instruções da persona como mensagem `system` sem poluir o histórico persistido. O frontend passa a desenhar saída de terminal, prompt com cursor e três estados derivados de sinais que já existem.

**Tech Stack:** Tauri 2, Rust, React + TypeScript, Vitest, serde_json. Nenhuma dependência nova.

**Spec:** `docs/superpowers/specs/2026-12-20-f6-identidade-presenca-design.md`

## Global Constraints

- Repositório público: `https://github.com/Scriptaron/project-ia`. Nenhum asset de CapriCore, FNAF (HandUnit/Glitchtrap) ou DDLC (Monika) pode ser commitado; placeholders ficam em `local-assets/`, ignorada pelo git.
- Cópia proibida de arte, voz, nome, falas ou animações de terceiros. Manifesto de exemplo no repo é original (I.A).
- Paleta fixa: tinta quente `#14120f`, osso `#e8dfd0`, cobre `#c88a4a`, verde salva `#8fae8a`. Sem violeta, glow neon, blur de SaaS ou emoji.
- Janela: transparente, `alwaysOnTop`, sem decoração, 220×260 (glifo) e 420×520 (painel). `target` permanece no C (decisão do autor).
- Personas são dados, nunca código; não podem alterar limites, permissões ou se autoautorizar.
- Controle de computador é F7, fora deste plano. Nome I.A continua provisório.
- Todo comportamento novo entra com teste que falha antes da implementação (TDD).

## Review Focus

- `persona.json` inválido → erro legível, sem crash no startup (teste: `invalid_manifest_returns_decode_error`).
- `persona.json` ausente → manifesto original padrão criado (teste: `missing_manifest_uses_default`).
- Instruções da persona em branco → nenhuma mensagem `system` enviada (teste: `blank_instructions_send_no_system_message`).
- Mensagem `system` não entra no histórico persistido da conversa (teste: `system_message_is_not_stored_in_conversation`).
- Troca de estado do terminal (repouso/escutando/falando) acompanha foco e streaming (testes: `terminalState_*`).
- Pasta `local-assets/` com imagem de terceiro não pode ser adicionada ao git (verificação: `git check-ignore -q local-assets/foo.png`).

---

### Task 1: Manifesto de persona (domínio + store + IPC)

**Files:**
- Create: `src-tauri/src/domain/persona.rs`
- Create: `src-tauri/src/infra/json_persona.rs`
- Create: `src-tauri/src/commands/persona.rs`
- Modify: `src-tauri/src/domain/mod.rs`, `src-tauri/src/infra/mod.rs`, `src-tauri/src/commands/mod.rs`, `src-tauri/src/state.rs`, `src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: padrão existente de `SettingsStore` e `*_impl` nos comandos.
- Produces: `Persona { id: String, name: String, greeting: String, tone: String, instructions: String }` com `Default` original; `PersonaStore` trait com `load() -> Result<Persona, StoreError>` e `save(&Persona) -> Result<(), StoreError>`; `JsonPersonaStore::new(path: PathBuf)`; `persona_get`/`persona_set`; `AppState.persona: Arc<dyn PersonaStore>`.

- [ ] **Step 1: Escrever testes que falham** em `domain/persona.rs`, `infra/json_persona.rs` e `commands/persona.rs`: `default_persona_is_original`, `missing_manifest_uses_default`, `invalid_manifest_returns_decode_error`, `roundtrip_saves_manifest`, `persona_get_delegates_to_store`, `persona_set_rejects_empty_name`.
- [ ] **Step 2: Rodar `cargo test` e confirmar FAIL** por tipos/métodos inexistentes.
- [ ] **Step 3: Implementar** `Persona` com `#[serde(default)]` em todos os campos, `Default` com nome `I.A` e saudação original; `JsonPersonaStore` gravando `persona.json` com `serde_json::to_string_pretty`; comandos com `*_impl` e `describe`.
- [ ] **Step 4: Registrar módulos, campo no `AppState` e comandos no `generate_handler!`.**
- [ ] **Step 5: Rodar `cargo test` e `cargo fmt --check`; esperado verde.**
- [ ] **Step 6: Commit** `feat: manifesto de persona persistido em JSON`.

### Task 2: Instruções da persona no provider

**Files:**
- Modify: `src-tauri/src/domain/conversation.rs`, `src-tauri/src/application/conversation.rs`, `src-tauri/src/infra/ollama.rs`, `src-tauri/src/commands/chat.rs`

**Interfaces:**
- Consumes: `Persona.instructions` da Task 1.
- Produces: `Role::System`, `Message::system(text)`; `send_message(provider, conversation, text, system: Option<&str>)`; `send_message_stream(provider, conversation, text, system: Option<&str>, on_token)`; `role_name` mapeia `System` → `"system"`.

- [ ] **Step 1: Escrever testes que falham:** `system_message_is_not_stored_in_conversation`, `system_message_is_first_in_history`, `blank_instructions_send_no_system_message`, `role_name_system_is_system`.
- [ ] **Step 2: Rodar `cargo test`; esperado FAIL** por assinatura/variante inexistente.
- [ ] **Step 3: Implementar** helper interno `history_with_system(conversation, system) -> Vec<Message>` e passar essa lista ao provider; manter `Conversation` com só usuário/assistente. Atualizar chamadores e testes existentes para a nova assinatura.
- [ ] **Step 4: Em `chat_send` e `chat_send_stream`, carregar `state.persona.load()` e passar `instructions` como `Some(&str)` quando não vazio.**
- [ ] **Step 5: Rodar `cargo test` e `cargo fmt --check`; esperado verde.**
- [ ] **Step 6: Commit** `feat: injeta instrucoes da persona no provider`.

### Task 3: Contrato IPC e estado do terminal

**Files:**
- Modify: `src/lib/ipc.ts`, `src/lib/ipc.test.ts`
- Create: `src/lib/terminal.ts`, `src/lib/terminal.test.ts`

**Interfaces:**
- Consumes: comandos `persona_get`/`persona_set` da Task 1.
- Produces: `interface Persona`, `personaGet(): Promise<Persona>`, `personaSet(persona: Persona): Promise<void>`, `terminalState(busy: boolean, focused: boolean): "idle" | "listening" | "speaking"`.

- [ ] **Step 1: Escrever testes que falham** em `ipc.test.ts` (`personaGet retorna manifesto`, `personaSet repassa payload`) e `terminal.test.ts` (`terminalState_idle`, `terminalState_listening_when_focused`, `terminalState_speaking_when_busy_wins` — `busy` tem prioridade sobre `focused`).
- [ ] **Step 2: Rodar `pnpm test`; esperado FAIL** por imports inexistentes.
- [ ] **Step 3: Implementar** funções em `ipc.ts` (padrão `invoke` já usado) e `terminalState` em `terminal.ts`.
- [ ] **Step 4: Rodar `pnpm test` e `pnpm build`; esperado verde.**
- [ ] **Step 5: Commit** `feat: contrato de persona e estados do terminal`.

### Task 4: Terminal visual e presença

**Files:**
- Modify: `src/App.tsx`, `src/App.css`, `.gitignore`

**Interfaces:**
- Consumes: `personaGet`/`personaSet`, `terminalState`, `Persona` da Task 3; `resizeFor` e `chatSendStream` existentes.
- Produces: UI com saída de terminal, linha de prompt com cursor, cabeçalho com nome da persona e estado visual.

- [ ] **Step 1: Garantir que `.gitignore` contenha `local-assets/` e `.env`; verificar com `git check-ignore -q local-assets/foo.png`.**
- [ ] **Step 2: Modificar `App.tsx`:** carregar persona no mount (`personaGet`), usar `persona.name` no cabeçalho e `persona.greeting` como primeira linha da saída; trocar a área de log por saída de terminal com classe derivada de `terminalState(busy, focused)`; prompt com cursor; remover o botão "conectar" (dívida registrada).
- [ ] **Step 3: Modificar `App.css`:** saída monoespaçada em `--paper` sobre `--ink`, cursor em `--copper`, anel/chip de presença em `--sage`; sem glow e sem blur; manter larguras 220/420.
- [ ] **Step 4: Rodar `pnpm test` e `pnpm build`; esperado verde.**
- [ ] **Step 5: Commit** `feat: terminal falante com persona e estados`.

### Task 5: Validação visual e fechamento

**Files:**
- Modify: `docs/TRACKING.md`, `docs/social/posts.md`

**Interfaces:**
- Consumes:Tasks 1–4.

- [ ] **Step 1: Abrir o app** com `pnpm tauri dev` (target no C) e conferir na janela: saída de terminal, prompt com cursor, nome da persona no cabeçalho.
- [ ] **Step 2: Enviar mensagem e observar** os estados: cursor acelerar no foco, saída preenchendo token a token.
- [ ] **Step 3: Confirmar que nenhuma imagem de terceiro entrou no git** (`git status --short`, `git check-ignore`).
- [ ] **Step 4: Rodar `cargo test`, `pnpm test`, `pnpm build` e `cargo fmt --check`; registrar os exit codes.**
- [ ] **Step 5: Atualizar TRACKING (F6 concluída, sair dívida do mark de CSS) e escrever rascunho em `docs/social/posts.md`.**
- [ ] **Step 6: Commit** `docs: valida F6 terminal falante`.

---

**Nota de execução:** a ordem "spec → mover target → F6" foi alterada pelo autor: o move foi cancelado e revertido; a F6 segue com o `target` no C.
