# Gaming Organization

## Documento de especificação do projeto para agentes de desenvolvimento

**Versão:** 1.0\
**Data:** 26/11/2026\
**Status:** Documento-base de visão, requisitos e roadmap\
**Plataformas-alvo:** Windows e Linux\
**Stack inicialmente proposta:** Tauri 2, React, TypeScript, Rust e
SQLite

------------------------------------------------------------------------

# 1. Instruções para o agente de desenvolvimento

Este documento descreve a visão e os requisitos conhecidos do Gaming
Organization. Use-o como fonte de contexto ao planejar, implementar,
revisar ou documentar o projeto.

## Regras de trabalho

1.  Não implemente funcionalidades importantes antes de compreender os
    requisitos e registrar decisões arquiteturais.
2.  Não presuma que integrações com lojas possuem APIs oficiais ou
    acesso irrestrito. Investigue as possibilidades e documente
    limitações.
3.  Preserve a compatibilidade com Windows e Linux desde o início.
4.  Mantenha o núcleo independente de lojas, emuladores, serviços de
    nuvem e interface gráfica.
5.  Prefira arquitetura modular, interfaces explícitas e adaptadores
    substituíveis.
6.  Não introduza dependências de servidor ou conta própria para
    funcionalidades locais.
7.  Não armazene credenciais em texto puro.
8.  Não permita que plugins ou agentes externos executem operações
    privilegiadas sem controle de permissões.
9.  Antes de uma implementação ampla, apresente plano, arquivos
    afetados, riscos e critérios de aceitação.
10. Quando houver ambiguidade, liste as alternativas e solicite decisão
    em vez de inventar requisitos.

Este documento é uma especificação inicial, não uma autorização para
implementar tudo de uma vez. O roadmap define a ordem sugerida.

------------------------------------------------------------------------

# 2. Visão do produto

O **Gaming Organization** será um aplicativo desktop multiplataforma
para Windows e Linux que centraliza, organiza e gerencia bibliotecas de
jogos provenientes de diferentes lojas, serviços, emuladores e
diretórios locais.

Não deve ser apenas outro launcher. Sua função principal é atuar como
uma central de gerenciamento da coleção do usuário, oferecendo:

-   Biblioteca unificada de jogos.
-   Integrações independentes com diferentes lojas e serviços.
-   Gerenciamento de jogos instalados e não instalados.
-   Inicialização de jogos diretamente ou por meio do launcher de
    origem.
-   Suporte a emuladores configuráveis.
-   Coleções, listas e filtros inteligentes.
-   Temas, layouts e plugins altamente personalizáveis.
-   Gerenciamento e sincronização de saves e configurações.
-   Biblioteca protegida para privacidade visual.
-   Estatísticas e histórico.
-   Futuro acesso por assistentes de IA e agentes via MCP.

## Princípios do produto

-   **Local-first:** as funcionalidades essenciais devem funcionar
    localmente e offline.
-   **Multiplataforma:** Windows e Linux são plataformas de primeira
    classe.
-   **Modularidade:** integrações e funcionalidades não devem estar
    fortemente acopladas.
-   **Personalização:** temas, layouts, coleções e extensões devem ser
    flexíveis.
-   **Independência:** o usuário não deve precisar de uma conta Gaming
    Organization.
-   **Extensibilidade:** novas lojas, emuladores, serviços e ferramentas
    devem poder ser adicionados.
-   **Privacidade:** conteúdos marcados como protegidos não devem
    aparecer na experiência normal.

------------------------------------------------------------------------

# 3. Plataformas e fontes de jogos

O aplicativo deverá acompanhar jogos de múltiplas origens:

  -----------------------------------------------------------------------
  Fonte                               Objetivo
  ----------------------------------- -----------------------------------
  Steam                               Importar biblioteca, identificar
                                      instalação e permitir inicialização

  Epic Games Store                    Acompanhar biblioteca e jogos
                                      instalados

  GOG                                 Acompanhar biblioteca, instalações
                                      e jogos sem DRM

  Amazon Luna                         Investigar formas possíveis de
                                      acompanhar jogos e abrir o serviço

  Emuladores                          Gerenciar ROMs e inicialização por
                                      executáveis e argumentos

  Jogos locais                        Cadastrar jogos independentes,
                                      portáteis e executáveis
  -----------------------------------------------------------------------

