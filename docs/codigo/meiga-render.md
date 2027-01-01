# Código › `meiga-render`

> Estado: subfase 10.1. Contén o *framebuffer*, o lenzo co que se debuxa nel e a súa presentación na xanela con GDI, e o texto: as fontes con DirectWrite, tamén as instaladas mentres meiga corre, a forma dos grafemas, as cachés de glifos, en grises e en cor, os caracteres de caixa, os bloques e os de powerline, que debuxa por si mesmo, salvo que o programa os pida á fonte, e a mestura co fondo, liso ou cunha cor por cada fila de píxeles. Na 1.6 chegaron ao texto a negra, a cursiva e a posición do subliñado e do riscado; o resto non cambiou desde a 1.3. Na 1.7 non cambiou o código: só as marcas, que agora se activan cunha opción. Desde entón tampouco: no M1, só a explicación de `windows-core`, que ten que ser a versión do crate `windows`, e na 2.1 e na 2.2, nada. Na 2.3 chegaron as rexións do lenzo (`Canvas::region`), coas súas propias coordenadas: o programa debuxa o terminal nunha delas, debaixo da barra de tabs. Desde entón, ata a 6.1, nada. Na 6.2 chegou [`Canvas::fill_rounded`](#fill_rounded), que enche un rectángulo coas esquinas redondas e suavizadas, coas súas dúas probas: a barra de tabs debuxa con el as etiquetas dos grupos e os contadores das tabs que oculta un grupo pregado. Desde entón, ata a 7.3, só cambiou un comentario: o de `FontSystem` nomea `Typeface` sen ligalo, porque é privado, e a documentación xerada non o ten. Na 8.1, os grafemas e os emoji en cor ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md)): cada cela debuxa o grafema enteiro que lle dá o terminal, e non só un carácter. [`Typeface::shape`](#a-forma-dun-grafema-shape-scripts-e-run) dálle forma con DirectWrite: o *fallback* do sistema escolle a fonte de cada anaco, cun VS16 primeiro a dos emoji, e o analizador do texto, `IDWriteTextAnalyzer`, os seus glifos e onde vai cada un. Os glifos doutra fonte que non caben na súa caixa, coma ⚠ nunha cela, redúcense ata caber ([`place`](#rasterizar-rasterize-box_size-place-e-ink)); e un grafema en dúas celas cuxa fonte ten cor, coma os emoji de Segoe UI Emoji, rasterízase nas súas cores, coas capas que dá `TranslateColorGlyphRun`, sen Direct2D ([`rasterize_colour`](#a-cor-rasterize_colour-e-paint_layers)). A caché de glifos é xenérica no píxel, coa clave de 64 bits do número do grafema ([`GlyphCache`](#glyphcache)), e [`Font`](#font-e-blending) ten dúas: a dos glifos de texto, en grises, e a dos glifos de cor, con catro bytes por píxel, que o lenzo pon sobre o que ten ([`draw_colour`](#draw_colour-e-draw_glyph)). Chegaron dezanove probas: once en `dwrite.rs`, tres en `canvas.rs`, dúas en `glyphs.rs` e tres en `text.rs`, así que o crate ten 57, e 38 ata a 7.3. Seis delas, cinco en `dwrite.rs` e unha en `canvas.rs`, desde `998c307`: `cargo mutants --in-diff`, co código de `27263d2`, deixou 88 mutantes que ningunha proba collía, moitos equivalentes, e estas collen os que cambian o que meiga debuxa ou garda ([Tecnoloxías › A cobertura e os mutantes](../tecnoloxias.md#64-a-cobertura-e-os-mutantes)). Desde ese commit, tres das de antes miran tamén máis: o centro dun emoji en cor e unha caixa máis pequena ca as súas celas, o `#` de Segoe UI Emoji, que non ten cor, e a metade do glifo que garda cada cela dun carácter ancho. Na 8.2, os caracteres de caixa, os bloques e powerline, debuxados por meiga ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md)): os 324 de U+2500–259F, U+E0B0–E0BF e U+1FB00–1FB94, todos menos U+1FB93, que Unicode non asignou, debúxaos o módulo novo, [`builtin`](#cratesmeiga-rendersrcbuiltinrs), sempre, coas formas do Windows Terminal, traducidas a Rust ([`builtin/tables.rs`](#cratesmeiga-rendersrcbuiltintablesrs)), e un rasterizador propio, na CPU: as liñas e os rectángulos, nítidos, en píxeles enteiros, coa liña fina dun sexto do ancho da cela, coma alí; os polígonos, as diagonais e os triángulos, coa área exacta de cada píxel; e os arcos e os semicírculos, con 8 × 8 mostras por píxel, cos arcos rematados rectos no bordo da cela, unha desviación do Windows Terminal. Así enchen as súas celas e xúntanse cos veciños sen ocos, e os de powerline, que Cascadia Mono non ten, vense. [`Font`](#font-e-blending) debuxa unha cela cun deles, só, desde unha caché propia, con sitio para todos, igual en todos os estilos, e mestúrao co fondo en lineal, coma o Windows Terminal (`LINEAR`), cunha táboa de tons propia; desde `d6b4173`, cada táboa, a do texto e a lineal, só se calcula se a fila ten un glifo dese tipo, e [`Shades::new`](#blending-e-shades), co gamma 1, mestura sen as potencias; e desde `dad7b58`, cada cela busca o seu glifo de texto antes de mirar se meiga debuxa o seu carácter, para que o texto se debuxe tan rápido coma antes. Chegaron trinta e unha probas: vinte e tres en [`builtin/tests.rs`](#cratesmeiga-rendersrcbuiltintestsrs), sete en `text.rs` e unha en `canvas.rs`, así que o crate ten 88, e 57 ata a 8.1. Na 8.3, os temas e a aparencia ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md)): a mestura do texto, que era sempre `BLENDING`, é de cada fonte, que a cambia con [`Font::set_blending`](#font-e-blending), e o programa dálle a todo o texto a gamma e o contraste de `[appearance]`, en `config.toml`. O fondo dun debuxo pode ter unha cor por cada fila de píxeles, coma o degradado dos temas ([`Ground`](#ground)): [`Canvas::fill_ground`](#canvas) éncheo, e [`Font::draw_on`](#font-e-blending) debuxa o texto sobre el, mesturado coa cor da súa fila, sen as táboas de tons dos pares de cores, cun [`Mixer`](#mixer-e-ink), que garda as potencias da gamma en dúas táboas, unha para cada valor dunha canle e outra para cada luz, indexada polos bits dun `f32`, e dá as cores das táboas de tons cun paso de canle como moito; a fonte garda a tinta das últimas 16 cores do seu texto, e cada tramo de celas, os píxeles do seu texto para as cores das súas filas. `Font::draw` é `draw_on` cun fondo liso. As esquinas redondeadas de [`Canvas::fill_rounded`](#fill_rounded) teñen dúas variantes: só as de arriba, para as lapelas (`fill_rounded_top`), e mesturadas co que xa ten o lenzo, para os menús e as descricións emerxentes (`fill_rounded_over`). E [`draw_glyph`](#draw_colour-e-draw_glyph) dálle a quen pinta cada píxel a súa fila, e úsaa tamén `text.rs`. Chegaron nove probas: cinco en `canvas.rs` e catro en `text.rs`, así que o crate ten 97, e 88 ata a 8.2. Unha delas, a do texto sobre filas de cores máis abaixo no lenzo, desde `633aed7`, polo que atopou `cargo mutants`; e, desde ese commit, a das esquinas sobre o lenzo mira tamén o verde do que hai debaixo, e a da mestura, máis valores sen sentido. Na 8.4, a configuración completa ([ADR 0055](../adr/0055-a-configuracion-completa.md)): [`Canvas::tint`](#canvas) leva cada píxel dun rectángulo, dentro do recorte, unha parte do camiño desde a cor que ten cara a outra, coma un veo: é o lampo da campá, que a vista do terminal de `meiga` pon un momento sobre toda a vista, cara á cor do texto, cando `bell` o pide en `config.toml`. [`Font::set_builtin_glyphs`](#font-e-blending) di se meiga debuxa ela mesma os caracteres de caixa, os bloques e os de powerline, coma desde a 8.2, ou se veñen da fonte, coma os outros, coma `font.builtinGlyphs` do Windows Terminal: o programa dálle o `builtin_glyphs` de `[appearance]`, e un valor novo baleira a caché dos glifos de texto, que `slot` mira primeiro e que pode ter os da fonte para eses caracteres. E [`FontSystem::with_new_fonts`](#fontsystem) fai o `FontSystem` coas fontes instaladas mentres meiga corre, que DirectWrite busca nese momento: con el faise a fonte do terminal cando a relectura de `config.toml` pide outra familia ou outro tamaño, ou cando a familia de antes non estaba instalada. Chegaron dúas probas, unha en `canvas.rs` e outra en `text.rs`, así que o crate ten 99, e 97 ata a 8.3. No PR #74, despois da 8.4, co Rust 1.101.0, cambiou só unha liña dunha proba de `dwrite.rs`, que pedía o seu Clippy (`then_some`); e na 8.5, nada. Na 8.6, a robustez do contorno ([ADR 0057](../adr/0057-a-robustez-do-contorno.md), decisión 7, decidido contigo): [`Canvas::opaque`](#canvas) fai opacos, con alfa 255, os píxeles dun rectángulo, dentro do recorte, sen cambiar a súa cor. meiga escribe os seus píxeles co alfa a 0, que GDI non mira, e DWM tampouco, salvo onde o seu marco entra na área cliente da xanela: alí mostra os píxeles con alfa 0 coma vidro, co marco debaixo, e os opacos coma son. En Windows 10, coa barra de título de meiga e fóra de maximizada, a xanela estende o marco de DWM tanto coma a parte de arriba do marco dunha xanela coa barra de título de Windows, para que DWM debuxe nel a liña de arriba da xanela, que doutro xeito non debuxa; e, despois de cada composición, o programa deixa negra e transparente a primeira fila do que compuxo alí, onde DWM debuxa a liña, e fai opacas as outras con `opaque`, coma o Windows Terminal ([Código › meiga › `frames.rs`](meiga.md#funcións-auxiliares)). Chegou unha proba, en `canvas.rs`, así que o crate ten 100, e 99 ata a 8.5. Na 8.7 e na 9.1, nada. Na 9.2, o desprazamento eficiente ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md)): cando o texto se despraza, as súas filas móvense no *framebuffer* sen mover os seus píxeles, e só hai que debuxar as novas. [`Surface`](#fit-e-surface) ten unha [táboa de filas](#a-táboa-de-filas-move_rows-straighten-e-max_pieces), que di en que fila da memoria está cada fila de píxeles: `move_rows` cámbiaa, e séguena o lenzo, con [`Canvas::with_rows`](#canvas), e as copias á xanela, unha por cada anaco de filas que van seguidas na memoria. [`WindowDc`](#windowdc-e-brush), o contexto de dispositivo da xanela, é agora público, e os fotogramas gárdano, en vez de pedilo e soltalo en cada un; e o seu `scroll` despraza o que a xanela xa mostra, con `ScrollDC`. As táboas de tons do texto xa non calculan ningunha potencia: cada fonte fai unha vez as da súa mestura, e gárdaas nun [`Gamma`](#blending-e-shades). [`FontSystem`](#fontsystem) garda vivas as últimas 32 caras das fontes que escolleu o *fallback*, porque DirectWrite lía outra vez as súas táboas para cada carácter (`fallback_face`). E a caché dos glifos de texto ten 8 192 *slots*, o dobre ca ata entón ([`GlyphCache`](#glyphcache)). Chegaron doce probas, seis en `gdi.rs`, tres en `canvas.rs` e tres en `dwrite.rs`, e marchou unha de `canvas.rs`, a da mestura lineal sen potencias, así que o crate ten 111, e 100 ata a 9.1. Da 9.3 ao M10, o crate non cambiou. Na 10.1, para a lista das fontes da páxina de configuración ([ADR 0066](../adr/0066-a-paxina-de-configuracion.md), decisión 10), [`FontSystem`](#fontsystem) di os nomes das familias de ancho fixo que hai instaladas (`monospaced_families`), e chegou unha proba, en `dwrite.rs`: 112.

**Responsabilidade:** o renderizado por CPU. Compón no *framebuffer* só o que cambiou e presenta na xanela só os rectángulos modificados. O texto debúxase desde tres cachés de glifos: unha en grises e outra en cor, cos glifos que DirectWrite forma e rasteriza unha soa vez, e, desde a 8.2, a dos caracteres de caixa, os bloques e os de powerline, que meiga rasteriza por si mesmo, tamén unha vez. Desde a 8.3, o texto debúxase tamén sobre un fondo cunha cor por cada fila de píxeles, coma o degradado dos temas, mesturado coa cor da súa fila. Desde a 8.4, se o programa o pide, os caracteres de caixa, os bloques e os de powerline veñen da fonte, coma os outros. Desde a 8.6, fai opacos para DWM os píxeles que o programa compón baixo o marco de DWM, en Windows 10. Desde a 9.2, move as filas do texto que se despraza sen mover os seus píxeles, e na xanela despraza o que xa mostra. Ver [Arquitectura › Fotogramas](../arquitectura.md#fotogramas-do-cambio-á-pantalla) e [Arquitectura › Texto](../arquitectura.md#texto-da-cela-aos-píxeles).

| Arquivo | Contido |
|---|---|
| [`Cargo.toml`](#cratesmeiga-rendercargotoml) | As dependencias: `meiga-core`, `windows`, `windows-core` e `windows-sys`. |
| [`src/lib.rs`](#cratesmeiga-rendersrclibrs) | A raíz do crate: os módulos e o que se publica. |
| [`src/canvas.rs`](#cratesmeiga-rendersrccanvasrs) | `Canvas`, o lenzo: debuxar en píxeles en memoria, sen saír nunca deles, enteiro, recortado ou, desde a subfase 2.3, nunha rexión coas súas propias coordenadas, e, desde a 6.2, encher rectángulos coas esquinas redondas e suavizadas; `Shades`, os tons do texto, desde a 8.2 sen potencias coa mestura lineal e, desde a 9.2, con calquera, porque as garda `Gamma`; e, desde a 8.1, os glifos en cor, sobre o que hai debaixo (`over`). Desde a 8.3, os fondos cunha cor por cada fila de píxeles (`Ground`), coma un degradado, o `Mixer`, que mestura o texto cunha cor distinta en cada fila, e as esquinas redondeadas só arriba ou mesturadas co que xa ten o lenzo. Desde a 8.4, un veo dunha cor sobre o que ten un rectángulo (`tint`), o lampo da campá. Desde a 8.6, os píxeles opacos para DWM (`opaque`), baixo o seu marco en Windows 10. Desde a 9.2, as filas do lenzo poden estar en calquera orde na memoria (`with_rows`). |
| [`src/error.rs`](#cratesmeiga-rendersrcerrorrs) | `Error`: unha chamada a GDI ou a DirectWrite que fallou, ou fontes que non están instaladas. |
| [`src/gdi.rs`](#cratesmeiga-rendersrcgdirs) | `Surface`, o *framebuffer* nunha *DIB section*, e a súa presentación con `BitBlt`. Desde a 9.2, a táboa de filas, coa que as filas do texto que se despraza cambian de sitio sen mover os seus píxeles (`move_rows`), e `WindowDc`, o contexto de dispositivo da xanela, que gardan os fotogramas, e que despraza o que a xanela xa mostra (`scroll`). |
| [`src/dwrite.rs`](#cratesmeiga-rendersrcdwriters) | `FontSystem` e `Typeface`: as fontes con DirectWrite, normais, negras e cursivas; o tamaño da cela e onde van o subliñado e o riscado (`Decorations`); e, desde a 8.1, a forma de cada grafema (`Shaped`), o seu sitio na súa caixa, reducido se é doutra fonte e non cabe, e a súa cobertura ou, nos emoji, as súas capas de cor. Desde a 8.4, tamén coas fontes instaladas mentres meiga corre (`with_new_fonts`). Desde a 9.2, coas últimas 32 caras das fontes que escolleu o *fallback*, que quedan vivas (`fallback_face`). Desde a 10.1, os nomes das fontes de ancho fixo instaladas (`monospaced_families`), para a páxina de configuración. |
| [`src/builtin.rs`](#cratesmeiga-rendersrcbuiltinrs) | Desde a 8.2: os caracteres de caixa, os bloques e os de powerline que meiga debuxa por si mesmo, coas formas do Windows Terminal, e o rasterizador que os debuxa nunha cela, na CPU: as liñas e os rectángulos nítidos, os polígonos coa área exacta de cada píxel, e os arcos e as elipses con 8 × 8 mostras por píxel. |
| [`src/builtin/tables.rs`](#cratesmeiga-rendersrcbuiltintablesrs) | Desde a 8.2: as formas de cada carácter, xeradas desde as táboas do Windows Terminal. |
| [`src/builtin/tests.rs`](#cratesmeiga-rendersrcbuiltintestsrs) | Desde a 8.2: as súas probas, a quince tamaños de cela. |
| [`src/glyphs.rs`](#cratesmeiga-rendersrcglyphsrs) | `GlyphCache`: a caché de glifos de todos os estilos, en *slots* do tamaño dunha cela; desde a 8.1, xenérica no píxel, para os glifos de texto, cun byte de cobertura, e para os de cor, con catro. Desde a 9.2, con 8 192 *slots* para os de texto, o dobre. |
| [`src/text.rs`](#cratesmeiga-rendersrctextrs) | `Font` e `FontStyle`: unha fonte, cos seus estilos e, desde a 8.1, as súas cachés, que debuxa filas de celas no lenzo, os emoji nas súas cores e, desde a 8.2, os caracteres de caixa, os bloques e os de powerline coas formas de meiga, desde a súa propia caché. Desde a 8.3, a mestura de cada fonte, que se pode cambiar, e o texto sobre un fondo cunha cor por cada fila de píxeles (`draw_on`). Desde a 8.4, os caracteres de caixa, os bloques e os de powerline, tamén coa fonte, coma os outros, se o programa o pide (`set_builtin_glyphs`). Desde a 9.2, as potencias da mestura de cada fonte, feitas unha vez (`Gamma`). |

Que son as *DIB sections* e como funcionan `BitBlt` e `GdiFlush` explícase en [Tecnoloxías › DIB sections e GDI](../tecnoloxias.md#24-dib-sections-e-gdi-o-framebuffer-e-a-súa-presentación); DirectWrite, COM e a mestura do texto, en [Tecnoloxías › DirectWrite](../tecnoloxias.md#27-directwrite-fontes-e-glifos), [COM e o crate `windows`](../tecnoloxias.md#28-com-e-o-crate-windows) e [Mesturar o texto co fondo](../tecnoloxias.md#30-mesturar-o-texto-co-fondo-gamma-e-contraste); como se debuxa cada estilo das celas, en [A paleta e os estilos das celas](../tecnoloxias.md#37-a-paleta-e-os-estilos-das-celas); desde a 8.1, por que os grafemas e os emoji en cor se debuxan así, no [ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md), e como o fan DirectWrite e outros terminais, en [Tecnoloxías › Os grafemas e os emoji en cor](../tecnoloxias.md#88-os-grafemas-e-os-emoji-en-cor); desde a 8.2, por que meiga debuxa por si mesmo os caracteres de caixa, os bloques e os de powerline, no [ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md), e como o fan o Windows Terminal e outros terminais, en [Tecnoloxías › Os caracteres de caixa debuxados por código](../tecnoloxias.md#89-os-caracteres-de-caixa-debuxados-por-código); desde a 8.3, por que meiga ten temas, un degradado e esquinas redondeadas, no [ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), e como o fan o Warp e Windows 11, e como se mestura o texto cunha cor distinta en cada fila de píxeles, en [Tecnoloxías › Os temas e a aparencia](../tecnoloxias.md#90-os-temas-e-a-aparencia); e, desde a 8.4, por que se lle poden pedir á fonte os caracteres de caixa, por que meiga busca as fontes instaladas mentres corre e por que a campá avisa cun lampo, no [ADR 0055](../adr/0055-a-configuracion-completa.md), e como o fan o Windows Terminal e xterm, en [Tecnoloxías › A configuración en vivo](../tecnoloxias.md#91-a-configuración-en-vivo); e, desde a 8.6, por que meiga fai opacos os píxeles baixo o marco de DWM en Windows 10, no [ADR 0057](../adr/0057-a-robustez-do-contorno.md), decisión 7, e como o fai o Windows Terminal, en [Tecnoloxías › A robustez do contorno](../tecnoloxias.md#93-a-robustez-do-contorno); e, desde a 9.2, por que as filas do texto que se despraza se moven sen os seus píxeles, por que os fotogramas gardan o contexto de dispositivo da xanela e por que as fontes do *fallback* quedan vivas, no [ADR 0060](../adr/0060-o-desprazamento-eficiente.md), e como desprazan o texto GDI, DXGI e outros terminais, en [Tecnoloxías › Desprazar o texto](../tecnoloxias.md#96-desprazar-o-texto).

## `crates/meiga-render/Cargo.toml`

```toml
[package]
name = "meiga-render"
description = "CPU renderer of meiga: glyph cache, compositor and presentation of the changed regions."
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
repository.workspace = true
publish.workspace = true

[dependencies]
meiga-core.workspace = true
# DirectWrite is a COM API, which windows-sys does not cover.
windows = { workspace = true, features = [
    "Win32_Foundation",
    "Win32_Globalization",
    "Win32_Graphics_DirectWrite",
] }
# The #[implement] macro, which implements a COM interface for the font
# fallback, generates code that names this crate.
windows-core.workspace = true
windows-sys = { workspace = true, features = [
    "Win32_Foundation",
    "Win32_Graphics_Gdi",
    "Win32_UI_WindowsAndMessaging",
] }

[lints]
workspace = true
```

- A estrutura é a mesma que en [`meiga-core`](meiga-core.md#cratesmeiga-corecargotoml).
- `meiga-core.workspace = true`: depende de `meiga-core`, coa ruta que define o `Cargo.toml` raíz, para usar os seus tipos: as cores, os rectángulos e as celas do texto.
- `windows`, para DirectWrite, con tres *features*: os tipos básicos (`RECT`, `E_FAIL`), a configuración rexional do usuario (`GetUserDefaultLocaleName`) e DirectWrite. Que é e por que se usa explícase en [Tecnoloxías › COM e o crate `windows`](../tecnoloxias.md#28-com-e-o-crate-windows).
- `windows-core`: o núcleo do crate `windows`, que xa chega con el. Declárase porque o código que xera a macro `#[implement]` o nomea (`::windows_core::…`), e un crate só pode nomear as súas dependencias directas. Ten que ser a mesma versión que usa `windows`: por iso Dependabot só propón os seus parches (ver [Código › .github](github.md#githubdependabotyml)).
- `windows-sys`, coa mesma versión ca en `meiga-win`, e só tres *features*: os tipos básicos (`HWND`, `RECT`, `COLORREF`), GDI e, desde a subfase 9.2, `Win32_UI_WindowsAndMessaging`, a das xanelas e as súas mensaxes, da que só usa `ScrollDC`, coa que a xanela despraza o que mostra ([`WindowDc`](#windowdc-e-brush)): `windows-sys` pona alí, coas funcións das xanelas, e non coas de GDI. Que é `windows-sys` explícase en [Tecnoloxías › windows-sys](../tecnoloxias.md#21-windows-sys-as-apis-de-windows-desde-rust).

## `crates/meiga-render/src/lib.rs`

```rust
//! CPU renderer of meiga.
//!
//! Composes in a framebuffer only what changed, and presents in the window
//! only the rectangles that changed. Text is drawn from caches of glyphs,
//! in grey and in colour, which DirectWrite shapes and rasterizes once; the
//! box drawing, block and Powerline characters, from a cache of the ones
//! that meiga draws itself, the first time, to fill their cells exactly.
//!
//! The `unsafe` code of the crate is in `gdi.rs`, which calls GDI, and in
//! `dwrite.rs`, which calls DirectWrite. Every block explains why it is
//! sound in a `// SAFETY:` comment. The other modules forbid it.

mod builtin;
mod canvas;
mod dwrite;
mod error;
mod gdi;
mod glyphs;
mod text;

pub use canvas::{Blending, Canvas, Ground, pixel};
pub use dwrite::{Decorations, FontSystem, Line};
pub use error::Error;
pub use gdi::{Fit, Surface, WindowDc};
pub use text::{BLENDING, Font, FontStyle};
```

- Os sete módulos son privados (`mod`, sen `pub`), e a raíz publica só os tipos que necesitan os demais crates: `meiga_render::Surface`, e non `meiga_render::gdi::Surface`. As cachés de glifos, `Typeface` e, desde a subfase 8.2, os caracteres que debuxa meiga non se publican: úsanse a través de [`Font`](#font-e-blending).
- **`Ground`**, desde a subfase 8.3: o que hai debaixo dun debuxo, unha cor ou unha por cada fila de píxeles ([`Ground`](#ground)). Publícase porque a vista do terminal de `meiga` debuxa sobre el o degradado do tema: as marxes, o fondo das celas e a franxa da barra de desprazamento ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)). O [`Mixer`](#mixer-e-ink), que mestura o texto con el, non se publica: úsase a través de [`Font::draw_on`](#font-e-blending).
- **`WindowDc`**, desde a subfase 9.2: o contexto de dispositivo da xanela, no que se presenta o *framebuffer*. Ata a 9.1 era privado, porque `Surface` pedíao e soltábao ela mesma en cada fotograma; agora gárdano os fotogramas de `meiga`, que llo pasan a `present` e a `mark` ([`WindowDc`](#windowdc-e-brush); [Código › meiga › `frames.rs`](meiga.md#cratesmeigasrcframesrs)).
- **`Shades`**, os tons do texto, publicábase ata a 9.1. Desde a 9.2, só se pode facer un co `Gamma` da fonte, que garda as potencias da súa mestura e non se publica ([`Blending` e `Shades`](#blending-e-shades)): por iso é só do crate, e tamén [`draw_coverage`](#draw_coverage), que recibe un. Fóra do crate non os usaba ninguén: o texto debúxase a través de [`Font`](#font-e-blending).
- **O comentario do crate**, desde a subfase 8.1, di que o texto se debuxa desde cachés de glifos, en grises e en cor, que DirectWrite forma e rasteriza unha vez ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md)); ata a 7.3, desde unha caché, que DirectWrite rasterizaba. Desde a 8.2 di tamén que os caracteres de caixa, os bloques e os de powerline se debuxan desde unha caché dos que meiga debuxa por si mesmo, rasterizados a primeira vez, para encher exactamente as súas celas ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md)). O que se publica non cambiou: a forma dos grafemas, `Shaped`, só a usa `text.rs`, e os caracteres que debuxa meiga, tamén.
- **`mod builtin;`**, desde a 8.2: os caracteres que meiga debuxa por si mesmo, coas súas formas e o seu rasterizador ([`builtin.rs`](#cratesmeiga-rendersrcbuiltinrs)).
- **Os estilos**, desde a subfase 1.6: [`FontStyle`](#fontstyle-e-face), o estilo no que se debuxa unha fila, e [`Decorations` e `Line`](#line-e-decorations), onde van o subliñado e o riscado. Úsaos a vista do terminal de `meiga`, que debuxa os estilos de cada cela ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)). `Decorations` e `Line` están en `dwrite.rs`, pero a vista recíbeos de `Font::decorations`, así que `Typeface` segue sen publicarse.
- **Onde está o `unsafe`.** Este crate chama a GDI e a DirectWrite, e iso require `unsafe`. Todo ese código está en `gdi.rs` e en `dwrite.rs`. Os outros cinco módulos levan `#![forbid(unsafe_code)]`, así que o compilador garante que o lenzo, as cachés de glifos, os caracteres que debuxa meiga e o texto, que fan as contas cos píxeles e cos *slots*, non teñen ningún bloque inseguro: se un índice estivese mal calculado, o programa pararía (*panic*) en vez de escribir fóra da memoria.

## `crates/meiga-render/src/canvas.rs`

O **lenzo** (*canvas*): unha vista sobre os píxeles do *framebuffer*, coas operacións de debuxo. É código Rust puro, sen GDI, e por iso se proba sen ningunha xanela. Desde a subfase 8.3, tamén os fondos cunha cor por cada fila de píxeles, coma o degradado dos temas, e o `Mixer`, que mestura o texto con eles ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md)). Desde a 8.4, tamén un veo dunha cor sobre o que xa hai, o lampo da campá ([ADR 0055](../adr/0055-a-configuracion-completa.md), decisión 12). Desde a 8.6, tamén os píxeles opacos para DWM, baixo o seu marco en Windows 10 ([ADR 0057](../adr/0057-a-robustez-do-contorno.md), decisión 7). Desde a 9.2, as filas dun lenzo poden estar en calquera orde na memoria, para que o texto que se despraza se mova sen mover os seus píxeles ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 1); e as táboas de tons do texto xa non calculan ningunha potencia: cada fonte garda as da súa mestura (decisión 9).

### `pixel`

```rust
pub const fn pixel(color: Rgb) -> u32 {
    (color.r as u32) << 16 | (color.g as u32) << 8 | color.b as u32
}
```

Converte unha cor no formato dos píxeles do *framebuffer*: un `u32` co vermello no byte alto, `0x00RRGGBB`. Na memoria, como os procesadores x86 gardan primeiro o byte baixo, quedan na orde azul, verde, vermello e un byte sen usar: o formato **BGRA** de 32 bits que entende GDI. É distinto de `COLORREF`, que garda as cores ao revés (`0x00BBGGRR`, ver [`colorref`](#colorref-e-with_room)).

O byte sen usar é o da opacidade, o alfa: `pixel` déixao a 0, e GDI non o mira. Desde a subfase 8.6, DWM si o mira onde a xanela estende o seu marco dentro da área cliente, coma a de meiga en Windows 10: alí, un píxel con alfa 0 vese coma vidro, co marco debaixo, e [`opaque`](#canvas) pono a 255.

### `over`

```rust
pub(crate) const fn over(top: u32, below: u32) -> u32 {
    let through = 255 - (top >> 24);
    let mut out = 0;
    let mut shift = 0;
    while shift < 32 {
        let (high, low) = ((top >> shift) & 0xff, (below >> shift) & 0xff);
        // A premultiplied channel is at most the opacity, so the sum is at
        // most 255, but for the rounding.
        let channel = high + (low * through + 127) / 255;
        out |= if channel > 255 { 255 } else { channel } << shift;
        shift += 8;
    }
    out
}
```

Desde a subfase 8.1. **Unha cor sobre outra**, coma di o comentario: `top`, un píxel cunha cor e a súa opacidade, sobre `below`, outro: o que se ve dos dous. Os glifos en cor gardan os seus píxeles así, `0xAARRGGBB`, coa opacidade no byte alto e cada canle xa multiplicada por ela (**premultiplicada**): un vermello puro á metade é `0x80800000`, e non `0x80FF0000` ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md)).

- **A conta** é a da operación *over* de Porter e Duff con cores premultiplicadas: en cada canle, a de enriba máis a de debaixo pola parte que deixa pasar a de enriba, `through`, 255 menos a súa opacidade, en 255 partes e redondeada (`+ 127`). O byte alto é unha canle máis: a opacidade dos dous xuntos. Dúas capas á metade dan tres cuartos.
- **Sen saír dun byte.** Unha canle premultiplicada é como moito a súa opacidade, así que a suma non pasa de 255, salvo polo redondeo, coma di o comentario: o `if` déixaa en 255. `while` percorre as catro canles, de 8 en 8 bits, desde a do azul.
- **Sobre o *framebuffer*.** Os seus píxeles levan o byte alto a 0 ([`pixel`](#pixel)), así que a opacidade do resultado é a de `top`, e as súas cores, as dos dous mesturadas: o que necesita [`draw_colour`](#draw_colour-e-draw_glyph), que despois volta poñer o byte alto a 0.
- `pub(crate)`: só para este crate. Úsana `draw_colour` e `dwrite.rs`, que pon con ela as capas dun emoji, unha sobre outra ([`paint_layers`](#a-cor-rasterize_colour-e-paint_layers)).

### `Ground`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground<'a> {
    Flat(Rgb),
    Rows {
        colors: &'a [Rgb],
        top: i32,
    },
}

impl Ground<'_> {
    pub fn at(self, y: i32) -> Rgb {
        match self {
            Self::Flat(color) => color,
            Self::Rows { colors, top } => {
                let index = usize::try_from(i64::from(y) - i64::from(top)).unwrap_or(0);
                colors
                    .get(index.min(colors.len().saturating_sub(1)))
                    .copied()
                    .unwrap_or(Rgb::new(0, 0, 0))
            }
        }
    }

    #[must_use]
    pub const fn below(self, rows: i32) -> Self {
        match self {
            Self::Flat(_) => self,
            Self::Rows { colors, top } => Self::Rows {
                colors,
                top: top.saturating_sub(rows),
            },
        }
    }
}
```

Desde a subfase 8.3. **O que hai debaixo dun debuxo**, coma di o comentario: unha cor, `Flat`, ou unha por cada fila de píxeles, `Rows`, coma o degradado dos temas, que vai de arriba abaixo, unha cor por fila, desde debaixo da barra ata abaixo ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 4). A vista do terminal de `meiga` calcula as cores das súas filas co degradado do tema, gárdaas, e debuxa sobre elas as marxes, a franxa da barra de desprazamento e o fondo das celas co fondo por defecto ([Código › meiga-core › `theme.rs`](meiga-core.md#cratesmeiga-coresrcthemers), [Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)).

- **`Rows`** non garda as cores: tómaas prestadas (`&'a [Rgb]`), coma di o tempo de vida, de quen as garda entre fotogramas. Así un `Ground` é un punteiro, unha lonxitude e un número, e cópiase coma unha cor (`Copy`). A fila `y` do lenzo toma `colors[y - top]`, coma di o comentario: `top` é a fila do lenzo da primeira cor.
- **`at`**: a cor da fila `y`. Fóra das cores, a máis próxima, coma di o comentario de `Rows`: por riba da primeira, a primeira, e por debaixo da última, a última; e sen cores, negro, coma di o de `at`. A resta faise en `i64`, onde non desborda con ningún par de `i32`; unha fila por riba da primeira dá un número negativo, que non pasa a `usize`, e `unwrap_or(0)` dálle a primeira; `min` leva as de debaixo á última, e `saturating_sub`, sen cores, a 0, onde `get` non atopa nada.
- **`below`**: o mesmo fondo para unha rexión do lenzo cuxa parte de arriba está `rows` filas de píxeles máis abaixo, coma di o comentario: a fila `y` da rexión é a `y + rows` do lenzo, así que a primeira cor vai `rows` filas máis arriba. A vista debuxa as celas na súa propia rexión, desde a orixe da grella, despois da marxe de arriba ([`region`](#canvas)), co fondo das súas filas movido así. Un `Flat` queda coma é. `#[must_use]`: `below` non cambia o fondo, senón que dá outro, e o compilador avisa se se chama sen usalo.
- **Un `Flat`** debuxa coma ata a 8.2: [`fill_ground`](#canvas) é `fill`, e [`Font::draw`](#font-e-blending), `draw_on` cun `Flat`.

### `Canvas`

```rust
pub struct Canvas<'a> {
    pixels: &'a mut [u32],
    stride: usize,
    rows: Option<&'a [u32]>,
    left: usize,
    size: Size,
    clip: Rect,
}
```

- `pixels`: os píxeles, fila tras fila, como unha porción (*slice*) de `u32`. `&'a mut` é unha referencia prestada e exclusiva: mentres exista o lenzo, ninguén máis pode usar eses píxeles, e o lenzo non pode vivir máis cós píxeles (`'a`).
- `stride`: cantos píxeles hai desde o comezo dunha fila ata o comezo da seguinte. Pode ser máis có ancho, cando a memoria é maior ca o tamaño en uso (ver [`Fit::Room`](#fit-e-surface)): o píxel (*x*, *y*) está na posición `y * stride + x`, salvo que o lenzo teña unha táboa de filas.
- **`rows`** e **`left`**, desde a subfase 9.2: a táboa de filas, que di en que fila da memoria está cada fila do lenzo, coma di o seu comentario, ou `None` se están na súa orde, desde o primeiro píxel; e, con ela, cantos píxeles ten cada fila da memoria antes do lenzo. Explícanse con [`with_rows`](#canvas), máis abaixo.
- `size`: o tamaño en uso.
- `clip`: o **rectángulo de recorte**. Ningún debuxo sae del, e el nunca sae do lenzo.

```rust
pub fn new(pixels: &'a mut [u32], size: Size, stride: usize) -> Option<Self> {
    let width = usize::try_from(size.width).ok()?;
    let height = usize::try_from(size.height).ok()?;
    if width > stride || i32::try_from(size.width.max(size.height)).is_err() {
        return None;
    }
    // The last row only needs `width` pixels.
    let needed = match height {
        0 => 0,
        _ => stride.checked_mul(height - 1)?.checked_add(width)?,
    };
    if pixels.len() < needed {
        return None;
    }
    Some(Self {
        pixels,
        stride,
        rows: None,
        left: 0,
        size,
        clip: Rect::from_size(size),
    })
}
```

Comproba que as filas caben na memoria antes de crear o lenzo, e devolve `None` se non caben. Así, as operacións de debuxo nunca poden escribir fóra dos píxeles.

- `?` despois dun `Option` remata a función con `None` se o valor é `None`: `ok()?` converte un erro de conversión en `None`, e `checked_mul` e `checked_add` dan `None` se o resultado non cabe nun `usize`.
- O ancho non pode ser maior cá distancia entre filas, e o tamaño ten que caber nun `i32`, o tipo das coordenadas dos rectángulos.
- A última fila só necesita `width` píxeles, non `stride`.

```rust
/// The same canvas, with each of its rows in the row of the memory that
/// `rows` says, instead of all of them in their order: moving rows of it
/// is then changing `rows`, without touching their pixels (subphase
/// 9.2). Returns `None` if `rows` does not have all the rows, or if one
/// does not fit in the pixels.
pub(crate) fn with_rows(self, rows: &'a [u32]) -> Option<Self> {
    let width = self.size.width as usize;
    let last = rows.iter().max().map_or(0, |&row| row as usize);
    let needed = last.checked_mul(self.stride)?.checked_add(width)?;
    if rows.len() != self.size.height as usize
        || (!rows.is_empty() && self.pixels.len() < needed)
    {
        return None;
    }
    Some(Self {
        rows: Some(rows),
        ..self
    })
}

/// Where the row `y` of the canvas starts in the pixels.
#[inline]
fn row(&self, y: usize) -> usize {
    match self.rows {
        Some(rows) => rows[y] as usize * self.stride + self.left,
        None => y * self.stride,
    }
}
```

Desde a subfase 9.2, **as filas dun lenzo poden estar en calquera orde na memoria** ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 1). Cando o texto se despraza, cada fila colle o que tiña outra, e mover os seus píxeles custaría máis da metade do que custa debuxalos. En vez diso, o *framebuffer* garda unha **táboa de filas**, que di en que fila da memoria está cada fila de píxeles, e desprazar o texto é cambiar uns números nela ([A táboa de filas](#a-táboa-de-filas-move_rows-straighten-e-max_pieces); [Tecnoloxías › Desprazar o texto](../tecnoloxias.md#96-desprazar-o-texto)). O lenzo séguea en cada debuxo, e quen debuxa non a ve: segue debuxando na fila `y`, e o lenzo sabe onde está.

- **`with_rows`** dá o mesmo lenzo, con cada fila na fila da memoria que di `rows`, coma di o comentario. Coma `new`, comproba antes que nada pode caer fóra: que a táboa ten unha entrada para cada fila do lenzo, e que a maior (`max`), a fila que está máis abaixo na memoria, cabe nos píxeles; dela, coma en `new`, só fan falta `width`. Se non, `None`. Sen filas, coma no lenzo de `empty`, non fai falta ningún píxel: `map_or(0, …)` dá un 0 no sitio do máximo que non hai. `self`, sen `&`, colle o lenzo enteiro, e `..self` pasa os outros campos ao novo.
- **`row`** di onde empeza a fila `y` nos píxeles: sen táboa, en `y * stride`, coma ata a 9.1; con ela, na fila da memoria que lle toca, despois dos píxeles que esa fila ten antes do lenzo (`left`), que só unha rexión ten (máis abaixo). Todos os debuxos pasan por ela, unha vez por cada fila de píxeles, porque dentro dunha fila van sempre seguidos; só o bordo das [esquinas redondas](#fill_rounded) e `get`, que van píxel a píxel, a chaman en cada un. `#[inline]` suxírelle ao compilador que poña o seu código no sitio de cada chamada.
- **Quen a usa.** Só [`Surface::canvas`](#fit-e-surface), cando algunha fila se moveu: por iso `with_rows` é do crate (`pub(crate)`).

```rust
pub fn empty() -> Canvas<'static> { … }
pub fn clipped(&mut self, rect: Rect) -> Canvas<'_> {
    Canvas {
        pixels: &mut *self.pixels,
        clip: self.clip.intersection(rect),
        ..*self
    }
}
```

- `empty` crea un lenzo sen píxeles, no que non se debuxa nada. `'static` porque non toma prestado nada.
- **`clipped`** dá un lenzo sobre os mesmos píxeles, cun recorte máis pequeno: a intersección do actual con `rect`. É o que fai que debuxar só o que cambiou sexa sinxelo: a escena debúxase enteira, sen saber que cambiou, sobre un lenzo recortado ao rectángulo que cambiou, e só se tocan os seus píxeles. `&mut *self.pixels` presta de novo os píxeles (*reborrow*): mentres viva o lenzo novo, o orixinal non se pode usar. `..*self`, desde a subfase 9.2, copia os outros campos do orixinal, tamén a táboa de filas, que é só unha referencia; ata entón, escribíanse un a un.

```rust
pub fn region(&mut self, rect: Rect) -> Canvas<'_> {
    let area = rect.intersection(Rect::from_size(self.size));
    if area.is_empty() {
        return Canvas::empty();
    }
    // The area is inside the canvas: its coordinates are not negative.
    // With a table of rows, its own is a part of it, on the same pixels;
    // without one, its rows fit in the pixels after its first one, as
    // the rows of the canvas fit in all of them.
    let (left, top) = (area.left as usize, area.top as usize);
    let corner = Point::new(-area.left, -area.top);
    let (pixels, rows, left) = match self.rows {
        Some(rows) => (
            &mut *self.pixels,
            Some(&rows[top..area.bottom as usize]),
            self.left + left,
        ),
        None => (&mut self.pixels[top * self.stride + left..], None, 0),
    };
    Canvas {
        pixels,
        stride: self.stride,
        rows,
        left,
        size: area.size(),
        clip: self.clip.intersection(area).offset(corner),
    }
}
```

**`region`**, desde a subfase 2.3, dá un lenzo sobre unha parte dos píxeles, coas súas propias coordenadas: o que se debuxa en (0, 0) vai á esquina superior esquerda de `rect`. Desde esa subfase, a xanela ten a barra de tabs enriba e o terminal debaixo: as tabs debuxan a barra no lenzo enteiro, e dánlle á vista do terminal a rexión de debaixo da barra. A vista debuxa a grella, as marxes e a barra de desprazamento desde (0, 0), coma antes, sen saber que a barra existe ([ADR 0020](../adr/0020-a-barra-de-tabs.md), decisión 1; [Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)). Paso a paso:

1. **A área**: a parte de `rect` que está no lenzo. Conta o tamaño do lenzo, non o seu recorte.
2. **Sen área**, un lenzo baleiro, o de `empty`: sen píxeles, porque `Default::default()` dá unha porción mutábel baleira, e cun recorte baleiro, así que nada se debuxa nel. Ata a 9.1, escribíase eiquí, campo a campo.
3. **Con área**, un lenzo que empeza no primeiro píxel dela, na fila `top` e na columna `left`, coa mesma distancia entre filas e o tamaño da área. O seu recorte é a parte do recorte actual que está na área, movida coa área (`offset(corner)`) para que a súa esquina sexa (0, 0).
4. **Onde están os seus píxeles**, desde a subfase 9.2, depende de se o lenzo ten unha táboa de filas (`match self.rows`). Sen ela, coma sempre: os que van desde o primeiro da área ata o final. Con ela, as filas da área poden estar en calquera sitio da memoria, tamén antes da súa primeira, así que a rexión colle todos os píxeles, a parte da táboa que di onde están as súas filas (`rows[top..area.bottom]`) e, en `left`, os píxeles que hai en cada fila antes dela: os que xa tiña o lenzo, que pode ser tamén unha rexión, máis os da área.

- **Por que non pasa por `new`.** O comentario explícao: a área está dentro do lenzo, así que as súas coordenadas non son negativas, e os `as usize` non perden nada. Cunha táboa de filas, a da área é unha parte dela, sobre os mesmos píxeles, nos que xa comprobou `with_rows` que caben todas; sen ela, as filas da área caben nos píxeles que van desde o primeiro dela, porque as do lenzo caben en todos, coma comprobou `new` ao crealo. O lenzo novo xa cumpre a regra de `with_rows` ou a de `new`, sen comprobala outra vez.
- **O recorte segue.** Se o lenzo xa está recortado á zona que cambiou, a rexión só debuxa a parte desa zona que cae nela: o fotograma recorta o lenzo enteiro, e o terminal só toca os píxeles que cambiaron. Se a zona é só da barra, o recorte da rexión queda baleiro, e as tabs nin sequera debuxan o terminal.
- **Ao contrario ca `clipped`**, que deixa a orixe e o tamaño, e só reduce o recorte, `region` cambia a orixe e o tamaño: o que se debuxe fóra da área, tamén á esquerda ou por riba de (0, 0), recórtase.
- Os píxeles préstanse de novo, todos ou desde o primeiro da área (`&mut self.pixels[…..]`): mentres viva a rexión, o lenzo orixinal non se pode usar, coma con `clipped`.

```rust
pub fn fill(&mut self, rect: Rect, color: Rgb) {
    let area = rect.intersection(self.clip);
    if area.is_empty() {
        return;
    }
    let value = pixel(color);
    // The clip is inside the canvas, so the coordinates are not negative.
    let (left, right) = (area.left as usize, area.right as usize);
    for y in area.top as usize..area.bottom as usize {
        let row = self.row(y);
        self.pixels[row + left..row + right].fill(value);
    }
}
```

**Encher un rectángulo** cunha cor: o fondo das celas do texto, as marxes da xanela, as liñas do subliñado e do riscado, o cursor e os modos de medición.

- Primeiro recórtase ao `clip`. Como o recorte está dentro do lenzo, as coordenadas non son negativas, e `as usize` é seguro.
- Cada fila é unha porción contigua de píxeles, que empeza onde di [`row`](#canvas), e `slice::fill` éncheas co mesmo valor. O compilador convérteo en instrucións que escriben varios píxeles á vez.
- Rust comproba os índices: se algo estivese mal, o programa pararía (*panic*) en vez de escribir fóra da memoria.

```rust
pub fn fill_ground(&mut self, rect: Rect, ground: Ground<'_>) {
    if let Ground::Flat(color) = ground {
        self.fill(rect, color);
        return;
    }
    let area = rect.intersection(self.clip);
    for y in area.top..area.bottom {
        self.fill(
            Rect {
                top: y,
                bottom: y + 1,
                ..area
            },
            ground.at(y),
        );
    }
}
```

**Encher un rectángulo cun fondo**, desde a subfase 8.3: cada fila de píxeles coa súa cor ([`Ground`](#ground)), coma di o comentario.

- **Un fondo liso** é un `fill`, dunha vez, coma ata entón.
- **Un de filas** recórtase primeiro ao `clip`, e enche cada fila da parte que queda cun `fill` dun píxel de alto, coa cor que lle dá `at`: as filas de fóra do recorte nin se miran. `..area` copia os lados do rectángulo recortado; e un rectángulo fóra do recorte queda en `Rect::EMPTY`, sen filas.
- **Quen o usa.** A vista do terminal de `meiga` enche así as marxes, e a barra de desprazamento a súa franxa, co degradado ou coa cor do fondo ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)); e [`Font::draw_on`](#font-e-blending), o fondo das súas celas.

```rust
pub fn outline(&mut self, rect: Rect, thickness: u32, color: Rgb) {
    for side in rect.border(thickness) {
        self.fill(side, color);
    }
}

pub fn get(&self, x: u32, y: u32) -> Option<u32> { … }
```

- `outline` debuxa só o bordo dun rectángulo, por dentro, cos catro lados de [`Rect::border`](meiga-core.md#cratesmeiga-coresrcgeometryrs).
- `get` le un píxel, ou `None` fóra do lenzo. Úsano as probas.

```rust
pub fn opaque(&mut self, rect: Rect) {
    let area = rect.intersection(self.clip);
    if area.is_empty() {
        return;
    }
    // The clip is inside the canvas, so the coordinates are not negative.
    let (left, right) = (area.left as usize, area.right as usize);
    for y in area.top as usize..area.bottom as usize {
        let row = self.row(y);
        for value in &mut self.pixels[row + left..row + right] {
            *value |= 0xFF00_0000;
        }
    }
}
```

**Os píxeles opacos**, desde a subfase 8.6 ([ADR 0057](../adr/0057-a-robustez-do-contorno.md), decisión 7): cada píxel de `rect`, dentro do recorte, leva a opacidade a 255, no byte alto, sen cambiar a súa cor, coma di o comentario. Onde o marco de DWM entra na área cliente da xanela (`DwmExtendFrameIntoClientArea`), DWM mostra os píxeles con alfa 0, que deixa calquera debuxo ([`pixel`](#pixel)), coma vidro, co marco debaixo, e os opacos coma son; no resto da xanela, non mira o alfa.

- **Por que.** En Windows 10, DWM só debuxa a liña de arriba dunha xanela sobre o marco de Windows, que a xanela de meiga quita arriba coa súa barra de título: a xanela quedaba sen ela. Coma o Windows Terminal, a xanela estende entón o marco de DWM dentro da área cliente, tanto coma a parte de arriba do marco dunha xanela coa barra de título de Windows, á súa escala ([Código › meiga-win › `dwm.rs`](meiga-win.md#cratesmeiga-winsrcdwmrs)), e DWM debuxa a súa liña na primeira fila. Despois de cada composición, o programa deixa esa fila negra, con alfa 0, onde DWM debuxa a liña, activa ou non; e fai opacas con `opaque` as outras filas que tapa o marco: con alfa 0, verían o marco no sitio da barra de meiga ([`cover_frame`](meiga.md#funcións-auxiliares)). Maximizada, minimizada, coa barra de título de Windows ou en Windows 11, a xanela non estende o marco, e o programa non chama a `opaque`.
- **Coma `tint`**, máis abaixo: recórtase ao `clip`, e as coordenadas non son negativas, coma di o comentario, porque o recorte está dentro do lenzo; cada fila é unha porción contigua de píxeles, e os que sobran ao final de cada fila, ata o `stride`, non se tocan. Cada píxel só cambia o seu byte alto, cun `|`: a cor queda.
- **Despois de debuxar.** Calquera debuxo volta deixar os seus píxeles co alfa a 0: `fill` escribe o de [`pixel`](#pixel), e os outros, coma `tint` ou o texto, tamén. Por iso o programa chama a `opaque` despois de compoñer cada zona, sobre o que compuxo.

```rust
pub fn tint(&mut self, rect: Rect, color: Rgb, amount: u8) {
    let area = rect.intersection(self.clip);
    if area.is_empty() || amount == 0 {
        return;
    }
    // The clip is inside the canvas, so the coordinates are not negative.
    let (left, right) = (area.left as usize, area.right as usize);
    for y in area.top as usize..area.bottom as usize {
        let row = self.row(y);
        for value in &mut self.pixels[row + left..row + right] {
            let below = Rgb::new((*value >> 16) as u8, (*value >> 8) as u8, *value as u8);
            *value = pixel(below.mix(color, amount));
        }
    }
}
```

**Un veo dunha cor** sobre o que hai debuxado nun rectángulo, desde a subfase 8.4: cada píxel de `rect` vai `amount` partes de 255 do camiño desde a cor que ten ata `color`, coma di o comentario ([`Rgb::mix`](meiga-core.md#cratesmeiga-coresrccolorrs)). É o lampo da campá ([ADR 0055](../adr/0055-a-configuracion-completa.md), decisión 12): cando o programa da tab que se mostra toca a campá, e `bell`, en `config.toml`, pide o lampo, a vista do terminal de `meiga` pon durante 100 ms, por riba de todo o seu fotograma, un veo da cor do texto, de 64 partes de 255, un cuarto do camiño, coma a campá visual de xterm ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)).

- **Coma `fill`**: recórtase ao `clip`, e as coordenadas non son negativas, coma di o comentario, porque o recorte está dentro do lenzo; cada fila é unha porción contigua de píxeles, e os que sobran ao final de cada fila, ata o `stride`, non se tocan.
- **Sobre o que hai.** Cada píxel lese e sepárase nas súas canles, coma as garda [`pixel`](#pixel), igual ca no bordo das esquinas sobre o lenzo (`mix_pixel`, en [`fill_rounded`](#fill_rounded)), e mestúrase con `color`: o que había vese debaixo, máis preto da cor. Con 255, sería `fill`.
- **Sen camiño, nada**: con `amount` a 0, cada píxel quedaría coma está, e a función volta sen miralos, coma cun rectángulo fóra do recorte.
- **Unha vez sobre cada debuxo.** Un veo sobre outro vai máis lonxe ca un só, coma o bordo de `fill_rounded_over` debuxado dúas veces: quen o usa ten que debuxar antes outra vez o que cobre. A vista pono ao final do fotograma, sobre o seu recorte, despois de debuxar todo o que hai debaixo; e debuxa a vista enteira cando empeza o lampo e cando remata ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)).

### `fill_rounded`

```rust
pub fn fill_rounded(&mut self, rect: Rect, radius: u32, color: Rgb, background: Rgb) {
    self.rounded(rect, radius, color, Some(background), true);
}

pub fn fill_rounded_top(&mut self, rect: Rect, radius: u32, color: Rgb, background: Rgb) {
    self.rounded(rect, radius, color, Some(background), false);
}

pub fn fill_rounded_over(&mut self, rect: Rect, radius: u32, color: Rgb) {
    self.rounded(rect, radius, color, None, true);
}

fn rounded(
    &mut self,
    rect: Rect,
    radius: u32,
    color: Rgb,
    background: Option<Rgb>,
    bottom: bool,
) {
    let radius = radius.min(rect.width() / 2).min(rect.height() / 2);
    if radius == 0 {
        self.fill(rect, color);
        return;
    }
    // A corner is a few pixels.
    let side = radius as i32;
    self.fill(
        Rect::new(rect.left + side, rect.top, rect.right - side, rect.bottom),
        color,
    );
    let sides_bottom = if bottom {
        rect.bottom - side
    } else {
        rect.bottom
    };
    for (left, right) in [
        (rect.left, rect.left + side),
        (rect.right - side, rect.right),
    ] {
        self.fill(Rect::new(left, rect.top + side, right, sides_bottom), color);
    }
    let radius = radius as f32;
    for y in 0..side {
        for x in 0..side {
            // From the centre of the circle, `radius` pixels from both
            // sides of the corner, to the middle of the pixel.
            let (across, down) = (radius - x as f32 - 0.5, radius - y as f32 - 0.5);
            let coverage = (radius + 0.5 - across.hypot(down)).clamp(0.0, 1.0);
            // Between 0 and 255.
            let amount = (coverage * 255.0).round() as u8;
            if amount == 0 {
                continue;
            }
            let corners = [
                (rect.left + x, rect.top + y),
                (rect.right - 1 - x, rect.top + y),
                (rect.left + x, rect.bottom - 1 - y),
                (rect.right - 1 - x, rect.bottom - 1 - y),
            ];
            let count = if bottom { 4 } else { 2 };
            for &(column, row) in &corners[..count] {
                self.mix_pixel(column, row, color, amount, background);
            }
        }
    }
}

fn mix_pixel(&mut self, x: i32, y: i32, color: Rgb, amount: u8, background: Option<Rgb>) {
    if !self.clip.contains_point(Point::new(x, y)) {
        return;
    }
    // The clip is inside the canvas, so the coordinates are not negative.
    let index = self.row(y as usize) + x as usize;
    let below = background.unwrap_or_else(|| {
        let value = self.pixels[index];
        Rgb::new((value >> 16) as u8, (value >> 8) as u8, value as u8)
    });
    self.pixels[index] = pixel(below.mix(color, amount));
}
```

**Encher un rectángulo coas esquinas redondas**, desde a subfase 6.2: as pastillas da barra de tabs, a etiqueta de cada grupo e o contador das tabs que oculta un grupo pregado, de 20 píxeles de alto e coas esquinas de radio 6 a escala 100 %, coma en Chrome ([ADR 0045](../adr/0045-a-visualizacion-dos-grupos.md), decisións 4 e 6; [Código › meiga › `tabbar.rs`](meiga.md#cratesmeigasrctabbarrs)). Ata entón, o lenzo só enchía rectángulos rectos. Coma di o comentario, o radio é como moito a metade do lado máis curto, e os píxeles do bordo de cada esquina mesturan a cor co fondo, segundo canto deles cobre o rectángulo redondo, para que o bordo se vexa suave: canto pasa o círculo da esquina do medio do píxel, máis medio píxel ([Tecnoloxías › Os grupos na barra de Chrome e de Firefox](../tecnoloxias.md#81-os-grupos-na-barra-de-chrome-e-de-firefox)). Os píxeles xa teñen que ter ese fondo, coma en [`draw_coverage`](#draw_coverage): a función non o le, senón que llo dá quen a chama, e a barra pásalle a súa cor: ata a 8.2, a constante `BAR`, e desde a 8.3, a do seu tema (`ui.bar`).

Desde a subfase 8.3, coas esquinas redondeadas de Windows 11 ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 5), o corpo de `fill_rounded` pasou a `rounded`, privada, que comparte con dúas variantes, coma din os seus comentarios:

- **`fill_rounded_top`**: só coas esquinas de arriba redondeadas; as de abaixo quedan cadradas, coma as dunha lapela xunta ao que ten debaixo. A barra de tabs debuxa así, coas esquinas de radio 6 a escala 100 %, a lapela activa, xunta ao terminal, e a que ten o punteiro enriba; e o trazo do grupo da activa, que a segue ([Código › meiga › `tabbar.rs`](meiga.md#cratesmeigasrctabbarrs)).
- **`fill_rounded_over`**: sobre o que xa ten o lenzo, sen un fondo coñecido: os píxeles do bordo de cada esquina mesturan a cor cos que teñen, coa mesma cobertura. Así debuxan o seu bordo os menús, coas esquinas de radio 8 a escala 100 %, e as descricións emerxentes, de radio 4, sobre o que haxa debaixo: a barra, o terminal co seu degradado e as súas letras, ou o explorador; e, dentro do bordo, o seu fondo, con `fill_rounded`, sobre a cor do bordo, que si se coñece ([Código › meiga › `menu.rs`](meiga.md#cratesmeigasrcmenurs) e [› `tooltip.rs`](meiga.md#cratesmeigasrctooltiprs)).
- **`fill_rounded`**, sobre un fondo coñecido, coma ata entón; desde a 8.3 tamén os resaltes dos botóns da barra, á esquerda dos da xanela, e os dos elementos dos menús, de radio 4, e os cadrados dos glifos de maximizar e restaurar, coas esquinas redondeadas coma os de Windows 11.

Paso a paso, `rounded`:

1. **O radio**: `radius`, ou a metade do ancho ou do alto, se é menos, sen decimais. Sen radio, tamén nun rectángulo de 1 píxel de ancho ou de alto, ou baleiro, enche o rectángulo enteiro, con `fill`.
2. **O que non é das esquinas**, coa cor, sen mesturar nada: a columna do medio, en todo o alto, desde `radius` píxeles á dereita do lado esquerdo ata `radius` á esquerda do dereito; e as franxas dos dous lados, entre as esquinas, ou, desde a 8.3, sen as de abaixo (`bottom` falso), desde as de arriba ata o lado de abaixo (`sides_bottom`). Cun lado impar, a columna do medio queda enteira; e cun lado de dúas veces o radio, a columna ou as franxas quedan baleiras, e as esquinas cobren o resto.
3. **As esquinas**, catro cadrados de `radius` × `radius` píxeles, ou, desde a 8.3, sen as de abaixo, os dous de arriba, os dous primeiros de `corners` (`count`). Para cada píxel `(x, y)`, contado desde a esquina cara a dentro, a distancia desde o centro do círculo, `radius` píxeles dentro dos dous lados da esquina, ata o medio do píxel: `across` e `down` son o que os separa en horizontal e en vertical, e `hypot`, a hipotenusa, √(`across`² + `down`²).
4. **A cobertura**: o radio menos esa distancia, máis medio píxel, entre 0 e 1 (`clamp`). Un píxel co medio xusto no arco queda á metade; un cuxo medio está medio píxel dentro do arco, enteiro; e un cuxo medio está medio píxel fóra, sen nada. En 255 partes, redondeada, é `amount`: entre 0 e 255, coma di o comentario, así que `as u8` nin satura nin dá a volta.
5. **A mestura**, desde a 8.3 en `mix_pixel`, coma di o seu comentario: sen cobertura, o píxel queda como estaba, fóra do rectángulo redondo, coma o da punta de cada esquina; se non, toma a cor que está `amount` partes de 255 do camiño desde o fondo ata a cor ([`Rgb::mix`](meiga-core.md#cratesmeiga-coresrccolorrs)), que con 255 é a cor. O fondo é o que dá quen chama ou, sen el, a cor que xa ten o píxel, que `mix_pixel` le do lenzo e separa nas súas canles, coma as garda [`pixel`](#pixel). As esquinas son simétricas: o mesmo ton vai ao píxel `(x, y)` de cada unha, contado desde ela cara a dentro, sobre o fondo de cada unha.

- **O recorte.** Cada debuxo é un `fill`, que se corta ao recorte do lenzo, coma calquera debuxo; e os píxeles das esquinas, que ata a 8.2 eran tamén `fill`s de 1 × 1, desde a 8.3 píntaos `mix_pixel` só se están dentro del (`contains_point`). Como o recorte está dentro do lenzo, coma di o seu comentario, as coordenadas non son negativas, e o índice cae nos píxeles. Unha pastilla que a franxa da barra corta, ou da que o punteiro só fai debuxar a súa columna, debuxa só o que cae dentro.
- **Dúas veces, non.** Coma di o comentario de `fill_rounded_over`, debuxada dúas veces sobre os mesmos píxeles, o bordo de cada esquina mestúrase outra vez co que deixou a primeira, e vese máis groso: o que hai debaixo ten que debuxarse antes outra vez. Por iso o que cobre un menú non conta os cadrados das súas esquinas ([Código › meiga-core › `ui/menu.rs`](meiga-core.md#cratesmeiga-coresrcuimenurs)), e un fotograma cuxo recorte toca unha delas debuxa primeiro o que hai debaixo; e as descricións emerxentes debúxanse despois da barra e do terminal ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)).
- **Canto custa.** Unha raíz cadrada por píxel dunha esquina, e ata catro píxeles con cada unha: cun radio de 6, 36 raíces e ata 144 píxeles por pastilla; o resto son filas enteiras de `fill`. Sobre o lenzo, cada píxel dunha esquina lese antes de pintalo. Coma di o comentario, unha esquina son uns poucos píxeles: o radio, como moito a metade dun lado, cabe nun `i32`, e enteiro nun `f32`. O [ADR 0045](../adr/0045-a-visualizacion-dos-grupos.md) descarta Direct2D para iso: meiga debuxa por CPU ([ADR 0002](../adr/0002-windows-e-renderizado-cpu.md)), e unhas poucas ducias de píxeles por esquina non o precisan.

### `draw_coverage`

```rust
pub(crate) fn draw_coverage(
    &mut self,
    at: Point,
    coverage: &[u8],
    width: usize,
    ink: Rect,
    shades: &Shades,
) {
    self.draw_glyph(at, coverage, width, ink, |pixel, c, _| {
        if c != 0 {
            *pixel = shades.get(c);
        }
    });
}
```

Debuxa a **tinta dun glifo de texto**: os píxeles con cobertura dunha cela cuxa esquina superior esquerda está en `at`.

- `coverage` ten filas de `width` bytes, e só se debuxa o rectángulo `ink`, a parte con tinta, que garda a caché ([`GlyphCache`](#glyphcache)). Un glifo sen tinta, como o dun espazo, non debuxa nada.
- **Os píxeles sen cobertura non se tocan**: teñen que ser xa o fondo da táboa, que [`Font::draw`](#font-e-blending) pinta antes. Os demais toman o seu ton da táboa: un acceso a memoria por píxel, sen ningunha conta.
- **O recorte e as filas**, desde a subfase 8.1, fainos [`draw_glyph`](#draw_colour-e-draw_glyph), que `draw_coverage` comparte con `draw_colour`: `draw_coverage` só di que facer con cada píxel, cunha *closure* que recibe o do lenzo e a cobertura e, desde a 8.3, a fila do lenzo, que eiquí non se usa (`_`): a táboa é a dunha cor de fondo. Ata a 7.3, todo estaba eiquí.
- **`pub(crate)`**, desde a subfase 9.2, coma os [`Shades`](#blending-e-shades) que recibe: só a usa [`Font::draw_on`](#font-e-blending). Ata a 9.1 era pública.

### `draw_colour` e `draw_glyph`

```rust
pub fn draw_colour(&mut self, at: Point, pixels: &[u32], width: usize, ink: Rect) {
    self.draw_glyph(at, pixels, width, ink, |pixel, colour, _| {
        if colour != 0 {
            *pixel = over(colour, *pixel) & 0x00ff_ffff;
        }
    });
}

pub(crate) fn draw_glyph<P: Copy>(
    &mut self,
    at: Point,
    glyph: &[P],
    width: usize,
    ink: Rect,
    mut paint: impl FnMut(&mut u32, P, i32),
) {
    let rows = glyph.len().checked_div(width).unwrap_or(0);
    let (Ok(columns), Ok(rows)) = (i32::try_from(width), i32::try_from(rows)) else {
        return;
    };
    if ink.is_empty() || !Rect::new(0, 0, columns, rows).contains(ink) {
        return;
    }
    let area = ink.offset(at).intersection(self.clip);
    if area.is_empty() {
        return;
    }
    let (from, to) = ((area.left - at.x) as usize, (area.right - at.x) as usize);
    for y in area.top..area.bottom {
        let source = (y - at.y) as usize * width;
        let target = self.row(y as usize);
        let row = &glyph[source + from..source + to];
        let pixels = &mut self.pixels[target + area.left as usize..target + area.right as usize];
        for (pixel, &value) in pixels.iter_mut().zip(row) {
            paint(pixel, value, y);
        }
    }
}
```

Desde a subfase 8.1. **`draw_colour`** debuxa un **glifo en cor**, coma un emoji, sobre o que ten o lenzo, coma di o seu comentario ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md)):

- `pixels` ten filas de `width` píxeles premultiplicados, `0xAARRGGBB`, os da caché dos glifos de cor ([`GlyphCache`](#glyphcache)), e só se debuxa o rectángulo `ink`.
- **Sobre o fondo.** Cada píxel con algo vai sobre o do lenzo ([`over`](#over)), que [`Font::draw`](#font-e-blending) xa pintou co fondo da cela, e `& 0x00ff_ffff` deixa a 0 o byte alto, coma nos píxeles de [`pixel`](#pixel). Un píxel a 0, sen tinta, non se toca. Desde a subfase 8.3, o fondo pode ser a cor da súa fila, nun degradado ([`Font::draw_on`](#font-e-blending)): o emoji vai igual sobre o que haxa, e a *closure* non usa a fila (`_`).
- **Sen táboa de tons.** A cor é a do glifo, e non a do texto: o tenue e o inverso non a cambian, e o fondo si; e o cursor de bloque, que debuxa a cela coas cores ao revés, deixa o emoji enriba, coas súas ([Código › meiga › `view.rs`](meiga.md#o-cursor-draw_cursor)). Cada píxel leva unha conta, e non un acceso a unha táboa: os emoji dunha pantalla son poucos.

**`draw_glyph`** é o que facía `draw_coverage` ata a 7.3, xenérico no píxel do glifo, `P`: o `u8` da cobertura ou o `u32` da cor. Chama a `paint` con cada píxel do lenzo debaixo do rectángulo `ink` dun glifo cuxa cela ten a esquina en `at`, dentro do recorte, co píxel do glifo nese sitio e, desde a subfase 8.3, coa fila do lenzo, coma di o comentario:

- Primeiro compróbase que `ink` está dentro do glifo; se non o está, non se debuxa nada, en vez de ler fóra del. `checked_div` dá `None` se o ancho é 0.
- `ink.offset(at)` move o rectángulo á posición da cela, e recórtase ao `clip`. Como a zona que queda está dentro dos dous, as restas non son negativas, e os índices están dentro do glifo e dos píxeles.
- O bucle interno percorre dúas porcións da mesma lonxitude con `zip`: Rust comproba os límites ao crealas, unha vez por fila, e non en cada píxel.
- `paint` é unha *closure* (`impl FnMut`), coma `P`, un parámetro xenérico: o compilador fai unha copia de `draw_glyph` para cada *closure*, coa súa conta.
- **A fila**, `y`, desde a 8.3: sobre un fondo cunha cor por cada fila de píxeles, o texto mestúrase coa cor da súa fila, e quen pinta cada píxel ten que sabela ([`Ground`](#ground)). É a do lenzo, e non a do glifo: a que lle pregunta ao fondo. Por iso `draw_glyph`, que ata a 8.2 era privada, é do crate (`pub(crate)`): [`Font::draw_on`](#font-e-blending) chámaa desde `text.rs` cos glifos de texto e cos caracteres que debuxa meiga, coa súa propia *closure*, sen `draw_coverage`.

### `Blending` e `Shades`

```rust
pub struct Blending {
    pub gamma: f32,
    pub contrast: f32,
}

pub(crate) struct Shades {
    pixels: [u32; 256],
}
```

- **`Blending`**: como se mestura o texto co fondo, co gamma e o contraste que se explican en [Tecnoloxías › Mesturar o texto co fondo](../tecnoloxias.md#30-mesturar-o-texto-co-fondo-gamma-e-contraste). Os valores de meiga por defecto son a constante [`BLENDING`](#font-e-blending); desde a subfase 8.3, cada fonte ten os seus, que o programa colle de `[appearance]`, en `config.toml` ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 11).
- **`Shades`**: os 256 tons entre o fondo e a cor do texto, un por cada cobertura, como píxeles xa listos para o *framebuffer*. `get(coverage)` dá o dunha cobertura: un acceso a un *array* de 256 cun índice de 8 bits, que nunca sae del. Desde a subfase 9.2 é só do crate (`pub(crate)`), porque ninguén máis pode facer un: `new` recibe un `Gamma`, que tampouco se publica.

```rust
/// The powers of a [`Blending`], which are most of what the shades of a pair
/// of colours cost, computed once for all the pairs (subphase 9.2).
pub(crate) struct Gamma {
    contrast: f32,
    /// Each value of a channel raised to the gamma: its light.
    light: [f32; 256],
    /// The least light whose nearest value is each one: the one halfway
    /// from the value before it. The one of 0 is not used.
    least: [f32; 256],
}

impl Gamma {
    pub(crate) fn new(blending: Blending) -> Self {
        let (gamma, contrast) = valid(blending);
        let light = |value: f32| (value / 255.0).powf(gamma);
        Self {
            contrast,
            light: std::array::from_fn(|value| light(value as f32)),
            least: std::array::from_fn(|value| light((value as f32 - 0.5).max(0.0))),
        }
    }
}
```

Desde a subfase 9.2, **as potencias dunha mestura**, feitas unha vez para todos os pares de cores, coma di o comentario ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 9). Unha potencia custa moito máis ca unha suma ou un produto, e ata a 9.1 cada táboa de tons precisaba 768, unha por cada canle de cada cobertura: eran a maior parte do que custaba. Un *spinner*, que cambia de cor en cada fotograma, pedía unha táboa nova en cada un ([Subfases › 9.1](../subfases/9.1-perfis.md)). [`Font`](#font-e-blending) ten dous `Gamma`: o da mestura do seu texto e o lineal, o dos caracteres que debuxa meiga.

- **`light`**: cada valor dunha canle, de 0 a 255, elevado á gamma: a súa **luz**, coma di o comentario. É a mesma táboa ca a do [`Mixer`](#mixer-e-ink).
- **`least`**: a menor luz que se redondea a cada valor, coma di o comentario: a que está no medio entre o valor de antes e el, `value - 0.5`, elevada á gamma. Desde ela, o valor máis próximo é ese; por debaixo, un dos de antes. A do 0 non se usa, porque antes do 0 non hai ningún; `max(0.0)` evita elevar un número negativo, que daría `NaN`.
- **`contrast`**: o contraste que deu `valid`, antes de reducilo coa luminosidade de cada cor do texto, que fai `coverages`, máis abaixo.
- **`new`** calcula 512 potencias, e os dous *arrays* ocupan 2 KB. `std::array::from_fn` fai cada un, chamando á *closure* con cada índice.

```rust
pub(crate) fn new(text: Rgb, background: Rgb, gamma: &Gamma) -> Self {
    let coverage = coverages(text, gamma.contrast);
    let mut pixels = [0; 256];
    for (shift, text, background) in [
        (16, text.r, background.r),
        (8, text.g, background.g),
        (0, text.b, background.b),
    ] {
        let below = gamma.light[usize::from(background)];
        let rise = gamma.light[usize::from(text)] - below;
        // With more coverage, the light goes only towards the one of the
        // text, and so does its value: it is followed, step by step,
        // instead of raising each light to the inverse of the gamma.
        let mut value = background;
        for (shade, a) in pixels.iter_mut().zip(coverage) {
            let light = below + rise * a;
            if text > background {
                while value < text && light >= gamma.least[usize::from(value) + 1] {
                    value += 1;
                }
            } else {
                while value > text && light < gamma.least[usize::from(value)] {
                    value -= 1;
                }
            }
            *shade |= u32::from(value) << shift;
        }
    }
    // Exactly the two colours at the ends, without rounding errors.
    pixels[0] = pixel(background);
    pixels[255] = pixel(text);
    Self { pixels }
}

/// How much of a glyph of the colour `text` mixes with its background for
/// each coverage of a pixel. Light text gets lighter edges from the gamma:
/// the `contrast` is for dark text, all of it for black and none for white.
fn coverages(text: Rgb, contrast: f32) -> [f32; 256] {
    let contrast = contrast * (1.0 - lightness(text));
    std::array::from_fn(|coverage| {
        let a = coverage as f32 / 255.0;
        a * (contrast + 1.0) / (a * contrast + 1.0)
    })
}

fn valid(blending: Blending) -> (f32, f32) {
    let gamma = if blending.gamma.is_finite() && blending.gamma > 0.0 {
        blending.gamma
    } else {
        1.0
    };
    let contrast = if blending.contrast.is_finite() {
        blending.contrast.max(0.0)
    } else {
        0.0
    };
    (gamma, contrast)
}

fn lightness(color: Rgb) -> f32 {
    (0.30 * f32::from(color.r) + 0.59 * f32::from(color.g) + 0.11 * f32::from(color.b)) / 255.0
}
```

1. **Os valores sen sentido** mestúranse como lineais, en vez de dar cores estrañas. Desde a subfase 8.3 faino `valid`, privada, que usan o [`Mixer`](#mixer-e-ink) e, desde a 9.2, `Gamma`, coma di o seu comentario: unha gamma que non é un número positivo (negativa, 0, infinita ou `NaN`) mestura coma 1, e un contraste que non é un número (infinito ou `NaN`), coma 0; un negativo, tamén 0. Ata a 8.2, as mesmas contas estaban en `Shades::new`. A gamma e o contraste de `config.toml` xa chegan dentro dos seus rangos, de 1,0 a 2,2 e de 0,0 a 1,0: fóra deles, son un problema, e valen os de por defecto ([Código › meiga-core › `config.rs`](meiga-core.md#cratesmeiga-coresrcconfigrs)); pero a fonte non o sabe, e calquera `Blending` ten que mesturar.
2. **A cobertura, co contraste** (`coverages`): para cada cobertura, de 0 a 255, canto do texto se mestura co fondo, de 0 a 1. O contraste, que a reforza, redúcese antes coa luminosidade da cor do texto, coma di o comentario: a gamma xa aclara os bordos do texto claro, así que o contraste é para o escuro, enteiro para o negro e nada para o branco. Desde a 8.3, a luminosidade dáa `lightness`, coma di o seu comentario, de 0 (o negro) a 1 (o branco): o vermello, o verde e o azul cos seus pesos, 0,30, 0,59 e 0,11, coma ata entón. Desde a 9.2, a conta é unha función, que comparte o `Mixer`; ata entón, estaba escrita nos dous.
3. **Canle a canle.** O bucle de fóra fai as tres, unha tras outra. `shift` é onde vai cada unha no píxel, coma en [`pixel`](#pixel): o vermello, 16 bits á esquerda, o verde, 8, e o azul, ningún. De `light` saen a luz do fondo, `below`, e o que vai dela á do texto, `rise`, que é negativo se o texto é máis escuro ca o fondo nesa canle.
4. **A luz de cada cobertura**: a do fondo máis a parte `a` do camiño ata a do texto, cun produto e unha suma. É mesturar no espazo da gamma, coma sempre.
5. **O seu valor, seguíndoa**, desde a 9.2, coma di o comentario. O que custaba era voltar da luz ao valor da canle: elevala ao inverso da gamma, unha potencia por canle e cobertura. Pero con máis cobertura a luz só vai cara á do texto, e o seu valor tamén, así que `value` empeza no do fondo e vai detrás dela. Se o texto é máis claro, sobe mentres a luz chega á menor do valor seguinte (`least`); se é máis escuro, baixa mentres a luz queda por debaixo da menor do seu; e nunca pasa do valor do texto. En toda a táboa son como moito 255 pasos por canle, e o resto, comparacións. Por exemplo, co branco sobre o negro e a gamma 1, a cobertura 128 dá unha luz de 0,502: `value` sobe ata 128, cuxa menor luz é 0,5, e non ata 129, cuxa menor luz é 0,504. `|=` pon cada canle no seu byte do píxel, que empezou a 0.
6. **Os dous extremos** son exactamente as dúas cores, sen erros de redondeo, coma di o comentario: un píxel sen cobertura é o fondo, e un cuberto enteiro, o texto.

**Os mesmos tons ca coas potencias**, salvo unha canle de cada 100 000 como moito, que queda a un paso: a súa luz cae no medio de dous valores, e deciden os últimos bits das potencias. Coa mestura lineal, ningunha. Compróbao `the_shades_are_the_ones_of_the_powers` ([Probas](#probas)).

**Unha vez por par de cores.** Da 8.2 á 9.1, só a táboa lineal, a do gamma 1, se facía sen potencias, mesturando as cores tal cal (`d6b4173`); desde a 9.2, ningunha as precisa, e ese camiño á parte desapareceu. [`Font`](#font-e-blending) garda as táboas dos últimos 64 pares, desde a 8.2 en dúas listas: as do texto e as lineais, as dos caracteres que debuxa meiga. Desde a subfase 8.3, sobre un fondo cunha cor por cada fila de píxeles, o texto non usa estas táboas, senón o [`Mixer`](#mixer-e-ink): cada fila tería o seu par, e a lista botaría os pares antes de voltar usalos ([ADR 0054 › Alternativas](../adr/0054-os-temas-e-a-aparencia.md#alternativas-consideradas)).

### `Mixer` e `Ink`

```rust
pub(crate) struct Mixer {
    contrast: f32,
    light: [f32; 256],
    value: Box<[u8]>,
}

pub(crate) struct Ink {
    pixel: u32,
    light: [f32; 3],
    coverage: [f32; 256],
}

const DARKEST: u32 = 0x3380_0000;
const STEP_BITS: u32 = 15;
const LIGHTEST: usize = ((0x3f80_0000 - DARKEST) >> STEP_BITS) as usize;

impl Mixer {
    pub(crate) fn new(blending: Blending) -> Self {
        let (gamma, contrast) = valid(blending);
        let light = std::array::from_fn(|value| (value as f32 / 255.0).powf(gamma));
        let value = (0..=LIGHTEST)
            .map(|index| {
                // The middle of the lights of each place.
                let bits = DARKEST + ((index as u32) << STEP_BITS) + (1 << (STEP_BITS - 1));
                let light = f32::from_bits(bits).min(1.0);
                // Inside 0..=1, so the conversion neither saturates nor wraps.
                (light.powf(1.0 / gamma) * 255.0).round() as u8
            })
            .collect();
        Self { contrast, light, value }
    }

    pub(crate) fn ink(&self, text: Rgb) -> Ink {
        Ink {
            pixel: pixel(text),
            light: self.light(text),
            coverage: coverages(text, self.contrast),
        }
    }

    pub(crate) fn light(&self, color: Rgb) -> [f32; 3] {
        [color.r, color.g, color.b].map(|value| self.light[usize::from(value)])
    }

    pub(crate) fn mix(&self, ink: &Ink, background: [f32; 3], coverage: u8) -> u32 {
        if coverage == 255 {
            return ink.pixel;
        }
        let a = ink.coverage[usize::from(coverage)];
        let channel = |index: usize| {
            let below = background[index];
            let light = below + (ink.light[index] - below) * a;
            // A light that is not positive is black, and the light is at most
            // 1: the place is in the table.
            let bits = if light > 0.0 { light.to_bits() } else { 0 };
            let place = (bits.saturating_sub(DARKEST) >> STEP_BITS) as usize;
            u32::from(self.value[place.min(LIGHTEST)])
        };
        channel(0) << 16 | channel(1) << 8 | channel(2)
    }
}
```

Desde a subfase 8.3. **Como se mestura o texto cun fondo que cambia dunha fila de píxeles á seguinte**, coma un degradado: igual ca o mestura [`Shades`](#blending-e-shades) cunha cor, pero sen unha táboa para cada par de cores, coma di o comentario ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 4). As contas caras da mestura son as potencias da gamma: o `Mixer` gárdaas en dúas táboas, que valen para calquera par de cores, tan finas que as súas cores son as das táboas de tons cun paso de canle como moito.

- **`light`**: cada valor dunha canle, de 0 a 255, elevado á gamma: a súa luz, coma di o comentario. As mesmas 256 potencias ca `light` en [`Gamma`](#blending-e-shades), que ata a 9.1 estaba en `Shades::new`.
- **`value`**: na outra dirección, o valor dunha canle para cada luz, elevada ao inverso da gamma, coma di o comentario. Unha luz é un `f32` entre 0 e 1, e a táboa non pode ter un sitio para cada un: o sitio dunha luz son os seus bits coma `f32` desde os de `DARKEST`, sen os 15 de abaixo da mantisa (`STEP_BITS`). Quedan o seu expoñente e os 8 bits de arriba da mantisa: 256 sitios para cada potencia de dous, así que o medio de cada sitio, onde se calcula o valor, queda a 1/512 de calquera luz del, coma di o comentario. Os bits dun `f32` positivo medran coma o número, así que os sitios van en orde; e as luces escuras, onde a gamma estira os valores, teñen sitios máis pequenos.
- **`DARKEST`**: os bits de 2⁻²⁴, a luz máis pequena que o `Mixer` distingue do negro, coma di o seu comentario; coa gamma 1, un paso dunha canle, 1/255, é máis de 65 000 veces máis. **`LIGHTEST`**: o sitio da luz 1, despois de 24 potencias de dous, de 2⁻²⁴ ata 1, con 256 sitios cada unha, 6 144; así que `value` ten 6 145 bytes.
- **`contrast`**: o contraste que deu `valid`, antes de reducilo coa luminosidade de cada cor do texto, que fai `ink`.
- **`Ink`**: o texto dun `Mixer`, coma di o comentario: o seu píxel, a luz das súas canles e, para cada cobertura dun glifo, canto del se mestura, co contraste da súa cor. É a parte de `Shades::new` que só depende do texto. Ocupa algo máis de 1 KB, e [`Font`](#font-e-blending) garda as das últimas cores do seu texto.

Paso a paso:

1. **`new`**: a gamma e o contraste de `valid`, coma en `Shades`, e as dúas táboas. `std::array::from_fn` fai o *array* de 256, chamando á *closure* con cada índice. Para cada sitio de `value`, os bits do medio das súas luces, coma di o comentario: os do principio do sitio, máis a metade dun (`1 << (STEP_BITS - 1)`); `f32::from_bits` fai deles o número, e `min(1.0)` deixa en 1 o do último sitio, o da luz 1, que pasaría del. O resultado está entre 0 e 1, coma di o outro comentario, así que `as u8` nin satura nin dá a volta. Son 256 potencias para `light` e 6 145 para `value`, unha vez por fonte e por mestura.
2. **`ink`**: o píxel e a luz das canles do texto; e, para cada unha das 256 coberturas, a cobertura reforzada co contraste, reducido coa luminosidade do texto. Desde a subfase 9.2 dáa [`coverages`](#blending-e-shades), a mesma función ca en `Shades::new`; ata entón, a mesma conta estaba tamén eiquí.
3. **`light`**: a luz das tres canles dunha cor, desde a táboa: a da cor das filas, que `Font` le unha vez por cada cor dun tramo de celas.
4. **`mix`**: o píxel de `ink` coa cobertura `coverage` sobre un fondo cuxas canles teñen a luz `background`, coma di o comentario. Con toda a cobertura, exactamente a cor do texto, coma en `Shades`. Se non, en cada canle, a luz do fondo máis a parte reforzada da cobertura do camiño ata a do texto, cunha resta, un produto e unha suma; e o valor da canle, o da táboa no sitio desa luz: os seus bits menos os de `DARKEST`, sen os 15 de abaixo. Coma di o comentario, unha luz que non é positiva é negro, cos bits a 0, e unha luz é como moito 1, así que o sitio está na táboa: `saturating_sub` leva as luces máis pequenas ca `DARKEST` ao primeiro, e `min`, por se o redondeo pasase de 1, deixa as outras no último. As tres canles xúntanse nun píxel coma os de [`pixel`](#pixel).

- **Cun paso de canle como moito.** As cores do `Mixer` son as das `Shades`, cunha diferenza de 1 como moito en cada canle, con todas as coberturas, coa mestura de meiga e coa máis forte de `config.toml`: compróbao `the_mixer_mixes_as_the_shades_within_a_step` ([Probas](#probas)). As potencias son as mesmas, calculadas unha vez, nas táboas.
- **Sen potencias ao mesturar.** Cada píxel leva unhas poucas sumas e produtos e unha lectura da táboa por canle, e non dúas potencias. Aínda así, mesturar cada píxel dun fotograma enteiro de texto custaba 2,6 veces o liso: por iso [`Font`](#font-e-blending) garda os píxeles de cada tramo de celas para as cores das súas filas, e queda nun 31 % máis.
- **`pub(crate)`**: só os usa `text.rs` ([`Font::draw_on`](#font-e-blending)), e non se publican.

### Probas

| Proba | Que comproba |
|---|---|
| `pixels_are_red_green_blue_from_the_high_byte` | A orde das canles: `pixel` dá `0x00RRGGBB`. |
| `rows_must_fit_in_the_memory` | `Canvas::new` acepta as filas que caben, tamén cun `stride` maior có ancho, e rexeita as que non. |
| `fill_is_cut_to_the_canvas_and_respects_the_stride` | Un rectángulo que sae polos lados enche só a parte de dentro, e os píxeles que sobran ao final de cada fila non se tocan. |
| `clipped_canvases_only_draw_inside_the_clip` | Un lenzo recortado, e outro recortado sobre el, só pintan os píxeles da intersección. |
| `regions_draw_from_their_own_corner_and_keep_the_clip` | Desde a subfase 2.3. Nun lenzo de 5 × 5, cun `stride` de 6 e recortado ás catro primeiras filas, a rexión das columnas 1 a 3 desde a fila 2 ata máis aló do final mide 3 × 3, e o seu recorte son as dúas filas que deixa o do lenzo, (0, 0, 3, 2). Enchela enteira, desde fóra dela, pinta só eses seis píxeles, desde a súa esquina: (0, 0) na rexión é (1, 2) no lenzo. A terceira fila da rexión, fóra do recorte, e os píxeles de arredor quedan como estaban, e fóra da rexión `get` non dá nada. Unha rexión fóra do lenzo mide 0 × 0, e non pinta nada. |
| `a_canvas_with_its_rows_in_another_order_draws_the_same` | Desde a subfase 9.2. Unha función, `draw`, fai nun lenzo de 12 × 10 todo o que debuxa un lenzo, recortado, nunha rexión e nunha rexión dela, coma di o comentario: `fill`, `fill_ground`, `outline`, `fill_rounded_over`, `tint`, `opaque`, `fill_rounded`, `draw_coverage` e `draw_colour`. Faino nun coas filas na súa orde, e noutro coas filas repartidas, sen orde, por dez das trece dunha memoria de 15 píxeles de ancho (`with_rows`): os dous quedan cos mesmos píxeles, dos que máis de 60 teñen algo, para que a comparación diga algo. E os que non son de ninguén, coma di o outro comentario, os das outras tres filas da memoria e os tres últimos de cada unha, quedan coma estaban. |
| `the_rows_of_a_canvas_must_be_its_rows_and_fit` | Desde a 9.2. Un lenzo de 8 × 3 nunha memoria de catro filas de 10 píxeles, sen os dous últimos: `with_rows` acepta as filas 3, 0 e 2, porque a última só necesita 8 píxeles. E rexeita unha táboa cunha fila de menos ou de máis, e as que teñen unha fila que non está na memoria, a 4 e a `u32::MAX`. O lenzo de `empty` acepta unha táboa sen filas, e segue sen ningún píxel. |
| `outline_draws_only_the_border` | `outline` pinta os 12 píxeles do bordo dun cadrado de 4 × 4, e nada dentro nin fóra. |
| `a_tint_veils_what_is_in_its_rectangle_inside_the_clip` | Desde a subfase 8.4, e desde `41f1c99` cun rectángulo que non empeza á esquerda e unha cor con verde. Nun lenzo de 4 × 4, cun `stride` de 6, coas dúas primeiras filas azuis, `below` (0x20, 0x80, 0xc0), e recortado ás tres últimas, un veo laranxa, `veil` (0xf0, 0x40, 0x10), de 51, un quinto do camiño, sobre un rectángulo que vai da columna 1 á 2, e desde a fila 0 ata máis aló do final (`tint`): o píxel (1, 0), na fila 0, fóra do recorte, e o (0, 1), á esquerda do rectángulo, quedan coma estaban; o (1, 1), azul, e o (2, 3), negro, van un quinto do camiño cara ao veo ([`Rgb::mix`](meiga-core.md#cratesmeiga-coresrccolorrs)), coma di o comentario: dentro do recorte, desde o lado esquerdo do rectángulo ata o dereito; e o (3, 1), á dereita do rectángulo, queda coma estaba. Os dous píxeles que sobran ao final da segunda fila, ata o `stride`, quedan a 0, coma di o comentario: non son de ninguén. E un veo de 0, sobre todo o lenzo, non cambia nada. |
| `an_empty_canvas_draws_nothing` | O lenzo baleiro non pinta nada. |
| `opaque_pixels_keep_their_colour_inside_the_clip` | Desde a subfase 8.6. Nun lenzo de 4 × 3, cun `stride` de 6, enchido de vermello e recortado ás dúas últimas filas, `opaque` sobre un rectángulo que vai da columna 1 á 2, e desde a fila 0 ata máis aló do final: o píxel (1, 0), na fila 0, fóra do recorte, e o (3, 1), á dereita do rectángulo, quedan coma estaban, co alfa a 0; o (1, 1) e o (2, 2) levan o alfa a 255, e seguen vermellos. Un `fill` sobre o (1, 1) déixao coma antes, transparente para DWM, coma di o comentario. E os dous píxeles que sobran ao final da segunda fila, ata o `stride`, quedan a 0, coma di o outro: non son de ninguén. |
| `rounded_corners_mix_the_colour_with_the_background_on_their_edge` | Desde a subfase 6.2. Un rectángulo branco de 10 × 8, desde a columna 6, coas esquinas de radio 3, sobre negro, nun lenzo de 16 × 8: compara cada píxel do lenzo co que ten que ter, calculado a man. O círculo de radio 3 deixa fóra o píxel da punta de cada esquina, e cobre 0,58 e 0,95 dos dous seguintes, polos seus dous lados: os grises 149 e 242 de 255 (`grey`, o branco sobre o negro con esa parte del). Os outros píxeles do rectángulo son brancos, tamén os dos lados entre as esquinas, e fóra del non se pinta nada. Así desde `717ed48`: ata entón, a proba usaba un rectángulo de 10 × 6, desde a esquina do lenzo, tan alto coma dous radios, e miraba uns poucos píxeles, e `cargo mutants` atopou que pasaba coa franxa da dereita, entre as esquinas, fóra do seu sitio ou baleira. |
| `rounded_corners_fit_in_the_rectangle_and_its_clip` | Desde a 6.2. Un radio máis grande ca a metade do lado máis curto é esa metade: 2, nun cadrado de 4 cun radio de 10, que deixa a punta de cada esquina en 97, a seguinte en 234 e o resto branco, sen ningún píxel como estaba; e tamén nos rectángulos de 4 × 8 e de 8 × 4, onde o lado máis curto é o ancho ou o alto, e un radio de 4 deixaría as esquinas como estaban: desde `717ed48`, porque `cargo mutants` atopou que, só con cadrados, a proba pasaba co radio cortado polo dobre dun lado, e non pola metade. Cun lado impar, 5 cun radio de 2, a columna e a fila do medio quedan enteiras. Sen radio, enche o rectángulo enteiro. E o recorte corta tamén as esquinas: un rectángulo de 10 × 6 cun radio de 3, recortado ás dúas primeiras columnas, só pinta nelas 10 píxeles, os 12 menos as dúas puntas das esquinas, e a esquina da dereita, fóra do recorte, queda como estaba. |
| `only_the_top_corners_of_a_tab_are_rounded` | Desde a subfase 8.3. Un rectángulo branco de 10 × 8 sobre negro, coas esquinas de arriba de radio 3 (`fill_rounded_top`): arriba, coma con todas, coma di o comentario, a punta de cada esquina queda negra e as dúas seguintes, polos seus dous lados, en 149 e en 242, á esquerda e á dereita; e desde a cuarta fila, todo branco, tamén as esquinas de abaixo. |
| `corners_over_the_canvas_mix_with_what_it_has` | Desde a 8.3. Un rectángulo branco de 16 × 8 coas esquinas de radio 3 sobre o que ten o lenzo (`fill_rounded_over`): á esquerda, un verde azulado, coas tres canles, e á dereita, azul, coma di o comentario. O bordo de cada esquina mestúrase co seu lado, coas mesmas partes ca sobre un fondo coñecido: a punta, nada, e as seguintes, 149 e 242, tamén na de abaixo á dereita; o medio, branco. E só dentro do recorte: recortado á primeira columna, pintada de vermello, un rectángulo azul deixa a punta vermella e mestura o píxel de debaixo co vermello, e o da segunda columna, fóra do recorte, queda coma estaba. Desde `633aed7`, polo que atopou `cargo mutants`, a cor da esquerda ten verde: ata entón era vermella, e unha copia que non lía o verde do lenzo pasaba. |
| `the_shades_are_the_ones_of_the_powers` | Desde a subfase 9.2, no sitio de `shades_without_gamma_are_the_ones_of_a_gamma_close_to_1`, que comparaba a táboa lineal, sen potencias, coa dunha gamma de 1,0001. Compara cada ton co que dan as potencias, que calcula a axuda `by_powers` coma o explica `Blending`. `differences` percorre 20 valores do texto e 20 do fondo, tres pares á vez, un en cada canle, coas coberturas de 1 a 254: 304 800 canles por mestura. Ningunha queda a máis dun paso, e conta as que quedan a un: coma di o seu comentario, a súa luz está no medio de dous valores, salvo polos últimos bits das potencias. Coa mestura lineal, a dos caracteres que debuxa meiga, ningunha; e coa de meiga, coa máis forte de `config.toml` e con outras tres, unha de cada 100 000 como moito. |
| `shades_go_from_the_background_to_the_text` | Os extremos da táboa son as dúas cores e, cunha mestura lineal, a cobertura 51 (o 20 %) dá o 20 % do camiño entre o azul e o branco: `(51, 51, 255)`. |
| `gamma_lightens_the_edges_and_contrast_darkens_those_of_dark_text` | Cun gamma de 2, o ton do medio é máis claro ca na mestura lineal, tanto no texto branco sobre negro coma no negro sobre branco. O contraste non cambia o texto branco e escurece o negro. Os valores sen sentido mestúranse como lineais: desde `633aed7`, polo que atopou `cargo mutants`, seis pares, coma di o comentario, unha gamma `NaN` cun contraste negativo, unha gamma 0, negativa e infinita, e un contraste `NaN` e infinito; ata entón, só o primeiro, que pasaba tamén cun `\|\|` no sitio do `&&` que mira a gamma. |
| `the_mixer_mixes_as_the_shades_within_a_step` | Desde a subfase 8.3. Cinco mesturas, a lineal, a de meiga, a máis forte de `config.toml` (a gamma 2,2 e o contraste 1), unha co contraste e a gamma 1, e unha sen sentido; e once cores, coma di o comentario: o negro, o branco, o vermello e o azul puros, un gris escuro, `(200, 100, 50)`, e o fondo e o texto de fraga, os extremos do seu degradado e o vermello da súa paleta. Para cada mestura e cada par de cores, o texto dun sobre o outro, as coberturas de 1 a 254 do [`Mixer`](#mixer-e-ink) dan as cores das `Shades` cunha diferenza de 1 como moito en cada canle; e toda a cobertura, exactamente a do texto. |
| `a_ground_of_rows_gives_each_row_its_colour` | Desde a 8.3. Tres cores desde a fila 2 ([`at`](#ground)): as filas 2, 3 e 4 teñen a súa; por riba da primeira, tamén na fila `i32::MIN`, a primeira, e por debaixo da última, tamén na `i32::MAX`, a última, coma di o comentario. Un fondo liso dá a súa cor en calquera fila, e un sen cores, negro. E na rexión dun lenzo tres filas máis abaixo (`below`), as filas −1 e 0 teñen as cores da 2 e da 3 do lenzo; un liso queda coma é. |
| `a_ground_fills_each_row_with_its_colour_inside_the_clip` | Desde a 8.3. Nun lenzo de 4 × 4, recortado ás tres últimas columnas das tres primeiras filas, `fill_ground` cun rectángulo das tres primeiras columnas, desde a fila 1 ata a 10, e catro cores desde a fila 0: só pinta as filas 1 e 2, coa súa cor, nas dúas columnas do medio; a fila 0 e a 3 quedan coma estaban. E cun fondo liso, enche coma `fill`. |
| `coverage_paints_only_the_pixels_with_ink_inside_the_clip` | Unha cela de 3 × 2 con tres píxeles con cobertura: só eses cambian, co seu ton. Debuxada outra vez, recortada polo `clip` e polo bordo do lenzo, só cambia a parte de dentro. |
| `coverage_outside_its_rows_draws_nothing` | Un rectángulo de tinta que sae da cobertura, ou unha cobertura de ancho 0, non debuxan nada. |
| `a_colour_goes_over_what_is_below_by_its_opacity` | Desde a subfase 8.1. Unha cor opaca tapa a de debaixo, e unha transparente déixaa coma estaba (`over`); o vermello á metade da súa opacidade sobre un azul opaco dá a metade de cada un, `0xFF80007F`; dúas capas á metade dan tres cuartos de opacidade, `0xC0`; e sobre un píxel do *framebuffer*, sen opacidade propia, a do resultado é a da cor de enriba, `0x80`. |
| `colour_goes_over_the_pixels_with_ink_inside_the_clip` | Desde a 8.1. Un glifo dunha fila de tres píxeles, vermello opaco, vermello á metade e nada, sobre un fondo azul escuro (`draw_colour`): o primeiro píxel queda vermello, `0x00FF0000`, co byte alto a 0; o segundo, a mestura, `0x00481018`; e o terceiro, co fondo. Recortado á segunda fila, só pinta o seu primeiro píxel, e o segundo, fóra do recorte, queda co fondo; e un rectángulo de tinta de dúas filas, nun glifo dunha, non debuxa nada. |
| `the_ink_of_a_glyph_goes_to_its_place_in_the_cell` | Desde `998c307`. Nun lenzo de 4 × 2, un glifo de tres píxeles de ancho, debuxado desde a columna 1, cuxa tinta, coma di o comentario, só está nos dous últimos píxeles da súa segunda fila, vermello opaco e vermello á metade (`draw_colour`, co rectángulo de tinta `(1, 1, 3, 2)`): van aos píxeles (2, 1) e (3, 1) do lenzo, o vermello, `0x00FF0000`, e a mestura co fondo, `0x00481018`; o (1, 1), o (2, 0) e o (3, 0) quedan co fondo. Unha tinta que non empeza no primeiro píxel do glifo vai ao seu sitio na cela. |

## `crates/meiga-render/src/error.rs`

```rust
#[derive(Debug)]
pub struct Error {
    kind: Kind,
}

enum Kind {
    Call {
        function: &'static str,
        cause: Option<Cause>,
    },
    NoFont(String),
}

enum Cause {
    Os(io::Error),
    Com(windows_core::Error),
}
```

Algo que o renderizador non puido facer: unha chamada a GDI ou a DirectWrite que fallou, ou fontes que non están instaladas. Desde a subfase 1.3 garda tamén a causa dos erros dos métodos COM. `Kind` e `Cause` son privados: os outros crates só ven a mensaxe (`Display`) e que é un erro (`std::error::Error`), e por iso o tipo pode cambiar por dentro sen tocalos.

| Construtor | Cando | Mensaxe |
|---|---|---|
| `last(function)` | Unha función de GDI fallou. Le o código de erro do fío (`GetLastError`), así que hai que chamalo xusto despois. Moitas funcións de GDI fallan sen deixar ningún código, e entón non se mostra: «*The operation completed successfully*» enganaría. | `BitBlt failed: …` ou `BitBlt failed` |
| `too_big(function)` | A función nin sequera se chega a chamar, porque o que tería que reservar non cabe na memoria, por exemplo un *framebuffer* de máis de 2 000 millóns de píxeles. `io::ErrorKind::OutOfMemory.into()` crea un erro dese tipo. | `CreateDIBSection failed: out of memory` |
| `com(function, error)` | Un método COM devolveu un erro. `windows_core::Error` garda o `HRESULT` e a súa descrición. | `IDWriteFactory::GetSystemFontCollection failed: … (0x8007000E)` |
| `no_font(families)` | Ningunha das familias pedidas está instalada. | `None of these fonts is installed: Cascadia Mono, Consolas.` |

- Na parte das chamadas a Windows, é igual ca o [`Error` de `meiga-win`](meiga-win.md#cratesmeiga-winsrcerrorrs). Os dous crates teñen o seu propio tipo porque non dependen un do outro.
- `call(function, cause)`, privada, constrúe os erros das chamadas para os tres primeiros construtores.

**Proba:** `messages_name_the_function_and_the_reason` comproba tres mensaxes: a dun erro de COM, co nome do método ao principio e o `HRESULT` ao final (`(0x8007000E)`); a das fontes que non están; e a dunha chamada sen causa.

## `crates/meiga-render/src/gdi.rs`

O *framebuffer* e a súa presentación na xanela. Desde a subfase 9.2, tamén o texto que se despraza: a táboa de filas, coa que as filas do *framebuffer* cambian de sitio sen mover os seus píxeles, e o contexto de dispositivo da xanela, que gardan os fotogramas, e que despraza o que a xanela xa mostra ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisións 1, 3, 4 e 8; [Tecnoloxías › Desprazar o texto](../tecnoloxias.md#96-desprazar-o-texto)). Xunto con `dwrite.rs`, é o único arquivo de `meiga-render` con `unsafe`. Os fragmentos son extractos, sen os comentarios `// SAFETY:`.

### `Fit` e `Surface`

```rust
pub enum Fit {
    Exact,
    Room,
}

pub struct Surface {
    dib: Dib,
    size: Size,
    rows: Vec<u32>,
}
```

- `Surface` é o *framebuffer*: os píxeles nunha [*DIB section*](#dib) e o tamaño en uso, que é o da xanela.
- **`rows`**, desde a subfase 9.2: a **táboa de filas**, que di en que fila da memoria está cada fila de píxeles, coma di o seu comentario, ou nada mentres están todas na súa orde. É o que cambia cando o texto se despraza ([A táboa de filas](#a-táboa-de-filas-move_rows-straighten-e-max_pieces)); o lenzo e as copias á xanela séguena.
- **`Fit`** di como se adapta a memoria a un tamaño novo:
  - `Exact`: exactamente ese tamaño, para non usar máis memoria da necesaria;
  - `Room`: se o tamaño novo cabe na memoria, mantense; se non, resérvase un cuarto máis en cada dirección. Mentres o usuario redimensiona a xanela co rato, chegan decenas de tamaños seguidos, e así non hai que reservar memoria en cada un.

```rust
pub fn resize(&mut self, size: Size, fit: Fit) -> Result<bool, Error> {
    let capacity = self.dib.capacity;
    let fits = size.width <= capacity.width && size.height <= capacity.height;
    let target = match fit {
        Fit::Exact if capacity == Dib::capacity_for(size) => None,
        Fit::Exact => Some(size),
        Fit::Room if fits => None,
        Fit::Room => Some(Size::new(
            with_room(size.width).max(capacity.width),
            with_room(size.height).max(capacity.height),
        )),
    };
    if let Some(target) = target {
        self.dib = Dib::new(target)?;
    }
    let moved = !self.rows.is_empty() && size != self.size;
    if target.is_some() || moved {
        self.rows.clear();
    }
    self.size = size;
    Ok(target.is_some() || moved)
}
```

- `target` é a memoria nova que hai que reservar, ou `None` se a actual vale. As ramas con `if` son **gardas**: a rama só se escolle se, ademais do patrón, se cumpre a condición.
- Con `Room`, a memoria nova nunca é máis pequena cá anterior en ningunha dirección (`max`): se a xanela medra en ancho e encolle en alto, non se perde o alto que xa había.
- Asignar `self.dib = Dib::new(target)?` destrúe a *DIB section* anterior (o seu `Drop`) despois de crear a nova. Se a nova non se pode crear, `?` devolve o erro e a anterior segue intacta.
- Devolve `true` se os píxeles se perderon, e hai que debuxar todo de novo: porque a memoria é nova ou, desde a subfase 9.2, porque había filas movidas e o tamaño é outro (`moved`). A táboa ten unha entrada por cada fila de píxeles do tamaño en uso, e noutro tamaño xa non vale: baléirase (`clear`), e as filas voltan á súa orde, pero os seus píxeles quedan onde estaban, no sitio doutras. Se o tamaño non cambia, nin a memoria, as filas seguen movidas, e non se perde nada.

```rust
pub fn canvas(&mut self) -> Canvas<'_> {
    let stride = self.dib.capacity.width as usize;
    let len = stride * self.dib.capacity.height as usize;
    let pixels = unsafe { slice::from_raw_parts_mut(self.dib.bits.as_ptr(), len) };
    // The size in use always fits in the memory, and so do the rows,
    // which are the ones of the size in use in another order.
    let canvas = Canvas::new(pixels, self.size, stride);
    let canvas = match self.rows.as_slice() {
        [] => canvas,
        rows => canvas.and_then(|canvas| canvas.with_rows(rows)),
    };
    match canvas {
        Some(canvas) => canvas,
        None => Canvas::empty(),
    }
}
```

O lenzo sobre os píxeles en uso.

- `slice::from_raw_parts_mut` crea unha porción de Rust a partir dun punteiro e dunha lonxitude: os píxeles da *DIB section*. É `unsafe` porque o compilador non pode saber se a memoria é válida. O comentario `// SAFETY:` do código explica por que o é: os píxeles existen mentres exista `self.dib`, e `&mut self` impide que outro código Rust os use mentres vive o lenzo. Tampouco os usa GDI: as únicas funcións que os len son as copias de `copy`, que rematan antes de voltar.
- O ancho da memoria é o `stride` do lenzo; o tamaño en uso pode ser menor.
- **As filas movidas**, desde a subfase 9.2: se a táboa ten algunha, o lenzo séguea ([`with_rows`](#canvas)); se está baleira (`[]`), é o de sempre, coas filas na súa orde. `and_then` só chama a `with_rows` se `new` deu un lenzo.
- **O último `match`**: se o lenzo non se puidese crear, debuxaríase nun baleiro en vez de parar. Non pasa, coma di o comentario: o tamaño en uso sempre cabe na memoria, e as filas da táboa son as do tamaño en uso, noutra orde.

```rust
pub fn present(&self, target: &WindowDc, rects: &[Rect]) -> Result<(), Error> {
    if rects.is_empty() {
        return Ok(());
    }
    self.copy(target.dc, rects)
}

pub fn paint(&self, dc: HDC, rect: Rect) -> Result<(), Error> {
    self.copy(dc, &[rect])
}
```

As dúas formas de levar os píxeles á xanela:

- **`present`**: cando meiga decide debuxar un fotograma, copia os rectángulos que cambiaron no contexto de dispositivo da xanela, `target` ([`WindowDc`](#windowdc-e-brush)). Desde a subfase 9.2 dállo quen chama, os fotogramas, que o gardan; ata entón, `present` pedíao con `GetDC` e soltábao con `ReleaseDC` cada vez: dúas chamadas ao núcleo de Windows, que cun *spinner* levaban o 14,7 % do que gastaba meiga ([Subfases › 9.1](../subfases/9.1-perfis.md)).
- **`paint`**: cando Windows pide pintar (`WM_PAINT`), copia o rectángulo que pide no contexto que deu `BeginPaint`.

```rust
/// The rows of pixels from `top`, before `bottom`, that are together in
/// the memory: the first one there, and how many.
fn run(&self, top: i32, bottom: i32) -> (i32, i32) {
    // Both are inside the size in use, which fits in an i32, and so do
    // the rows of the memory.
    match self.rows.get(top as usize..bottom as usize) {
        Some(rows) if !rows.is_empty() => {
            let together = rows
                .iter()
                .zip(rows[0]..)
                .take_while(|&(&row, next)| row == next)
                .count();
            (rows[0] as i32, together as i32)
        }
        _ => (top, bottom - top),
    }
}

/// Copies `rects`, cut to the size in use, to `target`.
fn copy(&self, target: HDC, rects: &[Rect]) -> Result<(), Error> {
    let bounds = Rect::from_size(self.size);
    let mut result = Ok(());
    for rect in rects {
        let area = rect.intersection(bounds);
        let mut top = area.top;
        while top < area.bottom && area.left < area.right {
            let (from, height) = self.run(top, area.bottom);
            let copied = unsafe {
                BitBlt(
                    target,
                    area.left,
                    top,
                    area.width() as i32,
                    height,
                    self.dib.dc,
                    area.left,
                    from,
                    SRCCOPY,
                )
            };
            if copied == 0 && result.is_ok() {
                result = Err(Error::last("BitBlt"));
            }
            top += height;
        }
    }
    // GDI can queue the copies and do them later. They read the pixels,
    // which the canvas can change as soon as this returns, so they must
    // be finished now.
    unsafe { GdiFlush() };
    result
}
```

- Cada rectángulo recórtase ao tamaño en uso, e cópiase ao mesmo sitio da xanela con **`BitBlt`** (*bit block transfer*): desde o contexto da *DIB section* ata o de destino, píxel a píxel (`SRCCOPY`).
- **Unha copia por anaco**, desde a subfase 9.2. `BitBlt` copia filas que van seguidas na memoria, e as dun rectángulo poden estar repartidas por ela. `run` di onde está na memoria a fila `top` (`from`) e cantas filas, desde ela, van seguidas alí, sen saír do rectángulo (`height`): é un **anaco**, que se copia dunha vez, e o bucle segue coa fila de despois. Sen filas movidas, un rectángulo é un só anaco, e leva unha copia, coma ata entón. Un rectángulo sen ancho ou sen alto non copia nada.
- **`run`** colle da táboa as filas de `top` a `bottom`. Coa táboa baleira, `get` dá `None`, e todas van seguidas, na súa orde. Se non, `zip(rows[0]..)` pon ao lado de cada unha a que tería se todas fosen seguidas desde a primeira, e `take_while` conta ata que unha non o é. Os `as` non perden nada, coma di o comentario: as filas están dentro do tamaño en uso, que cabe nun `i32`.
- Se unha copia falla, gárdase o primeiro erro e cópianse as demais igual.
- **`GdiFlush`.** GDI pode agrupar as operacións e facelas máis tarde. As copias len os píxeles, que o lenzo pode cambiar en canto `copy` volta: `GdiFlush` espera a que rematen todas, coma di o comentario. É o que fai seguro o `unsafe` de `canvas`.

```rust
pub fn mark(
    &self,
    target: &WindowDc,
    rects: &[Rect],
    color: Rgb,
    thickness: u32,
) -> Result<(), Error> { … }
```

Debuxa directamente na xanela, e non no *framebuffer*, o bordo de cada rectángulo, cunha brocha (`FillRect` para cada lado). Son as **marcas**, que se activan coa opción `--marks` de meiga (ata a subfase 1.6, coa tecla P): deixan ver que zonas presentou o último fotograma. Como non están no *framebuffer*, presentar de novo eses rectángulos bórraas. Desde a subfase 9.2, `mark` recibe o contexto da xanela, coma `present`; e coas marcas activadas, os fotogramas non desprazan a xanela, porque as marcas desprazaríanse con ela.

### A táboa de filas: `move_rows`, `straighten` e `MAX_PIECES`

```rust
/// The most pieces that the rows of a [`Surface`] can be in, each one with rows
/// that are together in the memory: a rectangle takes a copy for each one that
/// it covers. DWM knows what up to 16 copies of a frame change, and with more
/// it draws again the box of all of them, which can be the whole window (ADR
/// 0060). Two parts of the screen that scroll, one above the other, take 7:
/// each one two, and what is above, between and below them.
const MAX_PIECES: usize = 7;
```

```rust
/// Moves rows of text, of `height` rows of pixels each, one after the
/// other from the row of pixels `top`: each one takes the pixels that
/// the row `origin` of it had, and the ones without an origin, the ones
/// of the rows that no other took, on which they must be drawn. The
/// whole rows of pixels move, also what is on the sides of the text.
///
/// Returns `false` if the rows do not fit in the size in use, or two of
/// them have the same origin, or they would be in too many pieces in the
/// memory (`MAX_PIECES`): then everything must be drawn again, in order
/// ([`Surface::straighten`]).
pub fn move_rows(&mut self, top: u32, height: u32, origin: &[Option<u16>]) -> bool {
    let count = origin.len();
    let (top, height) = (top as usize, height as usize);
    let end = count
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_add(top));
    if height == 0 || end.is_none_or(|end| end > self.size.height as usize) {
        return false;
    }
    let mut taken = vec![false; count];
    for &from in origin.iter().flatten() {
        match taken.get_mut(usize::from(from)) {
            Some(taken) if !*taken => *taken = true,
            _ => return false,
        }
    }
    if self.rows.is_empty() {
        self.rows.extend(0..self.size.height);
    }
    // Each row without an origin takes the pixels of the row that was
    // below the one whose pixels the row above it takes, if no other
    // does: a new row among the ones that move goes with them, as the
    // current line of an editor, so that they stay in few pieces.
    let mut from: Vec<_> = origin.iter().map(|from| from.map(usize::from)).collect();
    for row in 1..count {
        if from[row].is_none()
            && let Some(below) = from[row - 1].map(|above| above + 1)
            && taken.get(below) == Some(&false)
        {
            taken[below] = true;
            from[row] = Some(below);
        }
    }
    // The others take the rows that are left, which are as many as them.
    let mut free = (0..count).filter(|&row| !taken[row]);
    let before = self.rows[top..top + count * height].to_vec();
    for (rows, from) in self.rows[top..].chunks_exact_mut(height).zip(from) {
        if let Some(from) = from.or_else(|| free.next()) {
            rows.copy_from_slice(&before[from * height..][..height]);
        }
    }
    let breaks = self.rows.windows(2).filter(|two| two[0] + 1 != two[1]);
    breaks.count() < MAX_PIECES
}

/// Puts the rows that [`Surface::move_rows`] moved back in their order,
/// in which copying them takes fewer calls: for when everything is drawn
/// again, because the pixels stay where they are.
pub fn straighten(&mut self) {
    self.rows.clear();
}
```

Desde a subfase 9.2, **mover filas de texto sen mover os seus píxeles** ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 1). Cando o texto se despraza, case todas as filas da pantalla teñen agora o que tiña outra, e xa está debuxado no *framebuffer*, noutro sitio. Mover os píxeles dunha xanela enteira custaba, nun banco, o 62 % do que custa debuxar o seu texto: máis da metade, coma di o comentario de `Surface`. Na táboa de filas só cambian uns poucos números ([Tecnoloxías › Desprazar o texto](../tecnoloxias.md#96-desprazar-o-texto)).

`move_rows` recibe onde empeza a primeira fila de texto (`top`) e canto mide cada unha (`height`), en filas de píxeles; e en `origin`, para cada fila de texto, de cal colle os píxeles: da que tiña antes o que ela ten agora, dela mesma, se queda onde está, ou de ningunha (`None`), se hai que debuxala enteira. Atópaas o terminal, que compara a pantalla coa de antes ([Código › meiga-core › `moves.rs`](meiga-core.md#cratesmeiga-coresrctermmovesrs)), e dállas os fotogramas ([Código › meiga › `frames.rs`](meiga.md#cratesmeigasrcframesrs)).

Por exemplo, tres filas de texto, de dúas filas de píxeles cada unha, cunha marxe dunha fila de píxeles por riba e outra por debaixo. Unha liña nova sóbeas unha fila, `move_rows(1, 2, &[Some(1), Some(2), None])`:

| Fila de píxeles | 0 | 1 e 2 | 3 e 4 | 5 e 6 | 7 |
|---|---|---|---|---|---|
| Que se ve nela | a marxe | a primeira fila de texto | a segunda | a terceira, nova | a marxe |
| Onde está na memoria, antes | 0 | 1 e 2 | 3 e 4 | 5 e 6 | 7 |
| Onde está na memoria, despois | 0 | 3 e 4 | 5 e 6 | 1 e 2 | 7 |

As dúas primeiras teñen agora os píxeles que tiñan debaixo, xa debuxados; e a terceira, os da primeira, que xa non quere ninguén: alí se debuxa a liña nova. Coa seguinte, a terceira irá ás filas 3 e 4 da memoria, e coa de despois, ás 5 e 6: as filas dan voltas na memoria coma nun **anel**, e unha parte da pantalla que se despraza queda, como moito, en dous anacos. Coas marxes, eiquí son catro.

Paso a paso, `move_rows`:

1. **Se caben.** As filas de píxeles de todas, `count × height`, desde `top`, teñen que caber no tamaño en uso. `checked_mul` e `checked_add` dan `None` se a conta desborda, e `is_none_or` toma iso tamén por non caber. Se non caben, ou se as filas non teñen alto, `false`, sen tocar a táboa.
2. **Cada orixe, unha vez.** `taken` apunta de que filas se collen os píxeles: como non se copian, non poden ir a dous sitios. Unha orixe repetida, ou que non é ningunha das filas, dá tamén `false`, sen tocar nada. `flatten` salta as filas sen orixe.
3. **A táboa**, a primeira vez: está baleira, e énchese con cada fila no seu sitio (`extend`). Desde entón, o lenzo e as copias pasan por ela.
4. **As filas sen orixe, coas que as rodean.** `from` empeza coas orixes, e o bucle complétao de arriba abaixo, desde a segunda fila, porque a primeira non ten ningunha enriba. Unha sen orixe colle os píxeles da que estaba debaixo da que colle a de enriba (`below`), se ninguén máis os colle, coma di o comentario: os que lle tocarían se se movese con ela. O bucle apúntaos en `taken` e en `from`, así que, se a seguinte tampouco ten orixe, segue por aí. `taken.get(below)` dá `None` se debaixo xa non había ningunha. `if … && let … && …` encadea as tres condicións (*let chains*, da edición 2024).
5. **As que quedan** collen, por orde, as filas que non colleu ninguén (`free`), que son tantas coma elas, coma di o outro comentario. É o que lle pasa á terceira do exemplo: a segunda colle os píxeles que eran dela, debaixo non había ningunha máis, e só queda libre a primeira.
6. **Os números.** `chunks_exact_mut(height)` parte a táboa, desde `top`, nas filas de píxeles de cada fila de texto, e `zip(from)` pon ao lado de cada unha a fila da que colle; como remata coa última do texto, o que hai por debaixo non cambia. `from.or_else(|| free.next())` é a que xa ten ou, se non, a seguinte das libres. Cada unha copia os números desa fila, e ningún píxel, desde `before`: unha copia desa parte da táboa, coma estaba antes, porque o bucle vai escribindo nela.
7. **Os anacos.** `windows(2)` dá cada par de filas seguidas, e `breaks`, os cortes: onde a de abaixo non segue na memoria á de enriba. Hai un anaco máis ca cortes; con máis de `MAX_PIECES`, `false`. A táboa xa cambiou, pero hai que debuxalo todo outra vez, en orde.

- **Por que coas que as rodean.** Un editor pode ter a liña actual noutra cor. Cando o seu texto se despraza, ela queda no seu sitio da pantalla, no medio das filas que se moven: hai que debuxala enteira, e tamén a fila á que foi o texto que tiña, que perde esa cor. Por exemplo, con cinco filas que soben unha e a liña actual na terceira, son novas a segunda, a terceira e a quinta. Collen os píxeles da terceira, da cuarta e da primeira, coma se se movesen todas, e a táboa queda en catro anacos, coas marxes. Se collesen as libres por orde, a primeira, a terceira e a cuarta, quedaría en sete.
- **Cantos anacos.** Nunha simulación, unha parte da pantalla que se despraza sempre a mesma distancia, cara arriba ou cara abaixo, queda en catro como moito, estea onde estea a liña actual, e dúas, en sete. Só con distancias distintas, e coa liña actual entre as primeiras filas da parte, pasa ás veces de sete.
- **`MAX_PIECES`**, sete: seis cortes como moito ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 4). Cada rectángulo que se presenta leva unha copia por cada anaco que cobre ([`copy`](#fit-e-surface)). DWM sabe que parte da xanela cambia con ata 16 copias por fotograma; con máis, compón outra vez a caixa que as contén todas, que pode ser a xanela enteira, coma di o comentario: abonda con que cambie tamén o polgar da barra de desprazamento, na outra punta. Dúas partes da pantalla que se desprazan, unha enriba da outra, precisan sete anacos: dous cada unha, e o que hai por riba, entre elas e por debaixo.
- **Con `false`**, os fotogramas compoñen a xanela enteira; e un fotograma que o compón todo chama antes a **`straighten`**, que baleira a táboa. As filas voltan á súa orde, na que copialas leva menos chamadas, coma di o comentario, pero os píxeles quedan onde están: só serve cando se vai debuxar todo outra vez.
- **De lado a lado.** Móvense filas enteiras de píxeles, tamén o que hai aos lados do texto, coma di o comentario: as marxes, que teñen todas a mesma cor, e a franxa da barra de desprazamento, que os fotogramas debuxan outra vez. Sobre o degradado dun tema, no que o fondo depende da fila, as filas non se moven.

### `Dib`

```rust
struct Dib {
    dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    bits: NonNull<u32>,
    capacity: Size,
}
```

A ***DIB section*** e o contexto de dispositivo en memoria no que está seleccionada. É dona dos dous, e destrúeos no seu `Drop`.

- `bits`: o punteiro aos píxeles. `NonNull` é un punteiro que nunca é nulo: o tipo xa o garante.
- `previous`: o *bitmap* que tiña o contexto antes, que hai que voltar seleccionar antes de destruír o noso.
- `capacity`: o tamaño da memoria. É polo menos 1 × 1 (`capacity_for`), porque GDI non crea *bitmaps* baleiros: unha xanela de 0 × 0 ten igual 1 píxel de memoria.

```rust
fn new(size: Size) -> Result<Self, Error> {
    let capacity = Self::capacity_for(size);
    let (Ok(width), Ok(height)) = (i32::try_from(capacity.width), i32::try_from(capacity.height))
    else {
        return Err(Error::too_big("CreateDIBSection"));
    };
    if (capacity.area()).checked_mul(4).and_then(|bytes| isize::try_from(bytes).ok()).is_none() {
        return Err(Error::too_big("CreateDIBSection"));
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    };
    let dc = unsafe { CreateCompatibleDC(ptr::null_mut()) };
    …
    let bitmap = unsafe { CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0) };
    …
    let previous = unsafe { SelectObject(dc, bitmap) };
    …
}
```

1. **Os límites.** GDI recibe o ancho e o alto como `i32`, e os bytes da memoria (4 por píxel) teñen que caber nun `isize`, o tamaño máximo dunha porción en Rust. Se non caben, devólvese `too_big` sen chamar a GDI.
2. **A descrición** (`BITMAPINFO`): 32 bits por píxel, sen compresión (`BI_RGB`). **O alto, negativo**: as filas van de arriba abaixo na memoria, como na xanela. Cun alto positivo, a primeira fila da memoria sería a de abaixo, unha herdanza dos formatos antigos.
3. **`CreateCompatibleDC(null)`**: un contexto de dispositivo en memoria, compatíbel coa pantalla. É o «sitio» desde o que copia `BitBlt`.
4. **`CreateDIBSection`** reserva a memoria dos píxeles e devolve o *bitmap* e, en `bits`, a dirección dos píxeles, que o programa pode escribir directamente. Sen arquivo de memoria compartida (`null`), a memoria é do proceso.
5. **`SelectObject`** pon o *bitmap* no contexto, e devolve o que había antes. Un contexto novo ten seleccionado un *bitmap* de 1 × 1, que se garda en `previous`.

Se algún paso falla, destrúese o que xa se creara e devólvese o erro, lido antes da limpeza para que non o cambie.

```rust
impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
```

GDI non permite borrar un *bitmap* mentres está seleccionado nun contexto: primeiro selecciónase o anterior, despois bórrase o *bitmap* e por último o contexto.

### `WindowDc` e `Brush`

```rust
/// The device context of a window, on which a [`Surface`] is presented,
/// released when it is dropped.
///
/// It is meant to be kept while the window lives, if its class has a device
/// context for each window (`CS_OWNDC`): it is always the same one, and
/// Windows keeps it up to date when the window moves or changes its size.
pub struct WindowDc {
    dc: HDC,
    window: HWND,
}

impl WindowDc {
    pub fn get(window: HWND) -> Result<Self, Error> {
        match dc_of(window) {
            dc if dc.is_null() => Err(Error::last("GetDC")),
            dc => Ok(Self { dc, window }),
        }
    }
    …
}

/// The device context of `window`, which is a handle to a window, not null,
/// for which it would be the one of the screen; or null.
fn dc_of(window: HWND) -> HDC {
    unsafe { GetDC(window) }
}

impl Drop for WindowDc {
    fn drop(&mut self) {
        unsafe { ReleaseDC(self.window, self.dc) };
    }
}

struct Brush(HGDIOBJ);
```

Dous ***guards*** (gardas): tipos pequenos que posúen un recurso de Windows e o liberan no seu `Drop`. Así non se pode esquecer liberalo, nin sequera se a función remata antes por un erro.

- **`WindowDc`**: o contexto de dispositivo da xanela, no que se presenta o *framebuffer*, coma di o comentario: `GetDC` préstao, e `ReleaseDC` devólveo. Desde a subfase 9.2 é público, e está feito para gardalo mentres viva a xanela ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 8): os fotogramas piden un co primeiro que presentan, e serve para todos; se Windows non colle un fotograma, por exemplo coa sesión desconectada, sóltano, e o seguinte pide outro ([Código › meiga › `frames.rs`](meiga.md#cratesmeigasrcframesrs)). Ata a 9.1, `present` e `mark` pedían un en cada chamada, e soltábano ao rematar.
- **Por que se pode gardar.** Cunha clase de xanela calquera, `GetDC` presta un contexto dunha reserva común, que hai que devolver axiña. A de meiga leva `CS_OWNDC` ([Código › meiga-win › `Window::create`](meiga-win.md#windowcreate)): a xanela ten un contexto só para ela, sempre o mesmo, e Windows manteno ao día cando a xanela se move ou cambia de tamaño, coma di o comentario ([Tecnoloxías › Desprazar o texto](../tecnoloxias.md#96-desprazar-o-texto)).
- **`get`** dá un erro se `GetDC` devolve un punteiro nulo: `dc if dc.is_null()` é unha rama cunha garda. A chamada está á parte, en **`dc_of`**, porque `get` é pública: un `HWND` é para Rust un punteiro, e Clippy non deixa que unha función pública lle pase a unha función `unsafe` un punteiro que recibiu (`not_unsafe_ptr_arg_deref`), porque non pode saber que `GetDC` acepta calquera *handle*, e que un *handle* non é unha dirección da memoria do proceso, coma di o seu `// SAFETY:`. E `window` ten que ser o *handle* dunha xanela, e non un nulo, coma di o outro comentario: cun nulo, `GetDC` non fallaría, senón que daría o contexto da pantalla enteira. Os fotogramas danlle o da xanela de meiga.
- **O seu `Drop`** solta o contexto. Se a xanela xa non existe, o seu contexto tampouco, e `ReleaseDC` non fai nada, coma di o comentario de `SAFETY`.
- **`Brush`**: unha brocha dunha cor sólida, para as marcas, que `CreateSolidBrush` crea e `DeleteObject` borra.

```rust
/// Moves what the window shows in `area` `by` rows of pixels down, or up
/// if it is negative, inside `area`: what goes out of it is lost, and
/// the rows that nothing comes to keep what they had, to be presented
/// next. It is Windows that copies the pixels, for less than what it
/// costs to present them again.
///
/// Returns whether it moved everything. If not, for example because
/// Windows does not have a part of the window, all of `area` must be
/// presented.
pub fn scroll(&self, area: Rect, by: i32) -> bool {
    // The rows that nothing comes to.
    let uncovered = if by < 0 {
        Rect {
            top: area.bottom.saturating_add(by),
            ..area
        }
    } else {
        Rect {
            bottom: area.top.saturating_add(by),
            ..area
        }
    };
    if by == 0 || !area.contains(uncovered) || uncovered == area {
        return false;
    }
    // A part of the window that Windows is about to ask to paint, as when
    // the window grows, does not have its pixels yet. They would scroll
    // out of that part, the only one that is going to be painted.
    if unsafe { GetUpdateRect(self.window, ptr::null_mut(), 0) } != 0 {
        return false;
    }
    let rect = RECT {
        left: area.left,
        top: area.top,
        right: area.right,
        bottom: area.bottom,
    };
    let mut update = RECT::default();
    let scrolled =
        unsafe { ScrollDC(self.dc, 0, by, &rect, &rect, ptr::null_mut(), &mut update) };
    let update = Rect::new(update.left, update.top, update.right, update.bottom);
    scrolled != 0 && uncovered.contains(update)
}
```

**`scroll`**, desde a subfase 9.2: **desprazar o que a xanela xa mostra** en `area`, `by` filas de píxeles cara abaixo, ou cara arriba se é negativo, sen saír dela, coma di o comentario ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 3). A táboa de filas só move as do *framebuffer*; a xanela ten a súa propia copia do que mostra, e nela as filas seguen onde estaban. Ou se presentan outra vez todas, ou se lle pide a Windows que mova as que xa ten, que custa menos: copia el os píxeles. Paso a paso:

1. **As filas ás que non chega nada** (`uncovered`): cara arriba, as últimas da área; cara abaixo, as primeiras. Quedan co que tiñan, e hai que presentalas despois. `saturating_add` non desborda con ningún `by`.
2. **Se non hai nada que mover**, `false`: sen movemento, cun tan grande que todo sae da área (`uncovered` é ela enteira), ou cun aínda maior (`uncovered` sae dela).
3. **Se Windows ten algo por pintar**, `false`. Cando a xanela medra, por exemplo, Windows está a punto de pedir que se pinte a parte nova, que aínda non ten os seus píxeles; se se desprazasen, sairían desa parte, a única que se vai pintar, coma di o comentario. `GetUpdateRect`, cun punteiro nulo, só di se hai unha parte así; o `0` (`FALSE`), que non borre o seu fondo.
4. **`ScrollDC`** despraza a área no contexto da xanela: nada en horizontal, e `by` en vertical. O primeiro `&rect` é o que se move, e o segundo, o recorte: fóra del non se pinta nada. O punteiro nulo é a rexión, que non se lle pide, e `update` recibe o rectángulo máis pequeno con todo o que hai que pintar despois.
5. **O resultado**: `true` se `ScrollDC` foi ben, e só hai que pintar as filas ás que non chegou nada (`uncovered.contains(update)`). Se `update` sae delas, hai algo que Windows non puido copiar, porque non ten esa parte da xanela: `false`, e hai que presentar a área enteira, coma di o comentario, porque o resto puido moverse.

- **Quen a chama.** Os fotogramas, se se moveu polo menos a metade das filas que cambiaron, e despois presentan o que falta; con `false`, a área enteira ([Código › meiga › `frames.rs`](meiga.md#cratesmeigasrcframesrs)).
- **DWM e o Escritorio remoto non saben que o texto se moveu:** reciben toda a parte que cambiou, coma se se presentase outra vez. Aínda así, por Escritorio remoto sae máis barato ca presentala, para meiga e tamén para eles; nos *runners* da CI, sen Escritorio remoto, case o mesmo ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 3).

### `colorref` e `with_room`

```rust
fn with_room(value: u32) -> u32 {
    value.saturating_add(value / 4)
}

const fn colorref(color: Rgb) -> COLORREF {
    color.r as u32 | (color.g as u32) << 8 | (color.b as u32) << 16
}
```

- `with_room`: un cuarto máis. `saturating_add` queda no máximo de `u32` en vez de desbordar.
- **`colorref`.** As brochas de GDI reciben as cores nun `COLORREF`, co vermello no byte máis baixo: `0x00BBGGRR`, o contrario ca os píxeles do *framebuffer*. `as u32` amplía cada canle de 8 a 32 bits, `<<` desprázaa 8 ou 16 bits á esquerda e `|` xúntaas. Estaba en `meiga-win` na subfase 1.1, para a brocha do fondo da xanela.

### Probas

Estas probas usan GDI de verdade, pero sen ningunha xanela: só *bitmaps* en memoria. As da subfase 9.2 usan unhas axudas: `paint` pinta unha `Surface` de xeito que cada píxel di de onde é, coa súa columna no vermello e a súa fila no verde (`colour`), e `painted` fai unha e píntaa así; `rows_of` di cal desas filas ten agora cada unha, e mira que a ten enteira; `copied` dá o que pinta unha `Surface` noutra baleira; e `target` fai un `WindowDc` co contexto en memoria doutra `Surface`, coma se fose o dunha xanela, nun `ManuallyDrop`, para que non se solte con `ReleaseDC`. Cunha xanela de verdade, [`check-scroll.ps1`](ferramentas.md#toolscheck-scrollps1) mira que, despois de desprazarse, mostra o que ten o *framebuffer*.

| Proba | Que comproba |
|---|---|
| `resize_with_room_keeps_the_memory_while_it_fits` | Con `Room`, a memoria medra un cuarto (de 420 × 300 a 525 × 375) e mantense mentres o tamaño cabe; con `Exact`, axústase ao tamaño. |
| `an_empty_size_still_has_memory` | Un tamaño de 0 × 0 ten 1 × 1 de memoria e un lenzo baleiro. |
| `the_canvas_draws_in_the_memory_that_gdi_copies` | O que debuxa o lenzo é o que copia `BitBlt`: pinta un rectángulo nun *framebuffer* e cópiao noutro, que o ten nos mesmos píxeles. Só se copia a parte do tamaño en uso. |
| `rows_that_moved_are_drawn_and_painted_where_they_are_now` | Desde a subfase 9.2. O exemplo da [táboa de filas](#a-táboa-de-filas-move_rows-straighten-e-max_pieces), nunha memoria máis ancha e máis alta ca o tamaño en uso, coma despois de redimensionar a xanela: `resize` con `Room` pasa a `Surface` de 4 × 7 a 5 × 8, e a memoria queda en 6 × 10. A proba comproba primeiro que é maior nas dúas direccións. Tres filas de texto soben unha, e a terceira, nova, colle os píxeles da primeira, coma di o comentario. O lenzo le cada fila onde está agora, e `Surface::paint` cópiaas así, a superficie enteira e unha parte que empeza e remata no medio das filas. O que se debuxa na fila nova cae nos píxeles que colleu, e as outras quedan coma estaban. E desde aí voltan baixar unha. |
| `rows_that_cannot_move_stay` | Desde a 9.2. `move_rows` di que non, e a táboa segue baleira, con filas que non caben, cunha orixe repetida, cunha que non é ningunha das filas, con filas sen alto e cun `top` de `u32::MAX`. E di que si con sete filas dun píxel, as que caben, que soben tres sitios e dan a volta. |
| `the_rows_that_move_stay_in_few_pieces` | Desde a 9.2. Seis casos: de que fila colle os píxeles cada unha de dez, cun 10 nas que non teñen orixe, e en cantos anacos quedan, como moito, coa de enriba e a de debaixo, coma di o comentario. Cada un repítese trinta veces, e `move_rows` di sempre que si. O texto dun editor sobe unha fila, coa liña actual no medio: ela e a de enriba son novas; baixa unha, con ela preto de arriba; sobe tres, con ela na primeira fila; e baixa tres, con ela na última: catro anacos. Dúas partes, cunha fila entre elas que queda, cara arriba e cara abaixo: sete. E o límite, xusto: dous pares de filas que cambian de sitio fan sete anacos, e di que si; tres, oito, e di que non. |
| `rows_go_back_to_their_order_when_everything_is_drawn_again` | Desde a 9.2. Con filas movidas, `resize` co mesmo tamaño déixaas onde están. `straighten` ponas en orde, e os píxeles quedan onde estaban: teñen que debuxarse, coma di o comentario. Outro tamaño tamén as perde, aínda que caiba na mesma memoria: `resize` dá `true`, e a táboa queda baleira; con outro máis, xa sen filas movidas, dá `false`. |
| `a_window_shows_what_is_presented_and_its_marks` | Desde a 9.2. Un rectángulo que se presenta (`present`) e a súa marca, un bordo verde dun píxel (`mark`): dentro do bordo están os píxeles da superficie, no bordo, o verde, e fóra, nada. |
| `a_window_scrolls_inside_an_area` | Desde a 9.2. `scroll` nunha área de 5 × 7 píxeles: dúas filas cara arriba, e as dúas últimas quedan co que tiñan; e tres cara abaixo, e quedan as tres primeiras. Fóra da área non cambia nada. Sen movemento, ou cun do alto da área ou máis, ata `i32::MIN` e `i32::MAX`, di que non; e tamén nunha área que sae dos píxeles por debaixo, porque as filas que virían de fóra hai que presentalas, coma di o comentario. |
| `colorref_stores_blue_green_red` | A orde das canles de `COLORREF`. Trocar o vermello e o azul é un erro habitual que só se notaría nunha cor rara. |

## `crates/meiga-render/src/dwrite.rs`

As fontes con DirectWrite: a fonte das celas, normal, negra ou cursiva; o tamaño dunha cela e onde van o subliñado e o riscado; e, desde a subfase 8.1, os glifos de cada grafema, coa forma que lles dá DirectWrite, colocados na súa caixa e rasterizados en grises ou, os emoji, nas súas cores ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md)). Ata a 7.3, cada cela debuxaba un carácter: o seu glifo na fonte das celas ou, se non o tiña, no que escollía o *fallback* do sistema. Desde a 8.4, as fontes poden ser tamén as instaladas mentres meiga corre, para a fonte que pide outra vez `config.toml` ([ADR 0055](../adr/0055-a-configuracion-completa.md), decisión 7). Desde a 9.2, as caras das últimas fontes que escolleu o *fallback* quedan vivas, para o seguinte carácter ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 6). Xunto con `gdi.rs`, é o único arquivo do crate con `unsafe`: os métodos COM precísano, aínda que o crate `windows` comprobe os `HRESULT` e leve a conta das referencias ([Tecnoloxías › COM e o crate `windows`](../tecnoloxias.md#28-com-e-o-crate-windows)). Os fragmentos son extractos, sen os comentarios `// SAFETY:` nin algúns `map_err`.

O camiño dun grafema, desde a 8.1: [`shape`](#a-forma-dun-grafema-shape-scripts-e-run) dálle forma, cos seus glifos e onde vai cada un ([`Shaped`](#shaped-run-e-place)); [`place`](#rasterizar-rasterize-box_size-place-e-ink) di onde van na súa caixa, dunha cela ou de dúas; e [`rasterize`](#rasterizar-rasterize-box_size-place-e-ink) escribe a súa cobertura, en grises, ou [`rasterize_colour`](#a-cor-rasterize_colour-e-paint_layers), as súas capas de cor. Quen o fai, unha vez por grafema, é [`Font`](#font-e-blending), que garda o resultado nas súas cachés.

### `FontSystem`

```rust
const EMOJI_FAMILY: &str = "Segoe UI Emoji";

const MAX_FACES: usize = 32;

#[derive(Clone)]
pub struct FontSystem {
    factory: IDWriteFactory2,
    collection: IDWriteFontCollection,
    fallback: IDWriteFontFallback,
    analyzer: IDWriteTextAnalyzer,
    emoji: HSTRING,
    locale: Rc<[u16]>,
    faces: Rc<RefCell<Vec<FallbackFace>>>,
}

struct FallbackFace {
    font: IDWriteFont3,
    face: IDWriteFontFace,
    colour: bool,
}
```

DirectWrite e as fontes do sistema, que comparten todas as fontes ([`Typeface`](#typeface)). Créase unha vez, porque ler a lista das fontes instaladas leva uns milisegundos; desde a subfase 8.4, outra vez, coas fontes instaladas despois, cando a relectura de `config.toml` cambia a fonte do terminal (`with_new_fonts`, máis abaixo).

- `factory`: a factoría compartida de DirectWrite, a do proceso, coas súas cachés (`DWRITE_FACTORY_TYPE_SHARED`). `IDWriteFactory2`, de Windows 8.1, é a que ten o *fallback* do sistema, o antialiasing en grises en `CreateGlyphRunAnalysis` e, o que usa meiga desde a subfase 8.1, as capas de cor dos glifos (`TranslateColorGlyphRun`).
- `collection`: as fontes instaladas.
- `fallback`: o *fallback* do sistema, que di que fonte instalada ten os caracteres que lle faltan á das celas.
- **`analyzer`**, desde a 8.1: o analizador do texto de DirectWrite, `IDWriteTextAnalyzer`, que dá forma aos grafemas: os sistemas de escritura dun texto (`AnalyzeScript`), os seus glifos nunha fonte (`GetGlyphs`) e onde vai cada un (`GetGlyphPlacements`), coma di o seu comentario.
- **`emoji`**, desde a 8.1: a familia dos emoji de Windows, Segoe UI Emoji, desde Windows 8.1, coma di o comentario de `EMOJI_FAMILY`, nun `HSTRING`, o texto en UTF-16 que recibe o *fallback*. É a que proba primeiro o *fallback* para un grafema con VS16 ([`shape`](#a-forma-dun-grafema-shape-scripts-e-run)).
- `locale`: a configuración rexional do usuario, como `gl-ES`, en UTF-16 e co nulo final. O *fallback* úsaa para escoller entre fontes: os ideogramas CJK debúxanse distinto en chinés e en xaponés. Desde a 8.1, recíbena tamén `GetGlyphs` e `GetGlyphPlacements`: os glifos dun texto, e onde van, poden depender da súa lingua. `Rc<[u16]>` é un texto compartido: as copias do `FontSystem` non o copian, só suman 1 ao seu contador.
- **`faces`**, desde a subfase 9.2: as últimas fontes que o *fallback* escolleu por primeira vez, nesa orde, coma di o comentario: a de chegada, e non a de uso ([`fallback_face`](#fontsystem), máis abaixo). De cada unha, **`FallbackFace`** ten a fonte, para recoñecela; a súa **cara**, `IDWriteFontFace`, coa que DirectWrite lle dá forma ao texto e debuxa os seus glifos ([Tecnoloxías › DirectWrite](../tecnoloxias.md#27-directwrite-fontes-e-glifos)); e se ten glifos en cor. Garda 32 como moito (**`MAX_FACES`**), máis ca as do texto dunha pantalla nos seus catro estilos, coma di o seu comentario. As copias do `FontSystem` comparten a mesma lista, coma o texto de `locale` (`Rc`), e `RefCell` deixa cambiala aínda que só se teña `&self`: comproba ao correr, e non ao compilar, que ninguén máis a usa mentres tanto.
- `#[derive(Clone)]`: clonalo fai `AddRef` nos obxectos COM, catro desde a 8.1, e suma 1 aos contadores do que se comparte. Cada `Typeface` garda a súa copia.

```rust
pub fn new() -> Result<Self, Error> {
    Self::with_fonts(false)
}

pub fn with_new_fonts() -> Result<Self, Error> {
    Self::with_fonts(true)
}

fn with_fonts(installed: bool) -> Result<Self, Error> {
    let factory: IDWriteFactory2 = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }
        .map_err(|error| Error::com("DWriteCreateFactory", error))?;
    let mut collection = None;
    unsafe { factory.GetSystemFontCollection(&mut collection, installed) }
        .map_err(|error| Error::com("IDWriteFactory::GetSystemFontCollection", error))?;
    let collection = collection.ok_or_else(|| {
        Error::com("IDWriteFactory::GetSystemFontCollection", windows_core::Error::from_hresult(E_FAIL))
    })?;
    let fallback = unsafe { factory.GetSystemFontFallback() }
        .map_err(|error| Error::com("IDWriteFactory2::GetSystemFontFallback", error))?;
    let analyzer = unsafe { factory.CreateTextAnalyzer() }
        .map_err(|error| Error::com("IDWriteFactory::CreateTextAnalyzer", error))?;
    Ok(Self {
        factory,
        collection,
        fallback,
        analyzer,
        emoji: HSTRING::from(EMOJI_FAMILY),
        locale: user_locale(),
        faces: Rc::default(),
    })
}

pub fn monospaced_families(&self) -> Vec<String> {
    let count = unsafe { self.collection.GetFontFamilyCount() };
    (0..count)
        .filter_map(|index| monospaced_family(&self.collection, index))
        .collect()
}
```

- **Tres funcións**, desde a subfase 8.4, coma din os seus comentarios: ata entón, todo estaba en `new`, que é agora `with_fonts(false)` e fai o mesmo ca antes. **`with_new_fonts`** é `new` coas fontes instaladas mentres meiga corre, que DirectWrite busca nese momento: para unha fonte que `config.toml` pide outra vez ([ADR 0055](../adr/0055-a-configuracion-completa.md), decisión 7). As tabs de `meiga` fan con ela a fonte do terminal cando a relectura de `config.toml` pide outra familia ou outro tamaño, ou cando a familia de antes non estaba instalada, e pode estalo agora ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)); a barra, os menús, o explorador e as descricións emerxentes seguen coa súa fonte. Desde a 10.1, faina tamén a páxina de configuración, cando abre a lista das fontes ([ADR 0066](../adr/0066-a-paxina-de-configuracion.md), decisión 10; [Código › meiga › `settings.rs`](meiga.md#cratesmeigasrcsettingsrs)). **`with_fonts`**, privada, fai o `FontSystem` coas fontes do sistema, coma di o seu comentario: tamén coas instaladas mentres corre o programa, se `installed`, o que tarda máis. Ao arrancar non fai falta: a primeira colección xa ten as fontes instaladas ata entón.
- `DWriteCreateFactory` é xenérica no tipo da interface que devolve: `let factory: IDWriteFactory2` fai que pida esa versión.
- `GetSystemFontCollection` devolve a colección nun parámetro de saída, un `Option`. O segundo argumento, desde a 8.4 `installed`, di se mira agora se se instalaron fontes mentres corre o programa, coma di o comentario de `SAFETY`: `new` non o mira, coma ata entón, e `with_new_fonts` si. Se a colección voltase baleira sen ningún erro, que non debería pasar, o erro é `E_FAIL`.
- **`CreateTextAnalyzer`**, desde a 8.1, crea o analizador; coma `GetSystemFontFallback`, non recibe nada.
- Cada erro leva o nome do método, para saber cal fallou.
- **`faces`**, desde a subfase 9.2, empeza baleira: cada `FontSystem` novo, tamén o de `with_new_fonts`, garda as súas.
- **`monospaced_families`**, desde a subfase 10.1: as familias instaladas que poden ter as celas, para a lista da páxina de configuración ([ADR 0066](../adr/0066-a-paxina-de-configuracion.md), decisión 10), sen ningunha orde, coma di o seu comentario: pona o programa. `GetFontFamilyCount` di cantas ten a colección, e [`monospaced_family`](#funcións-auxiliares) mira unha, e dá o seu nome se vale. Mirar unha fonte de cada familia leva o seu tempo, da orde de cen milisegundos a primeira vez, así que só se fai ao abrir esa lista, e non ao arrancar.

```rust
/// The face of `font`, which the fallback chose, and whether it has
/// glyphs in colour. The face is the same one each time: DirectWrite
/// reads the tables with which it shapes the text of a face (OpenType)
/// the first time that it needs them, and forgets them with the face, so
/// with a new one for each character it read them again each time, most
/// of what a glyph of another font cost (subphase 9.2).
fn fallback_face(&self, font: &IDWriteFont) -> Result<(IDWriteFontFace, bool), Error> {
    let mut faces = self.faces.borrow_mut();
    let known = |known: &&FallbackFace| unsafe { known.font.Equals(font) }.as_bool();
    if let Some(known) = faces.iter().find(known) {
        return Ok((known.face.clone(), known.colour));
    }
    let face = unsafe { font.CreateFontFace() }
        .map_err(|error| Error::com("IDWriteFont::CreateFontFace", error))?;
    let colour = is_colour(font);
    // Every font is an IDWriteFont3 since Windows 10. If one were not,
    // it would only cost a new face each time.
    if let Ok(font) = font.cast() {
        // The oldest one goes away. If the text still uses it, it comes
        // back with a new face, which is only read again once.
        if faces.len() == MAX_FACES {
            faces.remove(0);
        }
        faces.push(FallbackFace {
            font,
            face: face.clone(),
            colour,
        });
    }
    Ok((face, colour))
}
```

Desde a subfase 9.2, **a cara dunha fonte que escolleu o *fallback***, e se ten glifos en cor ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 6): a mesma cada vez, coma di o comentario. Para darlle forma a un texto, DirectWrite le as táboas de OpenType da fonte a primeira vez que as precisa, e esquéceas cando se solta a cara. Ata a 9.1, [`shape`](#a-forma-dun-grafema-shape-scripts-e-run) facía unha cara nova para cada carácter que non ten a fonte das celas, e soltábaa: DirectWrite lía as táboas outra vez para o seguinte, e era a maior parte do que custaba un glifo doutra fonte. Na saída masiva das medicións, que ten texto en chinés, en xaponés e en coreano, era case a metade do que levaba debuxala a primeira vez ([Tecnoloxías › Desprazar o texto](../tecnoloxias.md#96-desprazar-o-texto)). Paso a paso:

1. **Se xa a ten**, dá esa. [`IDWriteFont3::Equals`](https://learn.microsoft.com/en-us/windows/win32/api/dwrite_3/nf-dwrite_3-idwritefont3-equals) di se dous obxectos COM son a mesma fonte; comparar os seus punteiros só diría se son o mesmo obxecto. `clone` só suma unha referencia á cara.
2. **Se non**, faina (`CreateFontFace`), e mira se a fonte ten glifos en cor ([`is_colour`](#funcións-auxiliares)), que así se pregunta unha vez, e non en cada grafema.
3. **E gárdaa ao final** da lista. `cast` pídelle á fonte a interface `IDWriteFont3`, a que ten `Equals`. Coma di o comentario, téñena todas desde Windows 10; se algunha non a tivese, só custaría unha cara nova cada vez, coma antes.
4. **Se xa hai 32**, sae antes a máis antiga: a que chegou primeiro, aínda que o texto a siga usando, porque atopala na lista (o paso 1) non a cambia de sitio. Coma di o outro comentario, se se usa outra vez, volta cunha cara nova, da que só hai que ler as táboas unha vez máis.

- **Nada máis cambia.** Coa mesma cara, os glifos, os seus avances e os seus desprazamentos son os mesmos ca cunha nova: compróbao `a_face_that_was_used_shapes_as_a_new_one` ([Probas](#probas-2)).
- **As fontes das celas** non pasan por eiquí: cada [`Typeface`](#typeface) xa garda a súa cara.

```rust
fn user_locale() -> Rc<[u16]> {
    let mut name = [0; LOCALE_NAME_MAX_LENGTH];
    let len = unsafe { GetUserDefaultLocaleName(&mut name) };
    match usize::try_from(len) {
        Ok(len @ 2..=LOCALE_NAME_MAX_LENGTH) => name[..len].into(),
        _ => "en-US\0".encode_utf16().collect(),
    }
}
```

- `GetUserDefaultLocaleName` escribe o nome nun búfer do tamaño máximo, 85 caracteres (`LOCALE_NAME_MAX_LENGTH`), e devolve a súa lonxitude co nulo, ou 0 se falla.
- `len @ 2..=…`: o patrón comproba que a lonxitude está no rango e dálle o nome `len`. Polo menos 2: un carácter e o nulo.
- Se falla, `en-US`.

### `Typeface`

```rust
pub struct Typeface {
    system: FontSystem,
    family: String,
    family_name: HSTRING,
    weight: DWRITE_FONT_WEIGHT,
    style: DWRITE_FONT_STYLE,
    face: IDWriteFontFace,
    em: f32,
    cell: Size,
    baseline: f32,
    decorations: Decorations,
    texture: Vec<u8>,
}
```

Unha fonte para as celas dunha grella, a un tamaño, a un DPI e nun estilo (normal, negra, cursiva ou negra cursiva): o tamaño da cela, onde está a liña base, onde van o subliñado e o riscado e a cobertura dos seus glifos; e, desde a subfase 8.1, a forma de cada grafema, onde van os seus glifos e, nos emoji, as súas capas de cor.

| Campo | Que garda |
|---|---|
| `system` | A súa copia do [`FontSystem`](#fontsystem). |
| `family` e `family_name` | A familia que se atopou, como texto de Rust e como `HSTRING` (UTF-16, para o *fallback*). |
| `weight` e `style` | Desde a subfase 1.6, o peso (normal ou negra) e o estilo (normal ou cursiva) da fonte, que usa tamén o *fallback*. |
| `face` | A cara da fonte: a da familia máis parecida a ese peso e a ese estilo, co ancho normal. |
| `em` | O tamaño do em, en píxeles. |
| `cell` | O tamaño dunha cela, en píxeles. |
| `baseline` | A distancia desde o alto da cela ata a liña base, en píxeles. |
| `decorations` | Desde a 1.6, onde van o subliñado e o riscado na cela ([`Decorations`](#line-e-decorations)). |
| `texture` | A textura do último glifo, que se garda para rasterizar o seguinte sen reservar memoria. |

```rust
pub fn new(system: &FontSystem, families: &[&str], points: f32, dpi: u32) -> Result<Self, Error> {
    let (weight, style) = (DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL);
    let Some((family, face)) = families.iter().find_map(|&name| find(system, name, weight, style)) else {
        return Err(Error::no_font(families));
    };
    let em = points * dpi as f32 / 72.0;
    let metrics = font_metrics(&face);
    let units = em / f32::from(metrics.designUnitsPerEm.max(1));
    let ascent = f32::from(metrics.ascent) * units;
    let descent = f32::from(metrics.descent) * units;
    let half_gap = f32::from(metrics.lineGap) * units / 2.0;
    let baseline = (ascent + half_gap).round();
    let height = (baseline + descent + half_gap).round();
    let advance = glyph_index(&face, '0')
        .and_then(|glyph| advance(&face, glyph, em))
        .unwrap_or(em / 2.0);
    let cell = Size::new(advance.round().max(1.0) as u32, height.max(1.0) as u32);
    let decorations = decorations(&metrics, units, baseline, cell);
    Ok(Self { … })
}
```

1. A primeira familia da lista que estea instalada, coa súa fonte normal: o peso normal e sen inclinar. `find_map` percorre a lista ata que `find` dá algo. Se non hai ningunha, o erro `NoFont`.
2. O em en píxeles: `puntos × DPI / 72` ([Tecnoloxías › DirectWrite](../tecnoloxias.md#27-directwrite-fontes-e-glifos)).
3. As métricas pásanse de unidades de deseño a píxeles. `max(1)` evita dividir entre 0 cunha fonte estragada.
4. A liña base redondéase primeiro, e o alto despois: así o descenso cabe enteiro debaixo dela.
5. O ancho é o avance do `0`. Se a fonte non o tivese, a metade do em.
6. A cela mide polo menos 1 × 1. Os valores son números positivos pequenos, así que as conversións a `u32` son exactas.
7. Onde van o subliñado e o riscado, coas mesmas métricas, os mesmos `units` e a liña base xa redondeada ([`Line` e `Decorations`](#line-e-decorations)).

Cascadia Mono a 12 puntos dá celas de 9 × 19 píxeles ao 100 %, de 12 × 24 ao 125 % e de 14 × 28 ao 150 %.

```rust
pub fn styled(&self, bold: bool, italic: bool) -> Result<Self, Error> {
    let weight = if bold { DWRITE_FONT_WEIGHT_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL };
    let style = if italic { DWRITE_FONT_STYLE_ITALIC } else { DWRITE_FONT_STYLE_NORMAL };
    let (_, face) = find(&self.system, &self.family, weight, style)
        .ok_or_else(|| Error::no_font(&[self.family.as_str()]))?;
    Ok(Self {
        system: self.system.clone(),
        family: self.family.clone(),
        family_name: self.family_name.clone(),
        weight,
        style,
        face,
        em: self.em,
        cell: self.cell,
        baseline: self.baseline,
        decorations: self.decorations,
        texture: Vec::new(),
    })
}
```

**Outra fonte da mesma familia**, desde a subfase 1.6: a negra (`bold`), a cursiva (`italic`) ou a negra cursiva, para as mesmas celas.

- **A fonte.** O peso da negra é 700 (`DWRITE_FONT_WEIGHT_BOLD`), e o da normal, 400; o estilo da cursiva é `DWRITE_FONT_STYLE_ITALIC`. `find` busca na familia a fonte máis parecida a ese peso e a ese estilo ([Tecnoloxías › DirectWrite](../tecnoloxias.md#27-directwrite-fontes-e-glifos)). Cascadia Mono e Consolas teñen negra e cursiva de verdade; se unha familia non as ten, a súa cara simúlaas: DirectWrite engrosa os contornos ou inclínaos.
- **As mesmas celas.** A cela, a liña base, o em e as liñas cópianse da fonte normal, desde a que se crea, en vez de calculalos coas métricas da nova. Así os catro estilos encaixan na mesma grella: o texto normal e o negro dunha liña apóianse na mesma liña base, e o subliñado non cambia de altura nin de grosor entre eles. Se a negra dunha familia avanzase outro ancho, [`place`](#rasterizar-rasterize-box_size-place-e-ink) centraría os seus glifos na cela, coma os do *fallback*. A cursiva inclínase cara á dereita, e o que saia da cela córtase, coma en calquera glifo da fonte das celas ([ADR 0010](../adr/0010-texto-con-directwrite.md)); desde a 8.1, os do *fallback* que non caben redúcense.
- `self.system.clone()` só fai `AddRef` nos obxectos COM e suma 1 ao contador da configuración rexional, e a textura empeza baleira: cada fonte ten a súa.
- Se `find` non dá nada, o erro é o de `no_font`, coa familia. Quen chama decide que facer: [`Font`](#font-e-blending) debuxa ese estilo coa fonte normal.

### A forma dun grafema: `shape`, `scripts` e `run`

```rust
pub fn shape(&self, text: &str) -> Result<Shaped, Error> {
    let mut chars = text.chars();
    if let (Some(c), None) = (chars.next(), chars.next())
        && let Some(glyph) = glyph_index(&self.face, c)
    {
        let advance = advance(&self.face, glyph, self.em).unwrap_or(0.0);
        return Ok(Shaped {
            runs: vec![Run {
                face: self.face.clone(),
                em: self.em,
                x: 0.0,
                glyphs: vec![glyph],
                advances: vec![advance],
                offsets: vec![DWRITE_GLYPH_OFFSET::default()],
            }],
            advance,
            fallback: false,
            colour: false,
        });
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    let len = u32::try_from(units.len())
        .map_err(|_| Error::too_big("IDWriteTextAnalyzer::AnalyzeScript"))?;
    let emoji = text.contains(EMOJI_PRESENTATION);
    let primary = !emoji && text.chars().all(|c| glyph_index(&self.face, c).is_some());
    let family = if emoji { &self.system.emoji } else { &self.family_name };
    let source: IDWriteTextAnalysisSource = Text {
        text: units.clone(),
        locale: self.system.locale.to_vec(),
    }
    .into();
    let mut shaped = Shaped { runs: Vec::new(), advance: 0.0, fallback: false, colour: false };
    let mut position = 0;
    while position < len {
        let rest = len - position;
        let (mapped, face, em) = if primary {
            (rest, self.face.clone(), self.em)
        } else {
            let (mut mapped, mut font, mut scale) = (0, None, 1.0);
            unsafe {
                self.system.fallback.MapCharacters(
                    &source,
                    position,
                    rest,
                    &self.system.collection,
                    family,
                    self.weight,
                    self.style,
                    DWRITE_FONT_STRETCH_NORMAL,
                    &mut mapped,
                    &mut font,
                    &mut scale,
                )
            }
            .map_err(…)?;
            let mapped = mapped.clamp(1, rest);
            match font {
                Some(font) => {
                    let (face, colour) = self.system.fallback_face(&font)?;
                    shaped.fallback = true;
                    shaped.colour |= colour;
                    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
                    (mapped, face, self.em * scale)
                }
                // No font has them: the glyph of the missing characters.
                None => (mapped, self.face.clone(), self.em),
            }
        };
        for (start, length, script) in self.scripts(&source, position, mapped)? {
            let end = start.saturating_add(length).min(len);
            let Some(text) = units.get(start as usize..end as usize) else {
                continue;
            };
            let mut run = self.run(text, &face, em, &script)?;
            run.x = shaped.advance;
            shaped.advance += run.advances.iter().sum::<f32>();
            shaped.runs.push(run);
        }
        position += mapped;
    }
    Ok(shaped)
}
```

Desde a subfase 8.1 ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md)). **A forma de `text`**, un grafema: os seus glifos, en que fontes e onde vai cada un, coma di o comentario. O grafema chega xa partido, do terminal ou dos textos da interface ([Código › meiga-core › `text.rs`](meiga-core.md#cratesmeiga-coresrctextrs)): `shape` non o parte, só lle dá forma. Paso a paso:

1. **Un carácter da fonte das celas**: o seu glifo, tal cal, sen o analizador nin o *fallback*, nun `Run` dun glifo, co seu avance, ou 0 se a fonte non o dá, e sen desprazamento. O ASCII, e todo o que ten Cascadia Mono, debúxase coma ata a 7.3: cada letra só custa o seu glifo e o seu avance (`glyph_index` e `advance`). `let … && let …` encadea as dúas condicións: que o texto sexa un carácter, e que a fonte o teña.
2. **O texto en UTF-16**, a codificación de Windows. A súa lonxitude cabe nun `u32`, coma piden as funcións de DirectWrite, porque o grafema dunha cela, o que se debuxa, ten como moito 32 caracteres (`MAX_CLUSTER`, de `meiga_core::text`); se non cupese, o erro sería `too_big`.
3. **Que fonte se prefire.** Cun VS16 (U+FE0F, `EMOJI_PRESENTATION`, de `meiga_core::grapheme`), que pide un emoji, a dos emoji, `emoji`, tamén para os caracteres que ten a fonte das celas, coma di o comentario de `shape`: así o díxito dun *keycap*, 1️⃣, colle o seu glifo de cor, e non o de Cascadia Mono e unha caixa. Sen VS16, a das celas. E se a fonte das celas ten ademais todos os caracteres, coma un `e` cun acento combinado, o texto non pasa polo *fallback* (`primary`): todos os glifos son dela.
4. **O texto, coma obxecto COM** ([`Text`](#text-o-texto-dun-grafema)), que len o *fallback* e o analizador.
5. **A fonte de cada anaco.** O bucle percorre o texto desde `position`. Con `primary`, a fonte das celas para todo o que queda. Se non, [`MapCharacters`](https://learn.microsoft.com/en-us/windows/win32/api/dwrite_2/nf-dwrite_2-idwritefontfallback-mapcharacters) recibe o texto, a colección onde buscar, a familia preferida e o peso, o estilo e o ancho da fonte, e devolve cantas unidades desde `position` cobre a fonte que escolle (`mapped`), a fonte (`font`, ou `None` se ningunha as ten) e unha escala (`scale`) para igualar o tamaño aparente das dúas fontes. `clamp(1, rest)`: polo menos unha unidade, para que o bucle avance sempre, e como moito as que quedan.
6. **Cunha fonte**, a súa cara, e se ten cor, desde a subfase 9.2 as que garda o `FontSystem` ([`fallback_face`](#fontsystem)); ata entón, unha cara nova cada vez. Os glifos son do *fallback* (`fallback`), e o grafema pode ir en cor, se a fonte a ten (`colour`). A escala só se aplica se é un número positivo. **Sen ningunha**, coma di o comentario, a fonte das celas, na que `GetGlyphs` dará o glifo 0, o dos caracteres que faltan.
7. **Os sistemas de escritura** do anaco (`scripts`, máis abaixo), e os glifos de cada un, un `Run` tras outro (`run`): cada un empeza onde remata o anterior (`x`), e o avance do grafema é a suma dos seus. `get` salta un tramo que caese fóra do texto, que DirectWrite non debería dar.

- **Ata a 7.3**, cada cela tiña un carácter, e `rasterize` recibíao: `face_for` e `fallback` daban o seu glifo, o da fonte das celas, o do *fallback* ou o dos caracteres que faltan. Os caracteres dun grafema non se xuntaban nun glifo, e un emoji, coma 😀, saía nunha cor, a do texto ([ADR 0010](../adr/0010-texto-con-directwrite.md)).
- **O peso e o estilo** do *fallback* son os da fonte, coma desde a 1.6: nunha fila en negra ou en cursiva, un carácter que falta busca a fonte máis parecida a ese peso e a ese estilo, e non destaca entre os demais.
- **Os erros** de cada método COM devólvense, co seu nome. Quen chama, [`Font`](#font-e-blending), deixa en branco a cela dun grafema que non pode formar.
- **Cantas veces.** Un grafema pasa por eiquí unha vez por estilo da fonte, a primeira vez que se debuxa: despois, o seu glifo xa está na caché.

```rust
fn scripts(
    &self,
    source: &IDWriteTextAnalysisSource,
    position: u32,
    len: u32,
) -> Result<Vec<(u32, u32, DWRITE_SCRIPT_ANALYSIS)>, Error> {
    let scripts = Scripts::default();
    let sink: IDWriteTextAnalysisSink = ScriptSink {
        scripts: Arc::clone(&scripts),
    }
    .into();
    unsafe { self.system.analyzer.AnalyzeScript(source, position, len, &sink) }
        .map_err(|error| Error::com("IDWriteTextAnalyzer::AnalyzeScript", error))?;
    let runs = mem::take(&mut *scripts.lock().unwrap_or_else(PoisonError::into_inner));
    Ok(runs)
}
```

**`scripts`**: os tramos dun só sistema de escritura (*script*) do texto de `source`, `len` unidades desde `position`, coma di o comentario: onde empeza cada un, canto mide, e o seu sistema. [`AnalyzeScript`](https://learn.microsoft.com/en-us/windows/win32/api/dwrite/nf-dwrite-idwritetextanalyzer-analyzescript) le o texto a través de `source`, e dálle cada tramo ao sumidoiro, `sink` ([`ScriptSink`](#scriptsink-os-sistemas-de-escritura)), co seu `DWRITE_SCRIPT_ANALYSIS`, que necesita `GetGlyphs` para aplicar as regras dese sistema: o latino, o devanágari, o tailandés ou o dos emoji. Un grafema adoita ser dun só.

- **O vector compartido.** O sumidoiro é un obxecto COM, que DirectWrite ten mentres analiza: garda os tramos nun vector que comparte con `scripts` (`Scripts`, un `Arc<Mutex<…>>`), que o colle ao final. `mem::take` lévao, e deixa un baleiro no seu sitio.
- `lock` dá un erro se un fío parou (*panic*) co `Mutex` collido, que non pode pasar eiquí: `unwrap_or_else(PoisonError::into_inner)` colle os datos igual.

```rust
fn run(
    &self,
    text: &[u16],
    face: &IDWriteFontFace,
    em: f32,
    script: &DWRITE_SCRIPT_ANALYSIS,
) -> Result<Run, Error> {
    let len = text.len();
    // The room that the documentation of GetGlyphs advises, more than a
    // cluster needs.
    let max = 3 * len / 2 + 16;
    let (Ok(len32), Ok(max32)) = (u32::try_from(len), u32::try_from(max)) else {
        return Err(Error::too_big("IDWriteTextAnalyzer::GetGlyphs"));
    };
    let mut clusters = vec![0; len];
    let mut text_props = vec![DWRITE_SHAPING_TEXT_PROPERTIES::default(); len];
    let mut glyphs = vec![0; max];
    let mut glyph_props = vec![DWRITE_SHAPING_GLYPH_PROPERTIES::default(); max];
    let mut count = 0;
    let locale = PCWSTR(self.system.locale.as_ptr());
    unsafe {
        self.system.analyzer.GetGlyphs(
            PCWSTR(text.as_ptr()),
            len32,
            face,
            false,
            false,
            script,
            locale,
            None::<&IDWriteNumberSubstitution>,
            None,
            None,
            0,
            max32,
            clusters.as_mut_ptr(),
            text_props.as_mut_ptr(),
            glyphs.as_mut_ptr(),
            glyph_props.as_mut_ptr(),
            &mut count,
        )
    }
    .map_err(…)?;
    let count = (count as usize).min(max);
    glyphs.truncate(count);
    glyph_props.truncate(count);
    let mut advances = vec![0.0; count];
    let mut offsets = vec![DWRITE_GLYPH_OFFSET::default(); count];
    unsafe {
        self.system.analyzer.GetGlyphPlacements(
            PCWSTR(text.as_ptr()),
            clusters.as_ptr(),
            text_props.as_mut_ptr(),
            len32,
            glyphs.as_ptr(),
            glyph_props.as_ptr(),
            count as u32,
            face,
            em,
            false,
            false,
            script,
            locale,
            None,
            None,
            0,
            advances.as_mut_ptr(),
            offsets.as_mut_ptr(),
        )
    }
    .map_err(…)?;
    Ok(Run { face: face.clone(), em, x: 0.0, glyphs, advances, offsets })
}
```

**`run`**: os glifos de `text`, dun sistema de escritura, `script`, na cara `face` a `em` píxeles, desde a orixe do tramo, coma di o comentario. Paso a paso:

1. **Canto sitio.** `max` é o que aconsella a documentación de `GetGlyphs`, `3 × len / 2 + 16` glifos, coma di o comentario: máis dos que necesita un grafema, tamén o máis longo que debuxa unha cela, de 32 caracteres, coma comproba desde `998c307` a proba `a_cluster_of_the_most_characters_that_a_cell_draws_is_shaped_whole`. As dúas lonxitudes teñen que caber nun `u32`.
2. **Os glifos.** [`GetGlyphs`](https://learn.microsoft.com/en-us/windows/win32/api/dwrite/nf-dwrite-idwritetextanalyzer-getglyphs) dá os glifos do texto na cara, coas regras do seu sistema de escritura e as táboas da fonte: un ton de pel ou un ZWJ xuntan os emoji nun glifo, se a fonte o ten, coma 👍🏽, un só. Escribe tamén, para cada unidade do texto, o seu primeiro glifo (`clusters`) e as súas propiedades (`text_props`), e as de cada glifo (`glyph_props`), que necesita despois `GetGlyphPlacements`; e cantos glifos deu (`count`), que `min(max)` nunca deixa pasar dos vectores.
3. **As opcións.** `false` e `false`: o texto non vai de lado (`isSideways`) nin de dereita a esquerda (`isRightToLeft`); o sistema de escritura que deu `AnalyzeScript`; a configuración rexional; e sen substitución dos díxitos nin *features* propias (`None`, `None` e `0`): as que a fonte usa por defecto.
4. **Onde van.** [`GetGlyphPlacements`](https://learn.microsoft.com/en-us/windows/win32/api/dwrite/nf-dwrite-idwritetextanalyzer-getglyphplacements), cos mesmos datos e co tamaño `em`, dá canto avanza cada glifo (`advances`) e canto se despraza do seu sitio (`offsets`): un acento combinado adoita non avanzar, e ir sobre a súa letra polo seu desprazamento.

- O tramo empeza na orixe do grafema (`x` a 0): `shape` dálle o seu sitio.
- Os punteiros que reciben as dúas funcións valen durante a chamada: son os dos vectores, que viven ata o final de `run`, e o da configuración rexional, que vive co `FontSystem`.

### `Shaped`, `Run` e `Place`

```rust
pub struct Shaped {
    runs: Vec<Run>,
    advance: f32,
    fallback: bool,
    colour: bool,
}

struct Run {
    face: IDWriteFontFace,
    em: f32,
    x: f32,
    glyphs: Vec<u16>,
    advances: Vec<f32>,
    offsets: Vec<DWRITE_GLYPH_OFFSET>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    x: f32,
    y: f32,
    scale: f32,
}
```

Desde a subfase 8.1:

- **`Shaped`**: os glifos dun grafema, coma lles dá forma DirectWrite ([`shape`](#a-forma-dun-grafema-shape-scripts-e-run)), coma di o seu comentario: un ou máis tramos (`runs`), un tras outro desde a orixe do grafema; canto avanzan todos (`advance`), en píxeles; se o *fallback* escolleu as súas fontes (`fallback`), porque á das celas lle falta algún dos seus caracteres ou porque é un emoji con VS16; e se algunha das súas fontes ten glifos en cor (`colour`). É público, pero os seus campos non: [`Font`](#font-e-blending) recíbeo de `shape` e pásallo a `rasterize` e a `rasterize_colour`, sen miralo por dentro, e garda na caché os píxeles, e non a forma.
- **`Run`**: glifos dunha fonte e dun sistema de escritura, un tras outro, coma di o comentario: a súa cara, o tamaño do em en píxeles, onde empeza desde a orixe do grafema (`x`), e os glifos, os seus avances e os seus desprazamentos, os de `GetGlyphs` e `GetGlyphPlacements`. Un grafema pode ter tramos de varias fontes.
- **`Place`**: onde van os glifos dun grafema na súa caixa, coma di o comentario: a orixe do primeiro, na liña base, e cantas veces o seu tamaño (`scale`). Dáo [`place`](#rasterizar-rasterize-box_size-place-e-ink).

### Rasterizar: `rasterize`, `box_size`, `place` e `ink`

```rust
pub fn rasterize(&mut self, shaped: &Shaped, columns: u32, coverage: &mut [u8]) -> Result<(), Error> {
    let size = self.box_size(columns);
    if coverage.len() < size.area() as usize {
        return Ok(());
    }
    let place = self.place(shaped, size)?;
    for run in &shaped.runs {
        let analysis = self.analysis(run, place)?;
        self.paint(&analysis, size, |index, c| {
            coverage[index] = coverage[index].max(c);
        })?;
    }
    Ok(())
}

const fn box_size(&self, columns: u32) -> Size {
    Size::new(self.cell.width.saturating_mul(columns), self.cell.height)
}
```

**Rasteriza `shaped`** nunha caixa de `columns` celas, 1 ou 2, e escribe a súa cobertura en `coverage`: filas do ancho da caixa, tantas coma o alto dunha cela, que teñen que chegar a cero, coma di o comentario.

1. **A caixa** (`box_size`): o ancho de `columns` celas e o alto dunha. Se non cabe en `coverage`, non fai nada: a cela queda baleira, en vez de escribir fóra.
2. **Onde van os glifos** (`place`, máis abaixo).
3. **Cada tramo**, coa súa análise ([`analysis`](#os-píxeles-analysis-paint-e-with_run)), escribe a súa cobertura ([`paint`](#os-píxeles-analysis-paint-e-with_run)): en cada píxel queda a maior das dos tramos (`max`), e non a súa suma, que pasaría de 255 onde se tocan dous glifos.

- Ata a 7.3, `rasterize` recibía un carácter, e facía nunha soa función, cun glifo, o que fan agora `place`, `analysis` e `paint`: centralo polo seu avance, crear a súa análise e copiar a súa textura.
- Os erros de DirectWrite devólvense, e quen chama decide que facer: [`Font`](#font-e-blending) deixa a cela co fondo.

```rust
fn place(&self, shaped: &Shaped, size: Size) -> Result<Place, Error> {
    let natural = Place {
        x: ((size.width as f32 - shaped.advance) / 2.0).round(),
        y: self.baseline,
        scale: 1.0,
    };
    if !shaped.fallback {
        return Ok(natural);
    }
    let mut ink = self.ink(shaped, natural)?;
    if ink.is_empty() || Rect::from_size(size).contains(ink) {
        return Ok(natural);
    }
    // Twice at most: with the outlines fitted to the pixels, smaller
    // glyphs do not shrink exactly in proportion.
    let mut scale = 1.0_f32;
    for _ in 0..2 {
        let fit = (size.width as f32 / ink.width() as f32)
            .min(size.height as f32 / ink.height() as f32);
        scale *= fit.min(1.0);
        ink = self.ink(shaped, Place { x: 0.0, y: 0.0, scale })?;
        if ink.width() <= size.width && ink.height() <= size.height {
            break;
        }
    }
    // Whole pixels, so that the outlines stay fitted to them.
    let centre = |room: u32, ink: u32, start: i32| {
        ((i64::from(room) - i64::from(ink)) / 2 - i64::from(start)) as f32
    };
    Ok(Place {
        x: centre(size.width, ink.width(), ink.left),
        y: centre(size.height, ink.height(), ink.top),
        scale,
    })
}

fn ink(&self, shaped: &Shaped, place: Place) -> Result<Rect, Error> {
    let mut ink = Rect::EMPTY;
    for run in &shaped.runs {
        ink = ink.union(texture_bounds(&self.analysis(run, place)?)?);
    }
    Ok(ink)
}
```

**`place`**: onde van os glifos de `shaped` nunha caixa de `size`, coma di o comentario ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md), decisión 5):

1. **Coma ata a 7.3:** centrados polo seu avance, na liña base. Se avanzan outro ancho ca a caixa, coma un ideograma dunha fonte con outras proporcións, móvense á metade da diferenza, redondeada.
2. **Os da fonte das celas** quedan así, e o que sae da caixa córtase, coma ata agora: a cursiva pode perder un píxel, e as marcas que saen da cela por riba ou por debaixo, coma varios acentos sobre unha letra, quedan cortadas ([ADR 0010](../adr/0010-texto-con-directwrite.md), decisión 4).
3. **Os do *fallback***, tamén, se a súa tinta (`ink`) cabe na caixa, ou se non teñen tinta.
4. **Se non cabe, redúcense.** A escala é a razón entre a caixa e a tinta, no ancho e no alto, a máis pequena das dúas, e nunca máis de 1. Coa nova escala, a tinta mídese outra vez, desde a orixe (0, 0): como moito dúas veces, coma di o comentario, porque cos contornos axustados aos píxeles os glifos máis pequenos non encollen exactamente en proporción. Así ⚠ sen VS16, nunha cela, que nas fontes de Windows mide entre 1,3 e 2 celas, cabe nela, en vez de saír cortado, coma ata a 7.3.
5. **A tinta, centrada**, en píxeles enteiros, coma di o outro comentario, para que os contornos sigan axustados aos píxeles. Medida desde a orixe, a tinta empeza en `ink.left` e en `ink.top`, que é negativo, por riba da liña base: a orixe vai onde a tinta queda no medio do sitio que lle sobra. En `i64`, as restas nunca desbordan.

- **`ink`**: os píxeles que cobren os glifos de `shaped` en `place`, coma di o comentario: a unión dos rectángulos da textura de cada tramo ([`texture_bounds`](#funcións-auxiliares)). Cada medida crea a análise de cada tramo, sen a textura. Só se mide un grafema do *fallback*, e só a primeira vez que se debuxa.
- **Por que só os do *fallback*.** Un símbolo que lle falta á fonte das celas, coma ⚠, ❤ ou ⏺, colle o glifo de Segoe UI Emoji ou de Segoe UI Symbol, que en ningunha das dúas cabe nunha cela; os glifos de Cascadia Mono si caben, e nunca se reducen.
- **Como se comproba.** Coas probas de [máis abaixo](#probas-2): `a_symbol_of_another_font_that_does_not_fit_shrinks_to_its_cell`, o paso 4 con ⚠; e, desde `998c307`, `the_symbols_of_another_font_fit_their_cell_at_every_scale`, os seis símbolos a sete escalas, e `a_glyph_of_another_font_that_fits_stays_on_the_baseline`, os pasos 1 e 3, cun ideograma e un emoji, que caben.

### A cor: `rasterize_colour` e `paint_layers`

```rust
pub fn rasterize_colour(&mut self, shaped: &Shaped, columns: u32, pixels: &mut [u32]) -> Result<bool, Error> {
    let size = self.box_size(columns);
    if !shaped.colour || pixels.len() < size.area() as usize {
        return Ok(false);
    }
    let place = self.place(shaped, size)?;
    for run in &shaped.runs {
        let x = place.x + run.x * place.scale;
        let painted = with_run(run, place.scale, |glyph_run| {
            self.paint_layers(glyph_run, x, place.y, size, pixels)
        })?;
        if !painted {
            return Ok(false);
        }
    }
    Ok(true)
}
```

Desde a subfase 8.1 ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md), decisión 3). **Rasteriza `shaped` en cor**, nunha caixa de `columns` celas, cos glifos onde os pon `place`, se as súas fontes os teñen en capas de cor, coma di o comentario: a táboa COLR da fonte, a versión 0. Cada capa vai na súa cor, sobre as de debaixo, en `pixels`, píxeles premultiplicados `0xAARRGGBB` ([`over`](#over)). Devolve se as ten: se non, ou se unha capa leva a cor do texto, o grafema debúxase coma texto, e o que escribiu en `pixels` non é un glifo.

- **Só se algunha fonte ten cor** (`colour`, de [`shape`](#a-forma-dun-grafema-shape-scripts-e-run)): sen ela, `false` no momento, sen chamar a DirectWrite. Tampouco se a caixa non cabe en `pixels`.
- **Cada tramo**, desde a orixe que lle dá `place`, á súa escala: as capas percórrense dentro de [`with_run`](#os-píxeles-analysis-paint-e-with_run), mentres viven os datos do *glyph run* (`DWRITE_GLYPH_RUN`). Un tramo sen cor, coma o dunha letra da fonte das celas, fai que o grafema enteiro se debuxe coma texto.
- [`Font`](#font-e-blending) chámaa só para un grafema en dúas celas, e sen VS15 (U+FE0E), que pide texto: os símbolos dunha cela, coma ⚠ sen VS16, van coma texto, na cor que lles dá o programa (decisión 4).

```rust
fn paint_layers(
    &mut self,
    glyph_run: &DWRITE_GLYPH_RUN,
    x: f32,
    y: f32,
    size: Size,
    pixels: &mut [u32],
) -> Result<bool, Error> {
    let function = "IDWriteFactory2::TranslateColorGlyphRun";
    let translated = unsafe {
        self.system.factory.TranslateColorGlyphRun(
            x,
            y,
            glyph_run,
            None,
            DWRITE_MEASURING_MODE_NATURAL,
            None,
            0,
        )
    };
    let layers = match translated {
        Ok(layers) => layers,
        Err(error) if error.code() == DWRITE_E_NOCOLOR => return Ok(false),
        Err(error) => return Err(Error::com(function, error)),
    };
    let (mode, grid_fit) = rendering();
    while unsafe { layers.MoveNext() }
        .map_err(|error| Error::com("IDWriteColorGlyphRunEnumerator::MoveNext", error))?
        .as_bool()
    {
        let function = "IDWriteColorGlyphRunEnumerator::GetCurrentRun";
        let layer = unsafe { layers.GetCurrentRun() }
            .map_err(|error| Error::com(function, error))
            .and_then(|layer| {
                unsafe { layer.as_ref() }.ok_or_else(|| {
                    Error::com(function, windows_core::Error::from_hresult(E_FAIL))
                })
            })?;
        if layer.paletteIndex == FOREGROUND {
            return Ok(false);
        }
        let analysis = unsafe {
            self.system.factory.CreateGlyphRunAnalysis(
                &layer.glyphRun,
                None,
                mode,
                DWRITE_MEASURING_MODE_NATURAL,
                grid_fit,
                DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE,
                layer.baselineOriginX,
                layer.baselineOriginY,
            )
        }
        .map_err(|error| Error::com("IDWriteFactory2::CreateGlyphRunAnalysis", error))?;
        let colour = layer.runColor;
        self.paint(&analysis, size, |index, c| {
            pixels[index] = over(tint(&colour, c), pixels[index]);
        })?;
    }
    Ok(true)
}

const FOREGROUND: u16 = 0xffff;
const DWRITE_E_NOCOLOR: HRESULT = HRESULT(0x8898_500C_u32 as i32);
```

**`paint_layers`**: pinta en `pixels`, unha caixa de `size`, as capas de cor de `glyph_run`, coa súa orixe en (`x`, `y`). Devolve se as ten, todas cunha cor da fonte, coma di o comentario. Paso a paso:

1. **As capas.** [`TranslateColorGlyphRun`](https://learn.microsoft.com/en-us/windows/win32/api/dwrite_2/nf-dwrite_2-idwritefactory2-translatecolorglyphrun), a de Windows 8.1, recibe a orixe e o *glyph run*, sen transformación (`None`), co modo de medida natural, sen a descrición do texto (`None`) e coa primeira paleta da fonte (`0`), e dá as capas, de abaixo arriba, nun enumerador (`IDWriteColorGlyphRunEnumerator`). Cada capa ([`DWRITE_COLOR_GLYPH_RUN`](https://learn.microsoft.com/en-us/windows/win32/api/dwrite_2/ns-dwrite_2-dwrite_color_glyph_run)) é outro *glyph run*, cos glifos dunha cor, a súa orixe, a súa cor (`runColor`) e o seu número na paleta (`paletteIndex`). Só le a táboa COLR, versión 0: non fai falta a de `IDWriteFactory4`, que dá tamén os mapas de bits e o SVG.
2. **Sen cor**, o erro `DWRITE_E_NOCOLOR`, `0x8898500C`, que se define eiquí: `false`, e o grafema debúxase coma texto. Outro erro devólvese.
3. **Cada capa.** `MoveNext` pasa á seguinte, e di se a hai; `GetCurrentRun` dá un punteiro a ela, que vale ata o seguinte `MoveNext`, e `as_ref` convérteo nunha referencia, ou nun erro se fose nulo.
4. **Unha capa da cor do texto**, a do número `0xFFFF` da paleta (`FOREGROUND`), coma di o seu comentario: `false`, e o grafema enteiro debúxase coma texto, na cor do programa. Os emoji de Segoe UI Emoji teñen todas as súas capas cunha cor da paleta.
5. **A tinta de cada capa**, coma a do texto: `CreateGlyphRunAnalysis`, coas mesmas opcións ca os glifos en grises ([`rendering`](#funcións-auxiliares)), na orixe da capa. `paint` dá a cobertura de cada píxel, [`tint`](#funcións-auxiliares) fai con ela e coa cor da capa un píxel premultiplicado, e [`over`](#over) pono sobre o que deixaron as capas de debaixo.

- **Sen Direct2D.** Só DirectWrite: as capas COLR v0, rasterizadas coma o texto, sen Direct2D, WIC nin WARP, o dispositivo gráfico emulado que cargaría Direct2D co primeiro emoji ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md), decisión 3; [ADR 0002](../adr/0002-windows-e-renderizado-cpu.md)). Unha fonte de emoji só con mapas de bits, SVG ou COLR v1, a dos degradados, sairía nunha cor; ningunha das de Windows é así.
- Os erros do enumerador e da análise devólvense, co seu nome, e `rasterize_colour` pásaos: [`Font`](#font-e-blending) debuxa entón o grafema coma texto.

### Os píxeles: `analysis`, `paint` e `with_run`

```rust
fn analysis(&self, run: &Run, place: Place) -> Result<IDWriteGlyphRunAnalysis, Error> {
    let (mode, grid_fit) = rendering();
    with_run(run, place.scale, |glyph_run| {
        unsafe {
            self.system.factory.CreateGlyphRunAnalysis(
                glyph_run,
                None,
                mode,
                DWRITE_MEASURING_MODE_NATURAL,
                grid_fit,
                DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE,
                place.x + run.x * place.scale,
                place.y,
            )
        }
    })
    .map_err(|error| Error::com("IDWriteFactory2::CreateGlyphRunAnalysis", error))
}
```

**`analysis`**: a análise dos glifos de `run` en `place`, que os rasteriza, coma di o comentario: `CreateGlyphRunAnalysis`, coas opcións de [Tecnoloxías › DirectWrite](../tecnoloxias.md#27-directwrite-fontes-e-glifos), sen transformación (`None`), porque o tamaño do em xa está en píxeles, á escala de `place`, e coa orixe do tramo na liña base: a de `place` máis onde empeza o tramo, escalado. É o que facía `rasterize` ata a 7.3, cun glifo.

```rust
fn paint(
    &mut self,
    analysis: &IDWriteGlyphRunAnalysis,
    size: Size,
    mut put: impl FnMut(usize, u8),
) -> Result<(), Error> {
    let bounds = texture_bounds(analysis)?;
    let visible = bounds.intersection(Rect::from_size(size));
    if visible.is_empty() {
        return Ok(());
    }
    self.texture.clear();
    self.texture.resize(bounds.area() as usize, 0);
    let texture_bounds = RECT {
        left: bounds.left,
        top: bounds.top,
        right: bounds.right,
        bottom: bounds.bottom,
    };
    unsafe { analysis.CreateAlphaTexture(DWRITE_TEXTURE_ALIASED_1x1, &texture_bounds, &mut self.texture) }
        .map_err(…)?;
    // The visible part is inside both the texture and the box, so the
    // differences are not negative.
    let (texture_width, width) = (bounds.width() as usize, size.width as usize);
    for y in visible.top..visible.bottom {
        let source = (y - bounds.top) as usize * texture_width;
        let target = y as usize * width;
        for x in visible.left..visible.right {
            let c = self.texture[source + (x - bounds.left) as usize];
            if c != 0 {
                put(target + x as usize, c);
            }
        }
    }
    Ok(())
}
```

**`paint`**: chama a `put` co sitio de cada píxel dos glifos de `analysis` que está na caixa e ten cobertura, fila a fila, e coa súa cobertura, coma di o comentario. É o final do `rasterize` de ata a 7.3:

1. **A textura.** `GetAlphaTextureBounds` ([`texture_bounds`](#funcións-auxiliares)) di que rectángulo ocupa a cobertura, en coordenadas da caixa. Pode saír dela: o bloque `█` sobe e baixa un pouco máis ca a cela. Só se le a parte de dentro (`visible`). Se non hai ningunha, como nun espazo, non chama a `put`.
2. `CreateAlphaTexture` escribe a cobertura dese rectángulo enteiro no búfer reutilizado, `texture`, que ten exactamente o tamaño que pide: un byte por cada píxel do rectángulo.
3. **Cada píxel con cobertura**, ao seu sitio na caixa: a fila polo ancho, máis a columna. `rasterize` garda nel a maior cobertura, e `paint_layers`, a cor da capa sobre a de debaixo. Ata a 7.3, a textura copiábase fila a fila, con `copy_from_slice`; desde a 8.1 vai píxel a píxel, para que os tramos e as capas se xunten. A parte visíbel está dentro da textura e da caixa, así que as restas non son negativas, coma di o comentario.

```rust
fn with_run<R>(run: &Run, scale: f32, f: impl FnOnce(&DWRITE_GLYPH_RUN) -> R) -> R {
    let advances: Vec<f32> = run.advances.iter().map(|advance| advance * scale).collect();
    let offsets: Vec<DWRITE_GLYPH_OFFSET> = run
        .offsets
        .iter()
        .map(|offset| DWRITE_GLYPH_OFFSET {
            advanceOffset: offset.advanceOffset * scale,
            ascenderOffset: offset.ascenderOffset * scale,
        })
        .collect();
    let glyph_run = DWRITE_GLYPH_RUN {
        fontFace: ManuallyDrop::new(Some(run.face.clone())),
        fontEmSize: run.em * scale,
        // The glyphs of a cluster are a few.
        glyphCount: run.glyphs.len() as u32,
        glyphIndices: run.glyphs.as_ptr(),
        glyphAdvances: advances.as_ptr(),
        glyphOffsets: offsets.as_ptr(),
        isSideways: BOOL(0),
        bidiLevel: 0,
    };
    let result = f(&glyph_run);
    // The run held a reference to the face, which ManuallyDrop does not
    // release by itself.
    drop(ManuallyDrop::into_inner(glyph_run.fontFace));
    result
}
```

**`with_run`**: chama a `f` co *glyph run* de `run`, a `scale` veces o seu tamaño, coma di o comentario. O *glyph run* é a estrutura coa que DirectWrite recibe os glifos dunha fonte: a cara, o tamaño do em, cantos glifos, e punteiros aos glifos, aos seus avances e aos seus desprazamentos.

- **A escala** multiplica o em, os avances e os desprazamentos, en vectores novos: os do `Run` quedan coma estaban, para a seguinte medida.
- **Os punteiros** valen mentres corre `f`, porque os vectores viven ata o final de `with_run`: por iso o *glyph run* non sae de eiquí, e quen o usa faino dentro da *closure*, tamén `paint_layers`, que le as capas mentres viven os seus datos. `as u32` non perde nada, coma di o comentario: os glifos dun grafema son poucos.
- **A cara** vai nun `ManuallyDrop`, coma ata a 7.3 en `rasterize` ([Tecnoloxías › COM](../tecnoloxias.md#28-com-e-o-crate-windows)): `clone` dálle unha referencia, e `drop(ManuallyDrop::into_inner(…))` libéraa despois de `f`, coma di o comentario.

### `Line` e `Decorations`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub top: u32,
    pub thickness: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decorations {
    pub underline: Line,
    pub strikeout: Line,
}
```

Desde a subfase 1.6, onde van nunha cela as liñas do texto, como di a fonte ([ADR 0013](../adr/0013-da-saida-a-pantalla.md)).

- **`Line`**: unha liña que cruza as celas. `top` é a súa primeira fila de píxeles, contando desde o alto da cela, e `thickness`, cantas filas ocupa.
- **`Decorations`**: as dúas liñas que dá a fonte, a do subliñado (`underline`) e a do riscado (`strikeout`). Son catro números: `Typeface::decorations` e `Font::decorations` dan unha copia (`Copy`).
- **`meiga-render` só di onde van.** Debúxaas a vista do terminal, enchendo rectángulos con [`fill`](#canvas): o subliñado simple, o dobre, o ondulado, o de puntos e o de trazos saen todos da liña do subliñado, na cor do texto ou, desde a subfase 8.1, na que lles dá o programa (`SGR 58`); e o riscado, na do texto ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs), [Tecnoloxías › A paleta e os estilos](../tecnoloxias.md#37-a-paleta-e-os-estilos-das-celas)). Que liñas leva cada cela, e de que cor, son atributos das celas do terminal, que este crate non coñece.

```rust
fn decorations(metrics: &DWRITE_FONT_METRICS, units: f32, baseline: f32, cell: Size) -> Decorations {
    let line = |position: i16, thickness: u16| {
        let thickness = (f32::from(thickness) * units).round().max(1.0);
        let top = (baseline - f32::from(position) * units).round().max(0.0);
        let thickness = (thickness as u32).min(cell.height);
        Line { top: (top as u32).min(cell.height - thickness), thickness }
    };
    Decorations {
        underline: line(metrics.underlinePosition, metrics.underlineThickness),
        strikeout: line(metrics.strikethroughPosition, metrics.strikethroughThickness),
    }
}
```

`decorations` calcula as dúas liñas unha vez, en [`Typeface::new`](#typeface). A *closure* `line` fai o mesmo para cada unha, coa súa posición e o seu grosor:

1. **As métricas.** `DWRITE_FONT_METRICS` dá a posición e o grosor do subliñado e do riscado, en unidades de deseño ([Tecnoloxías › DirectWrite](../tecnoloxias.md#27-directwrite-fontes-e-glifos)). `units` son os píxeles dunha unidade, os mesmos cos que se calcula a cela.
2. **A posición é a do bordo superior da liña**, desde a liña base cara arriba: positiva por riba dela, como a do riscado, e negativa por debaixo, como a do subliñado. DirectWrite só di que é relativa á liña base; meiga tómaa como din as táboas de OpenType de onde sae, a `post` para o subliñado e a `OS/2` para o riscado. As filas de píxeles contan cara abaixo desde o alto da cela, así que o bordo superior está en `baseline - position × units`.
3. **Píxeles enteiros.** O bordo e o grosor redondéanse, porque as liñas se debuxan enchendo filas enteiras de píxeles, nítidas, sen antialiasing. O grosor é polo menos dun píxel: a tamaños pequenos, o da fonte podería redondear a 0, e a liña non se vería.
4. **Dentro da cela.** O bordo non sobe por riba dela (`max(0.0)`), o grosor non pasa do seu alto, e o bordo baixa como moito ata o alto menos o grosor, así que a liña remata na última fila da cela ou antes. Cada fila de celas debúxase só nos seus píxeles, e un fotograma redebuxa só as que cambiaron: unha liña que baixase á fila seguinte pintaría nela, e esa fila borraríaa ao debuxarse de novo.

- `cell.height - thickness` non pode dar negativo, porque o grosor xa non pasa do alto. As conversións a `u32` son exactas: os valores xa están redondeados, non son negativos, e unha cela mide poucas decenas de píxeles.
- As outras fontes da familia non as calculan: copian as da normal ([`styled`](#typeface)).

### Funcións auxiliares

| Función | Que fai |
|---|---|
| `rendering()` | As opcións da rasterización: o modo `NATURAL_SYMMETRIC` e o axuste á grella activado. |
| `find(system, name, weight, style)` | A familia `name`, se está instalada, e a súa cara máis parecida a `weight` e `style`, co ancho normal: `FindFamilyName`, `GetFontFamily`, `GetFirstMatchingFont` e `CreateFontFace`. Se a familia non ten ese peso ou ese estilo, a cara simúlao. Desde a subfase 1.6 recibe o peso e o estilo; antes, daba sempre a cara normal. |
| `monospaced_family(collection, index)` | Desde a 10.1. O nome da familia número `index` da colección, se a poden ter as celas, coma di o seu comentario: se a súa fonte normal é monoespazada, o que di `IDWriteFont3::IsMonospacedFont`, e ten a letra `a` (`HasCharacter`), que lles falta ás das iconas, coma Segoe MDL2 Assets ou Marlett. Unha fonte non dá o seu nome senón unha lista deles, un por idioma (`GetFamilyNames`): colle o inglés, `en-us`, que é co que se escribe en `config.toml` en calquera Windows, ou, se non o ten, o primeiro. `GetStringLength` di canto mide, sen o seu nulo, e `GetString` escríbeo nun búfer con sitio para os dous. Unha familia que dea algún erro queda fóra da lista (`ok()?`), e as outras, non. |
| `font_metrics(face)` | As métricas da fonte (`GetMetrics`). |
| `glyph_index(face, c)` | O glifo de `c` na cara, ou `None` se a cara non o ten: o glifo 0. Desde a subfase 8.1, `shape` mira con ela se a fonte das celas ten un carácter, ou todos os dun grafema. |
| `advance(face, glyph, em)` | Canto avanza un glifo, en píxeles. `GetDesignGlyphMetrics` dáo en unidades de deseño. |
| `texture_bounds(analysis)` | Desde a 8.1. Os píxeles que cobren os glifos dunha análise, desde a esquina de arriba á esquerda da súa caixa: `GetAlphaTextureBounds`, coa textura `DWRITE_TEXTURE_ALIASED_1x1`, que co antialiasing en grises garda un byte de cobertura por píxel, de 0 a 255, coma di o comentario. Ata a 7.3, estaba dentro de `rasterize`. |
| `tint(colour, coverage)` | Desde a 8.1. O píxel dunha capa de `colour` con `coverage`, premultiplicado, `0xAARRGGBB`, coma di o comentario: a opacidade, a da cor pola cobertura, e cada canle, a súa parte da cor por esa opacidade, entre 0 e 255 (`clamp`), así que `as u32` non perde nada. |
| `is_colour(font)` | Desde a 8.1. Se a fonte ten glifos en cor: `cast` pídelle a interface `IDWriteFont2`, de Windows 8.1, e `IsColorFont` dío. Sen a interface, non. Desde a 9.2 pregúntao [`fallback_face`](#fontsystem), unha vez por cada cara que garda; ata entón, `shape`, en cada grafema. |

### `Text`: o texto dun grafema

```rust
#[implement(IDWriteTextAnalysisSource)]
struct Text {
    text: Vec<u16>,
    locale: Vec<u16>,
}

impl Text {
    fn len(&self) -> u32 {
        u32::try_from(self.text.len()).unwrap_or(u32::MAX)
    }
}

impl IDWriteTextAnalysisSource_Impl for Text_Impl {
    fn GetTextAtPosition(&self, position: u32, text: *mut *mut u16, len: *mut u32) -> windows_core::Result<()> {
        let rest = self.len().saturating_sub(position);
        unsafe {
            *text = if rest == 0 {
                ptr::null_mut()
            } else {
                self.text.as_ptr().add(position as usize).cast_mut()
            };
            *len = rest;
        }
        Ok(())
    }
    …
}
```

O texto dun grafema, que len o *fallback* e, desde a subfase 8.1, a análise dos seus sistemas de escritura, coma di o comentario: DirectWrite pídeo a través da interface COM `IDWriteTextAnalysisSource`. Ata a 7.3 era `OneChar`, o texto dun carácter, nun *array* de dúas unidades, que só lía o *fallback*; desde a 8.1, o texto enteiro dun grafema, en UTF-16, nun vector. `#[implement]` xera o tipo `Text_Impl`, que envolve a estrutura coa conta de referencias, e o programa escribe os cinco métodos da interface:

| Método | Que responde |
|---|---|
| `GetTextAtPosition` | O texto desde `position` ata o final: un punteiro e a súa lonxitude. Ao final, un punteiro nulo e 0. |
| `GetTextBeforePosition` | O texto antes de `position`, desde o principio. |
| `GetParagraphReadingDirection` | De esquerda a dereita. |
| `GetLocaleName` | A configuración rexional, co seu nulo, para todo o texto desde `position`. |
| `GetNumberSubstitution` | Ningunha substitución: os díxitos debúxanse como son. |

- **`len`**: cantas unidades ten o texto, nun `u32`, coma as conta DirectWrite. Un grafema ten poucas, coma di o comentario: un texto que non cupese quedaría en `u32::MAX`.
- **Os punteiros.** DirectWrite recibe punteiros ao texto e á configuración rexional, que son parte do obxecto. Valen mentres o obxecto exista, e DirectWrite tenno, coa súa conta de referencias, mentres le o texto. Só os le: a ligazón de Rust declara o punteiro como `*mut` porque así traduce o `WCHAR const**` de C, e `cast_mut()` faino explícito.
- `saturating_sub`: se DirectWrite pedise unha posición despois do final, a lonxitude sería 0, en vez de desbordar.
- `GetNumberSubstitution` recibe un `OutRef`, a forma do crate `windows` de escribir unha interface nun parámetro de saída, e `write(None)` escribe un punteiro nulo.

### `ScriptSink`: os sistemas de escritura

```rust
type Scripts = Arc<Mutex<Vec<(u32, u32, DWRITE_SCRIPT_ANALYSIS)>>>;

#[implement(IDWriteTextAnalysisSink)]
struct ScriptSink {
    scripts: Scripts,
}

impl IDWriteTextAnalysisSink_Impl for ScriptSink_Impl {
    fn SetScriptAnalysis(
        &self,
        position: u32,
        len: u32,
        script: *const DWRITE_SCRIPT_ANALYSIS,
    ) -> windows_core::Result<()> {
        if let Some(&script) = unsafe { script.as_ref() } {
            self.scripts
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((position, len, script));
        }
        Ok(())
    }
    …
}
```

Desde a subfase 8.1. **O sumidoiro** da análise dos sistemas de escritura dun texto, coma di o comentario: o que recibe o que atopa [`AnalyzeScript`](#a-forma-dun-grafema-shape-scripts-e-run), que o chama a través da interface COM `IDWriteTextAnalysisSink`. Garda os sistemas de escritura, e nada máis:

| Método | Que fai |
|---|---|
| `SetScriptAnalysis` | Garda un tramo dun sistema de escritura: onde empeza, canto mide e a súa análise (`DWRITE_SCRIPT_ANALYSIS`), se DirectWrite a dá. |
| `SetLineBreakpoints`, `SetBidiLevel` e `SetNumberSubstitution` | Nada: son doutras análises, que meiga non pide. |

- **`Scripts`**: os tramos, coma di o seu comentario, nun vector que o sumidoiro comparte con `scripts`. `#[implement]` leva a estrutura dentro do obxecto COM, e o `Arc` deixa que `scripts` lea despois o vector; os métodos só reciben `&self`, e o `Mutex` déixalles engadir tramos.
- `as_ref` converte o punteiro nunha referencia, ou en `None` se é nulo; `&script` copia a análise, uns poucos bytes.

### Probas

Usan as fontes instaladas de verdade, pero sen ningunha xanela: Cascadia Mono ou, se non está, Consolas. Desde a subfase 8.1, a axuda `coverage` recibe un texto, e non un carácter: dálle forma con `shape` e rasterízao con `rasterize`, nas celas que se lle digan; e `inked_rows` dá as filas dunha caixa que teñen tinta, coma `inked_columns` as columnas. Desde a 9.2, a axuda `shape` dá as caras dos tramos dun texto e, nun texto, os seus glifos, onde vai cada un e se teñen cor, para comparalos.

| Proba | Que comproba |
|---|---|
| `the_cell_grows_with_the_dpi` | A 96, 120 e 144 DPI, a cela medra en alto, e en ancho medra ou queda igual. Sempre é máis alta ca ancha. |
| `a_missing_font_is_an_error` | Unha familia que non existe dá o erro `None of these fonts is installed: …`, e a fonte atopada é unha das pedidas. |
| `the_monospaced_families_are_fonts_that_the_cells_can_have` | Desde a 10.1. Están Consolas e Courier New, que as ten calquera Windows; e non as dos seus textos, Arial e Segoe UI, nin as das súas iconas, Segoe MDL2 Assets e Marlett, coma di o comentario. Cada familia está unha vez, cun nome co que `Typeface::new` a volta atopar, e nela a `i` avanza tanto coma a `M`. |
| `letters_have_grayscale_ink_inside_their_cell` | A `M` ten píxeles con cobertura 255 e outros intermedios (o antialiasing en grises), e tinta en polo menos a metade das columnas da cela; a `\|`, como moito en tres; e o espazo, en ningunha. |
| `descenders_go_below_the_baseline_and_stay_in_the_cell` | A 144 DPI, a `x` non baixa da liña base, e a `g` baixa máis dun píxel por debaixo dela, sen saír da cela. |
| `wide_characters_fill_both_cells_with_the_fallback_font` | A fonte das celas non ten `中`, e o carácter ten tinta nas dúas celas: o ideograma da fonte que escolle o *fallback* ou, nun Windows sen fontes CJK, o glifo dos caracteres que faltan, centrado. |
| `the_fallback_uses_the_same_face_of_a_font_each_time` | Desde a subfase 9.2. `中` e `文`, que dá a mesma fonte do *fallback*, teñen a mesma cara, e o `FontSystem` só garda esa. En negra, coma di o comentario, é outra fonte, ou a mesma, engrosada: outra cara, a mesma para os dous, que non lle quita o sitio á primeira. Quedan dúas, tamén despois de voltar á normal. |
| `a_face_that_was_used_shapes_as_a_new_one` | Desde a 9.2. Vinte textos: ideogramas, *kana*, *hangul*, símbolos e emoji, sós e en grafemas, e o que ten a fonte das celas, coma di o comentario. Dúas veces cada un cunha fonte que garda as caras, e cunha fonte nova para cada texto: os mesmos glifos, no mesmo sitio, e coa mesma cor. |
| `the_faces_that_it_keeps_have_a_limit` | Desde a 9.2. Un carácter de cada 64, desde U+0905 ata os últimos do *hangul*, nos catro estilos, que comparten a lista: son máis fontes das que garda, coma di o comentario, e nunca hai máis de 32 caras (`MAX_FACES`). E a de `中`, a última que se pediu, está nela. |
| `a_character_that_no_font_has_draws_the_missing_glyph` | U+FDD0, un «non carácter» que ningunha fonte ten, debuxa o glifo dos caracteres que faltan. |
| `bold_and_italic_change_the_glyphs_but_not_the_cells` | A 144 DPI, a negra e a cursiva teñen a mesma cela ca a normal, e a negra, as mesmas liñas. A tinta da `M` negra, a suma da súa cobertura, é máis dun 10 % maior ca a da normal. E a cursiva inclínase: o centro da tinta da `I` normal está na mesma columna, a menos dun píxel, na primeira fila con tinta e na última, e o da `I` cursiva está máis dun píxel máis á dereita na primeira ca na última. Usa a `I` porque a `\|` de Cascadia Mono non se inclina na cursiva. |
| `the_underline_goes_below_the_baseline_and_the_strikeout_above` | A 96, 120 e 144 DPI, as dúas liñas teñen polo menos un píxel de grosor; o subliñado está enteiro debaixo da liña base e dentro da cela, e o riscado, enteiro por riba da liña base, sen empezar na primeira fila da cela. |
| `a_cluster_of_the_font_of_the_cells_keeps_its_accent_over_its_letter` | Desde a subfase 8.1. A 144 DPI, `e` cun acento combinado (U+0301): a fonte das celas ten os dous caracteres, así que non pasa polo *fallback*, e non ten cor. A súa tinta empeza máis arriba ca a da `e` soa, polo acento, e remata na mesma fila: o acento vai sobre a letra, na súa cela. |
| `a_cluster_is_drawn_where_its_first_character_is` | Desde `998c307`. A 144 DPI, a metade de abaixo da `e` de `e` cun acento combinado, que o acento non alcanza, coma di o comentario, é exactamente a da `e` soa: as súas filas con tinta, desde a do medio ata a última. O grafema debúxase onde vai o seu primeiro carácter. |
| `a_cluster_of_the_most_characters_that_a_cell_draws_is_shaped_whole` | Desde `998c307`. Unha `e` con 31 acentos combinados, 32 caracteres, os máis que debuxa unha cela (`MAX_CLUSTER`, de `meiga_core::text`): `shape` dálle forma enteira, con polo menos un glifo por acento, así que `GetGlyphs` ten sitio para o grafema máis longo dunha cela. |
| `a_symbol_of_another_font_that_does_not_fit_shrinks_to_its_cell` | Desde a 8.1. ⚠ sen VS16, que ocupa unha cela, e cuxo glifo, doutra fonte, é máis ancho ca ela, coma di o comentario: vén do *fallback*, e á escala natural a súa tinta pasa do ancho da cela. `place` redúceo, cunha escala menor de 1, e a tinta cabe na cela, centrada: cun píxel de diferenza como moito entre a esquerda e a dereita, e entre arriba e abaixo. E rasterizado, ten tinta. |
| `the_symbols_of_another_font_fit_their_cell_at_every_scale` | Desde `998c307`. ⚠, ❤, ℹ, ☀, ✏ e ⏺, sen VS16, nunha cela, a 96, 120, 144, 168, 192, 240 e 288 DPI: a tinta de cada un, onde o pon `place`, cabe na cela. A mensaxe di o símbolo, a escala, a tinta e a cela. |
| `a_glyph_of_another_font_that_fits_stays_on_the_baseline` | Desde `998c307`. A 120 DPI, `中` e 😀, do *fallback*, en dúas celas: caben, así que `place` déixaos na liña base e á escala 1, centrados polo seu avance, coma di o comentario. A súa tinta cabe nas dúas celas, cunha diferenza de 2 píxeles como moito entre o sitio que lle sobra á esquerda e á dereita. Desde `7168856`, mira tamén que os seus anacos teñen o tamaño da fonte das celas (`Run::em`): cun píxel máis, que a segunda pasada de `cargo mutants` deixaba pasar, ningunha proba fallaba. |
| `an_emoji_is_rasterized_in_its_colours_in_its_two_cells` | Desde a 8.1. 😀, a 120 DPI: vén do *fallback*, nunha fonte con cor, e `rasterize_colour` dálle polo menos tres cores opacas distintas, con tinta nas dúas celas. Desde `998c307`, centrado coma o seu glifo en grises, que ten un píxel máis por cada lado, coma di o comentario: a súa opacidade ten o mesmo medio, a suma da primeira columna con tinta e a última, e da primeira fila e a última, ca a cobertura do glifo en grises; e cun píxel de diferenza como moito entre o sitio que lle sobra á esquerda e á dereita. E unha caixa máis pequena ca as súas celas queda coma estaba: `false`, e ningún píxel cambia. |
| `a_thumb_with_a_skin_tone_is_one_glyph_in_colour` | Desde a 8.1. 👍🏽, o polgar e o modificador do ton de pel, é un só glifo, e en cor. |
| `a_keycap_takes_its_digit_from_the_font_of_the_emoji` | Desde a 8.1. 1️⃣, o díxito, VS16 e U+20E3: a fonte das celas ten o díxito, pero non o *keycap*, coma di o comentario. Co VS16, o *fallback* proba primeiro a fonte dos emoji, e o grafema é un glifo, en cor. |
| `glyphs_without_colours_are_not_rasterized_in_colour` | Desde a 8.1. `M`, `中` e `e` cun acento combinado non teñen cor nas súas fontes: desde `998c307`, `shape` dío (`colour`), e `rasterize_colour` dá `false` para os tres, en dúas celas. E, coma di o comentario, `#` con VS16, cuxa fonte, Segoe UI Emoji, ten cor, pero non para o seu `#`: `colour` di que si, e `rasterize_colour` dá `false`, así que se debuxa coma texto. |
| `a_layer_paints_its_colour_premultiplied_by_its_coverage` | Desde `998c307`. [`tint`](#funcións-auxiliares) cun laranxa opaco, `(1; 0,5; 0)`: coa cobertura 255, `0xFFFF8000`; con 102, o 40 %, `0x66663300`, cada canle premultiplicada pola opacidade; e con 0, nada, 0. E co mesmo laranxa á metade da súa opacidade, coa cobertura 255, `0x80804000`. |

## `crates/meiga-render/src/builtin.rs`

Desde a subfase 8.2: **os caracteres que meiga debuxa por si mesmo**, e non coa fonte ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md); [Tecnoloxías › Os caracteres de caixa debuxados por código](../tecnoloxias.md#89-os-caracteres-de-caixa-debuxados-por-código)): os 128 de caixa e os 32 bloques, de U+2500 a U+259F; os 16 separadores de powerline, de U+E0B0 a U+E0BF; e os sextantes, as cuñas e os oitavos da *legacy computing*, de U+1FB00 a U+1FB94, menos U+1FB93, que Unicode non asignou. Son 324, os mesmos ca no Windows Terminal v1.25.3131.0 (decisión 1), e debúxanse sempre, teña a fonte o glifo ou non (decisión 2). Ata a 8.1, cada un levaba o glifo da fonte, cortado á súa cela ([ADR 0010](../adr/0010-texto-con-directwrite.md)): as liñas de Cascadia Mono xa chegaban aos bordos, pero os seus bloques deixaban a última fila de píxeles, e a algunhas escalas tamén a última columna, ao 75 % ou á metade da tinta, e entre dous veciños víase unha liña máis clara; as diagonais non chegaban arriba nin abaixo; os tons eran as tramas da fonte; os de powerline saían coa caixa dos caracteres que faltan, porque Cascadia Mono non os ten; e os da *legacy computing*, con outra fonte, que os debuxaba só nunha parte da cela. Desde a 8.2, cada un enche a súa cela, sexa cal sexa o seu tamaño, e as súas liñas e os seus bloques xúntanse cos das celas veciñas sen oco, tamén entre filas.

O camiño dun carácter: [`draws`](#que-debuxa-instructions-draws-e-rasterize) di se meiga o debuxa, e [`rasterize`](#que-debuxa-instructions-draws-e-rasterize) busca as súas formas nas táboas do Windows Terminal ([`tables.rs`](#cratesmeiga-rendersrcbuiltintablesrs)) e debúxaas unha tras outra ([`draw`](#unha-forma-tras-outra-draw)) nunha máscara de cobertura ([`Mask`](#a-cobertura-mask-e-overlap)). O Windows Terminal debúxaas con Direct2D; meiga, cun rasterizador propio, na CPU, coma o resto do seu debuxo ([ADR 0002](../adr/0002-windows-e-renderizado-cpu.md); decisión 5): as liñas e os rectángulos, coa área exacta que cobren de cada píxel, nítidos, porque rematan en píxeles enteiros; as diagonais, os triángulos e as cuñas, polígonos, tamén coa área exacta ([`polygon`](#os-polígonos-polygon-area_in_pixel-e-clip)); e os arcos e os semicírculos, con 8 × 8 mostras por píxel ([`round_rect`](#os-arcos-round_rect) e [`ellipse`](#as-elipses-ellipse)). Quen o usa é [`Font`](#font-e-blending), unha vez por carácter e fonte, e garda o resultado nunha caché propia. Non garda nada entre chamadas nin chama a Windows: próbase sen ningunha xanela nin fonte ([`builtin/tests.rs`](#cratesmeiga-rendersrcbuiltintestsrs)). Co módulo e as súas táboas, `meiga.exe` medra 28 160 bytes, un 1,9 %.

```rust
//! The characters that meiga draws itself, and not with the font (ADR 0053):
//! the box drawing characters and the block elements (U+2500–259F), the
//! separators of Powerline (U+E0B0–E0BF), and the sextants, the wedges and
//! the eighths of the legacy computing symbols (U+1FB00–1FB94), as Windows
//! Terminal does. Each one fills its cell exactly, whatever its size, so the
//! lines and the blocks of a cell meet the ones of the next cells without a
//! gap, also between rows, and the separators of Powerline, which the font of
//! the cells does not have, are drawn.
//!
//! Their shapes are the ones of Windows Terminal, in `tables.rs`: up to four
//! for each character, with their corners as fractions of the cell, some of
//! them moved by halves of the light line. They are rasterized here, on the
//! CPU: the lines and the rectangles end on whole pixels, so they are sharp;
//! the diagonals, the triangles and the chevrons cover the exact area of
//! each pixel that they cross; and the arcs and the half circles, the share
//! of 64 samples of each pixel that falls in them.

#![forbid(unsafe_code)]

mod tables;

#[cfg(test)]
mod tests;

use meiga_core::geometry::Size;

type Point = (f32, f32);
```

- **O comentario do módulo** (`//!`) di o mesmo ca os dous parágrafos de enriba: que caracteres, por que, e como, coas formas do Windows Terminal, en `tables.rs`, ata catro por carácter, coas súas esquinas en fraccións da cela, algunhas desprazadas medias liñas finas. Di tamén como cobre cada forma os seus píxeles: as liñas e os rectángulos, nítidos; as diagonais, os triángulos e os chevróns, a área exacta de cada píxel, coma os polígonos que son; e os arcos e os semicírculos, a parte de 64 mostras de cada píxel que cae neles. Ata `cc9ef0f` dicía que as diagonais e os triángulos tamén se mostraban; atopouno un axente da documentación.
- **`#![forbid(unsafe_code)]`**, coma os outros módulos que non chaman a Windows ([`lib.rs`](#cratesmeiga-rendersrclibrs)): todo son contas con números e porcións, e un índice mal calculado pararía o programa en vez de escribir fóra.
- **`mod tables;`**: as táboas, nun submódulo privado, nun arquivo do cartafol `builtin/`, coma as de `grapheme` en `meiga-core` ([`builtin/tables.rs`](#cratesmeiga-rendersrcbuiltintablesrs)); e **`mod tests;`**, as probas, noutro, que só se compila nelas (`#[cfg(test)]`) ([`builtin/tests.rs`](#cratesmeiga-rendersrcbuiltintestsrs)). Os dous son submódulos de `builtin`, así que ven o seu privado.
- **`Size`**, de `meiga-core`: o tamaño dunha cela, en píxeles. **`Point`**: un punto da cela, en píxeles desde a súa esquina de arriba á esquerda, cara á dereita e cara abaixo, coma di o seu comentario: dous `f32`, porque as formas caen entre píxeles. Non é o `Point` de `meiga-core`, de enteiros.

### As formas: `Shape`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Filled25,
    Filled50,
    Filled75,
    Filled100,
    Inverted50,
    LightLine,
    HeavyLine,
    EmptyRect,
    RoundRect,
    FilledEllipse,
    EmptyEllipse,
    FilledPath,
    LinePath,
}
```

**O que debuxa unha instrución**, coma no Windows Terminal, coma di o comentario: as súas trece formas, na mesma orde e cos mesmos significados, con nomes máis curtos ([`BuiltinGlyphs.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/BuiltinGlyphs.cpp#L33-L48), onde son `Shape_Filled025`, `Shape_Invert050`, `Shape_FilledEllipsis` ou `Shape_ClosedFilledPath`). Cada unha debúxase entre un principio e un fin ([`Instruction`](#as-instrucións-instruction-i-e-count)), coma din os comentarios:

| Forma | Que debuxa | Onde |
|---|---|---|
| `Filled25`, `Filled50`, `Filled75` e `Filled100` | Un rectángulo, cuberto ao 25, ao 50, ao 75 ou ao 100 %. | Os tons, `░ ▒ ▓`; os bloques, `█ ▀ ▄ ▌`, os oitavos, os cuartos e os sextantes; e as metades de ton, de U+1FB8C a U+1FB8F. |
| `Inverted50` | O inverso dun ton medio, que, cun ton liso, é tamén un ton medio. | U+1FB90, o ton medio inverso, e as súas metades, en U+1FB91, U+1FB92 e U+1FB94. |
| `LightLine` e `HeavyLine` | Unha liña do principio ao fin, tan grosa coma unha liña fina, ou coma dúas. | As liñas de caixa, `─ ━ │ ┃ ┼`, tamén as dobres, os trazos e as diagonais, e as barras de powerline. |
| `EmptyRect` | O contorno dun rectángulo, tan groso coma unha liña fina. | As esquinas e os cruces das liñas dobres, coma `╔` ou `╬`. |
| `RoundRect` | O contorno dun rectángulo coas esquinas redondeadas, tan groso coma unha liña fina. | Os arcos, `╭ ╮ ╯ ╰`. |
| `FilledEllipse` e `EmptyEllipse` | Unha elipse co centro no principio, e o fin coma os seus dous raios; ou o seu contorno, tan groso coma unha liña fina. | Os semicírculos de powerline, de U+E0B4 a U+E0B7. |
| `FilledPath` e `LinePath` | Os vértices dun polígono, o principio e o fin de cada instrución cuxa posición horizontal non é `Min`: cheo, ou o seu contorno aberto, tan groso coma unha liña fina. | Os triángulos de powerline e as cuñas da *legacy computing*; e os triángulos de liña de powerline, U+E0B1 e U+E0B3, os chevróns. |

- **Os tons, lisos** (decisión 4): `Filled25`, `Filled50` e `Filled75` cobren cada píxel ao 25, ao 50 ou ao 75 %, igual en toda a cela, coma o Windows Terminal con Direct2D ([`BackendD2D.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/BackendD2D.cpp#L456-L462)), e non coas tramas de puntos do seu camiño por defecto, Direct3D: sen costuras entre celas, e unha cor lisa, que o Escritorio remoto comprime ben. Coa cor do texto mesturada en lineal ([`Font`](#font-e-blending)), `▒` queda xusto na metade entre o texto e o fondo.
- **`Inverted50`**: no Windows Terminal, a trama do ton medio coas cores ao revés; cun ton liso é o mesmo ca `Filled50`, e [`draw`](#unha-forma-tras-outra-draw) debúxaos igual, coma o Windows Terminal con Direct2D, onde os dous son a metade («impossible to differentiate»).
- Deriva `Copy`, para pasala por valor, e `PartialEq` e `Eq`, para comparala: `draw` mira se unha forma é `HeavyLine`, e as probas comparan instrucións.

### As posicións: `Pos`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pos {
    Min,
    Max,
    P0,
    P0Add0_5,
    P1,
    P1Sub0_5,
    P1_2,
    P1_2Sub0_5,
    P1_2Add0_5,
    P1_2Sub1,
    P1_2Add1,
    P1_4,
    P3_4,
    P2_6,
    P3_6,
    P5_6,
    P1_8,
    P3_8,
    P5_8,
    P7_8,
    P2_9,
    P3_9,
    P5_9,
    P6_9,
    P8_9,
    P2_12,
    P3_12,
    P5_12,
    P6_12,
    P8_12,
    P9_12,
    P11_12,
}

impl Pos {
    const fn value(self) -> (f32, f32) {
        match self {
            Pos::Min => (-0.5, 0.0),
            Pos::Max => (1.5, 0.0),
            Pos::P0 => (0.0, 0.0),
            Pos::P0Add0_5 => (0.0, 0.5),
            Pos::P1 => (1.0, 0.0),
            Pos::P1Sub0_5 => (1.0, -0.5),
            Pos::P1_2 => (1.0 / 2.0, 0.0),
            Pos::P1_2Sub0_5 => (1.0 / 2.0, -0.5),
            Pos::P1_2Add0_5 => (1.0 / 2.0, 0.5),
            Pos::P1_2Sub1 => (1.0 / 2.0, -1.0),
            Pos::P1_2Add1 => (1.0 / 2.0, 1.0),
            Pos::P1_4 => (1.0 / 4.0, 0.0),
            Pos::P3_4 => (3.0 / 4.0, 0.0),
            Pos::P2_6 => (2.0 / 6.0, 0.0),
            Pos::P3_6 => (3.0 / 6.0, 0.0),
            Pos::P5_6 => (5.0 / 6.0, 0.0),
            Pos::P1_8 => (1.0 / 8.0, 0.0),
            Pos::P3_8 => (3.0 / 8.0, 0.0),
            Pos::P5_8 => (5.0 / 8.0, 0.0),
            Pos::P7_8 => (7.0 / 8.0, 0.0),
            Pos::P2_9 => (2.0 / 9.0, 0.0),
            Pos::P3_9 => (3.0 / 9.0, 0.0),
            Pos::P5_9 => (5.0 / 9.0, 0.0),
            Pos::P6_9 => (6.0 / 9.0, 0.0),
            Pos::P8_9 => (8.0 / 9.0, 0.0),
            Pos::P2_12 => (2.0 / 12.0, 0.0),
            Pos::P3_12 => (3.0 / 12.0, 0.0),
            Pos::P5_12 => (5.0 / 12.0, 0.0),
            Pos::P6_12 => (6.0 / 12.0, 0.0),
            Pos::P8_12 => (8.0 / 12.0, 0.0),
            Pos::P9_12 => (9.0 / 12.0, 0.0),
            Pos::P11_12 => (11.0 / 12.0, 0.0),
        }
    }
}
```

**Unha posición na cela**, coma no Windows Terminal, coma di o comentario: unha fracción do seu ancho ou do seu alto, e un número de liñas finas que sumar ([`BuiltinGlyphs.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/BuiltinGlyphs.cpp#L50-L137)). Son 32, as mesmas e na mesma orde ca alí, onde caben en 5 bits:

- **`Min` e `Max`**: fóra da cela, media cela antes e media despois, en −0,5 e en 1,5, coma di o seu comentario: a forma segue máis aló do bordo, e córtase nel. Os arcos son rectángulos redondeados desde o medio da cela ata `Max`, ou desde `Min` ata o medio, dos que só cae na cela unha esquina; e as esquinas e os cruces das liñas dobres, rectángulos baleiros, igual. Nun polígono, un principio ou un fin en `Min` non é un vértice: un triángulo son dúas instrucións, catro puntos, e o último é (`Min`, `Min`).
- **`P0` e `P1`**, os bordos da cela, e **`P1_2`**, o medio; e as fraccións: os cuartos, `P1_4` e `P3_4`; os sextos, de `P2_6` a `P5_6`, dos trazos dobres; os oitavos, de `P1_8` a `P7_8`; os novenos, de `P2_9` a `P8_9`, dos trazos triplos e das filas dos sextantes, os tercios, `P3_9` e `P6_9`; e os doceavos, de `P2_12` a `P11_12`, dos trazos cuádruplos.
- **Os desprazamentos**, en liñas finas: media liña, en `P0Add0_5`, `P1Sub0_5`, `P1_2Sub0_5` e `P1_2Add0_5`, e unha enteira, en `P1_2Sub1` e `P1_2Add1`. Coa media liña, a horizontal dunha esquina, coma a de `┌`, empeza no bordo da vertical, e cobre o cadrado onde se cruzan; e as puntas dos chevróns de powerline e os contornos dos seus semicírculos de liña quedan dentro da cela. Coa liña enteira, as liñas dobres, dúas finas cun oco dunha entre elas (decisión 3), van unha a cada lado do medio.
- **`value`**: a fracción e as liñas de cada posición, coma `Pos_Lut` no Windows Terminal, coma di o comentario. As fraccións calcúlanse en `f32`, coma alí (`2.0 / 9.0`, e non un número escrito con menos cifras), así que a mesma forma remata nos mesmos píxeles.

### As instrucións: `Instruction`, `i` e `COUNT`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Instruction {
    shape: Shape,
    begin: [Pos; 2],
    end: [Pos; 2],
}

const fn i(shape: Shape, begin_x: Pos, begin_y: Pos, end_x: Pos, end_y: Pos) -> Instruction {
    Instruction {
        shape,
        begin: [begin_x, begin_y],
        end: [end_x, end_y],
    }
}

pub const COUNT: usize =
    tables::BOX_DRAWING.len() + tables::POWERLINE.len() + tables::LEGACY_COMPUTING.len() - 1;
```

- **`Instruction`**: unha forma dun carácter, coma di o comentario: o que debuxa (`shape`), e o seu principio e o seu fin, cada un coa súa posición horizontal e a vertical. No Windows Terminal son 32 bits, os 4 da forma e os 5 de cada posición ([`BuiltinGlyphs.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/BuiltinGlyphs.cpp#L17-L31)); eiquí, unha estrutura cos dous `enum`.
- **`i`**: unha instrución, na orde das táboas do Windows Terminal, coma di o comentario: a forma, e as posicións horizontal e vertical do principio e do fin, coma `Instruction{ Shape_LightLine, Pos_0_1, Pos_1_2, Pos_1_1, Pos_1_2 }` alí, que eiquí é `i(LightLine, P0, P1_2, P1, P1_2)`, a de `─`. É `const fn`, así que as táboas, `static`, fanse ao compilar.
- **`COUNT`**: cantos caracteres debuxa meiga por si mesmo, coma di o comentario: todos os das táboas, 160, 16 e 149, menos U+1FB93, que Unicode non asignou e non ten formas: 324. É a capacidade da caché destes glifos de [`Font`](#font-e-blending), que así nunca bota ningún; e as probas comproban que son os que debuxa `draws`.

### Que debuxa: `instructions`, `draws` e `rasterize`

```rust
fn instructions(c: char) -> Option<&'static [Instruction]> {
    let code = c as usize;
    let shapes: &[Instruction] = match code {
        0x2500..=0x259F => tables::BOX_DRAWING[code - 0x2500],
        0xE0B0..=0xE0BF => tables::POWERLINE[code - 0xE0B0],
        0x1_FB00..=0x1_FB94 => tables::LEGACY_COMPUTING[code - 0x1_FB00],
        _ => return None,
    };
    (!shapes.is_empty()).then_some(shapes)
}

pub fn draws(c: char) -> bool {
    instructions(c).is_some()
}

pub fn rasterize(c: char, cell: Size, coverage: &mut [u8]) -> bool {
    let Some(shapes) = instructions(c) else {
        return false;
    };
    let (width, height) = (cell.width as usize, cell.height as usize);
    let area = width * height;
    if area == 0 || coverage.len() < area {
        return false;
    }
    let mut mask = Mask {
        width,
        height,
        coverage: vec![0.0; area],
    };
    draw(&mut mask, shapes, cell.width as f32, cell.height as f32);
    for (out, &value) in coverage.iter_mut().zip(&mask.coverage) {
        // Between 0 and 1, so the conversion neither saturates nor wraps.
        *out = (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    true
}
```

- **`instructions`**: as formas de `c`, se meiga o debuxa, coma di o comentario: a entrada da táboa do seu rango, polo seu número menos o primeiro do rango. Os rangos son os do Windows Terminal ([`BuiltinGlyphs.h`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/BuiltinGlyphs.h#L12-L23)), e a lonxitude de cada táboa está no seu tipo, así que o índice nunca sae dela. Un carácter sen formas, U+1FB93, dá `None`, coma un de fóra dos rangos (`then_some`).
- **`draws`**: se meiga debuxa `c` por si mesmo, e non coa fonte, coma di o comentario: se ten formas. Úsao `Font` para escoller a caché dunha cela ([`slot`](#cratesmeiga-rendersrctextrs)).
- **`rasterize`**: escribe en `coverage`, unha cela de `cell` píxeles sen tinta, fila tras fila, a cobertura de `c`, de 0, nada, a 255, toda, se meiga o debuxa; e di se o debuxa, coma di o comentario. Paso a paso:
  1. **As formas**: sen elas, `false`.
  2. **A cela**: se non ten píxeles, ou se non cabe en `coverage`, `false`, e non escribe nada, coma di o comentario.
  3. **A máscara** ([`Mask`](#a-cobertura-mask-e-overlap)): a cobertura da cela, de 0 a 1, en `f32`, mentres [`draw`](#unha-forma-tras-outra-draw) debuxa as formas, co ancho e o alto da cela tamén en `f32`.
  4. **Os bytes**: a cobertura de cada píxel, en 255 partes, redondeada. Entre 0 e 1, coma di o comentario, así que `as u8` nin satura nin dá a volta. Escribe todos os píxeles da cela, tamén os que non teñen tinta.

- **Calquera tamaño de cela**: as formas son fraccións da cela, así que o mesmo carácter enche unha de 9 × 19 píxeles, a de Cascadia Mono a 12 puntos e 96 DPI, e unha de 19 × 38, a de 192 DPI; cada zoom, que cambia a cela, rasteriza os seus.
- **Cantas veces**: unha por carácter e fonte, a primeira vez que se debuxa; despois, `Font` debuxa a cobertura gardada na súa caché. Cada vez reserva a súa máscara: 324 como moito por fonte.

### A cobertura: `Mask` e `overlap`

```rust
struct Mask {
    width: usize,
    height: usize,
    coverage: Vec<f32>,
}
```

**A cobertura dunha cela, de 0 a 1, mentres se debuxan as súas formas**, coma di o comentario: o seu ancho e o seu alto, en píxeles, e unha cobertura por píxel, fila tras fila, en `f32`. As formas debúxanse nela unha sobre outra, cos seus métodos, `add`, `rect`, `sample` e `span`, e a cobertura pasa a bytes ao final, unha vez ([`rasterize`](#que-debuxa-instructions-draws-e-rasterize)).

```rust
fn add(&mut self, x: usize, y: usize, amount: f32) {
    let pixel = &mut self.coverage[y * self.width + x];
    *pixel += amount * (1.0 - *pixel);
}
```

**`add`** suma `amount` de cobertura ao píxel (`x`, `y`), sobre a que xa ten, coma Direct2D debuxa unha forma sobre outra, coma di o comentario: `c + a(1 − c)`, coma a opacidade na operación *over* das cores ([`over`](#over)). Dúas formas ao 50 % dan o 75 %, e unha enteira, o 100 %; e a suma nunca pasa de 1: onde se cruzan dúas liñas, coma en `┼`, o píxel queda cuberto, e nada máis.

```rust
fn rect(&mut self, left: f32, top: f32, right: f32, bottom: f32, alpha: f32) {
    let (left, right) = (left.min(right), left.max(right));
    let (top, bottom) = (top.min(bottom), top.max(bottom));
    let (columns, rows) = (
        self.span(left, right, self.width),
        self.span(top, bottom, self.height),
    );
    for y in rows.clone() {
        let down = overlap(y, top, bottom);
        for x in columns.clone() {
            let amount = down * overlap(x, left, right) * alpha;
            if amount > 0.0 {
                self.add(x, y, amount);
            }
        }
    }
}
```

**`rect`** cobre `alpha` da parte de cada píxel que está dentro do rectángulo de (`left`, `top`) a (`right`, `bottom`), coma di o comentario: a área exacta, o que o rectángulo cobre do píxel en horizontal polo que cobre en vertical ([`overlap`](#a-cobertura-mask-e-overlap)), e pola cobertura da forma. Un rectángulo cos bordos en píxeles enteiros cobre os seus píxeles enteiros: as liñas e os bloques, nítidos. As esquinas poden vir en calquera orde, e só se miran os píxeles da cela (`span`), así que o rectángulo se corta nela.

```rust
fn sample(
    &mut self,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    inside: impl Fn(f32, f32) -> bool,
) {
    const SIDE: usize = 8;
    let (columns, rows) = (
        self.span(left, right, self.width),
        self.span(top, bottom, self.height),
    );
    for y in rows {
        for x in columns.clone() {
            let mut count = 0;
            for sy in 0..SIDE {
                let py = y as f32 + (sy as f32 + 0.5) / SIDE as f32;
                for sx in 0..SIDE {
                    let px = x as f32 + (sx as f32 + 0.5) / SIDE as f32;
                    count += usize::from(inside(px, py));
                }
            }
            if count > 0 {
                self.add(x, y, count as f32 / (SIDE * SIDE) as f32);
            }
        }
    }
}
```

**`sample`** cobre cada píxel de `left` a `right` e de `top` a `bottom` tanto coma se cumpre `inside` nas súas mostras, 8 × 8, no medio de cada un dos seus cadrados, coma di o comentario: a cobertura é a parte das 64 mostras que están na forma. Úsano os arcos e as elipses, cuxa área exacta nun píxel custaría unha integral; 64 mostras dan 65 coberturas distintas. Un píxel enteiro dentro ou fóra da forma queda enteiro ou baleiro, coma nun rectángulo.

```rust
fn span(&self, start: f32, end: f32, count: usize) -> std::ops::Range<usize> {
    // Rounded out to whole pixels, and cut to the cell, so the
    // conversions neither saturate nor wrap.
    let first = start.floor().clamp(0.0, count as f32) as usize;
    let last = end.ceil().clamp(0.0, count as f32) as usize;
    first..last.max(first)
}
```

**`span`**: os píxeles de `start` a `end`, dos `count` dunha dimensión da cela, coma di o comentario: redondeados cara a fóra, a píxeles enteiros, e cortados á cela, así que as conversións nin saturan nin dan a volta, coma di o outro. Un tramo ao revés queda baleiro (`max`).

```rust
fn overlap(index: usize, start: f32, end: f32) -> f32 {
    let index = index as f32;
    (end.min(index + 1.0) - start.max(index)).max(0.0)
}
```

**`overlap`**: canto do píxel `index`, de `index` a `index + 1`, está entre `start` e `end`, coma di o comentario: a parte común dos dous tramos, ou 0 se non a teñen.

### Unha forma tras outra: `draw`

```rust
fn draw(mask: &mut Mask, shapes: &[Instruction], width: f32, height: f32) {
    // A sixth of the width of the cell is about the light line of the box
    // drawing characters of Cascadia Mono, and five of them, the radius of
    // its arcs, as Windows Terminal measured.
    let light = (width / 6.0).round().max(1.0);
    let radius = (light * 5.0).min(width.min(height) * 0.5);
    let mut corners: Vec<Point> = Vec::new();
    for instruction in shapes {
        let shape = instruction.shape;
        let place = |pos: Pos, size: f32| {
            let (fraction, lines) = pos.value();
            fraction * size + lines * light
        };
        let (begin_x, begin_y) = (
            place(instruction.begin[0], width),
            place(instruction.begin[1], height),
        );
        let (end_x, end_y) = (
            place(instruction.end[0], width),
            place(instruction.end[1], height),
        );
        let thickness = if shape == Shape::HeavyLine {
            light * 2.0
        } else {
            light
        };
        let half = thickness * 0.5;
        let hollow = matches!(shape, Shape::EmptyRect | Shape::RoundRect);
        let line = matches!(shape, Shape::LightLine | Shape::HeavyLine);
        // A stroke is centred on its path. To end on whole pixels, the
        // edges of a stroke are rounded, and not its middle; and the
        // positions are rounded in the cell, as in Windows Terminal, so
        // every cell of a size draws the same pixels.
        let offset_x = if hollow || (line && begin_x == end_x) {
            half
        } else {
            0.0
        };
        let offset_y = if hollow || (line && begin_y == end_y) {
            half
        } else {
            0.0
        };
        let begin = (
            (begin_x - offset_x).round() + offset_x,
            (begin_y - offset_y).round() + offset_y,
        );
        let end = (
            (end_x + offset_x).round() - offset_x,
            (end_y + offset_y).round() - offset_y,
        );
        match shape {
            Shape::Filled25 => mask.rect(begin.0, begin.1, end.0, end.1, 0.25),
            Shape::Filled50 | Shape::Inverted50 => mask.rect(begin.0, begin.1, end.0, end.1, 0.5),
            Shape::Filled75 => mask.rect(begin.0, begin.1, end.0, end.1, 0.75),
            Shape::Filled100 => mask.rect(begin.0, begin.1, end.0, end.1, 1.0),
            Shape::LightLine | Shape::HeavyLine => {
                if begin.0 == end.0 {
                    mask.rect(begin.0 - half, begin.1, end.0 + half, end.1, 1.0);
                } else if begin.1 == end.1 {
                    mask.rect(begin.0, begin.1 - half, end.0, end.1 + half, 1.0);
                } else {
                    stroke(mask, &[begin, end], thickness);
                }
            }
            Shape::EmptyRect => {
                let (left, top, right, bottom) = (begin.0, begin.1, end.0, end.1);
                mask.rect(left - half, top - half, right + half, top + half, 1.0);
                mask.rect(left - half, bottom - half, right + half, bottom + half, 1.0);
                mask.rect(left - half, top + half, left + half, bottom - half, 1.0);
                mask.rect(right - half, top + half, right + half, bottom - half, 1.0);
            }
            Shape::RoundRect => round_rect(mask, begin, end, radius, half),
            Shape::FilledEllipse => {
                // The centre and the radii are not rounded.
                let (centre, radii) = ((begin_x, begin_y), (end_x, end_y));
                ellipse(mask, centre, radii, None);
            }
            Shape::EmptyEllipse => ellipse(mask, (begin_x, begin_y), (end_x, end_y), Some(half)),
            Shape::FilledPath | Shape::LinePath => {
                if instruction.begin[0] != Pos::Min {
                    corners.push(begin);
                }
                if instruction.end[0] != Pos::Min {
                    corners.push(end);
                }
            }
        }
    }
    match shapes.first().map(|instruction| instruction.shape) {
        Some(Shape::FilledPath) => polygon(mask, &corners),
        Some(Shape::LinePath) => stroke(mask, &corners, light),
        _ => {}
    }
}
```

**Debuxa `shapes` en `mask`**, unha cela de `width` × `height` píxeles, coma di o comentario, coas contas de `DrawBuiltinGlyph` do Windows Terminal ([`BuiltinGlyphs.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/BuiltinGlyphs.cpp#L1824-L1981)). Paso a paso:

1. **A liña fina**: un sexto do ancho da cela, redondeado, e polo menos 1 píxel. Coma di o comentario, é máis ou menos a das liñas de caixa de Cascadia Mono, coma mediu o Windows Terminal ([L1843–L1846](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/BuiltinGlyphs.cpp#L1843-L1846); decisión 3): a 12 puntos, 2 píxeles a 96, 120 e 144 DPI, e 3 a 168 e 192, e Cascadia Mono ten de 1,75 a 3,25 píxeles de tinta, cos bordos suavizados. **O raio** dos arcos, cinco liñas finas, como moito a metade do lado máis curto da cela, coma alí; [`round_rect`](#os-arcos-round_rect) limítao máis.
2. **As posicións** de cada instrución (`place`): a fracción da cela máis as liñas finas, en píxeles, para o principio e o fin, en horizontal e en vertical.
3. **O grosor** do trazo: o dunha liña grosa, `HeavyLine`, dúas finas; o das outras formas con trazo, unha. `half` é a súa metade.
4. **O redondeo**, coma no Windows Terminal ([L1878–L1889](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/BuiltinGlyphs.cpp#L1878-L1889)): as posicións redondéanse ao píxel enteiro máis preto, desde a esquina da cela, así que todas as celas dun tamaño debuxan os mesmos píxeles, coma di o comentario. Pero un trazo vai centrado na súa liña, e o que ten que caer en píxeles enteiros son os seus bordos, e non o seu medio: nos rectángulos baleiros e nos redondeados (`hollow`), e nas liñas rectas, no sentido no que teñen grosor (`line`, cando o principio e o fin están na mesma columna ou na mesma fila), o principio móvese media liña cara a atrás, redondéase e volta, e o fin, media liña cara a adiante. Unha `│` de 2 píxeles nunha cela de 9 ten o medio en 4,5 e o bordo esquerdo en 3,5, que redondea a 4: cobre os píxeles 4 e 5. Os rectángulos cheos e os vértices dos polígonos redondéanse tal cal.
5. **A forma**:
   - os rectángulos cheos, con `rect`, cada un coa súa cobertura; `Inverted50`, coma `Filled50`;
   - as liñas: unha vertical ou unha horizontal, un rectángulo do seu grosor, centrado nela, do principio ao fin, nítido; as outras, as diagonais, con [`stroke`](#as-liñas-quebradas-stroke-e-bounds), suavizadas. Coma no Windows Terminal, que as debuxa con `DrawLine` de Direct2D, cos extremos planos;
   - o contorno dun rectángulo, catro rectángulos do grosor dunha liña fina: o lado de arriba e o de abaixo, enteiros, coas esquinas, e os dous dos lados, entre eles, sen pisalos;
   - o contorno redondeado, con [`round_rect`](#os-arcos-round_rect), co raio;
   - as elipses, con [`ellipse`](#as-elipses-ellipse), co centro e os raios sen redondear, coma di o comentario, coma no Windows Terminal; e os seus contornos, con media liña a cada lado;
   - os polígonos e as liñas quebradas: os seus vértices, o principio e o fin de cada instrución, agás os que teñen a posición horizontal en `Min`. O Windows Terminal mira se esa posición é 0, o número de `Pos_Min`.
6. **Ao final**, se as instrucións son dun polígono, coma di a forma da primeira, coma no Windows Terminal: o polígono cheo, con [`polygon`](#os-polígonos-polygon-area_in_pixel-e-clip), ou a liña quebrada, cunha liña fina, con [`stroke`](#as-liñas-quebradas-stroke-e-bounds). Nas táboas, un carácter con polígono non ten outras formas.

- **Unha forma sobre outra**: cada unha suma a súa cobertura á que xa hai ([`add`](#a-cobertura-mask-e-overlap)), coma no Windows Terminal, onde Direct2D as debuxa unha tras outra.
- **Cortado á cela**: as formas que pasan dos bordos, coma as que van ata `Min` ou `Max`, córtanse neles, porque `rect`, `sample` e `polygon` só miran os píxeles da cela; coma no Windows Terminal, que recorta cada glifo á súa cela (`PushAxisAlignedClip`).
- **As mesmas posicións, o mesmo grosor e o mesmo redondeo** ca no Windows Terminal, coas contas en `f32` na mesma orde: as liñas e os rectángulos cobren os mesmos píxeles ca alí, e as liñas de dous caracteres veciños, de calquera clase, caen nos mesmos píxeles: unha `┼` continúa a `─` e a `│` sen chanzo. O suavizado das diagonais, dos triángulos, dos arcos e dos semicírculos é o de meiga, e non o de Direct2D; e o raio dos arcos pode ser medio píxel menor (decisión 8).

### Os arcos: `round_rect`

```rust
fn round_rect(mask: &mut Mask, begin: Point, end: Point, radius: f32, half: f32) {
    let (cell_width, cell_height) = (mask.width as f32, mask.height as f32);
    let (left, top) = (begin.0.min(end.0), begin.1.min(end.1));
    let (right, bottom) = (begin.0.max(end.0), begin.1.max(end.1));
    let mut radius = radius;
    for (x, y, rightwards, downwards) in [
        (left, top, true, true),
        (right, top, false, true),
        (left, bottom, true, false),
        (right, bottom, false, false),
    ] {
        if (0.0..=cell_width).contains(&x) && (0.0..=cell_height).contains(&y) {
            let room_x = if rightwards { cell_width - x } else { x };
            let room_y = if downwards { cell_height - y } else { y };
            radius = radius.min(room_x).min(room_y);
        }
    }
    let centre = ((left + right) * 0.5, (top + bottom) * 0.5);
    let size = ((right - left) * 0.5, (bottom - top) * 0.5);
    let radius = radius.min(size.0).min(size.1);
    mask.sample(
        left - half,
        top - half,
        right + half,
        bottom + half,
        |x, y| {
            // How far the point is from the outline: negative inside.
            let qx = (x - centre.0).abs() - size.0 + radius;
            let qy = (y - centre.1).abs() - size.1 + radius;
            let outside = qx.max(0.0).hypot(qy.max(0.0));
            let distance = outside + qx.max(qy).min(0.0) - radius;
            distance.abs() <= half
        },
    );
}
```

**O contorno do rectángulo de `begin` a `end`, coas esquinas redondeadas co raio `radius`, `half` píxeles a cada lado del**, coma di o comentario. As táboas úsano só nos arcos, `╭ ╮ ╯ ╰`, cun rectángulo do que só cae na cela unha esquina, coas súas dúas medias liñas. Paso a paso:

1. **Os lados** do rectángulo, sexa cal sexa a orde do principio e do fin.
2. **O raio, limitado** (decisión 8): coma di o comentario, para cada esquina que está na cela, o espazo desde ela, o medio da liña, ata os bordos aos que van os seus lados, á dereita e abaixo na de `╭`. O raio é como moito ese espazo, así que a curva remata antes do bordo, e chega a el recta, coma a liña que se xunta con ela alí, a `─` ou a `│` da cela veciña. As esquinas de fóra, en `Min` ou en `Max`, non contan.
3. **O centro e a metade do tamaño** do rectángulo, e o raio, como moito esa metade.
4. **As mostras** ([`sample`](#a-cobertura-mask-e-overlap)), desde o rectángulo medrado medio grosor: cada unha está no trazo se a súa distancia ao contorno, negativa dentro, coma di o comentario, é como moito `half`. `qx` e `qy` son o que a mostra pasa, en cada eixe, do rectángulo encollido polo raio; `outside`, a súa distancia a el por fóra; e a distancia ao contorno, esa menos o raio, ou, dentro do rectángulo encollido, a maior das dúas, que é negativa, menos o raio: nos lados, a distancia á súa liña, e nas esquinas, a distancia ao centro do arco menos o raio.

- **Por que o límite.** O Windows Terminal debuxa os arcos con `DrawRoundedRectangle` de Direct2D, co seu raio, sen máis límite ([L1922–L1927](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/BuiltinGlyphs.cpp#L1922-L1927)). Cando a liña non pode ir no medio da cela, coma di o comentario, cun ancho impar e unha liña de 2 píxeles, coma na cela de 9 × 19 a 96 DPI, ou cun ancho par e unha liña impar, o arco de alí aínda vai curvado no bordo, porque o seu centro queda medio píxel fóra da cela: na xunta cunha `─`, o último píxel do arco queda a 231 e 40 de 255 na cela de 9 × 19, e a 215 e 60 na de 6 × 13, onde a liña ten 255 e 0, un pequeno chanzo en cada xunta dun marco `╭──╮`, dos que hai moitos nas TUI de agora, coma Copilot CLI, btop ou lazygit. Co límite, o último píxel do arco queda a 247 e 12 na de 9 × 19, e apártase da liña 20 de 255 como moito, nas máis pequenas, e á vista o arco é medio píxel máis pequeno cando a liña non vai centrada. Na cela de 14 × 28, a de 144 DPI, o raio é o mesmo ca alí, 7.
- **As partes rectas**, cos bordos en píxeles enteiros, quedan nítidas, porque as 64 mostras dun píxel caen todas dentro ou todas fóra; só o arco se suaviza.

### As elipses: `ellipse`

```rust
fn ellipse(mask: &mut Mask, centre: Point, radii: (f32, f32), half: Option<f32>) {
    let grow = half.unwrap_or(0.0);
    let within = |grow: f32, x: f32, y: f32| {
        let (rx, ry) = (radii.0 + grow, radii.1 + grow);
        let (dx, dy) = ((x - centre.0) / rx, (y - centre.1) / ry);
        // An outline thicker than its ellipse, as in a cell wider than
        // high, leaves no inside.
        rx.min(ry) > 0.0 && dx * dx + dy * dy <= 1.0
    };
    let (width, height) = (mask.width as f32, mask.height as f32);
    mask.sample(0.0, 0.0, width, height, |x, y| {
        within(grow, x, y) && (half.is_none() || !within(-grow, x, y))
    });
}
```

**A elipse centrada en `centre` cos raios `radii`, ou, con `half`, o seu contorno, `half` píxeles a cada lado dela**, coma di o comentario. As táboas úsana só nos semicírculos de powerline, de U+E0B4 a U+E0B7: unha elipse co centro no medio do bordo esquerdo ou do dereito, co ancho da cela e a metade do alto coma raios, da que a cela corta a metade.

- **`within`**: se un punto está dentro da elipse cos raios medrados `grow` píxeles: as súas distancias ao centro, divididas polos raios, á segunda, suman como moito 1. Cun raio que non é positivo, ningún, coma di o comentario: un contorno máis groso ca a súa elipse, coma o dos semicírculos de powerline nunha cela máis ancha ca alta, onde a metade do alto é menos dunha liña fina, non deixa interior, e cobre o mesmo ca o semicírculo cheo. Desde `c6a611a`: ata entón, o interior, cun raio negativo, deixaba un oco fino polo medio deles. Ningunha fonte de meiga dá esas celas.
- **As mostras**, en toda a cela ([`sample`](#a-cobertura-mask-e-overlap)): dentro da elipse ou, no contorno, dentro da medrada media liña e fóra da encollida media liña. A cela é pequena, e un píxel sen elipse non suma nada. Desde `dfbdfc9`: ata entón, só se mostraba o rectángulo da elipse, con gardas que ningunha cela precisa.

### Os polígonos: `polygon`, `area_in_pixel` e `clip`

```rust
fn polygon(mask: &mut Mask, corners: &[Point]) {
    if corners.len() < 3 {
        return;
    }
    let (left, top, right, bottom) = bounds(corners);
    let (columns, rows) = (
        mask.span(left, right, mask.width),
        mask.span(top, bottom, mask.height),
    );
    let mut scratch = (Vec::new(), Vec::new());
    for y in rows {
        for x in columns.clone() {
            let area = area_in_pixel(corners, x as f32, y as f32, &mut scratch);
            if area > 0.0 {
                mask.add(x, y, area.min(1.0));
            }
        }
    }
}

fn area_in_pixel(corners: &[Point], x: f32, y: f32, scratch: &mut (Vec<Point>, Vec<Point>)) -> f32 {
    let (first, second) = scratch;
    clip(corners, first, |p| p.0 - x);
    clip(first, second, |p| x + 1.0 - p.0);
    clip(second, first, |p| p.1 - y);
    clip(first, second, |p| y + 1.0 - p.1);
    let mut twice = 0.0;
    for (index, &(ax, ay)) in second.iter().enumerate() {
        let (bx, by) = second[(index + 1) % second.len()];
        twice += ax * by - bx * ay;
    }
    (twice * 0.5).abs()
}

fn clip(corners: &[Point], out: &mut Vec<Point>, inside: impl Fn(Point) -> f32) {
    out.clear();
    let Some(&last) = corners.last() else {
        return;
    };
    let (mut previous, mut before) = (last, inside(last));
    for &corner in corners {
        let now = inside(corner);
        if (now >= 0.0) != (before >= 0.0) {
            // Where the edge crosses the line.
            let t = before / (before - now);
            out.push((
                previous.0 + (corner.0 - previous.0) * t,
                previous.1 + (corner.1 - previous.1) * t,
            ));
        }
        if now >= 0.0 {
            out.push(corner);
        }
        (previous, before) = (corner, now);
    }
}
```

**`polygon`** enche o polígono de vértices `corners`, que non se cruza consigo mesmo: cada píxel, tanto coma a área exacta del que cobre o polígono, coma di o comentario, así que un polígono e o seu reflexo cobren os seus píxeles igual, coma mira `the_powerline_separators_mirror_each_other` cos de powerline. Son os triángulos de powerline e as cuñas da *legacy computing*, e os contornos das diagonais e dos chevróns ([`stroke`](#as-liñas-quebradas-stroke-e-bounds)). Paso a paso: menos de tres vértices non teñen área; os píxeles do rectángulo que os contén ([`bounds`](#as-liñas-quebradas-stroke-e-bounds)), cortado á cela; e en cada un, a súa área (`area_in_pixel`), como moito 1, súmase á súa cobertura. Os dous vectores de `scratch` sérvenlle a todos os píxeles.

**`area_in_pixel`**: canto cobre o polígono do píxel que vai de (`x`, `y`) a (`x + 1`, `y + 1`), coma di o comentario: o polígono, cortado ao píxel, un lado tras outro, co algoritmo de Sutherland e Hodgman ([Wikipedia](https://en.wikipedia.org/wiki/Sutherland%E2%80%93Hodgman_algorithm)), e a área do que queda, coa fórmula do cordón ([Wikipedia](https://en.wikipedia.org/wiki/Shoelace_formula)): a metade da suma, en cada lado, de `ax * by - bx * ay`, sen signo, que non depende do sentido dos vértices. Catro cortes, polo lado esquerdo do píxel, polo dereito, polo de arriba e polo de abaixo, cada un do vector que deixou o anterior ao outro. Cun polígono cóncavo, coma o das cuñas de U+1FB68 a U+1FB6B, o corte pode deixar bordos sen ancho ao longo dos lados do píxel, coma di o comentario, que non suman área.

**`clip`**: escribe en `out` a parte do polígono `corners` onde `inside` non é negativo, coma di o comentario: a liña onde é 0 corta o polígono. Para cada lado, do vértice de antes a este, se cruza a liña, o punto onde a cruza, coma di o outro comentario, que está a `t` do camiño; e se o vértice está dentro, el. `inside` é a distancia ata un lado do píxel, positiva dentro: `p.0 - x`, á dereita do lado esquerdo.

### As liñas quebradas: `stroke` e `bounds`

```rust
fn stroke(mask: &mut Mask, points: &[Point], thickness: f32) {
    let half = thickness * 0.5;
    let mut path: Vec<Point> = Vec::with_capacity(points.len());
    for &point in points {
        if path.last() != Some(&point) {
            path.push(point);
        }
    }
    if path.len() < 2 {
        return;
    }
    // The normal to the left of each segment, of length 1.
    let normal = |from: Point, to: Point| {
        let length = (to.0 - from.0).hypot(to.1 - from.1);
        (-(to.1 - from.1) / length, (to.0 - from.0) / length)
    };
    let offset = |point: Point, (nx, ny): Point, side: f32| {
        (point.0 + side * nx * half, point.1 + side * ny * half)
    };
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let start = normal(path[0], path[1]);
    left.push(offset(path[0], start, 1.0));
    right.push(offset(path[0], start, -1.0));
    for corner in path.windows(3) {
        let [a, v, b] = [corner[0], corner[1], corner[2]];
        let (n1, n2) = (normal(a, v), normal(v, b));
        // Where the edges of the two segments meet, on each side: along
        // the line halfway between their normals, as far as the cosine of
        // the turn, their dot product, says.
        let cosine = n1.0 * n2.0 + n1.1 * n2.1;
        let reach = half / (1.0 + cosine);
        let (along_x, along_y) = ((n1.0 + n2.0) * reach, (n1.1 + n2.1) * reach);
        left.push((v.0 + along_x, v.1 + along_y));
        right.push((v.0 - along_x, v.1 - along_y));
    }
    let end = normal(path[path.len() - 2], path[path.len() - 1]);
    left.push(offset(path[path.len() - 1], end, 1.0));
    right.push(offset(path[path.len() - 1], end, -1.0));
    left.extend(right.into_iter().rev());
    polygon(mask, &left);
}

fn bounds(points: &[Point]) -> (f32, f32, f32, f32) {
    let mut out = (
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    );
    for &(x, y) in points {
        out = (out.0.min(x), out.1.min(y), out.2.max(x), out.3.max(y));
    }
    out
}
```

**`stroke`** traza a liña aberta que pasa por `points`, de `thickness` píxeles, centrada nela, cos extremos planos e as xuntas en punta, coma Direct2D traza un camiño por defecto, coma di o comentario: o polígono do seu contorno, que enche [`polygon`](#os-polígonos-polygon-area_in_pixel-e-clip), coa área exacta de cada píxel. Son as diagonais, de dous puntos, `╱ ╲ ╳` e as barras de powerline, e os chevróns de powerline, U+E0B1 e U+E0B3, de tres. Paso a paso:

1. **Os puntos**, sen os repetidos seguidos; con menos de dous, non hai liña.
2. **A normal de cada segmento**, de lonxitude 1, coma di o comentario: o segmento xirado un cuarto de volta e dividido pola súa lonxitude.
3. **Os extremos**: o primeiro punto e o último, movidos media liña a cada lado pola normal do seu segmento, sen pasar deles: planos.
4. **As xuntas**: en cada punto do medio, onde se cruzan os bordos dos dous segmentos, a cada lado, coma di o comentario: na liña que vai polo medio das dúas normais, tan lonxe coma di o coseno do xiro, o seu produto escalar. A suma das dúas normais apunta polo medio delas, e mide 2 cos(θ/2), se o xiro é θ; multiplicada pola media liña e dividida por 1 + cos θ, que é 2 cos²(θ/2), dá un punto a media liña dividida por cos(θ/2) do vértice: a punta da xunta.
5. **O contorno**: os puntos dun lado, cara a adiante, e os do outro, cara a atrás.

- **Sen límite nas puntas.** Direct2D corta plana unha xunta cuxa punta quedaría a máis de dez medias liñas do vértice, coma di o comentario; os únicos camiños das táboas, os chevróns, xiran uns 90° nunha cela máis alta ca ancha, coma as das fontes, e a súa punta queda como moito a 1,4 medias liñas do vértice, lonxe diso. Desde `dfbdfc9`: ata entón, `stroke` tiña ese límite, e unha xunta plana para unha liña que volta sobre si mesma, que os chevróns nunca alcanzan; e desde `629dc5d`, o comentario di que é nunha cela máis alta ca ancha, porque nunha moi achatada os chevróns xiran máis. E desde `c6a611a`, o produto escalar das normais súmase enteiro antes de sumarlle o 1, coma antes de `dfbdfc9`: na outra orde, as xuntas dos chevróns movíanse unha unidade na última cifra, e algúns dos seus píxeles, 1 de 255, en celas que as probas non debuxan.
- **O chevrón da esquerda, máis curto.** A punta de U+E0B1 está media liña dentro do bordo dereito (`P1Sub0_5`), e a de U+E0B3, media liña dentro do esquerdo (`P0Add0_5`). Cunha liña fina impar, as dúas posicións redondéanse lonxe do 0, e a de U+E0B3 queda un píxel máis lonxe do seu bordo: o chevrón que apunta á esquerda é un píxel máis curto ca o da dereita, coma no Windows Terminal.

**`bounds`**: o rectángulo máis pequeno con todos os `points`, coma di o comentario: o mínimo e o máximo de cada coordenada, desde os infinitos.

## `crates/meiga-render/src/builtin/tables.rs`

Desde a subfase 8.2: **as formas de cada carácter que meiga debuxa por si mesmo**, as de [`builtin`](#cratesmeiga-rendersrcbuiltinrs) ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md), decisión 5). Copiadas do Windows Terminal v1.25.3131.0, das liñas 139 a 1766 de [`BuiltinGlyphs.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/BuiltinGlyphs.cpp#L139-L1766), e traducidas a Rust cun script de Python, instrución a instrución: `Instruction{ Shape_LightLine, Pos_0_1, Pos_1_2, Pos_1_1, Pos_1_2 }` alí é `i(LightLine, P0, P1_2, P1, P1_2)` eiquí ([`Shape`](#as-formas-shape), [`Pos`](#as-posicións-pos) e [`i`](#as-instrucións-instruction-i-e-count)). Teñen as mesmas 644 instrucións ca alí, nos mesmos 325 caracteres, e os mesmos comentarios, cun cambio: o nome de U+257F, que alí di «BOX DRAWINGS HEAVY UP AND LIGHT DOW», e eiquí, coma en Unicode, «… LIGHT DOWN». Unha mostra de cada táboa:

```rust
//! The shapes of the characters that meiga draws itself (ADR 0053), copied
//! from Windows Terminal v1.25.3131.0, `src/renderer/atlas/BuiltinGlyphs.cpp`,
//! lines 139 to 1766: up to four shapes for each character, with
//! the corners of each one as fractions of the cell, some moved by halves of
//! the light line.
//!
//! Copyright (c) Microsoft Corporation. Licensed under the MIT license (see
//! THIRD-PARTY-NOTICES.txt).

use super::Pos::*;
use super::Shape::*;
use super::{Instruction, i};

#[rustfmt::skip]
pub(super) static BOX_DRAWING: [&[Instruction]; 160] = [
    // U+2500 ─ BOX DRAWINGS LIGHT HORIZONTAL
    &[i(LightLine, P0, P1_2, P1, P1_2)],
    // U+2501 ━ BOX DRAWINGS HEAVY HORIZONTAL
    &[i(HeavyLine, P0, P1_2, P1, P1_2)],
    // U+2502 │ BOX DRAWINGS LIGHT VERTICAL
    &[i(LightLine, P1_2, P0, P1_2, P1)],
    // U+2503 ┃ BOX DRAWINGS HEAVY VERTICAL
    &[i(HeavyLine, P1_2, P0, P1_2, P1)],
    // U+2504 ┄ BOX DRAWINGS LIGHT TRIPLE DASH HORIZONTAL
    &[
        i(LightLine, P0, P1_2, P2_9, P1_2),
        i(LightLine, P3_9, P1_2, P5_9, P1_2),
        i(LightLine, P6_9, P1_2, P8_9, P1_2),
    ],
    …
    // U+250C ┌ BOX DRAWINGS LIGHT DOWN AND RIGHT
    &[
        i(LightLine, P1_2Sub0_5, P1_2, P1, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    …
    // U+2554 ╔ BOX DRAWINGS DOUBLE DOWN AND RIGHT
    &[
        i(EmptyRect, P1_2Sub1, P1_2Sub1, Max, Max),
        i(EmptyRect, P1_2Add1, P1_2Add1, Max, Max),
    ],
    …
    // U+256D ╭ BOX DRAWINGS LIGHT ARC DOWN AND RIGHT
    &[i(RoundRect, P1_2, P1_2, Max, Max)],
    …
    // U+2588 █ FULL BLOCK
    &[i(Filled100, P0, P0, P1, P1)],
    …
    // U+2591 ░ LIGHT SHADE
    &[i(Filled25, P0, P0, P1, P1)],
    // U+2592 ▒ MEDIUM SHADE
    &[i(Filled50, P0, P0, P1, P1)],
    // U+2593 ▓ DARK SHADE
    &[i(Filled75, P0, P0, P1, P1)],
    …
];

#[rustfmt::skip]
pub(super) static POWERLINE: [&[Instruction]; 16] = [
    // U+E0B0 Right triangle solid
    &[
        i(FilledPath, P0, P0, P1, P1_2),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+E0B1 Right triangle line
    &[
        i(LinePath, P0, P0, P1Sub0_5, P1_2),
        i(LinePath, P0, P1, Min, Min),
    ],
    …
    // U+E0B4 Right semi-circle solid
    &[i(FilledEllipse, P0, P1_2, P1, P1_2)],
    // U+E0B5 Right semi-circle line
    &[i(EmptyEllipse, P0, P1_2, P1Sub0_5, P1_2Sub0_5)],
    …
];

#[rustfmt::skip]
pub(super) static LEGACY_COMPUTING: [&[Instruction]; 149] = [
    // U+1FB00 '🬀' BLOCK SEXTANT-1
    &[i(Filled100, P0, P0, P1_2, P3_9)],
    …
    // U+1FB68 '🭨' UPPER AND RIGHT AND LOWER TRIANGULAR THREE QUARTERS BLOCK
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P1, P0, P1),
        i(FilledPath, P1_2, P1_2, Min, Min),
    ],
    …
    // U+1FB90 '🮐' INVERSE MEDIUM SHADE
    &[i(Inverted50, P0, P0, P1, P1)],
    …
    // U+1FB93 [RESERVED]
    &[], // It has not been assigned a rendition.
    // U+1FB94 '🮔' LEFT HALF INVERSE MEDIUM SHADE AND RIGHT HALF BLOCK
    &[
        i(Inverted50, P0, P0, P1_2, P1),
        i(Filled100, P1_2, P0, P1, P1),
    ],
];
```

| Táboa | Caracteres | Entradas | Que garda |
|---|---|---:|---|
| `BOX_DRAWING` | U+2500–259F | 160 | As 128 caixas: as liñas finas, as grosas e as dobres, cos seus trazos, as súas esquinas e os seus cruces, os arcos e as diagonais; e os 32 bloques: as metades, os oitavos, os tons e os cuartos. |
| `POWERLINE` | U+E0B0–E0BF | 16 | Os triángulos cheos e de liña, os semicírculos cheos e de liña, os triángulos das esquinas e as barras. |
| `LEGACY_COMPUTING` | U+1FB00–1FB94 | 149 | Os sextantes, as cuñas, os oitavos e as metades de ton; e U+1FB93, sen formas. |
| | | 325 | 644 instrucións: 94 caracteres teñen unha, 150 dúas, 70 tres e 10 catro. |

- **O comentario do módulo** di de onde veñen, coa licenza MIT de Microsoft, e como se len: ata catro formas por carácter, coas esquinas de cada unha en fraccións da cela, algunhas desprazadas medias liñas finas. A licenza é a mesma ca a das táboas dos grafemas, que copiou a 8.1 ([Código › meiga-core › `grapheme/tables.rs`](meiga-core.md#cratesmeiga-coresrcgraphemetablesrs)), e desde a 8.2 a nota de terceiros de `meiga.exe` (`THIRD-PARTY-NOTICES.txt`) nomea tamén estas formas ([Código › ferramentas › `about.hbs`](ferramentas.md#toolsabouthbs)).
- **Os comentarios de cada carácter**: o seu número, o carácter e o seu nome en Unicode, coma no Windows Terminal; os de powerline, da área de uso privado, que Unicode non nomea, cos nomes do Windows Terminal, coma «Right triangle solid»; e os da *legacy computing*, co carácter entre comiñas. Algunhas instrucións levan tamén o seu comentario de alí, coma «Top Horizontal 1/3».
- **`use`**: as variantes dos dous `enum` de `builtin`, para que as táboas digan `P1_2` e `LightLine`, e non `Pos::P1_2` e `Shape::LightLine`; e `Instruction` e `i`.
- **Unha porción por carácter** (`&[Instruction]`), coas instrucións que ten, de unha a catro, e non sempre catro, coma no Windows Terminal, onde as que sobran son 0, e o debuxo para na primeira delas. U+1FB93 é unha porción baleira, `&[]`, co comentario de alí: Unicode non lle deu forma. **A lonxitude de cada táboa está no seu tipo**, `160`, `16` e `149`: o compilador comproba que hai unha entrada por carácter, e [`instructions`](#que-debuxa-instructions-draws-e-rasterize) nunca sae delas.
- **`#[rustfmt::skip]`**: `cargo fmt` non toca as táboas, que quedan cunha instrución por liña, coma alí.
- **`pub(super) static`**: só as ve `builtin`, e cada táboa está unha soa vez no executábel, coma as de `grapheme`. As instrucións fanse ao compilar, con `i`, que é `const fn`.

## `crates/meiga-render/src/builtin/tests.rs`

Desde a subfase 8.2: **as probas dos caracteres que meiga debuxa por si mesmo**, vinte e tres, nun arquivo aparte, coma as do terminal ([Código › meiga-core › `term/tests.rs`](meiga-core.md#cratesmeiga-coresrctermtestsrs)). É un submódulo de `builtin` (`#[cfg(test)] mod tests;`), así que ve tamén o seu privado: `Mask`, `polygon` e as formas. Non usan ningunha fonte nin ningunha xanela: rasterizan cada carácter en celas de varios tamaños, e miran os seus píxeles. Quince chegaron con `5a7b058`; desde `dfbdfc9`, polo que atopou `cargo mutants`, sete máis, e a dos trazos mira onde empeza e onde remata cada un; desde `c6a611a`, polo que atopou a segunda revisión, a dos semicírculos nunha cela máis ancha ca alta; e desde `629dc5d`, polo que atopou `cargo mutants` despois, a dos arcos mira mostra a mostra.

```rust
//! The tests of the characters that meiga draws itself.

use super::*;

const SIZES: [(u32, u32); 15] = [
    (5, 10),
    (6, 13),
    (7, 15),
    (8, 17),
    (9, 19),
    (10, 20),
    (11, 21),
    (12, 24),
    (13, 25),
    (14, 28),
    (15, 30),
    (16, 33),
    (19, 38),
    (20, 41),
    (31, 62),
];

fn sizes() -> impl Iterator<Item = Size> {
    SIZES
        .iter()
        .map(|&(width, height)| Size::new(width, height))
}

const WIDE: [(u32, u32); 3] = [(24, 9), (30, 12), (40, 13)];

fn all_sizes() -> impl Iterator<Item = Size> {
    sizes().chain(WIDE.iter().map(|&(width, height)| Size::new(width, height)))
}

const EDGES: [&str; 128] = [
    "ll--", // U+2500 ─ BOX DRAWINGS LIGHT HORIZONTAL
    "hh--", // U+2501 ━ BOX DRAWINGS HEAVY HORIZONTAL
    "--ll", // U+2502 │ BOX DRAWINGS LIGHT VERTICAL
    "--hh", // U+2503 ┃ BOX DRAWINGS HEAVY VERTICAL
    "****", // U+2504 ┄ BOX DRAWINGS LIGHT TRIPLE DASH HORIZONTAL
    "****", // U+2505 ┅ BOX DRAWINGS HEAVY TRIPLE DASH HORIZONTAL
    "****", // U+2506 ┆ BOX DRAWINGS LIGHT TRIPLE DASH VERTICAL
    "****", // U+2507 ┇ BOX DRAWINGS HEAVY TRIPLE DASH VERTICAL
    "****", // U+2508 ┈ BOX DRAWINGS LIGHT QUADRUPLE DASH HORIZONTAL
    "****", // U+2509 ┉ BOX DRAWINGS HEAVY QUADRUPLE DASH HORIZONTAL
    "****", // U+250A ┊ BOX DRAWINGS LIGHT QUADRUPLE DASH VERTICAL
    "****", // U+250B ┋ BOX DRAWINGS HEAVY QUADRUPLE DASH VERTICAL
    "-l-l", // U+250C ┌ BOX DRAWINGS LIGHT DOWN AND RIGHT
    …
    "ddd-", // U+2569 ╩ BOX DRAWINGS DOUBLE UP AND HORIZONTAL
    "ddll", // U+256A ╪ BOX DRAWINGS VERTICAL SINGLE AND HORIZONTAL DOUBLE
    "lldd", // U+256B ╫ BOX DRAWINGS VERTICAL DOUBLE AND HORIZONTAL SINGLE
    "dddd", // U+256C ╬ BOX DRAWINGS DOUBLE VERTICAL AND HORIZONTAL
    "-l-l", // U+256D ╭ BOX DRAWINGS LIGHT ARC DOWN AND RIGHT
    "l--l", // U+256E ╮ BOX DRAWINGS LIGHT ARC DOWN AND LEFT
    "l-l-", // U+256F ╯ BOX DRAWINGS LIGHT ARC UP AND LEFT
    "-ll-", // U+2570 ╰ BOX DRAWINGS LIGHT ARC UP AND RIGHT
    "****", // U+2571 ╱ BOX DRAWINGS LIGHT DIAGONAL UPPER RIGHT TO LOWER LEFT
    "****", // U+2572 ╲ BOX DRAWINGS LIGHT DIAGONAL UPPER LEFT TO LOWER RIGHT
    "****", // U+2573 ╳ BOX DRAWINGS LIGHT DIAGONAL CROSS
    "l---", // U+2574 ╴ BOX DRAWINGS LIGHT LEFT
    "--l-", // U+2575 ╵ BOX DRAWINGS LIGHT UP
    "-l--", // U+2576 ╶ BOX DRAWINGS LIGHT RIGHT
    "---l", // U+2577 ╷ BOX DRAWINGS LIGHT DOWN
    "h---", // U+2578 ╸ BOX DRAWINGS HEAVY LEFT
    "--h-", // U+2579 ╹ BOX DRAWINGS HEAVY UP
    "-h--", // U+257A ╺ BOX DRAWINGS HEAVY RIGHT
    "---h", // U+257B ╻ BOX DRAWINGS HEAVY DOWN
    "lh--", // U+257C ╼ BOX DRAWINGS LIGHT LEFT AND HEAVY RIGHT
    "--lh", // U+257D ╽ BOX DRAWINGS LIGHT UP AND HEAVY DOWN
    "hl--", // U+257E ╾ BOX DRAWINGS HEAVY LEFT AND LIGHT RIGHT
    "--hl", // U+257F ╿ BOX DRAWINGS HEAVY UP AND LIGHT DOWN
];
```

- **`SIZES`**: as celas da fonte de meiga ás escalas e aos zooms de sempre, e outras de lados pares e impares, desde o zoom máis pequeno ata un grande, coma di o comentario: quince, de 5 × 10 a 31 × 62, entre elas as de Cascadia Mono a 12 puntos, 9 × 19, 12 × 24, 14 × 28, 16 × 33 e 19 × 38, a 96, 120, 144, 168 e 192 DPI. `sizes` dáas coma `Size`.
- **`WIDE`**: celas máis anchas ca altas, que ningunha fonte de meiga dá, onde é o alto, e non o ancho, o que limita os arcos, coma di o comentario; nelas, as liñas grosas e as dobres non caben entre os bordos de arriba e de abaixo. Só as usa a proba dos arcos, con `all_sizes`, as quince e estas tres.
- **`EDGES`**: o que chega a cada bordo dos 128 caracteres de caixa, de U+2500 a U+257F, na orde esquerda, dereita, arriba e abaixo: nada (`-`), unha liña fina (`l`), unha grosa (`h`) ou unha dobre (`d`); ou `*` nos trazos e nas diagonais, que miran outras probas. Coma di o comentario, saen dos nomes dos caracteres en Unicode, sacados con `unicodedata`, o módulo de Python cos datos de Unicode, e non das formas do Windows Terminal: `┍`, «DOWN LIGHT AND RIGHT HEAVY», é `-h-l`, unha liña grosa á dereita e unha fina abaixo.
- **As axudas**: `coverage`, a cobertura dun carácter nunha cela, que ten que debuxar; `column` e `row`, unha columna dela, desde arriba, ou unha fila, desde a esquerda; `mirrored` e `flipped`, a mesma cobertura nun espello, da dereita á esquerda, ou do revés; `close`, se dúas coberturas se diferencian en `by` como moito en cada píxel; `spans`, os tramos con tinta dunha liña, onde empeza e onde remata cada un; `drawn`, os 324 caracteres; `light`, a liña fina dunha cela, coma en `draw`; e `at`, unha posición da cela, unha fracción do seu tamaño, redondeada coma as formas. Máis abaixo, `assert_partition`, que cada píxel da cela o cobre enteiro un só dos caracteres; `mask` e `bytes`, unha máscara sen tinta, e a súa cobertura en bytes, coma a escribe `rasterize`; e `components`, cantas liñas separadas ten unha cobertura: os píxeles con polo menos a metade da tinta, xuntos polos lados.

| Proba | Que comproba |
|---|---|
| `meiga_draws_the_box_drawing_powerline_and_legacy_computing_characters` | Os rangos (decisión 1): meiga debuxa cada carácter de U+2500 a U+259F, de U+E0B0 a U+E0BF e de U+1FB00 a U+1FB94, menos U+1FB93; e non os seus veciños, U+24FF, U+25A0, U+E0AF, U+E0C0, U+1FAFF e U+1FB95, nin `a` nin o espazo; nin, coma di o comentario, o braille, U+2800 e U+28FF, nin as iconas de powerline, U+E0A0 e U+E0A3, que son da fonte. `drawn` dá `COUNT`, 324. |
| `every_character_has_ink_in_its_cell_at_every_size` | Os 324, nas quince celas, teñen tinta. Agás, coma di o comentario, os oitavos verticais do segundo ao sétimo, de U+1FB70 a U+1FB75, nas celas de menos de 8 píxeles de ancho, onde un oitavo pode redondear a ningún píxel, coma no Windows Terminal. |
| `what_meiga_does_not_draw_or_does_not_fit_writes_nothing` | Nunha cela de 9 × 19, `a` e U+1FB93 dan `false`; e `█` tamén, cunha cobertura dunha fila menos ca a cela, coma di o comentario, ou nunha cela de 0 × 19. As dúas coberturas quedan coma estaban, a 7. |
| `the_lines_are_a_sixth_of_the_cell_thick_on_whole_pixels` | Nas quince celas, `─` ten enteiras as filas da liña fina, desde o medio menos media liña, redondeado, e ningún outro píxel con tinta; e `━`, as do dobre. `│` e `┃`, as columnas enteiras do mesmo xeito. |
| `every_box_drawing_character_meets_its_neighbours_with_the_lines_that_its_name_says` | **A máis forte.** Nas quince celas, os catro bordos de cada carácter de caixa de `EDGES`, agás os trazos e as diagonais: a columna da esquerda e a da dereita son, píxel a píxel, as da `─`, a `━` ou a `═` que din os seus nomes, ou baleiras; e a fila de arriba e a de abaixo, as da `│`, a `┃` ou a `║`. Así cada carácter continúa as liñas dos seus veciños, de calquera clase, sen oco nin chanzo. Os arcos, coma di o comentario, rematan a súa curva recta no bordo: no último píxel, a curva aínda se aparta un pouco da liña, como moito 20 de 255, na cela máis pequena. |
| `the_box_drawing_lines_and_the_blocks_are_sharp` | Nas quince celas, cada píxel dos caracteres de U+2500 a U+259F ten toda a tinta ou ningunha, agás nos arcos e nas diagonais, suavizados, e nos tons, lisos, coma di o comentario. |
| `the_dashes_are_where_windows_terminal_puts_them` | Os trazos triplos, `┄ ┅ ┆ ┇`, os cuádruplos, `┈ ┉ ┊ ┋`, e os dobres, `╌ ╍ ╎ ╏`: na fila ou na columna do medio da súa liña, os tramos con tinta empezan e rematan onde os pon o Windows Terminal, nos novenos, nos doceavos e nos sextos da cela, redondeados. Coma di o comentario, só nas celas de polo menos 12 píxeles de ancho, onde cabe un píxel enteiro entre dous trazos. Así desde `dfbdfc9`: ata entón, contaba os tramos, e miraba que o primeiro empezase no bordo. |
| `the_diagonals_go_from_corner_to_corner` | `╱` ten polo menos a metade da tinta nas esquinas de abaixo á esquerda e de arriba á dereita, e ningunha nas outras dúas; `╲`, ao revés, e é o reflexo de `╱`; e `╳` cobre cada píxel polo menos coma a maior das dúas. |
| `the_halves_the_quarters_and_the_eighths_of_a_block_share_their_edges` | Cada píxel da cela, cuberto enteiro por un só dos caracteres (`assert_partition`): a metade de arriba e a de abaixo, `▀ ▄`, e a esquerda e a dereita, `▌ ▐`; un oitavo e os outros sete, nos dous sentidos, coma di o comentario, `▔ ▇`, `▕ ▉`, e `▏` e U+1FB8B, e un cuarto e os outros tres, `▂` e U+1FB85; os catro cuartos, `▘ ▝ ▖ ▗`; e os oito oitavos verticais, de `▏` a `▕`, e os oito horizontais, de `▔` a `▁`. E os bloques de abaixo, de `▁` a `█`, medran desde abaixo, cada un con máis filas enteiras ca o anterior, agás nas celas de menos de 8 píxeles de alto, ata encher a cela. |
| `the_quadrants_together_are_the_union_of_their_parts` | Os caracteres de varios cuartos, `▙ ▚ ▛ ▜ ▞ ▟`, e `█`, son exactamente a unión dos seus cuartos, píxel a píxel. |
| `the_sextants_are_the_parts_of_a_grid_of_two_by_three` | Os 60 sextantes, de U+1FB00 a U+1FB3B, na orde de Unicode, cada un unha combinación das seis partes dunha grella de dúas columnas, partidas no medio, e tres filas, partidas nos tercios, redondeados: cada píxel ten toda a tinta se está nunha das súas partes, e ningunha se non. Coma di o comentario, os seus números en Unicode saltan as metades esquerda e dereita, que son U+258C e U+2590. |
| `the_shades_are_uniform_and_mix_a_quarter_a_half_or_three_quarters` | `░`, `▒` e `▓` teñen en toda a cela 64, 128 e 191 de 255; U+1FB90, o ton medio inverso, 128; U+1FB91, a metade de arriba enteira e a de abaixo a 128; e U+1FB8C, coma di o comentario, a metade esquerda a 128 e a dereita baleira. |
| `the_powerline_triangles_and_half_circles_reach_the_edges_of_the_cell` | U+E0B0, o triángulo, e U+E0B4, o semicírculo, cobren todo o bordo esquerdo, con polo menos 192 de 255, agás as esquinas suavizadas do triángulo; teñen tinta no medio do bordo dereito, a punta ou o extremo redondo; e ningunha nas esquinas do dereito. Os de liña, U+E0B1 e U+E0B5, tocan as esquinas do bordo esquerdo e o medio do dereito, e deixan baleiro o medio do esquerdo. |
| `the_powerline_separators_mirror_each_other` | Cada separador de powerline é o reflexo do da outra dirección, cunha diferenza de 1 de 255 como moito: os triángulos, os semicírculos, cheos e de liña, os triángulos das esquinas e as barras; e os das esquinas son tamén os de enriba, do revés. Coma di o comentario, a punta dos triángulos de liña está media liña dentro do bordo, redondeada lonxe do 0, coma no Windows Terminal: cunha liña fina impar, o que apunta á esquerda é un píxel máis curto, e non se compara. Nas celas de alto par, onde o medio cae entre dúas filas, coma di o outro, os oito primeiros son simétricos de arriba abaixo; e as dúas barras de cada clase, U+E0B9 e U+E0BF, e U+E0BB e U+E0BD, son iguais. |
| `an_outline_thicker_than_its_half_circle_fills_it` | Desde `c6a611a`. Nas celas de 40 × 13 e de 30 × 9, onde a metade do alto é menos dunha liña fina, coma di o comentario, os semicírculos de liña, U+E0B5 e U+E0B7, cobren exactamente o mesmo ca os cheos, U+E0B4 e U+E0B6: non lles queda interior. |
| `the_powerline_corners_fill_half_the_cell` | Os triángulos das esquinas, U+E0B8, U+E0BA, U+E0BC e U+E0BE: a súa esquina chea, enteira, e a oposta, baleira; e a súa tinta, a metade da da cela chea, cunha diferenza do 5 % da cela como moito. |
| `a_shape_covers_what_is_below_it_as_direct2d_draws_one_over_another` | Desde `dfbdfc9`. Nun píxel, dúas formas ao 50 % dan o 75 % (`add`), e unha enteira, o 100 %. |
| `a_rectangle_covers_the_exact_part_of_each_pixel` | Desde `dfbdfc9`. Un rectángulo ao 50 % desde o medio do primeiro píxel ata un cuarto do terceiro, coma di o comentario, cobre 0,25, 0,5 e 0,125; e outro, coas esquinas ao revés e fóra da cela, córtase a ela: a metade de cada píxel dunha cela de 2 × 2. |
| `a_polygon_covers_the_exact_area_of_each_pixel_also_when_concave` | Desde `dfbdfc9`. A metade dun cadrado de 2 × 2 píxeles, un triángulo, cobre 1, 0,5, 0,5 e 0; e un cadrado de 3 × 3 cunha fenda desde o seu bordo esquerdo ata o seu medio, coma U+1FB68, coma di o comentario, 0,5, 1 e 1, 0, 0,75 e 1, e 0,5, 1 e 1, a menos dunha millonésima. |
| `the_outlined_triangles_of_powerline_are_lines_with_pointed_joins` | Desde `dfbdfc9`. U+E0B1 e U+E0B3, nas quince celas, contra un contorno resolto á parte, coma din os comentarios: o camiño vai da punta, media liña dentro dun bordo, ás dúas esquinas do outro; o contorno son as liñas a media liña de cada segmento, ata onde se cruzan as de cada lado, enchido con `polygon`; e a cobertura de cada chevrón é a del, cunha diferenza de 1 de 255 como moito. |
| `the_arcs_are_quarters_of_a_circle_that_end_straight_on_the_edges` | Desde `dfbdfc9`. Os catro arcos, nas quince celas e nas tres máis anchas ca altas: a esquina, onde están as liñas, redondeadas nos seus bordos coma as liñas, e o raio do Windows Terminal, como moito o espazo ata os bordos, coma din os comentarios, dan o centro do arco. En cada píxel enteiro dentro do cuarto do círculo, entre a esquina e o centro, onde a liña é o círculo e nada máis, a cobertura é exactamente a das súas 8 × 8 mostras, no medio dos seus cadrados, que están como moito a media liña do círculo; e cada arco ten algún píxel así. Desde `629dc5d`: ata entón, miraba o medio de cada píxel, cunhas marxes de tres cuartos de píxel, coas que non se notaba un raio medio píxel distinto, coma o da metade do lado da cela, o límite do Windows Terminal, ou o do espazo por debaixo dunha esquina nunha cela máis ancha ca alta, coma atopou `cargo mutants`. As mostras nunca caen no bordo da liña, así que a conta non depende do redondeo. |
| `the_double_lines_keep_their_gap_in_their_corners_and_crosses` | Desde `dfbdfc9`. As 29 liñas dobres, de U+2550 a U+256C, nas quince celas: cantas liñas separadas ten cada unha (`components`), coma di o comentario, porque unha liña sinxela que cruza unha dobre xunta as súas dúas liñas: `═` e `║`, 2; `╔`, 2; `╠`, 3; `╬`, 4; e `╪` e `╫`, 1. |
| `the_corners_are_their_two_half_lines_and_the_square_where_they_meet` | Desde `dfbdfc9`. As dezaseis esquinas de liñas finas e grosas, de U+250C a U+251B, nas quince celas: cada píxel ten a maior das coberturas das súas dúas medias liñas, desde o bordo ata o medio, coma di o comentario, de `╴ ╶ ╵ ╷ ╸ ╺ ╹ ╻`, e do cadrado onde se cruzan as súas liñas enteiras, a menor das coberturas das dúas. |

## `crates/meiga-render/src/glyphs.rs`

As cachés de glifos: os píxeles de cada glifo, rasterizado unha vez, en *slots* do tamaño dunha cela ([ADR 0010](../adr/0010-texto-con-directwrite.md)). Desde a subfase 1.6, a mesma caché garda os glifos de todos os estilos, co estilo na clave de cada un. Desde a 8.1, a caché é xenérica no píxel, coma di o comentario do módulo ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md)): [`Font`](#font-e-blending) ten dúas, unha cos glifos de texto, cun byte de cobertura por píxel, e outra cos glifos en cor, con catro; e a clave dun glifo leva o número do grafema da súa cela, e non o seu carácter. Desde a 8.2, `Font` ten unha terceira, tamén cun byte, para os caracteres que debuxa meiga por si mesmo ([`builtin.rs`](#cratesmeiga-rendersrcbuiltinrs)).

### `GlyphCache`

```rust
pub const CAPACITY: usize = 8192;
pub const COLOUR_CAPACITY: usize = 1024;

pub struct Glyph<'a, P> {
    pub pixels: &'a [P],
    pub ink: Rect,
}

pub struct SlotId(u32);

pub struct GlyphCache<P> {
    cell: Size,
    slot_len: usize,
    pixels: Vec<P>,
    slots: Vec<Slot>,
    index: HashMap<u64, u32, BuildHasherDefault<KeyHasher>>,
    capacity: usize,
    hand: usize,
}

struct Slot {
    key: u64,
    ink: Rect,
    used: bool,
}

impl<P: Copy + Default + PartialEq> GlyphCache<P> { … }
```

| Campo | Que garda |
|---|---|
| `cell` e `slot_len` | O tamaño dunha cela e os píxeles dun *slot*: os dunha cela. |
| `pixels` | Os píxeles de todos os *slots*, un tras outro, nun só bloque de memoria. Ata a 7.3 chamábase `coverage`, e eran bytes de cobertura. |
| `slots` | De cada *slot*: a clave do glifo que ten, o rectángulo con tinta e a marca do reloxo. |
| `index` | O *slot* de cada glifo, pola súa clave, desde a 8.1 un `u64`. |
| `capacity` | Cantos *slots* pode ter como moito: `CAPACITY`, `COLOUR_CAPACITY` ou, desde a 8.2, `builtin::COUNT`, salvo nas probas, e polo menos 2, as dúas metades dun grafema ancho. |
| `hand` | A agulla do reloxo: o seguinte *slot* que mira cando a caché está chea. |

- **`P`, o píxel**, desde a subfase 8.1, coma di o comentario de `GlyphCache`: un byte de cobertura (`u8`), nos glifos de texto, que toman a cor do texto ao debuxarse ([`draw_coverage`](#draw_coverage)), e, desde a 8.2, nos que debuxa meiga; ou un píxel `0xAARRGGBB` premultiplicado (`u32`), nos glifos en cor ([`draw_colour`](#draw_colour-e-draw_glyph)). A caché copia os píxeles (`Copy`), enche cun píxel sen tinta, `P::default()`, o 0 dos dous, os *slots* novos e os que reutiliza, e compara con el cada píxel (`PartialEq`) para saber onde hai tinta. O código é o mesmo para os dous tipos: o compilador fai unha copia para cada un.
- **`Glyph`** é o que se debuxa dun glifo: os píxeles do seu *slot*, `pixels`, e non `coverage` desde a 8.1, e o seu rectángulo con tinta.
- **`SlotId`** é o número dun *slot*. Vale ata a seguinte inserción, que pode darlle o *slot* a outro glifo: por iso [`Font`](#font-e-blending) o usa no momento.
- **A memoria** medra con cada glifo novo, ata `CAPACITY` *slots* na caché dos glifos de texto: con celas de 14 × 28 píxeles (150 %), 3,2 MB como moito. Unha pantalla dun terminal usa uns poucos centos de glifos distintos, moitos menos ca celas. **`COLOUR_CAPACITY`**, desde a 8.1, son os da caché dos glifos en cor, dous por emoji: 1024, de catro bytes por píxel, así que 1,6 MB como moito ao 150 %, coma di o seu comentario. Unha pantalla mostra uns poucos emoji distintos. Desde a 8.2, a caché dos caracteres que debuxa meiga ten `builtin::COUNT` *slots*, 324, un byte por píxel: como moito, menos do 4 % da dos glifos de texto.
- **Por que 8 192**, desde a subfase 9.2 ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 7). Ata a 9.1 eran 4 096, 1,6 MB como moito. Abondan para calquera pantalla, pero a saída masiva das medicións, que ten texto en chinés, en xaponés e en coreano, precisa 5 065, coma di o comentario: coa caché chea, cada glifo novo quitáballe o sitio a un que voltaba máis tarde, e DirectWrite tiña que rasterizalo outra vez. A memoria só medra cos glifos que se usan, así que unha pantalla normal ocupa o mesmo ca antes.

```rust
pub fn find(&mut self, glyph: CellChar, style: u8) -> Option<SlotId> {
    let slot = *self.index.get(&key(glyph, style))?;
    self.slots[slot as usize].used = true;
    Some(SlotId(slot))
}
```

**Buscar** un glifo nun estilo é unha consulta na táboa *hash* e marcar o seu *slot* como usado. É o que se fai, en cada fotograma, en cada cela con texto que cambiou.

- **O estilo** é un número de 0 a 3, que escolle [`Font`](#font-e-blending): 0 é o normal. A caché non sabe que é a negra nin a cursiva, só que un grafema en dous estilos son dous glifos. Así, `glyphs.rs` non depende de `text.rs`, e as probas usan números.

```rust
pub fn insert(&mut self, glyph: CellChar, style: u8, rasterize: impl FnOnce(&mut [P])) -> SlotId {
    let key = key(glyph, style);
    let slot = match self.index.get(&key) {
        Some(&slot) => slot as usize,
        None => self.free_slot(),
    };
    let pixels = &mut self.pixels[slot * self.slot_len..][..self.slot_len];
    pixels.fill(P::default());
    rasterize(pixels);
    self.slots[slot] = Slot { key, ink: ink(pixels, self.cell.width as usize), used: true };
    self.index.insert(key, slot as u32);
    SlotId(slot as u32)
}
```

**Engadir** un glifo nun estilo:

1. Se xa estaba, reutiliza o seu *slot*; se non, colle un libre (`free_slot`).
2. Deixa o *slot* sen tinta, con `P::default()`, e pásallo a `rasterize`, unha *closure* que escribe os seus píxeles, coma di o comentario: unha cela sen tinta, fila tras fila. Así, a caché non sabe nada de DirectWrite, e as probas usan *closures* que pintan un píxel. `[slot * self.slot_len..][..self.slot_len]` é a porción do *slot*: desde o seu comezo, `slot_len` píxeles.
3. Calcula o rectángulo con tinta (`ink`): o máis pequeno que contén todos os píxeles que non son `P::default()`. O dun glifo sen tinta está baleiro, e non se debuxa nada.
4. Garda a clave no índice.

```rust
fn free_slot(&mut self) -> usize {
    if self.slots.len() < self.capacity {
        self.slots.push(Slot { key: 0, ink: Rect::EMPTY, used: false });
        self.pixels.resize(self.pixels.len() + self.slot_len, P::default());
        return self.slots.len() - 1;
    }
    loop {
        let slot = self.hand;
        self.hand = (slot + 1) % self.slots.len();
        if !mem::take(&mut self.slots[slot].used) {
            self.index.remove(&self.slots[slot].key);
            return slot;
        }
    }
}
```

Un *slot* para un glifo novo:

- Mentres hai sitio, un *slot* novo ao final, sen tinta. `Vec` reserva a memoria en bloques cada vez máis grandes, así que medrar custa pouco de media.
- Coa caché chea, o **algoritmo do reloxo** (*clock*): a agulla percorre os *slots* en círculo. Se un ten a marca de usado, quítalla e segue: é a súa «segunda oportunidade». `mem::take` le a marca e deixa `false` no seu sitio. O primeiro *slot* sen marca é o elixido, e o seu glifo sae do índice.
- Remata como moito en dúas voltas, porque a primeira quita todas as marcas.
- É o algoritmo clásico de substitución de páxinas da memoria virtual: unha aproximación barata a substituír o glifo usado hai máis tempo (LRU), sen listas que actualizar cada vez que se usa un ([Wikipedia](https://en.wikipedia.org/wiki/Page_replacement_algorithm#Clock)).

```rust
fn key(glyph: CellChar, style: u8) -> u64 {
    let (grapheme, cell) = match glyph {
        CellChar::Blank => return 0,
        CellChar::Narrow(grapheme) => (grapheme, 1),
        CellChar::WideLeft(grapheme) => (grapheme, 2),
        CellChar::WideRight(grapheme) => (grapheme, 3),
    };
    u64::from(grapheme.id()) << 4 | u64::from(style & 3) << 2 | cell
}
```

**A clave** dun glifo, coma di o comentario: o número do seu grafema (`Grapheme::id`), desde o bit 4; o estilo, de 0 a 3, nos bits 2 e 3; e, nos dous bits baixos, que parte é: enteiro, a metade esquerda ou a dereita. O número ten 32 bits, así que a clave cabe en 36, nun `u64`. Unha cela en branco nunca chega á caché.

- **O número do grafema**, desde a subfase 8.1, e non o carácter ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md); [Código › meiga-core › `text.rs`](meiga-core.md#cratesmeiga-coresrctextrs)): un carácter só é o seu propio número, ata U+10FFFF, e un grafema de varios, coma 👍🏽 ou un `e` cun acento combinado, o seu na táboa dos grafemas do fío, desde 0x110000. Cada vez que a táboa se baleira, os seus grafemas reciben outros números, e un número de antes nunca nomea un grafema de despois: a caché non se baleira con ela, e os glifos dos grafemas de antes, que xa non usa ningunha cela, saen co reloxo.
- Desde a 1.6, o número vai dous bits máis arriba, para deixarlle sitio ao estilo. `style & 3` deixa só os dous bits do estilo: un número maior non podería tocar os do grafema.
- `return 0` sae da función desde dentro do `match`, coa clave dunha cela en branco. As outras dan o grafema e a súa parte, que se xuntan co estilo ao final.
- **Un número, e non unha tupla.** Xuntar as tres cousas nun número mantén a clave en 8 bytes, no índice e en cada *slot*, e o seu *hash* nunha soa multiplicación. Ata a 7.3, coa clave do carácter, que cabía en 25 bits, era un `u32`, de 4 bytes.

**Unha soa caché para todos os estilos.** As fontes dos catro estilos teñen a mesma cela ([`styled`](#typeface)), así que os seus glifos caben nos mesmos *slots*. Con catro cachés, o límite de memoria sería catro veces maior, e cada unha substituiría os seus glifos sen ver os das outras. Cunha, os `CAPACITY` *slots* son para todos, e cando se enche sae un glifo que non se usou ultimamente, sexa do estilo que sexa: unha pantalla con moito texto en negra garda máis glifos negros. Desde a 8.1 hai dúas, pero non por estilo: unha para os glifos de texto e outra para os de cor, cuxos píxeles ocupan catro veces máis; cada unha garda os de todos os estilos. Desde a 8.2, tres: a dos caracteres que debuxa meiga garda cada un unha vez, co estilo 0, porque a súa forma é a mesma en todos, e ten sitio para todos, así que nunca bota ningún nin quita sitio aos glifos de texto.

```rust
struct KeyHasher(u64);

impl Hasher for KeyHasher {
    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
    …
}
```

**O *hash* do índice**: unha rotación, un «ou» exclusivo e unha multiplicación, como o *Fx hash* do compilador de Rust. As claves son números pequenos que ninguén de fóra de meiga escolle, así que non precisan a protección contra colisións provocadas do *hash* estándar, SipHash, nin o seu custo. `BuildHasherDefault<KeyHasher>` dille ao `HashMap` que cree un `KeyHasher` novo, a cero, para cada clave. Desde a 8.1, as claves son `u64`, que o `HashMap` lle dá enteiras a `write_u64`.

### Probas

Desde a subfase 8.1, as probas din o píxel das súas cachés, `GlyphCache::<u8>`, e as súas celas levan grafemas, coma `CellChar::Narrow('a'.into())`.

| Proba | Que comproba |
|---|---|
| `a_glyph_is_rasterized_once_and_found_after` | Un glifo que non está non se atopa. Ao engadilo, a *closure* recibe un *slot* a cero, e despois atópase, cos seus píxeles e o seu rectángulo con tinta. |
| `a_glyph_without_ink_has_an_empty_ink_box` | Un glifo sen cobertura ten o rectángulo con tinta baleiro. |
| `each_half_of_a_wide_character_has_its_slot` | As dúas metades dun carácter ancho teñen *slots* distintos, e o carácter enteiro non atopa ningunha. |
| `each_style_of_a_character_has_its_slot` | A mesma letra nos estilos 0 e 1 ocupa dous *slots*, e cada estilo atopa o seu, coa súa tinta; no estilo 3, no que non se engadiu, non se atopa. |
| `each_cluster_has_its_slot` | Desde a 8.1. `e` e `e` cun acento combinado (U+0301), un grafema de dous caracteres, son dous glifos, en dous *slots*: cada un atopa o seu, coa súa tinta. |
| `the_cache_of_colours_keeps_a_pixel_in_four_bytes` | Desde a 8.1. Unha caché de `u32`: a metade esquerda de 😀 recibe un *slot* a cero, e garda nel un píxel `0x80400000`; despois atópase, co píxel e o seu rectángulo con tinta, dese píxel. |
| `inserting_again_reuses_the_slot` | Engadir outra vez un glifo usa o mesmo *slot*. |
| `when_it_is_full_a_glyph_used_since_the_last_round_stays` | Nunha caché de 3, o cuarto glifo colle o *slot* do primeiro; e se o segundo se usa de novo, o quinto colle o do terceiro. |
| `a_reused_slot_is_cleared_first` | Un *slot* reutilizado chega a cero á *closure*, sen a cobertura do glifo anterior. |

## `crates/meiga-render/src/text.rs`

O texto en celas: os glifos dunha fonte, rasterizados a primeira vez que se debuxan, e debuxados no lenzo coas cores de cada cela. Desde a subfase 1.6, tamén en negra, en cursiva e en negra cursiva. Desde a 8.1, o grafema enteiro de cada cela, e os emoji, nas súas propias cores, coma di o comentario do módulo ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md)). Desde a 8.2, os caracteres de caixa, os bloques e os de powerline, que debuxa meiga por si mesmo, tamén coma di o comentario do módulo ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md)): cada un nunha caché propia, igual en todos os estilos, e mesturado co fondo en proporción á súa cobertura. Desde a 8.3, a mestura de cada fonte pódese cambiar, e o texto debúxase tamén sobre un fondo cunha cor por cada fila de píxeles, coma o degradado dos temas, mesturado coa cor da súa fila ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md)). Desde a 8.4, os caracteres de caixa, os bloques e os de powerline poden vir tamén da fonte, coma os outros, se o programa o pide, coma `font.builtinGlyphs` do Windows Terminal ([ADR 0055](../adr/0055-a-configuracion-completa.md), decisión 8). Desde a 9.2, a fonte garda as potencias da súa mestura, para que as táboas de tons non as teñan que calcular ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 9).

### `FontStyle` e `Face`

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontStyle {
    pub bold: bool,
    pub italic: bool,
}

impl FontStyle {
    pub const REGULAR: FontStyle = FontStyle { bold: false, italic: false };

    const fn index(self) -> usize {
        self.bold as usize | (self.italic as usize) << 1
    }
}

enum Face {
    NotYet,
    Ready(Typeface),
    Missing,
}
```

Os estilos da fonte, desde a subfase 1.6: a negra e a cursiva debúxanse coas fontes negra e cursiva da familia, sen cambiar a cor ([ADR 0013](../adr/0013-da-saida-a-pantalla.md)).

- **`FontStyle`** di como se debuxan os glifos dunha fila: en negra (`bold`), en cursiva (`italic`), as dúas cousas ou ningunha. A negra e a cursiva son os únicos estilos das celas que chegan a `meiga-render`. Os outros resólveos a vista do terminal ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs), [Tecnoloxías › A paleta e os estilos](../tecnoloxias.md#37-a-paleta-e-os-estilos-das-celas)): o inverso e o tenue son as cores que lle pasa a [`Font::draw`](#font-e-blending), desde a subfase 8.3 a `draw_on`, o oculto son celas en branco, e as liñas do subliñado e do riscado debúxaas ela despois. Así, este crate non depende dos atributos das celas do terminal.
- Os `derive` son os mesmos ca os de [`Rgb`](meiga-core.md#cratesmeiga-coresrccolorrs), máis `Default`, que dá o estilo normal. **`REGULAR`** é ese mesmo estilo como constante, que se le mellor onde se usa: `FontStyle::REGULAR`.
- **`index`** numera os catro estilos cun bit para cada atributo: 0 a normal, 1 a negra, 2 a cursiva e 3 a negra cursiva. `as usize` converte `false` en 0 e `true` en 1, e `<< 1` leva o da cursiva ao segundo bit. O número serve para dúas cousas: menos un, é o sitio da fonte do estilo no campo `styled` de `Font`; e é o estilo dos seus glifos nas [cachés](#glyphcache). É privada: os outros crates só ven os dous campos.
- **`Face`** é a fonte dun estilo que non é o normal: `NotYet` mentres non se debuxou nada nese estilo, `Ready` coa fonte xa creada e `Missing` se non se puido crear. `Missing` lembra o fallo: as filas nese estilo debúxanse coa normal, sen intentalo outra vez en cada unha.

### `Font` e `BLENDING`

```rust
pub const BLENDING: Blending = Blending {
    gamma: 1.5,
    contrast: 0.5,
};

const LINEAR: Blending = Blending {
    gamma: 1.0,
    contrast: 0.0,
};

const SHADES: usize = 64;

const INKS: usize = 16;

pub struct Font {
    regular: Typeface,
    styled: [Face; 3],
    glyphs: GlyphCache<u8>,
    colours: GlyphCache<u32>,
    builtin: GlyphCache<u8>,
    wide: Vec<u8>,
    wide_colour: Vec<u32>,
    shades: Vec<(Rgb, Rgb, Box<Shades>)>,
    linear: Vec<(Rgb, Rgb, Box<Shades>)>,
    gamma: Box<Gamma>,
    linear_gamma: Box<Gamma>,
    mixer: Option<Box<Mixer>>,
    inks: Vec<(Rgb, Box<Ink>)>,
    memo: Vec<Memo>,
    memo_rows: Vec<usize>,
    blending: Blending,
    builtin_glyphs: bool,
}
```

Unha fonte para as celas dunha grella, a un tamaño e a un DPI, nos catro estilos, coas súas cachés de glifos. É o que usa o resto de meiga para debuxar texto.

- **`BLENDING`**: a gamma e o contraste do texto por defecto, salvo que `config.toml` diga outros, coma di o comentario desde a subfase 8.3 ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 11); ata entón, coma dicía o comentario, os únicos, ata que a 8.3 os fixese configurábeis. Con eles, unha liña de Cascadia Mono ao 150 % ten a mesma tinta ca no Windows Terminal, cunha diferenza menor do 0,5 % ([Tecnoloxías › Mesturar o texto co fondo](../tecnoloxias.md#30-mesturar-o-texto-co-fondo-gamma-e-contraste)). Son os mesmos ca os de `gamma` e `contrast` en `[appearance]` por defecto, 1,5 e 0,5, e unha proba do programa compróbao ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)); cada fonte empeza con eles.
- **`LINEAR`**, desde a subfase 8.2: como se mesturan co fondo os caracteres que debuxa meiga, coma di o comentario: en proporción á súa cobertura, co gamma 1 e sen contraste, coma os debuxa o Windows Terminal, así que un ton medio, `▒`, queda xusto na metade entre as dúas cores ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md), decisións 4 e 5). Co `BLENDING` do texto, a metade da cobertura daría outra cor. Coma `SHADES`, é privada.
- **`regular` e `styled`**: a fonte normal e, desde a subfase 1.6, as dos outros tres estilos, na orde de `index`: a negra, a cursiva e a negra cursiva. `Font::new` só crea a normal; as outras créanse a primeira vez que se debuxa unha fila no seu estilo (`typeface_for`, máis abaixo). Así, o arranque crea unha soa fonte, e un programa que nunca usa a cursiva nunca a crea.
- **`glyphs` e `colours`**: as cachés dos glifos de todos os estilos, co estilo na clave ([`GlyphCache`](#glyphcache)). `glyphs`, a dos glifos de texto, en grises, que toman a cor do texto, ten `CAPACITY` *slots*; e `colours`, desde a subfase 8.1, a dos glifos en cor, cos seus píxeles, `COLOUR_CAPACITY`. `Font::new` créaas baleiras, coa cela da fonte normal.
- **`builtin`**, desde a 8.2: a caché dos caracteres que debuxa meiga ([`builtin.rs`](#cratesmeiga-rendersrcbuiltinrs)), os mesmos en todos os estilos, coma di o comentario, cun byte de cobertura, coma a dos glifos de texto, e con sitio para todos, `builtin::COUNT`, así que cada un se rasteriza unha vez, e nunca sae nin bota glifos de texto. `Font::new` créaa baleira, tamén coa cela da fonte normal.
- `wide` e `wide_colour`: os búferes para as dúas celas dun grafema ancho, que se rasterizan xuntas, en grises e, desde a 8.1, en cor, coma di o comentario. Reutilízanse.
- `shades` e `linear`: as táboas de tons dos últimos 64 pares de cores (`SHADES`), a máis recente ao final, coma di o comentario: as do texto e, desde a 8.2, as dos caracteres que debuxa meiga, coa mestura lineal. Unha pantalla dun terminal usa poucos pares; se hai máis, o máis antigo calcúlase de novo cando volta. Cada táboa ocupa 1 KB, nunha `Box`, e o vector só move punteiros.
- **`gamma` e `linear_gamma`**, desde a subfase 9.2: as potencias das táboas de tons, coma di o comentario, as da mestura da fonte e as de `LINEAR` ([`Gamma`](#blending-e-shades)). Fainas `Font::new`, unha vez, e as táboas novas xa non calculan ningunha. Ocupan 2 KB cada unha, tamén nunha `Box`.
- **`mixer` e `inks`**, desde a subfase 8.3: como se mestura o texto cun fondo que cambia dunha fila de píxeles á seguinte, o [`Mixer`](#mixer-e-ink), feito a primeira vez que a fonte debuxa sobre un, e as tintas das últimas cores do seu texto alí, a máis recente ao final, coma di o comentario. Gárdanse entre fotogramas, ata que cambia a mestura. **`INKS`**, 16: as cores do texto cuxa tinta garda a fonte, unha por cor, sexa cal sexa o fondo, coma di o seu comentario, e non unha por par, coma as táboas de tons. Unha fonte que nunca debuxa sobre filas de cores, coma a da barra, nunca os fai.
- **`memo` e `memo_rows`**, desde a 8.3: para o tramo de celas que se debuxa sobre filas de cores, cada cor das súas filas de píxeles, cos píxeles do seu texto sobre ela, e cal delas ten cada fila das súas celas, coma di o comentario. Un tramo ten unha ou dúas, porque un degradado cambia amodo. Reutilízanse de tramo en tramo, coma `wide`.
- **`blending`**: a mestura do texto da fonte, `BLENDING` ao creala; desde a 8.3, a que lle dá `set_blending`, máis abaixo.
- **`builtin_glyphs`**, desde a subfase 8.4: se meiga debuxa ela mesma os caracteres de caixa, os bloques e os de powerline ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md)), ou veñen da fonte, coma os outros, coma di o comentario: `true` ao creala, coma ata entón; despois, o que lle dá `set_builtin_glyphs`, máis abaixo.
- `new`, `family`, `cell`, `decorations` e `cached_glyphs` crean a fonte, e dan a familia atopada, o tamaño da cela, onde van o subliñado e o riscado ([`Decorations`](#line-e-decorations)) e cantos glifos hai nas cachés, de todos os estilos, desde a 8.1 nas dúas, e desde a 8.2 tamén na dos caracteres que debuxa meiga, coma di o comentario. A familia, a cela e as liñas son as da fonte normal, que comparten os outros estilos: o subliñado dunha liña vai á mesma altura no texto normal e no negro.

```rust
pub const fn blending(&self) -> Blending {
    self.blending
}

pub fn set_blending(&mut self, blending: Blending) {
    if blending != self.blending {
        self.blending = blending;
        *self.gamma = Gamma::new(blending);
        self.shades.clear();
        self.mixer = None;
        self.inks.clear();
    }
}
```

Desde a subfase 8.3. **A mestura da fonte**: `blending` dá a do seu texto, `BLENDING`, salvo que `set_blending` dixese outra, coma di o comentario; e `set_blending` cámbiaa desde ese momento ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 11).

- **Outra mestura** calcula as súas potencias, desde a subfase 9.2 (`*self.gamma = …` escribe as novas no sitio das vellas), e bota as táboas de tons do texto, o `Mixer` e as tintas, que se fan de novo coa nova a primeira vez que se precisen. As lineais, as dos caracteres que debuxa meiga, quedan, coma di o comentario: mestúranse sempre en proporción á súa cobertura, con `LINEAR`. **A mesma** non bota nada.
- **`!=`**: `Blending` leva dous `f32`, e só é `PartialEq`. Un `NaN` non é igual a nada, nin a si mesmo: unha mestura con `NaN`, que `config.toml` non deixa pasar, botaría as táboas cada vez.
- **Quen a chama.** O programa dálle a gamma e o contraste de `[appearance]` á fonte do terminal e á da barra, coa que se debuxan tamén os menús, o explorador e as descricións emerxentes; e a fonte nova dun cambio de zoom ou de escala, ou, desde a 8.4, da familia ou do tamaño de `config.toml`, colle a da anterior, con `blending` ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs), [› `view.rs`](meiga.md#cratesmeigasrcviewrs) e [› `tabbar.rs`](meiga.md#cratesmeigasrctabbarrs)). Ata a 8.2, todas mesturaban con `BLENDING`.

```rust
pub const fn builtin_glyphs(&self) -> bool {
    self.builtin_glyphs
}

pub fn set_builtin_glyphs(&mut self, builtin: bool) {
    if builtin != self.builtin_glyphs {
        self.builtin_glyphs = builtin;
        self.glyphs = GlyphCache::new(self.cell(), CAPACITY);
    }
}
```

Desde a subfase 8.4. **Quen debuxa os caracteres de caixa, os bloques e os de powerline**: `builtin_glyphs` di se os debuxa meiga, coma desde a 8.2, salvo que `set_builtin_glyphs` dixese que non, coma di o comentario; e `set_builtin_glyphs` cámbiao desde ese momento: con `false`, veñen da fonte, coma os outros caracteres, coma di `font.builtinGlyphs` do Windows Terminal ([ADR 0055](../adr/0055-a-configuracion-completa.md), decisión 8; [Tecnoloxías › A configuración en vivo](../tecnoloxias.md#91-a-configuración-en-vivo)).

- **Outro valor** baleira a caché dos glifos de texto, que se rasterizan outra vez a primeira vez que se debuxen, coma di o comentario: `slot` mira esa caché antes de mirar se meiga debuxa o carácter, e, mentres a fonte os debuxaba, gardou nela os seus glifos para eses caracteres; sen baleirala, seguirían saíndo da fonte ([`slot`](#font-e-blending), máis abaixo). Faise cunha caché nova, coa cela e a capacidade da de `new`: a caché non sabe quitar un glifo, só bota os vellos cando se enche ([`GlyphCache`](#glyphcache)). A dos caracteres que debuxa meiga queda coma está: os seus glifos valen mentres a fonte non cambie, e serven outra vez en canto meiga os debuxe de novo. **O mesmo valor** non bota nada.
- **Na fonte**, cando non os debuxa meiga, son caracteres coma os outros, coma ata a 8.1: cada estilo co seu glifo, mesturado co fondo coa táboa de tons do texto; e os de powerline, só se a fonte os ten, coma unha Nerd Font: Cascadia Mono non os ten, e saen coa caixa dos caracteres que faltan ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md), contexto).
- **Quen a chama.** O programa dálle á fonte do terminal o `builtin_glyphs` de `[appearance]`, en `config.toml`, ao arrancar e cada vez que a xanela rele o arquivo, e a fonte nova dun cambio de zoom, de escala ou da fonte de `config.toml` colle o da anterior ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs) e [› `view.rs`](meiga.md#cratesmeigasrcviewrs)). A fonte da barra, que debuxa tamén os menús, o explorador e as descricións emerxentes, non a chama: alí debúxaos sempre meiga.

```rust
pub fn draw(
    &mut self,
    canvas: &mut Canvas<'_>,
    at: Point,
    cells: &[CellChar],
    style: FontStyle,
    text: Rgb,
    background: Rgb,
) {
    self.draw_on(canvas, at, cells, style, text, Ground::Flat(background));
}

pub fn draw_on(
    &mut self,
    canvas: &mut Canvas<'_>,
    at: Point,
    cells: &[CellChar],
    style: FontStyle,
    text: Rgb,
    ground: Ground<'_>,
) {
    let cell = self.cell();
    let (Ok(count), Ok(width), Ok(height)) = (
        i32::try_from(cells.len()),
        i32::try_from(cell.width),
        i32::try_from(cell.height),
    ) else {
        return;
    };
    let row = Rect::new(
        at.x,
        at.y,
        at.x.saturating_add(width.saturating_mul(count)),
        at.y.saturating_add(height),
    );
    let visible = row.intersection(canvas.clip());
    if visible.is_empty() || width == 0 {
        return;
    }
    canvas.fill_ground(visible, ground);

    // The cells that the visible part touches. `visible` is inside the
    // row, so the divisions are not negative.
    let first = ((visible.left - at.x) / width) as usize;
    let last = ((visible.right - 1 - at.x) / width) as usize;
    let Self {
        regular,
        styled,
        glyphs,
        colours,
        builtin,
        wide,
        wide_colour,
        shades,
        linear,
        gamma,
        linear_gamma,
        mixer,
        inks,
        memo,
        memo_rows,
        blending,
        builtin_glyphs,
    } = self;
    let (typeface, style) = typeface_for(regular, styled, style);
    // The shades of the text, and of the characters that meiga draws
    // itself, or the colour of the text on rows of colours, the first
    // time that the row has one of each.
    let (mut text_index, mut linear_index, mut ink_index) = (None, None, None);
    let mut caches = Caches {
        glyphs,
        colours,
        builtin,
        draws_builtin: *builtin_glyphs,
        wide,
        wide_colour,
    };
    for (index, &c) in cells.iter().enumerate().take(last + 1).skip(first) {
        let Some(slot) = slot(&mut caches, typeface, style, c) else {
            continue;
        };
        // `index` is less than `count`, which fits in an i32.
        let x = at.x.saturating_add(width.saturating_mul(index as i32));
        let at = Point::new(x, at.y);
        match (slot, ground) {
            (Slot::Grey(slot), Ground::Flat(background)) => {
                let index = *text_index
                    .get_or_insert_with(|| shades_index(shades, text, background, gamma));
                let glyph = caches.glyphs.glyph(slot);
                canvas.draw_coverage(
                    at,
                    glyph.pixels,
                    cell.width as usize,
                    glyph.ink,
                    &shades[index].2,
                );
            }
            (Slot::Grey(slot), Ground::Rows { .. }) => {
                let mixer = &**mixer.get_or_insert_with(|| Box::new(Mixer::new(*blending)));
                let index = *ink_index.get_or_insert_with(|| {
                    // The colours of the rows of the cells, the first
                    // time that the run needs them.
                    memoize_rows(memo, memo_rows, mixer, ground, at.y, height);
                    ink_index_of(inks, mixer, text)
                });
                let ink = &*inks[index].1;
                let glyph = caches.glyphs.glyph(slot);
                let top = at.y;
                canvas.draw_glyph(
                    at,
                    glyph.pixels,
                    cell.width as usize,
                    glyph.ink,
                    |out, coverage, y| {
                        if coverage == 0 {
                            return;
                        }
                        // The ink of a glyph is inside its cell: the row
                        // is one of the rows of the cells.
                        let memo = &mut memo[memo_rows[(y - top) as usize]];
                        let pixel = &mut memo.pixels[usize::from(coverage)];
                        if *pixel == UNSET {
                            *pixel = mixer.mix(ink, memo.light, coverage);
                        }
                        *out = *pixel;
                    },
                );
            }
            (Slot::Colour(slot), _) => {
                let glyph = caches.colours.glyph(slot);
                canvas.draw_colour(at, glyph.pixels, cell.width as usize, glyph.ink);
            }
            (Slot::Builtin(slot), Ground::Flat(background)) => {
                let index = *linear_index.get_or_insert_with(|| {
                    shades_index(linear, text, background, linear_gamma)
                });
                let glyph = caches.builtin.glyph(slot);
                canvas.draw_coverage(
                    at,
                    glyph.pixels,
                    cell.width as usize,
                    glyph.ink,
                    &linear[index].2,
                );
            }
            (Slot::Builtin(slot), Ground::Rows { .. }) => {
                // In proportion to the coverage, as on one colour.
                let glyph = caches.builtin.glyph(slot);
                canvas.draw_glyph(
                    at,
                    glyph.pixels,
                    cell.width as usize,
                    glyph.ink,
                    |out, coverage, y| {
                        if coverage != 0 {
                            *out = pixel(ground.at(y).mix(text, coverage));
                        }
                    },
                );
            }
        }
    }
}
```

**Debuxa `cells` nunha fila**, desde `at`, a esquina superior esquerda da primeira, no estilo `style` e coas cores `text` e `background`. Desde a subfase 8.3, chama a `draw_on` cun fondo liso, `Ground::Flat`; ata entón, todo estaba en `draw`, que segue sendo o que usa todo o que se debuxa sobre unha cor: a barra, os menús, o explorador e as descricións emerxentes. **`draw_on`** debuxa as celas coma `draw`, pero sobre `ground`, coma di o seu comentario ([`Ground`](#ground)):

1. **A parte visíbel:** o rectángulo da fila, recortado polo `clip` do lenzo. Se non se ve nada, non fai nada máis: nin sequera busca os glifos.
2. **O fondo** de toda a parte visíbel, dunha vez: desde a 8.3, con [`fill_ground`](#canvas), cada fila de píxeles coa súa cor, que nun fondo liso é un `fill`, coma ata entón.
3. **As celas que toca a parte visíbel**, da primeira (`first`) á última (`last`), coma di o comentario: só esas buscan o seu glifo e debuxan a súa tinta. Así, un fotograma que cambia unha cela non toca as demais da fila, e un glifo que non se ve nin se rasteriza.
4. **A fonte do estilo** (`typeface_for`), que se crea a primeira vez que se usa, e o número co que os seus glifos van nas cachés.
5. **As táboas de tons** do par de cores, desde a subfase 8.2 cada unha a primeira vez que a fila ten un glifo do seu tipo, coma di o comentario: a do texto, coas potencias da mestura da fonte (`gamma`), co primeiro glifo de texto, e a lineal, coas de `LINEAR` (`linear_gamma`), co primeiro carácter que debuxa meiga (`shades_index`, máis abaixo). `get_or_insert_with` garda o seu sitio en `text_index` ou en `linear_index` a primeira vez, e despois dáo tal cal. Ata `d6b4173`, coma ata a 8.1, a do texto calculábase sempre, antes das celas: a primeira revisión atopou que unha fila só de caracteres que debuxa meiga, coma un debuxo de bloques en *truecolor*, cunha tanda por cela e máis pares de cores dos que se gardan, calculaba dúas táboas por cela, e non unha. Desde a 8.3, a mestura é a da fonte (`blending`), que desde a 9.2 chega coas potencias xa feitas; e, sobre filas de cores, en vez da táboa do texto, a tinta da súa cor (`ink_index`), máis abaixo.
6. **Cada cela:** o seu *slot* nunha das tres cachés (`slot`, que forma e rasteriza o glifo a primeira vez) e a súa tinta: a dun glifo de texto, cos tons do texto ([`draw_coverage`](#draw_coverage)); desde a subfase 8.1, a dun glifo en cor, coas súas cores ([`draw_colour`](#draw_colour-e-draw_glyph)); ou, desde a 8.2, a dun carácter que debuxa meiga, cos tons lineais, tamén con `draw_coverage`. Desde a 8.3, segundo o *slot* e o fondo (`match (slot, ground)`): sobre un fondo liso, coma ata entón; sobre un de filas, coma se explica máis abaixo. Unha cela en branco só ten o fondo.

- **Os emoji**, desde a 8.1, coma di o comentario: un grafema en dúas celas debúxase nas súas cores, se a súa fonte as ten, salvo que leve VS15 (U+FE0E), que o pide coma texto. Os símbolos dunha cela, que Unicode mostra coma texto sen VS16, coma ⚠, ❤ ou ⏺, debúxanse coma texto, na cor que lles dá o programa: o ⏺ verde ou vermello de Claude Code consérvaa ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md), decisión 4). As cores dun emoji non cambian co tenue nin co inverso, que só cambian `text` e `background`; o fondo, si.
- **Os caracteres que debuxa meiga**, desde a 8.2, coma di o comentario: unha cela cun dos caracteres de caixa, os bloques ou os de powerline, só, debúxaa meiga, e non a fonte: igual en todos os estilos, enchendo a súa cela, e mesturada co fondo en proporción á súa cobertura ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md), decisións 5 e 7). Levan a cor do texto, así que o tenue e o inverso cámbiana coma a del; o subliñado, a selección e o cursor debúxanse coma antes. A barra de tabs, os menús e o explorador tamén debuxan con `Font`, e debúxanos igual. Desde a 8.4, iso vale salvo que `set_builtin_glyphs` dixese que non, coma di agora o comentario: entón a cela debúxaa a fonte, coma calquera outra.
- **Un estilo e un par de cores por fila.** Quen chama divide cada fila de celas en tramos co mesmo estilo e as mesmas cores, e chama a `draw` unha vez por tramo, ou, desde a 8.3, a `draw_on` ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)). Por iso a fonte e as táboas de tons se escollen unha vez para toda a fila, e non en cada cela; e, sobre filas de cores, a tinta e as cores das filas. Desde a subfase 1.6 recibe o estilo; antes, todo o texto era normal.
- **Os préstamos.** `let Self { … } = self;` separa os campos en referencias distintas: a fonte do estilo, as cachés e as táboas de tons están prestadas á vez, as primeiras para modificalas, e Rust permíteo porque son campos distintos. Por iso `typeface_for`, `slot` e `shades_index` son funcións que reciben campos, e non métodos: un método tomaría prestada a `Font` enteira. Desde a 8.1, as cachés e os seus búferes van xuntos en `caches`, que `slot` recibe enteiro; desde a 8.2, as tres. E desde a 8.2, `shades_index` dá o sitio da táboa na súa lista, e non unha referencia a ela: unha referencia deixaría a lista prestada durante todo o bucle, e a primeira busca, dentro del, ten que tomala para engadir a táboa. Desde a 8.3, igual o `Mixer`, as tintas e as cores das filas: `ink_index_of` e `memoize_rows` reciben campos, e a *closure* dos glifos de texto toma prestados `memo` para cambialo, e `memo_rows`, o `Mixer` e a tinta para lelos.
- As contas das posicións son `saturating_*`: unha fila moi longa ou moi á dereita queda no máximo dun `i32`, en vez de desbordar. As divisións non dan números negativos, porque a parte visíbel está dentro da fila, coma di o comentario; e `index` é menor ca `count`, que cabe nun `i32`, coma di o outro.
- Se DirectWrite non pode formar ou rasterizar un glifo, a cela queda co fondo e o debuxo continúa.

**Sobre filas de cores**, desde a 8.3, coma di o comentario de `draw_on`: cada fila de píxeles do fondo das celas ten a súa cor, e a tinta dos seus glifos mestúrase con ela coma cun fondo desa cor, cun paso de canle como moito; os glifos en cor van por riba ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 4). A vista do terminal debuxa así as celas co fondo por defecto, co degradado do tema; as doutra cor, coma as que pinta un programa ou a selección, sobre a súa cor, lisas ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)).

- **Os glifos de texto** (`Slot::Grey`) debúxanse con [`draw_glyph`](#draw_colour-e-draw_glyph), que lle dá á *closure* a fila de cada píxel. O [`Mixer`](#mixer-e-ink) da fonte faise a primeira vez que se debuxa sobre filas de cores, coa súa mestura, e queda en `mixer`; `&**` presta o `Mixer` de dentro da `Box`. Co primeiro glifo de texto do tramo, `ink_index` garda o sitio da tinta da cor do texto (`ink_index_of`), e antes `memoize_rows` prepara as cores das filas das súas celas, coma di o comentario. Cada píxel con cobertura busca a cor da súa fila (`memo_rows`, desde a parte de arriba das celas, `top`) e, nela, o píxel desa cobertura: se ningún glifo o precisou aínda (`UNSET`), mestúrao o `Mixer`, e gárdao para os seguintes. Coma di o comentario, a tinta dun glifo está dentro da súa cela, así que a fila é unha das do tramo, e a resta non é negativa.
- **Os caracteres que debuxa meiga** (`Slot::Builtin`), en proporción á súa cobertura, coma sobre unha cor, coma di o comentario: cada píxel con algo é a cor da súa fila mesturada coa do texto ([`Rgb::mix`](meiga-core.md#cratesmeiga-coresrccolorrs)), coma nos tons lineais, sen táboa nin `Mixer`. `ground` é `Copy`, e a *closure* cólleo.
- **Os glifos en cor** (`Slot::Colour`), en calquera fondo, coma sempre, sobre o que xa ten o lenzo: o fondo da cela, da cor da súa fila.
- **O custo sobre unha cor.** Cada glifo escolle o seu camiño polo par do seu oco e do fondo (`match (slot, ground)`), e un fotograma enteiro de texto liso (`--bench text`) compón arredor dun 4 % máis lento ca na 8.2: uns 2,5 puntos veñen desa escolla, e o resto, de como se compila o código. Catro formas de separar os dous fondos, cun bucle ou cunha función para cada un, movían o custo dun camiño ao outro sen mellorar os dous, e quedou así (decidido contigo; [Subfases › 8.3](../subfases/8.3-tema.md#resultados)).

```rust
struct Caches<'a> {
    glyphs: &'a mut GlyphCache<u8>,
    colours: &'a mut GlyphCache<u32>,
    builtin: &'a mut GlyphCache<u8>,
    draws_builtin: bool,
    wide: &'a mut Vec<u8>,
    wide_colour: &'a mut Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Grey(SlotId),
    Colour(SlotId),
    Builtin(SlotId),
}
```

- **`Caches`**, desde a subfase 8.1: as cachés de glifos dunha fonte e o sitio para rasterizar un grafema ancho, coma di o comentario, prestados de `Font` nunha estrutura, para pasárllelos xuntos a `slot`. Desde a 8.2, tamén a dos caracteres que debuxa meiga (`builtin`). Desde a 8.4, tamén se meiga debuxa os desa caché (`draws_builtin`), coma di o comentario do campo: o `builtin_glyphs` da fonte, que `draw_on` copia nela (`*builtin_glyphs`), porque `slot` recibe as cachés, e non a `Font`.
- **`Slot`**, desde a 8.1: onde está o glifo dunha cela, coma di o comentario: na caché dos glifos en grises, que toman a cor do texto (`Grey`); na dos glifos en cor (`Colour`); ou, desde a 8.2, na dos caracteres que debuxa meiga, que tamén toman a cor do texto (`Builtin`); co seu `SlotId`. `draw` debuxa cada un co seu método do lenzo, e os de `Builtin`, cos tons lineais.

```rust
fn typeface_for<'a>(
    regular: &'a mut Typeface,
    styled: &'a mut [Face; 3],
    style: FontStyle,
) -> (&'a mut Typeface, u8) {
    let Some(face) = style.index().checked_sub(1).map(|index| &mut styled[index]) else {
        return (regular, 0);
    };
    if matches!(face, Face::NotYet) {
        *face = match regular.styled(style.bold, style.italic) {
            Ok(typeface) => Face::Ready(typeface),
            Err(_) => Face::Missing,
        };
    }
    match face {
        Face::Ready(typeface) => (typeface, style.index() as u8),
        Face::NotYet | Face::Missing => (regular, 0),
    }
}
```

**A fonte dun estilo**, e o seu número nas cachés de glifos:

- O estilo normal, o 0, é a fonte normal: `checked_sub(1)` dá `None`, e o `let … else` volta con ela. Nos outros, o índice menos un, de 0 a 2, é o seu sitio en `styled`, así que `styled[index]` nunca sae do *array*.
- **A primeira vez** (`NotYet`), crea a fonte con [`Typeface::styled`](#typeface), a partir da normal. `matches!` mira a variante sen mover nada.
- **Se non se pode crear**, queda `Missing`, e non se intenta outra vez: cada intento busca na colección de fontes, e cada fila nese estilo o repetiría.
- **Sen ela, a normal e o estilo 0.** As celas dese estilo vense coma as normais, sen negra nin cursiva, pero vense; e os seus glifos son os da normal na caché, que non se rasterizan nin se gardan dúas veces.
- O tempo de vida `'a` di que a fonte que devolve está prestada dun dos dous parámetros, e non pode vivir máis ca eles. `as u8` non perde nada: o índice é como moito 3. `NotYet` non pode chegar ao último `match`, porque o `if` o cambia, pero Rust pide cubrir todas as variantes.

```rust
fn slot(caches: &mut Caches<'_>, typeface: &mut Typeface, style: u8, c: CellChar) -> Option<Slot> {
    let (grapheme, columns) = match c {
        CellChar::Blank => return None,
        CellChar::Narrow(grapheme) => (grapheme, 1),
        CellChar::WideLeft(grapheme) | CellChar::WideRight(grapheme) => (grapheme, 2),
    };
    if columns == 2
        && let Some(slot) = caches.colours.find(c, style)
    {
        return Some(Slot::Colour(slot));
    }
    // The glyphs of text first, the most of the cells: the characters that
    // meiga draws itself never go to their cache, and looking for those
    // characters before made every cell of text slower.
    if let Some(slot) = caches.glyphs.find(c, style) {
        return Some(Slot::Grey(slot));
    }
    if columns == 1
        && caches.draws_builtin
        && let Some(drawn) = grapheme.as_char().filter(|&drawn| builtin::draws(drawn))
    {
        let slot = match caches.builtin.find(c, 0) {
            Some(slot) => slot,
            None => {
                let cell = caches.builtin.cell();
                caches.builtin.insert(c, 0, |coverage| {
                    builtin::rasterize(drawn, cell, coverage);
                })
            }
        };
        return Some(Slot::Builtin(slot));
    }
    let (text_presentation, shaped) =
        grapheme.with_text(|text| (text.contains(TEXT_PRESENTATION), typeface.shape(text).ok()));
    let Some(shaped) = shaped else {
        // A cluster that cannot be shaped stays blank, until the cache drops
        // it.
        return Some(Slot::Grey(caches.glyphs.insert(c, style, |_| {})));
    };
    if columns == 1 {
        return Some(Slot::Grey(caches.glyphs.insert(c, style, |coverage| {
            // A glyph that cannot be rasterized stays blank, until the cache
            // drops it.
            let _ = typeface.rasterize(&shaped, 1, coverage);
        })));
    }
    // The two halves are one glyph: it is rasterized once, in two cells,
    // and both halves go to the cache, because the other one is usually
    // drawn right after.
    let area = 2 * caches.glyphs.cell().area() as usize;
    if !text_presentation {
        caches.wide_colour.clear();
        caches.wide_colour.resize(area, 0);
        if let Ok(true) = typeface.rasterize_colour(&shaped, 2, caches.wide_colour) {
            let slot = insert_halves(caches.colours, caches.wide_colour, c, style);
            return Some(Slot::Colour(slot));
        }
    }
    caches.wide.clear();
    caches.wide.resize(area, 0);
    let _ = typeface.rasterize(&shaped, 2, caches.wide);
    Some(Slot::Grey(insert_halves(
        caches.glyphs,
        caches.wide,
        c,
        style,
    )))
}
```

**O *slot* do glifo dunha cela** no estilo `style`, o da fonte `typeface`, rasterizándoo se non está nas cachés, coma di o comentario. Desde a subfase 8.1, nunha das dúas: un grafema en dúas celas vai á dos glifos en cor, se ten cor. Desde a 8.2, nunha das tres: un carácter que debuxa meiga vai á súa, en todos os estilos. Paso a paso:

1. **O grafema e as súas celas.** Unha cela en branco non ten glifo: `None`. Unha estreita ocupa unha cela, e as dúas metades dun grafema ancho, dúas.
2. **Nas cachés, nese estilo**, o seu *slot*: un grafema en dúas celas búscase primeiro na dos glifos en cor; e todos, na dos glifos de texto. A mesma letra en normal e en negra son dous glifos, en dous *slots*. Coma di o comentario, os glifos de texto búscanse antes ca os caracteres que debuxa meiga, porque son a maioría das celas, e eses caracteres nunca van á súa caché: buscalos antes facía máis lenta cada cela de texto. Desde a 8.4, van a ela mentres os debuxa a fonte, e por iso `set_builtin_glyphs` a baleira cando cambia. Desde `dad7b58`: nun *benchmark* de `Font::draw` en 120 × 30 celas, alternado co de `main`, a orde de antes debuxaba o texto ASCII un 11 % máis lento, unha mestura de texto e caixas un 13 % e só caixas un 5 %; con esta, as tres van coma en `main`.
3. **Un carácter que debuxa meiga**, desde a 8.2, coma di o comentario: unha cela estreita cun grafema dun só carácter (`as_char`) que [`builtin::draws`](#que-debuxa-instructions-draws-e-rasterize) recoñece vai á súa caché, `builtin`, sempre co estilo 0, porque a súa forma é a mesma en todos; se non está nela, rasterízase alí, coa cela da caché ([`builtin::rasterize`](#que-debuxa-instructions-draws-e-rasterize)). Non pasa nunca polo resto: estes caracteres nunca usan a fonte. Desde a 8.4, só se meiga os debuxa (`draws_builtin`, que se mira antes ca o carácter); se non, seguen polo camiño da fonte, coma calquera outro grafema, e o seu glifo vai á caché dos glifos de texto, no seu estilo. Un grafema de máis dun carácter, coma `─` cun acento combinado, segue polo camiño da fonte, coma ata a 8.1 ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md), decisión 7): Cascadia Mono pon o acento por riba da cela, onde se corta.
4. **A forma.** O texto do grafema, que dá [`Grapheme::with_text`](meiga-core.md#cratesmeiga-coresrctextrs) fóra do préstamo da táboa dos grafemas: se leva VS15 (U+FE0E, `TEXT_PRESENTATION`), que pide texto, e a súa forma ([`shape`](#a-forma-dun-grafema-shape-scripts-e-run)). Un grafema que non se pode formar queda en branco, coma di o comentario: un *slot* sen tinta na caché dos glifos de texto, ata que a caché o bota, sen intentalo outra vez en cada fotograma.
5. **Nunha cela**, a súa cobertura, rasterizada directamente no seu *slot* ([`rasterize`](#rasterizar-rasterize-box_size-place-e-ink)). Se falla, o *slot* queda sen tinta e a cela vese co fondo, ata que a caché o substitúa, coma di o comentario. `let _ =` descarta o erro de forma explícita. Unha cela nunca vai en cor: ⚠ sen VS16 é texto.
6. **En dúas celas, en cor**: sen VS15, `rasterize_colour` ([A cor](#a-cor-rasterize_colour-e-paint_layers)) rasteriza o grafema unha soa vez nas dúas celas, no búfer `wide_colour`, e, se ten cor, as dúas metades van á caché dos glifos en cor (`insert_halves`).
7. **En dúas celas, coma texto**: se non, a súa cobertura, nas dúas celas, no búfer `wide`, e as dúas metades, á caché dos glifos de texto. Tamén un emoji con VS15, coma a campá das tabs ([Código › meiga › `tabbar.rs`](meiga.md#cratesmeigasrctabbarrs)), e un grafema que `rasterize_colour` non pode debuxar en cor, porque non ten cor, porque unha capa leva a do texto ou por un erro.

- **Ata a 7.3**, `slot` recibía a caché e o búfer por separado, e rasterizaba o carácter de cada cela, nunha soa caché: un emoji, coma calquera carácter ancho, ía en grises, na cor do texto.
- **A caché dos caracteres que debuxa meiga nunca se enche**: ten sitio para os 324, e cada un vai nela unha vez, co estilo 0, así que `insert` nunca bota ningún, e o seu *slot* vale mentres viva a fonte.

```rust
fn insert_halves<P: Copy + Default + PartialEq>(
    cache: &mut GlyphCache<P>,
    wide: &[P],
    c: CellChar,
    style: u8,
) -> SlotId {
    let width = cache.cell().width as usize;
    let half = |right: bool| {
        move |pixels: &mut [P]| {
            let rows = wide.chunks_exact(2 * width);
            for (row, out) in rows.zip(pixels.chunks_exact_mut(width)) {
                out.copy_from_slice(&row[usize::from(right) * width..][..width]);
            }
        }
    };
    let (other, right) = match c {
        CellChar::WideRight(grapheme) => (CellChar::WideLeft(grapheme), true),
        CellChar::WideLeft(grapheme) => (CellChar::WideRight(grapheme), false),
        CellChar::Blank | CellChar::Narrow(_) => (c, false),
    };
    cache.insert(other, style, half(!right));
    cache.insert(c, style, half(right))
}
```

**`insert_halves`**, desde a subfase 8.1: pon en `cache` as dúas metades do glifo dun grafema ancho, cuxas celas están unha ao lado da outra en `wide`, coma di o comentario. É o que facía `slot` ata a 7.3 cun carácter ancho, xenérico no píxel, para as dúas cachés:

- **Unha soa rasterización.** A *closure* que dá `half` copia a metade esquerda ou a dereita de cada fila do búfer ao *slot*. Gárdase primeiro a outra metade, a que non se pediu, porque o *slot* que vale é o da última inserción ([`SlotId`](#glyphcache)). A outra metade adoita debuxarse xusto despois, coma di o comentario de `slot`, e xa estará na caché.
- **A outra metade** é a de `c` ao revés. Unha cela estreita ou en branco non chega eiquí; se chegase, `other` sería ela mesma, e o seu *slot* gardaríase dúas veces.

```rust
fn shades_index(
    cache: &mut Vec<(Rgb, Rgb, Box<Shades>)>,
    text: Rgb,
    background: Rgb,
    gamma: &Gamma,
) -> usize {
    match cache
        .iter()
        .rposition(|&(t, b, _)| t == text && b == background)
    {
        Some(index) => index,
        None => {
            if cache.len() == SHADES {
                cache.remove(0);
            }
            cache.push((
                text,
                background,
                Box::new(Shades::new(text, background, gamma)),
            ));
            cache.len() - 1
        }
    }
}
```

**O sitio da táboa de tons** de `text` sobre `background` en `cache`, calculada con `gamma` a primeira vez que se usa o par, coma di o comentario: búscaa desde o final, onde están as máis recentes (`rposition`), e calcúlaa se non está. Se xa hai 64, sae a máis antiga. Desde a subfase 8.2 (`d6b4173`), dá o seu índice, e non unha referencia, para que `draw` (desde a 8.3, `draw_on`) a busque dentro do bucle, a primeira vez que a precisa; e recibe a mestura, porque `draw` chámaa coa lista do texto e a mestura da fonte, e coa dos caracteres que debuxa meiga e `LINEAR`. Desde a 9.2 recibe, no canto dela, as súas potencias ([`Gamma`](#blending-e-shades)), así que un par novo xa non calcula ningunha. Ata a 8.1 chamábase `shades_for`, e daba a táboa.

```rust
fn ink_index_of(cache: &mut Vec<(Rgb, Box<Ink>)>, mixer: &Mixer, text: Rgb) -> usize {
    match cache.iter().rposition(|(color, _)| *color == text) {
        Some(index) => index,
        None => {
            if cache.len() == INKS {
                cache.remove(0);
            }
            cache.push((text, Box::new(mixer.ink(text))));
            cache.len() - 1
        }
    }
}

struct Memo {
    color: Rgb,
    light: [f32; 3],
    pixels: Box<[u32; 256]>,
}

const UNSET: u32 = u32::MAX;

fn memoize_rows(
    memo: &mut Vec<Memo>,
    rows: &mut Vec<usize>,
    mixer: &Mixer,
    ground: Ground<'_>,
    top: i32,
    height: i32,
) {
    rows.clear();
    let mut used = 0;
    for y in top..top.saturating_add(height) {
        let color = ground.at(y);
        if used == 0 || memo[used - 1].color != color {
            let light = mixer.light(color);
            match memo.get_mut(used) {
                Some(entry) => {
                    (entry.color, entry.light) = (color, light);
                    entry.pixels.fill(UNSET);
                }
                None => memo.push(Memo {
                    color,
                    light,
                    pixels: Box::new([UNSET; 256]),
                }),
            }
            used += 1;
        }
        rows.push(used - 1);
    }
}
```

Desde a subfase 8.3, o que precisa o texto sobre filas de cores ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 4):

- **`ink_index_of`**: o sitio da tinta de `text` en `cache`, feita con `mixer` a primeira vez que se usa a cor, coma di o comentario. Coma `shades_index`: búscaa desde o final, onde están as máis recentes, e, se non está, fai a súa tinta ([`Mixer::ink`](#mixer-e-ink)) e gárdaa ao final; se xa hai 16 (`INKS`), sae a máis antiga. Dá o seu índice, e non unha referencia, polo mesmo ca `shades_index`.
- **`Memo`**: unha cor das filas dun tramo de celas sobre un degradado, coma di o comentario: a súa luz, que dá o `Mixer` unha vez, e os píxeles do texto do tramo sobre ela con cada cobertura, feitos a primeira vez que un glifo precisa un. Os píxeles ocupan 1 KB, nunha `Box`.
- **`UNSET`**: un píxel que ningún glifo precisou aínda, coma di o comentario: `u32::MAX`, co byte alto, que os píxeles do *framebuffer* nunca teñen ([`pixel`](#pixel)), así que nunca se confunde cun píxel xa mesturado.
- **`memoize_rows`**: prepara `memo` para un tramo de celas de `height` píxeles de alto desde `top`, sobre `ground`, coma di o comentario: unha entrada para cada cor das súas filas, coa súa luz e sen píxeles; e en `rows`, a entrada de cada fila. Percorre as filas de arriba abaixo, e cada vez que a cor cambia, colle a entrada seguinte: a que xa había, coa cor e a luz novas e os píxeles baleiros (`fill(UNSET)`), ou unha nova, se non había tantas. Así, o vector non se baleira nin as súas `Box` se liberan de tramo en tramo. Unha cor que volta despois doutra colle outra entrada, coma di o comentario, que custa o mesmo ca buscala; nun degradado, de arriba abaixo, ningunha volta. `saturating_add` evita o desbordamento dunha fila moi abaixo.
- **Por que gardar os píxeles.** Un tramo de celas ten un texto, e unha ou dúas cores de fila, coma di o comentario do campo; e as súas letras repiten as coberturas, que só son 256. Cada cobertura mestúrase unha vez por cor de fila e por tramo, e o resto son dúas lecturas. Mesturando cada píxel co `Mixer`, sen gardar nada, un fotograma enteiro de texto custaba 2,6 veces o liso; así, un 31 % máis ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 4).
- **Por tramo, e non por fotograma.** Os píxeles gardados son os do texto do tramo, e outro tramo pode ter outra cor; por iso `memoize_rows` empeza cada tramo cos píxeles baleiros, e só para as filas das súas celas. As tintas, que só dependen da cor do texto, gárdanse entre fotogramas.

### Probas

Usan as fontes do sistema, como as de `dwrite.rs`. Desde a subfase 8.1, as dos emoji usan dúas axudas: `drawn`, que debuxa un texto desde a esquerda dun lenzo tan ancho coma as súas celas, coas cores das probas, e dá os seus píxeles, coma di o comentario; e `has_colour`, se algún píxel é máis vermello ca azul en máis de `by`, que os tons entre o texto branco e o fondo azul escuro das probas nunca son. Desde a 8.2, `drawn_in` fai o mesmo nun estilo, coma di o seu comentario. Desde a 8.3, as do texto sobre filas de cores usan `gradient`, unha cor por cada fila de píxeles dunha cela, desde a de arriba do degradado de fraga cara á de abaixo, coma di o seu comentario: o verde e o azul baixan un paso en cada fila, e o vermello, un cada dúas. A fonte das probas é a de 12 puntos a 96 DPI: con Cascadia Mono, celas de 9 × 19.

| Proba | Que comproba |
|---|---|
| `a_row_paints_its_background_and_the_ink_of_its_glyphs` | Unha fila de tres celas (`a b`) nun lenzo de catro: a cela en branco só ten fondo, as outras dúas teñen píxeles da cor do texto, a cuarta non se toca, e a caché ten dous glifos. |
| `only_the_cells_inside_the_clip_are_drawn_and_rasterized` | Cun recorte que colle o final da terceira cela e a cuarta, só cambian os píxeles do recorte, e só se rasterizan dous glifos. |
| `a_wide_character_is_rasterized_once_for_both_cells` | Debuxando só a metade dereita de `中`, as dúas metades quedan na caché; debuxándoo enteiro despois, non se engade ningunha, e hai tinta nas dúas celas. Desde `998c307`, cada cela ten a súa metade do glifo, tamén desde a caché, coma di o comentario: os píxeles das dúas celas son distintos. |
| `each_style_has_its_glyphs` | Unha `M` en normal, en negra e en cursiva: a negra ten máis píxeles con tinta ca a normal, a cursiva é distinta da normal, e a caché ten tres glifos, un por estilo. Se a negra ou a cursiva non se puidesen crear, usarían o glifo da normal, e serían menos. As liñas da fonte son as da normal. |
| `the_shades_of_the_oldest_pair_are_dropped_first` | Con 65 pares de cores, quedan 64 e sae o primeiro; un par que xa estaba dá o sitio da súa táboa sen engadir ningunha, desde a 8.2 con `shades_index`. |
| `on_rows_of_colours_each_row_is_as_on_its_colour` | Desde a subfase 8.3. `Ag─▒😀`, texto, un carácter de caixa e un bloque, que debuxa meiga, e un emoji, sobre unha cela de filas de cores (`draw_on`), coa mestura de meiga e coa máis forte de `config.toml`, a gamma 2,2 e o contraste 1, coma di o comentario: cada fila de píxeles é coma a mesma fila debuxada sobre a súa cor, lisa (`draw`), co fondo exactamente igual e a tinta cunha diferenza de 1 como moito en cada canle; e o emoji ten as súas cores. |
| `text_on_rows_of_colours_lower_in_the_canvas_is_as_at_its_top` | Desde `633aed7`, na 8.3, polo que atopou `cargo mutants`. `Ag─` sobre as mesmas filas de cores, coma di o comentario, na primeira fila de celas dun lenzo de dúas e na segunda, coas filas de cores desde a súa parte de arriba: a segunda fila do segundo debuxo é coma a primeira do primeiro, e a primeira do segundo non se toca. Coa fila contada desde a parte de arriba do lenzo, e non desde a das celas, fallaría. |
| `a_font_keeps_the_colours_of_its_text_on_rows_until_its_blending_changes` | Desde a 8.3. Debuxando `ab` sobre filas de cores, a fonte fai o seu `Mixer`; con 17 cores de texto máis, garda as tintas de 16 (`INKS`), a máis antiga a segunda das novas, `(1, 0, 0)`, e a primeira cor, que xa saíu, debúxase outra vez igual. Outra mestura bota o `Mixer` e as tintas, e debuxa distinto. E unha fonte que só debuxa sobre unha cor non fai nin o un nin as outras. |
| `an_emoji_in_two_cells_is_drawn_in_its_colours` | Desde a subfase 8.1. 😀 debúxase con píxeles de cor, e a fonte garda dous glifos, as súas dúas metades; debuxado outra vez, os mesmos píxeles, desde a caché dos glifos en cor, sen engadir ningún. |
| `with_vs15_an_emoji_is_drawn_as_text` | Desde a 8.1. 😀 con VS15 ten tinta, pero ningún píxel de cor: debúxase coma texto, nos tons entre o texto e o fondo. |
| `a_symbol_in_one_cell_is_drawn_as_text_and_with_vs16_in_colour` | Desde a 8.1. ⚠ ocupa unha cela, ten tinta e ningunha cor; ⚠ con VS16 ocupa dúas, e ten cor. |
| `another_blending_mixes_the_text_another_way` | Desde a subfase 8.3. Unha fonte nova mestura con `BLENDING`; con `LINEAR`, `blending` dá a nova, e `ab` debúxase distinto e máis fino, coma di o comentario: a suma do verde dos seus píxeles, texto claro sobre un fondo escuro, é menor ([ADR 0010](../adr/0010-texto-con-directwrite.md)). Con `BLENDING` outra vez, os mesmos píxeles ca ao principio. E `▒`, que debuxa meiga, ten os mesmos píxeles coas dúas mesturas. |
| `a_full_block_fills_its_cells_with_the_colour_of_the_text` | Desde a subfase 8.2. `██`: todos os píxeles das dúas celas teñen a cor do texto. Co glifo da fonte, coma di o comentario, a súa última fila quedaba máis clara. |
| `a_medium_shade_is_halfway_between_the_two_colours` | Desde a 8.2. Todos os píxeles de `▒` son a mestura en proporción á súa cobertura, 128 de 255, sen o gamma nin o contraste do texto, coma di o comentario: en cada canle, o fondo máis 128/255 do camiño ata a cor do texto, redondeado. Coa táboa do texto, a cobertura 128 daría outra cor. |
| `bold_and_italic_draw_the_same_characters_that_meiga_draws` | Desde a 8.2. `┼`, `▓` e U+E0B0 en negra, en cursiva e en negra cursiva teñen os mesmos píxeles ca en normal, e a fonte garda tres glifos, un por carácter, e non un por estilo. |
| `the_separators_of_powerline_are_drawn_although_the_font_lacks_them` | Desde a 8.2. U+E0B0, que Cascadia Mono non ten: todo o seu bordo esquerdo, agás as dúas filas de arriba e as dúas de abaixo, ten a cor do texto, onde o glifo dos caracteres que faltan non ten tinta, coma di o comentario; e as esquinas do bordo dereito, a do fondo. |
| `a_box_drawing_character_with_an_accent_is_drawn_with_the_font` | Desde a 8.2. `─` cun acento combinado debúxase distinto ca `─` só, coa liña da fonte, cos bordos suavizados, e non coa de meiga, coma di o comentario: Cascadia Mono pon o acento dun carácter de caixa por riba da cela, onde se corta. A fonte garda dous glifos, un en cada caché. |
| `the_characters_that_meiga_draws_stay_in_their_cache` | Desde a 8.2. Os 324, nunha fila: a fonte garda 324 glifos, `builtin::COUNT`; debuxados outra vez, os mesmos píxeles, sen ningún glifo máis. |
| `without_the_builtin_glyphs_the_font_draws_those_characters` | Desde a subfase 8.4. Nunha fonte nova, meiga debuxa ela mesma os caracteres de caixa (`builtin_glyphs`): `─█`, unha liña e un bloque, van á caché dos caracteres que debuxa meiga, e ningún á dos glifos de texto. Sen eles (`set_builtin_glyphs(false)`), a liña e o bloque da fonte, cos seus bordos suavizados, coma di o comentario: outros píxeles, e dous glifos na caché do texto. Con eles outra vez, os glifos da fonte para eses caracteres saen da caché do texto, coma di o outro comentario, e `─█` ten os píxeles do principio, sen ningún glifo nela. E o mesmo valor outra vez non cambia nada: o glifo de `a` queda na caché. Un `set_builtin_glyphs` que non baleirase a caché fallaría: a liña e o bloque sairían da fonte. |
| `a_row_only_of_characters_that_meiga_draws_needs_no_shades_of_text` | Desde `d6b4173`. `█▒` non calcula ningunha táboa de tons do texto, e si unha lineal; despois, `a█`, coas mesmas cores, calcula a do texto, e a lineal xa está. Coma di o comentario, é o caso dunha tanda por cela, coma nun debuxo de bloques en *truecolor*. |
