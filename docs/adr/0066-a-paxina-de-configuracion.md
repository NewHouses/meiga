# ADR 0066 · A páxina de configuración

- **Estado:** Aceptado; concretado polos [ADR 0067](0067-o-tema-claro-e-o-modo.md), [ADR 0068](0068-o-anel-das-tabs-que-traballan.md), [ADR 0069](0069-as-tabs-en-vertical.md), [ADR 0070](0070-as-favoritas-do-explorador.md) e [ADR 0072](0072-o-idioma.md)
- **Data:** 2026-12-31
- **Relacionados:** [ADR 0010](0010-texto-con-directwrite.md), [ADR 0021](0021-os-menus-e-o-menu-da-tab.md), [ADR 0022](0022-os-perfis-e-a-configuracion.md), [ADR 0023](0023-os-atallos-de-teclado.md), [ADR 0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md), [ADR 0038](0038-o-panel-do-explorador.md), [ADR 0049](0049-o-gardado-da-sesion.md), [ADR 0054](0054-os-temas-e-a-aparencia.md), [ADR 0055](0055-a-configuracion-completa.md)

Pedíchelo ti, o 2026-12-31: un botón cunha roda dentada que leve ás opcións de meiga, e escoller nelas o tema. O que está marcado coma «decidido contigo» respondíchelo nun formulario dese día; o resto é da sesión.

## Contexto