Cada integração deve ser independente. A indisponibilidade de uma loja
não pode impedir o uso das demais funcionalidades.

Não assumir que todas as plataformas oferecem APIs públicas para listar
bibliotecas, consultar propriedade ou iniciar jogos. Para cada
integração, documentar: - Método de integração disponível. -
Dependências de launcher instalado. - Necessidade de autenticação. -
Limitações técnicas e contratuais. - Recursos disponíveis em Windows e
Linux. - Confiabilidade e manutenção do método.

Distinguir claramente integração oficial, API pública, leitura de dados
locais, método comunitário e simples atalho para serviço web.

------------------------------------------------------------------------

# 4. Requisitos funcionais

## 4.1. Biblioteca central

A biblioteca é o núcleo da aplicação. Deve apresentar uma entrada
principal por jogo lógico, mantendo as diferentes fontes e instalações
associadas.

Cada jogo poderá ter, conforme os dados disponíveis:

-   Nome e descrição.
-   Capa, banner e imagens.
-   Desenvolvedora e distribuidora.
-   Gênero e data de lançamento.
-   Loja ou fonte de origem.
-   Identificadores externos.
-   Status de instalação.
-   Caminho de instalação.
-   Versão ou edição, quando identificável.
-   Tempo de jogo, se disponível.
-   Avaliação pessoal.
-   Tags e classificações personalizadas.
-   Coleções associadas.
-   Histórico de execução.
-   Configurações de inicialização.
-   Saves e configurações associados.

### 4.1.1. Duplicidade entre lojas

Se o usuário possuir o mesmo jogo em mais de uma loja, o aplicativo
deverá: - Manter uma entrada principal unificada na biblioteca. -
Associar todas as fontes/lojas identificadas ao jogo. - Avisar que o
jogo está disponível em mais de uma loja. - Exibir separadamente o
status de instalação de cada fonte. - Permitir escolher qual
versão/fonte será iniciada.

Não confundir propriedade em uma loja com instalação local.

### 4.1.2. Status de instalação

O modelo deverá distinguir pelo menos: - Instalado. - Não instalado. -
Estado desconhecido. - Instalação detectada, mas arquivos ausentes ou
inválidos. - Disponível via streaming, quando aplicável.

O estado deve ser associado à fonte/instalação, não apenas ao jogo
lógico.

### 4.1.3. Modelo conceitual de dados

Separar: - **Game:** identidade lógica do jogo. - **GameSource:**
associação do jogo a uma loja, serviço ou origem. - **Installation:**
instalação física, caminho e dados de execução. - **Platform:** loja ou
plataforma de origem.

Um jogo pode possuir múltiplas fontes e múltiplas instalações sem
duplicar a identidade lógica.

A identificação de duplicatas deve utilizar identificadores confiáveis
quando disponíveis e mecanismos de correspondência de metadados quando
necessário. Evitar unir automaticamente jogos apenas por nomes
semelhantes; oferecer revisão quando a correspondência for incerta.

## 4.2. Gerenciamento de jogos

Cada jogo deve ter uma página ou painel individual com ações como: -
Executar jogo. - Escolher fonte/instalação. - Abrir pasta de
instalação. - Editar metadados. - Associar imagens e capas. - Configurar
executável e argumentos. - Associar emulador, quando aplicável. -
Consultar histórico. - Gerenciar saves e configurações. - Adicionar tags
e coleções.

A execução deve ser independente da interface. O Core deverá oferecer
uma operação de inicialização que utilize adaptadores específicos do
sistema operacional e da plataforma.

## 4.3. Temas, layouts e plugins

A personalização é um dos diferenciais centrais do projeto.

Separar três conceitos:

### Temas

Controlam a aparência visual: - Cores. - Tipografia. - Bordas, sombras e
espaçamento. - Cards, ícones e elementos decorativos. - Estados e
componentes visuais.

### Layouts

Controlam a estrutura e disposição: - Grade ou lista. - Barra lateral. -
Painéis e widgets. - Organização da biblioteca. - Distribuição e
dimensões de componentes.

