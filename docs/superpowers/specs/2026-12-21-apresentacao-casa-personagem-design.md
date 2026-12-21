# Emenda — apresentação "casa do personagem"

**Data:** 2026-12-21
**Status:** aprovado pelo autor (abordagem A)
**Emenda ao:** `2026-12-20-f6-2-nextrap-presenca-design.md`

## Motivo

A screenshot atual mostra o Nextrap reduzido a um quadro ao lado de um terminal grande. Isso inverte a hierarquia: parece app de chat com um sticker, não um companheiro. O autor pediu para extrair o princípio do CapriCore sem copiar nada dele.

## O que se extrai do CapriCore (interação, não arte)

- O personagem é o centro; a janela é moldada ao redor dele.
- A resposta aparece como fala flutuante e curta perto do personagem, com seta para revelar mais.
- O campo de entrada é uma linha discreta.
- O histórico completo abre sob demanda, não fica sempre exposto.
- Controles são uma barra fina, não um painel.

## Decisão

1. **Nextrap preenche a janela** (`object-fit: cover`, ancorado no topo) nos dois modos.
2. **Bolha curta junto ao rosto** com ponteiro apontando para ele, mostrando a última fala (`previewFor`).
3. **Input de uma linha** logo abaixo da bolha, sempre disponível — inclusive no glyph.
4. **Histórico completo sob demanda:** botão "conversa" abre/fecha uma camada de log dentro da janela.
5. **Controles finos:** "abrir painel"/"recolher" e "conversa"; `model-row` passa a aparecer só dentro do histórico.
6. Nada de arte, voz, nome, layout de pixel ou animação do Capri/FNAF/DDLC.

## Não-metas desta emenda

- Click-through, arrastar/carinho, janela sem caixa (fatia futura).
- Avatar Control Protocol, voz, TTS.
- Trocar sprite ou licença (MIT do autor mantida).

## Verificação

- Testes existentes (`pnpm test:all`, `cargo test`) permanecem verdes.
- Smoke visual com o autor: glyph com bolha + input; painel com personagem grande; botão "conversa" abrindo/fechando o histórico.
