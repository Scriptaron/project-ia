# I.A (nome provisório) — acompanhamento do projeto

Atualizado em 2026-12-18.

## Visão geral

Companheiro desktop local-first, na mesma ideia do Capri Desktop, com identidade própria: presença solta no desktop, conversa livre com personalidade e memória local. Sem coaching, sem telemetria, sem reutilização de assets do original. O autor implementa; a orientação é de mentororia.

## Decisões técnicas

- [0001 — Stack Tauri 2 + Rust](decisions/0001-stack.md)
- Nome provisório: I.A. Licença do código: MIT ou Apache-2.0 (a confirmar).
- Empoleirar-se em janelas é capacidade opcional da persona, não comportamento padrão.
- Conversa livre; ações no PC, leitura de tela e reação a música ficam para fases futuras.
- Personas serão manifestos de dados, nunca código executável; allowlist global pertence ao usuário.
- **Persona visual decidida em 2026-12-20:** Nextrap, personagem original do autor (arte gerada por ele, 9 frames de expressões/poses). Substitui o conceito de "dispositivo" do spec F6.2 anterior. Nenhum asset do Capri/FNAF/DDLC entra no repo; a inspiração é arquitetural (catálogos, camadas, click-through), não visual.
- **Pacote visual único (2026-12-21):** v1 removido por decisão do autor; somente `src/assets/nextrap/v0/` permanece, com `LICENSE.md` MIT própria. Hashes do manifesto v0 recalculados depois da otimização dos PNGs para 512 px (`tools/nextrap/rehash_manifest.py`). A zona de click-through agora deriva de `visibleBounds` do manifesto v0, não de retângulo fixo.
- **Arquitetura de avatar estudada do CapriCore:** manifestos JSON por pacote com âncoras/hashes, camada de boca independente da pose, janelas transparentes com click-through, efeitos procedurais no renderer e marcadores de controle de avatar na resposta do modelo. Nem tudo entra no MVP — decidir por fatias.

## Stack e arquitetura

Tauri 2 · Rust · React + TypeScript · SQLite · provider local via HTTP.

Camadas: UI React → comandos IPC → serviços de aplicação → domínio puro ← infraestrutura. O domínio não conhece framework. Uma janela webview transparente com modos glifo/painel; tray nativo em Rust.

## Etapas concluídas

- **F0 — estudo e design:** análise do repositório original, discussão de identidade e stack, desenho v3 aprovado.
- **F1 — Task 1 (fundação, domínio):** scaffold Tauri na raiz, `Settings`, `StoreError`, trait `SettingsStore`, `impl Default`, teste `defaults_keep_companion_visible` passando, `.gitignore` com `/src-tauri/target/`, este documento e o ADR.
- **F1 — Task 2 (persistência):** `rusqlite` com `bundled`, `SqliteSettings` implementando `SettingsStore`, tabela `settings`, testes de round-trip, first-run e JSON corrompido.
- **F1 — Task 3 (IPC):** `AppState` com `Arc<dyn SettingsStore>`, funções puras `settings_get_impl` / `settings_set_impl`, comandos `ping`, `settings_get` e `settings_set`, estado registrado via `.manage()` em `app_data_dir`.
- **F1 — Task 4 (logs):** `redact` com regex para `sk-...` e `Bearer ...`, `log` escrevendo em `app_data_dir/logs/ia.log` e aplicando a redação antes de gravar; chamada de startup registrada no `.setup()`.
- **F1 — Task 5 (janela e frontend):** janela transparente/always-on-top/sem decoração, bandeja nativa com Abrir/Sair, feature `tray-icon`, `src/lib/ipc.ts` com `ping/settingsGet/settingsSet` e 3 testes Vitest com `invoke` mockado. F1 concluída.

`cargo test`: 10 passed · `pnpm test`: 3 passed · `pnpm build`: ok.

- **F2 — fatia 1 (domínio da conversa):** `Role`, `Message`, `Conversation`, `ProviderError`, trait `AiProvider` com `async-trait`, caso de uso `send_message` e testes com `FakeProvider` / `FailingProvider` (runtime Tokio apenas nos testes).