### Plugins

Adicionam funcionalidades: - Painéis e componentes. - Novos filtros. -
Integrações. - Informações adicionais dos jogos. - Comandos e
ferramentas. - Funcionalidades próprias.

A experiência de criação de temas deve ser inspirada em editores
personalizáveis como o VS Code, com suporte a arquivos de configuração,
CSS e recursos próprios.

Estrutura conceitual:

``` text
extensions/
  themes/
    dark-modern/
      manifest.json
      styles.css
      assets/
  layouts/
    grid-layout/
      manifest.json
  plugins/
    custom-library/
      manifest.json
```

O formato definitivo dos manifestos e APIs ainda precisa ser projetado.

**Segurança:** não executar código arbitrário de plugins no contexto
privilegiado do Tauri. Definir permissões, APIs limitadas, validação de
pacotes e isolamento apropriado. Não permitir que um tema CSS tenha
acesso automático a arquivos, credenciais ou operações do sistema.

## 4.4. Listas, coleções, classificações e filtros

O usuário poderá criar um número não limitado artificialmente de: -
Listas manuais. - Coleções. - Tags. - Classificações personalizadas. -
Filtros salvos. - Listas inteligentes.

Listas inteligentes devem atualizar seus resultados conforme as regras
configuradas.

O mecanismo de filtros deverá permitir: - Condições AND e OR. -
Agrupamento de condições. - Comparações de texto, números, datas e
estados. - Filtros por fonte, instalação, gênero, tags e avaliação. -
Filtros por tempo de jogo e histórico, quando disponível. - Reutilização
e edição de regras.

Evitar impor um conjunto rígido de classificações. O usuário deve poder
criar suas próprias taxonomias.

## 4.5. Biblioteca protegida --- jogos, saves e configurações

**Requisito revisado: jogos, bibliotecas, saves e configurações
protegidos devem pertencer a uma única área chamada Biblioteca
Protegida. Não implementar sistemas separados de jogos ocultos e saves
ocultos.**

Objetivo principal: privacidade visual em computadores compartilhados,
apresentações e transmissões de tela. Não se pretende oferecer, por
padrão, segurança equivalente a um cofre criptográfico.

Requisitos: - A Biblioteca Protegida deve permanecer bloqueada durante a
navegação normal. - Para visualizar qualquer conteúdo protegido, o
usuário deve desbloquear a Biblioteca Protegida. - Jogos, listas,
metadados, saves e configurações marcados como protegidos devem ser
acessíveis somente dentro dessa área desbloqueada. - Conteúdos
protegidos não devem aparecer na biblioteca comum, pesquisas, filtros,
coleções, estatísticas, recomendações ou widgets normais. - Deve existir
ação explícita para bloquear e desbloquear. - Deve haver bloqueio
automático após período configurável de inatividade. - O estado
bloqueado deve ser o padrão após iniciar/reiniciar o aplicativo. - A
área protegida deve poder ser acessada por uma senha ou mecanismo local
de desbloqueio definido pelo usuário. - Deve ser possível mover conteúdo
entre a biblioteca comum e a protegida. - A sincronização de saves
protegidos deve respeitar o estado e as regras da Biblioteca Protegida.

### Limites de segurança

A proteção é principalmente de privacidade visual e não deve ser
anunciada como criptografia ou proteção contra um usuário com acesso ao
sistema de arquivos ou ao banco de dados.

Não é necessário criptografar todos os arquivos por padrão. A senha pode
controlar o acesso pela interface, mas a especificação deve deixar
explícito que isso não impede acesso direto aos arquivos locais.

Se futuramente for implementada criptografia real, deverá ser um recurso
separado, com desenho de gerenciamento de chaves, recuperação e
compatibilidade entre dispositivos.

A implementação deve impedir vazamentos acidentais pela interface: - Não
mostrar títulos ou capas protegidos em notificações. - Não incluir
conteúdos protegidos em pesquisas globais enquanto bloqueados. - Não
expor conteúdos protegidos em estatísticas comuns. - Não retornar dados
protegidos por ferramentas MCP sem autorização. - Limpar ou ocultar
dados sensíveis da interface ao bloquear a biblioteca.

