# ADR 0069 · As tabs en vertical

- **Estado:** Aceptado
- **Data:** 2027-01-01
- **Relacionados:** [ADR 0020](0020-a-barra-de-tabs.md), [ADR 0025](0025-moitas-tabs-e-os-indicadores.md), [ADR 0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md), [ADR 0045](0045-a-visualizacion-dos-grupos.md), [ADR 0047](0047-o-arrastre-das-tabs.md), [ADR 0048](0048-o-arrastre-cos-grupos.md), [ADR 0055](0055-a-configuracion-completa.md), [ADR 0060](0060-o-desprazamento-eficiente.md), [ADR 0066](0066-a-paxina-de-configuracion.md), [ADR 0068](0068-o-anel-das-tabs-que-traballan.md)

Pedíchelo ti, o 2026-12-31: «quero que se poda elexir que as tabs esten en modo horizontal comoa gora ou en modo vertical como en warp». O que pon «decidido contigo» respondíchelo nun formulario dese mesmo día. O resto é da sesión.

## Contexto

- **Na barra, cantas máis tabs hai, menos se le de cada unha.** Nunha xanela de 1079 píxeles de ancho, ao 100 %, caben sete, e vense unhas nove letras de cada título. Nunha columna de 200 píxeles, na mesma xanela, que mide 600 de alto, caben dezasete, con 22 letras.
- **A barra é tamén a barra de título** ([ADR 0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md)). Nela están os botóns da xanela e o sitio desde onde se arrastra.
- **Así o fan outros:**
  - Warp pon as tabs nunha columna á esquerda, que se estreita ou se ensancha arrastrando o seu bordo. As filas poden ter unha liña ou varias. Enriba queda unha cabeceira, sen tabs.
  - Chrome tamén pode pór a columna á esquerda. Mide 240 píxeles por defecto, de 126 a 400, e pódese pregar ata deixar só as iconas.
  - O Windows Terminal non as ten. Están pedidas desde 2019.
- **Ao desprazarse, o terminal move filas enteiras da xanela** ([ADR 0060](0060-o-desprazamento-eficiente.md)). Unha columna ao seu lado está nesas mesmas filas.

## Decisión

1. **`layout`, en `[tabs]`: `"horizontal"`, por defecto, ou `"vertical"`** (decidido contigo). Tamén se escolle na páxina de configuración, nunha sección nova, *Tabs*. Vale no momento, sen pechar nada.
2. **A barra de arriba queda, coa mesma altura, e segue sendo a barra de título** (decidido contigo). Á esquerda están o explorador, o + e o ▾; á dereita, o botón do modo, a roda dentada e os da xanela. No sitio das tabs vai o título da que se mostra, e desde el arrástrase a xanela.
3. **As tabs van nunha columna á esquerda** (decidido contigo), da cor da barra, desde ela ata o fondo da xanela. O terminal, o explorador e a páxina de configuración empezan onde remata a columna.
4. **O ancho cámbiase arrastrando o bordo dereito da columna** (decidido contigo). Son 200 píxeles ao 100 %, e pode ir de 120 a 480.
   - O bordo son os últimos 6 píxeles da columna. Non se ve: nótase porque o punteiro cambia a ↔.
   - Mentres o arrastras, o terminal vai detrás. Ao soltalo, o ancho gárdase en `config.toml`, en `width`. Con Esc volta o de antes.
   - Na páxina de configuración cámbiase cun número, de 20 en 20 píxeles. A páxina empeza onde remata a columna, pero non se move mentres o punteiro segue enriba dese número: así, os seus botóns quedan debaixo del, e pódense premer varias veces seguidas. Mentres, se a columna medra, tapa a beira da páxina.
   - Se a xanela é estreita, a columna tamén, ata 120, para deixarlle 200 píxeles ao terminal. O ancho que pediches non se perde. O ancho mínimo da xanela non cambia.
5. **Cada tab é unha fila dunha liña ou de dúas** (decidido contigo): só o título ou, con `folders = true`, tamén o cartafol debaixo, máis apagado. As filas miden 28 ou 44 píxeles, con 4 entre elas. O cartafol escríbese con `~`, e se non cabe córtase polo principio: `…\src\meiga`. Se meiga non a sabe, o título vai no medio.
6. **Os grupos son coma na barra** (decidido contigo). A etiqueta ten unha fila para ela soa. As tabs van debaixo, 10 píxeles máis adentro, coa liña do grupo á súa esquerda. A tab que se mostra non leva arredor o trazo do grupo, porque eiquí non corta a liña.
7. **Todo o da barra vai tamén na columna** (decidido contigo): arrastrar, renomear, pechar, os menús, os atallos, os avisos e o anel. O que na barra é á esquerda ou á dereita, na columna é arriba ou abaixo. Por iso, no menú dunha tab, «Close tabs to the right» pasa a ser «Close tabs below».
8. **Ás tabs que non caben chégase con dous botóns,** un arriba e outro abaixo, ou coa roda. Cada paso da roda move tantas tabs como liñas ten posto Windows, tres por defecto, e só se o punteiro está na columna. A roda horizontal non fai nada.
9. **A columna é a mesma `Layout` da barra, con outra orientación.** As dúas comparten as contas, o debuxo e o rato.
10. **Só se debuxa o que cambia.** Se se moven as tabs, só a columna; se cambia un título ou un cartafol, só o seu sitio. Pero cada vez que o terminal se despraza, debúxase tamén a columna, porque está nas filas que se moven.

