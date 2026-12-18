<p align="center"><img src="docs/icons/icon.png" width="96" alt="Logo do Desktop Companions: um gato laranja de pixels deitado sobre um monitor"></p>

<h1 align="center">Desktop Companions</h1>

<p align="center"><b>Pequenos animais de pixels para Windows que vivem na sua barra de tarefas e nas bordas superiores das suas janelas.</b><br>
Escrito em Rust. Dois exe pequenos, sem runtime, sem conta, nada para configurar.</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2011%20x64-e8833a" alt="Windows 11 x64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Desktop%20Companions%20License%201.0-e8833a" alt="Licença: Desktop Companions License 1.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Português (Brasil)</b> · <a href="README.ru.md">Русский</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a></p>

<p align="center"><img src="docs/screenshots/hero.png" alt="Oito animais de pixels com acessórios sobre um fundo liso: um pato com cartola, um pinguim com chapéu de festa e óculos, um sapo com coroa, um gato com óculos de sol, o Claude e um caranguejo com boné andam na barra de tarefas, um alienígena com auréola e um slime com chapéu de mago estão em cima de uma janela escura"></p>

<div align="center">

### Download

**[DesktopCompanions-Setup.exe da última versão](https://github.com/MinecollYT/desktop-companions/releases/latest)** · Windows 11 x64 · instala por usuário, sem direitos de administrador

</div>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2,5 MB</h3>de memória privada<br><sub>um companheiro andando por aí</sub></td>
    <td align="center" width="25%"><h3>~0,5 %</h3>de um núcleo da CPU<br><sub>um companheiro andando, 3,7 % com 50</sub></td>
    <td align="center" width="25%"><h3>1</h3>thread<br><sub>sem GPU, sem framework de interface no processo dos animais</sub></td>
    <td align="center" width="25%"><h3>0</h3>contas ou rastreamento<br><sub>a configuração e o save ficam no seu PC</sub></td>
  </tr>
</table>

## Por que o Desktop Companions

- **Eles usam a área de trabalho que você já tem.** Os animais andam pela barra de tarefas e pelas
  bordas superiores das janelas abertas, sobem pelas laterais, ficam pendurados no teto e caem
  quando você move uma janela.
- **Eles continuam pequenos.** Um companheiro usa cerca de 2,5 MB de memória privada e meio por
  cento de um núcleo enquanto anda. Quando nada se move, nada é desenhado. Os números estão em
  [Desempenho](#desempenho).
- **Eles não observam o que você digita.** Para reagir à digitação, o programa só pergunta ao
  Windows a hora da última entrada. Não há hook de teclado. Veja [Privacidade](#privacidade).
- **Você pode desligar tudo.** Cada comportamento tem seu próprio interruptor nas configurações,
  de pegadas a roubo do cursor.

## Recursos

<p align="center"><img src="docs/animations/walk.gif" alt="Animação: pato, gato, caranguejo, sapo, pinguim, slime, alienígena e Claude andam da esquerda para a direita sobre uma barra escura"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/window-edge.png" alt="Um alienígena com auréola e um slime com chapéu de mago estão na borda superior de uma janela escura, com pegadas e um rastro de gosma atrás deles"><br><b>Bordas de janela</b><br>Toda borda superior visível de uma janela é chão. As partes cobertas de uma janela são ignoradas.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/accessories.png" alt="Um gato com óculos de sol e cachecol, um caranguejo com boné azul e o Claude com óculos de pixels na barra de tarefas, pequenos corações acima do caranguejo e do Claude"><br><b>Acessórios</b><br>16 chapéus, óculos e mais. Cada um serve em qualquer animal e tem sua própria vista de frente, de lado e de costas.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/footprints.png" alt="Um pato anda para a esquerda na barra de tarefas, um pinguim com chapéu de festa está ao lado de uma bola vermelha, pegadas cinzentas ao longo da borda atrás deles"><br><b>Pegadas</b><br>Cada animal deixa suas próprias marcas e partículas. Elas somem depois de alguns segundos.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/context-menu.png" alt="Menu de clique direito de um companheiro: Fazer carinho, Alimentar, Acessórios, Iniciar modo foco, Ativar som, Remover este companheiro, Configurações, Sair"><br><b>Menu de clique direito</b><br>Fazer carinho, alimentar, vestir ou remover um único companheiro.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-pets.png" alt="Janela de configurações em estilo retrô de 8 bits, aba Pets: oito cartões de animais e uma quantidade de 1 a 5 por animal"><br><b>Escolha sua turma</b><br>Escolha os animais e quantos de cada.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-wardrobe.png" alt="Configurações, aba Guarda-roupa para o pato: 16 acessórios com bordas coloridas por raridade, cartola e gravata-borboleta marcadas como em uso, monóculo, mochila e aura de arco-íris bloqueados"><br><b>Guarda-roupa</b><br>Vista cada companheiro. A cor da borda mostra a raridade, os itens bloqueados vêm de presentes.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-behavior.png" alt="Configurações, aba Comportamento: interruptores de ligado e desligado para movimento, humor, mouse e caos"><br><b>Comportamento</b><br>Um interruptor por comportamento: movimento, humor, mouse e caos.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/animals.png" alt="Os oito animais em fila, vista de frente, uma vez sem nada e outra com cartola e óculos"><br><b>Nove animais</b><br>Alienígena, pato, caranguejo, Claude, gato, Garfield, sapo, pinguim e slime, pixel art de 32x32 desenhada para este projeto.</td>
  </tr>
</table>

## Todos os recursos

**Animais**

- Nove animais: alienígena, pato, caranguejo, Claude, gato, Garfield (um gato rajado laranja
  fofinho baseado em um gato de verdade), sapo, pinguim e slime. Pixel art original de 32x32,
  ampliada em passos inteiros para os pixels ficarem nítidos. 17 animações cada um, vista de
  frente, de lado e de costas.
- Variantes de cor: seis por animal (sete para o gato; o Garfield tem um único visual fixo), uma aleatória para cada companheiro novo,
  alterável por companheiro no Guarda-roupa. Cada companheiro também tem um tom um pouco
  diferente (pode ser desligado).
- Até 100 companheiros ao mesmo tempo, em qualquer mistura. Eles se notam e se encontram.
- O tamanho pode ser alterado nas configurações.

**Movimento** (cada um pode ser desligado)

- Andar pela barra de tarefas e pelas bordas superiores das janelas, sentar e dormir lá.
- Subir pelas bordas de janelas e da tela, andar pelo teto.
- Gravidade: um companheiro cai quando sua janela é movida, minimizada ou fechada, e depois que
  você o joga.
- Vários monitores, também com DPI misto, coordenadas negativas e monitores conectados ou
  desconectados.
- Se esconde enquanto um jogo ou vídeo roda em tela cheia.
- Pulam para bordas de janela ao alcance. Gato, sapo e alien pulam melhor, Garfield raramente,
  pato e pinguim só batem as asas até bordas baixas. O slime sobe por todas as bordas da tela e
  atravessa o teto de cabeça para baixo; gato e caranguejo escalam as laterais das janelas, pato e
  pinguim nunca escalam.

**Comportamento** (cada um pode ser desligado)

- Reage quando você digita e adormece quando você sai.
- Se ocupa sozinho: brinca, brinca com brinquedos ou senta numa borda de costas para você e
  observa a tela.
- Persegue o cursor do mouse.
- Fica emburrado quando você tira o brinquedo dele.
- Personalidades: cada animal tem seu temperamento. Gatos roubam o cursor e dormem muito, Garfield
  é quem mais dorme e come, o pato segue os outros, o pinguim se aconchega, Claude lê muito e nunca
  rouba o cursor, o slime fica grudado nas paredes. Desligado, todos se comportam igual.
- Cochilos de vez em quando, não só quando você sai. Gatos mais que todos, Garfield acima de tudo.
  Um clique os acorda.
- Ações próprias: gatos se lambem, amassam pãozinho e derrubam a decoração das bordas das janelas,
  Garfield deita numa caixa de papelão e rola de barriga para cima, o pato anda em fila e chapinha
  numa poça, o pinguim desliza de barriga, o sapo pula e pega moscas, o caranguejo se enterra e
  carrega uma concha, o alien se teletransporta e puxa notas com um raio trator, Claude pensa, o
  slime pinga do teto e come notas adesivas.

**Mouse** (cada um pode ser desligado)

- Clique em um companheiro para fazer carinho. Só passar o mouse por cima não faz nada.
- Alimente pelo menu de clique direito (a comida vem da loja).
- Pegue e jogue.
- Se você clicar demais, ele se irrita (3 cliques em 2 s) e depois morde (5 cliques em 2 s,
  ajustável). Ele também pode roubar seu cursor por um instante.
- Menu de clique direito em cada companheiro.

**Caos** (cada um pode ser desligado)

- Pegadas e partículas que somem, diferentes para cada animal.
- Traz imagens de uma pasta à sua escolha para a área de trabalho.
- Traz notas adesivas com frases; você pode escrever as suas.
- Arrasta outras janelas um pouco. Desligado por padrão.
- Claude traz mensagens de erro falsas e inofensivas no seu próprio estilo pixel. Um clique as fecha.

**Coleção**

- Um presente por temporizador (por padrão a cada 60 minutos) com seis raridades, de Comum a Exótico.
- Duplicatas viram moedas. Moedas compram comida, brinquedos e decoração na loja. Tudo fica local
  e não pode ser trocado.
- 16 acessórios, comida, brinquedos e decoração, como um globo de neve, uma planta e uma lâmpada
  de lava com os quais os companheiros brincam.
- 15 conquistas locais.

**Som e foco**

- Sons por animal, volume e mudo.
- Modo foco com temporizador: os companheiros ficam quietos, sem travessuras, sem sons, sem
  perseguir o cursor.
- Alarmes e lembretes repetidos.

**Controle**

- Ícone na bandeja com menu, iniciar com o Windows (opcional), segurar Esc para sair.
- Alemão e inglês, alternáveis, todos os textos em arquivos.
- Mods: animais, acessórios, itens, conquistas e textos próprios. Veja [Mods](#mods).
- Atualização automática assinada (pode ser desligada). Veja [Privacidade](#privacidade).

## Controles

| Ação | O que acontece |
|---|---|
| Clique esquerdo em um companheiro | Fazer carinho. Vários cliques rápidos o irritam. |
| Arrastar um companheiro | Pegá-lo. Soltar em movimento o joga. |
| Clique direito em um companheiro | Menu: carinho, alimentar, acessórios, modo foco, mudo, remover este companheiro, configurações, sair |
| Clique direito no ícone da bandeja | Menu: adicionar companheiro, remover companheiro, pausar, modo foco, mudo, configurações, sair |
| Clique duplo no ícone da bandeja | Abrir as configurações |
| Segurar Esc (2 s por padrão) | Sair. O tempo pode ser alterado ou definido como 0 para desligar. |

## Configurações

`companions-settings.exe` abre pelo menu da bandeja. É um processo separado, então só usa memória
enquanto a janela está aberta. Cada alteração é salva na hora e os companheiros a aplicam sem
reiniciar.

| Aba | Conteúdo |
|---|---|
| Pets | Animais e quantos de cada, tamanho, leve variação de cor por companheiro |
| Guarda-roupa | Cor e acessórios por companheiro, loja de comida, brinquedos e decoração |
| Comportamento | Interruptores de movimento, humor, mouse e caos, pasta de imagens, textos próprios das notas adesivas |
| Foco | Temporizador de foco, alarmes, lembretes |
| Som | Sons dos animais, volume |
| Sistema | Iniciar com o Windows, ocultar em tela cheia, todos os monitores, tempo do Esc, pasta de mods |
| Conquistas | Progresso |

Todos os arquivos ficam em `%APPDATA%\DesktopCompanions`:

| Arquivo | Conteúdo |
|---|---|
| `config.toml` | Configurações |
| `save.toml` | Moedas, itens, conquistas, estatísticas |
| `mods\` | Mods |
| `memes\` | Pasta de imagens padrão |

Defina a variável de ambiente `DESKTOP_COMPANIONS_DIR` para usar outra pasta, por exemplo para uma
instalação portátil.

## Mods

Mods são permitidos. Eles são carregados da pasta de mods e não alteram o programa em si.

Um mod é uma pasta em `%APPDATA%\DesktopCompanions\mods\` com um `mod.toml`. Ele usa o mesmo
formato das definições embutidas em [crates/core/builtin/builtin.toml](crates/core/builtin/builtin.toml):

- `[[animal]]`: uma folha de sprites (PNG, quadros de 32x32, uma linha por animação), pontos de
  âncora para acessórios, sons e pegadas.
- `[[animal.variant]]`: variantes de cor de um animal, uma tabela de cor de origem para cor de
  destino para a folha de sprites, pegadas e partículas. Os nomes vão em `lang/*.toml` como
  `variant.<animal>.<id>`.
- `[[item]]`: acessórios (espaço cabeça, olhos, pescoço ou corpo), comida, brinquedos e decoração,
  com raridade e preço.
- `[[achievement]]`: uma estatística e um limite.
- `[animal.traits]`: temperamento e habilidades de um animal (pesos, duração do cochilo, altura do
  pulo, escalada, ações próprias). Valores fora da faixa são limitados.
- `lang/en.toml` e `lang/de.toml`: nomes e textos. Uma lista `notes = [ ... ]` adiciona suas
  próprias notas adesivas. O botão Textos na aba Comportamento cria esse arquivo para você.

Uma entrada com o mesmo ID de uma embutida a substitui. Os caminhos dentro de um mod são relativos
à pasta do mod. Arquivos de mod quebrados são ignorados; o resto carrega normalmente.

## Privacidade

O Desktop Companions não tem contas, telemetria nem anúncios. Configuração, save e mods ficam na
pasta do aplicativo no seu PC.

**Busca de atualizações:** o aplicativo pergunta ao GitHub se existe uma versão mais nova. É a única
conexão de rede que ele faz.

- **Quando:** 60 s depois de iniciar e depois a cada 24 h.
- **Para onde:** `api.github.com` para a verificação. Quando você instala uma atualização, o
  download também vem de `github.com` e do servidor de downloads do GitHub
  (`*.githubusercontent.com`).
- **O que é enviado:** só o User-Agent `desktop-companions/<versão>`. Nenhum dado de usuário,
  nenhum ID, nenhuma configuração, nenhuma telemetria. O GitHub vê seu endereço IP como em qualquer
  acesso web, veja a [Declaração de Privacidade do GitHub](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).
- **Assinada:** toda atualização é assinada com ed25519 e verificada antes de ser instalada:
  assinatura, SHA-256 e uma versão maior que a instalada.
- **Desligar:** Settings > System > Updates > "Check for updates" desligado. Aí o aplicativo não
  abre nenhuma conexão de rede por conta própria; só o botão "Check now" ainda consulta o GitHub
  quando você clica nele.
- **Log:** o último resultado fica salvo localmente em `%LOCALAPPDATA%\DesktopCompanions\update.log`.

O que o programa lê e faz, conferido no código:

- **Digitação:** só `GetLastInputInfo`, que informa a hora da última entrada de teclado ou mouse,
  não qual tecla. Não há hook de teclado e nada é registrado.
- **Esc para sair:** `GetAsyncKeyState` consulta somente a tecla Esc.
- **Mouse:** a posição do cursor é lida para carinho, arrastar e perseguir. O roubo do cursor o
  move com `SetCursorPos`.
- **Janelas:** posição e tamanho das janelas visíveis, para saber onde os companheiros podem ficar.
  Os títulos das janelas não são lidos. Só "arrastar janelas" move outras janelas, e isso fica
  desligado por padrão.
- **Imagens:** lidas somente da pasta que você escolher (ou da pasta `memes`).
- **Iniciar com o Windows:** grava um valor em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  somente quando você ativa, e o remove quando você desativa.

## Desempenho

Build release, Windows 11, 2560x1440, 60 s por execução, som no mudo:

| | |
|---|---|
| 1 companheiro andando | **2,5 MB** de memória privada, **0,49 %** de um núcleo, 1 thread |
| 1 companheiro parado | **2,4 MB**, **0,26 %** |
| 10 companheiros | **6,7 MB**, **2,66 %** |
| 50 companheiros | **8,8 MB**, **3,70 %** |
| 100 companheiros | **10,8 MB**, **8,65 %** |
| Janela de configurações | ~54 MB enquanto aberta, **0** depois de fechar (processo separado) |
| `companions.exe` | **2,2 MB**, sprites e sons embutidos |

Como: os animais são janelas em camadas do Win32 desenhadas na CPU, sem contexto de GPU e sem
framework de interface. Nada é redesenhado enquanto nada muda, as mudanças de janela chegam por
hooks de eventos em vez de polling, todos os movimentos de janela de um quadro saem em um único
lote e os companheiros em repouso só são atualizados no próximo quadro de animação.

Todos os números e como foram medidos: [docs/benchmarks.md](docs/benchmarks.md) (em inglês).

## Instalação

Requer Windows 11 x64. O Windows 10 x64 deve funcionar, mas não foi testado.

Baixe `DesktopCompanions-Setup-<version>.exe` na página de [Releases](https://github.com/MinecollYT/desktop-companions/releases) e execute. Ele instala
por usuário em `%LOCALAPPDATA%\Programs\Desktop Companions`, sem direitos de administrador (a pasta
pode ser alterada). Opções: iniciar com o Windows, atalho na área de trabalho. As atualizações se
instalam sozinhas (veja [Privacidade](#privacidade)).

Para remover: Configurações do Windows > Aplicativos > Aplicativos instalados > Desktop Companions >
Desinstalar. Suas configurações e seu progresso ficam, a menos que você confirme a remoção.

O instalador ainda não tem assinatura Authenticode, então o SmartScreen avisa no primeiro download.
Confira em vez disso a assinatura da versão como descrito em [docs/releasing.md](docs/releasing.md#verifying-a-download-yourself).

## Status e limitações conhecidas

- Somente Windows.
- Valores como o tempo para as pegadas sumirem, a velocidade de caminhada ou os pesos dos presentes
  só existem no `config.toml`, não na janela de configurações.

## Compilar a partir do código-fonte

Você precisa do Windows, da toolchain estável do Rust e das MSVC Build Tools com um SDK do Windows.
Compilar para uso próprio é permitido. Repassar builds ou versões modificadas não é permitido
(veja [Licença](#licença)).

```
cargo build --release
cargo test
```

Os exe ficam em `target\release\`. Com `DESKTOP_COMPANIONS_PROF=1`, o programa grava medições de
tempo por fase em `prof.log`, na pasta do aplicativo.

## Créditos

Construído com [GPUI](https://www.gpui.rs/) (janela de configurações), [windows-rs](https://github.com/microsoft/windows-rs),
[png](https://github.com/image-rs/image-png), [image](https://github.com/image-rs/image),
[serde](https://serde.rs/) e [toml](https://github.com/toml-rs/toml).

- Fontes: [Pixelify Sans](https://github.com/eifetx/Pixelify-Sans) e
  [Silkscreen](https://github.com/googlefonts/silkscreen), SIL Open Font License 1.1
  ([crates/settings/assets/fonts](crates/settings/assets/fonts)).
- Sons: amostras CC0 de [Kenney](https://kenney.nl/) e [Freesound](https://freesound.org/),
  cada fonte está listada em [assets/sounds/CREDITS.md](assets/sounds/CREDITS.md).
- Animais, acessórios e itens: desenhados para este projeto.

## Licença

[Desktop Companions License 1.0](LICENSE), baseada na PolyForm Strict License 1.0.0, mas não é uma
licença PolyForm. Vale o texto em inglês em [LICENSE](LICENSE); isto é apenas um resumo:

- **Permitido:** usar para qualquer finalidade, também no trabalho e em empresas. Carregar seus próprios mods.
- **Não permitido:** vender ou pedir qualquer coisa em troca, também em pacotes ou atrás de um
  paywall. Alterar ou criar obras derivadas. Repassar de qualquer forma, também de graça ou dentro
  de uma empresa. Todos baixam desta página do GitHub; compartilhar o link é permitido.

As fontes mantêm a SIL Open Font License 1.1 e os sons a licença CC0.

## Aviso sobre IA

O Desktop Companions é feito com o Claude, mas testado por um humano normal :)