`cargo test`: 12 passed · `cargo fmt --check`: limpo.

- **F2 — fatia 2 (provider Ollama):** `OllamaProvider` implementando `AiProvider` via `POST /api/chat` com `reqwest`, timeout de 30 s, mapeamento de erros de rede e parsing puro da resposta com três testes. Nenhum teste exige Ollama instalado.

`cargo test`: 15 passed.

- **F2 — fatia 3 (chat ponta a ponta):** `AppState` passa a ter `Arc<dyn AiProvider>` e `Mutex<Conversation>` (Tokio); comando `chat_send` com `*_impl` testável, tradução de `ProviderError` para texto legível, `parse_reply` reportando o campo `error` do servidor; `chatSend` no contrato IPC e UI de conversa no painel. F2 concluída.

`cargo test`: 19 passed · `cargo fmt --check`: limpo · `pnpm test`: 4 passed · `pnpm build`: ok.

**Smoke real (F2 validada):** Ollama instalado, `OLLAMA_MODELS = D:\Ollama\models` (usuário), modelo `qwen2.5:0.5b` baixado (397 MB, blobs no D e nada no C), servidor na porta 11434. `api/chat` chamado com o mesmo payload do provider e resposta exibida na UI.

- **F2 — fatia 4 (streaming):** `AiProvider::ask_stream` com implementação padrão que reusa `ask` (ponte de compatibilidade), override no `OllamaProvider` lendo NDJSON via `Response::chunk()` e `parse_stream_line` puro; caso de uso `send_message_stream`, comando `chat_send_stream` com `tauri::ipc::Channel<String>` e UI preenchendo a linha token a token. NDJSON validado com `stream: true` contra o Ollama real.

`cargo test`: 25 passed · `cargo fmt --check`: limpo · `pnpm test`: 5 passed · `pnpm build`: ok.

- **Visual (primeira passada):** `App.css` reescrito com reset global, painel em tinta quente/osso/cobre/salva, bolha de fala com ponteiro próprio, chip `PRESENTE`, input escuro e controles discretos; `App.tsx` ganha cabeçalho, bolha e botões. Removido `.panel { width: 560px }`, que estourava a janela de 220 px e gerava a scrollbar. Sem arte, nome, voz ou personalidade do Capri.

`pnpm test`: 5 passed · `pnpm build`: exit 0.

- **Erro honesto do provider:** `ProviderError::Server(String)` captura o corpo de respostas HTTP não-2xx (ex.: `{"error":"model 'llama3.2' not found"}`) e `describe` mostra "Erro do modelo local: HTTP 404: ...". Antes `.error_for_status()` descartava o corpo e tudo virava "Sem conexão". Teste do 404 escrito antes da implementação.

`cargo test`: 28 passed · `cargo fmt --check`: limpo.

**Smoke da UI com streaming (validado em 2026-12-20):** app aberto via `pnpm tauri dev` com `IA_MODEL=qwen2.5:0.5b`; mensagem enviada no painel e resposta observada surgindo por partes, não de uma vez. `ping`/botão "conectar" respondendo.

- **Painel redimensionável:** `src/lib/window.ts` com `resizeFor("glyph" | "panel")` (220×260 ↔ 420×520) e dois testes Vitest; capability `core:window:allow-set-size` adicionada; botão "abrir painel"/"recolher" passou a chamar `setSize()`. Smoke: janela mudou de tamanho na interface (confirmado visualmente).

`pnpm test`: 7 passed · `pnpm build`: exit 0.

- **Modelo persistido:** `Settings.model` com `#[serde(default)]` (linhas antigas continuam legíveis), `resolve_model()` puro testado (config salva > `IA_MODEL` > padrão `qwen2.5:0.5b`), startup salva o valor resolvido e campo no painel grava via `settingsSet`. Smoke: trocar para `llama3.2` + reiniciar exibiu o erro honesto 404; voltar para `qwen2.5:0.5b` + reiniciar respondeu normalmente.

`cargo test`: 33 passed · `pnpm test`: 7 passed · `pnpm build`: exit 0.