Coas tabs en vertical, isto cambia catro ADR:

- as medidas das tabs, os botóns para chegar ás que non caben e a roda ([ADR 0025](0025-moitas-tabs-e-os-indicadores.md), decisións 1, 2 e 3);
- sen o foco, apágase tamén o título da barra ([ADR 0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 8);
- a liña do grupo vai á esquerda, sen cortes nin trazo ([ADR 0045](0045-a-visualizacion-dos-grupos.md), decisión 5);
- a tab que se arrastra só se move en vertical ([ADR 0047](0047-o-arrastre-das-tabs.md), decisión 6).

E hai dúas cousas que cambian sempre, tamén en horizontal: a páxina de configuración ten catro seccións, e non tres ([ADR 0066](0066-a-paxina-de-configuracion.md), decisión 3), e a fila do anel está en *Tabs*, e non en *Terminal* ([ADR 0068](0068-o-anel-das-tabs-que-traballan.md), decisión 5).

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Quitar a barra de arriba | É a barra de título. Habería que buscarlles outro sitio aos botóns da xanela, e outro desde onde arrastrala. |
| Gardar o ancho en `session.toml` | Se hai varias meigas abertas, só unha garda a sesión; con `session = false`, ningunha. |
| Gardar o ancho mentres se arrastra | Escribiría o ficheiro moitas veces por segundo. |
| Mover a páxina de configuración co primeiro clic no seu número | Os botóns − e + marcharían de debaixo do punteiro: o segundo clic no + caería no número, e para cada un habería que buscar o botón. |
| Pregar a columna ata deixar só as iconas, coma Chrome | As tabs de meiga non teñen iconas. |
| Sempre unha liña, ou sempre dúas | Pediches que se puidese elixir. |
| `lines = 1` ou `lines = 2`, en vez de `folders` | `folders` di o que se ve. |
| Outro módulo para a columna | Habería dous arrastres, dous desprazamentos e dous sitios onde arranxar cada fallo. |
| Un bordo metade na columna e metade no terminal | Taparía parte da primeira columna do terminal, onde se empeza a seleccionar. |
| A tab que se mostra, unida ao terminal | O fondo do terminal é un degradado, e a tab ten unha soa cor: veríase onde se xuntan. |
| Un debuxo aparte para a columna, que non se mova co terminal | Precisa máis memoria e outro camiño ata a pantalla, para aforrar moi pouco: nas consecuencias está a medida. |

## Consecuencias

**Positivas:**

- Vense máis tabs á vez, e lese máis do título de cada unha.
- Co mesmo código, todo o que se lle engada á barra valerá tamén na columna.
- En horizontal, a barra queda coma estaba.
- Sen dependencias, DLL nin fíos novos.
- `check-verticaltabs.ps1` comproba na CI, na xanela de verdade, a columna, o seu bordo, o arrastre das tabs, os cartafoles, a roda e o cambio de orientación.

**Negativas e riscos:**

- O terminal é máis estreito: cunha columna de 200 píxeles ten 22 columnas menos, coa fonte por defecto ao 100 %.
- Cada desprazamento do terminal custa algo máis. Nunha xanela de 1904 × 1015 píxeles ao 100 %, con nove tabs, compoñer o fotograma leva 0,49 ms, e coas tabs na barra, 0,31. Con 30 liñas novas por segundo, é arredor do 0,5 % dun núcleo. Á pantalla vai o mesmo.
- Mentres se arrastra o bordo, o terminal cambia de ancho moitas veces, e cada vez os programas debúxanse de novo.
- O título da tab que se mostra vese dúas veces, na barra e na columna.
- A columna non se pode pregar nin pasar á dereita.

## Referencias

- Warp: [as tabs en vertical](https://docs.warp.dev/terminal/windows/vertical-tabs/).
- Chromium 159.0.8154.59: [os anchos da columna](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/vertical_tab_strip_state.h#L10-L21) e [o do seu bordo](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/frame/vertical_tab_strip_region_view.cc#L88).
- Windows Terminal: [as tabs en vertical, pedidas en 2019](https://github.com/microsoft/terminal/issues/835).
- Código › meiga-core: [`ui/tabbar.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcuitabbarrs), [`config.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcconfigrs) e [`settings.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcsettingsrs).
- Código › meiga: [`tabbar.rs`](../codigo/meiga.md#cratesmeigasrctabbarrs) e [`tabs.rs`](../codigo/meiga.md#cratesmeigasrctabsrs).
