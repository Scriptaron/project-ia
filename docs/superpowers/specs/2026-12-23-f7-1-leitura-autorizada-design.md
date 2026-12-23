# F7.1 — Leitura autorizada de arquivo (design curto)

**Data:** 2026-12-23
**Status:** aprovado pelo autor (escopo A, disparo por botão, confirmação por leitura)

## Intenção

Primeiro passo de "o I.A pode mexer no meu computador", sem abrir superfície de dano: o usuário escolhe **um arquivo** no diálogo nativo, vê o caminho e confirma; o app lê e anexa o conteúdo à mensagem seguinte. Nada é escrito, movido, deletado ou executado.

A inspiração é o modelo de consentimento do CapriCore (escopo explícito, revogável), não a implementação nem a lista de ferramentas dele.

## Metas

- Botão "anexar arquivo" no prompt; diálogo nativo de seleção de arquivo.
- Tela de confirmação mostrando o **caminho completo** antes de ler.
- Leitura confinada a um único arquivo, com limite de tamanho (256 KiB) e bloqueio de nomes sensíveis.
- Conteúdo anexado à mensagem enviada ao modelo, com indicação visual do arquivo anexado.
- Registro local do caminho lido em `logs/ia.log` (sem conteúdo), passando pela redação existente.

## Não-metas

- Escrita, criação, renomeação, exclusão, execução de processos.
- Controle de janelas, cliques, teclado, captura de tela, microfone, música.
- Allowlist persistente de pastas, comandos `/ler`, parser de intenção no chat.
- Ferramentas definidas por persona ou código carregado de manifesto.
- Acesso a segredos do sistema (keychain, credenciais, `.env`, chaves privadas).
- Chamadas de rede a partir da ferramenta.

## Anti-metas

- A persona poder autorizar a si mesma ou ampliar acesso.
- Leitura silenciosa sem o usuário ver qual caminho foi acessado.
- Conteúdo de arquivo vazando para logs.

## Restrições

- Tauri 2 + Rust; nenhuma dependência de plugin de diálogo sem justificativa — preferir `rfd` se necessário, ou comando Rust com `rfd`.
- Função pura no domínio valida o caminho e o tamanho antes de qualquer I/O.
- Bloqueio por nome do arquivo e extensão: `.env`, `*.key`, `*.pem`, `id_rsa`, `*.p12`, `*.pfx`, `credentials*`.
- Todo comportamento novo com teste que falha antes da implementação.

## Decisões

1. `FileGuard` no domínio: `validate(path: &Path, size: u64) -> Result<(), FileError>` puro, testável.
2. Comando `file_pick` abre o diálogo nativo e devolve `{path, name}` (sem ler conteúdo).
3. Comando `file_read` recebe o caminho, reaplica `FileGuard`, lê e devolve `{name, content}`, logando só o caminho.
4. Frontend: anexo mostra `nome do arquivo`, pede confirmação com o caminho completo, e ao enviar concatena o conteúdo à mensagem do usuário com um marcador textual claro (`[arquivo: nome]\n<conteúdo>`).
5. O modelo nunca dispara a leitura sozinho; não há tool-calling nesta fatia.

## Próximos passos após aprovação

1. Plano de implementação com TDD.
2. F7.2 separada: allowlist persistente de pastas e tool-calling com confirmação.
