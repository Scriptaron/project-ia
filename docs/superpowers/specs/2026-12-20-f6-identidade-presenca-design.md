# F6 — Identidade visual e presença (design curto)

**Data:** 2026-12-20
**Status:** proposto — aguardando aprovação do autor

## Intenção

Hoje o I.A é uma janela de chat bem-acabada com um mark de CSS. O projeto proposto é um **companion que vive na mesa**: o personagem é o centro, a fala flutua ligada a ele, e a interface desaparece. É a diferença entre "abrir um app" e " alguém estar ali".

O objetivo da F6 é fechar essa diferença com **arte e comportamento próprios**, sem reutilizar personagem, sprite, animação, voz, nome ou personalidade do CapriCore. A semelhança buscada é de **composição e sensação**, não de cópia.

## Metas

- Um corpo/presença original na janela transparente, com identidade visual própria.
- Bolha de fala ancorada nesse corpo (o ponteiro aponta para alguém).
- Três estados visuais ligados ao que o app já faz: repouso, falando (durante o streaming), escutando (campo em foco).
- Continuar local-first: nada de rede, telemetria ou assets de terceiros.

## Não-metas

- Voz, fala, reconhecimento de música, ações no PC, Discord/Spotify, Quest, pontos.
- Personas executáveis, allowlist, permissões de ferramentas.
- Celular nativo.
- Copiar ou "refazer" o sprite do Capri, nem aproximar-se da paleta/personagem dele.

## Anti-metas (o que tornaria isso um fracasso)

- Parecer um gerador de UI genérico: violeta, glow neon, blur de SaaS, emoji.
- Um retângulo de chat com um ícone decorativo colado — isso é o que já temos, não é presença.
- Arte que o autor não queira manter.

## Restrições

- Stack atual: Tauri 2 + Rust + React/TypeScript. Uma janela webview transparente, `alwaysOnTop`, sem decoração, tray nativo.
- Clean-room: qualquer arte precisa ser criada para este projeto, com direitos claros. O README atual do CapriCore diz código GPL-3.0-only e arte/vozes em termos separados — não vamos usar nada disso.
- A cena padrão é **I.A solto no desktop** (cena B). Empoleirar-se em janelas continua sendo capacidade opcional da persona, não comportamento base.
- Nenhuma dependência nova sem necessidade; SVG/CSS são suficientes para o primeiro protótipo.

## Abordagens consideradas

| Abordagem | Trade-off |
|---|---|
| **A — glifo vetorial animado (SVG/CSS)** | Sem assets externos, leve, fácil de animar e versionar. Menos "personagem" do que um sprite desenhado, mas suficiente para provar presença. **Recomendada para o MVP.** |
| B — sprite sheet desenhado pelo autor | Mais personalidade e expressividade; exige arte feita por você e um formato de quadros/estados. Boa evolução depois do protótipo. |
| C — arte gerada por modelo de imagem | Rápido, mas tende ao visual genérico que estamos evitando e tem direitos ambíguos. **Descartada** salvo pedido explícito seu. |

## Desenho proposto (decisões do mentor, corregíveis)

1. **Forma:** um pequeno corpo geométrico flutuante — um losango com um núcleo luminoso contido, ecoando o mark atual. Não é humanoide, não lembra o Capri.
2. **Paleta:** a já escolhida — tinta quente, osso, cobre e verde salva. O cobre é o acento do núcleo; o salva marca presença.
3. **Composição:** janela sem caixa; o corpo fica na borda inferior; a bolha de fala fica acima, com o ponteiro apontando para o corpo; controles mínimos abaixo.
4. **Estados:**
   - repouso: leve "respiração" (escala/opacidade sutil);
   - falando: núcleo pulsa enquanto os tokens chegam via `Channel`;
   - escutando: o campo em foco contrai levemente o anel.
5. **Ligação:** os estados vêm de sinais que o app já tem (`busy`/streaming e foco do input). Nenhum novo comando IPC é necessário para o protótipo.
6. **Nome:** manter I.A provisório nesta fatia. Nome definitivo continua como ADR separado.

## O que fica para o autor decidir

- Quem cria a arte do protótipo: eu ajudo com SVG/vetor original, ou você desenha e eu integro.
- Se a forma geométrica proposta serve, ou se você quer outro conceito (sem referência direta ao Capri).

## Próximos passos após aprovação

1. F6.1 — protótipo vetorial do corpo e dos três estados, integrado à janela.
2. F6.2 — bolha ancorada ao corpo e ajuste da composição sem caixa.
3. F6.3 — validação visual com você (smoke na janela) e ajustes.
4. Só depois: mover `src-tauri/target` para o D e seguir com persistência do histórico.

*Nota: a ordem "spec → mover target → F6" foi aprovada por você; este documento é o passo 1.*
