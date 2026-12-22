# Persistência da conversa (design curto)

**Data:** 2026-12-21
**Status:** aprovado pelo autor

## Intenção

Hoje a conversa vive só em memória: some ao reiniciar e cresce sem limite. O I.A precisa lembrar o que foi dito na sessão anterior, com um teto simples de contexto.

## Metas

- Salvar mensagens no mesmo `settings.db`, em tabela `messages(id, role, content)`.
- Restaurar o histórico no startup para `AppState.conversation`.
- Limitar a 50 mensagens mais recentes, apagando as antigas.
- Expor `conversation_get` e `conversation_clear` via IPC, com botão "limpar conversa" no histórico.

## Não-metas

- Criptografia do histórico (será local, como as configurações).
- Anexos, imagem, busca, resumo automático.
- Limite por tokens ou por modelo — o teto é fixo em mensagens.
- Trocar persona e limpar conversa automaticamente (futuro).

## Restrições

- Domínio puro: trait `ConversationStore`, infra implementa com `rusqlite` (padrão `SettingsStore`).
- `ProviderError` continua com as três variantes atuais.
- Erro de provider não inventa resposta: mensagem do usuário fica salva, assistente não.
- Nenhuma dependência nova.

## Decisões

1. Tabela `messages` criada com `CREATE TABLE IF NOT EXISTS` em `SqliteConversation::new`.
2. `Conversation::from_messages(Vec<Message>)` e `Conversation::clear()` no domínio.
3. `ConversationStore::{load, append, clear}` — `append` aplica o limite de 50 com `DELETE` das mais antigas.
4. Startup carrega `store.load()` para dentro do `Mutex<Conversation>` existente.
5. Comandos de chat persistem usuário imediatamente e assistente após sucesso.
6. Frontend carrega `conversation_get()` no mount e mostra botão "limpar conversa" no histórico.

## Verificação

- Testes de round-trip, legacy (banco sem tabela) e limite de 50.
- `cargo test`, `pnpm test:all`, `pnpm build`, `cargo fmt --check`.
- Smoke visual: enviar mensagem, reiniciar, histórico presente; botão limpar zera.