## 4.6. Gerenciamento de emuladores

O Emulator Manager deve oferecer detecção automática e configuração
manual.

### Detecção automática

-   Procurar emuladores em locais conhecidos.
-   Detectar executáveis disponíveis no PATH, quando aplicável.
-   Identificar instalações conhecidas.
-   Sugerir configurações iniciais.
-   Permitir validar se o executável ainda existe.

### Configuração manual

O usuário poderá cadastrar: - Nome do emulador. - Caminho do
executável. - Diretório das ROMs. - Argumentos de inicialização. -
Placeholder para caminho da ROM. - Extensões aceitas. -
Plataforma/sistema emulado. - Diretório de saves. - Configurações
específicas.

Não depender da biblioteca interna do emulador. Muitos emuladores
antigos ou simples não possuem lista interna de jogos.

O aplicativo deve conseguir descobrir ROMs percorrendo diretórios
configurados e reconhecendo extensões permitidas.

Exemplo conceitual:

``` text
Nintendo/
  Game Boy Advance/
    Pokemon Emerald.gba
    Pokemon FireRed.gba
  Nintendo DS/
    Pokemon Platinum.nds
```

O comando de execução deve ser configurável por emulador, pois os
parâmetros variam. Um placeholder como `{rom}` pode ser usado no modelo
interno, mas a sintaxe final deverá ser validada e convertida de maneira
segura, sem concatenar comandos arbitrários em shell.

Permitir: - Múltiplos emuladores por sistema. - Emulador padrão e
alternativo. - Preferência por jogo. - Argumentos globais e argumentos
específicos. - Configurações de controles, vídeo e áudio, quando
suportadas. - Associação de saves ao jogo.

## 4.7. Gerenciamento de saves e configurações

Criar um módulo próprio para gerenciar: - Saves. - Configurações de
usuário dos jogos. - Backups. - Localizações locais. - Regras de
sincronização. - Histórico e restauração.

Deve suportar saves de jogos tradicionais e de emuladores.

O usuário deverá poder configurar por jogo: - Localização local dos
saves/configurações. - Diretório remoto. - Modo de sincronização. -
Política de backup. - Dispositivos autorizados. - Regras específicas
para Windows e Linux.

## 4.8. Google Drive e sincronização híbrida

O Google Drive será o serviço de armazenamento remoto inicial.

A sincronização deve ser híbrida: - Automática, quando configurada. -
Manual, sob solicitação do usuário.

Criar um serviço independente, denominado conceitualmente **Sync
Engine**, responsável por: - Detectar alterações. - Comparar versões. -
Enviar e baixar arquivos. - Manter histórico. - Identificar conflitos. -
Restaurar versões. - Sincronizar seletivamente. - Respeitar a Biblioteca
Protegida.

Metadados de sincronização devem considerar hash, versão, data,
dispositivo de origem e estado da operação. Não decidir conflitos apenas
pela data de modificação.

Implementar operações seguras: - Não substituir um arquivo local antes
de garantir uma cópia de segurança. - Utilizar escrita temporária e
substituição atômica quando possível. - Evitar sincronizar arquivos
enquanto estiverem sendo escritos pelo jogo. - Tratar desconexões e
operações interrompidas. - Não presumir que o arquivo mais recente é
sempre o correto. - Oferecer resolução de conflitos compreensível ao
usuário.

A autenticação deverá usar OAuth 2.0 e armazenamento seguro de tokens,
aproveitando os mecanismos apropriados de cada sistema operacional.

Não armazenar tokens em texto puro no SQLite ou em arquivos de
configuração comuns.

## 4.9. Estatísticas

Painel de acompanhamento com: - Total de jogos. - Jogos instalados e não
instalados. - Jogos concluídos e em andamento. - Horas jogadas, quando
disponíveis. - Distribuição por loja. - Jogos adicionados
recentemente. - Últimos jogos executados. - Progresso de coleções.

As estatísticas comuns não devem incluir conteúdo da Biblioteca
Protegida enquanto ela estiver bloqueada. Definir explicitamente se o
usuário poderá visualizar estatísticas protegidas após desbloquear a
área.

