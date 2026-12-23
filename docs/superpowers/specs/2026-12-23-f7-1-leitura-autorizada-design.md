# F7.1 — Leitura autorizada de arquivos (design curto)

**Data:** 2026-12-23
**Status:** aprovado pelo autor (escopo A)

## Intenção

Dar o primeiro passo de "o I.A pode mexer no meu computador" sem abrir superfície de dano: ele pode **ler** arquivos e listar pastas que o próprio usuário autorizou explicitamente. Nada é escrito, movido, deletado ou executado.

A inspiração é o modelo de consentimento do CapriCore (escopo explícito, revogável), não a implementação nem a lista de ferramentas dele.

## Metas

- Allowlist global de pastas, pertencente ao usuário e persistida localmente.
- Diálogo nativo para adicionar pasta (`rfd` ou API do Tauri) e comando para revogar.
- Duas ferramentas de leitura: `list_dir` e `read_file`, ambas confinadas às pastas autorizadas.
- Confirmação visível antes de cada leitura, com o caminho exibido.
- Indicador de que uma ferramenta está em uso, com botão/cancelamento.

## Não-metas

- Escrita, criação, renomeação, exclusão, execução de processos.
- Controle de janelas, cliques, teclado, captura de tela, microfone, música.
- Ferramentas definidas por persona ou código carregado de manifesto.
- Acesso a segredos do sistema (keychain, credenciais, `.env`, chaves privadas).
- Chamadas de rede a partir da ferramenta.

## Anti-metas

- A persona poder autorizar a si mesma ou ampliar o allowlist.
- Caminhos relativos, `..`, symlinks ou junções que escapem da pasta permitida.
- Leitura silenciosa sem o usuário ver qual caminho foi acessado.

## Restrições

- Tauri 2 + Rust; nenhuma persona pode alterar o allowlist — apenas comandos explícitos do usuário pela UI.
- Allowlist guardada em `app_data_dir` (JSON ou tabela no `settings.db`), separada de `persona.json`.
- Toda operação valida o caminho **canonizado** contra as raízes canonizadas (`canonicalize`), não comparação de strings.
- Tamanho máximo de arquivo lido (ex.: 256 KiB) e limite de linhas/entradas para não travar a UI.
- Bloquear nomes sensíveis (`.env`, `*.key`, `*.pem`, `id_rsa`, credenciais) mesmo dentro de pasta autorizada.
- Todo comportamento novo com teste que falha antes da implementação.

## Decisões de arquitetura

1. Trait `FileAccess` no domínio, com `allowed_roots()`, `grant(path)`, `revoke(path)`, `list(path)`, `read(path)`.
2. Infra `LocalFileAccess` implementa com `std::fs::canonicalize`, checagem de prefixo de componentes (não `starts_with` de string) e lista de nomes bloqueados.
3. Comandos IPC: `file_access_roots`, `file_access_grant`, `file_access_revoke`, `file_access_list`, `file_access_read`.
4. O modelo **não** chama ferramentas automaticamente; a UI interpreta uma intenção explícita do usuário (botão "anexar pasta/arquivo" ou comando `/ler <arquivo>`) e confirma antes. Isso evita prompt injection fazer leitura sem consentimento.
5. Registro local de cada leitura em `logs/ia.log` com o caminho (sem conteúdo), já passando pela redação existente.

## O que fica para o autor decidir

- A forma de disparo na UI: botão "anexar arquivo" (mais simples) ou comando `/ler` no chat.
- Se a confirmação deve ser por leitura ou uma vez por sessão por pasta.

## Próximos passos após aprovação

1. Spec de protocolo de ferramentas (se o modelo passar a solicitar leituras) — separado desta fatia.
2. Plano de implementação com TDD.
