# F6.2 — Presença do Nextrap (design curto)

**Data:** 2026-12-20
**Status:** proposto — aguardando aprovação do autor
**Substitui:** `2026-12-20-f6-2-dispositivo-presenca-design.md` (conceito de dispositivo descartado)

## Intenção

O autor mudou a identidade visual para **Nextrap**, personagem original dele: um robô com orelhas longas, olhos verdes em espiral, terno escuro com detalhes cobre e gravata pixelada. Foram gerados 9 frames de expressões/poses. A F6.2 dá presença real ao app: o personagem aparece na janela transparente e reage ao estado da conversa, mantendo o terminal da F6.1 como meio de fala.

A inspiração do CapriCore é **arquitetural** — manifestos, âncoras, camadas — nunca visual. Nenhum asset de Capri, FNAF ou DDLC entra no repositório.

## Metas

- Pacote de assets versionado com manifesto JSON enxuto e verificação por SHA-256.
- Nextrap visível na janela, com frames escolhidos por estado: repouso, escutando, falando.
- Terminal da F6.1 sobreposto ao corpo sem tampar o rosto.
- Arte e licença dos assets declaradas pelo autor, separadas da licença do código.

## Não-metas

- Camada de boca separada e lip-sync (o autor ainda não gerou os 3 frames de boca).
- Avatar Control Protocol (marcadores na resposta do modelo), TTS, voz, música.
- Click-through e janelas sem caixa com arrastar/carinho — fatia própria.
- Animação em vídeo (Gemini Web) e Live2D.
- 68 frames ou poses de janela/mesa — alvo futuro, não desta fatia.

## Anti-metas

- Visual de IA genérica (violeta, neon, blur, emoji) — a paleta do Nextrap é verde/cobre/escuro, definida pelo autor.
- Sprite com fundo branco visível sobre a área transparente da janela.
- Copiar expressões, nome, falas ou traços do Capri/HandUnit/Glitchtrap/Monika.

## Restrições

- Tauri 2 + React/TypeScript; janela transparente, `alwaysOnTop`, sem decoração; 220×260 (glifo) e 420×520 (painel).
- Assets entregues pelo autor como PNG com **fundo transparente**, sem texto, em `src/assets/nextrap/v1/`.
- Nenhuma dependência nova.Frames e manifesto são dados; troca de frame é feita no frontend com as funções puras já testadas de `terminal.ts`.
- O manifesto segue o padrão estudado do CapriCore em forma reduzida: `frames[]` com `id`, `file`, `anchor`, `bounds`, `sha256`, e um `version`.

## Abordagens consideradas

| Abordagem | Trade-off |
|---|---|
| **A — frames estáticos + CSS por estado (escolhida)** | Determinístico, leve, sem dependência de vídeo; usa os 9 PNGs que já existem. |
| B — vídeo gerado pelo Gemini Web | Mais "vivo", mas loop imperfeito, peso e dificuldade de sincronizar com streaming. |
| C — Live2D / modelo de camadas | Expressivo, mas exige arte e ferramenta diferentes; fora de escala agora. |

## Desenho proposto

1. **Pacote:** `src/assets/nextrap/v1/` com os PNGs e `manifest.json`. Cada entrada: `id`, `file`, `anchor` (ponto de referência para o balão), `bounds` (área segura do rosto), `sha256`.
2. **Mapeamento de estados** (my call, corregível):
   - `idle` → frame neutro/olhos verdes;
   - `listening` → frame de olhos suaves/felizes;
   - `speaking` → frame com boca aberta;
   - `error` → frame de glitch/roxo;
   - frames de pensamento e carinho ficam disponíveis para eventos futuros.
3. **Composição:** sprite do Nextrap como camada de fundo da janela; terminal da F6.1 reposicionado sobre a região do peito/abdômen, com `bounds` do rosto preservadas. O ponteiro da saída aponta para o personagem, não para um retângulo solto.
4. **Código:** módulo `src/lib/avatar.ts` com `frameFor(state: TerminalState): string` e `manifestFor(...)` puro, testados em Vitest; `App.tsx` usa o frame escolhido; `App.css` posiciona o sprite e a saída. Backend e IPC não mudam.
5. **Verificação:** teste Vitest lendo o manifesto com `node:fs` e conferindo cada `sha256`; teste de `frameFor` para os quatro estados; smoke visual com o autor.
6. **Licença:** arquivo `src/assets/nextrap/LICENSE.md` escrito pelo autor declarando os termos dos assets; o código do projeto segue licença separada.

## O que fica para o autor decidir

- Confirmar o mapeamento dos estados (principalmente qual frame usar em `error`).
- Enviar os 9 PNGs como arquivos com fundo transparente e autorizar o nome de cada um no manifesto.
- Declarar a licença dos assets.

## Próximos passos após aprovação e recebimento dos PNGs

1. Validar transparência, tamanho e hashes; escrever o manifesto.
2. Testes primeiro (`frameFor`, hashes), depois integração no `App.tsx`/`App.css`.
3. Smoke visual e ajuste das âncoras com o autor.
