# Registro de mudanças do `libcosmic-gtk`

Histórico das mudanças, em português, na ordem em que foram feitas (as mais novas no fim). A referência do visual do libcosmic e as regras do projeto ficam em [`AGENTS.md`](../AGENTS.md). O projeto se chamava `libcosmic-gtk-appearance` até 2026-12-13; as entradas anteriores à renomeação citam os nomes e caminhos daquela época.

### 2026-12-11: limpeza com base neste documento

Toda a folha de estilos foi conferida contra as seções 2 a 18. Correções, sempre na direção do libcosmic:

| Elemento | Antes | Agora (origem) |
|---|---|---|
| Controles da janela sem foco | `opacity: 0.75/0.80` no botão, que esmaecia também o fundo de hover | só o ícone com alpha 0.75/0.80 (`button/widget.rs`, `headerbar_alpha`) |
| Hover do item de menu e raiz aberta da barra de menus | `primary.component.hover` / `icon_button.hover` | `background.component.hover` (`Button::MenuItem`, `menu_bar.rs` `path`); campo novo `Decorations::bg_component_hover`, lido do COSMIC |
| Atalho no menu | `bg.on` @0.5 | texto do item × 0.75 (`menu_tree.rs`) |
| Separadores de menu e popover | `bg_component_divider`, recuo `space_xxs` | `bg_divider`, recuo fixo de 8px (`Rule::LightDivider`, `Padded(8)`) |
| Lista do dropdown e do combo | borda de 1px, `padding: 4px 16px`, `min-height: 28px`, peso normal | sem borda, padding 8, sem altura mínima, selecionado em semibold (`dropdown/menu/mod.rs`) |
| Calendário GTK 4 | selecionado `neutral_5` @0.2 + negrito, hoje em negrito | selecionado `Suggested`, hoje `Standard`, dias `Text`, outro mês `Text` desabilitado, sem negrito (`calendar.rs`) |
| Calendário GTK 3 | selecionado `neutral_5` @0.2 + negrito | `accent` / `accent.on` |
| Switch | 52×28 (o padding de 2px somava ao `min-width: 48px`) e sem hover | 48×24 medidos nos dois toolkits, hover `over(neutral_10 @ 0.1, trilho)` (`toggler`); no GTK 3, botão sem a borda de 1px do Adwaita |
| Trilho da barra de rolagem | cor do tema | `small_widget` @0.7 (`Scrollable::Permanent`) |
| OSD | `neutral_2` @0.85, desabilitado @0.45 (sem origem) | `neutral_2` opaco (superfície do tooltip/toast), hover/pressionado com os overlays de botão, desabilitado com metade do alpha |
| Ícone do item de menu (GTK 3) | `margin-right: 8px` | `space_xxs` |
| Fallbacks do tema claro | `bg_on`, `bg_divider`, `primary_component_hover`, `small_widget` diferentes do tema padrão | iguais a `/usr/share/cosmic/com.system76.CosmicTheme.Light/v2` (os 48 campos do escuro e do claro foram conferidos contra o COSMIC) |

**Conflito de cascata corrigido**: o popup do `GtkDropDown` e do `GtkComboBox` do GTK 4 é um `popover.menu`. As regras `popover.menu list(view) > row` (0,1,3) de `menu.css` venciam as do dropdown (0,0,4), e as linhas nunca receberam o `radius_m` pedido. As regras do dropdown agora têm também as formas `popover.menu`.

**Verificação**:
- 98 testes passando, mais o teste que carrega o CSS no GTK 3, no GTK 4 e no libadwaita reais.
- Testes novos: `menus_take_their_colours_from_the_background_component`, `calendar_days_are_the_buttons_libcosmic_draws_them_with`, `osd_surfaces_use_the_opaque_libcosmic_overlay_colour`.
- Testes que afirmavam as decisões antigas foram reescritos para afirmar o libcosmic:
  - opacidade do ícone em vez da do botão;
  - switch com 48×24 por fora;
  - recuo fixo de 8px;
  - semibold no dropdown;
  - `neutral_10` sobre o accent só no switch.
- Nenhuma declaração morta ou repetida nos dois toolkits.
- Medido em janelas reais: controles com 32px, check de 16px, switch de 48×24 nos dois toolkits.

### 2026-12-11: segunda passada (GTK 3 contra GTK 4)

As variáveis que cada arquivo usa foram comparadas entre os dois toolkits. A maior parte da diferença vem de nós que só existem em um deles: toast, `image-text-button`, popup do LibreOffice, e o fundo do popover, que no GTK 4 vem do `@popover_bg_color` exportado pelo COSMIC. O que era desenho divergente foi corrigido:

| Elemento | Antes | Agora (origem) |
|---|---|---|
| Botão de alternar painel no cabeçalho (GTK 3) | `radius_xl` como os demais ícones | `nav_toggle_radius` (`Button::NavToggle`), igual ao GTK 4; o `GtkMenuButton` fica de fora por ter `.popup` |
| `toggle-group` do libadwaita | cores do libadwaita, `--active-toggle-bg-color` = `nav_active` (0.2) | controle segmentado (seção 14.2): grupo `component.base`, ativo `neutral_5 @ 0.1`, hover `@ 0.2`, pressionado `@ 0.15`, texto `accent_text`; valores novos `segment_active`, `segment_hover`, `segment_pressed` |
| `inline-view-switcher` | herdaria o fundo do grupo | transparente, como a `TabBar` |
| Cabeçalho de coluna (`columnview`, `treeview`) | fundo no hover e ao pressionar | sem fundo em nenhum estado (o libcosmic usa texto `heading` numa `mouse_area`); os estados ficam na regra transparente para que `button:hover` (0,1,1) não os alcance |
| Linha selecionada da tabela GTK 4 em hover | `accent_hover` (sem origem) | removido: a tabela do libcosmic não tem hover |

Verificação: 98 testes e o teste com o GTK real passando, nenhuma declaração morta ou repetida, medidas inalteradas (switch 48×24, check 16px, controles 32px).

### 2026-12-11: terceira passada (Rust, documentação e alto contraste)

- **Rust**: sem código morto nem `allow(dead_code)`. Os únicos avisos de `-W unreachable_pub` são de estilo, em `ffi.rs`.
- **Documentação**: nenhum caminho citado no README ou nos scripts aponta para arquivo inexistente. Os caminhos `src/...` que o AGENTS.md cita fora deste projeto são do repositório do libcosmic. O README ganhou a linha sobre o esmaecimento de 0.75/0.80 dos controles da janela sem foco.
- **Valores × CSS**: todo valor calculado em `values.rs` é usado por algum arquivo, e todo `${...}` usado tem valor.

| Elemento | Antes | Agora (origem) |
|---|---|---|
| Trilho da barra de progresso em alto contraste | `bg_divider` | `neutral_6` (escuro) / `neutral_4` (claro), valor `progress_trough` (`iced.rs`, `progress_bar`); campo novo `Decorations::neutral_4`, lido da paleta, com padrão `#484848` / `#808080` de `/usr/share/cosmic` |
| Borda dos trilhos do slider e da barra de progresso em alto contraste | 1px nos dois temas | 1px `component.border` **só no claro** (`hc && !is_dark` no `slider` e no `progress_bar`), valor `hc_track_border` |
| Regra `dropdown > button, combobox > box > button.combo` em `combobox.css` | raio e `hc_control_border` | removida: nunca valia, porque `dropdown.css` e as regras `entry + button.combo` sempre a sobrescreviam. O alto contraste do botão é o contorno `inset` de `dropdown.css`, que não ocupa espaço, como no libcosmic. O valor `hc_control_border` saiu junto |

**Ferramenta nova de resíduo**: `residue.py` analisa os modelos sem expandir `${...}`, e por isso não via a borda morta acima, que só existia em alto contraste. A checagem agora também roda sobre o CSS renderizado de todas as variantes (escuro, claro, alto contraste, compacto, espaçoso, raios ímpares). O único caso que aparece é intencional: o `dnd tab` da regra de repouso perde fundo e cor para a regra "aberta", porque a aba arrastada é desenhada como selecionada.

**Teste novo**: `high_contrast_tracks_follow_libcosmic_slider_and_progress_bar`. São 99 testes, mais o teste com o GTK real. Medidas inalteradas.

### 2026-12-11: quarta passada (foco no GTK 3, scripts e exemplos)

- **Anel de foco no GTK 3**: `button:focus` fixava `-gtk-outline-radius: r_xl` para todo botão, e o GTK 3 não arredonda o contorno pelo `border-radius`. Botões OSD (`radius_s`), dropdown (`radius_m`), botões ligados (`radius_s` ou 0 nos cantos internos), alternador de painel, abas, botões de diálogo e cabeçalho de coluna ficavam com um anel redondo em volta de um botão de outro formato. O libcosmic desenha o anel com o raio do próprio controle (seção 10.2). Agora cada uma das 25 regras de raio de botão e de switch declara o mesmo `-gtk-outline-radius`, e a regra de foco não fixa raio. `checkbutton`/`radiobutton` usam `radius_s`, o mesmo que o GTK 4 dá ao botão inteiro. O GTK 4 não precisa disso: lá o `outline` segue o `border-radius`.
- **Scripts e exemplos**: `bash -n` passa em `tests/install.sh` e `tools/flatpak.sh` (não há `shellcheck` no sistema). `docs/`, `examples/`, `try.sh` e `tests/support/` são todos usados pelo README, pelo `justfile` ou pelos testes. As seis variáveis `COSMIC_GTK_APPEARANCE_*` lidas pelo código são as seis documentadas no README.
- **Pendente de decisão**: `examples/content-gtk*.css` usa `alpha(@card_bg_color, 0.55)`, um valor que não vem do COSMIC. É um exemplo opcional, carregado só com `COSMIC_GTK_APPEARANCE_CSS_EXTRA`, e não pode usar `${...}`. Ficou como está.

**Verificação**: 100 testes, mais o teste com o GTK real, que aceita o `-gtk-outline-radius` de um a quatro valores. Nenhuma declaração morta ou repetida, nos modelos nem no CSS renderizado de todas as variantes (exceto o `dnd tab` intencional). Medidas inalteradas.

### 2026-12-11: faixas sem desfoque no topo e à esquerda (GTK 4)

**Sintoma**: no Digitalizador de documentos (GTK 4.24.2), uma faixa no alto e outra à esquerda da barra de título ficavam translúcidas, mas sem desfoque: o papel de parede aparecia nítido.

**Causa**: o log (`COSMIC_GTK_APPEARANCE_DEBUG=1`) dizia "GTK is already loaded, the blur stays with it". A partir do 4.23.3, o GTK pede o desfoque pelo `backdrop-filter`, e sob o COSMIC a região dele chega deslocada pela margem de sombra. A biblioteca só consegue tirar o protocolo do GTK de dentro do processo se carregar antes dele, o que não acontece nesse app. O caminho certo é `GDK_WAYLAND_DISABLE` na sessão. O `just setup` gravava `~/.config/environment.d/95-cosmic-gtk-appearance.conf`, mas o gerenciador de usuário do systemd só lê `environment.d` ao iniciar. A sessão tinha começado antes da instalação, então a variável nunca chegou aos apps, que o COSMIC abre como serviços do systemd (`app-…@….service`).

**Correção** (`justfile`):
- receita privada `session-reload`: `systemctl --user daemon-reload` depois de gravar ou remover o arquivo, chamada por `session-enable`, `session-enable-user` e `session-disable`;
- na remoção, tira só `ext_background_effect_manager_v1` da variável do gerenciador e mantém o que o usuário tenha posto nela (o reload não esquece uma variável cujo arquivo sumiu);
- sem sessão do systemd, a receita só avisa que vale a partir do próximo login;
- `just status` consulta também o ambiente do gerenciador da sessão;
- `tests/install.sh` roda as receitas com `XDG_RUNTIME_DIR` e barramento falsos, para nunca recarregar a sessão real: 47 verificações passando, e a variável real continuou intacta.

Conferido abrindo o Digitalizador como serviço do systemd: "GDK was told to skip ext_background_effect_manager_v1, the blur is ours to drive" e "blur attached". Apps que já estavam abertos precisam ser reabertos.

### 2026-12-11: controles da janela mudando de tamanho no hover (GTK 4)

**Sintoma**: os botões minimizar, maximizar e fechar se mexiam ao passar o cursor.

**Causa**: no libadwaita esses botões são `button.image-button`, sem a classe `.titlebutton` do GTK 3. Em repouso, `button.image-button` (0,1,1), de `button.css`, vencia `windowcontrols > button` (0,0,2) e dava 7px de padding: 46×46. No hover, `windowcontrols > button:hover` (0,1,2) passava a vencer e zerava o padding: 32×32. O botão encolhia 14px e os vizinhos andavam junto.

**Correção**: `windowcontrols > button.image-button` na regra de repouso de `css/gtk4/headerbar.css`. Teste novo: `window_controls_keep_their_size_in_every_state`.

**Medição**: janelas reais GTK 4/libadwaita e GTK 3 com 47 e 27 widgets: controles da janela, botões do cabeçalho, botões planos e sugeridos, pílula, circular, toggle, menu e split button, seletor de visão, `toggle-group`, abas, botões ligados, campos, busca, dropdown/combo, spin, slider, check, radio, switch e linhas de lista e da barra lateral. Comparei posição e tamanho de todos os nós antes e depois de forçar hover, pressionado e marcado:
- GTK 4 antes da correção: os três controles da janela (46 → 32); depois, nada se mexe no hover.
- GTK 3: nada se mexe.
- Única mudança real que resta: a aba do `GtkNotebook` fica 1px mais larga ao ser **marcada**, pelo semibold da aba ativa (seção 14), e só ao clicar.
- Diferenças de 1px que aparecem uma vez por execução, em widgets diferentes a cada vez, vêm do primeiro ajuste de layout do texto, não do estado.

Os scripts de medição ficaram fora do repositório: forçam `Gtk.StateFlags.PRELIGHT`, `ACTIVE` e `CHECKED` em cada widget e comparam `compute_bounds` (GTK 4) ou a alocação (GTK 3) de todos os nós.

### 2026-12-11: varredura de elementos que mudam de tamanho com o estado

Para saber se o defeito dos controles da janela se repetia em outro lugar, montei janelas com o máximo de widgets possível. Em cada **nó real** forcei os estados e comparei o que o próprio GTK calcula: padding, borda, margem e fonte, mais `min-width`/`min-height` no GTK 3. Usar o GTK como avaliador pega dependências de classe que uma análise só do CSS não vê, como o `.image-button` dos controles.
- **GTK 4**: 451 nós; estados hover, pressionado, marcado, selecionado, foco, foco visível, desabilitado e janela sem foco; leitura depois de um quadro, porque o estilo só é recalculado no quadro seguinte. Com o CSS de antes da correção, o detector acusa os controles da janela (padding 7 → 0), o que confirma que funciona.
- **GTK 3**: 188 nós; mesmos estados, exceto foco visível; leitura direta pelo `GtkStyleContext` no estado pedido. Validado injetando `button:hover { padding: 20px }` por `COSMIC_GTK_APPEARANCE_CSS_EXTRA`.

**Resultado**:
- Nenhum nó muda de padding, borda, margem ou tamanho mínimo com o estado, nos dois toolkits.
- Sem o módulo também não muda nada, então não há defeito herdado.
- O que sobra é só o peso da fonte do item ativo (abas, seletores de visão, `stackswitcher`, `toggle-group` plano, linha selecionada da barra lateral), que passa de normal a semibold ao ser marcado ou selecionado, como no libcosmic.

**Defeito encontrado na varredura**: no `viewswitcher`, no `stackswitcher` e no `toggle-group` plano, o item **inativo** herdava o bold 700 dos botões do libadwaita. O ativo ficava em 600, ou seja, o inativo era mais pesado que o ativo, o contrário do libcosmic. A regra de repouso compartilhada de `tabs.css` agora declara `font-weight: normal`, nos dois toolkits. Teste novo: `inactive_tabs_and_switcher_items_are_normal_weight_like_libcosmic`.

### 2026-12-11: animações que o libcosmic não tem

**Pergunta**: algum defeito poderia aparecer como animação? A varredura anterior comparava só os valores finais de cada estado e não via duas coisas: as `transition` do tema, que mudam a propriedade aos poucos, e os estados que o GTK expressa por **classe** (`.hovering`, `.dragging` da barra de rolagem), não por flag de estado.

**Transições dos temas**: extraídas do próprio binário (`gresource extract`).
- libadwaita (`/org/gnome/Adwaita/styles/gtk.css`): 81 transições.
- Adwaita do GTK 3 (`gtk-contained-dark.css`): 49 transições.

Elas animam:
- fundo e cor de botões, abas, linhas, campos, check e radio, sliders e barras (200ms);
- o **anel de foco**, que desliza (`outline-width`/`outline-offset`, 200ms);
- a marca do check e do radio no GTK 3 (400ms);
- o raio das linhas de lista;
- a barra de rolagem (`transition: all`).

O §17 diz que no libcosmic essas mudanças são instantâneas.

**Correções**:

| O quê | Antes | Agora |
|---|---|---|
| Cor e fundo por estado, anel de foco, marca do check e do radio | animados pelo tema (200–400ms) | instantâneos. Arquivos novos `gtk4/transitions.css` e `gtk3/transitions.css`, por último na lista de componentes, com os nós que os temas animam. O switch fica de fora (o libcosmic o anima, 200ms), assim como a seta do expansor, o esmaecimento ao perder o foco da janela e o `bottom-sheet` |
| Barra de rolagem sobreposta, GTK 4 | trilho com margem 4 → 8 no hover, animado: a barra engordava de 16 para 22px e deslizava | margem 8 em todos os estados (`scrollable.rs`: largura 8, padding 8 na vertical). Na horizontal, o libcosmic não define padding e o iced não está disponível: vale o valor de hover do próprio tema (8) |
| Barra de rolagem sobreposta, GTK 3 | polegar com margem 0 e borda 1px em repouso, −1px e borda transparente de 4px no hover/arrasto (10 → 14px, animado em 300ms) | a geometria normal do Adwaita (−1px, 4px transparente) em todos os estados |

**Provas** (módulo instalado):
- **Animação**: o widget é renderizado 120ms e 450ms depois de mudar o estado. Uma transição de 200ms ainda está no meio do caminho em 120ms; uma mudança instantânea já terminou. Duas imagens em repouso dão iguais, o que mostra que a prova é estável.
  - GTK 4 (botão, plano, toggle, check, campo, switch, linha; hover, marcado, foco): antes, hover e marcado animavam em quase tudo; agora só o switch anima.
  - GTK 3: antes animavam botão, plano, toggle, check e campo, inclusive o foco; agora nada.
  - O pixel do fundo do botão seguido a cada 30ms ia de alpha `0x46` a `0x66` em ~250ms antes; agora fica em `0x66` desde o primeiro quadro.
- **Barra GTK 4** com `.hovering`/`.dragging`: nenhuma medida muda.
- A varredura de tamanho por estado continua limpa: só o peso da fonte do item marcado ou selecionado.

**Armadilha de verificação**: `cargo test` não recompila `target/release/libcosmic_gtk_appearance.so`; só `cargo build` (ou `just setup`) recompila. Antes de testar com `GIO_MODULE_DIR=target/release`, rode `cargo build --release`. Senão o GTK carrega o módulo antigo, e a prova mostra o estado anterior.

Testes novos: `state_colours_change_at_once_like_libcosmic`, `scroll_bars_keep_their_size_under_the_pointer`. Total: 104, mais o teste com o GTK real.

