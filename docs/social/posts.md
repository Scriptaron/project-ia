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

## 2026-12-17 — Task 2: persistência em SQLite

Task 2 concluída: as configurações do I.A agora sobrevivem ao fechar do app.

A decisão de arquitetura se repetiu de propósito: a trait `SettingsStore` continua no domínio, e quem a implementa é a infraestrutura (`SqliteSettings`). O domínio ainda não sabe que existe SQLite. Salvo o `Settings` como JSON numa tabela com uma linha só, usando `ON CONFLICT` para atualizar em vez de duplicar.

O detalhe que mais me ensinou foi o "primeiro acesso". Não existe linha ainda na primeira execução — e isso não pode ser erro. Usei o `optional()` do `rusqlite` para transformar "nenhuma linha" em `None` e devolver os valores padrão. Corpo de teste novo confirmando isso antes de eu escrever a implementação.

Teve um erro novo também: o compilador avisou que `temp_db` nunca era usada. O motivo é que o helper estava fora do módulo `#[cfg(test)]`, então entrava no build normal do app. Mover para dentro do módulo de testes resolve — e é um bom lembrete de que código de teste que vaza para o build de produção é ruído.

Agora são 4 testes passando: 1 do domínio, 3 da persistência.

Próximo passo: expor comandos IPC (`ping`, `settings_get`, `settings_set`) com funções puras testáveis por trás.

Quando vocês implementam um store local: primeiro acesso deve devolver valor padrão em silêncio ou avisar o usuário?

## 2026-12-17 — Task 3: comandos IPC

Task 3 concluída: o frontend já consegue chamar o Rust. São três comandos — `ping`, `settings_get` e `settings_set`.

O padrão que segui de novo foi separar a lógica da casca. Escrevi `settings_get_impl` e `settings_set_impl` como funções normais, testei com um `FakeStore` e um `FailingStore`, e só depois coloquei o `#[tauri::command]` em cima. Resultado: os testes rodam sem abrir janela, sem webview e sem banco. O comando virou uma casca de duas linhas.

A trait `SettingsStore` que criamos na primeira task pagou o preço aqui: troquei o SQLite por um store falso nos testes sem mexer em nada do domínio. É exatamente o tipo de decisão que parece excesso no começo e depois devolve o investimento.

O erro de hoje foi mais humilhante: cinco erros de compilação porque faltavam imports no `lib.rs`. O pior foi `app.path()` e `app.manage()` — o método "não existia" porque a trait `Manager` não estava no escopo. Em Rust, método de trait só existe depois que você importa a trait. O compilador avisa, mas é fácil ignorar o `help:` quando a lista de erros é grande.

Agora são 8 testes passando. Próximo passo: redação de segredos em log, antes de qualquer chamada de rede entrar.

Vocês também já caíram no erro de esquecer `use tauri::Manager;`?

## 2026-12-17 — Task 4: logs sem segredos

Task 4 concluída: antes de escrever qualquer linha de log, o app redige chaves de API e tokens Bearer.

A decisão foi fazer a redação como uma função pura, `redact(&str) -> String`, testada separadamente de quem escreve o arquivo. Os testes fixaram duas coisas: a chave `sk-...` desaparece, e o token `Bearer ...` desaparece — mas a palavra "Bearer" fica, para o log continuar dizendo o que aconteceu sem revelar o valor.

Sobre a escrita em si: o `log` recebe o diretório como parâmetro em vez de descobrir o caminho sozinho. É a mesma disciplina da trait `SettingsStore` — quem decide onde fica é o `lib.rs` (o `app_data_dir`), quem escreve é a infraestrutura. E falha em silêncio: se não der para abrir o arquivo, o app continua rodando. Logging nunca deve ser a razão de um crash.

Duas regex resolvem o caso grande, mas não são garantia — é redução de risco. Ainda vale manter segredo fora do frontend e a nuvem desligada até existir consentimento explícito.

Agora são 10 testes passando. Próximo passo: janela transparente, bandeja e os primeiros testes de frontend.

