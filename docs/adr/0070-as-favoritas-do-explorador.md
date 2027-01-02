# ADR 0070 · Un terminal nun cartafol co rato, e as favoritas

- **Estado:** Aceptado
- **Data:** 2027-01-02
- **Relacionados:** [ADR 0021](0021-os-menus-e-o-menu-da-tab.md), [ADR 0022](0022-os-perfis-e-a-configuracion.md), [ADR 0038](0038-o-panel-do-explorador.md), [ADR 0041](0041-as-accions-do-explorador.md), [ADR 0042](0042-as-rutas-de-wsl.md), [ADR 0055](0055-a-configuracion-completa.md), [ADR 0066](0066-a-paxina-de-configuracion.md), [ADR 0069](0069-as-tabs-en-vertical.md)

Pedíchelo ti, o 2027-01-02: «O acceso a arbore de cartafois tinha como intencion poder cambiar premer e que se abra unha terminal direcitamente na ruta que elixas e que se poidan definir rutas favoritas de acceso rapido». O que pon «decidido contigo» respondíchelo nun formulario dese mesmo día. O que pon «contado antes» díxencho alí mesmo, antes de empezar. O resto é da sesión.

## Contexto

- **Co rato non se podía abrir un terminal nun cartafol.** No panel, un clic selecciona e un dobre clic entra ([ADR 0038](0038-o-panel-do-explorador.md), decisión 4). Abrir unha tab alí só o facía Ctrl+Intro ([ADR 0041](0041-as-accions-do-explorador.md), decisión 8), e ningún sitio do panel o dicía.
- **Para chegar a un cartafol de sempre había que percorrer o camiño cada vez.** O panel abre no cartafol da tab. A única maneira de ter un á man era facerlle un perfil co seu `directory`.
- **meiga xa cambia `config.toml` sen tocar o resto** ([ADR 0066](0066-a-paxina-de-configuracion.md), decisión 5), pero só claves enteiras. Nunha lista de varias liñas perderíanse os comentarios.
- **Así o fan outros:**
  - O Explorador de Windows ten *Quick access*: os cartafoles que ancoras están sempre á vista.
  - VS Code ten «Open in Integrated Terminal» no menú dun cartafol, e non ten favoritas.
  - Warp ten unha árbore de cartafoles, pero o menú dun cartafol non abre un terminal nel.
  - En Edge e en Chrome, Ctrl+D garda a páxina nas favoritas, e unha estrela chea di que xa o está.

## Decisión

1. **Un clic selecciona e un dobre clic entra, coma ata agora. O terminal ábreo un botón, `>_`** (decidido contigo). Está á dereita na fila de debaixo do punteiro, na seleccionada e na cabeceira, onde vale para o cartafol que se mostra. Fai o mesmo ca Ctrl+Intro: unha tab nova, co perfil da do panel e xusto despois dela.
2. **As favoritas están arriba do panel e no menú ▾** (decidido contigo). No panel van enriba da ruta: cada unha co seu nome e, máis apagado, o cartafol no que está. No menú van debaixo dos perfís, co seu cartafol á dereita.
3. **Un clic nunha favorita abre alí unha tab** (contado antes). No panel, co perfil da tab do panel; no menú, ao final e co perfil por defecto, coma calquera tab dese menú. O botón `›` da súa fila móstraa no panel.
4. **Unha estrela engade a favorita, e quítaa** (contado antes). Hai unha en cada cartafol, na cabeceira e en cada favorita. Está chea se o cartafol xa o é, e entón vese sempre. Con teclas é Ctrl+D, no cartafol onde Ctrl+Intro abriría unha tab, e Ctrl+Maiús+D, no que mostra o panel. Mantelas premidas cámbiaa unha soa vez.
5. **Gárdanse en `config.toml`, en `favorites`, na táboa `[explorer]`** (contado antes). Tamén se poden escribir á man.
   - Son rutas enteiras de Windows, e poden empezar por `~` ou por unha variábel, `%NOME%`. Unha que non o é queda fóra co seu problema, coa liña e a columna. Unha coa variábel que falta neste equipo queda fóra sen dicilo: o mesmo arquivo pode ir a varios, coma cos perfís sen a súa shell.
   - Cada cartafol está unha vez, no seu primeiro sitio. Windows non distingue maiúsculas; Linux si, nos cartafoles de WSL. `\\wsl$` e `\\wsl.localhost` son o mesmo servidor.
   - As que engade a estrela van ao final. Ao quitar unha, vaise de todos os sitios onde estea, escrita coma estea.