------------------------------------------------------------------------

# 5. Arquitetura técnica proposta

## 5.1. Stack inicial

  Tecnologia   Responsabilidade
  ------------ -----------------------------------------------------------
  Tauri 2      Aplicação desktop e integração nativa
  React        Interface
  TypeScript   Tipagem e lógica da interface
  Rust         Serviços nativos, processos, arquivos e integração com SO
  SQLite       Banco de dados local

Esta stack é uma proposta inicial. Antes de fixar bibliotecas
específicas, validar maturidade, manutenção, compatibilidade e licenças.

## 5.2. Arquitetura em camadas

Separar: 1. **Presentation:** interface React, temas e layouts. 2.
**Application Core:** casos de uso e coordenação. 3. **Domain:**
entidades e regras de negócio. 4. **Infrastructure:** SQLite, arquivos,
processos e serviços externos. 5. **Adapters:** lojas, emuladores,
Google Drive e outros provedores. 6. **External Interfaces:** MCP e
futuras APIs.

A interface gráfica não deve conter regras de negócio essenciais. As
mesmas operações devem poder ser chamadas por interfaces diferentes,
incluindo MCP no futuro.

## 5.3. Módulos conceituais

``` text
application/
  core/
  library-manager/
  game-manager/
  platform-integrations/
  emulator-manager/
  collections/
  protected-library/
  save-config-manager/
  sync-engine/
  theme-engine/
  layout-engine/
  plugin-manager/
  statistics/
  mcp/
```

A organização final de diretórios poderá variar, mas as
responsabilidades devem permanecer separadas.

## 5.4. Modelo de dados inicial

Entidades conceituais: - Game - GameSource - Platform - Installation -
Emulator - EmulatorProfile - Rom - Collection - SmartFilter - Tag -
PlaySession - SaveProfile - SaveLocation - SyncJob - SyncVersion -
Device - Theme - Layout - Plugin - ProtectedItem ou mecanismo
equivalente - UserSettings

A Biblioteca Protegida deverá ser representada de forma consistente,
evitando que cada módulo implemente sua própria regra de ocultação.
Definir uma política central de acesso e filtragem de dados protegidos.

O banco de dados é a fonte principal dos metadados locais. Arquivos
grandes, imagens, saves e backups devem ser armazenados no sistema de
arquivos ou no Drive, com referências e metadados no SQLite.

------------------------------------------------------------------------

# 6. Compatibilidade Windows e Linux

A aplicação deverá abstrair diferenças de sistema operacional.

  -----------------------------------------------------------------------
  Recurso                 Windows                 Linux
  ----------------------- ----------------------- -----------------------
  Executáveis             EXE e launchers         Binários nativos,
                                                  scripts controlados,
                                                  Wine/Proton

  Caminhos                Drives e diretórios     Diretórios e pontos de
                                                  montagem

  Steam                   Cliente Windows         Cliente Linux

  Emuladores              Executáveis e           Executáveis e
                          argumentos              argumentos

  Processos               APIs de processo        APIs de processo Linux
                          Windows                 

  Credenciais             Armazenamento seguro do Keyring/secret service
                          SO                      quando disponível
  -----------------------------------------------------------------------

A lógica de negócio não deve espalhar verificações de Windows/Linux.
Criar interfaces de serviços nativos e implementações específicas por
plataforma.

Não presumir que o mesmo caminho de save ou configuração existe nos dois
sistemas. Permitir regras e mapeamentos por sistema operacional.

------------------------------------------------------------------------

# 7. MCP --- Integração futura com IA e agentes (P4)

O projeto deverá incluir futuramente um módulo MCP para permitir que
assistentes de IA e agentes interajam com o Gaming Organization.

A prioridade inicial será implementar um **MCP Server local**. Um MCP
Client para consumir servidores de terceiros poderá ser considerado
posteriormente.

## 7.1. Casos de uso

-   Consultar biblioteca.
-   Encontrar jogos duplicados.
-   Recomendar jogos com base na coleção e preferências autorizadas.
-   Criar e organizar coleções.
-   Gerenciar tags.
-   Consultar estatísticas.
-   Consultar status de sincronização.
-   Configurar emuladores.
-   Iniciar jogos, mediante permissão.
-   Ajudar a organizar bibliotecas.