Vocês redigem segredos antes de logar ou confiam que ninguém vai logar o que não deve?

## 2026-12-17 — Task 5: janela, bandeja e ponte completa (F1 concluída)

F1 fechada. O I.A agora abre numa janela pequena, transparente e sempre no topo, com ícone na bandeja para Abrir e Sair. A ponte React ↔ Rust está completa: `ping`, leitura e escrita de configuração.

No frontend, escrevi `src/lib/ipc.ts` com três funções tipadas e os testes antes da implementação, mockando `invoke`. É o mesmo desenho de sempre: contrato primeiro, framework depois. quando o `pnpm test` mostrou 3 testes passando, o resto foi só ligar os botões.

O dia teve dois erros que valem registrar. O primeiro foi o módulo `tray` do Tauri "não existir" — na verdade existia, mas escondido atrás da feature `tray-icon`. O segundo foi uma vírgula faltando no `package.json`, que impediu a instalação do Vitest e gerou um erro de parse em outro arquivo. Esses dois mostram como mensagens de erro apontam para o sintoma, não sempre para a causa.

Teve também um aviso do Windows: o Smart App Control bloqueou um build script recém-gerado pelo Cargo. O histórico de proteção estava vazio e não havia detecção de malware — era política, não infecção. O build voltou a funcionar sem eu desativar nada. Segurança intacta.

Agora são 10 testes Rust e 3 testes de frontend passando. Próxima fase: conversa com provider local.

Quando um erro de compilação aparece, vocês costumam ler a primeira linha ou o `help:` do compilador?

## 2026-12-17 — F2 fatia 1: domínio da conversa

Comecei a fase de conversa pelo lugar menos empolgante e mais importante: o domínio.

Criei `Message` (quem falou e o quê), `Conversation` (a sequência) e a trait `AiProvider`, que recebe o histórico e devolve uma resposta. O caso de uso `send_message` acrescenta a fala do usuário, chama o provider e acrescenta a resposta — e nada disso sabe se um dia será Ollama, Claude ou um objeto falso de teste.

Escrevi dois testes antes da implementação. Um verifica que as duas mensagens entram na ordem certa. O outro verifica que, se o provider falha, a mensagem do usuário fica no histórico mas não entra uma resposta inventada. Parece detalhe pequeno, mas é o tipo de decisão que evita histórico mentiroso depois.

Para testar código assíncrono precisei de Tokio só como dependência de desenvolvimento — o runtime do app é o Tauri. Gosto dessa separação: ferramenta de teste não vira peso no produto.

Agora são 12 testes Rust passando. Ainda não há nenhuma chamada de rede: a próxima fatia implementa o provider Ollama e aí entra HTTP.

Vocês escrevem os testes de erro antes ou depois do caminho feliz?

## 2026-18-12 — F2 fatia 2: provider Ollama

A trait `AiProvider` agora tem uma implementação de verdade: `OllamaProvider` chama `POST /api/chat` em `127.0.0.1:11434`, manda o histórico serializado e lê `message.content` da resposta.

Separei de novo o que é puro do que depende de mundo externo. `parse_reply` recebe o JSON como texto e virou três testes: extrai o conteúdo, rejeita JSON quebrado e rejeita resposta sem `content`. A chamada HTTP em si não tem teste automatizado — ela depende de um servidor rodando e entra no smoke da próxima fatia. Não finjo que está coberto só porque o teste ao lado passou.

Detalhes que importam: timeout de 30 segundos em toda chamada, `error_for_status()` para não tratar 500 como resposta válida, e o modelo passado no construtor em vez de chutar um nome fixo no código.

Tem uma dívida honesta: se o Ollama responder `{"error":"model not found"}` com status 200, meu parser devolve erro de decode em vez de uma mensagem clara. Já está registrado para a próxima fatia, junto com o streaming — por enquanto a resposta vem inteira, com `stream: false`.

Agora são 15 testes passando. Próximo passo: comando de chat, estado da conversa e resposta aparecendo na interface.