- **F6 — terminal falante (branch `f6-terminal-falante`):** `Persona` + `PersonaStore` + `JsonPersonaStore` (`persona.json` no `app_data_dir`), comandos `persona_get`/`persona_set`; `Role::System` e `Message::system`, `send_message(_stream)` com `system: Option<&str>` enviado ao provider sem entrar no histórico persistido; contrato IPC `Persona`/`personaGet`/`personaSet` e `terminalState(busy, focused)`; UI em forma de terminal com saída monoespaçada, prompt com `›`, cursor piscando e três estados. Botão "conectar" removido. Spec e plano em `docs/superpowers/specs/` e `docs/superpowers/plans/`.

`cargo test --lib`: 43 passed · `pnpm test`: 12 passed · `pnpm build`: exit 0.

**Smoke visual da F6 validado pelo autor em 2026-12-20:** app aberto na branch `f6-terminal-falante` com a exceção local do Defender aplicada pelo autor; terminal, prompt, cursor, nome da persona e estados conferidos na janela. Após as correções da revisão: `cargo test` 46 passed, `pnpm test` 12 passed, `pnpm build` exit 0, `cargo fmt --check` limpo. O bloqueio `4551` do Smart App Control foi resolvido por exceção local autorizada; nenhuma configuração de segurança foi alterada pelo mentor.

- **F6.2 — Nextrap na janela (branch `f6-2-nextrap`):** 9 PNGs originais do autor (6 poses + 3 bocas), extração das bocas por diferença contra `pose_idle` com Pillow, `manifest.json` com âncoras/bounds/sha256, funções puras `frameFor`/`mouthFor`, sprite e overlay integrados ao terminal. Licença MIT dos assets separada do código.

`cargo test`: exit 0 · `pnpm test`: 17 passed · `pnpm build`: exit 0 · Python mouths/manifest: OK.

**Smoke visual da F6.2 validado pelo autor em 2026-12-21:** janela sem retângulo perceptível (`shadow: false`), bolha lateral com ponteiro e prompt visível no glyph, click-through nos cantos transparentes, carinho ao passar o mouse na cabeça, piscada/olhar aleatório, botão "conversa" abrindo/fechando o histórico e tray Mostrar/Ocultar — todos conferidos na janela. O `4551` não voltou após a exclusão de `src-tauri\target`.

- **Migração para sprites v0 + animações idle procedurais:** `avatar.ts` migrado do manifesto v1 para o v0 (versão 2 com `visibleBounds`/`headBounds` e 20 poses). Novo mapeamento de estados: `listening→attentive`, `thinking→focused`, `sleepy→sleep`, `headpat→smirk`, `error→concerned`. `frameForVariant(state, variant)` permite micro-animações no idle sem mudar o estado global. `faceBottomPercent()` corrigido para usar `visibleBounds` do v0. `mouthCenterPercent()` adicionada para posicionamento futuro. `App.tsx` importa os sprites v0, adiciona `idleVariant: IdleVariant` como estado React; dois `useEffect` novos: piscada procedural (3–7 s, ciclo half→closed→half→base em 200 ms) e olhar aleatório (8–20 s, duração 1,2 s). `.nextrap .mouth` recebe `pointer-events: none` para não interferir com o `pat-zone`. Testes de avatar atualizados para o v0: `faceBottomPercent() === 97`, cobertura de `frameForVariant`.

`pnpm test`: 40 passed · `pnpm build`: exit 0 · `tsc`: sem erros.

- **Persistência da conversa:** tabela `messages` no `settings.db`, trait `ConversationStore`, teto de 50 em domínio e SQLite, restauração no startup, comandos `conversation_get`/`conversation_clear`. Revisão corrigiu corrida do "limpar" com turno em andamento, limite em memória, erro de persona e falha ao salvar resposta.

`cargo test`: 65 passed · `pnpm test`: 47 passed · `pnpm build`: exit 0.

- **Evolução da persona:** `tone` composto no prompt `system` junto de `instructions`, escrita atômica de `persona.json` (temp+rename) e formulário de edição em "conversa". Smoke: nome e tom editados e gravados; UTF-8 do `persona.json` local corrigido.

`cargo test`: 71 passed · `pnpm test`: 47 passed · `pnpm build`: exit 0.

