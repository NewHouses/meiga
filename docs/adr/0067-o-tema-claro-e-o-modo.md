# ADR 0067 · O tema claro e o modo

- **Estado:** Aceptado
- **Data:** 2027-01-01
- **Relacionados:** [ADR 0023](0023-os-atallos-de-teclado.md), [ADR 0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md), [ADR 0045](0045-a-visualizacion-dos-grupos.md), [ADR 0054](0054-os-temas-e-a-aparencia.md), [ADR 0055](0055-a-configuracion-completa.md), [ADR 0058](0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), [ADR 0066](0066-a-paxina-de-configuracion.md)

Pedíchelo ti, o 2026-12-31: un botón rápido para pasar do tema escuro ao claro, e escoller o tema na páxina de configuración. O que está marcado coma «decidido contigo» respondíchelo nun formulario dese día; o resto é da sesión.

## Contexto

- **Os catro temas de meiga son escuros, e un propio claro era un erro** ([ADR 0055](0055-a-configuracion-completa.md), decisión 9). As cores da barra, dos menús e dos paneis derívanse das do terminal con mesturas pensadas para un fondo escuro ([ADR 0054](0054-os-temas-e-a-aparencia.md), decisión 3).
- **Moitos programas dan por feito que o fondo é escuro.** PowerShell escribe en branco o que tecleas, e nun fondo claro non se vería. VS Code cambia as cores do texto ata que contrastan polo menos 4,5:1 co fondo, que é o que pide a [WCAG](https://www.w3.org/TR/WCAG22/#contrast-minimum). Ghostty, kitty, WezTerm e xterm.js tamén saben, pero só se llo pides.
- **Un programa pode preguntar se o terminal é claro ou escuro, e pedir que lle avise cando cambia.** Fano cunha secuencia de Contour, `CSI ? 996 n`, e co modo 2031, que xa teñen tamén Ghostty e kitty. Copilot pregúntao ao arrancar. Se ninguén lle responde, colle o modo de Windows, aínda que o terminal teña o outro.
- **Windows ten un modo claro e outro escuro para as aplicacións,** e avisa ás xanelas cando cambia.
- **Chrome ten dúas paletas para os grupos,** unha para as barras escuras e outra para as claras. O [ADR 0045](0045-a-visualizacion-dos-grupos.md) colleu a primeira.
- **meiga xa sabe cambiar un valor de `config.toml` sen tocar o resto** ([ADR 0066](0066-a-paxina-de-configuracion.md), decisión 5). Un botón tamén o pode facer.

## Decisión

1. **Un tema claro, clareira** (decidido contigo: só un). O fondo é `#f2f8f5`; o texto, `#17312f`, e o acento, unha terracota, `#af3d28`. Das súas dezaseis cores, as que son para escribir contrastan polo menos 4,7:1 co fondo; os dous brancos son para fondos.
2. **Un tema escuro, outro claro, e un modo que di cal se ve** (decidido contigo). En `[appearance]`:
   - `mode` vale `"dark"`, que é o de por defecto, `"light"` ou `"system"`, que segue o modo das aplicacións de Windows.
   - `theme` é o tema escuro, coma ata agora: un arquivo de antes di o mesmo.
   - `light_theme` é o claro.

   A páxina de configuración ten unha fila para cada un.
3. **Un botón, ◐, á esquerda da roda** (decidido contigo), **e Ctrl+Maiús+L.** Os dous cambian do escuro ao claro e ao revés.
   - Escriben `mode` en `config.toml`, coma a páxina. Así queda para a próxima vez, e as outras xanelas de meiga cambian ao voltar a elas.
   - Se o modo é `"system"`, escriben o contrario do que se ve: meiga deixa de seguir a Windows ata que escollas outra vez «As Windows».
   - Se non se pode escribir o arquivo, o tema non cambia, e meiga di por que.
   - É unha acción nova, `switch_mode`, que se pode cambiar coma as outras. O ancho mínimo da xanela pasa de 459 a 491 píxeles ao 100 % ([ADR 0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 9).
4. **As cores da xanela dun tema claro teñen as súas propias mesturas.** A barra vai do fondo cara ao texto, e os menús e os paneis, cara ao branco. As dos temas escuros non cambian.
5. **Os grupos, nun tema claro, levan a paleta clara de Chrome,** agás o amarelo. O de Chrome, `#FFD036`, case non se distingue dunha barra clara (1,13:1), así que meiga usa o que Chrome pon nos contornos dese grupo, `#EAAB00`. O nome do grupo vai en branco ou en `#202124`, o que máis contraste coa súa cor, tamén coma Chrome.
6. **Un tema propio pode ser claro.** É claro se o fondo é máis claro ca o texto. As dezaseis cores que non di cólleas de clareira. Se está na clave que non é a súa, é un problema do arquivo, e meiga di cal é: «`x` is a light theme, which goes in `light_theme`».
7. **Nun tema claro, o texto lese sempre.** Se contrasta menos de 4,5:1 co seu fondo, meiga debúxao noutra cor do mesmo ton que si chega. Só cambia o debuxo: o terminal garda a cor que escribiu o programa. Quedan coma están:
   - o texto e o fondo que o programa escolleu xuntos, os dous con cores exactas;
   - os bloques e os separadores de Powerline, que son debuxos;
   - todo, se o programa puxo o seu propio fondo no terminal, coma fai Copilot.

   Os temas escuros non cambian.
8. **Os programas saben se o tema é claro ou escuro.** meiga responde a `CSI ? 996 n`, e avisa do cambio, tamén nas tabs ocultas, a quen pediu o modo 2031. O parser `vte` ignora esa pregunta polo seu `?`; por iso o que filtra a saída antes del ([ADR 0058](0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisión 7) engádelle detrás outra que si le.

Isto cambia catro cousas doutros ADR: un tema propio claro era un problema (ADR 0055, decisión 9); meiga non seguía o modo claro de Windows (ADR 0054, decisión 7); os grupos tiñan unha soa paleta, e todos os nomes en `#202124` (ADR 0054, decisión 3, e ADR 0045, decisión 3); e a fila do tema, na páxina, son agora tres (ADR 0066, decisión 3). Tamén engade unha acción ás do [ADR 0023](0023-os-atallos-de-teclado.md) e un botón á barra do ADR 0027.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Varios temas claros | Decidido contigo: un. Para outros están os propios. |
| Unha clave con dous temas, coma `colorScheme` no Windows Terminal | Con dúas claves, un `theme` de antes segue valendo igual, e cada fila da páxina cambia a súa. |
| Seguir a Windows por defecto | Decidido contigo: escuro. Quen teña Windows en claro vería cambiar meiga ao actualizala. |
| Que o botón pase tamén por «As Windows» | Un dos tres clics non cambiaría nada na pantalla. |
| Que o botón cambie só esa xanela, sen gardalo | O arquivo diría unha cousa, e a xanela, outra. |
| A regra do texto en todos os temas, coma VS Code | Nos escuros xa se le o que escriben os programas, e cambiaría cores que hoxe están ben. |
| Unha opción para o contraste mínimo, coma Ghostty ou kitty | Sen el, un tema claro non vale para PowerShell. |
| Cambiar a cor ao ler a saída, e non ao debuxala | O terminal gardaría unha cor que ninguén escribiu, e quedaría mal ao cambiar de tema. |
| As funcións de WinRT para saber o modo de Windows | Cargan DLL que meiga non precisa. Chromium tamén o le do rexistro. |

## Consecuencias

**Positivas:**

- Un clic pasa do escuro ao claro, e queda así.
- PowerShell, e calquera programa que escriba en branco, lese no tema claro.
- Copilot e Neovim cambian as súas cores co tema de meiga. Antes, Copilot seguía o modo de Windows.
- Non hai dependencias novas, e en repouso non corre nada: meiga le o modo de Windows ao arrancar e cando Windows avisa de que cambiou.
- `check-mode.ps1` comproba na CI, na xanela de verdade, o botón, o atallo, o modo de Windows, o que saben os programas e que o texto se le.

**Negativas e riscos:**

- A barra ten outros 32 píxeles menos para as tabs, e a xanela máis estreita é 32 píxeles máis ancha.
- Nun tema claro, un programa pode verse con cores que non son exactamente as que puxo.
- Un programa que dá por feito un fondo escuro, e non pregunta, pode pintar zonas escuras na pantalla. meiga non as cambia.
- Nos temas escuros, o texto claro que un programa pon sobre un fondo claro segue custando de ler, coma ata agora.
- O bordo da xanela ponno Windows, e non cambia co tema.

## Referencias

- Contour: [Color Palette Update Notifications](https://contour-terminal.org/vt-extensions/color-palette-update-notifications/), coa pregunta 996, o modo 2031 e quen os ten.
- O contraste mínimo noutros terminais: [VS Code](https://code.visualstudio.com/docs/terminal/appearance), [Ghostty](https://ghostty.org/docs/config/reference#minimum-contrast), [kitty](https://sw.kovidgoyal.net/kitty/conf/#opt-kitty.text_fg_override_threshold) e [WezTerm](https://wezterm.org/config/lua/config/text_min_contrast_ratio.html).
- Windows Terminal: [`colorScheme` con dous esquemas](https://learn.microsoft.com/windows/terminal/customize-settings/profile-appearance).
- Chromium 159.0.8154.59: [as dúas paletas dos grupos](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/color/chrome_color_mixer.cc#L211-L323) e [a cor do nome](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L718).
- Microsoft Learn: [`WM_SETTINGCHANGE`](https://learn.microsoft.com/windows/win32/winmsg/wm-settingchange).
- Tecnoloxías: [O contraste entre dúas cores](../tecnoloxias.md#101-o-contraste-entre-dúas-cores) e [O modo claro e o escuro](../tecnoloxias.md#102-o-modo-claro-e-o-escuro).
- Código › meiga-core: [`theme.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcthemers), [`color.rs`](../codigo/meiga-core.md#cratesmeiga-coresrccolorrs) e [`term/limit.rs`](../codigo/meiga-core.md#cratesmeiga-coresrctermlimitrs).
- Código › meiga-win: [`colors.rs`](../codigo/meiga-win.md#cratesmeiga-winsrccolorsrs). Código › meiga: [`view.rs`](../codigo/meiga.md#cratesmeigasrcviewrs) e [`tabs.rs`](../codigo/meiga.md#cratesmeigasrctabsrs).