Quando vocês separam parsing de transporte, os testes também ficam mais honestos, ou vocês preferem testar o caminho inteiro com um servidor falso?

## 2026-18-12 — F2 fatia 3: conversa na interface (F2 concluída)

A F2 fechou: agora dá para digitar no painel e receber uma resposta do modelo local. O comando `chat_send` pega o estado da conversa, chama o caso de uso `send_message` e devolve o texto. A UI só cuida de desenhar as linhas.

Coloquei provider e conversa no `AppState`. A conversa usa `Mutex` do Tokio, não da std, porque o comando é assíncrono e o guard precisa atravessar um `await` — o mutex da std não é `Send` nesse ponto, e o Tauri exige um futuro `Send`. Pode parecer detalhe de implementação, mas é o tipo de escolha que causa erro de compilação em vez de bug em produção.

Também fechei a dívida do `{"error":"..."}` com HTTP 200: `parse_reply` agora lê o campo `error` e devolve a mensagem do servidor. Antes isso virava um erro de JSON genérico. Mudança pequena, diferença grande na hora de diagnosticar um "model not found".

Três erros apareceram na verificação. O `let model` tinha ficado em escopo de módulo — Rust não permite variável global com `let`. O teste do frontend chamava `chatSend` sem importar. E o helper de teste de configurações quebrou quando `AppState` ganhou campos novos. São erros de fronteira: o teste de domínio não os vê, o compilador vê.

Agora são 19 testes Rust e 4 de frontend passando. Na sequência fiz o smoke de verdade: instalei o Ollama, apontei `OLLAMA_MODELS` para o D (o C tinha só 32 GB livres), baixei o `qwen2.5:0.5b` e chamei `api/chat` com o mesmo payload do provider antes de testar na interface. A resposta apareceu na UI. Agora a frase "funciona" deixou de ser inferência de teste e virou observação.

Streaming fica para a próxima fatia porque muda o contrato do IPC.

Quando vocês mudam uma struct de estado compartilhado, vocês rodam os testes antes ou depois de caçar todos os construtores?

## 2026-18-12 — F2 fatia 4: streaming token a token

A resposta agora aparece surgindo na tela, em vez de chegar inteira de uma vez.

Usei o `Channel` do Tauri em vez de eventos globais: ele é escopado à chamada, entrega em ordem e é tipado. A Promise do `invoke` continua resolvendo no fim (ou rejeitando com erro); o canal só carrega os pedaços. Nada de `listen`/`unlisten` no React, nada de listener sobrando entre chamadas.

No provider, `stream: true` muda o formato da resposta: o Ollama devolve NDJSON, uma linha JSON por token. Separei o parsing por linha numa função pura com quatro testes, e a leitura HTTP usa `Response::chunk()` — sem nova dependência. O buffer existe porque um chunk pode cortar uma linha no meio; só processo linhas completas.

Para não quebrar os fakes, dei à trait `AiProvider` um `ask_stream` padrão que chama `ask` e devolve a resposta inteira como um token. Só o `OllamaProvider` faz override. Foi a decisão que evitou mexer em quatro implementações de teste.

A verificação encontrou uma falha minha no desenho: `dyn FnMut(&str)` com `async_trait` gera lifetimes de empréstimo que não casam entre trait e impl. Troquei o callback para receber `String` por valor e o problema desapareceu. Também apareceram testes escritos fora do módulo de testes e um `useState` trocado por `useRef` — `useRef` não redesenha a interface, então os valores voltaram para estado.

Agora são 25 testes Rust e 5 de frontend passando. Validei o NDJSON com `stream: true` contra o Ollama real; falta só ver a resposta aparecendo na janela.

Vocês preferem streaming com eventos globais ou com canais por chamada?

## 2026-18-12 — Visual: primeira passada (sem "AI slop")

O painel do I.A estava com cara de formulário de navegador: fonte serif, botões cinza, input branco e texto cortado. Fiz uma melhoria pequena só para poder mostrar sem vergonha.

