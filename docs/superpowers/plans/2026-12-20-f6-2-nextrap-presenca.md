# F6.2 Nextrap Presence Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fazer o Nextrap aparecer na janela transparente, com 6 poses e 3 níveis de boca extraídos, manifesto verificado e estados ligados ao chat.

**Architecture:** Os PNGs originais ficam em `src/assets/nextrap/v1/`. Um script Python com Pillow extrai as bocas por diferença contra `pose_idle`, gerando overlays transparentes. Um `manifest.json` enxuto guarda id, arquivo, âncora, bounds e SHA-256. O frontend escolhe pose e boca com funções puras testadas e compõe o sprite atrás do terminal da F6.1.

**Tech Stack:** Tauri 2, React + TypeScript, Vitest, Python + Pillow (já instalado), sha256. Nenhuma dependência npm nova.

**Spec:** `docs/superpowers/specs/2026-12-20-f6-2-nextrap-presenca-design.md`

## Global Constraints

- Arte original do autor; nenhum asset de Capri/FNAF/DDLC. Licença dos assets em `src/assets/nextrap/v1/LICENSE.md` (MIT, separada do código).
- Paleta do personagem: escuro/verde/cobre/roxo conforme os PNGs; não introduzir violeta genérico de SaaS.
- Janela transparente, `alwaysOnTop`, sem decoração; 220×260 e 420×520. `target` permanece no C.
- Sem click-through, voz, TTS, Avatar Control Protocol, vídeo ou Live2D nesta fatia.
- Todo comportamento novo entra com teste que falha antes da implementação.

## Review Focus

- Overlay de boca não pode conter pixels fora da região da boca.
- Compor overlay sobre `pose_idle` deve reproduzir `mouth_N` com diferença mínima.
- Manifest com hash errado deve falhar no teste.
- `frameFor("error")` deve escolher `corrupted`, não cair no idle.
- Transparência dos PNGs preservada (canto com alpha 0).
- Terminal não pode tampar o rosto: `bounds` do manifesto respeitados no CSS.

---

### Task 1: Extrair camadas de boca

**Files:**
- Create: `tools/nextrap/extract_mouths.py`
- Create: `tools/nextrap/test_extract_mouths.py`
- Create: `src/assets/nextrap/v1/mouth-layer-0.png`, `-1.png`, `-2.png`

**Interfaces:**
- Produces: overlays RGBA transparentes com alpha só na região da boca; função `extract(base_path, mouth_path, out_path, bounds)`.

- [ ] **Step 1: Escrever teste que falha:** `test_overlay_has_alpha_only_in_mouth_region` e `test_recompose_matches_source` com tolerância de 2/255 por canal.
- [ ] **Step 2: Rodar `python tools/nextrap/test_extract_mouths.py`; esperado FAIL** por módulo inexistente.
- [ ] **Step 3: Implementar** diff RGBA limitado a `bounds`, com threshold e máscara; salvar PNGs.
- [ ] **Step 4: Rodar teste; esperado PASS.**
- [ ] **Step 5: Commit** `feat: extrai camadas de boca do Nextrap`.

### Task 2: Manifesto verificado

**Files:**
- Create: `src/assets/nextrap/v1/manifest.json`
- Create: `src/lib/avatar.test.ts`

**Interfaces:**
- Consumes: PNGs e overlays da Task 1.
- Produces: `manifest.json` com `version`, `frames[]` (`id`, `file`, `anchor`, `bounds`, `sha256`) e `mouths[]`.

- [ ] **Step 1: Escrever teste Vitest que falha** lendo manifesto com `node:fs` e comparando `sha256` de cada arquivo.
- [ ] **Step 2: Rodar `pnpm test`; esperado FAIL** por manifesto ausente.
- [ ] **Step 3: Gerar manifesto** com script Python e conferir hashes.
- [ ] **Step 4: Rodar `pnpm test`; esperado PASS.**
- [ ] **Step 5: Commit** `feat: manifesto do Nextrap com hashes`.

### Task 3: Funções puras de estado

**Files:**
- Create: `src/lib/avatar.ts`
- Modify: `src/lib/avatar.test.ts`

**Interfaces:**
- Consumes: `TerminalState` de `terminal.ts`.
- Produces: `frameFor(state: TerminalState | "error"): string`, `mouthFor(progress: number): string`.

- [ ] **Step 1: Escrever testes que falham** para idle→`pose_idle`, listening→`pose_happy`, speaking→boca aberta, error→`pose_corrupted`, e `mouthFor` nos 3 níveis.
- [ ] **Step 2: Rodar `pnpm test`; esperado FAIL.**
- [ ] **Step 3: Implementar** funções puras com tabela de mapeamento.
- [ ] **Step 4: Rodar `pnpm test`; esperado PASS.**
- [ ] **Step 5: Commit** `feat: mapeia estados do Nextrap`.

### Task 4: Integração visual

**Files:**
- Modify: `src/App.tsx`, `src/App.css`

**Interfaces:**
- Consumes: Task 3 e manifesto.

- [ ] **Step 1: Integrar** sprite como fundo da janela e terminal sobre a região do peito, respeitando `bounds` do rosto; camada de boca sobre o frame base durante `speaking`.
- [ ] **Step 2: Rodar `pnpm test` e `pnpm build`; esperado verde.**
- [ ] **Step 3: Commit** `feat: Nextrap na janela com boca por estado`.

### Task 5: Validação

- [ ] **Step 1: Smoke visual com o autor** na janela: idle, foco, streaming e erro.
- [ ] **Step 2: Rodar `cargo test`, `pnpm test`, `pnpm build`, `cargo fmt --check`.**
- [ ] **Step 3: Atualizar TRACKING e post; commit.**

*Nota: licença dos assets já commitada em `f551b64`.*