- **F7.1 — leitura autorizada de arquivo:** botão `+` no prompt abre diálogo nativo, confirmação mostra caminho completo antes de ler, `FileGuard` no domínio limita a 256 KiB e bloqueia nomes sensíveis, `file_read` registra só o caminho em `ia.log`, conteúdo anexado à mensagem com `[arquivo: nome]`. Smoke validado em 2026-12-23.

`cargo test`: 78 passed · `pnpm test`: 49 passed · `pnpm build`: exit 0.

## Funcionalidades implementadas

- Domínio de configurações com valores padrão (`always_on_top: true`, `start_minimized: false`).
- Persistência SQLite de `Settings` com `rusqlite`, incluindo primeiro acesso com valores padrão e erro de JSON corrompido mapeado para `StoreError::Decode`.
- Comandos IPC tipados com lógica pura testável por trás; erros do domínio traduzidos para mensagens legíveis na fronteira.
- Logs com redação de chaves `sk-` e tokens `Bearer` antes da gravação em disco.
- Janela glifo transparente e bandeja do sistema; contrato IPC tipado no frontend com testes mockados.
- Modelo de conversa no domínio e trait `AiProvider`, com caso de uso testável sem servidor nem rede.
- Implementação concreta do provider via Ollama HTTP, com parsing testado isoladamente da rede.
- Comando `chat_send` com conversa em memória no `AppState`, provider trocável por trait e erros traduzidos para a UI.
- Campo de conversa no painel do frontend, com contrato IPC testado com `invoke` mockado.
- Smoke real do provider local: modelo baixado no D e conversa funcionando na interface.
- Streaming de resposta via `Channel` do Tauri, com callback de domínio desacoplado do framework.
- Interface com identidade própria: bolha flutuante, mark geométrico e paleta tinta/cobre/salva.
- Botão "abrir painel" redimensiona a janela de verdade via `setSize()`.
- Modelo escolhido persistido em SQLite e editável no painel, sem depender de `IA_MODEL`.
- Persona trocável por manifesto de dados, com instruções injetadas no provider como mensagem `system`.
- Histórico da conversa persistido em SQLite (50 mensagens), restaurado no startup e com botão "limpar".
- Terminal falante: saída monoespaçada, prompt com cursor e estados repouso/escutando/falando.
- Documentação de processo e decisão de stack.

## Problemas encontrados e soluções