Antes de escolher cor, fui ver o Capri de verdade: o repo `CapriChooms/CapriCore`, o site oficial e o canal com trailer. O que me chamou atenção não foi a arte — não vou copiar nada dela — foi a composição: o personagem é o centro, o texto flutua numa bolha escura com ponteiro, e os controles são quase invisíveis. Era isso que faltava.

Escolhi uma paleta que não gritasse "IA": tinta quente, osso, cobre e verde salva. Sem violeta, sem glow neon, sem blur de SaaS. O ponteiro da bolha e o mark geométrico são forma nossa.

A causa do texto cortado não era a fonte: era um `.panel { width: 560px }` dentro de uma janela de 220 px. O conteúdo transbordava e o navegador desenhava scrollbar. Tirei a largura fixa e deixei tudo caber de verdade.

Não mexi em comando, IPC, domínio nem no Ollama. Continua 25 testes Rust e 5 de frontend passando. Agora dá para postar sem envergonhar.

Vocês também evitam paleta violeta em projeto de IA, ou isso já é moda que passou?

## 2026-20-12 — O erro que dizia "sem conexão" mas não era

Apareceu um `404 Not Found` no `/api/chat` e a interface dizia "Sem conexão com o modelo local". Resolvi investigar em vez de mudar o timeout.

Primeiro, quem estava na porta: `ollama.exe serve`, versão 0.40.24. Depois as rotas: `/api/tags` respondia 200, `POST /api/chat` com `qwen2.5:0.5b` respondia 200, inclusive com streaming. Ou seja, servidor e rota estavam saudáveis.

A diferença estava no pedido. `IA_MODEL` é uma variável por terminal; em uma sessão nova ela não existia, então o app usou o fallback que eu mesmo havia escrito: `llama3.2`. Esse modelo não está instalado — só o `qwen2.5:0.5b`. Um curl com `model: llama3.2` reproduziu exatamente o 404 com o corpo `{"error":"model 'llama3.2' not found"}`.

O pior do erro não era o 404: era a mensagem. O `.error_for_status()` jogava fora o corpo da resposta e minha tradução transformava tudo em `Network`, então um erro de modelo parecia erro de rede. Escrevi o teste do 404 primeiro, vi ele falhar, e só então implementei: nova variante `Server(String)`, leitura do corpo e uma mensagem que diz `Erro do modelo local: HTTP 404: model 'llama3.2' not found`.

Agora são 28 testes Rust passando. A causa em si — o fallback chutar um modelo — ficou registrada como dívida: persistir a escolha é uma mudança maior, em `Settings`, SQLite e IPC.

Quantas vezes vocês já perderam tempo porque a mensagem de erro apontava para a camada errada?

## 2026-20-12 — Desdobramento: streaming conferido na janela

Depois de arrumar a mensagem do erro, voltei ao teste que faltava: abrir o app com o modelo certo e mandar uma mensagem. A resposta apareceu surgindo por partes, token a token, em vez de chegar inteira. O canal do Tauri cumpriu o papel que eu queria: a Promise só resolve no fim, e os pedaços vão chegando pelo caminho.

O botão "abrir painel" ainda não muda nada visível — a janela está fixa em 220×260 e a troca é só de classe CSS. Ficou registrado como próxima task, junto com a persistência do modelo escolhido, que hoje depende de variável de terminal.

Pequena correção de expectativa: validar o JSON da API não é o mesmo que ver a resposta na tela. As duas coisas precisam ser conferidas.

Vocês confiam mais em teste automatizado ou no smoke com os olhos?

## 2026-20-12 — "Abrir painel" agora abre painel de verdade

O botão mudava uma classe CSS e a janela continuava com 220×260. Agora ele chama `setSize()` do Tauri e a janela cresce para 420×520; "recolher" volta ao tamanho de glifo.

Escrevi os dois testes antes da função: um verificando o tamanho do painel, outro o do glifo. Vi falharem porque o módulo não existia, implementei `resizeFor`, e depois vi passarem. A capability `core:window:allow-set-size` não vem no `core:default` — precisou ser adicionada explicitamente ao `capabilities/default.json`.

