# F6 — Terminal falante com personalidade (design curto)

**Data:** 2026-12-20
**Status:** proposto (revisado após conversa com o autor) — aguardando aprovação

## Intenção

O projeto tem duas inspirações: o **CapriCore**, que mostrou que um companheiro pode viver na mesa, e o **HandUnit**, que mostrou uma ideia diferente e igualmente atraente — um *terminal* que conversa com você e, no futuro, mexe no computador. O autor também gosta de personas como Glitchtrap e Monika, e quer poder "colocar a personalidade" no assistente.

A F6 deve entregar essa presença: não um painel de chat comum, mas um **terminal que responde com personalidade**, com identidade visual própria. A semelhança com as inspirações é de ideia e composição — não de arte, voz, nome ou falas copiadas.

## Metas

- Interface em forma de terminal: saída de texto, prompt com cursor, monoespaçado, respostas chegando token a token.
- Persona trocável por **manifesto de dados** (nome, tom, saudação, instruções) — nunca código executável.
- Três estados visuais ligados ao que o app já faz: repouso, escutando (campo em foco), falando (streaming).
- Espaço para testes privados com imagens de referência, **fora do repositório público**.

## Não-metas

- Voz, reconhecimento de fala, reação a música, Discord/Spotify, Quest, pontos.
- Ações no computador (isso é uma fase futura separada, F7, com allowlist e confirmação).
- Personas que possam se autoautorizar, alterar limites ou ganhar permissões sozinhas.
- Celular nativo.
- Copiar sprites, vozes, falas ou nomes do CapriCore, FNAF, DDLC ou qualquer obra de terceiro.

## Anti-metas

- Visual de "IA genérica": violeta, glow neon, blur de SaaS, emoji.
- Um retângulo de chat com ícone decorativo — isso é o que já existe hoje.
- Publicar arte de terceiros no repositório público.

## Restrições

- Tauri 2 + Rust + React/TypeScript; uma janela transparente, `alwaysOnTop`, sem decoração; tray nativo.
- Repositório público: `https://github.com/Scriptaron/project-ia`. Qualquer asset commitado precisa ser autoral ou licenciado para redistribuição.
- Personas são dados; o motor não muda quando a persona muda.
- A cena padrão continua sendo I.A solto na mesa; empoleirar em janelas é capacidade opcional futura.
- Placeholders de terceiros ficam em pasta **local e ignorada pelo git**; nenhum código da F6 depende deles.

## Abordagens consideradas

| Abordagem | Trade-off |
|---|---|
| **A — terminal autoral (monoespaçado + prompt + mark)** | Leve, sem direitos de terceiros, combina com o streaming já pronto. Não tem um "personagem" desenhado, mas tem presença e voz próprias. **Recomendada.** |
| B — sprite original desenhado pelo autor | Mais personalidade; exige arte feita por você e quadros para os estados. Boa evolução depois do terminal. |
| C — imagens de terceiros commitadas | Rápido de testar, mas coloca IP alheio no repo público. **Rejeitada** — os placeholders ficam apenas locais. |

## Desenho proposto (decisões do mentor, corregíveis)

1. **Composição:** janela sem caixa; área de saída com o texto do assistente aparecendo como saída de terminal; linha de prompt com cursor; controles mínimos.
2. **Paleta:** tinta quente, osso, cobre, verde salva — a já aprovada. O cobre marca o cursor e o acento da persona; o salva indica presença.
3. **Presença:** um `mark` original e pequeno — um colchete/cursor estilizado, não um rosto. A "personalidade" vem do manifesto e do jeito de responder, não de uma imagem copiada.
4. **Estados:** repouso (cursor piscando devagar), escutando (campo em foco, cursor mais rápido), falando (token chegando na saída). Derivados de sinais que já existem (`busy`/streaming e foco do input).
5. **Persona manifesto:** arquivo de dados com `id`, `name`, `greeting`, `tone`, `instructions`. Exemplo enviado no repo é **original** (I.A). Personas inspiradas em personagens de terceiros ficam na pasta local ignorada, para uso pessoal.
6. **Placeholders privados:** pasta `local-assets/` (a ser ignorada no `.gitignore`) onde o autor pode colocar imagens de referência para testar. Nada do código as carrega nesta fatia.
7. **Nome:** manter I.A provisório; nome definitivo segue como ADR separado.

## O que fica para o autor decidir

- Se o terminal autoral com `mark` de cursor é a presença que você quer, ou se prefere que eu desenhe um símbolo diferente.
- Qual persona original usamos como exemplo no repo (o I.A padrão serve por enquanto?).

## Próximos passos após aprovação

1. Adicionar `local-assets/` ao `.gitignore` (junto com a alteração `.env` que é sua).
2. F6.1 — terminal visual: saída, prompt, cursor e estados.
3. F6.2 — manifesto de persona e carregamento a partir de dados.
4. F6.3 — validação visual com você na janela e ajustes.
5. Depois: mover `src-tauri/target` para o D e seguir com persistência do histórico.

*Nota: a ordem "spec → mover target → F6" foi aprovada por você; este documento é o passo 1, revisado para o conceito de terminal.*
