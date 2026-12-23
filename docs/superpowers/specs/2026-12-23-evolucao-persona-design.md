# Evolução da persona (design curto)

**Data:** 2026-12-23
**Status:** aprovado pelo autor

## Intenção

A persona já existe como manifesto de dados (`persona.json`), mas `tone` é ignorado, a escrita não é atômica e não há forma de editar sem abrir o arquivo à mão.Esta fatia fecha esses três pontos sem mudar a arquitetura.

## Metas

- `tone` composto na mensagem `system` junto com `instructions`.
- Escrita atômica de `persona.json` (temporário + rename na mesma pasta).
- Formulário simples dentro do painel "conversa" para editar `name`, `greeting`, `tone` e `instructions`, salvando via `personaSet`.

## Não-metas

- Personas executáveis, plugins, código carregado de manifesto.
- Seletor de múltiplos arquivos de persona ou importação de personas de terceiros.
- Avatar Control Protocol (marcadores na resposta do modelo).
- Autoautorização, elevação de permissões ou alteração de limites pela persona.

## Restrições

- Persona continua sendo **dados**, nunca código; `persona_set_impl` continua validando `name` não vazio.
- Nenhuma dependência nova.
- Todo comportamento novo entra com teste que falha antes da implementação.

## Decisões

1. Função pura `system_prompt(persona: &Persona) -> Option<String>`: junta `instructions` e `Tom: <tone>` se ambos/qualquer um não estiver vazio; `None` se os dois estiverem em branco.
2. `JsonPersonaStore::save` escreve `<arquivo>.tmp` e renomeia; em caso de erro limpa o temporário.
3. Formulário colapsável em "conversa" (`persona` / editar), com botão salvar e mensagem de erro visível; `personaGet` já roda no mount, `personaSet` já existe no IPC.