A verificação aqui foi mista, como quase sempre: teste automatizado prova o contrato, smoke com os olhos prova que a janela realmente muda. Os dois juntos.

Agora são 7 testes de frontend e 28 de Rust passando. Próximo: parar de depender de `IA_MODEL` por terminal.

Quando vocês mexem em janela nativa, confiam no teste unitário ou abrem a janela para ver?

## 2026-20-12 — Fim da armadilha do IA_MODEL

O modelo deixou de depender de variável de terminal. Agora ele vive em `Settings`, é salvo no SQLite e pode ser trocado no painel.

O detalhe chato estava no banco já existente: o JSON salvo só tinha `always_on_top` e `start_minimized`. Sem `#[serde(default)]` no campo novo, o `load()` daria erro de decode e o app quebraria na primeira leitura. Escrevi o teste da linha legada antes de implementar, junto com os testes da ordem de resolução: config salva primeiro, variável de ambiente só se o campo estiver vazio, e por fim o padrão.

No smoke, troquei para `llama3.2`, reiniciei e recebi exatamente `Erro do modelo local: HTTP 404: model 'llama3.2' not found`. Voltei para `qwen2.5:0.5b`, reiniciei e a conversa voltou. Os dois lados da mesma decisão provados de uma vez.

Uma limitação honesta: trocar o campo no painel não muda o provider em execução — ele é criado no startup. Por isso o campo avisa para reiniciar. Troca a quente fica para depois.

Também descobri que o botão "conectar" é só um `ping()` farol do scaffold: o chat nunca dependeu dele. Virou dívida para remover ou transformar em status do modelo.

Agora são 33 testes Rust e 7 de frontend passando. A próxima é a F6: a que muda a cara do projeto de painel para companheiro.

Vocês guardam escolha de modelo em config ou deixam o usuário decidir toda vez que abre?

## 2026-20-12 — F6: de janela de chat para terminal falante

Mudei a cara do I.A. Em vez de um painel comum, ele agora é um terminal: saída monoespaçada, prompt com `›`, cursor piscando e três estados — parado, escutando quando o campo tem foco, falando enquanto os tokens chegam.

A persona virou manifesto de dados: nome, saudação, tom e instruções num `persona.json` no `app_data_dir`. As instruções são enviadas ao modelo como mensagem `system`, mas não entram no histórico salvo da conversa. Trocar a persona não mexe em código — e nada de personagem de terceiro foi para o repo; placeholders ficam em `local-assets/`, ignorada pelo git.

Escrevi os testes antes de cada parte: store de persona, injeção do `system`, contrato IPC e os estados do terminal. Agora são 43 testes Rust e 12 de frontend passando.

O smoke visual ficou preso: o Smart App Control do Windows passou a bloquear os executáveis recém-gerados pelo Cargo. Não há detecção de ameaça no Defender e os binários são apenas não assinados. Não mexi na configuração de segurança — prefiro decidir isso com calma. O código compila; falta ver na janela.

Quando vocês lidam com política de segurança do sistema durante o desenvolvimento, aceitam exceção local ou preferem esperar?

## 2026-20-12 — Nextrap ganha corpo

Mudei de ideia no meio do caminho: o companheiro agora é o Nextrap, personagem original que eu mesmo desenhei. Não é mais um dispositivo nem um glifo — é um robô com olhos verdes em espiral, terno escuro e detalhes cobre.

Recebi 9 PNGs do autor: 6 poses e 3 variações de boca. As bocas vieram como retratos completos, não como camadas. Escrevi um script em Pillow que compara cada retrato com a pose neutra e extrai só os pixels que mudaram dentro da região da boca. Testei a extração verificando que o alpha fica contido na área certa e que recompor o overlay sobre a base reproduz o original com média de erro abaixo de 4/255.

O pacote tem manifesto com âncora, bounds e SHA-256 — ideia que estudei do CapriCore, sem copiar nada dele. As funções que escolhem pose e nível de boca são puras e testadas; o terminal da F6.1 agora aparece sobre o corpo do personagem, e a boca muda enquanto os tokens chegam.

