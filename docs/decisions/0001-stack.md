# 0001 — Stack Tauri 2 + Rust

- Data: 2026-12-16
- Status: aceito

## Contexto

O I.A (nome provisório) é um projeto pessoal de aprendizagem e portfólio: um companheiro desktop local-first, na mesma ideia do Capri Desktop, mas com identidade própria. Não reutilizamos código, arte, personagem, voz ou nome do projeto original.

O app fica aberto o dia todo, precisa de presença discreta no desktop, fronteira de confiança explícita entre interface e lógica, e capacidade de crescer para outras plataformas sem reescrever o núcleo. Quem implementa é o autor do projeto; a orientação é externa.

## Decisão

Usar **Tauri 2**, com **Rust** no núcleo, **React + TypeScript** na interface, **SQLite** na persistência local e um provider de IA local (Ollama/llama.cpp) acessado por HTTP.

O domínio (`Settings`, `StoreError`, `SettingsStore`, e futuramente `Conversation`, `MemoryRecord`, `Persona`, `TrustLadder`, `AiProvider`) é puro: não conhece Tauri, SQLite nem HTTP. A infraestrutura implementa traits definidos no domínio. A comunicação frontend ↔ core usa comandos IPC tipados e eventos.

## Alternativas consideradas

- **.NET 10 + Avalonia:** melhor integração Win32 direta e possibilidade de estudar o código `cross/` do Capri. Preterida porque a fronteira de confiança é implícita e porque seria próxima demais da stack do projeto de referência. Continua sendo fallback legítimo se o custo de aprender Rust atrapalhar.
- **Electron:** ecossistema de UI maduro, mas consumo de memória maior e superfície de permissões mais ampla — desadequado para um companheiro sempre ativo.

## Consequências

Positivas: instalador pequeno, baixo consumo em repouso, capabilities por janela, testes de domínio sem runtime, possibilidade de trocar adaptadores sem mexer nas regras.

Negativas: duas linguagens (Rust e TypeScript), dependência do WebView2 no Windows, necessidade de um pouco de código Win32 (P/Invoke) para overlay transparente e hotkeys globais quando esses recursos entrarem.

Fora do escopo desta decisão: mobile nativo, chamadas de voz, ações no PC, marketplace de personas e execução de código de terceiros.
