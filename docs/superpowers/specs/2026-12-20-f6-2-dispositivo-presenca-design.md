# F6.2 — Presença como dispositivo (design curto)

**Data:** 2026-12-20
**Status:** proposto — aguardando aprovação do autor

## Intenção

A F6.1 entregou o terminal falante, mas o autor sente que ainda não há presença: parece um painel de chat, não um companheiro. A F6.2 dá ao I.A um **corpo de aparelho**: ele não é uma criatura com corpo biológico, e sim um **dispositivo portátil/keypad** que orienta quem está na mesa. A referência visual do autor é um aparelho com dois olhos acima de uma tela, grade lateral e base — a inspiração é o **formato simples**, não o desenho original.

## Metas

- Um sprite original do dispositivo, com olhos sobre a tela, grade lateral e base, na paleta do projeto.
- A saída do terminal passa a acontecer **dentro da tela do dispositivo**, não num retângulo solto.
- Três estados reaproveitados da F6.1: repouso, escutando, falando — visíveis no brilho dos olhos e no cursor.
- Nenhum asset de terceiros no repositório público.

## Não-metas

- Copiar o aparelho das imagens de referência: nem cor amarela, nem olhos idênticos, nem etiqueta "MIKE", nem teclado igual, nem falas, nem nome do personagem de origem.
- Voz, música, ações no PC, Discord/Spotify, celular nativo.
- Corpo biológico/criatura; o "corpo" é o chassis do aparelho.
- Sprite sheet com vários quadros nesta fatia: os estados saem de CSS sobre um único sprite.

## Anti-metas

- Visual genérico de IA: violeta, glow neon, blur de SaaS, emoji.
- Dois elementos desconectados (aparelho aqui, texto ali) sem relação visual clara.

## Restrições

- Stack: Tauri 2 + React/TypeScript. Janela transparente, `alwaysOnTop`, sem decoração; 220×260 no glifo e 420×520 no painel.
- Paleta fixa: tinta quente `#14120f`, osso `#e8dfd0`, cobre `#c88a4a`, verde salva `#8fae8a`.
- O sprite é **original**, gerado para este projeto, e entra no git como asset nosso. Imagens de referência de terceiros permanecem em `local-assets/`, ignorada.
- Os estados vêm de `terminalState(busy, focused)` (F6.1); nenhum novo comando IPC.

## Abordagens consideradas

| Abordagem | Trade-off |
|---|---|
| **A — janela é o dispositivo** | Simples, reaproveita o terminal; menos "companion solto". |
| B — dispositivo flutuante + painel separado | Mais perto do Capri, mas dois elementos para posicionar. |
| C — HUD sobreposto | Leve, mas sem ideia de aparelho físico. |
| **D — sprite do aparelho como fundo da janela, terminal sobre a tela (escolhida)** | Mantém um único objeto na mesa e dá corpo ao terminal, com integração simples por CSS. |

## Desenho proposto

1. **Sprite:** `src/assets/ia-device.png`, original, com olhos simples sobre uma tela escura vazia, grade lateral e base curta. Gerado com as imagens do autor apenas como referência de forma; paleta tinta/cobre/salva; fundo transparente; sem texto.
2. **Composição:** o sprite ocupa o fundo da janela; a área `.terminal` da F6.1 é reposicionada sobre a região da tela do aparelho, com fundo semitransparente para o desenho aparecer atrás. `model-row`, prompt e controles ficam abaixo da tela, dentro do chassis.
3. **Estados:** `data-state` no contêiner já existe. Repouso = olho calmo e cursor lento; escutando = brilho salva quando o prompt tem foco; falando = brilho cobre pulsando enquanto os tokens chegam. Implementado com um overlay CSS sobre os olhos e as classes existentes de cursor/borda.
4. **Tamanho:** o sprite escala com a janela (220×260 e 420×520). A tela do aparelho define a área útil do terminal via variáveis CSS de inset; ajustes finos são feitos após ver o PNG.
5. **Código:** nenhum novo módulo de domínio. Apenas `App.tsx`, `App.css` e o import do asset. Testes existentes (12 Vitest) continuam; `terminalState` já cobre a prioridade dos estados.

## O que fica para o autor confirmar

- Se o sprite gerado serve como corpo, ou se quer ajustes de forma antes da integração.
- Se a tela deve ocupar quase todo o aparelho (como na referência) ou ficar menor para deixar os controles visíveis no chassis.

## Próximos passos após aprovação

1. Conferir o PNG gerado e, se necessário, pedir uma variação.
2. Integrar o sprite em `App.tsx`/`App.css` e ligar os estados.
3. Smoke visual na janela com o autor; só então considerar a F6.2 concluída.