Tudo verde: testes Rust, 17 testes de frontend, build, e os dois scripts Python. O smoke visual ficou preso de novo no Smart App Control: um binário recém-compilado foi bloqueado com `4551`. Vou decidir isso com calma antes de mexer em segurança.

Vocês já perderam tempo por um bloqueio de sistema operacional que não era erro do código?

Depois da revisão, o glyph mudou: em vez de tentar chatar dentro de 220×260, ele agora mostra só o Nextrap, o chip de presença e a última fala resumida numa bolha curta. O chat completo continua no painel. A licença dos assets foi confirmada como MIT, separada da licença do código.

Aprendi com o revisor que "manifest verificado" não pode ser decorativo: o `manifest.json` agora resolve os arquivos em runtime e o comando `test:all` roda frontend e os dois scripts Python juntos.

## 2026-21-12 — O que o CapriCore me ensinou sobre apresentação

Usei o Antigravity para pesquisar o CapriCore e gerar os modelos do Nextrap. O que encontrei nos docs dele mudou a direção do projeto.

O Capri não é um painel de chat com um personagem ao lado. O personagem é a janela. A resposta aparece como fala curta perto dele, o campo de entrada é uma linha discreta, e o histórico completo só abre quando você pede. A janela é transparente, e as áreas vazias deixam o clique passar para o desktop.

A nossa tela estava fazendo o contrário: um retângulo grande com o histórico, o Nextrap reduzido a um quadro. Invertemos a hierarquia. Ele agora preenche a janela; a fala sai numa bolha com ponteiro junto ao rosto; o prompt fica sempre visível; o histórico virou um botão.

A nova rodada foi além: pacote v0 com expressões, piscadas, direções do olhar, poses de desktop, notas musicais e estados como pensando, dormindo e carinho. Também chegou o click-through: quando o HUD não está ativo, os cantos transparentes deixam clicar no que estiver atrás; ao abrir a conversa, a janela volta a capturar o mouse. O tray agora mostra/oculta, e fechar a janela apenas a esconde.

O que ficou para a próxima: o retângulo da janela ainda aparecia contra o papel de parede. Já configurei `shadow: false` e `skipTaskbar`; falta conferir na tela. Os assets v0 e as mudanças de janela ainda estão sem commit, e o `cargo fmt --check` apontou diferença de formatação nos testes do Rust. Nada disso é erro de lógica — é checklist de fechamento.

Testes de novo: 45 no Vitest, `cargo test` verde, build verde. O visual é o que manda num companion; código que passa no teste pode ainda parecer errado.

Vocês já perceberam que a sensação de "companheiro" vem mais da hierarquia visual do que da quantidade de animação?

## 2026-21-12 — Limpeza depois da apresentação

Depois da postagem, fechei a migração: removi o pacote v1 e deixei somente o v0. Cada pacote tem sua própria licença MIT, separada do código, para não misturar direitos de arte com direitos de software.

Dois detalhes que só aparecem quando você integra de verdade: os PNGs foram otimizados para 512 px e os hashes do manifesto ficaram desatualizados — recalculei só os hashes, sem rodar o gerador, que ainda usa coordenadas de 2048 px. E a zona de click-through estava chutando 26%–74% da largura; agora ela vem dos `visibleBounds` do próprio manifesto v0, com teste que falhou antes da mudança e passou depois.

`cargo fmt --check` também tinha diferenças nos testes do Rust. Formatado.

Tudo verde: 45 testes de frontend, 3 do manifesto, 50 no Rust, build ok. A janela com `shadow: false` ainda precisa da conferência final na tela.

Qual é a limpeza que vocês sempre adiam até o projeto quase pronto?

Fechei o smoke visual com o autor: janela sem contorno perceptível, bolha lateral com ponteiro, prompt visível, click-through nos cantos, carinho, piscada, olhar aleatório, histórico sob demanda e tray Mostrar/Ocultar. Tudo conferido na tela — não só no teste.

