<div align="center">

<img src="docs/logo-256.png" alt="Logo do WacOS" width="112" height="112">

# WacOS

**Um shell de desktop independente, inspirado no macOS, para o Windows 11** — barra de menus, Dock, um gerenciador
de arquivos no estilo do Finder, um lançador no estilo do Spotlight, Central de Controle e Liquid Glass, escritos do
zero em Rust nativo.

[![Latest release](https://img.shields.io/github/v/release/Eternity070628/WacOS?style=flat&label=Release)](https://github.com/Eternity070628/WacOS/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Eternity070628/WacOS/total?style=flat&label=Downloads&color=brightgreen)](https://github.com/Eternity070628/WacOS/releases)
[![Stars](https://img.shields.io/github/stars/Eternity070628/WacOS?style=flat&logo=github&label=Stars)](https://github.com/Eternity070628/WacOS/stargazers)
![Windows 11](https://img.shields.io/badge/Windows-11-0078D4?style=flat&logo=windows11&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-native-B7410E?style=flat&logo=rust&logoColor=white)

[![Download WacOS](https://img.shields.io/badge/DOWNLOAD-WacOS_for_Windows_11-0A84FF?style=for-the-badge&logo=windows11&logoColor=white)](https://github.com/Eternity070628/WacOS/releases/latest)
[![Grupo do QQ](https://img.shields.io/badge/QQ_GROUP-1126958153-12B7F5?style=for-the-badge&logo=tencentqq&logoColor=white)](#comunidade)

</div>

O WacOS roda sobre o Windows — mesmo kernel, drivers e programas — e substitui aquilo que você vê e toca: a barra
de menus, o Dock, um gerenciador de arquivos no estilo do Finder, o Spotlight, a Central de Controle, a Central de
Notificações, o Mission Control, o Launchpad, as barras de título das janelas e um conjunto de aplicativos
integrados. É um projeto independente: um shell de desktop no espírito do macOS, escrito do zero. Escolha o visual
**Golden Gate**, o Tahoe com Liquid Glass, o Sequoia ou o clássico Aqua de 2007. Tudo é Rust nativo (Win32,
Direct2D, DirectComposition), sem Electron e sem visualizações da Web.

## Destaques

- **Barra de menus** com os menus reais do app em foco, ícones de status, a bandeja do sistema e a opção de colocá-la
  embaixo, ao lado do Dock.
- **Dock** com ampliação, indicadores de apps abertos, pilhas, janelas minimizadas e a Lixeira; embaixo, à esquerda
  ou à direita, ocultação inteligente e espaçamento, cantos, cor e opacidade próprios.
- **Finder**, **Spotlight** (apps, arquivos, pastas, a web, cálculos e cerca de 200 ajustes do Windows), **Central de
  Controle**, **Central de Notificações**, **Mission Control**, **Launchpad**, **Quick Look**, **Stage Manager** e
  **Cantos ativos**.
- **Barras de título do Mac** (luzes, cantos arredondados, sombras) nas janelas de outros programas, inclusive apps
  GTK; com a opção experimental para apps que desenham a própria barra (Chrome, Edge, Discord, apps Electron).
- **Alertas no estilo do Mac** no lugar das caixas de mensagem do Windows, e a janela Abrir/Salvar do Mac pelo Finder.
- **Aplicativos integrados**: Ajustes do Sistema, Monitor de Atividade, Terminal, Calculadora, Notas, Lembretes,
  Calendário, TextEdit, Visualização, Fotos, Música, QuickTime Player, Relógio, Clima, Contatos, Time Machine e mais.
- **Siri com IA**: pergunte digitando ou falando, com o serviço de IA que você escolher, com sua própria chave, um
  modelo local (Ollama, LM Studio) ou um app de IA em que você já está conectado.
- **Ilha Dinâmica** para música, temporizadores, notificações e volume, com histórico de área de transferência
  criptografado opcional.
- **Modo Jogo**, pressão de memória e App Nap, estilos de ícone, cores de destaque, 13 idiomas.

## Capturas de tela

| Golden Gate | Tahoe com Liquid Glass |
|---|---|
| ![Área de trabalho, Golden Gate](docs/screenshots/golden-gate-desktop.png) | ![Área de trabalho, Tahoe](docs/screenshots/desktop.png) |
| **Sequoia** | **Aqua clássico de 2007 (Leopard)** |
| ![Área de trabalho, Sequoia](docs/screenshots/sequoia-desktop.png) | ![Dock, Leopard](docs/screenshots/leopard-dock.png) |

Os temas são escolhidos em Ajustes do Sistema > Aparência > Tema. Trocar de tema nunca altera seu papel de parede.
Mais capturas (Finder, Central de Controle, Quick Look, Ajustes do Sistema e cada tema) estão em
[`docs/screenshots`](docs/screenshots).

## Instalação

1. Baixe o arquivo `WacOS-<data>.zip` na [versão mais recente](https://github.com/Eternity070628/WacOS/releases/latest).
2. Extraia em qualquer lugar e abra o **`WacOSSetup.exe`**: ele instala, atualiza, altera e desinstala o WacOS.

O WacOS é instalado só para o seu usuário, sem direitos de administrador, em `%LOCALAPPDATA%\Programs\WacOS`, e
registra tudo o que muda em `instalacao.log`, na mesma pasta. Para desinstalar, use **Configurações > Apps > Apps
instalados > WacOS**. Feche o shell com `Ctrl+Alt+Shift+F12`; a saída de emergência (devolve o Explorer) é
`Ctrl+Alt+Shift+F11`.

A instalação também permite instalar só os aplicativos integrados, só as barras de título do Mac nos seus outros
programas, ou os dois, mantendo a barra de tarefas e o Explorer do Windows como estão. O zip da versão pode incluir
fontes, sons, cursores e papéis de parede que não foram escritos para o WacOS: eles não fazem parte do repositório,
pertencem aos seus proprietários, não são cobertos pela licença do WacOS e são incluídos apenas para uso pessoal e
não comercial na sua própria máquina. Se você é titular de direitos e quer um arquivo removido, abra uma issue e ele
ficará fora do próximo pacote.

## Atualizações

Versões novas são publicadas como releases numeradas (`build-N`). **Ajustes do Sistema > Geral > Atualização de
Software** consulta o GitHub sozinho, mostra a versão instalada e a mais recente com os commits que você ainda não
tem, e **Atualizar agora** abre o `WacOSSetup.exe`, que baixa o pacote, confere o SHA-256 dele com o publicado e
instala. Só programas, ícones e sons são substituídos; seus ajustes permanecem.

## Privacidade e segurança

Sem telemetria, sem contas, sem servidor nosso. O WacOS acessa um conjunto pequeno e documentado de hosts:
`api.open-meteo.com` e `geocoding-api.open-meteo.com` (clima e busca de cidades), `date.nager.at` (feriados
públicos), `suggestqueries.google.com` (sugestões do Spotlight, ligadas por padrão) e `api.github.com` com
`github.com` (verificação de atualização e download do pacote). Use atrás de um firewall e observe você mesmo: a
verificação de atualização aparece como `powershell.exe`. Ele registra uma única tarefa agendada com direitos
normais de usuário — sem serviços, sem drivers, sem administrador — e a desinstalação remove tudo.

A DLL da barra de título nunca entra em jogos, lançadores ou qualquer coisa com anti-cheat, e se recusa a iniciar
dentro de um jogo mesmo se tentasse. Adicione exceções em `%APPDATA%\Shell\janelas-excluidas.txt`. Todo o código
está neste repositório: leia e compile você mesmo.

## Comunidade

Perguntas, relatos de bugs e pedidos de recursos são bem-vindos.

- **Grupo do QQ: `1126958153`** — procure esse número no QQ e entre. É o jeito mais rápido de falar comigo e o
  melhor lugar para relatar um problema ou pedir ajuda em chinês.
- **[Issues](https://github.com/Eternity070628/WacOS/issues)** — para um bug reproduzível ou um pedido concreto.
  Capturas de tela e vídeos curtos ajudam muito.
- **Pull requests são bem-vindos.** Veja o [CONTRIBUTING.md](CONTRIBUTING.md).

## Compilação

O WacOS é escrito em **Rust** desde o build-63 (a edição antiga em C++, em `src/`, está congelada, tag `cpp-final`).
Requisitos: [Rust](https://rustup.rs) (estável, mais o alvo `i686-pc-windows-msvc` para a DLL de 32 bits da barra de
título), Visual Studio 2022 Build Tools (linker MSVC) e o Windows 10/11 SDK (`rc.exe` para ícones e informações de
versão).

```
rustup target add i686-pc-windows-msvc
powershell -File rust-teste\build-rust.ps1 -Unica     tudo, saída em rust-teste\dist\WacOS-Unica\bin
cd rust-teste && cargo build -p wacos-shell            conferência rápida de um crate
tools\empacotar.ps1 -Bin rust-teste\dist\WacOS-Unica\bin   o pacote do instalador (dist\WacOS-<data>.zip)
```

## Estrutura

Todo o código fica em `rust-teste/`, um workspace Cargo:

- `shell`: o shell (barra de menus, Dock, Spotlight, Central de Controle, Mission Control, Ilha Dinâmica, Liquid Glass).
- `apps/*`: Finder, Ajustes do Sistema (`ajustes`), Monitor de Atividade (`monitor`) e os outros apps integrados.
- `janelas`: as barras de título do Mac injetadas nos outros programas; `dialogo`: os painéis e alertas do Mac.
- `comum`: código compartilhado (nomes, arquivos de idioma em `comum/idioma`, vidro, sombras, ajustes).
- `instalador`: scripts de instalação, atualização e desinstalação. `tools`: ferramentas de build e empacotamento.
- `src/`: a edição antiga em C++, mantida apenas como referência; pull requests ali não são mais aceitos.

## Licença

**O WacOS disponibiliza seu código-fonte, mas não é um projeto de código aberto.** Copyright (c) 2026, todos os
direitos reservados. Consulte o [LICENSE](LICENSE) para conhecer os termos completos. Você pode ler o código,
compilá-lo e executar o WacOS nos seus próprios PCs para uso pessoal, além de enviar pull requests; você não pode
copiar o código para outro projeto, redistribuir o WacOS (reuploads, espelhos, repacotamentos, versões modificadas)
nem utilizá-lo comercialmente sem autorização por escrito. Quer usar ou adaptar algo do WacOS? Abra uma issue e
peça autorização primeiro.

Os ícones, fontes, sons, cursores e papéis de parede incluídos no pacote de lançamento, assim como qualquer outro
material de terceiros, não são cobertos por essa licença: eles pertencem aos seus respectivos proprietários, são
incluídos apenas para uso pessoal e não comercial, e qualquer titular pode pedir a remoção de um arquivo. Um mod do
Windhawk em `docs/windhawk/bloqueio-sequoia/` é derivado de código GPL-3.0 e mantém essa licença.

## Observação

O WacOS não é um produto da Apple e não tem nenhuma afiliação, endosso ou patrocínio da Apple Inc. Não é um porte,
uma cópia nem uma versão modificada do macOS: é um shell independente, pessoal e não comercial para o Windows, que
busca inspiração visual no macOS. Apple, macOS, Mac OS X, Finder, Spotlight, Siri, Liquid Glass e Apple
Intelligence são marcas da Apple Inc., citadas aqui apenas para descrever em que visual cada tema se inspira. Todas
pertencem à Apple. Ícones, fontes, sons, cursores e papéis de parede de terceiros incluídos no pacote de lançamento
continuam sendo propriedade dos seus donos e são destinados apenas a uso pessoal.