- **E0583 — `file not found for module domain`:** criamos `src/domain/settings.rs` sem `src/domain/mod.rs` e sem declarar o módulo em `lib.rs`. Corrigido com `pub mod domain;` em `lib.rs` e `pub mod settings;` em `domain/mod.rs`.
- **`cargo test` reportou `0 tests` com saída `ok`:** resultado enganoso causado pelo módulo não compilado. Lição: conferir sempre a contagem de testes, não só o `ok`.
- **Erro E0599 esperado:** o teste chamou `Settings::default()` antes do `impl Default`. Isso foi o FAIL deliberado do TDD; resolvido com a implementação.
- **`warning: function temp_db is never used`:** helper de teste compilado no build normal. Corrigido movendo-o para dentro de `mod tests`, com os imports de tempo também no módulo e sem `#[test]` nele.
- **5 erros em `lib.rs` (E0422/E0433/E0599):** `AppState`, `Arc`, `SqliteSettings`, `path()` e `manage()` não encontrados. Causa: imports faltando. Corrigido com `use std::sync::Arc;`, `use tauri::Manager;`, `use crate::state::AppState;` e `use crate::infra::sqlite_settings::SqliteSettings;`. Lição: métodos de trait (`path`, `manage`) só existem quando o trait está no escopo.
- **Botão `Greet` quebrado no frontend:** ao remover o comando `greet` do core, o `App.tsx` do scaffold continuava chamando `invoke("greet")`. Corrigido trocando por `invoke("ping")`; `pnpm build` passou. Lição: teste de Rust não pega contrato de frontend — precisa de teste/smoke no front.
- **`unresolved import tauri::tray`:** módulo `tray` está atrás da feature `tray-icon`. Corrigido habilitando a feature no `Cargo.toml`.
- **Indentation da corrente do tray:** corrigida com `cargo fmt`; `cargo fmt --check` agora passa sem diferenças.
- **`error 4551` do Smart App Control:** política do Windows bloqueou build scripts gerados pelo Cargo. Foi transitório — Smart App Control continua ligado, histórico de proteção vazio, nenhuma configuração de segurança alterada. Se recorrir após `cargo clean`, reavaliar antes de mexer nas configurações.
- **`expected , or }` no `package.json`:** faltava vírgula após o script `test`; isso impediu o `pnpm add -D vitest`. Corrigido.
- **`pnpm add -D vitest` executado em `src-tauri`:** criou `package.json`, `pnpm-lock.yaml` e `node_modules` espúrios lá. Removidos; o Vitest correto está na raiz do projeto.
- **`let` em escopo de módulo em `lib.rs`:** `let model` / `let provider` foram escritos fora de `run()`; Rust não permite `let` global. Movidos para dentro de `.setup()`, antes do `app.manage`.
- **`chatSend is not defined` no Vitest e no `tsc`:** faltou incluir `chatSend` no import de `ipc.test.ts`. Corrigido.
- **E0063 em `commands/settings.rs`:** o helper `app_state` construía `AppState` só com `store`; com os campos novos, passou a preencher provider (fake) e conversa. Lição: mudar a struct de estado quebra todos os construtores, inclusive os de teste.
- **`unused import: Message` em `chat.rs`:** usado só nos testes. Movido para dentro de `mod tests`.
- **`cargo fmt --check` com diferenças:** formatador aplicado; voltou a ficar limpo.
- **E0195/E0597 no `ask_stream`:** `dyn FnMut(&str)` com `async_trait` gera lifetimes de empréstimo inconsistentes entre trait e impl; `reply` e `token` não viviam o suficiente. Corrigido trocando o callback para `FnMut(String)` por valor. Decisão do mentor revisada — o desenho com `&str` estava errado.
- **Testes de stream fora de `#[cfg(test)] mod tests`:** `ChunkedProvider` e dois testes ficaram no escopo do módulo, quebrando o build normal (`async_trait`, `FailingProvider` e `send_message_stream` "não existiam"). Movidos para dentro de `mod tests`.
- **`send_message_stream` não importado em `chat.rs`:** E0425. Corrigido no `use` do topo.
- **`vi.mock` duplicado e `chatSendStream` não importado** em `ipc.test.ts`; o mock de `invoke` assumia um segundo argumento sempre presente. Corrigido com mock único e `args?.onEvent?.`.
- **`useState` trocado por `useRef` em `App.tsx`:** `useRef` não dispara re-renderização; os valores da UI voltaram para `useState`, e `useRef` ficou só no contador de ids. `ChatLine` ganhou `id` para a linha provisória ser preenchida sem reciclagem do React.
- **`.panel { width: 560px }` em janela de 220 px:** o conteúdo transbordava e o navegador desenhava scrollbar horizontal, com texto cortado. Corrigido usando `width: 100%` no contêiner. Lição: CSS de painel precisa respeitar o tamanho da janela do Tauri.
- **Licença do CapriCore atualizada:** o README atual diz código GPL-3.0-only, com arte/vozes em termos separados — a informação antiga de PolyForm estava desatualizada. Clean-room continua sendo a nossa escolha.
- **Banco legado sem campo `model`:** o JSON salvo só tinha `always_on_top` e `start_minimized`; adicionar o campo sem `#[serde(default)]` faria o `load()` devolver `Decode`. Corrigido com default no campo e teste de linha legada.
- **`error 4551` recorrente no Smart App Control:** após a F6, a política bloqueou o binário do app e os harnesses de teste recém-gerados. `VerifiedAndReputablePolicyState=1`, Defender ativo, sem detecções, artefatos `NotSigned`. `cargo check --lib` passou. Nenhuma configuração de segurança alterada; decisão do autor pendente.
- **Tentativa de mover o `target` para o D cancelada pelo autor:** robocopy interrompido no meio; os 2,74 GB já movidos foram devolvidos via robocopy reverso, `.cargo/config.toml` removido e `src-tauri/target` voltou a 18,06 GB no C. `cargo test` 33 passed após a restauração. Decisão: manter o `target` no C por enquanto.
- **404 em `/api/chat` diagnosticado como nome de modelo errado:** `IA_MODEL` é por terminal; sem ele, o fallback `llama3.2` era enviado e só `qwen2.5:0.5b` está instalado. Ollama responde 404 com `{"error":"model ... not found"}`. Evidência: `ollama list`, `/api/tags`, curl com `llama3.2` → 404 e com `qwen2.5:0.5b` → 200. A mensagem "Sem conexão" estava errada — o servidor respondia. Corrigida a tradução do erro; a causa (fallback) continua como dívida.