### 2026-12-11: limpeza de código morto e conflitos (do zero)

**Rust**: sem código morto. `cargo build` com `-W dead_code -W unused` não acusa nada. Todo item é usado fora dos testes, exceto `Values::entries`, que já é `#[cfg(test)]`. Os avisos de `unused_results` são de chamadas FFI cujo retorno não importa.

**CSS**: 44 declarações removidas. Cada uma repetia o valor que uma regra mais geral nossa já aplica, sem nenhuma regra nossa com outro valor no meio do caminho. Como o provider (801) vence o tema qualquer que seja a especificidade, a regra geral basta. A checagem foi feita em 7 variantes (escuro, alto contraste claro, compacto, raios ímpares e sem tema; vidro claro, opaco e sem vidro; com e sem desfoque), e só foi removido o que sobra em todas.

| Arquivo | Removido |
|---|---|
| `gtk3/button.css` (12) | `background-image: none` / `border-image: none` em `:hover`, `:checked`, `:active`, `:disabled`, `.flat`, `.link`, `.osd`, `.suggested-action`, `.destructive-action`: `button` e `button:*` já os definem |
| `gtk3/entry.css` (6), `gtk3/spinbutton.css` (1), `gtk3/switch.css` (4), `gtk3/filechooser.css` (2) | `background-image: none` / `border-image: none` repetidos |
| `gtk3/libreoffice.css` (1) | `color` do hover do popup do combobox, igual ao da regra base |
| `gtk4/button.css` (11), `gtk4/check.css` (1) | `border-image: none`, `background-image: none` e `filter: none` em variantes de botão e check desabilitado: `button:disabled` e `check:disabled` já tiram o `filter` do tema |
| `gtk4/headerbar.css` (4), `gtk4/spinbutton.css` (1) | `background-image` / `box-shadow: none` repetidos |
| `gtk4/window.css` (1) | `toast button { border-radius }`. A regra ficou vazia e saiu inteira |

**Conflitos com `transitions.css`**:
- O `transition: none` dos campos e botões do combobox (`gtk3/combobox.css` e `gtk4/combobox.css`) saiu, porque `entry`/`button` em `transitions.css` já cobrem.
- `windowcontrols > button > image` saiu de `gtk4/transitions.css`, porque `headerbar.css` já o trata e vale também sem tema COSMIC.
- Os `transition: none` de `headerbar.css` ficam: barra, `windowhandle` e botões de título não estão em `transitions.css`.

O teste `gtk4_disabled_buttons_are_not_faded_twice` deixou de exigir o texto em `button.flat:disabled`; o efeito vem de `button:disabled`.

**Provas**:
- **Testes**: 104 passam, mais o teste com o GTK real. `residue.py` dá 0/0 nos dois toolkits.
- **GTK 3**: cada widget foi desenhado em cada estado, com o módulo antigo e com o novo: 62 widgets, 496 imagens, todas idênticas. O switch desabilitado varia de rodada a rodada mesmo com o módulo antigo.
- **GTK 4**: 100 widgets × 9 estados, com a janela fixada em `:backdrop`. As duas rodadas com o módulo antigo deram iguais. As duas rodadas com o módulo novo diferiram do antigo em pontos que não se repetem (11 numa, 71 na outra, 0 em comum). É ruído do desenho do GTK 4, não da CSS.

### 2026-12-13: correção de conflitos de cascata, segurança em Rust e limpeza de código morto

**Conflitos de cascata e defeitos no CSS**:

| Arquivo | Problema | Correção |
|---|---|---|
| `css/gtk4/glass-maximized.css` | `window.maximized .navigation-sidebar` `(0,2,1)` e `.sidebar-pane` venciam `.sidebar-pane .navigation-sidebar` `(0,2,0)` de `glass.css`, pintando `@sidebar_bg_color` por cima da segunda barra lateral (`@secondary_sidebar_bg_color`) quando a janela era maximizada ou ia para tela cheia | Adicionadas regras `window.maximized` / `window.fullscreen` mantendo `.sidebar-pane .sidebar-pane`, `.sidebar-pane .navigation-sidebar` e `.sidebar-pane .sidebar` transparentes |
| `css/gtk3/glass-maximized.css` | `.maximized .sidebar` e `.fullscreen .sidebar` não tinham `:not(separator)` (pintando divisores de barra lateral do libhandy em janelas maximizadas) nem `placessidebar list`; os seletores `:not(.csd)` de `window`/`dialog` duplicavam os seletores gerais imediatamente acima | Adicionados `:not(separator)` e `placessidebar list`; removidos os seletores redundantes `:not(.csd)` de `window`/`dialog` e completada a cobertura de `messagedialog.csd` |
| `css/gtk4/headerbar.css` | A regra `.toggle` redeclarava `background-color: transparent` e `color: ${active_icon}` sobre `headerbar button.image-button:not(...)`, obrigando a duplicar os 4 blocos `:hover`/`:checked`, `:active` e `:backdrop` logo abaixo | `.toggle` agora ajusta apenas `border-radius: ${nav_toggle_radius}` (igual ao GTK 3), removendo os 4 blocos duplicados |
| `css/gtk4/combobox.css` | Regra duplicada `combobox > box.linked > entry + button.combo:disabled { border-color: … }` repetia a borda já definida na regra logo acima | Removida a regra duplicada |
| `css/gtk4/sizes.css` e `css/gtk4/button.css` | Blocos com seletores idênticos separados no mesmo arquivo (`dropdown > button.toggle, combobox > box > button.combo`; `toggle-group:not(.flat)` e `toggle-group:not(.flat) > toggle`) | Mesclados em blocos únicos mantendo a ordem de cascata |
| `css/gtk3/` e `css/gtk4/` (`button.css`, `entry.css`, `combobox.css`, `dropdown.css`, `spinbutton.css`, `list.css`, `filechooser.css`, `switch.css`) | Declarações redundantes de `background-image: none`, `box-shadow: none` e `color: transparent` já garantidas pelas regras base (`button`, `entry`, `switch`) no provider 801 | Removidas (~110 linhas de declarações redundantes), preservando `background-image: none` / `box-shadow: none` em `calendar.button` (GTK 3) e em `headerbar.css` (usado também sem tema COSMIC) |

**Rust e documentação**:
- `src/watch.rs`: trocado `UnsafeCell<Pending>` por `RefCell<Pending>` com verificação de `ThreadId` (mesmo padrão de `Session` em `src/lib.rs`) e liberação do empréstimo mutável antes de chamar `handler()` em `settle`, evitando risco de aliasing mutável em chamadas reentrantes.
- `src/wayland.rs` e `src/lib.rs`: substituído o `AtomicBool` global `DISPLAY_CLOSED` por uma flag `Arc<AtomicBool>` por conexão de `BlurManager` (liberada via *destroy notify* de `g_signal_connect_data`, e conectada apenas quando `BlurManager::bind` sucede); removidos os casts triviais em `REGISTRY_LISTENER` e `MANAGER_LISTENER`.
- Visibilidade interna (`src/ffi.rs`, `src/gtk.rs`, `src/toolkit/*.rs`, `src/watch.rs`, `src/wayland.rs`): itens internos de módulos privados reduzidos de `pub` para `pub(crate)` / `pub(super)`, zerando os 56 avisos de `-W unreachable-pub`.
- `README.md`: ajustada a linha sobre X11/XWayland em *Limits* para refletir o comportamento real (`WAYLAND_DISPLAY` ausente deixa a biblioteca inerte; XWayland dentro de sessão Wayland recebe cores e decorações sem blur).

**Verificação**:
- `RUSTFLAGS="-W dead_code -W unused -W unreachable-pub -W trivial-casts" cargo check --all-targets --release --locked`: 0 avisos.
- `cargo test --release --locked`: 104 testes unitários + validação real nos parsers GTK 3, GTK 4 e libadwaita (`tests/stylesheet.rs`) passando; `tests/install.sh`: 47/47 verificações passando.
- Testes reforçados: `a_separator_that_only_marks_a_sidebar_is_left_alone` (cobre também `glass-maximized.css`), `nothing_inside_a_pane_paints_over_it` (cobre `.maximized`/`.fullscreen`), `checked_headerbar_toggles_use_hover_not_pressed` e `a_disabled_combo_with_an_entry_keeps_one_border_colour`.

### 2026-12-13: segunda passada (especificidade, botões desabilitados no cabeçalho e edge cases)

| Arquivo | Problema | Correção |
|---|---|---|
| `css/gtk3/headerbar.css`, `css/gtk4/headerbar.css`, `src/style/values.rs` | `headerbar button.image-button:not(...)` `(0,9,2)` vencia `button.flat:disabled` `(0,2,1)` e mantinha botões desabilitados no cabeçalho (Voltar, Avançar, Desfazer) em cor de destaque plena; no GTK 4, `button:disabled` ainda removia o `filter`, deixando-os visualmente habilitados. Além disso, `button.titlebutton.flat` era redundante | Adicionado `disabled_icon` em `values::chrome` (`bg.on @ 0.50` com tema COSMIC, como §10.2; `alpha(@headerbar_fg_color, 0.5)` sem tema) e regras `:disabled` para botões de ícone e controles da janela nos dois toolkits; removido `button.titlebutton.flat` redundante |
| `css/gtk4/scale.css` | `scale.{horizontal,vertical}.marks-before.marks-after > trough > slider` `(0,3,3)` vencia `:hover`, `:active` e `:disabled` `(0,1,3)` em sliders com marcações | Removidos os seletores herdados do libadwaita; `scale > trough > slider` no provider 801 já cobre todos os sliders |
| `css/gtk3/tabs.css`, `css/gtk4/tabs.css` | `stackswitcher.vertical > button:checked` `(0,2,2)` vinha antes da regra horizontal `:checked`, perdendo para `stackswitcher.linked > button:checked` `(0,2,2)` e `button.flat:checked` `(0,2,2)` (sobrescrevendo `4px 100%` por `100% 4px`); em `gtk3/tabs.css`, `box` tinha `-gtk-outline-radius` desnecessário | Regras de `stackswitcher.vertical` movidas para depois da regra `:checked` (junto de `notebook > header.left/right`), cobrindo `.flat`, `.linked` e `headerbar`; removido `-gtk-outline-radius` de `box` |
| `src/style/values.rs` | Subtrações sem checagem em `u16` (`control - 2 * FIELD_BORDER`, `space.s - HAIRLINE`, etc.) podiam causar *underflow* (pânico em debug / `65535px` em release) se o RON de `spacing` trouxesse valores `0` | Trocadas por `saturating_sub` |
| `src/lib.rs` | `COSMIC_GTK_APPEARANCE_ALPHA=NaN` passava por `f64::clamp` e gerava `NaN` no CSS | `parse_opacity` agora rejeita valores não finitos (`is_finite()`) |
| `justfile` | `session-reload` removia `ext_background_effect_manager_v1` de `GDK_WAYLAND_DISABLE` na desinstalação, mas não removia `{{user_libdir}}` de `GIO_EXTRA_MODULES` após `setup-user` | `session-reload` agora limpa ambos (`GDK_WAYLAND_DISABLE` e `GIO_EXTRA_MODULES`), preservando entradas externas |
| `tests/support/sample.py` | Variável `held` e callback `close-request` duplicado sem uso | Removidos |

**Verificação**: 109 testes unitários + teste real contra GTK 3 / GTK 4 / libadwaita (`tests/stylesheet.rs`) + `tests/install.sh` (47/47) + `cargo check` com `-W dead_code -W unused -W unreachable-pub -W trivial-casts` (0 avisos). Testes novos: `parse_opacity_rejects_non_finite_and_clamps_range`, `disabled_headerbar_icon_buttons_dim_instead_of_keeping_accent`, `marked_scales_keep_hover_active_and_disabled_in_gtk4`, `vertical_stack_switcher_active_bar_follows_the_horizontal_checked_rule`, `zero_spacing_never_underflows_control_metrics`.

### 2026-12-13: incorporação da documentação do `libcosmic-book` e da rustdoc `cosmic`