- **Para cambiar algo de meiga había que escribir en `config.toml`.** O arquivo ten todo: o aspecto, o que fan os terminais, os atallos, os perfís e os temas propios ([ADR 0055](0055-a-configuracion-completa.md)). Pero hai que saber como se chama cada opción e que valores ten, e gardar e voltar á xanela para ver o cambio. Escoller un tema así é ir probando nomes.
- **meiga nunca escribira nel.** Só o crea, cun exemplo comentado, se non está (ADR 0055, decisión 6). O arquivo é teu: ten os teus comentarios, a túa orde e as túas liñas en branco.
- **O Windows Terminal ten unha páxina de configuración, e ao gardar perde os comentarios:** escribe o arquivo enteiro outra vez, coa súa orde ([microsoft/terminal#9167](https://github.com/microsoft/terminal/issues/9167)).
- **O *crate* `toml`, que meiga xa usa para ler o arquivo, di onde está cada clave e cada valor.** Non sabe cambiar un arquivo conservando o resto; iso faino outro, `toml_edit`.
- **Un menú de meiga que non cabía na xanela cortábase por abaixo** ([ADR 0021](0021-os-menus-e-o-menu-da-tab.md)). Unha lista de fontes pode ter decenas.

## Decisión

1. **Unha roda na barra, e Ctrl+coma** (decidido contigo). A roda vai á dereita, antes de Minimizar. As dúas abren a páxina e péchana; Esc tamén a pecha. É unha acción nova, `settings`, que se pode cambiar coma as outras; no Windows Terminal, Ctrl+coma tamén abre a configuración. O ancho mínimo da xanela pasa de 427 a 459 píxeles ao 100 % ([ADR 0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 9).
2. **Enriba da área do terminal, coma o panel do explorador** (decidido contigo), pero cóbrea toda. Mentres está aberta:
   - As teclas, e o rato debaixo da barra, son para ela. O programa segue correndo, pero non recibe nada.
   - A barra funciona coma sempre. O que leva a unha tab pecha a páxina: abrir, mostrar, duplicar, renomear ou reiniciar unha, ou poñerlle nome a un grupo.
   - Abrir o explorador tamén a pecha. Ao revés, co explorador aberto, un clic na roda só pecha o panel, coma calquera clic fóra del ([ADR 0038](0038-o-panel-do-explorador.md), decisión 8), e Ctrl+coma non fai nada.
   - Segue aberta se a xanela perde o foco ou cambia de tamaño ou de escala.
3. **Tres seccións** (decidido contigo), nunha columna á esquerda: o aspecto (*Appearance*), o terminal (*Terminal*) e os atallos (*Shortcuts*). Teñen todas as opcións do arquivo, agás os perfís propios, os temas propios e os cartafoles que salta a busca do explorador. Para eses está «Open config.toml», debaixo das seccións. En inglés, coma os menús.
4. **Cada cambio vale no momento, e gárdase** (decidido contigo). Non hai botón de gardar nin de cancelar. Antes de cambiar algo, meiga le o arquivo outra vez, por se cambiou mentres.
5. **Só cambia o valor que cambiaches** (decidido contigo: que conserve os comentarios). O resto do arquivo queda igual, byte a byte.
   - Unha opción que o arquivo non ten vai nunha liña nova, debaixo da liña do exemplo que a trae comentada; se non hai ningunha, ao final da súa táboa.
   - Escoller un valor escríbeo aínda que sexa o de por defecto, para que o arquivo diga o que escolliches. Só a fonte por defecto e os atallos de meiga quitan a súa liña.
   - meiga non se fía do que escribe: le o texto novo e compáraoo co vello. Ten que dicir o mesmo, agás a clave que cambiou. Se non, non o garda.
   - O arquivo novo ponse no sitio do vello dunha vez, coma o da sesión ([ADR 0049](0049-o-gardado-da-sesion.md)): un corte da luz non o deixa a medias.
6. **Se non se pode cambiar, a páxina di por que, e todo queda coma estaba.** Pasa se o arquivo é só de lectura, se outro programa o ten aberto ou se non é TOML; nese caso di a liña e a columna.
7. **Os atallos cámbianse premendo as teclas** (decidido contigo). Un clic nun atallo, ou no seu +, agarda polas teclas; Esc cancela, e × quítao. «Reset» devolve os de meiga.
   - Se as teclas eran doutra acción, pasan a esta, e a páxina di cal era.
   - Só valen teclas que un programa non precisa: con Ctrl ou Alt, as de función, Menú, e as de moverse, Insert e Supr con Maiús. No arquivo valen todas: quen escribe `"a" = "new_tab"` sabe o que fai, e eiquí sería un erro ao premer.
8. **Tamén co teclado.** Tab vai dun control ao seguinte, as frechas móvense e cambian os números e o tema, e Intro ou Espazo escollen. O contorno do foco só se ve despois de premer unha tecla.
9. **Os menús que non caben desprázanse,** todos: coa roda, ou coas frechas ata o elemento que resaltan. Unha marca á dereita di que parte se ve. Isto cambia a decisión 1 do [ADR 0021](0021-os-menus-e-o-menu-da-tab.md).
10. **A lista de fontes** ten as de ancho fixo que hai instaladas. meiga búscaas cando se abre a lista e cando cambia a familia, e non con cada cambio: custa uns 100 ms a primeira vez e 20 ms as seguintes.

Isto cambia tres cousas doutros ADR: que meiga non escribe en `config.toml` ([ADR 0055](0055-a-configuracion-completa.md), decisión 6, e [ADR 0054](0054-os-temas-e-a-aparencia.md), decisión 10); que un tema só se escolle no arquivo (ADR 0054, decisión 10); e que un menú alto se corta (ADR 0021, decisión 1). E engade unha acción ás do [ADR 0023](0023-os-atallos-de-teclado.md) e un botón á barra do ADR 0027.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Unha xanela de configuración á parte | meiga ten unha xanela por proceso, e habería que facer outra coa súa barra, o seu foco e a súa escala. |
| Unha tab de configuración, coma o Windows Terminal | O modelo das tabs, a sesión gardada, os grupos e os menús dan por feito que unha tab ten un programa. |
| Un menú con todas as opcións | Non hai sitio para explicar cada unha, nin para ver os temas ou premer un atallo. |
| Escribir o arquivo enteiro outra vez, coma o Windows Terminal | Pérdense os comentarios e a orde. |
| Os cambios da páxina, noutro arquivo que vai despois de `config.toml` | Unha opción estaría en dous sitios, e cambiala en `config.toml` non faría nada se a páxina xa a cambiara. |
| `toml_edit` | É outra dependencia, con outro modelo do arquivo enteiro. Para cambiar un valor abonda con saber onde está, que xa o di o `toml` que usa meiga. |
| Botóns de gardar e de cancelar | Decidido contigo: así un tema vese ao escollelo. |
| Que un acorde só valla se é libre | Habería que buscar primeiro que acción o ten, e quitarllo. |

## Consecuencias

**Positivas:**

- As opcións cámbianse sen saber como se chaman no arquivo, e o cambio vese no momento.
- `config.toml` segue sendo teu: vale editalo a man e coa páxina, e os comentarios quedan.
- Non hai dependencias novas, e pechada a páxina non fai nada.
- `check-settings.ps1` comproba na CI a páxina enteira na xanela de verdade: co rato, coas teclas, o que se escribe no arquivo e cando non se pode escribir.

**Negativas e riscos:**

- A barra ten 32 píxeles menos para as tabs, e a xanela máis estreita é 32 píxeles máis ancha.
- Os perfís propios, os temas propios e os cartafoles que salta a busca seguen só no arquivo.
- Un arquivo escrito dun xeito moi raro pode non ter sitio para un cambio. A páxina dío, e hai que facelo a man.
- Se outro programa ten o arquivo aberto e o garda despois ca meiga, pérdese o cambio da páxina, coma entre dous editores.
- As opcións que só valen para as tabs novas, coma a integración coa shell, non cambian as que xa corren. A páxina dío debaixo de cada unha.

## Referencias

- Windows Terminal: [a páxina quita os comentarios de `settings.json`](https://github.com/microsoft/terminal/issues/9167) e [os atallos por defecto](https://learn.microsoft.com/windows/terminal/customize-settings/actions).
- [`toml::Spanned`](https://docs.rs/toml/1.2.3/toml/struct.Spanned.html), que di onde está cada clave e cada valor, e [`toml_edit`](https://docs.rs/toml_edit).
- Microsoft Learn: [`IDWriteFontFace1::IsMonospacedFont`](https://learn.microsoft.com/windows/win32/api/dwrite_1/nf-dwrite_1-idwritefontface1-ismonospacedfont).
- Tecnoloxías: [Cambiar un arquivo TOML sen perder o que ten](../tecnoloxias.md#100-cambiar-un-arquivo-toml-sen-perder-o-que-ten).
- Código › meiga-core: [`config/edit.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcconfigeditrs), [`settings.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcsettingsrs) e [`ui/settings.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcuisettingsrs).
- Código › meiga: [`settings.rs`](../codigo/meiga.md#cratesmeigasrcsettingsrs).