## Débitos técnicos

- Bocas `mouth-layer-*.png` mantidas em 2048×2048 (31–42 KB) para alinhamento pixel-perfeito com a pose — correto, sem ação necessária.
- `music_floor`, `music_window`, `note_*.png` presentes no v0 mas não usados ainda — reservados para modo música futuro.
- `persona.json` do `app_data_dir` pode ter acentos corrompidos (`U+FFFD`) se editado por ferramenta com encoding errado; teste `roundtrip_preserves_utf8_accents` protege o store, mas a UI não revalida o texto salvo.
- Escrita de `persona.json` sem `fsync` antes do rename e com nome fixo de `.tmp`: aceitável com um único formulário e comando síncrono; hardening opcional.
- Piscada e olhar aleatório resetam quando o estado sai do idle (ex.: ao falar). Os timers continuam rodando mas o `idleVariant` só se aplica quando `state === "idle" | "speaking"`. Comportamento aceitável no MVP.
- Overlay de boca (`.nextrap .mouth`) herda `transform-origin: center bottom` da `.pose`, o que faz o glitch-burst deslocar a boca junto com o corpo — correto visualmente.
- Conversa persistida em SQLite com limite de 50 mensagens (teto também em memória); smoke validado em 2026-12-22 (gravação, restauração após reinício e botão limpar). Revisão corrigiu corrida do "limpar" com turno em andamento, falha ao salvar resposta e erro de persona.
- Erro de provider aparece na UI como linha do assistente; diferenciar visualmente depois.
- Trocar o modelo no painel só vale após reiniciar: o provider é criado no startup. Implementar troca a quente depois.
- Se o provider falha no meio do stream, a UI pode mostrar tokens parciais junto com a linha de erro; o histórico em Rust fica correto, a tela não.
- `chat_send` (resposta inteira) foi mantido como caminho alternativo; decidir se fica ou sai.
- ADR de licença e definição do nome definitivo pendentes.

## Rotina de publicação no LinkedIn

- Repositório público: https://github.com/Scriptaron/project-ia
- Gatilho: ao concluir cada task ou commit.
- O mentor gera um texto-base em `docs/social/posts.md` e repete na conversa; o autor edita com a própria voz e publica manualmente. Não existe publicação automática — não há credenciais de API do LinkedIn, e a voz do post deve ser do autor.
- Formato: o que mudou → decisão técnica e motivo → erro encontrado e lição → próximo passo → pergunta para a rede.

## Próximas tarefas

- Arrastar a janela: validado em 2026-12-22 — barra com `data-tauri-drag-region` e capability `allow-start-dragging`; teste `title_bar_area_is_interactive_for_dragging` prova que a barra não cai no click-through (topo do sprite em 11,5 px na janela de 320).
- Evolução da persona: concluída e mesclada em 2026-12-23 (`tone` no prompt, escrita atômica, formulário).
- F7.1 leitura autorizada de arquivo: concluída e validada em 2026-12-23 — `FileGuard`, limite 256 KiB, bloqueio de nomes sensíveis, confirmação por caminho, log só do caminho.

1. **F7.2 — allowlist persistente de pastas e tool-calling** com confirmação, se o autor quiser que o modelo solicite leituras.
2. **ADR de licença do código e nome definitivo** (I.A ainda é provisório).
6. **Desafogar o C** (suspenso por decisão do autor): mover `src-tauri/target` (18,06 GB) para o D. Tentativa cancelada e revertida com sucesso; retomar só se você pedir.