- Lida na íntegra a documentação oficial em [`https://pop-os.github.io/libcosmic-book/`](https://pop-os.github.io/libcosmic-book/) (`print.html`, todos os capítulos: *Introduction*, *MVU*, *The Application Trait*, *Tasks*, *Subscriptions*, *Structure/Modules/States/Monomorphization*, *COSMIC Concepts*: *Nav Bar*, *MenuBar*, *Context Drawer*, *Panel Applets* e *Dialogs*).
- Lida a documentação rustdoc oficial em [`https://pop-os.github.io/libcosmic/cosmic/`](https://pop-os.github.io/libcosmic/cosmic/) (módulos raiz, `theme`, `style`, `style::iced`, `cosmic_theme`, `config`, `core`, `widget`, `anim`, `font`, `icon_theme`, `app`, `applet`, `dialog`, `surface`, `keyboard_nav` e `iced`).
- Adicionada a **seção 21** (*Arquitetura e API do libcosmic*, incluindo o mapa da API pública em §21.5), confirmada a duração de `Animation::quick()` = `200ms` (e `very_quick` 100ms / `slow` 400ms / `very_slow` 500ms) diretamente em `cosmic::iced::Animation`, e renumerado o registro de mudanças para a **seção 22**.

### 2026-12-13: auditoria do zero contra o `AGENTS.md` atualizado

Toda a base (`src/` e `css/`) foi reconferida do zero contra as seções 1–21 (incluindo conferência dos 44 fallbacks escuro/claro contra `/usr/share/cosmic/com.system76.CosmicTheme.{Dark,Light}/v2` e conferência de uso dos 50 campos de `Decorations`):

| Arquivo | Inconsistência / conflito / código morto | Correção |
|---|---|---|
| `css/gtk3/button.css`, `css/gtk4/button.css` | `button.link` usava `border-radius: ${r_xl}px` em vez de `radius_0` (§10.1, `Button::Link`); em `gtk4/button.css`, `toggle-group:not(.flat) > toggle` não esmaecia itens `:disabled` | `button.link` agora usa `0px` (com `-gtk-outline-radius: 0px` no GTK 3); adicionada regra `toggle-group:not(.flat) > toggle:disabled` com `bg_component_on_disabled` |
| `css/gtk3/sidebar.css`, `css/gtk4/sidebar.css` | Itens da barra lateral em `:hover` e `:active` não trocavam o texto para `accent_text` (§14.3, `SegmentedButton::NavBar`); além disso, `:selected` vinha depois de `:active` com a mesma especificidade, impedindo `${nav_pressed}` ao pressionar o item já selecionado | Adicionado `color: ${active_icon}` em `:hover` e `:active`, e movidos `:active` e `:selected:active` para depois de `:selected` |
| `css/gtk3/tabs.css`, `css/gtk4/tabs.css` | Abas em `:active` não definiam `color: ${active_icon}` (§14.1) | Adicionado `color: ${active_icon}` em `:active` |
| `css/gtk3/window.css` | A regra de cantos arredondados e a de `border-radius: 0px` cobriam apenas `.tiled`, faltando `.tiled-top`, `.tiled-bottom`, `.tiled-left` e `.tiled-right` (§4.4 e paridade com `gtk4/window.css`) | Incluídas as quatro classes `.tiled-*` em ambas as regras |
| `css/common/lines.css`, `css/gtk3/{colors,colorchooser,frame,list,menu,scrollbar,sidebar,tooltip}.css`, `css/gtk4/{colors,colorchooser,tooltip,transitions}.css` | Seletores redundantes já inteiramente cobertos por seletores mais amplos na mesma regra no provider 801 (`#add-color-button`, `#editor-color-sample`, `tooltip.background`, `.csd menu`, `window.csd.unified scrollbar`, `filechooser placessidebar row`, `filechooser scrolledwindow.frame`, `paper.rounded`, `.card.rounded`, `stacksidebar.sidebar list`, `textview text selection`, `menubutton > button` / `list.* > row` em `transitions.css`) e bloco duplicado de `menu, .menu, .context-menu` | Removidos e mesclados sem alterar comportamento |

**Verificação**: 113 testes unitários + validação real nos parsers GTK 3, GTK 4 e libadwaita (`tests/stylesheet.rs`) + `tests/install.sh` (47/47) + `cargo check` com `-W dead_code -W unused -W unreachable-pub -W trivial-casts` (0 avisos). Testes novos: `link_buttons_keep_square_radius_zero_like_libcosmic`, `sidebar_rows_match_libcosmic_navbar_on_hover_and_press`, `gtk3_tiled_windows_on_any_edge_drop_corner_radius`, `disabled_segmented_toggles_dim_in_gtk4`.

### 2026-12-13: padronização completa de linhas e bordas segundo o `libcosmic`

- **Motivo**: o `libcosmic` separa regiões pela cor da superfície e pelo espaçamento (§8–§16), sem desenhar bordas ou linhas divisórias em barras (`HeaderBar`, `MenuBar`, `toolbar`, `statusbar`, `actionbar`, `searchbar`, `infobar`, `tabbar .box`, `notebook > header`), contêineres (`Background`, `Primary`, `Secondary`, `Card`, `List`, `frame`, `calendar`, `scrollbar`, `NavBar`), nem sombras externas em cards/listas (a única sombra é no `Dialog`, §9). Antes, várias regras do próprio CSS e do Adwaita/libadwaita ainda pintavam linhas nesses elementos.
- **Mudanças**:
  - **Barras de título e menus** (`css/gtk3/headerbar.css`, `css/gtk4/headerbar.css`, `css/gtk3/glass.css`, `css/gtk4/glass.css`, `css/gtk3/glass-maximized.css`, `css/gtk4/glass-maximized.css`): `menubar` / `.menubar` agora usa o mesmo fundo da barra de título (`background: none` flutuante/vidro, `@headerbar_bg_color` maximizada/tela cheia), sem borda nem linha inferior (`border: none; box-shadow: none;`), e `headerbar` usa `border: none;` em vez de `border-color: transparent;`. Removido o contorno `.cosmic-menubar-row` de `src/style/mod.rs`, `src/toolkit/mod.rs` e `src/lib.rs` (restaurado `mark_sidebar_titlebars`).
  - **Frames, toolbars, barras auxiliares e undershoot** (`css/gtk3/frame.css`, `css/gtk4/frame.css`): removidas as bordas inventadas em `toolbar`, `toolbar.vertical`, `.inline-toolbar` e `statusbar` e zeradas `border: none; box-shadow: none;` em `frame`/`frame > border`/`.frame`, `actionbar > revealer > box`, `searchbar > revealer > box`, `infobar > revealer > box`, `.location-bar`, `filechooser .dialog-action-box`, `filechooser #pathbarbox` e `undershoot`/`overshoot` (incluindo as linhas inset do `AdwToolbarView` no GTK 4).
  - **Linhas restantes** (`css/common/lines.css`): mantidos apenas os divisores internos que o `libcosmic` realmente desenha — entre linhas de lista (`list > row`, `listview > row`, `.boxed-list > row`, cabeçalhos de `row.expander`), tabelas/colunas (`columnview`, `treeview`), miniatura de página de impressão e buscas/setas internas de popups (`bg_component_divider`).
  - **Abas, barras laterais, listas/cards, scrollbars e calendários**:
    - `css/gtk3/tabs.css` e `css/gtk4/tabs.css`: `notebook > header` (e `tabbar .box` no GTK 4) com `border: none; box-shadow: none;`.
    - `css/gtk3/sidebar.css`: `.sidebar:not(separator)`, `stacksidebar.sidebar list` e `assistant .sidebar` com `border: none;`.
    - `css/gtk4/colors.css` e `src/style/values.rs`: `--headerbar-border-color: transparent;`; `--sidebar-border-color` e `--secondary-sidebar-border-color` usam `${hc_sidebar_border}` (`transparent` no modo normal, `primary_divider` em alto contraste, seguindo `Container::ContextDrawer` em §9 e §18).
    - `css/gtk3/list.css` e `css/gtk4/list.css`: `list.boxed-list`, `listview.boxed-list`, `list.content`, `list.boxed-list-separate > row`, `.card` e `menubutton.card > button` com `border: none; box-shadow: none;` (eliminando o anel de 1px e a sombra de 3 camadas do libadwaita em cards e listas).
    - `css/gtk3/scrollbar.css` e `css/gtk4/scrollbar.css`: `border: none;` nas barras de rolagem.
    - `css/gtk3/calendar.css` e `css/gtk4/calendar.css`: removida a borda externa de `calendar` e a linha de `calendar.header` / `calendar > header`.
  - **Janelas lado a lado (tiled)** (`css/gtk3/window.css`, `css/gtk4/window.css`): separada a regra da borda de 1px (`:not(.maximized):not(.fullscreen)`) da regra de raio (`:not(.tiled*)`), garantindo que janelas *tiled* mantenham `1px ${bg_divider}` com raio `0px` em vez de cair na sombra padrão do Adwaita/libadwaita.
  - **Testes**: atualizados `lines_the_base_theme_draws_take_the_cosmic_dividers` e `menu_bars_share_the_title_bar_background`, e adicionado `chrome_bars_and_containers_draw_no_unwanted_borders_like_libcosmic` (115 testes unitários + validação real nos parsers GTK 3, GTK 4 e libadwaita).

### 2026-12-13: linha divisória em `accent` sob a barra de ferramentas apenas no LibreOffice

- **Motivo**: no plugin GTK 3 do LibreOffice (`libvclplug_gtk3lo.so`), as barras de ferramentas e o fundo ao redor da folha do documento são pintados na mesma superfície Cairo opaca em `background.base`, sem distinção visual quando `toolbar` fica sem borda. No COSMIC Files nativo, a linha que separa a barra superior do conteúdo tem `1px` na cor `accent` com recuo de `space_m` (`24px` no padrão) em cada extremidade.
- **Mudanças**:
  - Novo arquivo `css/gtk3/libreoffice-toolbar.css` desenhando em `toolbar.toolbar` uma linha inferior de `1px` em `${accent}` com recuo de `${space_m}px` nas duas pontas via camadas de `background-image` (`${bg_base}` sobre `${accent}`, sem usar `calc()` nem alterar padding) — o seletor `toolbar.toolbar` atinge apenas o `mpToolbarStyle` principal do VCL do LibreOffice (que adiciona explicitamente a classe `.toolbar`), sem afetar mini-toolbars de painéis/diálogos `.ui`.
  - Em `src/style/mod.rs` (`style::libreoffice_toolbar`), `src/toolkit/mod.rs` (`is_gtk3`) e `src/lib.rs` (`is_libreoffice` via `Library::resident` em `libsofficeapp.so` / `libvclplug_gtk3lo.so`): a regra é anexada ao CSS **somente** dentro de processos do LibreOffice em GTK 3.
  - Adicionado o teste unitário `libreoffice_toolbar_draws_an_accent_divider_only_for_libreoffice` em `src/style/tests.rs` e incluída a validação no parser GTK 3 real em `tests/stylesheet.rs` (116 testes unitários).

### 2026-12-13: pontas da linha do LibreOffice transparentes e cor `accent_text`

**Defeito**: o recuo de `space_m` era feito pintando dois retângulos de 1px em `bg_base` opaco sobre uma linha de largura total. Com vidro (o padrão), o fundo da barra é translúcido: no Writer, medido na captura, o fundo era `#353535` e as pontas saíam `#1B1B1B`, ou seja, a linha atravessava a janela inteira com dois traços escuros de 24px.

**Correção** (`css/gtk3/libreoffice-toolbar.css`): duas metades espelhadas, `linear-gradient(to right, transparent ${space_m}px, cor ${space_m}px)` à esquerda e `to left` à direita, cada uma com `50% 1px`. As pontas ficam transparentes e mostram o fundo real da barra. O GTK 3 não tem `calc()` nem aceita `right 24px bottom` (rejeitado como "Junk at end of value"), por isso as duas metades. A cor passou de `accent.base` para `accent_text` (`active_icon`), como pede a §3.4 para linhas e texto de destaque. `bg_base` deixou de ser usado pela regra.

**Verificação**:
- No GTK 3 real, numa barra de 200px, a linha vai de 24 a 175 e as pontas mostram o fundo.
- No Writer, com a versão anterior, sai uma única linha sob as duas fileiras de barras, sem linhas na barra lateral nem no rodapé. Calc e Impress não foram conferidos.
- O `GtkToolbar` dos diálogos `.ui` não tem a classe `toolbar` (só `horizontal`), então não é atingido.
- O teste `libreoffice_toolbar_draws_an_accent_divider_only_for_libreoffice` agora exige as metades transparentes e proíbe `bg_base` na regra. Divergência registrada em §20.1 e no README.

### 2026-12-13: linhas do LibreOffice em cima e embaixo, na cor dos divisores

A linha `accent_text` recuada, só embaixo, não combinou com o resto da interface. Por decisão do usuário, a regra `toolbar.toolbar` (só no processo GTK 3 do LibreOffice) agora desenha:
- uma linha de 1px **em cima** e outra **embaixo** da área das barras de ferramentas;
- na **largura toda**, sem recuo (`background-size: 100% 1px`, posições `left top` e `left bottom`);
- na cor padrão de bordas e linhas, `bg_divider` (`background.divider`, §2.1), a mesma de `lines.css` e da borda da janela. Sem `accent`.

`libreoffice_toolbar` passa só `bg_divider` à regra; `space_m` e `active_icon` saíram. O teste virou `libreoffice_toolbar_gets_divider_lines_above_and_below_only_for_libreoffice`: exige as duas linhas de largura total em `bg_divider` e proíbe `accent` e `accent_text`. Conferido no GTK 3 real: numa barra de 200×20, as linhas 0 e 19 ficam inteiras na cor da linha, e o meio fica livre.

### 2026-12-13: auditoria do zero (Rust e CSS contra o AGENTS.md)

Conferidos de novo, arquivo por arquivo: `lib.rs`, `ffi.rs`, `gtk.rs`, `toolkit/`, `watch.rs`, `wayland.rs`, `cosmic.rs`, `style/` e os 60 arquivos de `css/`.

**O que já estava conforme**:
- Regras 0.2, 0.3 e 0.4: nenhuma crate externa; GTK e GLib só por `dlopen(RTLD_NOLOAD)`; processos com `libxul.so` ignorados; `gtk.css` só seguido com o marcador; provedor em 801.
- `cosmic.rs`: lê v2 → v1 → `/usr/share/cosmic` chave por chave (§1), como o `cosmic-config`. Conferido contra os arquivos RON reais do usuário.
- `values.rs`: confere com §10–§16 e §18.
- CSS: sem cores literais; foco de botão (1px `accent`, deslocado 2px) e de campo (anel de 2px) como no §20; popovers com 1px `component.divider` e `radius_s`; contorno de alto contraste só nas abas inativas.

**Corrigido**:

| Onde | Problema | Correção |
|---|---|---|
| `src/wayland.rs` | `on_global` e `on_capabilities`, chamados pela libwayland, não tinham `catch_unwind` (regra 0.3) | corpo dentro de `catch_unwind`. Teste novo `every_callback_the_host_calls_catches_panics`: varre `lib.rs`, `watch.rs`, `wayland.rs` e `toolkit/mod.rs` e exige `catch_unwind` como primeira instrução de toda `extern "C" fn` com corpo (só os pontos de entrada vazios do GIO e `on_global_remove` ficam de fora) |
| `css/gtk3/window.css` | janela de diálogo desenhava `0 4px 16px shade` e `radius_m` mesmo `tiled`. O COSMIC marca todas as janelas GTK 3 como `tiled`, então todo diálogo crescia 26px por lado (392×343 contra 340×287 sem o módulo) com uma sombra que o compositor recorta; a sombra visível já é do compositor (gradiente igual com e sem o módulo) | sem sombra externa (§20), borda 1px `primary.divider`, `radius_m` só quando não `tiled*`, raio 0 quando `tiled*`. Medido: 322×275 |
| `css/gtk4/window.css` | o mesmo nas janelas de diálogo; além disso, `window.dialog:not(.maximized)` (0,2,1) vinha depois de `window.csd.tiled` e mantinha `radius_m` em diálogo `tiled` | janelas de diálogo só com a borda interna de 1px e `radius_m` fora de `tiled*`; a sombra `0 4px 16px shade` fica só nas *sheets* do libadwaita, que são o `Container::Dialog` do libcosmic (§9). Medido: superfície = janela + 12px de margem de redimensionamento |

Teste novo: `dialog_windows_leave_their_shadow_to_the_compositor_and_sheets_keep_libcosmics`. O `.gitignore` passou a ignorar `__pycache__/` (gerado por `tests/support/`).

**Fica como está, com registro**:
- `backdrop-filter: blur(32px)` (GTK 4 ≥ 4.23.3 quando o GTK conduz o desfoque) não tem origem no COSMIC: o raio do desfoque é do compositor, e o GTK exige um valor.
- `just check` não roda: `cargo fmt` e `cargo clippy` não estão instalados. Avisos conferidos com `RUSTFLAGS="-W dead_code -W unused -W unreachable-pub -W trivial-casts" cargo check`: 0.

**Verificação**: 118 testes, mais o teste com GTK 3, GTK 4 e libadwaita reais. Diálogos medidos em janelas reais nos dois toolkits.

### 2026-12-13: abas com a geometria do libcosmic, `stackswitcher` e `GDK_WAYLAND_DISABLE` da sessão

**Código morto e conflitos**: um analisador conservador no CSS renderizado de 63 variantes (21 GTK 3 e 42 GTK 4: escuro, claro, alto contraste escuro e claro, raios quadrados, compacto, espaçoso; sem vidro, vidro e vidro sempre; GTK 4 com e sem desfoque do próprio GTK) marcou como morta toda declaração que uma regra posterior, com o **mesmo seletor**, sempre sobrescreve. Só restam dois casos inevitáveis por agrupamento: o `dnd tab` (já registrado) e `menubutton.card > button` no GTK 4, cuja borda de alto contraste (`button.css`) o `list.css` zera de propósito, como o cartão do libcosmic.

**Bug: ajuda do GTK 4 em todo app**. O `justfile` gravava `GDK_WAYLAND_DISABLE=${GDK_WAYLAND_DISABLE}:ext_background_effect_manager_v1`. Com a variável vazia, o systemd expandia para `:ext_background_effect_manager_v1`, e a entrada vazia fazia todo app GTK 4 imprimir no stderr a lista de ~60 protocolos aceitos. Agora é `${GDK_WAYLAND_DISABLE:+${GDK_WAYLAND_DISABLE}:}ext_background_effect_manager_v1`, como o `GIO_EXTRA_MODULES` já fazia. O `tests/install.sh` passa o arquivo pelo próprio gerador do systemd (`30-systemd-environment-d-generator`) e confere os dois casos: vazio → `ext_background_effect_manager_v1`; com `wp_viewporter` → `wp_viewporter:ext_background_effect_manager_v1` (49 verificações).

**Port: geometria das abas** (`libcosmic/src/widget/tab_bar.rs`: `button_height(44)`, `minimum_button_width(76)`, `maximum_button_width(250)`, `button_padding([space_s, space_xs, space_s, space_xs])`). Até aqui o CSS das abas só tinha cores, e as abas mediam 34–37px. Agora, em `sizes.css` dos dois toolkits, `notebook > header > tabs > tab` e `tabbar tab` (libadwaita) têm `min-height: 44px` em qualquer densidade, `min-width` = `76 − 2 × space_s` e `padding: 0 space_s`. O padding vertical fica 0 porque a altura do libcosmic é fixa e o conteúdo é centralizado; assim um botão de fechar não aumenta a aba. O GTK não tem `max-width`, então o limite de 250 não é portado. Valores novos: `tab_height`, `tab_min_width`, `space_s`.

**Port: `stackswitcher`** como o controle segmentado (`segmented_control.rs`: `button_height(32)`, `space_s` nas laterais). Os botões dele têm `.text-button`, e `button.text-button` (0,1,1) vencia a regra e descontava uma borda de 1px que as abas não desenham, por isso mediam 30. Agora `stackswitcher > button.text-button` usa a altura cheia do controle (valor novo `control_height`).

**Medido em janelas reais**:
- GTK 4: aba do notebook 76×44 (antes 61×37), `stackswitcher` 32 (antes 30).
- GTK 3: abas 44, inclusive a com botão de fechar (antes 34); `stackswitcher` 32 (antes 34).
- libadwaita: aba da `AdwTabBar` 44 (antes 34).
- Sem mudança no resto: check e radio 16, switch 48×24, slider 26, campos, botões, dropdown e spin 32, linha da barra lateral 32, trilho de progresso 4.

Teste novo: `tabs_take_libcosmic_tab_bar_geometry_and_stack_switchers_the_control_height` (três densidades, dois toolkits). Total: 119 testes, mais o teste com GTK real.

### 2026-12-13: tipografia, toast e descrição de itens de configurações

**Port: tipografia (§7)**. Arquivos novos `css/gtk4/typography.css` e `css/gtk3/typography.css`, logo depois de `colors.css`. As classes de texto do libadwaita/Adwaita recebem os passos de `libcosmic/src/widget/text.rs`:

| Classe | libcosmic | Tamanho | Peso | Altura de linha (GTK 4) |
|---|---|---|---|---|
| `.title-1` | `title1` | 250% (35px) | 600 | 1.4857em (52) |
| `.title-2` | `title2` | 207.143% (29px) | 600 | 1.4828em (43) |
| `.title-3` | `title3` | 171.429% (24px) | 700 | 1.5em (36) |
| `.title-4` | `title4` | 142.857% (20px) | 700 | 1.5em (30) |
| `.heading` | `heading` | 100% (14px) | 700 | 1.5em (21) |
| `.body` | `body` | 100% (14px) | 400 | 1.5em (21) |
| `.caption-heading` | `caption_heading` | 85.714% (12px) | 600 | 1.4167em (17) |
| `.caption`, `row label.subtitle` | `caption` | 85.714% (12px) | 400 | 1.4167em (17) |
| `.monospace` | `monotext` | — | — | 1.4286em (20) |

- Os tamanhos são relativos ao corpo de 14px que a fonte do COSMIC dá (10,5pt), para que a opção de texto grande continue valendo. A família e o tamanho base já chegam ao GTK pelo `font-name` do sistema.
- A altura de linha vai em `em`: um número puro, no Pango, multiplica a altura natural da fonte, não o tamanho. Com `1.4857` as linhas saíam ~20% maiores (63 em vez de 52).
- O GTK 3 não tem `line-height`: lá só valem tamanho e peso.
- `row label.subtitle`: a descrição de um item de configurações é `text::caption` (`widget/settings/item.rs`); no libadwaita e no libhandy ela é o `.subtitle` da linha.
- Medido no GTK 4: alturas 52, 44, 36, 30, 21, 21, 17 e 17 (o 44 é arredondamento do Pango para 43), tamanhos exatos e pesos certos; no `AdwActionRow`, o subtítulo tem 12px e 17 de altura.

**Port: toast (§16, `widget/toaster/mod.rs`)**:
- padding `[space_xxs, space_s, space_xxs, space_m]` (antes os 6px do libadwaita);
- a mensagem é `text()`, `body` em peso normal (o libadwaita usa `.heading`, em negrito);
- `space_s` entre a mensagem e os botões e `space_xxs` entre os botões: o toast do libadwaita usa um único `border-spacing`, então ele vale `space_xxs` e a mensagem ganha a margem `space_s − space_xxs` (valor novo `toast_text_gap`);
- a ação é `button::text` (`Button::Text`): sem fundo, texto `accent_text`, overlays de botão no hover e ao pressionar.
- Medido: o toast tem 48px de altura (8 + 32 + 8), 24px à esquerda e 16px à direita. A folga maior antes dos botões vem da largura mínima que o libadwaita impõe ao toast; o libcosmic encolhe o toast ao conteúdo.

Valores novos: `space_m`, `toast_text_gap`. Testes novos: `text_classes_follow_libcosmic_typography` e `toasts_are_padded_and_spaced_like_libcosmic_toaster`. O analisador de declarações mortas continua só com os dois casos conhecidos. Total: 121 testes, mais o teste com GTK real.

### 2026-12-13: diálogo de alerta e linhas do libadwaita

**Port: diálogo (§16, `widget/dialog.rs`)** em `css/gtk4/window.css`, para `dialog.alert` (`AdwAlertDialog`) e `window.messagedialog`, inclusive no layout estreito `.short` do libadwaita (o libcosmic só tem um):
- `.message-area`: `space_m` acima do título, nada embaixo, `space_xxs` entre título e corpo (antes 32, 9 e 10);
- filhos da `.message-area`: `space_m` nas laterais (antes 24, que só coincidia na densidade padrão);
- controle extra (`.child`): `space_s` acima, o espaço que o libcosmic põe antes de cada controle;
- `.response-area`: `space_l` acima dos botões e `space_m` em volta (antes 12 e 24);
- título: `title3` (24px bold, 36 de linha); o libadwaita usa `.title-2` (ou `.title-4`), que pela tipografia nova seria 29px.

Não dá para portar por CSS: a largura de 570, o alinhamento dos textos (centralizados pelo libadwaita, à esquerda no libcosmic), os botões de largura igual (no libcosmic têm o tamanho natural, à direita) e o espaço de 12px entre eles, fixado no código do `AdwAlertDialog`, que não lê `border-spacing`.

Medido num `AdwAlertDialog` real: título a 24px do topo e com 36 de altura, corpo 8px abaixo, botões 32px abaixo do corpo e 24px acima da borda, 24px à esquerda.

**Port: linhas do libadwaita (§15, `widget/list/list_column.rs` e `widget/settings/item.rs`)** em `css/gtk4/list.css`:
- `row > box.header`: `space_m` nas laterais (antes 12), altura mínima de 48 (antes 50), `space_xs` entre texto e controle (antes 6);
- `box.title`: `space_xxs` acima e abaixo (antes 6) e 2px entre título e descrição (antes 3);
- `row.entry > box.header > .editable-area`: sem padding, para o texto da `AdwEntryRow` também começar a `space_m`.

Medido: `AdwActionRow`, `AdwEntryRow` e `AdwSwitchRow` com o texto a 24px da borda (antes 12) e 48px de altura (antes 50); o switch termina a 24px da borda direita; título e descrição dão 8 + 17 + 2 + 17 + 8 = 52.

Valor novo: `space_l`. Testes novos: `alert_dialogs_are_spaced_like_libcosmic_dialog` e `libadwaita_rows_are_list_column_items_holding_a_settings_item`. Total: 123 testes, mais o teste com GTK real.

### 2026-12-13: barra de navegação, grupos de preferências e linhas de lista

**Port: barra de navegação (§14.3, `widget/nav_bar.rs`)**: `button_height(32)`, `button_padding([space_s, space_xxs, space_s, space_xxs])`, `button_spacing(space_xxs)`, `spacing(space_xxs)` e `padding(space_xxs)` em volta. Em `css/gtk4/sidebar.css` e `css/gtk3/sidebar.css`:
- `.navigation-sidebar`: `space_xxs` em volta da lista (sem nada embaixo, porque a margem da última linha já dá o espaço); linhas com `space_xxs` embaixo e `space_s` nas laterais;
- `AdwSidebar` (GTK 4): o padding vai na caixa interna (`sidebar .navigation-sidebar > row > box`), com `space_xxs` entre ícone e texto, e a linha fica sem padding;
- barra de locais do seletor de arquivos: `space_s` no revealer e `space_xxs` depois do ícone (antes 14 e 8). No GTK 3, a lista dela não tem `.navigation-sidebar`, por isso as regras citam `placessidebar list`.

Medido:
- GTK 4 `navigation-sidebar`: linhas com 32px, 8px entre elas (antes 2), 8px das bordas (antes 6), ícone a 16px da borda da linha (antes 8).
- GTK 4 `placessidebar`: linhas com 32 (antes 36), 8 entre elas (antes 2), ícone a 16 (antes 14) e 8px até o texto.
- GTK 3 `placessidebar`: linhas com 32 (antes 36), ícone a 16 (antes 18). Entre as linhas ficam 10px: os 8 do libcosmic mais 2px que o próprio GTK 3 põe entre as `GtkSidebarRow` (aparecem também sem o módulo). Não foram compensados, porque o valor não tem origem no COSMIC.

**Port: grupos de preferências e linhas (§15)** em `css/gtk4/list.css`:
- `preferencesgroup > box`: 8px entre o cabeçalho e a lista (`settings::section`, `spacing(8)`), em vez de 6 + 6 de margem; `margin-bottom: 0` no cabeçalho;
- `list.boxed-list > row`, `list.content > row`: sem os 2px de padding que o libadwaita dá a toda linha de lista. Com eles, uma `AdwActionRow` media 52 em vez dos 48 do `list_column`.

Medido: cabeçalho do grupo a 8px da lista (antes 12) e `AdwActionRow` com 48 de altura (antes 52). As seções continuam a 24px umas das outras (`settings::view_column`, `space_m`), que o libadwaita já dava.

Testes novos: `navigation_sidebars_are_spaced_like_libcosmic_nav_bar`, `settings_lists_are_sections_of_list_column_items` e `gtk3_sidebars_are_spaced_like_libcosmic_nav_bar`. Total: 126 testes, mais o teste com GTK real.

### 2026-12-13: aviso do libcosmic na `GtkInfoBar` e conferência de medidas

**Port: aviso (§9, `widget/warning.rs`, `warning_container`)** em `css/gtk3/frame.css` e `css/gtk4/frame.css`, para `infobar.warning`:
- fundo `warning.base`, texto e ícones `warning.on`, cantos `radius_0` e padding 10 (constante do widget);
- antes: o libadwaita misturava 30% do aviso ao fundo da janela, e o Adwaita do GTK 3 70%, ambos com o texto comum;
- o único botão do aviso no libcosmic é um `button::icon`, que herda a cor do aviso. Por isso os botões neutros da `GtkInfoBar` usam `warning.on`; sem isso, a regra geral de botão daria a eles `button.on`, texto claro sobre o laranja no tema escuro. Botões sugeridos e destrutivos mantêm as próprias cores;
- `infobar.warning > revealer > box label` também recebe `warning.on`, porque o Adwaita embutido no GTK 3 pinta esses `label` diretamente.

Campos novos: `Decorations::warning` e `Decorations::warning_on`, lidos de `warning` (`base` e `on`). Padrões `#FFA37D`/`#000000` no escuro e `#792C00`/`#FFFFFF` no claro, iguais a `/usr/share/cosmic`. Valores novos: `warning` e `warning_on`.

Medido:
- GTK 4: fundo `#FFA37D`, texto e botão pretos, texto a 10px da borda;
- GTK 3: o mesmo, com o adw-gtk3 e com o Adwaita embutido. O texto fica a 18px da borda porque o GTK 3 dá à área de conteúdo uma borda de 8px pelo código (`border-width`), que o CSS não alcança.

**Conferidos sem mudança** em janelas reais:

| Widget | Medida | Origem |
|---|---|---|
| Check e radio | 16px; texto a 8 do check e a 12 do radio (GTK 3 e GTK 4) | §13.2 e §13.3 |
| Item de menu | 36px (GTK 3 `menuitem` e GTK 4 `modelbutton`) | §12.1 |
| Cabeçalho | 47 + 1 de borda = 48 (`AdwHeaderBar` e `GtkHeaderBar`); título 14px bold | §8.3 |
| Barra de rolagem e tooltip | já portadas (largura 8 com margem 8; padding `space_xxs`) | §16 |

No GTK 4, `gtk_widget_get_height` devolve só a área de conteúdo. Para medir a caixa inteira, use `compute_bounds`.

Teste novo: `warning_info_bars_are_libcosmic_warning_banners`. Total: 127 testes, mais o teste com GTK real.

### 2026-12-13: geometria do calendário (GTK 4) e conferência da lista do dropdown

**Port: calendário (§16, `widget/calendar.rs`)** em `css/gtk4/calendar.css`:
- grade com 12px nas laterais (`grid().padding([0, 12])`) e 8px embaixo (`padding([8, 0])` em volta do conteúdo);
- nomes dos dias em `caption` (12px; antes 14) com 44px de largura;
- dias como botões de 44×44 (`height(44)`, `width(44)`), sem padding e sem espaço entre eles;
- o GTK 4 dá aos rótulos da grade uma margem de 3px que não aparece no CSS do libadwaita. Sem `margin: 0`, cada rótulo media 47 em vez de 44.

Medido: dias e nomes dos dias com 44 de altura; calendário com 376×348 (antes 269×222).

Não dá para portar por CSS:
- a grade do `GtkCalendar` é homogênea e reserva a coluna dos números de semana mesmo oculta, então cada dia fica com ~50px de largura em vez dos 48 do libcosmic (360 − 2 × 12, dividido por 7);
- as linhas também são homogêneas, então a linha dos nomes dos dias fica com 44 de altura em vez da altura natural do `caption`;
- o cabeçalho (mês e ano com setas) é outro widget, diferente do título `18px` + dia da semana + setas do libcosmic.

O calendário do GTK 3 segue como registrado em §20.1.

**Conferido: lista do `GtkDropDown` (§12.2)**:
- padding 8 em volta do item: confere;
- item selecionado em semibold: confere;
- 33px de altura (8 + 17 + 8): confere.

Fica diferente a marca de seleção. No libcosmic ela fica a 8px da borda direita do item (`item_x + item_width − 16 − 8`). O `GtkDropDown` põe o texto e a marca numa caixa sem `hexpand`, e a marca vem logo depois do texto. O CSS não muda o `hexpand`.

Teste novo: `gtk4_calendar_days_are_libcosmic_44px_buttons`. Total: 128 testes, mais o teste com GTK real.

### 2026-12-13: recuo dos campos de texto e ícone da busca

**Defeito: recuo lateral dos campos.** No iced, o padding conta a partir da borda externa, e a borda é desenhada por dentro dele. No GTK, o padding começa depois da borda. A altura dos campos já descontava a borda de 2px (`field_content`), e os botões também (`button_side`, `icon_button_padding`). O recuo lateral dos campos não descontava, e o texto ficava a 10px da borda externa em vez dos 8 do libcosmic (`space_xxs`). Valor novo: `field_side` = `space_xxs − 2`, aplicado em:
- `entry`, nos dois toolkits;
- texto do `spinbutton` (GTK 4);
- botão do `dropdown` e do `combobox` (GTK 4) e `button.combo` (GTK 3), que também têm borda de 2px.

Medido: texto a 8px da borda externa no campo comum (GTK 3 e GTK 4), no spin button, no dropdown (GTK 4) e no combo (GTK 3). Antes: 10, 10, 10 e 11.

**Port: ícone da busca (§11, `search_input` e o layout de `text_input/input.rs`)**:
- o ícone de 16px fica num contêiner com padding 8 (`padding(8)`), e entre um ícone e o texto há 8px (`icon_spacing`);
- resultado no libcosmic: ícone a 16px da borda externa e texto a 48;
- antes, no GTK: ícone a 8 e texto a 30 (GTK 3) ou 32 (GTK 4).

Como ficou:
- **GTK 4**: `entry.search` com `border-spacing: 8px` (o libadwaita usa 6), o padding do lado do ícone em `search_side` = `field_side + 8`, e o ícone com 8px de margem do lado do texto. A margem externa do contêiner vai para o padding do campo porque, quando o ícone e as margens somam 32px de largura, o `GtkImage` fica quadrado e o campo passa a ter 36 de altura;
- **GTK 3**: `entry.search image.left` com 8px à esquerda e 16 à direita (contêiner + `icon_spacing`), e `image.right` com 8 à esquerda.

Medido nos dois toolkits: ícone a 16, texto a 48, campo com 32 de altura.

Teste novo: `fields_are_padded_from_their_outer_edge_like_libcosmic`. O teste `controls_take_their_size_from_the_cosmic_spacing_scale` passou a exigir `space_xxs − 2` no `entry`. Total: 129 testes, mais o teste com GTK real.

### 2026-12-13: espaçamento das regiões do cabeçalho (GTK 4)

**Port (§8.3, `widget/header_bar.rs`)** em `css/gtk4/sizes.css`: `space_xxxs` entre os itens do início e `space_xxs` entre os do fim, com os controles da janela na mesma fila do fim (`end.push(self.window_controls(space_xxs))`).
- **`GtkHeaderBar`**: o espaço entre os itens vem só do CSS. `headerbar > windowhandle > box > box.start` recebe `space_xxxs` e `box.end` recebe `space_xxs`. Medido: 4 e 8 (antes 6 e 6).
- **`AdwHeaderBar`**: as caixas ficam um nível abaixo (`box > widget > box.start`) e recebem 6px pelo código (`adw-header-bar.c`). O GTK 4 soma o `border-spacing` do CSS a esses 6, e a regra de 6px do libadwaita nem casa com essa árvore.
  - fim: `space_xxs − 6` (valor `adw_header_end_spacing`, constante `ADW_HEADER_BOX_SPACING`). Medido: 8 entre os botões do fim e até os controles da janela (antes 6);
  - início: `border-spacing: 0`, o mínimo possível. Fica em 6, porque o CSS não reduz o espaço do código abaixo disso (o libcosmic usa 4).
- A regra fica em `sizes.css`, e não em `headerbar.css`, porque `headerbar.css` vale também sem tema COSMIC, e então não há escala de espaçamento.

**GTK 3**: o espaço vem da propriedade `spacing` do `GtkHeaderBar` (6), não do CSS. Os itens do início e do fim são filhos diretos do cabeçalho, sem classe que os distinga. Fica em 6 dos dois lados.

Teste novo: `headerbar_regions_are_spaced_like_libcosmic_header_bar`. Total: 130 testes, mais o teste com GTK real.

### 2026-12-13: ícone do fim dos campos de texto

**Port (§11, `text_input/input.rs`)**: o ícone do fim de um campo do libcosmic (`on_clear`, o botão de mostrar a senha do `secure_input`) é um botão de ícone com padding 8, posto `space_xxs` depois do texto. Ele fica a 16px da borda externa e a 16 do texto. Antes, no GTK: 8 da borda e 6 do texto.

- **GTK 4**: `entry.password` ganhou `border-spacing: 8px`, como `entry.search`. Os dois usam o padding `field_icon_side` (antigo `search_side`, `field_side + 8`) do lado do ícone do fim. O ícone de limpar (`entry.search > image:last-child`) e o de mostrar a senha (`entry.password > image:not(.caps-lock-indicator)`) têm 8px de margem do lado do texto.
- **Armadilha**: a altura de um ícone de campo no GTK 4 acompanha a largura dele com as margens. 16 + 8 + 8 = 32 faz o campo ter 36 de altura, e cada pixel a mais soma um pixel de altura. Por isso os 8px externos vão sempre para o padding do campo.
- **GTK 3**: a regra deixou de ser só da busca. Todo `entry image.left` tem 8 por fora e 16 do lado do texto, e todo `entry image.right` 16 do lado do texto e 8 por fora.

Medido:
- GTK 4: busca com texto, ícone de limpar a 16 do texto e da borda direita; senha, ícone do olho a 16 do texto e da borda; os dois com 32 de altura;
- GTK 3: busca com o ícone a 16, o texto a 48 e o ícone de limpar a 16 do texto e da borda; campo com ícone secundário, idem; altura 32.

Total: 130 testes (o `fields_are_padded_from_their_outer_edge_like_libcosmic` cobre as regras novas), mais o teste com GTK real.

### 2026-12-13: ícones simbólicos do Cosmic no lugar dos que caíam no Adwaita

**Levantamento**: o GTK 3 e o GTK 4 já usam o tema `Cosmic` (`gsettings` e `icon_theme` do COSMIC). Os ícones do cabeçalho e das barras (menu, voltar, desfazer, salvar, buscar, fechar) já saíam de `/usr/share/icons/Cosmic`. Dos nomes de ação e de interface do Adwaita, 97 não existem no Cosmic: parte cai no Pop, e o resto no Adwaita. O LibreOffice usa pacotes de ícones próprios e não foi tratado (decisão do usuário: só os apps GTK).

**Aliases** (`icons/cosmic-aliases`), conferidos renderizando os dois ícones:

| Nome pedido | Ícone do Cosmic | Origem |
|---|---|---|
| `value-increase-symbolic` / `value-decrease-symbolic` (botões do spin button do GTK 4) | `list-add-symbolic` / `list-remove-symbolic` | `spin_button.rs` |
| `sidebar-show-symbolic` | `navbar-closed-symbolic` (a janela com a barra, o mesmo desenho do Adwaita; `navbar-open` é o de recolher) | `nav_bar_toggle.rs` |
| `view-reveal-symbolic` / `view-conceal-symbolic` | `document-properties-symbolic` (olho) / `image-red-eye-symbolic` (olho riscado) | `secure_input` |
| `document-edit-symbolic` | `edit-symbolic` | `editable_input` |
| `view-pin-symbolic` | `pin-symbolic` | mesmo desenho |
| `format-text-direction-symbolic` | `format-text-direction-ltr-symbolic` | mesmo desenho |

**Instalação**: receitas `icons-enable` e `icons-disable` no `justfile`; `setup`, `setup-user` e `uninstall` chamam as duas; `just status` conta os links. O `tests/install.sh` monta um tema Cosmic falso em `XDG_DATA_DIRS` e confere:
- o alias é criado;
- um nome que o tema já tem não é escondido;
- um alias sem alvo é pulado;
- a segunda instalação deixa a mesma árvore, links incluídos;
- um link velho que passou a esconder um ícone do tema é removido;
- a desinstalação tira os links, preserva um arquivo do usuário e apaga as pastas vazias.

São 61 verificações.

**Verificado no sistema**: os 8 nomes, no GTK 3 e no GTK 4, resolvem para os links em `~/.local/share/icons/Cosmic`. Numa janela GTK 4, os botões do spin button usam `list-add`/`list-remove` do Cosmic, e o olho da senha usa `document-properties` do Cosmic. O indicador de Caps Lock (`caps-lock-symbolic`) continua vindo do recurso do GTK, porque o Cosmic não tem um equivalente.

### 2026-12-13: split button e `AdwButtonContent` (GTK 4)

**Defeito: split button com 36px de altura.** O `AdwSplitButton` (`splitbutton.text-button`) leva a classe no contêiner, não nos dois botões de dentro. Por isso a regra de botão de texto de `sizes.css` não os alcançava: o botão principal ficava com o padding e a altura mínima do libadwaita mais a nossa borda de 1px, e media 36 (34 sem o módulo). O libcosmic não tem split button; as duas metades passam a ser botões do libcosmic:
- as duas metades: altura do botão de texto (`button_min_height`) e sem padding vertical;
- split button de texto (`.text-button`, `.image-text-button`): `space_s` nas laterais, menos a borda (`button_side`);
- split button só com ícone (`.image-button`): o padding do botão de ícone (`icon_button_padding`) e `min-width: 16px`, porque o libadwaita força 24 e o botão media 40 de largura;
- ícone e texto no mesmo split button: `space_xxxs` entre eles (o libadwaita usa 6).

**Port: `AdwButtonContent`** (botão com ícone e texto do libadwaita; `button/text.rs`: `spacing(space_xxxs)`, `padding([0, space_s])`): `buttoncontent > box` com `border-spacing` `space_xxxs` (antes 6) e o rótulo sem os 2px de padding do libadwaita.

Medido:
- botão com `AdwButtonContent`: 32 de altura, ícone a 16 da borda, 4 até o texto, 16 depois dele (antes 6 e 18);
- split button de texto: 32 de altura (antes 36), texto a 16 da borda;
- split button só com ícone, no cabeçalho e fora dele: botão principal de 32×32 (antes 40×36).

O GTK 3 não tem nenhum dos dois widgets. Teste novo: `split_buttons_and_button_content_follow_libcosmic_buttons`. Total: 131 testes, mais o teste com GTK real.

### 2026-12-13: espaço entre o texto e a seta do dropdown

**Port (§13.1, `widget/dropdown/widget.rs`, `DEFAULT_GAP = 4.0`)**: o dropdown do libcosmic põe 4px entre o texto e a seta. É uma constante do widget, e não um valor da escala de espaçamento.
- **GTK 4**: o libadwaita usa 6 (`dropdown > button > box`). Agora `dropdown > button > box`, `combobox > button > box` e `combobox > box > button.combo > box` têm `border-spacing: 4px`. Medido: 4 (antes 6).
- **GTK 3**: a seta do `button.combo` encostava no texto (0px, também sem o módulo). Agora a `arrow` tem 4px de margem do lado do texto. Medido: 4, com 8 até a borda direita.

Os botões de menu com texto e seta, ou com ícone e seta, já ficavam a 4px (`button.image-text-button > box`).

Teste novo: `dropdowns_keep_libcosmics_gap_between_text_and_arrow`. Total: 132 testes, mais o teste com GTK real.

### 2026-12-13: link visitado no GTK 3

**Defeito**: no GTK 3, um link já visitado num `GtkLabel` recebe o estado `:visited` em vez de `:link`. A regra `*:link, link` não o alcançava, e o adw-gtk3 não dá cor a `*:visited`: o link visitado ficava com a cor comum do texto (`rgb(245,245,245)`). O libcosmic não tem estado de visitado, e todo link é `accent_text` (§3.4, `Button::Link`). A regra de `css/gtk3/colors.css` agora é `*:link, *:visited, link`.

Medido pelo `GtkStyleContext` de um rótulo com link: `:link` e `:visited` dão `rgb(99,208,223)`, o `accent_text` do tema. No GTK 4, o nó `link` cobre os dois estados.

Teste novo: `gtk3_visited_links_keep_accent_text`. Total: 133 testes, mais o teste com GTK real.

### 2026-12-13: trilho e marcas do slider

**Defeito: trilho do slider com 8 ou 10px em vez de 4.** Os temas puxam a alça para dentro do trilho com uma margem negativa, e o GTK dimensiona o trilho em volta dela. Com a alça de 26px do libcosmic (20 + anel de 3px, §13.5), a margem do adw-gtk3 (−9) e a do libadwaita (−8) davam um trilho de 8px (GTK 3, slider sem marcas) e de 10px (GTK 4). Nos sliders com marcas, o GTK 3 já dava 4. Com cantos redondos, a alça também perdia o formato. Agora a alça tem margem `−(26 − 4) / 2 = −11` (`scale:not(.color) slider` no GTK 3 e `scale:not(.color) > trough > slider` no GTK 4).
- Os sliders de cor (`scale.color`) ficam de fora: neles o trilho é a própria faixa de cor, e cada tema dá à alça uma margem própria.
- **GTK 4**: com marcas de um lado só, o libadwaita girava a alça 45° para virar uma seta. O libcosmic não tem essa forma, então a alça recebe `transform: none`.

**Port: marcas (§13.5, `iced.rs`, `breakpoint.color = on_bg_color()`)**: as marcas do slider são `background.on`. Os temas as esmaeciam (`alpha(currentColor, 0.55)` no adw-gtk3, `--dim-opacity` no libadwaita). Regras `scale marks` (GTK 3) e `scale > marks` (GTK 4) com `bg_on`.

Medido nos dois toolkits, com e sem marcas acima ou abaixo: trilho com 4px e alça com 26px de largura. No tema do usuário (cantos quadrados, `radius_m` = 2) a alça é quadrada, como no libcosmic.

Teste novo: `slider_handles_sit_on_a_4px_rail_and_marks_are_background_on`. Total: 134 testes, mais o teste com GTK real.

### 2026-12-13: `levelbar` do GTK 3 com 4px

**Defeito**: no GTK 3, a `GtkLevelBar` media 8px de altura, contra os 4 da barra de progresso (§13.7, `progress_bar`: 4px). A regra de 4px só alcançava os blocos preenchidos (`levelbar block.filled`), e o adw-gtk3 dá `min-height: 8px` a todo bloco (`levelbar.horizontal block`), inclusive os vazios, que engordavam o trilho. Regra nova `levelbar block` com 4px de altura e largura mínimas; a cor continua só nos preenchidos. No GTK 4, a regra já cobria todos os blocos.

Medido no GTK 3: `levelbar` contínua e discreta com 4px (antes 8); barra de progresso 4 (8 sem o módulo). No GTK 4, todas já tinham 4.

Teste novo: `gtk3_level_bars_are_as_thin_as_libcosmic_progress_bars`. Total: 135 testes, mais o teste com GTK real.

### 2026-12-13: marca de seleção nos menus

**Port (§12.1, `widget/menu/menu_tree.rs`)**: num item de menu marcado, o libcosmic mostra `object-select-symbolic` de 16px em `accent_text`, tanto para check quanto para radio, e depois `space_xxs` até o texto. O item não marcado reserva os 16px em branco. Os temas usam um check próprio e, no radio, um ponto (`bullet`).
- **GTK 4** (`popover.menu`): check e radio com 16px (antes 14, com 2 de padding), `object-select-symbolic` quando marcados, sem margem externa (antes −2) e `space_xxs` até o texto (antes 6).
- **GTK 3** (`GtkMenu` e popover): o mesmo ícone e 16px. A margem `space_xxs` só vale no `GtkMenu` (antes 7). No popover, o `GtkModelButton` põe a marca **depois** do texto, e o CSS não a move; ali fica só o ícone.

Medido:
- GTK 4: marca a 16px da borda do item e texto a 40 (16 + 16 + 8), como no libcosmic; antes, marca a 14 e texto a 34.
- GTK 3 `GtkMenu`: texto a 42. Os 2px a mais são do próprio GTK 3: aparecem também sem o módulo (6 + 16 + 7 = 29, medido 31) e não mudam com `toggle-spacing` nem `horizontal-padding`. Não foram compensados, porque o valor não tem origem no COSMIC.
- No Wayland, a captura da janela de um `GtkMenu` sai em branco, então o desenho do GTK 3 foi conferido só pelas medidas e pelo teste com o GTK real.

Teste novo: `checked_menu_items_show_libcosmics_object_select_mark`. Total: 136 testes, mais o teste com GTK real.

### 2026-12-13: seta de submenu nos menus do GTK 4

**Port (§12.1, `widget/menu/menu_tree.rs`, `MenuItem::Folder`)**: o item que abre um submenu termina com `pan-end-symbolic` de 16px, na cor do item, encostado no padding de 16px, como o atalho de teclado dos outros itens. O libadwaita desenhava `go-next-symbolic` com 30% de opacidade e a puxava 2px para dentro do padding (`popover.menu arrow.right`, margem −2).
- `popover.menu modelbutton arrow`: `opacity: 1`.
- `popover.menu modelbutton arrow.right`: `pan-end-symbolic`, `margin-right: 0`.
- `popover.menu check.right`, `radio.right` (marca à direita, em RTL): `space_xxs` até o texto e nada do lado da borda, como as marcas à esquerda.

Medido: a seta termina a 16px da borda do item (antes 14), alinhada com o fim do atalho. No GTK 3, a seta do adw-gtk3 já é `pan-end-symbolic` de 16px com opacidade total.

Teste novo: `menu_folders_end_with_libcosmics_pan_end_arrow`. Total: 137 testes, mais o teste com GTK real.

### 2026-12-13: cor do texto de exemplo (placeholder) dos campos

**Defeito no GTK 3**: o `GtkEntry` não lê a cor do placeholder do CSS. Ele busca a cor nomeada `@placeholder_text_color`, ignora o alpha dela e, como o adw-gtk3 não a define, usa `#808080`. O placeholder saía em `#808080` com e sem o módulo.

**Port (§11, `theme/style/text_input.rs`)**: o libcosmic calcula `on.blend_alpha(background, 0.7)`, com `background = small_widget @ 0.25`. O `blend_alpha` (`ext.rs`) é uma mistura linear de RGB que descarta o alpha do fundo e devolve uma cor opaca: 0.7 × `on` + 0.3 × RGB de `small_widget`. Valor novo `placeholder`, calculado com `over` sobre `small_widget` opaco, que dá o mesmo resultado.
- **GTK 3**: `@define-color placeholder_text_color ${placeholder}` em `css/gtk3/colors.css`.
- **GTK 4**: o placeholder usava `bg_on` com `opacity: 0.7`, que mistura com o fundo real do campo, e não com `small_widget`. Agora usa `${placeholder}` com `opacity: 1`, igual ao libcosmic.

Medido no GTK 3, no tema do usuário: placeholder `#B8B8B8` (antes `#808080`), que confere com 0.7 × `#F5F5F5` + 0.3 × `small_widget`. Conferido também que o GTK 3 ignora o alpha da cor nomeada: com `bg_on @ 0.7`, saía `#F5F5F5`.

Teste novo: `placeholders_are_libcosmics_opaque_blend_in_both_toolkits`. Total: 138 testes, mais o teste com GTK real.

### 2026-12-13: texto do campo desabilitado

**Port (§11, `widget/text_input/input.rs`)**: num campo desabilitado, o libcosmic desenha a moldura do repouso e mistura texto e ícones com a base do componente: `blend_alpha(current_container().component.base, 0.5)`, uma cor opaca. Os dois toolkits usavam `bg_on @ 0.5`, que se mistura com o fundo real do campo (`small_widget @ 0.25` sobre a janela) e sai mais escuro. Valor novo `field_disabled_text` (= `bg_on @ 0.5` sobre `bg_component_base` opaco), em `entry:disabled` e `spinbutton:disabled` nos dois toolkits.

Medido no GTK 3, no tema do usuário: texto `#929292`, que é 0.5 × `#F5F5F5` + 0.5 × `#2E2E2E`. O teste `text_fields_follow_libcosmic_text_input_in_both_toolkits` passou a exigir a cor opaca. Total: 138 testes, mais o teste com GTK real.

### 2026-12-13: botão de fechar das abas

**Port (§14, `widget/segmented_button/widget.rs`, `close_bounds` e `draw_icon`)**: o libcosmic desenha o fechar de uma aba como o ícone `window-close-symbolic` de 16px, sem fundo, na cor do texto da aba (`status_appearance.text_color`, que vira `accent_text` no hover e na aba ativa), a 8px da borda da aba (`area.x + area.width − 16 − 8`). A área clicável é o próprio ícone. O GTK desenhava um botão de ícone com 3px de padding e fundo no hover e ao pressionar, a 16px + 3 da borda.
- `sizes.css` (dois toolkits): botões de ícone nas abas sem padding; o fechar (`tabbar tab button.tab-close-button` e `notebook tab button.image-button`) com margem `8 − space_s` do lado da borda (valor novo `tab_close_margin`, constante `TAB_CLOSE_INSET = 8`), porque a aba tem `space_s` de padding. O valor `tab_close_padding` saiu.
- `tabs.css` (dois toolkits): os botões de fechar ficam sem fundo em repouso, no hover e ao pressionar, e todos os botões da aba herdam a cor do texto dela (`color: inherit`). O indicador do libadwaita (`.tab-indicator`) mantém os overlays de botão, porque é clicável e o libcosmic não tem equivalente.

Medido: na `AdwTabBar` (GTK 4), o ícone de fechar termina a 8px da borda da aba (antes 19) e o botão tem 16×16 (antes 22×22); no `GtkNotebook` do GTK 3, com um botão plano de fechar como os apps montam, o ícone termina a 8px da borda (o valor anterior não foi medido).

O teste `every_kind_of_tab_is_drawn_the_same_way_in_both_toolkits` deixou de exigir fundo pressionado no fechar. Teste novo: `tab_close_buttons_are_libcosmics_bare_icon_8px_from_the_edge`. Total: 139 testes, mais o teste com GTK real.

### 2026-12-13: botões do `AdwSpinRow`

**Defeito**: num `AdwSpinRow` os botões não esticam na altura do campo, como num spin button comum. Ficavam com a altura mínima de 16px e o padding vertical 0 que damos aos botões dentro de um campo, e por isso mediam 32×16: o fundo de hover virava uma faixa achatada.

**Correção** (`css/gtk4/sizes.css`): `row.spin spinbutton > button.up/.down` com padding `space_xxs` em volta, o `button::icon` do libcosmic (16 + 2 × 8 = 32×32, §13.6), e `margin: 0`. O libadwaita dá a eles `margin: 10px 2px`, que centraliza botões de 30px numa linha de 50; com os botões de 32, a margem fazia a linha medir 56 em vez dos 48 do `list_column`. O `spin_button.rs` não tem espaço entre os botões e o valor. O `border-spacing` de 6 do libadwaita ficou, porque o GTK põe o valor antes dos dois botões, e não entre eles.

Medido: botões com 32×32 (antes 32×16; 30×30 sem o módulo), linha com 48 de altura e nenhuma moldura de campo em volta do spin button. O spin button comum já estava conforme: 32 de altura, botões de 32 de largura.

Teste novo: `spin_row_buttons_are_libcosmic_icon_buttons`. Total: 140 testes, mais o teste com GTK real.

### 2026-12-13: `AdwExpanderRow` com 48px

**Defeito**: o cabeçalho e as linhas filhas de uma `AdwExpanderRow` ficam em listas próprias (`list > row.header` e `list.nested > row`), sem `.boxed-list`. A regra que tira os 2px de padding das linhas das listas encaixotadas não as alcançava: o cabeçalho media 52 e as filhas 52, com o texto a 26px da borda, em vez dos 48 e 24 do `list_column` (§15).

**Correção** (`css/gtk4/list.css`): `row.expander list > row.header` e `row.expander list.nested > row` entram na regra de `padding: 0`.

Medido: cabeçalho com 48 de altura (mais 1px do divisor que o separa das filhas), linhas filhas com 48, texto a 24px da borda nas duas.

Conferido sem mudança, na mesma janela: `AdwEntryRow`, `AdwComboRow`, `AdwActionRow` e `AdwButtonRow` com 48 de altura; botões planos de sufixo com 32×32. Ao medir, cuidado: `Gtk.Button(icon_name=…, css_classes=[…])` substitui a lista de classes e apaga o `.image-button` que o GTK 4 põe; o botão então mede 38×36. Os apps usam `add_css_class`, que mantém a classe.

Teste novo: `expander_rows_are_list_column_items_too`. Total: 141 testes, mais o teste com GTK real.


### 2026-12-13: leitura da configuração, cor da seleção, divisórias de painéis e spinners

**Defeito: cores escritas em várias linhas** (`src/cosmic.rs`, `field`). Uma cor aninhada no formato `base: (\n red: …,\n green: …,\n)` era lida só até a primeira linha (`"("`), não era reconhecida e caía no padrão fixo sem aviso. Provado com um tema de teste: `background.base` vermelho saía `#1B1B1B`. Agora um valor que abre parêntese vai até a linha que o fecha. Os `v2` atuais usam hexadecimal, então nada mudava no tema do usuário; os `v1` de `/usr/share/cosmic` e um `v1` antigo do usuário usam esse formato. Testes novos: `a_nested_colour_written_over_several_lines_is_read_whole` e `the_v1_themes_cosmic_ships_are_read_whole`.

**Defeito: ordem de leitura diferente do `cosmic-config`** (`read_key`). Lido em `cosmic-config/src/lib.rs` (`get_local` desce ao `previous` só no diretório do usuário; `get_system_default` lê só a versão atual, em `find_data_file`). O projeto também lia o `v1` do sistema e procurava a chave em todos os diretórios de dados. Agora: usuário `v2` → usuário `v1` → sistema `v2`, no primeiro diretório de dados com essa versão (§1). O teste `read_key_falls_back_from_user_v2_to_v1_and_system_roots` passou a exigir que o `v1` do sistema e um segundo diretório de dados não sejam lidos.

**Defeito: cor do texto selecionado.** `${accent_on}` é `accent_button.on`, o texto do botão sugerido. A seleção de texto (§7) e a linha selecionada das tabelas (§15) usam `accent.on` no libcosmic, que é `${accent_state_on}`. Corrigido em `gtk3/colors.css`, `gtk4/colors.css`, `gtk3/list.css` e `gtk4/list.css`. No tema claro padrão, o texto selecionado passa de `#E1E1E1` a `#FFFFFF`. Os botões sugeridos e o dia selecionado do calendário (`Button::Suggested`) continuam com `accent_button.on`. Teste novo: `selections_and_selected_table_rows_take_accent_on_not_the_buttons_text`.

**Limpeza**: `osd_disabled` e `neutral_2_disabled` eram o mesmo valor; ficou só `neutral_2_disabled` = `neutral_2` com metade do alpha (§13.4 e §10.2).

**Port: divisória de painéis (§16, `pane_grid` em `theme/style/iced.rs`)**: a divisão sob o cursor é uma linha de 2px `accent.hover`, e a que está sendo movida é de 2px `accent.base`.
- **GTK 4** (`gtk4/separator.css`): a alça do `GtkPaned` recebe `:hover` e `:active`. A alça fina tem 1px, então só a cor muda; na larga (5px), a linha tem 2px e começa a 2px da borda, em pixels inteiros (centrada, saía borrada em 3 pixels).
- **Conflito corrigido no GTK 4**: o libadwaita desenha na alça larga duas linhas internas em `currentColor` (`box-shadow`). Com a nossa linha no meio, eram três linhas. Agora `paned > separator` tem `box-shadow: none`.
- **GTK 3** (`gtk3/separator.css`): o GTK 3 não marca `:hover` na alça (conferido simulando a entrada do cursor). Ele marca `:selected` quando o teclado move a alça (F8), e a nossa regra de repouso apagava esse destaque do Adwaita. Agora `:selected` é a linha `accent.base`. Não foi possível provocar o F8 numa janela fora da tela; a regra foi conferida pelo parser real e pelo desenho com o estado forçado.
- Medido no GTK 4: repouso `bg_divider` 1px; hover `#63BAC6` e arrasto `#63D0DF`, em 2 pixels exatos na alça larga.

**Port: spinners (§13.7, `progress_bar/circular.rs`)**: o progresso circular usa o estilo da barra de progresso, com o preenchimento em `accent.base` (`accent_text` em alto contraste). `spinner` (GTK 3 e GTK 4) e `image.spinner` (o `AdwSpinner`) recebem `${slider_fill}`. Dentro de um botão o spinner mantém a cor do texto do botão, para não sumir num botão sugerido. Medido: `GtkSpinner` e `AdwSpinner` em `#63D0DF`; num botão sugerido, `#030303`.

Testes novos: `pane_handles_draw_libcosmics_pane_grid_split_lines` e `spinners_take_the_fill_of_libcosmics_circular_progress`. Total: 146 testes, mais o teste com GTK real. Avisos com `-W dead_code -W unused -W unreachable-pub -W trivial-casts`: 0. Nenhuma declaração inteiramente morta no CSS renderizado (escuro, claro, alto contraste claro; com e sem vidro; GTK 4 com e sem desfoque do GTK).

**Armadilha de medição**: o módulo instalado no sistema também carrega dentro de scripts de teste e põe o CSS **antigo** em 801, depois do provedor do script. Rode as medições com `COSMIC_GTK_APPEARANCE_DISABLE=1`.

### 2026-12-13: raios que ignoravam o tema (capturas do usuário)

As capturas do `adwaita-1-demo`, com o tema de cantos quadrados (todos os raios = 2), mostravam quatro elementos arredondados:

| Elemento | Causa | Correção |
|---|---|---|
| Aba ativa da `AdwTabBar`: cantos de ~9px em cima e linha `accent` com pontas redondas | o libadwaita recorta cada aba no `tabbar tabbox > tabboxchild`, com `border-radius: 9px` nos quatro cantos; a nossa regra só alcançava a `tab` de dentro | `tabboxchild` com `radius_s` em cima e 0 embaixo (`gtk4/tabs.css`). Conferido desenhando a `AdwTabBar`: 2px em cima, pé e linha retos |
| Anel de foco do campo (renomear aba, campo com erro): ~6px | o `outline` do GTK 4 cresce o raio com o deslocamento | anel = borda do campo; decisão registrada em §20 e §20.1 |
| Anel de foco do botão no GTK 4: ~5px | idem | anel na borda do botão (`outline-offset: -1px`); `0px` no sugerido, no switch e no `checkbutton` |
| Etiquetas do Wrap Box em pílula | CSS do **próprio app de demonstração** (`.tag { border-radius: 99px }` em `/org/gnome/Adwaita1/Demo/style.css`) | nenhuma: não é nó do GTK nem do libadwaita |

**Varredura**: comparei toda regra de raio do libadwaita (`gtk.css` do recurso) e do adw-gtk3 com as nossas, descontando as que uma regra geral nossa já alcança (o provedor 801 vence qualquer especificidade do tema). Além da aba, sobravam:
- setas de rolagem das abas do `GtkNotebook` (9px nos dois toolkits): agora `radius_xl`, como `button::icon`, com `-gtk-outline-radius` igual no GTK 3;
- `.app-notification` no GTK 3 (15px embaixo): os mesmos `radius_m` embaixo do GTK 4;
- blocos vazios da `levelbar` e `scale fill` no GTK 3 (8 e 9px): `radius_xl`, como o trilho.

Ficam de propósito: indicadores circulares (`radio`, badges do `indicatorbin`, alças de seleção de texto, amostras de cor de destaque), que são círculos, e nós sem par no libcosmic usados só por apps específicos (Geary, Caja, Nemo, gedit, `keycap`).

Testes novos: `nodes_the_themes_round_on_their_own_take_cosmic_radii` e `gtk4_focus_rings_keep_the_themes_radius`; `cosmic_widgets_emit_window_border_focus_ring_and_controls` e `text_fields_follow_libcosmic_text_input_in_both_toolkits` passaram a exigir o anel na borda. Total: 148 testes, mais o teste com GTK real.

### 2026-12-13: borda dos diálogos diferente da das janelas

**Sintoma** (captura do diálogo Multi-Layout do `adwaita-1-demo`): a borda do diálogo saía `#5E5E5E` no alto, à direita e embaixo, e `#363636` do lado da barra lateral, enquanto a borda das janelas é `bg_divider` uniforme (`#474747`).

**Causa**, reproduzida num `AdwDialog` com `AdwOverlaySplitView` (mesmos valores da captura):
- a borda de 1px `primary.divider` do diálogo (§9) era um `box-shadow` interno, que o GTK pinta **embaixo** dos filhos: a barra lateral cobria a linha;
- o libadwaita desenha por cima de toda `floating-sheet > sheet` um `outline` branco a 7%, que clareava a linha (`#525252` → `#5E5E5E`).

**Correção** (`gtk4/window.css`): a borda virou `outline: 1px solid primary.divider` com `outline-offset: -1px`, desenhado por cima dos filhos e com o raio da folha (raio − 1 + 1). Ele substitui o contorno do libadwaita. A sombra `0 4px 16px shade` continua. Na `bottom-sheet`, o nó `outline` do libadwaita (linhas brancas a 7%) ficou sem `box-shadow`; a única linha é a borda `primary.divider` de cima.

Medido: `#525252` nos quatro lados, inclusive sobre a barra lateral.

**Fica como no libcosmic**: o diálogo usa `primary.divider` (`#525252`) e a janela `bg_divider` (`#474747`) (§8.1 e §9). As duas bordas continuam com 11 níveis de diferença, como no próprio libcosmic.

Teste novo: `dialog_sheets_draw_their_border_above_their_children`.

### 2026-12-13: barra lateral como o painel do libcosmic, cores conferidas e etiquetas

**Comparação** (capturas do Adwaita Demo ao lado do COSMIC Files): no COSMIC Files, a barra de navegação é um painel `primary` (`nav_bar_style`, §9) com `radius_s`, a **7px da borda de 1px** da janela, à esquerda e embaixo (medido: borda em x=15, painel a partir de x=23; borda embaixo em y=990, painel até y=983), embaixo de um cabeçalho que ocupa a janela inteira na cor da janela. É o `border_padding` do §8.1. O libadwaita pinta a `.sidebar-pane` inteira, cabeçalho incluído, de ponta a ponta.

**Port** (`css/gtk4/sidebar.css`):
- `.sidebar-pane` fica transparente, e o cabeçalho mostra o fundo da janela;
- o que o `toolbarview` da barra lateral contém abaixo do cabeçalho (`> toolbarview > :not(revealer)`, direto ou dentro de `navigation-view-page`) vira o painel: `sidebar_bg_color`, `radius_s`, margem de 7px (`panel_inset` = `border_padding`) do lado da borda e embaixo; 8px maximizada ou em tela cheia (`panel_inset_maximized`); do outro lado em RTL ou com `.end`;
- uma barra lateral dentro de outro painel mantém a cor `secondary` própria (`secondary_panel`) e continua encostada; uma barra lateral recolhida (`.overlay-pane`) não muda;
- com vidro, o painel usa a opacidade de `transparent_primary` (§4.2, valores `sidebar_panel`/`secondary_panel` calculados em `values::glass`, que agora roda depois de `values::theme`); com "opaco ao maximizar", `glass-maximized.css` pinta o painel, e não a `.sidebar-pane`.

Medido num `AdwNavigationSplitView`: cabeçalho de 47 na cor da janela de ponta a ponta, painel `#272727` de x=7 a 236 e até 7px da base, com a borda da janela em x=0.

**Cores conferidas, sem mudança**: painel `#272727` (`primary.base`), item selecionado `#333333` (`neutral_5 @ 0.2` sobre o painel, §14.3), texto selecionado `accent_text`, divisória da barra `#525252` (`primary.divider`), divisória do menu de contexto com recuo de 8px (`Rule::LightDivider`) e linha selecionada da lista com fundo `accent.base`. Iguais nos dois apps.

**Fica como está**: a linha de 1px `accent` que o COSMIC Files desenha sob a barra de endereço é do próprio aplicativo, não de um widget do libcosmic, e o código do `cosmic-files` não está disponível aqui para conferir.

**Etiquetas** (`css/gtk4/button.css`): `.tag`, a etiqueta removível que apps como o Wrap Box do Adwaita Demo estilizam como pílula (`border-radius: 99px` no CSS do próprio app), recebe `radius_xl`, o raio que o libcosmic dá aos controles em pílula. O provedor 801 vence o CSS do aplicativo (600). Assim a etiqueta segue o arredondamento do tema.

Teste novo: `sidebar_panes_are_libcosmic_nav_bar_panels_inset_from_the_window_edge`. Total: 150 testes, mais o teste com GTK real.

### 2026-12-13: diálogo de atalhos, ícone da loja e painel lateral do Papers

Três capturas:

- **Diálogo de atalhos** (`AdwShortcutsDialog`, Digitalizador de documentos): o título e as teclas de cada linha encostavam nas bordas da lista. As linhas dele (`row.shortcut-row`) não têm o `box.header` das outras linhas do libadwaita, e o padding vinha da própria linha (`9px 12px`), que a regra `list.boxed-list > row { padding: 0 }` zerava. Agora `list.boxed-list > row.shortcut-row` tem o padding do item de `list_column` (`[space_xxs, space_m]`, §15) e conteúdo de no mínimo 32px (o `min-height` do GTK não conta o padding; com os 48 das outras linhas, ela media 65): texto e teclas a 24px das bordas, linha com 48px. Medido: 48 (antes 55 sem o módulo e 49 com a versão anterior, texto encostado). Teste novo: `shortcut_rows_are_padded_like_list_column_items`.
- **Seletor "Abrir com…"** (`xdg-desktop-portal-gtk`): a ilustração e o ícone do botão "Encontrar mais no Programas" saíam como "imagem ausente". O portal pede `org.gnome.Software-symbolic`, que não existe no Cosmic, no Pop, no Adwaita nem no hicolor. Alias novo para `system-software-install-symbolic`, o ícone do Cosmic para instalar programas (§20.2, exceção registrada). O anel de foco do botão sugerido na mesma captura está conforme (§20: 1px `accent` a 2px).
- **Papers**: a barra lateral sem recuo era de uma captura anterior à instalação da versão com o painel do libcosmic (captura 16:37:13, instalação 16:37:43). A estrutura do Papers (`AdwOverlaySplitView` > `AdwToolbarView`) foi reproduzida e o painel sai a 7px da borda. As miniaturas de página com 6 e 12px de raio vêm do CSS do próprio Papers (`pps-sidebar-thumbnails`) e não foram alteradas.

### 2026-12-13: janelas clássicas do GTK 3 em caixas flutuantes

**Pedido** (capturas do `system-config-printer`): a barra de ferramentas e a área grande da janela iam de borda a borda. O usuário pediu o visual de caixas flutuantes do COSMIC.

**Port** (`css/gtk3/frame.css`): o libcosmic monta a janela como contêineres flutuantes sobre a superfície dela: painéis `primary` com `radius_s`, a `border_padding` da borda (7px dentro da borda de 1px; 8px maximizada) e 8px entre painéis (`app/mod.rs`, `core.rs`, §8.1, §8.2). Numa janela clássica do GTK 3 (janela > caixa vertical > barra de ferramentas, conteúdo, barra de status), estes filhos diretos da caixa viram esses painéis:
- `toolbar`, `scrolledwindow` e `notebook`, na cor do painel da barra de navegação (`sidebar_panel`: `primary`, com a opacidade de `transparent_primary` no vidro);
- 7px nas laterais e embaixo (`panel_inset`), 8px maximizada ou em tela cheia (`panel_inset_maximized`), e 8px entre a barra de ferramentas e o conteúdo.

Medido com o próprio `JobsWindow.ui` do `system-config-printer`: barra de ferramentas e lista com 7px das laterais e 8px entre elas.

**Limites**: só vale para esses três nós como filhos diretos da caixa da janela (`window.background > box.vertical > …`); diálogos (`dialog.background`) e janelas com outro layout não mudam. O GTK 3 não recorta os filhos pelo raio, então a `treeview` dentro do painel mantém cantos retos (imperceptível com raios pequenos).

Teste novo: `gtk3_classic_windows_float_their_toolbar_and_content_like_libcosmic_panels`. Total: 152 testes, mais o teste com GTK real.

### 2026-12-13: conteúdo como segunda caixa flutuante, cartões na barra lateral, switch e ícones

Pedidos do usuário sobre a Pré-visualização adaptável do libadwaita e sobre os ícones:

- **Conteúdo** (`css/gtk4/sidebar.css`): ao lado do painel lateral, o conteúdo de um painel dividido (`.content-pane`) também vira uma caixa flutuante `primary` com `radius_s`, 8px depois do painel (`core.rs`: barra + 8 + conteúdo), `border_padding` das outras bordas (7px; 8px maximizada) e o cabeçalho na cor da janela. Um `.content-pane` dentro de outro painel continua encostado. Com "opaco ao maximizar", `glass-maximized.css` pinta a caixa. Medido: conteúdo a 8px do painel e a 7px da borda direita.
- **Cartões na barra lateral**: `.sidebar-pane list` deixava transparente e com o estilo de item da barra de navegação **toda** lista do painel, inclusive as `boxed-list` dos grupos de preferências. Agora as regras são `.sidebar-pane list:not(.boxed-list):not(.content)`: as listas em cartão mantêm o fundo e as linhas do `list_column` (§15).
- **Switch**: o GTK 4 dá ao botão metade do trilho (22px dos 44). Com 1px de margem de cada lado, o botão tem os 20px do libcosmic (§13.4), a 3px das pontas do trilho em vez de 2. Medido: trilho 48, botão 20.
- **Cabeçalho**: com as duas caixas, os dois cabeçalhos ficam na cor da janela. Na Pré-visualização adaptável, a área da direita é a janela simulada pelo próprio libadwaita, que continua com o fundo dela.
- **Ícones**: reserva do Papirus e ícones simbólicos nas barras de ferramentas (§20.2). `tests/install.sh` confere a herança gravada e a remoção (64 verificações).

Teste novo: `split_view_content_is_a_second_floating_box_and_sidebar_cards_stay_cards`. Total: 153 testes, mais o teste com GTK real.

### 2026-12-13: Pop também herda do Papirus

Pedido do usuário: Cosmic e Pop são os temas de ícones principais, e os dois herdam do Papirus. Antes, só o Cosmic tinha o Papirus na herança, mas o GTK percorre a herança em profundidade: depois do Pop vinham Pop-Extra, a marca do Pop OS e o **Adwaita**, antes do Papirus. Agora o `icons-enable` grava também uma cópia do `index.theme` do Pop com o Papirus antes do Adwaita, e o do Cosmic fica `Pop,Papirus-Dark,hicolor`. Ordem final: Cosmic → Pop → Pop-Extra → pop-os-branding → Papirus-Dark → Adwaita → hicolor. `tests/install.sh` confere as duas heranças e a remoção (67 verificações).

### 2026-12-13: ícones da barra de ferramentas, ícone da barra lateral do Papers e menus do GTK 3

**Ícones da barra de ferramentas com tamanhos diferentes** (`system-config-printer`): o GTK 3 pede ícones de 24px nas barras. Um ícone vetorial do Cosmic (o atualizar) ocupava os 24px, e os ícones de estoque do Papirus (`gtk-ok`, `gtk-delete`…) têm o desenho de 16px dentro da tela de 24. O CSS do GTK 3 não tem propriedade de tamanho de ícone (`-gtk-icon-size` é rejeitado). O módulo agora põe toda `GtkToolbar` em `GTK_ICON_SIZE_SMALL_TOOLBAR` (16px, o ícone do `button::icon` do libcosmic):
- ao mapear cada janela, percorre os filhos e ajusta as barras que já existem (`Toolkit::shrink_toolbars_in`);
- um gancho de emissão no sinal `show` ajusta as barras mostradas depois (`shrink_toolbar_icons`, dentro de `catch_unwind`, como o gancho das setas dos popovers).

Medido com o módulo instalado, numa barra com os mesmos ícones de estoque: todos com 16px. Aliases `gtk-*-symbolic` foram testados e descartados: o GTK 3 desenha ícones de estoque sem aplicar `-gtk-icon-style`.

**Ícone da barra lateral do Papers**: saía como um bloco cheio. O alias `sidebar-show-symbolic` → `navbar-closed-symbolic` apontava para um SVG com máscara, que a recoloração dos ícones simbólicos do GTK ignora. Alias aposentado (`!` na lista); agora o nome vem do simbólico do Papirus.

**Menus do GTK 3 diferentes entre si** (widget-factory: combobox com campo, lista do combobox, barra de menus, combobox com setas e menu em popover):
- o `GtkMenu` põe os itens por cima da própria borda do CSS: o item destacado cobria a linha de cima e as laterais. A linha (1px `background.component.divider`, §12.1) agora é um `box-shadow` interno dentro de 1px de padding, que os itens respeitam;
- o menu em popover recebia 10px de margem do código do GTK em volta da caixa de itens (`GtkMenuSectionBox`), e os itens ficavam recuados da borda, ao contrário dos outros menus. `popover.background.menu > stack > box` anula a margem (`margin: -10px`): itens de borda a borda, com o texto a 16px da linha, como no menu de contexto do COSMIC Files.

Medido renderizando os dois: a linha aparece em volta do item destacado, e o destaque começa logo depois dela. Teste novo: `gtk3_menus_keep_their_border_clear_of_items_and_run_items_edge_to_edge`; `menus_have_no_padding_around_their_items` aceita o 1px do GTK 3. Total: 154 testes, mais o teste com GTK real.

### 2026-12-13: check e radio dos menus do GTK 3

**Sintoma** (menu "dinner" do widget-factory, em popover): o radio marcado saía como um círculo cheio de `accent` e o check como um quadrado cheio, sem a marca, e os dois eram diferentes entre si.

**Causa**: o adw-gtk3 pinta o check e o radio marcados com `background-image: image(@accent_bg_color)`. A regra do menu tirava só o `background-color`, e a marca `object-select-symbolic` em `accent_text` ficava escondida atrás do bloco da mesma cor.

**Correção** (`css/gtk3/menu.css`): `background-image: none` nos checks e radios de `menu menuitem` e `popover modelbutton`. Os dois viram a mesma marca de 16px em `accent_text`, como no `menu_tree.rs` do libcosmic (§12.1). Conferido renderizando o mesmo menu com ações de estado: Steak (radio), Beer e Water (checks) com a mesma marca, itens de borda a borda. O teste `gtk3_menus_keep_their_border_clear_of_items_and_run_items_edge_to_edge` agora exige o `background-image: none`.

### 2026-12-13: abas com o mesmo tamanho em todo lugar

**Sintoma** (widget-factory do GTK 3): cada lugar desenhava a aba com um tamanho diferente:
- notebook em cima, embaixo e à esquerda: 44px de altura e 8px de espaço entre as abas;
- `stackswitcher` no cabeçalho: 32 de altura e 132 de largura.

O Terminal do COSMIC, na mesma captura, desenha abas de 32 com a linha de 4px.

**Causas**:
- a regra das abas pedia os 44 do `tab_bar.rs`, e a do `stackswitcher` pedia a altura de controle;
- o GTK 3 dá 4px de margem a cada aba do notebook (8px entre elas);
- o adw-gtk3 dá 100px de largura mínima aos botões do `stackswitcher`, e o cabeçalho, 6px de margem em cima e embaixo, o que fazia o cabeçalho crescer para 59;
- no libadwaita, o `tabbox` da `AdwTabBar` e a `AdwViewSwitcher` têm 34 de altura mínima, e os botões do seletor ficam a 3px uns dos outros.

**Correção** (`css/gtk3/sizes.css`, `css/gtk4/sizes.css`, `TAB_HEIGHT` em `values.rs`): uma só regra para `notebook > header > tabs > tab`, `tabbar tab` e `stackswitcher > button`, com:
- 32 de altura (`TAB_HEIGHT`, o `button_height` padrão do `segmented_button`), em qualquer densidade;
- no mínimo 76 de largura (`tab_bar.rs`);
- `space_s` nas laterais;
- margem 0, sem espaço entre as abas (`button_spacing(0)`).

No GTK 4, `tabbar tabbox`, `viewswitcher` e `viewswitcher button.toggle` também têm 32, o seletor fica sem espaço entre os botões, e o conteúdo largo dele tem `space_s` nas laterais. O valor `control_height` deixou de ser usado e saiu.

**Medido**:
- GTK 3: abas do notebook (em cima, à esquerda e embaixo) e `stackswitcher` com 32, encostadas; o cabeçalho com `stackswitcher` volta a 47;
- GTK 4: notebook, `stackswitcher`, `AdwTabBar` e `AdwViewSwitcher` com 32; cabeçalho 47.

**Fica**: a `AdwTabBar` mantém os ~5px entre as abas que o código do libadwaita põe (fora do alcance do CSS). O GTK 3 deixa 4px antes da primeira aba, também pelo código.

Teste novo: `every_tab_has_the_same_size_wherever_it_sits`, no lugar de `tabs_take_libcosmic_tab_bar_geometry_and_stack_switchers_the_control_height`. Total: 154 testes, mais o teste com GTK real.

### 2026-12-13: auditoria do zero, peso do texto dos botões

**Análise**:
- **Rust**: `cargo check` com `-W dead_code -W unused -W unreachable-pub -W trivial-casts` dá 0 avisos. O gancho novo das barras de ferramentas do GTK 3 está dentro de `catch_unwind`, confere o tipo antes de agir e não faz nada quando a barra já usa 16px.
- **CSS**: gerei o CSS das 54 variantes (alto contraste ligado e desligado, três densidades, sem vidro, vidro e vidro opaco ao maximizar, GTK 4 com e sem desfoque do próprio GTK) e mais as duas sem tema COSMIC. Procurei declarações que uma regra posterior com o mesmo seletor sempre sobrescreve. Só aparece `.sidebar-pane .sidebar-pane` de `glass.css`, sobrescrita por `sidebar.css` com tema COSMIC; ela vale quando o vidro está ligado sem tema COSMIC, então fica.
- **Paridade**: os valores que cada arquivo usa no GTK 3 e no GTK 4 foram comparados. As diferenças são de nós que só existem num dos toolkits ou de divergências já registradas (calendário e divisória de painéis do GTK 3). Os menus do GTK 4 foram renderizados com check e radio: borda de 1px, itens de borda a borda, a mesma marca `object-select-symbolic` e separadores recuados 8px, como os do GTK 3.

**Port: peso do texto dos botões** (`css/gtk3/button.css`, `css/gtk4/button.css`): o libcosmic escreve o texto dos botões em 14px com `Weight::Normal` (`widget/button/text.rs`). O adw-gtk3 e o libadwaita põem negrito em todo botão (`button`, `button.font > box > box > label`, `buttoncontent > box > label`, `toggle-group > toggle`). Esses nós agora ficam com `font-weight: normal`. A aba ativa e o botão marcado da barra de caminho mantêm o semibold, por regras mais específicas. Medido: botão, botão de alternar e seletor de fonte com 400 nos dois toolkits; `stackswitcher` com 600 no ativo e 400 nos outros.

Teste novo: `button_labels_have_libcosmics_normal_weight`. Total: 155 testes, mais o teste com GTK real.

### 2026-12-13: seletor de arquivos do GTK 3 (portal)

**Sintoma** (captura do "Selecione um arquivo" do `xdg-desktop-portal-gtk`): o menu de contexto tinha os itens recuados da borda, com o destaque arredondado por dentro, diferente dos outros menus; a linha selecionada tinha entalhes escuros em cada junção de coluna; os botões saíam em negrito.

O portal estava aberto desde antes das correções da tarde e rodava o módulo antigo (o negrito já estava corrigido). O diálogo foi reproduzido num processo próprio, com o módulo instalado, e o menu foi aberto pelo sinal `popup-menu` da lista.

**Menu de contexto**: o GTK 3 monta esse menu à mão, como um `GtkPopover` sem `.menu` com uma caixa de `GtkModelButton`. A caixa é a moldura do popover (`popover.background > *`), com `space_xxs` de padding dentro da borda, e a correção anterior (`popover.background.menu > stack > box`) não a alcançava. Agora (`css/gtk3/menu.css`):
- os `modelbutton` dessa caixa avançam `space_xxs` sobre o padding nas laterais, e o primeiro e o último também em cima e embaixo;
- o separador fica sem margem lateral, a 8px da borda (`Rule::LightDivider`), pelo padding da caixa.

Medido renderizando a mesma estrutura: a borda de 1px continua inteira em volta e o destaque do item começa logo depois dela, como nos outros menus.

**Linha selecionada**: o `GtkTreeView` pinta a seleção célula por célula, e o `radius_xs` de `.view:selected` arredondava cada célula, cortando um entalhe em cada junção de coluna. O libcosmic arredonda a linha inteira da tabela, o que o GTK 3 não desenha; `treeview.view:selected` fica com raio 0 (`css/gtk3/list.css`). Medido: a linha selecionada é contínua na junção das colunas.

Teste novo: `gtk3_hand_built_popover_menus_run_edge_to_edge_and_tree_selections_stay_whole`. Total: 156 testes, mais o teste com GTK real.

### 2026-12-13: listas do GTK 3 como a tabela do libcosmic

**Referência** (captura do seletor de arquivos do `xdg-desktop-portal-cosmic`): a lista do COSMIC tem um divisor entre cada item e itens altos. A tabela do libcosmic (`widget/table/widget/standard.rs`) põe:
- um divisor de 1px antes de cada item;
- `space_xxs` em volta do item;
- `space_xxxs` entre ícone e texto.

No GTK 3, o `GtkTreeView` tinha linhas de 24px, sem divisores.

**Port** (`css/gtk3/list.css`, valor `tree_cell_padding` em `values.rs`):
- `treeview.view` ganhou padding `space_xxs − 2`: o renderizador de células do GTK 3 já recua o conteúdo 2px (`xpad`/`ypad`, constante `CELL_RENDERER_PAD`). Com texto, a linha tem 36px (8 + 20 + 8), e o texto fica a 8px da borda da célula;
- o divisor é um `box-shadow: inset 0 1px` em `bg_divider`. O `GtkTreeView` pinta o fundo de cada célula com o próprio estilo, então cada linha ganha a linha em cima;
- o cabeçalho de coluna perdeu a borda de baixo: o divisor do primeiro item faz esse papel, e não fica uma linha dupla;
- as listas suspensas desenhadas com `GtkTreeView` (o popup do `GtkComboBox` em modo lista e o popup de autocompletar, `window.popup`) ficam sem divisores.

Medido renderizando uma lista de três colunas: cabeçalho, uma linha de 1px e itens de 36px, com a seleção entre os divisores e contínua nas junções das colunas.

**Diferenças que ficam**:
- o GTK 3 pinta com o mesmo estilo a área vazia abaixo do último item, então aparece um divisor depois do último item, que o libcosmic não desenha;
- os divisores vão de ponta a ponta, sem o recuo de `space_xxxs`, porque cada célula é pintada separadamente;
- uma lista vazia fica sem a linha sob o cabeçalho.

Conferido no seletor de arquivos do GTK 3, num processo próprio com o módulo instalado: lista com divisores e itens de 36px; menu de contexto com os itens de borda a borda e a borda inteira. O separador desse menu fica a 20px da borda, e não a 8: o código do seletor dá a ele mais 12px de margem nas laterais. O CSS não distingue esse separador do de outros menus montados à mão, então fica assim.

Teste novo: `gtk3_tree_views_are_libcosmic_tables`. Total: 157 testes, mais o teste com GTK real.

### 2026-12-13: segunda auditoria do zero, tabela do GTK 4 e regras do libadwaita no GTK 3

**Análise**:
- Rust: 0 avisos com `-W dead_code -W unused -W unreachable-pub -W trivial-casts`.
- CSS das 56 variantes: nenhuma declaração inteiramente morta além do caso intencional de `glass.css`; nenhuma propriedade repetida dentro da mesma regra.
- As regras recentes (peso normal dos botões, padding das listas do GTK 3, abas sem margem) não conflitam com outras: o cabeçalho de coluna mantém o negrito por uma regra mais específica.

**Código morto**: o CSS do GTK 3 tinha seletores de nós que só existem no libadwaita, que é GTK 4. O libhandy, a biblioteca equivalente do GTK 3, não tem `AdwSpinRow` (`row.spin`) nem `tabboxchild`. Saíram de `css/gtk3/spinbutton.css` (quatro seletores) e de `css/gtk3/tabs.css` (uma regra). `box#combobox` fica nos dois toolkits: é o nome que o LibreOffice dá à caixa do combobox, e ele também tem um plugin para o GTK 4. O teste `spin_buttons_look_the_same_in_every_orientation_and_toolkit` agora exige `row.spin` só no GTK 4.

**Port: tabela do GTK 4** (`css/gtk4/list.css`): o `GtkColumnView` só desenhava divisores entre itens quando o app ligava `show-row-separators`. Agora, como a tabela do libcosmic (`table/widget/standard.rs`), toda linha tem um divisor de 1px `bg_divider` em cima, e o cabeçalho de coluna perde a linha própria, que o divisor do primeiro item substitui. O `GtkTreeView` do GTK 4 mantém a linha sob o cabeçalho, porque lá as linhas não ganham divisor. Medido, com e sem `show-row-separators`: cabeçalho de 30, divisores em 30, 64 e 98, itens de 34 (8 + 17 + 8 e o divisor), sem linha depois do último item.

Teste novo: `gtk4_column_views_are_libcosmic_tables`. Total: 158 testes, mais o teste com GTK real.

### 2026-12-13: refatoração para constantes compartilhadas, helpers e separação do blur

- **Constantes compartilhadas**:
  - `SOURCE_REMOVE` e `KEEP_EMISSION_HOOK` centralizadas em `src/gtk.rs` (usadas em `src/lib.rs`, `src/watch.rs` e `src/toolkit/mod.rs`).
  - Variáveis de ambiente e símbolos GLib (`ENV_*`, `GLIB_SONAME`, `IDLE_ADD_SYMBOL`) em `src/lib.rs`; variáveis XDG e marcador `GENERATED_MARKER` em `src/cosmic.rs`, onde `THEME_CONFIGS` também passou a reutilizar `THEME_MODE_ID`, `DARK_THEME_ID`, `LIGHT_THEME_ID` e `TOOLKIT_ID`.
  - Chaves de tokens CSS compartilhadas (`style::values::keys`) reutilizadas entre `src/style/values.rs` e `src/style/mod.rs`, além de constantes para propriedades e opacidades comuns (`HEADERBAR_FG`, `SIDEBAR_BG`, `SECONDARY_SIDEBAR_BG`, `TRANSPARENT`, `NONE`, `HOVER_OVERLAY_ALPHA`, `PRESSED_OVERLAY_ALPHA`, `DISABLED_ALPHA`, `TEXT_BUTTON_DISABLED_ALPHA`, `SCROLLBAR_ALPHA`, `PLACEHOLDER_ALPHA`, `hairline_border`) em `src/style/values.rs`.
  - Chaves RON (`ron_keys`) e helpers `color_or`, `color_in_any` e `strip_key` em `src/cosmic.rs`.
- **Helpers e separação de responsabilidades**:
  - `ShowHook<F>`, `run_show_hook` e `register_show_hook` unificam os hooks de `show` para popovers (GTK 4) e toolbars (GTK 3) em `src/toolkit/mod.rs`.
  - `destroy_proxy` unifica as destruições de proxies Wayland em `src/wayland.rs`.
  - `is_owner` unifica a verificação da thread dona da `Session` em `src/lib.rs`.
  - O estado e os callbacks de blur por janela/display foram extraídos de `src/lib.rs` para `src/blur.rs` (`BlurState`), incluído na verificação `every_callback_the_host_calls_catches_panics`.
- **Validação**: 0 avisos com `-W dead_code -W unused -W unreachable-pub -W trivial-casts`; 158 testes unitários + `tests/stylesheet.rs` passando.

### 2026-12-13: renomeação para `cosmic-ui-gtk`, `src/platform/`, CI e pacotes

Registro que faltava (commits `dc8b8f2` a `a7c09c1`):
- o projeto virou `cosmic-ui-gtk`: biblioteca `libcosmic_ui_gtk.so`, cópia do usuário em `~/.local/lib/cosmic-ui-gtk/`, variáveis `COSMIC_UI_GTK_*`, arquivo de sessão `95-cosmic-ui-gtk.conf` e marcador `# GENERATED BY cosmic-ui-gtk` nos `index.theme` de ícones;
- `blur.rs`, `ffi.rs`, `gtk.rs` e `wayland.rs` foram para `src/platform/`, e `try.sh` para `tools/`;
- um único `LICENSE` (LGPL-3.0-or-later);
- workflows de CI e de release, com pacotes `.deb`, `.rpm` e Arch.

### 2026-12-14: análise do projeto e correções

**CI** (`.github/workflows/ci.yml`):
- `cargo check` com `-D` em vez de `-W`: antes os avisos não falhavam o build;
- passos novos: `cargo fmt --check`, `cargo clippy -D warnings` e `shellcheck -S warning`;
- o teste com GTK real era pulado em silêncio, porque o runner não tinha PyGObject nem GTK. Agora a CI instala `python3-gi`, GTK 3, GTK 4, libadwaita e Xvfb, roda os testes com `xvfb-run` e define `COSMIC_UI_GTK_REQUIRE_TOOLKITS=1`: um toolkit que não pôde ser conferido faz o teste falhar (`tests/stylesheet.rs`). A falta da paleta gerada pelo COSMIC continua só pulando, porque ela só existe num desktop COSMIC. Conferido sem `python3` no `PATH`: com a variável, o teste falha; sem ela, passa.

**Formatação e clippy**: `cargo fmt` aplicado pela primeira vez (133 trechos, só espaços e quebras). O clippy acusava um `clone()` num `Option<Decorations>`, que é `Copy` (`src/style/tests.rs`).

**Pacotes**:
- `.deb`, `.rpm` e Arch instalam `/usr/lib/environment.d/95-cosmic-ui-gtk.conf`, o mesmo `GDK_WAYLAND_DISABLE` do `just session-enable`. Sem ele, quem instalava por pacote ficava com as faixas sem desfoque do GTK 4.23.3 ou mais novo (entrada de 2026-12-11). A linha mora num só arquivo, `packaging/95-cosmic-ui-gtk.conf`, que o `justfile` também copia. Conferido com o gerador do systemd: vazio → `ext_background_effect_manager_v1`; com `wp_viewporter` → `wp_viewporter:ext_background_effect_manager_v1`;
- versões alinhadas ao `Cargo.toml` (o PKGBUILD e o padrão do `.spec` estavam em 0.1.0). Teste novo `packages_follow_the_crate_version_and_ship_the_session_file`;
- a descrição do `.deb` ainda falava só em "accent colour on window decorations, and the theme corner radius";
- o PKGBUILD avisa que compila o checkout em que está, e não é uma receita do AUR.
- Os pacotes não criam os aliases de ícone nem os overrides do Flatpak, que dependem do usuário: o README diz como fazer.
- Não há `dpkg-deb`, `rpmbuild` nem `makepkg` nesta máquina: os pacotes só são montados na CI.

**Uma folha CSS por display** (`src/lib.rs`): havia um só provedor e um só estado de vidro para o processo. A folha seguia o resultado de cada janela: uma janela sem desfoque recompunha a folha sem vidro para todas, e a próxima a recompunha com vidro. Com dois displays, a cada troca um provedor novo era somado e o antigo ficava. Agora cada display tem o próprio provedor, e a folha sai com vidro quando o compositor daquele display desfoca (`BlurState::frosts`).

**Desfoque em janela maximizada opaca** (§4.3): com `frosted_maximized_apps = false`, o CSS já pintava a janela opaca, mas o pedido de desfoque continuava, e o compositor desfocava atrás de uma janela sólida. O módulo agora escuta `window-state-event` (GTK 3) e `notify::maximized`/`notify::fullscreened` (GTK 4), solta o desfoque ao maximizar ou entrar em tela cheia e o pede de novo ao restaurar. Conferido em janelas reais GTK 3 e GTK 4: maximizar, restaurar, tela cheia e sair dela dão "blur released" e "blur attached" alternados, e a folha é aplicada uma vez só.

**Medido, sem mudança**: o GTK 4 analisa a folha gerada (151 KB) em ~16 ms e o GTK 3 (62 KB) em ~7 ms, depois do primeiro carregamento. Espaço em branco é menos de 2%: compactar não ajudaria.

**Documentação**:
- o histórico saiu do `AGENTS.md` para este arquivo (a §22 tinha dois terços dos 171 KB, carregados em toda sessão de agente). A regra 8 agora manda registrar aqui;
- regras 5 e 6 do `AGENTS.md` e §20.2 com os nomes novos; §4.3 e §20.1 com o desfoque ao maximizar, a folha por display, a região do desfoque, o raio por canto e os ícones das barras do GTK 3;
- README: `session-reload` não é uma receita pública; o que os pacotes instalam e o que não; limites novos (ícones das barras do GTK 3, janela maximizada opaca);
- `tests/install.sh`: `cd` protegido (`shellcheck` SC2164);
- cabeçalhos com os dois autores e `authors`/`repository` no `Cargo.toml`.

**Fica em aberto**:
- `examples/content-gtk*.css` com `alpha(@card_bg_color, 0.55)`, valor sem origem no COSMIC (decisão do usuário);
- a região do desfoque cobre a superfície inteira: o recorte pela geometria e pelos cantos depende do `cosmic-comp` e não foi conferido por captura.

### 2026-12-14: segunda análise e correções

**GTK anterior ao 4.16** (Ubuntu e Pop!_OS 24.04, GTK 4.14):
- **Defeito:** com a folha conferida no GTK 4.14.5 num contêiner Ubuntu 24.04, todo aplicativo GTK 4 imprimia `Gtk-WARNING: Theme parser error: Unknown name of pseudo-class` duas vezes, e de novo a cada mudança de tema. O GTK anterior ao 4.16 não conhece `:root` nem propriedades personalizadas.
- **Correção:** o bloco `:root` saiu de `css/gtk4/colors.css` para `css/gtk4/variables.css`, carregado só com GTK 4.16 ou mais novo (`gtk4::Symbols::css_variables`, `style::gtk4` contra `style::gtk4_before_4_16`). O libadwaita 1.5 lê as cores pelos nomes `@define-color`, então nada muda na aparência.
- **Paleta de reserva:** sem a paleta gerada pelo COSMIC e sem libadwaita, o tema que o GTK traz não define `@window_bg_color`, `@headerbar_bg_color`, `@sidebar_bg_color` e afins, e as cores das nossas regras ficavam inválidas. Isso acontece no 4.14 e também no 4.16.13 (Fedora 41, 163 problemas), então a condição não podia ser a versão. `css/gtk4/fallback-palette.css` define essas cores a partir dos nomes `@theme_*`. O módulo pergunta ao tema, uma vez e antes de pôr a própria folha, se ele define `window_bg_color` (`gtk_style_context_lookup_color`, resolvido como opcional por ser obsoleto desde o 4.10). Se o tema define, nada é acrescentado: com libadwaita, uma reserva por cima criaria um ciclo. O `validate.py` faz a mesma pergunta.
- **Matriz de testes:** cada folha do GTK 4 é um arquivo próprio, com a faixa de GTK em que vale na primeira linha (`/* requires: gtk<4.16 */`, `gtk>=4.16`, `gtk>=4.23.3` para a que tem `backdrop-filter`). O `validate.py` só confere a folha na faixa certa, e põe a reserva do GTK 4 quando o tema não define as cores, como o módulo faz.
- **Medido** com o `validate.py` em contêineres:
  - GTK 4.14.5 (Ubuntu 24.04): antes, 233 problemas no GTK 4 e 70 no libadwaita; agora 0 nos três toolkits, com a reserva entrando no GTK 4 sem libadwaita;
  - GTK 4.16.13 (Fedora 41): 0, também com a reserva;
  - GTK 4.24.2 daqui: 0, sem a reserva, porque o tema já define as cores.

**Janela que abre maximizada**: a mudança anterior não conectava ao compositor quando a primeira janela já abria maximizada. A folha saía sem vidro e era recomposta ao restaurar. Agora `BlurState::attach` recebe `Wanted::{Nothing, Solid, Blur}` e conecta também para uma janela opaca. Conferido em GTK 3 e GTK 4: a folha sai com vidro desde a primeira janela, maximizada.

**Troca de foco no GTK 3**: o `window-state-event` também chega a cada troca de foco, e cada uma refazia o `apply` inteiro. Agora só um `changed_mask` com maximizado ou tela cheia reaplica a janela (`toolkit::state_event_matters`, com o `GdkEventWindowState` de `gdk/gdkevents.h`).

**Display que fecha**:
- o provedor do display sai da lista (sinal `closed`), para que um display aberto depois no mesmo endereço ganhe o próprio provedor;
- `BlurState::frosts` passou a usar `BlurManager::blurs`, que também exige o display ainda aberto.

**CI**:
- o job principal usa `ubuntu-26.04` fixo: o `ubuntu-latest` passou do 24.04 para o 26.04 entre outubro e novembro de 2026;
- job novo `gtk-before-4-16` em `ubuntu-24.04`, que passa a folha pelo GTK 4.14;
- job novo `msrv` com Rust 1.82, o `rust-version` do `Cargo.toml`. Conferido num contêiner `rust:1.82`: compila e passa os 160 testes.

**Arquivo de sessão dos pacotes**: decisão do usuário, fica nos pacotes. O README explica que ele vale em toda sessão e como mascará-lo com um arquivo vazio de mesmo nome. Correção da entrada anterior: o arquivo que o `just setup` grava em `~/.config/environment.d/` tem o mesmo nome e substitui o do pacote, sem duplicar a entrada.

Teste novo: `gtk4_before_4_16_gets_no_root_variables_or_backdrop_filter`. Total: 160 testes, mais o teste com GTK real.

### 2026-12-14: ícones simbólicos do Papirus no lugar dos do Adwaita

**Levantamento:** com a cadeia `Cosmic` → `Pop` → `Papirus-Dark`, resolvida pelo próprio GTK 4, nenhum ícone de aplicativo ou simbólico faltava.
- **Aplicativos:** 7 vêm do Papirus, 3 do Pop e 1 do Cosmic. Os outros 11 (os apps do COSMIC, Claude e PDFCraft) usam o ícone do próprio aplicativo, porque o Papirus não tem nenhum deles.
- **Simbólicos:** 50 nomes ainda vinham do Adwaita, porque nem o Papirus os tem. 29 são variantes `-rtl`, que o português não usa.

**Mudança (pedido do usuário):** `icons/papirus-aliases` liga 13 desses nomes ao ícone mais próximo do Papirus:
- as 11 baterias "na tomada" usam a bateria "carregando" (a de 100, "carregada");
- o CD usa o CD de áudio;
- a multitarefa usa a do GNOME Settings.

`just icons-enable` cria os links e `icons-disable` os apaga. Nenhum alvo é máscara SVG, e o GTK os recolore (conferido renderizando). Agora 37 nomes vêm do Adwaita: os 29 `-rtl` e 8 sem parecido simbólico no Papirus. AGENTS.md §20.2 registra a exceção à regra do mesmo desenho.

### 2026-12-15: aliases do Papirus removidos

**Pedido do usuário:** os aliases do Papirus (entrada de 2026-12-14) não funcionavam e saíram.
- `icons/papirus-aliases` foi apagado, e o `just icons-enable` não cria mais esses links.
- O `icons-disable` (chamado pelo `uninstall` e antes de cada `icons-enable`) ainda apaga, em `~/.local/share/icons/Cosmic/scalable/actions/`, todo link que aponta para um tema Papirus, para limpar o que a versão anterior deixou.
- Continua a herança `Cosmic` → `Pop` → `Papirus` nas cópias do `index.theme`.
- `tests/install.sh`: os testes dos aliases deram lugar a um que confere a limpeza de um link antigo. AGENTS.md §20.2 e o README foram atualizados.

### 2026-12-15: pontos de atenção da análise

- **Lentidão do `icons-enable`**: resolvida com a remoção dos aliases do Papirus (entrada anterior). Era o laço deles que rodava um `find -L` por Cosmic, Pop e Papirus a cada alias (~1,4s cada).
- **Flatpak sem desfoque**: o Flatpak passa `GDK_WAYLAND_DISABLE` ao sandbox, mas descarta `GIO_EXTRA_MODULES`. Sem `just flatpak-enable`, um app em Flatpak com GTK 4.23.3+ não desfoca. Registrado no README (*Limits*) e no AGENTS.md §4.3. O efeito é pequeno: sob o COSMIC, o desfoque do próprio GTK sai deslocado pela margem da sombra, e é por isso que o arquivo de sessão o desliga.
- **Paleta de reserva do GTK 4 perguntada uma vez**: mantida. Depois que a folha do módulo entra, a própria reserva responderia à pergunta, e ela só vale sem o `gtk.css` do COSMIC. Comentário no campo `Session::fallback_palette` e linha no README.
- **Um display por processo**: limitação que já existia no `BlurState`, agora registrada no README e no AGENTS.md §4.3. No Wayland, um processo GTK com dois displays é raríssimo, e a mudança exigiria um `BlurManager` por display.

### 2026-12-15: nova análise (resíduos, conflitos e GTK anterior ao 4.16)

**Varredura**: nenhum código morto (`cargo check` com `-D dead_code -D unused`), nenhum valor `${…}` sem uso, nenhum nome antigo de projeto ou de variável de ambiente fora do histórico. Na folha final, só três seletores declaram a mesma propriedade mais de uma vez, todos de propósito: `dnd tab` (estrutura da aba e depois as cores da aba ativa), `menubutton.card > button` (o card tira a borda de alto contraste do botão, como o `Container::Card`) e as camadas de `glass.css` repetidas em `sidebar.css` (o vidro também vale sem tema COSMIC).

**Anel de foco (GTK 4)**: `switch` e `checkbutton` recebiam `outline-offset: -1px` e, logo depois, `0px`. Agora o `-1px` fica só em `button:focus-visible`, sem declaração morta. O desenho não muda.

**Cabeçalho e barras laterais no GTK anterior ao 4.16**:
- Antes, o libadwaita 1.5 lia `@headerbar_border_color` = `bg_divider` (de `common/accent.css`) e desenhava linhas nas laterais do cabeçalho em vistas divididas. No GTK 4.16+ a variável `--headerbar-border-color` já era transparente (§20: sem linhas nas barras).
- A borda das barras laterais em alto contraste (`primary.divider`, `Container::ContextDrawer`) só chegava ao GTK 4.16+.
- Arquivo novo `css/gtk4/named-colors.css`, carregado no lugar do `variables.css` quando o GTK é anterior ao 4.16: `headerbar_border_color` transparente, e `sidebar_border_color` e `secondary_sidebar_border_color` iguais às variáveis.
- O GTK 3 não muda: o `adw-gtk3` não usa `headerbar_border_color`, e as bordas das barras laterais dele já são tiradas por `gtk3/sidebar.css`.
- Teste estendido: `gtk4_before_4_16_gets_no_root_variables_or_backdrop_filter` confere os mesmos valores nos dois caminhos, com e sem alto contraste.

### 2026-12-15: barra de título do GTK 3 maximizado continuava com vidro

**Problema** (captura do `system-config-printer` maximizado): o painel, a barra de menus e o conteúdo ficavam opacos (`#1B1B1B`), mas a barra de título continuava translúcida (`rgb(29–30, 28–29, …)`, variando com o fundo).

**Causa**: essa barra não é do GTK. O COSMIC oferece decoração do servidor (protocolo do KDE), e o GTK 3 a aceita em toda janela sem cabeçalho próprio (`gdk_wayland_display_prefers_ssd`). O `cosmic-comp` desenha a barra, e com a janela maximizada usa `background(frosted_windows)`, sem olhar o `frosted_maximized_apps`. O CSS do módulo não a alcança.

**Correção (decisão do usuário: forçar CSD no módulo)**: `src/toolkit/titlebar.rs` dá a essas janelas a barra que o próprio GTK cria em CSD, como no GNOME.
- O módulo assume o manipulador de `realize` do `GtkWindow`, põe um `GtkHeaderBar` igual ao do `create_titlebar` do GTK (espaçamento 0, sem subtítulo, botões da janela, classes `titlebar` e `default-decoration`, título ligado ao da janela) e chama o manipulador original. Um gancho de emissão em `show` chegava tarde, porque o GObject o chama depois do manipulador da classe, e o `show` do `GtkWindow` já realiza a janela.
- Num app em C, o GTK 3 já está carregado quando o módulo carrega. Num app Python, o GIO carrega o módulo antes do GTK (o PyGObject abre o display pelo GDK). O módulo então espera a primeira classe `GtkWindow` (`g_type_add_interface_check`), que vem antes de qualquer janela. Foram descartadas duas tentativas: o sinal `display-opened`, que dispara antes de o GTK carregar; e realizar de novo as janelas já mostradas, que tirava o estado maximizado e fazia o pixman reclamar de retângulos inválidos.
- O gancho só vale no COSMIC, no Wayland e com a folha de estilo. `COSMIC_UI_GTK_SSD=1` mantém a barra do COSMIC. Uma segunda cópia da biblioteca no mesmo processo não sobrepõe o manipulador de novo (marca no tipo `GtkWindow`).
- Conferido: janela GTK 3 de teste em Python, maximizada, com painel, barra de título, menus e conteúdo em `#1B1B1B`, sem vidro, e o título acompanhando `set_title`; `nm-connection-editor` (C) com a barra do GTK e vidro quando flutuante; `gtk3-widget-factory`, que tem cabeçalho próprio, intocado.
- Teste novo: `client_title_bars_only_on_cosmic_with_the_stylesheet`. A verificação de `catch_unwind` dos callbacks FFI inclui o arquivo novo. AGENTS.md §20.1 e README (*Limits* e variáveis) registram a decisão.

### 2026-12-15: barra do GTK 3 no XWayland e sem vidro; módulos que não foram necessários

Pedido: criar os quatro módulos sugeridos (barra no XWayland, seletor de arquivos do COSMIC, popover do GTK 3 sem seta, menu de janela na barra). Cada um foi testado antes de ser escrito, e só o primeiro precisou de código.

- **Barra de título no XWayland** (`src/toolkit/titlebar.rs`): uma janela GTK 3 num display X11 também recebe a barra do próprio GTK, já que no X11 ele só a cria com `GTK_CSD=1`. `gdk_x11_display_get_type` é opcional, para um GTK compilado sem X11, e quem define `GTK_CSD` decide sozinho. Conferido com `GDK_BACKEND=x11`: classes `csd` e `maximized`, barra de 48px.
- **Barra sem vidro** (`css/gtk3/solid.css`, novo, carregado só sem vidro): o GTK 3 pinta o fundo da janela só abaixo da barra, e o cabeçalho do projeto é transparente. Sem vidro (no XWayland, ou com `frosted_windows` desligado), a barra mostrava a área de trabalho. Agora ela pinta `@headerbar_bg_color` (`background.base`), igual ao GTK 4. Teste novo: `gtk3_title_bars_sit_on_the_window_colour_without_glass`.
- **Seletor de arquivos**: dispensado (corrigido na entrada seguinte: o `GtkFileChooserNative` do GTK 3 não usa o portal sem `GTK_USE_PORTAL=1`). O `GtkFileDialog` do GTK 4.24 e o `GtkFileChooserNative` do GTK 3.24 já chamam `org.freedesktop.portal.FileChooser` sem variável nenhuma, e o seletor aberto é o do COSMIC (`xdg-desktop-portal-cosmic`), conferido com `dbus-monitor` e captura de tela. O `GtkFileChooserDialog` do GTK 3 é um diálogo próprio que nenhuma variável desvia para o portal (`GTK_USE_PORTAL` só vale para o `Native`).
- **Popover do GTK 3 sem seta**: dispensado. Com o CSS atual, o popover já sai sem seta, com borda de 1px e o raio do tema (conferido em captura).
- **Menu de janela na barra**: dispensado. A barra criada pelo GTK chama `gdk_window_show_window_menu` no clique direito (`gtk-titlebar-right-click = menu`), que vira `xdg_toplevel.show_window_menu`, atendido pelo `cosmic-comp` (`src/wayland/handlers/xdg_shell/mod.rs`). A chamada é aceita, mas um evento sintético não traz o número de série que o compositor exige, então o menu em si só aparece com um clique real.
- `AGENTS.md` §20.1 e o `README.md` (*Limits*) atualizados: o XWayland deixou de ser exceção.

### 2026-12-15: seletor de arquivos do COSMIC no lugar do `GtkFileChooserDialog`

Pedido do usuário: que os apps GTK abram o seletor de arquivos do COSMIC também quando usam o `GtkFileChooserDialog`, a janela do próprio GTK.

**Correção da entrada anterior**: o `GtkFileChooserNative` do GTK 3.24.52 **não** chama o portal sem `GTK_USE_PORTAL=1`. A medição anterior misturou dois processos no mesmo `dbus-monitor`; refeita com um processo por vez, o GTK 3 só chama `OpenFile` com a variável, e o GTK 4 chama sempre.

**O módulo** (`src/toolkit/chooser/`, novo):
- `mod.rs`: assume o manipulador de `show` do `GtkFileChooserDialog` (`g_signal_override_class_handler`, uma vez por processo, com marca no tipo). Decide se o diálogo cabe no seletor do COSMIC: um único botão de aceite (`ACCEPT`, `OK`, `YES`, `APPLY`), os demais só de cancelar, e nada que o portal não carregue. Depois do desvio, realiza o diálogo sem mapeá-lo: o `gtk_window_present` entrega a superfície da janela ao aviso de inicialização (`gtk_window_notify_startup`) e falhava com ela nula. Pede o aceite ao diálogo como o widget dele pede (`response-requested` no GTK 3, `response.activate` no GTK 4), porque um aceite direto é barrado por `should_respond` com nada selecionado.
- `portal.rs` (GTK 3): chama o portal diretamente, como o GTK faz no `gtkfilechoosernativeportal.c`. Isso inclui a janela-mãe exportada (`wayland:` pelo `xdg_foreign`, `x11:` pelo XID), `handle_token`, `accept_label`, `modal`, `directory`, `current_name`, `current_folder`, `filters` e `current_filter`. Um filtro sem nome recebe um nome vazio enquanto é convertido, porque o `gtk_file_filter_to_gvariant` exige um. A resposta chega pelo `Response` do pedido, e o arquivo escolhido entra no diálogo escondido, que o relata em cerca de 0,2s, depois de carregar a pasta. O `GTK_USE_PORTAL=1` foi descartado porque vale para o processo inteiro e levaria também a impressão ao portal, sem as abas próprias dos apps. Os callbacks assíncronos (exportação, resposta da chamada, sinal, espera) contam referências no pedido, que só é liberado depois do último.
- `native.rs` (GTK 4): um `GtkFileChooserNative` com as mesmas opções. O diálogo interno dele é marcado para passar direto. Depois do aceite, o nativo vira o delegado do diálogo (`gtk-file-chooser-delegate`), então `gtk_file_chooser_get_file` devolve o que o portal devolveu. Corrigido durante o teste: um app que destrói o diálogo dentro da resposta fazia o módulo fechar o nativo enquanto este ainda emitia a resposta. Agora o nativo só é fechado se ainda estiver visível, e é liberado no ciclo seguinte do laço principal.
- `src/toolkit/early.rs` (novo): a espera pelo GTK 3 num app Python saiu do `titlebar.rs` e agora serve aos dois módulos. A primeira classe `GtkWindow` instala as barras de título, e a primeira `GtkFileChooserDialog` instala o seletor. O tipo é procurado pelo nome, sem registrar nada no meio da preparação de uma classe. `lib.rs` troca `give_client_title_bars` por `adapt_gtk`.
- Mantêm a janela do GTK (com o motivo no log de depuração): widget extra ou de pré-visualização, botão com resposta própria, modo *criar pasta* e, no GTK 3, seleção de vários arquivos, porque o diálogo escondido guarda só o último arquivo selecionado (`gtk_tree_view_set_cursor` limpa a seleção). Também quando o portal recusa o pedido. `COSMIC_UI_GTK_NATIVE_CHOOSER=0` desliga o desvio; fora do COSMIC ele não é instalado.

**Verificação**, com um portal de teste numa sessão D-Bus separada (responde sozinho com um arquivo ou cancela) e com o portal real na sessão:
- GTK 3: abrir, salvar, pasta, cancelar, resposta por sinal, `gtk_dialog_run` duas vezes no mesmo diálogo, `gtk_window_present`, `GtkFileChooserButton` e `GtkFileChooserNative` (que, sem portal, passa pelo diálogo interno). Também o diálogo destruído com o seletor aberto (sem resposta indevida) e o portal recusando o pedido (abre a janela do GTK).
- Mantiveram a janela do GTK, como esperado: vários arquivos, widget extra, botão próprio e `COSMIC_UI_GTK_NATIVE_CHOOSER=0`.
- GTK 4: abrir, salvar, pasta, cancelar e o mesmo diálogo duas vezes. Com o portal real, o seletor do COSMIC abriu com o título, o filtro e o rótulo do diálogo, sem janela vazia.
- Testes novos: `file_choosers_go_to_cosmic_only_on_cosmic_unless_turned_off`, e os arquivos do seletor entraram no teste de `catch_unwind` dos callbacks.

### 2026-12-15: configurações da área de trabalho no XWayland

Um app GTK no XWayland (`GDK_BACKEND=x11` ou um app só X11) ignorava as configurações do COSMIC: o GDK do X11 as espera de um gerenciador XSETTINGS, que o COSMIC não roda. Medido no mesmo app, Wayland × X11: tema `adw-gtk3-dark` × `Adwaita` (GTK 4: `Default`), ícones `Cosmic` × `Adwaita`, fonte `Adwaita Sans 10.5` × `Sans 10`, cursor `Adwaita` × nenhum, botões `:minimize,maximize,close` × `menu:minimize,maximize,close`, além de colagem com o botão do meio, sons, idade dos arquivos recentes e, no GTK 4, esquema de cor, accent e contraste.

- Novo `src/toolkit/xsettings.rs`: com display X11 e no COSMIC, copia para o `GtkSettings` as chaves do GSettings que o GDK do Wayland copia (mesma tabela, mesmas propriedades), `gtk-dialogs-use-header` e `gtk-shell-shows-desktop` como o backend Wayland responde, e, no GTK 4, `color-scheme`, `contrast`, `reduced-motion` e `accent-color` do portal (`org.freedesktop.portal.Settings.ReadAll`), convertidos como o GTK 4 converte. Segue as mudanças pelo sinal `changed` de cada esquema e pelo `SettingChanged` do portal. Propriedade ausente na versão do GTK é pulada; esquema ou chave ausente no sistema também.
- Ficam de fora o módulo de entrada (`wayland` não serve no X11), as opções Xft e o serial do fontconfig, que o X11 lê de outro lugar.
- Verificação: GTK 3 e GTK 4 sob `GDK_BACKEND=x11` ficaram com todas as propriedades do `GtkSettings` iguais às do Wayland, exceto `gtk-im-module`; mudar `cursor-blink-time` no GSettings chegou aos apps abertos; no Wayland o módulo não age.

### 2026-12-15: vários arquivos no seletor do GTK 3, configurações do XWayland antes da janela

- **Vários arquivos (GTK 3)**: o diálogo que aceita vários arquivos agora também abre o seletor do COSMIC (`multiple: true` no pedido). O `select_file` do GTK 3 move o cursor a cada arquivo e limpa a seleção anterior, então o módulo seleciona os outros na própria lista do diálogo (a `GtkTreeView` em seleção múltipla, achando a coluna pelo tipo `GFile`, sem depender do número privado dela) depois que o diálogo relata o primeiro. Só um diálogo de várias **pastas** fica com a janela do GTK. Testado com um portal falso: três arquivos, três arquivos com um filtro que escondia dois deles, um só arquivo e cancelar; os casos de um arquivo, pasta, widget extra e botão próprio continuaram iguais.
- **XWayland antes da primeira janela**: as configurações entravam quando a sessão do módulo começava, com a primeira janela já aberta, que então trocava de tema. Agora entram na primeira volta do laço principal depois que o GDK abre o display (`display-opened`, prioridade alta). A primeira tentativa, aplicar na hora, travava o processo: o GTK carrega o módulo enquanto cria o próprio `GtkSettings`, e pedi-lo ali o criava de novo por dentro. No `gtk3-widget-factory`, as configurações chegam antes de a sessão do módulo começar; em Python, já estão no `GtkSettings` na primeira volta do laço, sem janela.
- **Botões da janela segundo o COSMIC**: conferido que não precisa de módulo. O `cosmic-settings-daemon` traduz `show_minimize`/`show_maximize` do `CosmicTk` para o `button-layout` do GSettings, que o GTK lê no Wayland e o módulo do XWayland repassa.

### 2026-12-15: anel de foco fechado em campos ligados

Print do usuário: dois campos ligados (`.linked`), o da direita em foco, com a borda `accent` aberta do lado esquerdo. O tema base (adw-gtk3 e libadwaita) tira a borda do campo que não é o primeiro (medido: esquerda 0, direita 2px, no GTK 3, no GTK 4 e com libadwaita), então a linha entre os dois é a borda do primeiro, na cor de repouso. O tema só cobre o foco no primeiro campo (`entry:focus + entry`), e o CSS não alcança o irmão anterior.

- `css/gtk3/entry.css` e `css/gtk4/entry.css`: o campo depois do primeiro, em hover, foco ou erro, cobre esse lado com uma sombra de 2px na cor da própria borda (`accent`, ou `destructive` com erro), à esquerda, à direita em RTL ou em cima nos ligados verticais. Vale também para `spinbutton`.
- Conferido desenhando os campos: GTK 3 horizontal, vertical e com erro; GTK 4 com libadwaita horizontal e vertical. O anel fecha nos quatro lados.

### 2026-12-25: versão 0.3.0

- Atualizada a versão do projeto para `0.3.0` em `Cargo.toml`, `Cargo.lock`, `packaging/PKGBUILD` e `packaging/libcosmic-gtk.spec` para a publicação da tag/release `v0.3.0` (que consolida a renomeação para `libcosmic-gtk`, o suporte a XWayland, seletor de arquivos do COSMIC, barras de título CSD no GTK 3, correções de FFI e estilização de seleções em barras laterais `GtkTreeView`).