## 7.2. Categorias MCP

-   **Tools:** executar ações.
-   **Resources:** consultar dados.
-   **Prompts:** fornecer modelos de instruções e fluxos.

Exemplos conceituais de tools: - `search_games` - `get_game_details` -
`list_collections` - `create_collection` - `find_duplicates` -
`get_play_statistics` - `get_sync_status` - `launch_game` -
`configure_emulator`

Os nomes e schemas definitivos devem ser projetados durante P4.

## 7.3. Permissões e privacidade

Definir níveis de acesso: - Somente leitura. - Modificações não
destrutivas. - Operações sensíveis.

Ações como executar jogos, apagar arquivos, modificar saves ou alterar
configurações críticas devem exigir confirmação ou autorização explícita
conforme política definida pelo usuário.

O MCP deve respeitar a Biblioteca Protegida. Enquanto estiver
bloqueada: - Não revelar nomes, capas, metadados ou existência de itens
protegidos. - Não incluir itens protegidos em pesquisas ou
estatísticas. - Não permitir operações sobre conteúdo protegido. -
Exigir desbloqueio explícito e autorização adequada para operações
protegidas.

Registrar operações realizadas por agentes, incluindo ferramenta,
parâmetros relevantes, horário, resultado e origem da solicitação,
evitando registrar segredos.

Preferir transporte STDIO para integração local com agentes desktop
inicialmente. Avaliar HTTP posteriormente se houver necessidade real,
com autenticação, autorização e proteção contra acesso remoto indevido.

------------------------------------------------------------------------

# 8. Roadmap de implementação

## P0 --- Fundação

Objetivo: construir o núcleo utilizável.

-   Criar projeto Tauri 2 + React + TypeScript.
-   Configurar ambiente Rust.
-   Configurar SQLite e migrações.
-   Definir entidades e contratos do Core.
-   Implementar cadastro manual de jogos.
-   Implementar biblioteca central.
-   Implementar Game Manager.
-   Implementar detecção básica de instalação local.
-   Implementar execução básica.
-   Preparar builds para Windows e Linux.

**Critério de conclusão:** cadastrar, visualizar, editar e executar
jogos locais nos dois sistemas, com dados persistidos.

## P1 --- Funcionalidades principais

-   Emulator Manager manual e automático.
-   Descoberta de ROMs por diretório e extensão.
-   Perfis de emuladores e argumentos.
-   Coleções e tags.
-   Filtros inteligentes.
-   Sistema inicial de temas.
-   Estrutura de layouts.
-   Biblioteca Protegida unificada.
-   Gerenciamento local de saves e configurações.
-   Primeira integração de loja, priorizando Steam após validação
    técnica.

**Critério de conclusão:** aplicação utilizável como organizador local,
incluindo emuladores, coleções, personalização inicial e conteúdo
protegido.

## P2 --- Integrações e sincronização

-   Integração Google Drive.
-   OAuth e armazenamento seguro de tokens.
-   Sync Engine.
-   Sincronização automática e manual.
-   Histórico e recuperação.
-   Resolução de conflitos.
-   Sincronização seletiva.
-   Respeito à Biblioteca Protegida.
-   Integrações Epic e GOG, conforme viabilidade.
-   Estatísticas.

**Critério de conclusão:** saves e configurações sincronizados de forma
confiável entre computadores, com tratamento de conflitos e recuperação.

## P3 --- Extensibilidade

-   Plugin Manager.
-   APIs públicas internas para plugins.
-   Sistema de permissões.
-   Distribuição e instalação de temas.
-   Layouts avançados.
-   Documentação para criadores de extensões.
-   Expansão das integrações.

**Critério de conclusão:** terceiros conseguem criar e instalar
extensões documentadas sem modificar o núcleo.

## P4 --- IA e MCP

-   MCP Server local.
-   Resources de consulta.
-   Tools de leitura.
-   Tools de modificação.
-   Sistema de permissões.
-   Confirmação de operações sensíveis.
-   Respeito à Biblioteca Protegida.
-   Histórico de ações dos agentes.
-   Testes com assistentes e agentes externos.