6. **Só cambia ese elemento da lista.** Un novo vai nunha liña de seu se o último a ten. Un que se quita leva a súa, pero deixa o comentario. Se non se pode cambiar o arquivo, a nota do panel di por que, e queda todo coma estaba.
7. **As favoritas ocupan como moito un terzo do panel.** Ás outras chégase coa roda ou coas frechas. O filtro non as filtra: as letras son para o cartafol.
8. **A estrela que premes non marcha de debaixo do punteiro.** Cunha favorita máis, todo baixa unha fila. Por iso a lista agarda a que o punteiro saia da estrela, ou a que premas unha tecla. A estrela si cambia no momento, e outro clic desfai o primeiro. É a idea do número da páxina de configuración ([ADR 0069](0069-as-tabs-en-vertical.md), decisión 4). Tamén agarda se o arquivo cambiou mentres a xanela non tiña o foco: o clic que llo devolve fai o que había debaixo del.
9. **Coas frechas tamén se chega ás favoritas:** ↑ desde a primeira entrada, e ↓ volta. Alí, Intro leva a shell a ese cartafol, Ctrl+Intro abre unha tab e → móstrao no panel, coma en calquera outro.
10. **Un botón fai o seu cando o soltas, e só se o soltas nel,** coma os da barra. Vale o cartafol que tiña ao premelo, aínda que mentres cheguen outras entradas.
11. **Cada botón di o que fai e con que teclas** nunha descrición emerxente, despois da pausa de Windows, coma as da barra. A dunha favorita di a súa ruta enteira.
12. **Non teñen botóns** os arquivos, This PC, que non é un cartafol, nin os nomes que non son UTF-16 válido, que meiga non pode escribir.

Isto cambia cinco ADR:

- o que hai no panel e o que fai nel o rato ([ADR 0038](0038-o-panel-do-explorador.md), decisións 1, 2 e 4);
- Ctrl+Intro xa non é a única maneira de abrir unha tab nun cartafol ([ADR 0041](0041-as-accions-do-explorador.md), decisión 8);
- o menú dos perfís ten tamén as favoritas ([ADR 0022](0022-os-perfis-e-a-configuracion.md), decisión 6), e un elemento dun menú pode levar á dereita un texto que non é un atallo ([ADR 0021](0021-os-menus-e-o-menu-da-tab.md));
- meiga tamén cambia un elemento dunha lista, e non só unha clave ([ADR 0066](0066-a-paxina-de-configuracion.md), decisión 5).

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Que un clic nun cartafol abra xa o terminal, ou que entre nel | Decidido contigo: un clic selecciona. |
| As favoritas só no panel, ou só no ▾ | Decidido contigo: nos dous. |
| Un menú co botón dereito, coma en VS Code | Hai que abrilo para saber que está. O botón vese ao pasar por riba. |
| Unha árbore que se desprega | O panel mostra un só cartafol, e o filtro xa busca nos de dentro. Sería outro modelo para chegar ao mesmo sitio. |
| Que un clic nunha favorita a mostre no panel | O que pediches é abrir o terminal. Para vela está `›`. |
| Gardar as favoritas en `session.toml` | Se hai varias meigas abertas, só unha garda a sesión. E non se poderían escribir á man nin levar a outro equipo. |
| Escribir a lista enteira cada vez | Perderíanse os comentarios, e tamén os `~` e as variábeis que escribiches. |
| Mover a lista ao premer a estrela | A estrela marcharía de debaixo do punteiro, e un segundo clic caería noutra fila. |
| Ver os botóns sempre, en todas as filas | Serían unha columna de debuxos iguais, e os nomes terían menos sitio. |

## Consecuencias

**Positivas:**

- Un clic abre un terminal nunha favorita, desde o panel ou desde o ▾. En calquera outro cartafol, un clic no seu botón.
- As favoritas son parte de `config.toml`: pódense ordenar á man, comentar e levar a outro equipo.
- Sen dependencias, DLL nin fíos novos. Co panel pechado non custan nada.
- `check-explorer.ps1` comproba na CI, na xanela de verdade, os botóns, as estrelas, o que queda en `config.toml`, as favoritas do panel e as do menú.

**Negativas e riscos:**

- A ruta da cabeceira ten menos sitio: nun panel de 400 píxeles ao 100 %, 43 letras, e non 51.
- Cada favorita quítalles unha fila ás entradas.
- Se o cartafol dunha favorita xa non está, a tab ábrese no do perfil, sen dicilo. meiga non o mira antes porque un da rede que non responde pararía a xanela.
- As favoritas ordénanse só no arquivo. Quitar unha e volver poñela lévaa ao final.
- Un cartafol que se chame de verdade coma unha variábel, `%TEMP%`, leríase coma a variábel.
- Se outro programa ten `config.toml` aberto e o garda despois, pérdese a estrela, coma entre dous editores.

## Referencias

- Microsoft Support: [ancorar un cartafol en *Quick access*](https://support.microsoft.com/en-us/windows/experience/fileexplorer/file-explorer-in-windows) e [os atallos de Edge](https://support.microsoft.com/en-us/edge/keyboard-shortcuts-in-microsoft-edge).
- VS Code: [abrir un terminal nun cartafol](https://code.visualstudio.com/docs/terminal/basics).
- Warp: [a súa árbore de cartafoles](https://docs.warp.dev/code/code-editor/file-tree/).
- Código › meiga-core: [`explorer/favorite.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcexplorerfavoriters), [`config/edit.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcconfigeditrs) e [`ui/explorer.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcuiexplorerrs).
- Código › meiga: [`explorer.rs`](../codigo/meiga.md#cratesmeigasrcexplorerrs), [`explorer/tools.rs`](../codigo/meiga.md#cratesmeigasrcexplorertoolsrs) e [`tabs.rs`](../codigo/meiga.md#cratesmeigasrctabsrs).