O próximo é o maior buraco funcional que resta: a conversa ainda some quando o app reinicia. Vamos persistir o histórico e limitar o contexto.

## 2026-22-12 — O I.A agora lembra

Fechei a persistência da conversa. As mensagens vão para uma tabela `messages` no mesmo `settings.db`, atrás de uma trait no domínio — a infra só implementa. No startup, o histórico volta para a memória; a cada resposta, usuário e assistente são gravados. Se o provider falha, a fala do usuário fica salva e nenhuma resposta é inventada.

Coloquei um teto de 50 mensagens. Não é limite por token, é um número simples e honesto: o bastante para a conversa fazer sentido sem crescer para sempre.

Escrevi os testes antes: roundtrip, banco sem tabela, limite mantendo as últimas mensagens, e comandos `conversation_get`/`conversation_clear`. No frontend, o histórico carrega ao abrir e ganhou botão "limpar" dentro da conversa.

Smoke completo: enviei mensagem, li o SQLite com 2 linhas, reiniciei e as falas voltaram na interface, cliquei em limpar e o banco zerou. Três estados provados na prática, não só no teste.

Um detalhe que quase me enganou: "fechar a janela" só esconde o app na bandeja — o processo continua vivo e travou o Vite na reabertura. Para sair de verdade, é o menu Sair da bandeja.

Vocês confiam mais em "salvei no banco" ou em "reiniciei e vi ali na tela"?

Depois veio a revisão, e ela encontrou um problema que o smoke sequencial não via: clicar em "limpar" enquanto uma resposta ainda estava sendo gerada podia apagar a mensagem do banco e, quando o reply terminasse, gravar uma fala órfã que voltava no próximo reinício. Corrigimos serializando limpeza e turno sob o mesmo lock. O teto de 50 também passou a valer em memória, não só no SQLite.

Aprendi de novo que "está salvo" e "está consistente" são frases diferentes. Teste de concorrência com `tokio::join!` vale mais que três smokes felizes.

## 2026-23-12 — A persona agora se edita no app

Fechi a última lacuna do manifesto de persona: o campo `tone` passou a entrar no prompt `system`, junto das instruções, e a escrita do `persona.json` virou atômica — grava num temporário e renomeia, para uma queda no meio não corromper o arquivo.

Também ganhou um formulário simples dentro de "conversa": nome, saudação, tom e instruções. Sem código executável, sem permissão nova, sem persona se autoautorizando.

No smoke, apareceu um detalhe que nenhum teste pegou: o `persona.json` no `app_data_dir` tinha acentos corrompidos (`U+FFFD`). O default no código estava correto em UTF-8, mas o arquivo já existia com caracteres perdidos. Corrigi o arquivo local e adicionei teste de round-trip com acentos. Às vezes o bug não está no código — está no estado que ficou no disco de uma versão anterior.

Quantos de vocês já caíram em erro de encoding que o console disfarçava?

## 2026-23-12 — F7.1: o I.A pode ler um arquivo, só se você mandar

Dei o primeiro passo de "ações no PC" sem abrir superfície de dano. Tem um botão `+` no prompt: abre o diálogo nativo, mostra o **caminho completo** para você confirmar e só então lê o arquivo. Nada é escrito, movido, deletado ou executado, e o modelo nunca dispara a leitura sozinho.

A validação mora no domínio, pura: limite de 256 KiB e bloqueio de nomes sensíveis (`.env`, `*.key`, `*.pem`, credenciais). O log registra apenas o caminho lido — nunca o conteúdo. Ao enviar, o texto entra com `[arquivo: nome]` e o conteúdo logo abaixo.

O smoke foi até o fim: escolhi um `.txt`, confirmei o caminho, enviei e o modelo respondeu sobre ele. Depois limpei o histórico, o que me confundiu por um segundo ao checar o SQLite — era o botão "limpar", não um bug de gravação.

No próximo: allowlist persistente de pastas e tool-calling com confirmação, se fizer sentido.

Vocês deixam um assistente ler arquivos do PC ou preferem sempre colar o trecho na mão?
