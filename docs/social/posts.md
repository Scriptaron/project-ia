# Rascunhos de LinkedIn

Rotina: ao concluir cada task ou commit, o mentor gera um texto-base aqui e na conversa. O autor revisa, edita com a própria voz e publica manualmente. Não há publicação automática.

Formato do rascunho: (1) o que mudou, (2) uma decisão técnica e o motivo, (3) um erro encontrado e a lição, (4) próximo passo, (5) uma pergunta para a rede.

## 2026-12-16 — Task 1: fundação e domínio

Comecei um projeto pessoal que quero transformar em portfólio: o I.A, um companheiro de desktop local-first, inspirado num conceito que sempre me chamou atenção — um personagem que vive na tela junto com você.

A primeira decisão não foi Visual, foi arquitetura: Tauri 2 com Rust no núcleo e React/TypeScript na interface. Não porque é moda, mas porque quero uma fronteira explícita entre interface e regra de negócio. O domínio em Rust não conhece Tauri, SQLite nem HTTP — e isso me permite testar sem abrir janela, webview ou banco.

Primeira entrega: o tipo `Settings`, a trait `SettingsStore` e um teste que verifica os valores padrão. Parece pequeno, mas foi justamente aí que eu errei e aprendi. Declarei o módulo no `lib.rs` sem criar o `domain/mod.rs`, e o `cargo test` reportou "ok" com **zero testes**. Resultado verde que não testa nada é pior que resultado vermelho.

Corrigi, escrevi o teste antes da implementação e agora ele passa de verdade. Também registrei a decisão num ADR e criei um documento de acompanhamento, porque contexto perdido custa mais caro que código mal escrito.

Repositório: github.com/Scriptaron/project-ia

Próximo passo: persistir as configurações em SQLite, com os testes escritos antes do código.

Quem também está aprendendo Rust/Tauri: como você estrutura o domínio antes de escolher o framework?