**Critério de conclusão:** um cliente MCP compatível consegue consultar
e executar operações autorizadas no Gaming Organization.

## P5 --- Estabilização e distribuição

Embora o MCP seja a última grande funcionalidade planejada, a
estabilização e distribuição devem continuar após cada fase e ter uma
etapa final própria: - Testes de regressão. - Testes de desempenho. -
Testes de compatibilidade Windows/Linux. - Backup e recuperação do
banco. - Atualizações. - Empacotamento e distribuição. - Documentação de
usuário e desenvolvedor.

------------------------------------------------------------------------

# 9. Metas não funcionais

Metas iniciais, sujeitas a validação por protótipos:

-   Baixo consumo de RAM e CPU em repouso.
-   Interface responsiva em computadores modestos.
-   Inicialização rápida.
-   Funcionamento offline das funcionalidades locais.
-   Não depender de GPU dedicada.
-   Não prejudicar o desempenho dos jogos em execução.
-   Recuperação segura após falhas.
-   Logs úteis sem exposição de credenciais.
-   Compatibilidade Windows e Linux x86-64 inicialmente.

A meta de RAM anteriormente discutida é manter o consumo em repouso
idealmente abaixo de 300 MB. Tratar como objetivo de otimização, não
como requisito garantido antes de medições.

------------------------------------------------------------------------

# 10. Riscos e pontos ainda em aberto

Antes de implementar cada módulo, investigar:

1.  Métodos sustentáveis de integração com Steam, Epic e GOG.
2.  Viabilidade e limites de acompanhamento de Amazon Luna.
3.  Identificação confiável de jogos duplicados entre lojas.
4.  Formatos de manifestos e APIs de temas, layouts e plugins.
5.  Isolamento e permissões para plugins.
6.  Estratégia de OAuth e armazenamento de credenciais do Google Drive.
7.  Algoritmo de sincronização e resolução de conflitos.
8.  Política de bloqueio automático da Biblioteca Protegida.
9.  Comportamento da Biblioteca Protegida em notificações, logs,
    estatísticas e MCP.
10. Diferenças de saves e configurações entre Windows e Linux.
11. Estratégia de descoberta de emuladores e sintaxe de argumentos.
12. Protocolo e permissões do MCP Server.

Não tratar itens ainda não decididos como requisitos fechados.

------------------------------------------------------------------------

# 11. Próximo passo recomendado

Antes de iniciar o desenvolvimento completo:

1.  Elaborar a especificação técnica do MVP (P0).
2.  Definir o modelo relacional inicial do SQLite.
3.  Definir os contratos/interfaces do Core.
4.  Definir os adaptadores de sistema operacional.
5.  Criar protótipo navegável da interface.
6.  Validar a execução de jogos locais em Windows e Linux.
7.  Criar testes para persistência e migrações.
8.  Só então avançar para integrações de lojas e funcionalidades mais
    complexas.

O agente deve começar propondo a estrutura do repositório, o modelo de
domínio e os contratos principais. Não deve tentar implementar todas as
fases em uma única etapa.

------------------------------------------------------------------------

# 12. Resumo executivo

O Gaming Organization é um organizador desktop de jogos para Windows e
Linux, com arquitetura local-first, biblioteca unificada e alta
personalização.

Seus principais diferenciais são:

-   Unificação de jogos de várias lojas e fontes.
-   Identificação de duplicatas e status de instalação por origem.
-   Suporte flexível a emuladores, inclusive os que não possuem
    biblioteca interna.
-   Temas, layouts e plugins.
-   Listas e filtros inteligentes sem limite artificial.
-   Biblioteca Protegida única para jogos, saves e configurações,
    voltada à privacidade visual.
-   Gerenciamento de saves e configurações com sincronização híbrida via
    Google Drive.
-   Futuro MCP Server para integração com assistentes e agentes de IA.

**Diretriz central:** construir primeiro um núcleo local, confiável e
independente. Todas as integrações externas, plugins e agentes devem
utilizar contratos controlados pelo Core, sem acoplar as regras de
negócio a uma loja, sistema operacional ou interface específica.
