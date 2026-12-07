# Código › `meiga-render`

> Estado: subfase 6.2. Contén o *framebuffer*, o lenzo co que se debuxa nel e a súa presentación na xanela con GDI, e o texto: as fontes con DirectWrite, a caché de glifos e a mestura co fondo. Na 1.6 chegaron ao texto a negra, a cursiva e a posición do subliñado e do riscado; o resto non cambiou desde a 1.3. Na 1.7 non cambiou o código: só as marcas, que agora se activan cunha opción. Desde entón tampouco: no M1, só a explicación de `windows-core`, que ten que ser a versión do crate `windows`, e na 2.1 e na 2.2, nada. Na 2.3 chegaron as rexións do lenzo (`Canvas::region`), coas súas propias coordenadas: o programa debuxa o terminal nunha delas, debaixo da barra de tabs. Desde entón, ata a 6.1, nada. Na 6.2 chegou [`Canvas::fill_rounded`](#fill_rounded), que enche un rectángulo coas esquinas redondas e suavizadas, coas súas dúas probas: a barra de tabs debuxa con el as etiquetas dos grupos e os contadores das tabs que oculta un grupo pregado.

**Responsabilidade:** o renderizado por CPU. Compón no *framebuffer* só o que cambiou e presenta na xanela só os rectángulos modificados. O texto debúxase desde unha caché de glifos, que DirectWrite rasteriza unha soa vez. Ver [Arquitectura › Fotogramas](../arquitectura.md#fotogramas-do-cambio-á-pantalla) e [Arquitectura › Texto](../arquitectura.md#texto-da-cela-aos-píxeles).

| Arquivo | Contido |
|---|---|
| [`Cargo.toml`](#cratesmeiga-rendercargotoml) | As dependencias: `meiga-core`, `windows`, `windows-core` e `windows-sys`. |
| [`src/lib.rs`](#cratesmeiga-rendersrclibrs) | A raíz do crate: os módulos e o que se publica. |
| [`src/canvas.rs`](#cratesmeiga-rendersrccanvasrs) | `Canvas`, o lenzo: debuxar en píxeles en memoria, sen saír nunca deles, enteiro, recortado ou, desde a subfase 2.3, nunha rexión coas súas propias coordenadas, e, desde a 6.2, encher rectángulos coas esquinas redondas e suavizadas; e `Shades`, os tons do texto. |
| [`src/error.rs`](#cratesmeiga-rendersrcerrorrs) | `Error`: unha chamada a GDI ou a DirectWrite que fallou, ou fontes que non están instaladas. |
| [`src/gdi.rs`](#cratesmeiga-rendersrcgdirs) | `Surface`, o *framebuffer* nunha *DIB section*, e a súa presentación con `BitBlt`. |
| [`src/dwrite.rs`](#cratesmeiga-rendersrcdwriters) | `FontSystem` e `Typeface`: as fontes con DirectWrite, normais, negras e cursivas; o tamaño da cela, onde van o subliñado e o riscado (`Decorations`) e a cobertura de cada glifo. |
| [`src/glyphs.rs`](#cratesmeiga-rendersrcglyphsrs) | `GlyphCache`: a caché de glifos de todos os estilos, en *slots* do tamaño dunha cela. |
| [`src/text.rs`](#cratesmeiga-rendersrctextrs) | `Font` e `FontStyle`: unha fonte, cos seus estilos e a súa caché, que debuxa filas de celas no lenzo. |

Que son as *DIB sections* e como funcionan `BitBlt` e `GdiFlush` explícase en [Tecnoloxías › DIB sections e GDI](../tecnoloxias.md#24-dib-sections-e-gdi-o-framebuffer-e-a-súa-presentación); DirectWrite, COM e a mestura do texto, en [Tecnoloxías › DirectWrite](../tecnoloxias.md#27-directwrite-fontes-e-glifos), [COM e o crate `windows`](../tecnoloxias.md#28-com-e-o-crate-windows) e [Mesturar o texto co fondo](../tecnoloxias.md#30-mesturar-o-texto-co-fondo-gamma-e-contraste); e como se debuxa cada estilo das celas, en [A paleta e os estilos das celas](../tecnoloxias.md#37-a-paleta-e-os-estilos-das-celas).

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
] }

[lints]
workspace = true
```

- A estrutura é a mesma que en [`meiga-core`](meiga-core.md#cratesmeiga-corecargotoml).
- `meiga-core.workspace = true`: depende de `meiga-core`, coa ruta que define o `Cargo.toml` raíz, para usar os seus tipos: as cores, os rectángulos e as celas do texto.
- `windows`, para DirectWrite, con tres *features*: os tipos básicos (`RECT`, `E_FAIL`), a configuración rexional do usuario (`GetUserDefaultLocaleName`) e DirectWrite. Que é e por que se usa explícase en [Tecnoloxías › COM e o crate `windows`](../tecnoloxias.md#28-com-e-o-crate-windows).
- `windows-core`: o núcleo do crate `windows`, que xa chega con el. Declárase porque o código que xera a macro `#[implement]` o nomea (`::windows_core::…`), e un crate só pode nomear as súas dependencias directas. Ten que ser a mesma versión que usa `windows`: por iso Dependabot só propón os seus parches (ver [Código › .github](github.md#githubdependabotyml)).
- `windows-sys`, coa mesma versión ca en `meiga-win`, e só dúas *features*: os tipos básicos (`HWND`, `RECT`, `COLORREF`) e GDI. Que é `windows-sys` explícase en [Tecnoloxías › windows-sys](../tecnoloxias.md#21-windows-sys-as-apis-de-windows-desde-rust).

## `crates/meiga-render/src/lib.rs`

```rust
//! CPU renderer of meiga.
//!
//! Composes in a framebuffer only what changed, and presents in the window
//! only the rectangles that changed. Text is drawn from a cache of glyphs,
//! which DirectWrite rasterizes once.
//!
//! The `unsafe` code of the crate is in `gdi.rs`, which calls GDI, and in
//! `dwrite.rs`, which calls DirectWrite. Every block explains why it is
//! sound in a `// SAFETY:` comment. The other modules forbid it.

mod canvas;
mod dwrite;
mod error;
mod gdi;
mod glyphs;
mod text;

pub use canvas::{Blending, Canvas, Shades, pixel};
pub use dwrite::{Decorations, FontSystem, Line};
pub use error::Error;
pub use gdi::{Fit, Surface};
pub use text::{BLENDING, Font, FontStyle};
```

- Os seis módulos son privados (`mod`, sen `pub`), e a raíz publica só os tipos que necesitan os demais crates: `meiga_render::Surface`, e non `meiga_render::gdi::Surface`. A caché de glifos e `Typeface` non se publican: úsanse a través de [`Font`](#font-e-blending).
- **Os estilos**, desde a subfase 1.6: [`FontStyle`](#fontstyle-e-face), o estilo no que se debuxa unha fila, e [`Decorations` e `Line`](#line-e-decorations), onde van o subliñado e o riscado. Úsaos a vista do terminal de `meiga`, que debuxa os estilos de cada cela ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)). `Decorations` e `Line` están en `dwrite.rs`, pero a vista recíbeos de `Font::decorations`, así que `Typeface` segue sen publicarse.
- **Onde está o `unsafe`.** Este crate chama a GDI e a DirectWrite, e iso require `unsafe`. Todo ese código está en `gdi.rs` e en `dwrite.rs`. Os outros catro módulos levan `#![forbid(unsafe_code)]`, así que o compilador garante que o lenzo, a caché de glifos e o texto, que fan as contas cos píxeles e cos *slots*, non teñen ningún bloque inseguro: se un índice estivese mal calculado, o programa pararía (*panic*) en vez de escribir fóra da memoria.

## `crates/meiga-render/src/canvas.rs`

O **lenzo** (*canvas*): unha vista sobre os píxeles do *framebuffer*, coas operacións de debuxo. É código Rust puro, sen GDI, e por iso se proba sen ningunha xanela.

### `pixel`

```rust
pub const fn pixel(color: Rgb) -> u32 {
    (color.r as u32) << 16 | (color.g as u32) << 8 | color.b as u32
}
```

Converte unha cor no formato dos píxeles do *framebuffer*: un `u32` co vermello no byte alto, `0x00RRGGBB`. Na memoria, como os procesadores x86 gardan primeiro o byte baixo, quedan na orde azul, verde, vermello e un byte sen usar: o formato **BGRA** de 32 bits que entende GDI. É distinto de `COLORREF`, que garda as cores ao revés (`0x00BBGGRR`, ver [`colorref`](#colorref-e-with_room)).

### `Canvas`

```rust
pub struct Canvas<'a> {
    pixels: &'a mut [u32],
    stride: usize,
    size: Size,
    clip: Rect,
}
```

- `pixels`: os píxeles, fila tras fila, como unha porción (*slice*) de `u32`. `&'a mut` é unha referencia prestada e exclusiva: mentres exista o lenzo, ninguén máis pode usar eses píxeles, e o lenzo non pode vivir máis cós píxeles (`'a`).
- `stride`: cantos píxeles hai desde o comezo dunha fila ata o comezo da seguinte. Pode ser máis có ancho, cando a memoria é maior ca o tamaño en uso (ver [`Fit::Room`](#fit-e-surface)): o píxel (*x*, *y*) está na posición `y * stride + x`.
- `size`: o tamaño en uso.
- `clip`: o **rectángulo de recorte**. Ningún debuxo sae del, e el nunca sae do lenzo.

```rust
pub fn new(pixels: &'a mut [u32], size: Size, stride: usize) -> Option<Self> {
    let width = usize::try_from(size.width).ok()?;
    let height = usize::try_from(size.height).ok()?;
    if width > stride || i32::try_from(size.width.max(size.height)).is_err() {
        return None;
    }
    let needed = match height {
        0 => 0,
        _ => stride.checked_mul(height - 1)?.checked_add(width)?,
    };
    if pixels.len() < needed {
        return None;
    }
    Some(Self { pixels, stride, size, clip: Rect::from_size(size) })
}
```

Comproba que as filas caben na memoria antes de crear o lenzo, e devolve `None` se non caben. Así, as operacións de debuxo nunca poden escribir fóra dos píxeles.

- `?` despois dun `Option` remata a función con `None` se o valor é `None`: `ok()?` converte un erro de conversión en `None`, e `checked_mul` e `checked_add` dan `None` se o resultado non cabe nun `usize`.
- O ancho non pode ser maior cá distancia entre filas, e o tamaño ten que caber nun `i32`, o tipo das coordenadas dos rectángulos.
- A última fila só necesita `width` píxeles, non `stride`.

```rust
pub fn empty() -> Canvas<'static> { … }
pub fn clipped(&mut self, rect: Rect) -> Canvas<'_> {
    Canvas {
        pixels: &mut *self.pixels,
        stride: self.stride,
        size: self.size,
        clip: self.clip.intersection(rect),
    }
}
```

- `empty` crea un lenzo sen píxeles, no que non se debuxa nada. `'static` porque non toma prestado nada.
- **`clipped`** dá un lenzo sobre os mesmos píxeles, cun recorte máis pequeno: a intersección do actual con `rect`. É o que fai que debuxar só o que cambiou sexa sinxelo: a escena debúxase enteira, sen saber que cambiou, sobre un lenzo recortado ao rectángulo que cambiou, e só se tocan os seus píxeles. `&mut *self.pixels` presta de novo os píxeles (*reborrow*): mentres viva o lenzo novo, o orixinal non se pode usar.

```rust
pub fn region(&mut self, rect: Rect) -> Canvas<'_> {
    let area = rect.intersection(Rect::from_size(self.size));
    if area.is_empty() {
        return Canvas {
            pixels: Default::default(),
            stride: 0,
            size: Size::default(),
            clip: Rect::EMPTY,
        };
    }
    // The area is inside the canvas: its coordinates are not negative,
    // and its rows fit in the pixels after its first one, as the rows of
    // the canvas fit in all of them.
    let start = area.top as usize * self.stride + area.left as usize;
    let corner = Point::new(-area.left, -area.top);
    Canvas {
        pixels: &mut self.pixels[start..],
        stride: self.stride,
        size: area.size(),
        clip: self.clip.intersection(area).offset(corner),
    }
}
```

**`region`**, desde a subfase 2.3, dá un lenzo sobre unha parte dos píxeles, coas súas propias coordenadas: o que se debuxa en (0, 0) vai á esquina superior esquerda de `rect`. Desde esa subfase, a xanela ten a barra de tabs enriba e o terminal debaixo: as tabs debuxan a barra no lenzo enteiro, e dánlle á vista do terminal a rexión de debaixo da barra. A vista debuxa a grella, as marxes e a barra de desprazamento desde (0, 0), coma antes, sen saber que a barra existe ([ADR 0020](../adr/0020-a-barra-de-tabs.md), decisión 1; [Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)). Paso a paso:

1. **A área**: a parte de `rect` que está no lenzo. Conta o tamaño do lenzo, non o seu recorte.
2. **Sen área**, un lenzo baleiro, coma o de `empty`: sen píxeles, porque `Default::default()` dá unha porción mutábel baleira, e cun recorte baleiro, así que nada se debuxa nel.
3. **Con área**, un lenzo que empeza no primeiro píxel dela (`start`, na fila `top` e na columna `left`), coa mesma distancia entre filas e o tamaño da área. O seu recorte é a parte do recorte actual que está na área, movida coa área (`offset(corner)`) para que a súa esquina sexa (0, 0).

- **Por que non pasa por `new`.** O comentario explícao: a área está dentro do lenzo, así que as súas coordenadas non son negativas, e os `as usize` non perden nada; e as súas filas caben nos píxeles que van desde o primeiro dela, porque as do lenzo caben en todos, coma comprobou `new` ao crealo. O lenzo novo xa cumpre a regra de `new`, sen comprobala outra vez.
- **O recorte segue.** Se o lenzo xa está recortado á zona que cambiou, a rexión só debuxa a parte desa zona que cae nela: o fotograma recorta o lenzo enteiro, e o terminal só toca os píxeles que cambiaron. Se a zona é só da barra, o recorte da rexión queda baleiro, e as tabs nin sequera debuxan o terminal.
- **Ao contrario ca `clipped`**, que deixa a orixe e o tamaño, e só reduce o recorte, `region` cambia a orixe e o tamaño: o que se debuxe fóra da área, tamén á esquerda ou por riba de (0, 0), recórtase.
- `&mut self.pixels[start..]` presta de novo os píxeles, desde o primeiro da área ata o final: mentres viva a rexión, o lenzo orixinal non se pode usar, coma con `clipped`.

```rust
pub fn fill(&mut self, rect: Rect, color: Rgb) {
    let area = rect.intersection(self.clip);
    if area.is_empty() {
        return;
    }
    let value = pixel(color);
    let (left, right) = (area.left as usize, area.right as usize);
    for y in area.top as usize..area.bottom as usize {
        let row = y * self.stride;
        self.pixels[row + left..row + right].fill(value);
    }
}
```

**Encher un rectángulo** cunha cor: o fondo das celas do texto, as marxes da xanela, as liñas do subliñado e do riscado, o cursor e os modos de medición.

- Primeiro recórtase ao `clip`. Como o recorte está dentro do lenzo, as coordenadas non son negativas, e `as usize` é seguro.
- Cada fila é unha porción contigua de píxeles, e `slice::fill` éncheas co mesmo valor. O compilador convérteo en instrucións que escriben varios píxeles á vez.
- Rust comproba os índices: se algo estivese mal, o programa pararía (*panic*) en vez de escribir fóra da memoria.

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

### `fill_rounded`

```rust
pub fn fill_rounded(&mut self, rect: Rect, radius: u32, color: Rgb, background: Rgb) {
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
    for (left, right) in [
        (rect.left, rect.left + side),
        (rect.right - side, rect.right),
    ] {
        self.fill(
            Rect::new(left, rect.top + side, right, rect.bottom - side),
            color,
        );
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
            let shade = background.mix(color, amount);
            for (column, row) in [
                (rect.left + x, rect.top + y),
                (rect.right - 1 - x, rect.top + y),
                (rect.left + x, rect.bottom - 1 - y),
                (rect.right - 1 - x, rect.bottom - 1 - y),
            ] {
                self.fill(Rect::new(column, row, column + 1, row + 1), shade);
            }
        }
    }
}
```

**Encher un rectángulo coas esquinas redondas**, desde a subfase 6.2: as pastillas da barra de tabs, a etiqueta de cada grupo e o contador das tabs que oculta un grupo pregado, de 20 píxeles de alto e coas esquinas de radio 6 a escala 100 %, coma en Chrome ([ADR 0045](../adr/0045-a-visualizacion-dos-grupos.md), decisións 4 e 6; [Código › meiga › `tabbar.rs`](meiga.md#cratesmeigasrctabbarrs)). Ata entón, o lenzo só enchía rectángulos rectos. Coma di o comentario, o radio é como moito a metade do lado máis curto, e os píxeles do bordo de cada esquina mesturan a cor co fondo, segundo canto deles cobre o rectángulo redondo, para que o bordo se vexa suave: canto pasa o círculo da esquina do medio do píxel, máis medio píxel ([Tecnoloxías › Os grupos na barra de Chrome e de Firefox](../tecnoloxias.md#81-os-grupos-na-barra-de-chrome-e-de-firefox)). Os píxeles xa teñen que ter ese fondo, coma en [`draw_coverage`](#draw_coverage): a función non o le, senón que llo dá quen a chama, e a barra pásalle a súa cor, `BAR`. Paso a paso:

1. **O radio**: `radius`, ou a metade do ancho ou do alto, se é menos, sen decimais. Sen radio, tamén nun rectángulo de 1 píxel de ancho ou de alto, ou baleiro, enche o rectángulo enteiro, con `fill`.
2. **O que non é das esquinas**, coa cor, sen mesturar nada: a columna do medio, en todo o alto, desde `radius` píxeles á dereita do lado esquerdo ata `radius` á esquerda do dereito; e as franxas dos dous lados, entre as esquinas. Cun lado impar, a columna do medio queda enteira; e cun lado de dúas veces o radio, a columna ou as franxas quedan baleiras, e as esquinas cobren o resto.
3. **As esquinas**, catro cadrados de `radius` × `radius` píxeles. Para cada píxel `(x, y)`, contado desde a esquina cara a dentro, a distancia desde o centro do círculo, `radius` píxeles dentro dos dous lados da esquina, ata o medio do píxel: `across` e `down` son o que os separa en horizontal e en vertical, e `hypot`, a hipotenusa, √(`across`² + `down`²).
4. **A cobertura**: o radio menos esa distancia, máis medio píxel, entre 0 e 1 (`clamp`). Un píxel co medio xusto no arco queda á metade; un cuxo medio está medio píxel dentro do arco, enteiro; e un cuxo medio está medio píxel fóra, sen nada. En 255 partes, redondeada, é `amount`: entre 0 e 255, coma di o comentario, así que `as u8` nin satura nin dá a volta.
5. **A mestura**: sen cobertura, o píxel queda como estaba, fóra do rectángulo redondo, coma o da punta de cada esquina; se non, toma a cor que está `amount` partes de 255 do camiño desde o fondo ata a cor ([`Rgb::mix`](meiga-core.md#cratesmeiga-coresrccolorrs)), que con 255 é a cor. As catro esquinas son simétricas: o mesmo ton vai ao píxel `(x, y)` de cada unha, contado desde ela cara a dentro.

- **O recorte.** Cada debuxo é un `fill`, tamén os píxeles das esquinas, de 1 × 1, así que todo se corta ao recorte do lenzo, coma calquera debuxo: unha pastilla que a franxa da barra corta, ou da que o punteiro só fai debuxar a súa columna, debuxa só o que cae dentro.
- **Canto custa.** Unha raíz cadrada por píxel dunha esquina, e ata catro píxeles con cada unha: cun radio de 6, 36 raíces e ata 144 píxeles por pastilla; o resto son filas enteiras de `fill`. Coma di o comentario, unha esquina son uns poucos píxeles: o radio, como moito a metade dun lado, cabe nun `i32`, e enteiro nun `f32`. O [ADR 0045](../adr/0045-a-visualizacion-dos-grupos.md) descarta Direct2D para iso: meiga debuxa por CPU ([ADR 0002](../adr/0002-windows-e-renderizado-cpu.md)), e unhas poucas ducias de píxeles por esquina non o precisan.

### `draw_coverage`

```rust
pub fn draw_coverage(&mut self, at: Point, coverage: &[u8], width: usize, ink: Rect, shades: &Shades) {
    let rows = coverage.len().checked_div(width).unwrap_or(0);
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
        let target = y as usize * self.stride;
        let row = &coverage[source + from..source + to];
        let pixels = &mut self.pixels[target + area.left as usize..target + area.right as usize];
        for (pixel, &c) in pixels.iter_mut().zip(row) {
            if c != 0 {
                *pixel = shades.get(c);
            }
        }
    }
}
```

Debuxa a **tinta dun glifo**: os píxeles con cobertura dunha cela cuxa esquina superior esquerda está en `at`.

- `coverage` ten filas de `width` bytes, e só se debuxa o rectángulo `ink`, a parte con tinta, que garda a caché ([`GlyphCache`](#glyphcache)). Un glifo sen tinta, como o dun espazo, non debuxa nada.
- Primeiro compróbase que `ink` está dentro da cobertura; se non o está, non se debuxa nada, en vez de ler fóra dela. `checked_div` dá `None` se o ancho é 0.
- `ink.offset(at)` move o rectángulo á posición da cela, e recórtase ao `clip`. Como a zona que queda está dentro dos dous, as restas non son negativas, e os índices están dentro da cobertura e dos píxeles.
- **Os píxeles sen cobertura non se tocan**: teñen que ser xa o fondo da táboa, que [`Font::draw`](#font-e-blending) pinta antes. Os demais toman o seu ton da táboa: un acceso a memoria por píxel, sen ningunha conta.
- O bucle interno percorre dúas porcións da mesma lonxitude con `zip`: Rust comproba os límites ao crealas, unha vez por fila, e non en cada píxel.

### `Blending` e `Shades`

```rust
pub struct Blending {
    pub gamma: f32,
    pub contrast: f32,
}

pub struct Shades {
    pixels: [u32; 256],
}
```

- **`Blending`**: como se mestura o texto co fondo, co gamma e o contraste que se explican en [Tecnoloxías › Mesturar o texto co fondo](../tecnoloxias.md#30-mesturar-o-texto-co-fondo-gamma-e-contraste). Os valores de meiga son a constante [`BLENDING`](#font-e-blending).
- **`Shades`**: os 256 tons entre o fondo e a cor do texto, un por cada cobertura, como píxeles xa listos para o *framebuffer*. `get(coverage)` dá o dunha cobertura: un acceso a un *array* de 256 cun índice de 8 bits, que nunca sae del.

```rust
pub fn new(text: Rgb, background: Rgb, blending: Blending) -> Self {
    let gamma = if blending.gamma.is_finite() && blending.gamma > 0.0 { blending.gamma } else { 1.0 };
    let contrast = if blending.contrast.is_finite() {
        let lightness =
            (0.30 * f32::from(text.r) + 0.59 * f32::from(text.g) + 0.11 * f32::from(text.b)) / 255.0;
        blending.contrast.max(0.0) * (1.0 - lightness)
    } else {
        0.0
    };
    let light = |value: u8| (f32::from(value) / 255.0).powf(gamma);
    let channels = [
        (light(text.r), light(background.r)),
        (light(text.g), light(background.g)),
        (light(text.b), light(background.b)),
    ];
    let mut pixels = [0; 256];
    for (coverage, shade) in pixels.iter_mut().enumerate() {
        let a = coverage as f32 / 255.0;
        let a = a * (contrast + 1.0) / (a * contrast + 1.0);
        let [r, g, b] = channels.map(|(text, background)| {
            ((background + (text - background) * a).powf(1.0 / gamma) * 255.0).round() as u8
        });
        *shade = pixel(Rgb::new(r, g, b));
    }
    pixels[0] = pixel(background);
    pixels[255] = pixel(text);
    Self { pixels }
}
```

1. Os valores sen sentido (un gamma negativo, 0 ou `NaN`, ou un contraste `NaN`) mestúranse como lineais, en vez de dar cores estrañas. Un contraste negativo vale 0.
2. O contraste redúcese coa luminosidade da cor do texto: enteiro para o negro e nada para o branco.
3. `light` pasa cada canle das dúas cores ao espazo do gamma, unha soa vez.
4. Para cada cobertura, de 0 a 255, refórzaa co contraste, mestura as canles e volta ao espazo dos píxeles. `channels.map` aplica a mesma conta ás tres canles. O resultado está entre 0 e 1, así que `as u8` nin satura nin dá a volta.
5. Os dous extremos son exactamente as dúas cores, sen erros de redondeo: un píxel sen cobertura é o fondo, e un cuberto enteiro, o texto.

Calcular a táboa leva 768 potencias. Faise unha vez por par de cores, e [`Font`](#font-e-blending) garda as dos últimos 64 pares.

### Probas

| Proba | Que comproba |
|---|---|
| `pixels_are_red_green_blue_from_the_high_byte` | A orde das canles: `pixel` dá `0x00RRGGBB`. |
| `rows_must_fit_in_the_memory` | `Canvas::new` acepta as filas que caben, tamén cun `stride` maior có ancho, e rexeita as que non. |
| `fill_is_cut_to_the_canvas_and_respects_the_stride` | Un rectángulo que sae polos lados enche só a parte de dentro, e os píxeles que sobran ao final de cada fila non se tocan. |
| `clipped_canvases_only_draw_inside_the_clip` | Un lenzo recortado, e outro recortado sobre el, só pintan os píxeles da intersección. |
| `regions_draw_from_their_own_corner_and_keep_the_clip` | Desde a subfase 2.3. Nun lenzo de 5 × 5, cun `stride` de 6 e recortado ás catro primeiras filas, a rexión das columnas 1 a 3 desde a fila 2 ata máis aló do final mide 3 × 3, e o seu recorte son as dúas filas que deixa o do lenzo, (0, 0, 3, 2). Enchela enteira, desde fóra dela, pinta só eses seis píxeles, desde a súa esquina: (0, 0) na rexión é (1, 2) no lenzo. A terceira fila da rexión, fóra do recorte, e os píxeles de arredor quedan como estaban, e fóra da rexión `get` non dá nada. Unha rexión fóra do lenzo mide 0 × 0, e non pinta nada. |
| `outline_draws_only_the_border` | `outline` pinta os 12 píxeles do bordo dun cadrado de 4 × 4, e nada dentro nin fóra. |
| `an_empty_canvas_draws_nothing` | O lenzo baleiro non pinta nada. |
| `rounded_corners_mix_the_colour_with_the_background_on_their_edge` | Desde a subfase 6.2. Un rectángulo branco de 10 × 8, desde a columna 6, coas esquinas de radio 3, sobre negro, nun lenzo de 16 × 8: compara cada píxel do lenzo co que ten que ter, calculado a man. O círculo de radio 3 deixa fóra o píxel da punta de cada esquina, e cobre 0,58 e 0,95 dos dous seguintes, polos seus dous lados: os grises 149 e 242 de 255 (`grey`, o branco sobre o negro con esa parte del). Os outros píxeles do rectángulo son brancos, tamén os dos lados entre as esquinas, e fóra del non se pinta nada. Así desde `717ed48`: ata entón, a proba usaba un rectángulo de 10 × 6, desde a esquina do lenzo, tan alto coma dous radios, e miraba uns poucos píxeles, e `cargo mutants` atopou que pasaba coa franxa da dereita, entre as esquinas, fóra do seu sitio ou baleira. |
| `rounded_corners_fit_in_the_rectangle_and_its_clip` | Desde a 6.2. Un radio máis grande ca a metade do lado máis curto é esa metade: 2, nun cadrado de 4 cun radio de 10, que deixa a punta de cada esquina en 97, a seguinte en 234 e o resto branco, sen ningún píxel como estaba; e tamén nos rectángulos de 4 × 8 e de 8 × 4, onde o lado máis curto é o ancho ou o alto, e un radio de 4 deixaría as esquinas como estaban: desde `717ed48`, porque `cargo mutants` atopou que, só con cadrados, a proba pasaba co radio cortado polo dobre dun lado, e non pola metade. Cun lado impar, 5 cun radio de 2, a columna e a fila do medio quedan enteiras. Sen radio, enche o rectángulo enteiro. E o recorte corta tamén as esquinas: un rectángulo de 10 × 6 cun radio de 3, recortado ás dúas primeiras columnas, só pinta nelas 10 píxeles, os 12 menos as dúas puntas das esquinas, e a esquina da dereita, fóra do recorte, queda como estaba. |
| `shades_go_from_the_background_to_the_text` | Os extremos da táboa son as dúas cores e, cunha mestura lineal, a cobertura 51 (o 20 %) dá o 20 % do camiño entre o azul e o branco: `(51, 51, 255)`. |
| `gamma_lightens_the_edges_and_contrast_darkens_those_of_dark_text` | Cun gamma de 2, o ton do medio é máis claro ca na mestura lineal, tanto no texto branco sobre negro coma no negro sobre branco. O contraste non cambia o texto branco e escurece o negro. Os valores sen sentido mestúranse como lineais. |
| `coverage_paints_only_the_pixels_with_ink_inside_the_clip` | Unha cela de 3 × 2 con tres píxeles con cobertura: só eses cambian, co seu ton. Debuxada outra vez, recortada polo `clip` e polo bordo do lenzo, só cambia a parte de dentro. |
| `coverage_outside_its_rows_draws_nothing` | Un rectángulo de tinta que sae da cobertura, ou unha cobertura de ancho 0, non debuxan nada. |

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

O *framebuffer* e a súa presentación na xanela. Xunto con `dwrite.rs`, é o único arquivo de `meiga-render` con `unsafe`. Os fragmentos son extractos, sen os comentarios `// SAFETY:`.

### `Fit` e `Surface`

```rust
pub enum Fit {
    Exact,
    Room,
}

pub struct Surface {
    dib: Dib,
    size: Size,
}
```

- `Surface` é o *framebuffer*: os píxeles nunha [*DIB section*](#dib) e o tamaño en uso, que é o da xanela.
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
    self.size = size;
    Ok(target.is_some())
}
```

- `target` é a memoria nova que hai que reservar, ou `None` se a actual vale. As ramas con `if` son **gardas**: a rama só se escolle se, ademais do patrón, se cumpre a condición.
- Con `Room`, a memoria nova nunca é máis pequena cá anterior en ningunha dirección (`max`): se a xanela medra en ancho e encolle en alto, non se perde o alto que xa había.
- Asignar `self.dib = Dib::new(target)?` destrúe a *DIB section* anterior (o seu `Drop`) despois de crear a nova. Se a nova non se pode crear, `?` devolve o erro e a anterior segue intacta.
- Devolve `true` se a memoria é nova: entón os píxeles perdéronse, e hai que debuxar todo de novo.

```rust
pub fn canvas(&mut self) -> Canvas<'_> {
    let stride = self.dib.capacity.width as usize;
    let len = stride * self.dib.capacity.height as usize;
    let pixels = unsafe { slice::from_raw_parts_mut(self.dib.bits.as_ptr(), len) };
    Canvas::new(pixels, self.size, stride).unwrap_or_else(Canvas::empty)
}
```

O lenzo sobre os píxeles en uso.

- `slice::from_raw_parts_mut` crea unha porción de Rust a partir dun punteiro e dunha lonxitude: os píxeles da *DIB section*. É `unsafe` porque o compilador non pode saber se a memoria é válida. O comentario `// SAFETY:` do código explica por que o é: os píxeles existen mentres exista `self.dib`, e `&mut self` impide que outro código Rust os use mentres vive o lenzo. Tampouco os usa GDI: as únicas funcións que os len son as copias de `copy`, que rematan antes de voltar.
- O ancho da memoria é o `stride` do lenzo; o tamaño en uso pode ser menor.
- `unwrap_or_else(Canvas::empty)`: se o lenzo non se puidese crear, que non pasa porque o tamaño en uso sempre cabe na memoria, debuxaríase nun lenzo baleiro en vez de parar.

```rust
pub fn present(&self, window: HWND, rects: &[Rect]) -> Result<(), Error> {
    if rects.is_empty() {
        return Ok(());
    }
    let target = WindowDc::get(window)?;
    self.copy(target.0, rects)
}

pub fn paint(&self, dc: HDC, rect: Rect) -> Result<(), Error> {
    self.copy(dc, &[rect])
}
```

As dúas formas de levar os píxeles á xanela:

- **`present`**: cando meiga decide debuxar un fotograma, copia os rectángulos que cambiaron. Pide o contexto de dispositivo da xanela con `GetDC` (dentro de [`WindowDc`](#windowdc-e-brush)).
- **`paint`**: cando Windows pide pintar (`WM_PAINT`), copia o rectángulo que pide no contexto que deu `BeginPaint`.

```rust
fn copy(&self, target: HDC, rects: &[Rect]) -> Result<(), Error> {
    let bounds = Rect::from_size(self.size);
    let mut result = Ok(());
    for rect in rects {
        let area = rect.intersection(bounds);
        if area.is_empty() {
            continue;
        }
        let (width, height) = (area.width() as i32, area.height() as i32);
        let copied = unsafe {
            BitBlt(target, area.left, area.top, width, height, self.dib.dc, area.left, area.top, SRCCOPY)
        };
        if copied == 0 && result.is_ok() {
            result = Err(Error::last("BitBlt"));
        }
    }
    unsafe { GdiFlush() };
    result
}
```

- Cada rectángulo recórtase ao tamaño en uso, e cópiase ao mesmo sitio da xanela con **`BitBlt`** (*bit block transfer*): desde o contexto da *DIB section* ata o de destino, píxel a píxel (`SRCCOPY`).
- Se unha copia falla, gárdase o primeiro erro e cópianse as demais igual.
- **`GdiFlush`.** GDI pode agrupar as operacións e facelas máis tarde. As copias len os píxeles, que o lenzo pode cambiar en canto `copy` volta: `GdiFlush` espera a que rematen todas. É o que fai seguro o `unsafe` de `canvas`.

```rust
pub fn mark(&self, window: HWND, rects: &[Rect], color: Rgb, thickness: u32) -> Result<(), Error> { … }
```

Debuxa directamente na xanela, e non no *framebuffer*, o bordo de cada rectángulo, cunha brocha (`FillRect` para cada lado). Son as **marcas**, que se activan coa opción `--marks` de meiga (ata a subfase 1.6, coa tecla P): deixan ver que zonas presentou o último fotograma. Como non están no *framebuffer*, presentar de novo eses rectángulos bórraas.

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
struct WindowDc(HDC, HWND);

impl WindowDc {
    fn get(window: HWND) -> Result<Self, Error> { … GetDC(window) … }
}

impl Drop for WindowDc {
    fn drop(&mut self) {
        unsafe { ReleaseDC(self.1, self.0) };
    }
}

struct Brush(HGDIOBJ);
```

Dous ***guards*** (gardas): tipos pequenos que posúen un recurso de Windows e o liberan no seu `Drop`. Así non se pode esquecer liberalo, nin sequera se a función remata antes por un erro.

- `WindowDc`: o contexto de dispositivo da xanela, que `GetDC` presta e `ReleaseDC` devolve.
- `Brush`: unha brocha dunha cor sólida, para as marcas, que `CreateSolidBrush` crea e `DeleteObject` borra.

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

Estas probas usan GDI de verdade, pero sen ningunha xanela: só *bitmaps* en memoria.

| Proba | Que comproba |
|---|---|
| `resize_with_room_keeps_the_memory_while_it_fits` | Con `Room`, a memoria medra un cuarto (de 420 × 300 a 525 × 375) e mantense mentres o tamaño cabe; con `Exact`, axústase ao tamaño. |
| `an_empty_size_still_has_memory` | Un tamaño de 0 × 0 ten 1 × 1 de memoria e un lenzo baleiro. |
| `the_canvas_draws_in_the_memory_that_gdi_copies` | O que debuxa o lenzo é o que copia `BitBlt`: pinta un rectángulo nun *framebuffer* e cópiao noutro, que o ten nos mesmos píxeles. Só se copia a parte do tamaño en uso. |
| `colorref_stores_blue_green_red` | A orde das canles de `COLORREF`. Trocar o vermello e o azul é un erro habitual que só se notaría nunha cor rara. |

## `crates/meiga-render/src/dwrite.rs`

As fontes con DirectWrite: a fonte das celas, normal, negra ou cursiva; o tamaño dunha cela, onde van o subliñado e o riscado e a cobertura de cada glifo. Xunto con `gdi.rs`, é o único arquivo do crate con `unsafe`: os métodos COM precísano, aínda que o crate `windows` comprobe os `HRESULT` e leve a conta das referencias ([Tecnoloxías › COM e o crate `windows`](../tecnoloxias.md#28-com-e-o-crate-windows)). Os fragmentos son extractos, sen os comentarios `// SAFETY:` nin algúns `map_err`.

### `FontSystem`

```rust
#[derive(Clone)]
pub struct FontSystem {
    factory: IDWriteFactory2,
    collection: IDWriteFontCollection,
    fallback: IDWriteFontFallback,
    locale: Rc<[u16]>,
}
```

DirectWrite e as fontes do sistema, que comparten todas as fontes ([`Typeface`](#typeface)). Créase unha vez, porque ler a lista das fontes instaladas leva uns milisegundos.

- `factory`: a factoría compartida de DirectWrite, a do proceso, coas súas cachés (`DWRITE_FACTORY_TYPE_SHARED`). `IDWriteFactory2`, de Windows 8.1, é a que ten o *fallback* do sistema e o antialiasing en grises en `CreateGlyphRunAnalysis`.
- `collection`: as fontes instaladas.
- `fallback`: o *fallback* do sistema, que di que fonte instalada ten un carácter que lle falta á das celas.
- `locale`: a configuración rexional do usuario, como `gl-ES`, en UTF-16 e co nulo final. O *fallback* úsaa para escoller entre fontes: os ideogramas CJK debúxanse distinto en chinés e en xaponés. `Rc<[u16]>` é un texto compartido: as copias do `FontSystem` non o copian, só suman 1 ao seu contador.
- `#[derive(Clone)]`: clonalo fai `AddRef` nos tres obxectos COM. Cada `Typeface` garda a súa copia.

```rust
pub fn new() -> Result<Self, Error> {
    let factory: IDWriteFactory2 = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }
        .map_err(|error| Error::com("DWriteCreateFactory", error))?;
    let mut collection = None;
    unsafe { factory.GetSystemFontCollection(&mut collection, false) }
        .map_err(|error| Error::com("IDWriteFactory::GetSystemFontCollection", error))?;
    let collection = collection.ok_or_else(|| {
        Error::com("IDWriteFactory::GetSystemFontCollection", windows_core::Error::from_hresult(E_FAIL))
    })?;
    let fallback = unsafe { factory.GetSystemFontFallback() }
        .map_err(|error| Error::com("IDWriteFactory2::GetSystemFontFallback", error))?;
    Ok(Self { factory, collection, fallback, locale: user_locale() })
}
```

- `DWriteCreateFactory` é xenérica no tipo da interface que devolve: `let factory: IDWriteFactory2` fai que pida esa versión.
- `GetSystemFontCollection` devolve a colección nun parámetro de saída, un `Option`. `false`: non mira se se instalaron fontes mentres corre o programa. Se a colección voltase baleira sen ningún erro, que non debería pasar, o erro é `E_FAIL`.
- Cada erro leva o nome do método, para saber cal fallou.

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

Unha fonte para as celas dunha grella, a un tamaño, a un DPI e nun estilo (normal, negra, cursiva ou negra cursiva): o tamaño da cela, onde está a liña base, onde van o subliñado e o riscado e a cobertura dos seus glifos.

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
- **As mesmas celas.** A cela, a liña base, o em e as liñas cópianse da fonte normal, desde a que se crea, en vez de calculalos coas métricas da nova. Así os catro estilos encaixan na mesma grella: o texto normal e o negro dunha liña apóianse na mesma liña base, e o subliñado non cambia de altura nin de grosor entre eles. Se a negra dunha familia avanzase outro ancho, `rasterize` centraría os seus glifos na cela, coma os do *fallback*. A cursiva inclínase cara á dereita, e o que saia da cela córtase, coma en calquera glifo ([ADR 0010](../adr/0010-texto-con-directwrite.md)).
- `self.system.clone()` só fai `AddRef` nos obxectos COM e suma 1 ao contador da configuración rexional, e a textura empeza baleira: cada fonte ten a súa.
- Se `find` non dá nada, o erro é o de `no_font`, coa familia. Quen chama decide que facer: [`Font`](#font-e-blending) debuxa ese estilo coa fonte normal.

```rust
pub fn rasterize(&mut self, c: char, columns: u32, coverage: &mut [u8]) -> Result<(), Error> {
    let width = self.cell.width.saturating_mul(columns);
    let size = Size::new(width, self.cell.height);
    if coverage.len() < size.area() as usize {
        return Ok(());
    }
    let (face, glyph, em) = self.face_for(c);
    let left = advance(&face, glyph, em)
        .map(|advance| ((width as f32 - advance) / 2.0).round())
        .unwrap_or(0.0);
    let (mode, grid_fit) = rendering();
    let no_advance = 0.0_f32;
    let run = DWRITE_GLYPH_RUN {
        fontFace: ManuallyDrop::new(Some(face)),
        fontEmSize: em,
        glyphCount: 1,
        glyphIndices: &glyph,
        glyphAdvances: &no_advance,
        glyphOffsets: ptr::null(),
        isSideways: BOOL(0),
        bidiLevel: 0,
    };
    let analysis = unsafe {
        self.system.factory.CreateGlyphRunAnalysis(
            &run,
            None,
            mode,
            DWRITE_MEASURING_MODE_NATURAL,
            grid_fit,
            DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE,
            left,
            self.baseline,
        )
    };
    drop(ManuallyDrop::into_inner(run.fontFace));
    let analysis = analysis.map_err(…)?;
    …
}
```

**Rasteriza o carácter `c`** nunha caixa de `columns` celas, 1 ou 2, e escribe a súa cobertura en `coverage`: filas do ancho da caixa, tantas coma o alto dunha cela, que teñen que chegar a cero.

1. **O glifo.** `face_for` dá a cara, o glifo e o tamaño do em: os da fonte das celas, os da fonte que escolle o *fallback* ou o glifo 0, o dos caracteres que faltan.
2. **Centrado.** Se o glifo avanza un ancho distinto do da caixa, por exemplo un ideograma dunha fonte con outras proporcións, móvese á metade da diferenza.
3. **O *glyph run*:** un só glifo, sen avance (`no_advance`) nin desprazamento. A estrutura garda a cara nun `ManuallyDrop` ([Tecnoloxías › COM](../tecnoloxias.md#28-com-e-o-crate-windows)): `ManuallyDrop::new(Some(face))` dálle a referencia, e `drop(ManuallyDrop::into_inner(…))` libéraa despois da chamada, falle ou non. Os punteiros a `glyph` e a `no_advance` valen durante a chamada, porque son variábeis locais que viven ata o final da función.
4. **A análise:** `CreateGlyphRunAnalysis`, coas opcións de [Tecnoloxías › DirectWrite](../tecnoloxias.md#27-directwrite-fontes-e-glifos), e sen transformación (`None`), porque o tamaño do em xa está en píxeles. A orixe da liña base é (`left`, `baseline`), dentro da caixa.

```rust
    let bounds = unsafe { analysis.GetAlphaTextureBounds(DWRITE_TEXTURE_ALIASED_1x1) }.map_err(…)?;
    let bounds = Rect::new(bounds.left, bounds.top, bounds.right, bounds.bottom);
    let visible = bounds.intersection(Rect::from_size(size));
    if visible.is_empty() {
        return Ok(());
    }
    self.texture.clear();
    self.texture.resize(bounds.area() as usize, 0);
    …
    unsafe { analysis.CreateAlphaTexture(DWRITE_TEXTURE_ALIASED_1x1, &texture_bounds, &mut self.texture) }
        .map_err(…)?;
    let texture_width = bounds.width() as usize;
    let (from, to) = ((visible.left - bounds.left) as usize, (visible.right - bounds.left) as usize);
    for y in visible.top..visible.bottom {
        let source = (y - bounds.top) as usize * texture_width;
        let target = y as usize * width as usize + visible.left as usize;
        coverage[target..target + (to - from)].copy_from_slice(&self.texture[source + from..source + to]);
    }
    Ok(())
```

5. **A textura.** `GetAlphaTextureBounds` di que rectángulo ocupa a cobertura, en coordenadas da caixa. Pode saír dela: o bloque `█` sobe e baixa un pouco máis ca a cela. Só se copia a parte de dentro (`visible`). Se non hai ningunha, como nun espazo, a caixa queda a cero.
6. `CreateAlphaTexture` escribe a cobertura dese rectángulo enteiro no búfer reutilizado, que ten exactamente o tamaño que pide: un byte por cada píxel do rectángulo.
7. **A copia.** Fila a fila, a parte visíbel pasa da textura á caixa. As dúas porcións teñen a mesma lonxitude, `to - from`, e `copy_from_slice` cópiaas dunha vez.

- Se a caixa non cabe en `coverage`, non fai nada: a cela queda baleira, en vez de escribir fóra.
- Os erros de DirectWrite devólvense, e quen chama decide que facer: [`Font`](#font-e-blending) deixa a cela co fondo.

```rust
fn face_for(&self, c: char) -> (IDWriteFontFace, u16, f32) {
    if let Some(glyph) = glyph_index(&self.face, c) {
        return (self.face.clone(), glyph, self.em);
    }
    self.fallback(c).unwrap_or_else(|| (self.face.clone(), 0, self.em))
}
```

A cara, o glifo e o tamaño do em con que debuxar `c`: os da fonte das celas, se o ten; se non, os do *fallback*; e se ningunha fonte o ten, o glifo 0 da fonte das celas, o dos caracteres que faltan. `clone()` fai `AddRef`.

```rust
fn fallback(&self, c: char) -> Option<(IDWriteFontFace, u16, f32)> {
    let mut units = [0; 2];
    let text = c.encode_utf16(&mut units);
    let len = text.len() as u32;
    let source: IDWriteTextAnalysisSource = OneChar { text: units, len, locale: self.system.locale.to_vec() }.into();
    let (mut mapped_len, mut font, mut scale) = (0, None, 1.0);
    unsafe {
        self.system.fallback.MapCharacters(
            &source,
            0,
            len,
            &self.system.collection,
            &self.family_name,
            self.weight,
            self.style,
            DWRITE_FONT_STRETCH_NORMAL,
            &mut mapped_len,
            &mut font,
            &mut scale,
        )
    }
    .ok()?;
    let face = unsafe { font?.CreateFontFace() }.ok()?;
    let glyph = glyph_index(&face, c)?;
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    Some((face, glyph, self.em * scale))
}
```

**O *fallback***: a fonte que escolle o sistema para `c`, se algunha o ten.

- O carácter pásase a UTF-16, a codificación de Windows: unha unidade, ou dúas (un par subrogado) para os que están fóra do plano básico, como os emoji.
- `OneChar { … }.into()` crea o obxecto COM: `#[implement]` xera a conversión da estrutura de Rust á súa interface, nun bloque de memoria con conta de referencias.
- `MapCharacters` recibe o texto, a colección onde buscar, a familia preferida e o peso, o estilo e o ancho desexados. Devolve cantos caracteres cobre a fonte escollida (`mapped_len`), a fonte (`font`, ou `None` se ningunha os ten) e unha escala (`scale`) para igualar o tamaño aparente das dúas fontes.
- **O peso e o estilo son os da fonte** (`self.weight` e `self.style`), desde a subfase 1.6; antes eran sempre os normais. Así, nunha fila en negra ou en cursiva, o *fallback* busca para o carácter que falta a fonte máis parecida a ese peso e a ese estilo, e o carácter non destaca entre os demais.
- `.ok()?` converte cada erro en `None`: se o *fallback* falla, debúxase o glifo dos caracteres que faltan.
- A escala só se aplica se é un número positivo.
- Cada carácter que lle falta á fonte pasa por eiquí unha vez por tamaño e estilo de fonte, a primeira vez que se debuxa: despois, o seu glifo xa está na caché.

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
- **`meiga-render` só di onde van.** Debúxaas a vista do terminal, da cor do texto, enchendo rectángulos con [`fill`](#canvas): o subliñado simple, o dobre, o ondulado, o de puntos e o de trazos saen todos da liña do subliñado ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs), [Tecnoloxías › A paleta e os estilos](../tecnoloxias.md#37-a-paleta-e-os-estilos-das-celas)). Que liñas leva cada cela é un atributo das celas do terminal, que este crate non coñece.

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
| `font_metrics(face)` | As métricas da fonte (`GetMetrics`). |
| `glyph_index(face, c)` | O glifo de `c` na cara, ou `None` se a cara non o ten: o glifo 0. |
| `advance(face, glyph, em)` | Canto avanza un glifo, en píxeles. `GetDesignGlyphMetrics` dáo en unidades de deseño. |

### `OneChar`: o texto para o *fallback*

```rust
#[implement(IDWriteTextAnalysisSource)]
struct OneChar {
    text: [u16; 2],
    len: u32,
    locale: Vec<u16>,
}

impl IDWriteTextAnalysisSource_Impl for OneChar_Impl {
    fn GetTextAtPosition(&self, position: u32, text: *mut *mut u16, len: *mut u32) -> windows_core::Result<()> {
        let rest = self.len.saturating_sub(position);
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

O texto dun carácter, que o *fallback* le a través da interface COM `IDWriteTextAnalysisSource`. `#[implement]` xera o tipo `OneChar_Impl`, que envolve a estrutura coa conta de referencias, e o programa escribe os cinco métodos da interface:

| Método | Que responde |
|---|---|
| `GetTextAtPosition` | O texto desde `position` ata o final: un punteiro e a súa lonxitude. Ao final, un punteiro nulo e 0. |
| `GetTextBeforePosition` | O texto antes de `position`, desde o principio. |
| `GetParagraphReadingDirection` | De esquerda a dereita. |
| `GetLocaleName` | A configuración rexional, co seu nulo, para todo o texto desde `position`. |
| `GetNumberSubstitution` | Ningunha substitución: os díxitos debúxanse como son. |

- **Os punteiros.** DirectWrite recibe punteiros ao texto e á configuración rexional, que son parte do obxecto. Valen mentres o obxecto exista, e DirectWrite tenno, coa súa conta de referencias, mentres le o texto. Só os le: a ligazón de Rust declara o punteiro como `*mut` porque así traduce o `WCHAR const**` de C, e `cast_mut()` faino explícito.
- `saturating_sub`: se DirectWrite pedise unha posición despois do final, a lonxitude sería 0, en vez de desbordar.
- `GetNumberSubstitution` recibe un `OutRef`, a forma do crate `windows` de escribir unha interface nun parámetro de saída, e `write(None)` escribe un punteiro nulo.

### Probas

Usan as fontes instaladas de verdade, pero sen ningunha xanela: Cascadia Mono ou, se non está, Consolas.

| Proba | Que comproba |
|---|---|
| `the_cell_grows_with_the_dpi` | A 96, 120 e 144 DPI, a cela medra en alto, e en ancho medra ou queda igual. Sempre é máis alta ca ancha. |
| `a_missing_font_is_an_error` | Unha familia que non existe dá o erro `None of these fonts is installed: …`, e a fonte atopada é unha das pedidas. |
| `letters_have_grayscale_ink_inside_their_cell` | A `M` ten píxeles con cobertura 255 e outros intermedios (o antialiasing en grises), e tinta en polo menos a metade das columnas da cela; a `\|`, como moito en tres; e o espazo, en ningunha. |
| `descenders_go_below_the_baseline_and_stay_in_the_cell` | A 144 DPI, a `x` non baixa da liña base, e a `g` baixa máis dun píxel por debaixo dela, sen saír da cela. |
| `wide_characters_fill_both_cells_with_the_fallback_font` | A fonte das celas non ten `中`, e o carácter ten tinta nas dúas celas: o ideograma da fonte que escolle o *fallback* ou, nun Windows sen fontes CJK, o glifo dos caracteres que faltan, centrado. |
| `a_character_that_no_font_has_draws_the_missing_glyph` | U+FDD0, un «non carácter» que ningunha fonte ten, debuxa o glifo dos caracteres que faltan. |
| `bold_and_italic_change_the_glyphs_but_not_the_cells` | A 144 DPI, a negra e a cursiva teñen a mesma cela ca a normal, e a negra, as mesmas liñas. A tinta da `M` negra, a suma da súa cobertura, é máis dun 10 % maior ca a da normal. E a cursiva inclínase: o centro da tinta da `I` normal está na mesma columna, a menos dun píxel, na primeira fila con tinta e na última, e o da `I` cursiva está máis dun píxel máis á dereita na primeira ca na última. Usa a `I` porque a `\|` de Cascadia Mono non se inclina na cursiva. |
| `the_underline_goes_below_the_baseline_and_the_strikeout_above` | A 96, 120 e 144 DPI, as dúas liñas teñen polo menos un píxel de grosor; o subliñado está enteiro debaixo da liña base e dentro da cela, e o riscado, enteiro por riba da liña base, sen empezar na primeira fila da cela. |

## `crates/meiga-render/src/glyphs.rs`

A caché de glifos: a cobertura de cada glifo, rasterizada unha vez, en *slots* do tamaño dunha cela ([ADR 0010](../adr/0010-texto-con-directwrite.md)). Desde a subfase 1.6, a mesma caché garda os glifos de todos os estilos, co estilo na clave de cada un.

### `GlyphCache`

```rust
pub const CAPACITY: usize = 4096;

pub struct Glyph<'a> {
    pub coverage: &'a [u8],
    pub ink: Rect,
}

pub struct SlotId(u32);

pub struct GlyphCache {
    cell: Size,
    slot_len: usize,
    coverage: Vec<u8>,
    slots: Vec<Slot>,
    index: HashMap<u32, u32, BuildHasherDefault<KeyHasher>>,
    capacity: usize,
    hand: usize,
}

struct Slot {
    key: u32,
    ink: Rect,
    used: bool,
}
```

| Campo | Que garda |
|---|---|
| `cell` e `slot_len` | O tamaño dunha cela e os bytes dun *slot*: un por píxel. |
| `coverage` | A cobertura de todos os *slots*, un tras outro, nun só bloque de memoria. |
| `slots` | De cada *slot*: a clave do glifo que ten, o rectángulo con tinta e a marca do reloxo. |
| `index` | O *slot* de cada glifo, pola súa clave. |
| `capacity` | Cantos *slots* pode ter como moito: `CAPACITY`, salvo nas probas, e polo menos 2, as dúas metades dun carácter ancho. |
| `hand` | A agulla do reloxo: o seguinte *slot* que mira cando a caché está chea. |

- **`Glyph`** é o que se debuxa dun glifo: a cobertura do seu *slot* e o seu rectángulo con tinta.
- **`SlotId`** é o número dun *slot*. Vale ata a seguinte inserción, que pode darlle o *slot* a outro glifo: por iso [`Font`](#font-e-blending) o usa no momento.
- **A memoria** medra con cada glifo novo, ata `CAPACITY` *slots*: con celas de 14 × 28 píxeles (150 %), 1,6 MB como moito. Unha pantalla dun terminal usa uns poucos centos de glifos distintos, moitos menos ca celas.

```rust
pub fn find(&mut self, glyph: CellChar, style: u8) -> Option<SlotId> {
    let slot = *self.index.get(&key(glyph, style))?;
    self.slots[slot as usize].used = true;
    Some(SlotId(slot))
}
```

**Buscar** un glifo nun estilo é unha consulta na táboa *hash* e marcar o seu *slot* como usado. É o que se fai, en cada fotograma, en cada cela con texto que cambiou.

- **O estilo** é un número de 0 a 3, que escolle [`Font`](#font-e-blending): 0 é o normal. A caché non sabe que é a negra nin a cursiva, só que un carácter en dous estilos son dous glifos. Así, `glyphs.rs` non depende de `text.rs`, e as probas usan números.

```rust
pub fn insert(&mut self, glyph: CellChar, style: u8, rasterize: impl FnOnce(&mut [u8])) -> SlotId {
    let key = key(glyph, style);
    let slot = match self.index.get(&key) {
        Some(&slot) => slot as usize,
        None => self.free_slot(),
    };
    let coverage = &mut self.coverage[slot * self.slot_len..][..self.slot_len];
    coverage.fill(0);
    rasterize(coverage);
    self.slots[slot] = Slot { key, ink: ink(coverage, self.cell.width as usize), used: true };
    self.index.insert(key, slot as u32);
    SlotId(slot as u32)
}
```

**Engadir** un glifo nun estilo:

1. Se xa estaba, reutiliza o seu *slot*; se non, colle un libre (`free_slot`).
2. Pon o *slot* a cero e pásallo a `rasterize`, unha *closure* que escribe a cobertura. Así, a caché non sabe nada de DirectWrite, e as probas usan *closures* que pintan un píxel. `[slot * self.slot_len..][..self.slot_len]` é a porción do *slot*: desde o seu comezo, `slot_len` bytes.
3. Calcula o rectángulo con tinta (`ink`): o máis pequeno que contén todos os píxeles con cobertura. O dun glifo sen tinta está baleiro, e non se debuxa nada.
4. Garda a clave no índice.

```rust
fn free_slot(&mut self) -> usize {
    if self.slots.len() < self.capacity {
        self.slots.push(Slot { key: 0, ink: Rect::EMPTY, used: false });
        self.coverage.resize(self.coverage.len() + self.slot_len, 0);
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

- Mentres hai sitio, un *slot* novo ao final. `Vec` reserva a memoria en bloques cada vez máis grandes, así que medrar custa pouco de media.
- Coa caché chea, o **algoritmo do reloxo** (*clock*): a agulla percorre os *slots* en círculo. Se un ten a marca de usado, quítalla e segue: é a súa «segunda oportunidade». `mem::take` le a marca e deixa `false` no seu sitio. O primeiro *slot* sen marca é o elixido, e o seu glifo sae do índice.
- Remata como moito en dúas voltas, porque a primeira quita todas as marcas.
- É o algoritmo clásico de substitución de páxinas da memoria virtual: unha aproximación barata a substituír o glifo usado hai máis tempo (LRU), sen listas que actualizar cada vez que se usa un ([Wikipedia](https://en.wikipedia.org/wiki/Page_replacement_algorithm#Clock)).

```rust
fn key(glyph: CellChar, style: u8) -> u32 {
    let (c, cell) = match glyph {
        CellChar::Blank => return 0,
        CellChar::Narrow(c) => (c, 1),
        CellChar::WideLeft(c) => (c, 2),
        CellChar::WideRight(c) => (c, 3),
    };
    u32::from(c) << 4 | u32::from(style & 3) << 2 | cell
}
```

**A clave** dun glifo: o carácter, desde o bit 4; o estilo, de 0 a 3, nos bits 2 e 3; e, nos dous bits baixos, que parte é: enteiro, a metade esquerda ou a dereita. Os caracteres chegan ata U+10FFFF, que cabe en 21 bits, así que a clave cabe en 25. Unha cela en branco nunca chega á caché.

- Desde a subfase 1.6, o carácter vai dous bits máis arriba, para deixarlle sitio ao estilo. `style & 3` deixa só os dous bits do estilo: un número maior non podería tocar os do carácter.
- `return 0` sae da función desde dentro do `match`, coa clave dunha cela en branco. As outras dan o carácter e a súa parte, que se xuntan co estilo ao final.
- **Un número, e non unha tupla.** Xuntar as tres cousas nun `u32` mantén a clave en 4 bytes, no índice e en cada *slot*, e o seu *hash* nunha soa multiplicación.

**Unha soa caché para todos os estilos.** As fontes dos catro estilos teñen a mesma cela ([`styled`](#typeface)), así que os seus glifos caben nos mesmos *slots*. Con catro cachés, o límite de memoria sería catro veces maior, e cada unha substituiría os seus glifos sen ver os das outras. Cunha, os `CAPACITY` *slots* son para todos, e cando se enche sae un glifo que non se usou ultimamente, sexa do estilo que sexa: unha pantalla con moito texto en negra garda máis glifos negros.

```rust
struct KeyHasher(u64);

impl Hasher for KeyHasher {
    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
    …
}
```

**O *hash* do índice**: unha rotación, un «ou» exclusivo e unha multiplicación, como o *Fx hash* do compilador de Rust. As claves son números pequenos que ninguén de fóra de meiga escolle, así que non precisan a protección contra colisións provocadas do *hash* estándar, SipHash, nin o seu custo. `BuildHasherDefault<KeyHasher>` dille ao `HashMap` que cree un `KeyHasher` novo, a cero, para cada clave.

### Probas

| Proba | Que comproba |
|---|---|
| `a_glyph_is_rasterized_once_and_found_after` | Un glifo que non está non se atopa. Ao engadilo, a *closure* recibe un *slot* a cero, e despois atópase, coa súa cobertura e o seu rectángulo con tinta. |
| `a_glyph_without_ink_has_an_empty_ink_box` | Un glifo sen cobertura ten o rectángulo con tinta baleiro. |
| `each_half_of_a_wide_character_has_its_slot` | As dúas metades dun carácter ancho teñen *slots* distintos, e o carácter enteiro non atopa ningunha. |
| `each_style_of_a_character_has_its_slot` | A mesma letra nos estilos 0 e 1 ocupa dous *slots*, e cada estilo atopa o seu, coa súa tinta; no estilo 3, no que non se engadiu, non se atopa. |
| `inserting_again_reuses_the_slot` | Engadir outra vez un glifo usa o mesmo *slot*. |
| `when_it_is_full_a_glyph_used_since_the_last_round_stays` | Nunha caché de 3, o cuarto glifo colle o *slot* do primeiro; e se o segundo se usa de novo, o quinto colle o do terceiro. |
| `a_reused_slot_is_cleared_first` | Un *slot* reutilizado chega a cero á *closure*, sen a cobertura do glifo anterior. |

## `crates/meiga-render/src/text.rs`

O texto en celas: os glifos dunha fonte, rasterizados a primeira vez que se debuxan, e debuxados no lenzo coas cores de cada cela. Desde a subfase 1.6, tamén en negra, en cursiva e en negra cursiva.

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

- **`FontStyle`** di como se debuxan os glifos dunha fila: en negra (`bold`), en cursiva (`italic`), as dúas cousas ou ningunha. A negra e a cursiva son os únicos estilos das celas que chegan a `meiga-render`. Os outros resólveos a vista do terminal ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs), [Tecnoloxías › A paleta e os estilos](../tecnoloxias.md#37-a-paleta-e-os-estilos-das-celas)): o inverso e o tenue son as cores que lle pasa a [`Font::draw`](#font-e-blending), o oculto son celas en branco, e as liñas do subliñado e do riscado debúxaas ela despois. Así, este crate non depende dos atributos das celas do terminal.
- Os `derive` son os mesmos ca os de [`Rgb`](meiga-core.md#cratesmeiga-coresrccolorrs), máis `Default`, que dá o estilo normal. **`REGULAR`** é ese mesmo estilo como constante, que se le mellor onde se usa: `FontStyle::REGULAR`.
- **`index`** numera os catro estilos cun bit para cada atributo: 0 a normal, 1 a negra, 2 a cursiva e 3 a negra cursiva. `as usize` converte `false` en 0 e `true` en 1, e `<< 1` leva o da cursiva ao segundo bit. O número serve para dúas cousas: menos un, é o sitio da fonte do estilo no campo `styled` de `Font`; e é o estilo dos seus glifos na [caché](#glyphcache). É privada: os outros crates só ven os dous campos.
- **`Face`** é a fonte dun estilo que non é o normal: `NotYet` mentres non se debuxou nada nese estilo, `Ready` coa fonte xa creada e `Missing` se non se puido crear. `Missing` lembra o fallo: as filas nese estilo debúxanse coa normal, sen intentalo outra vez en cada unha.

### `Font` e `BLENDING`

```rust
pub const BLENDING: Blending = Blending { gamma: 1.5, contrast: 0.5 };
const SHADES: usize = 64;

pub struct Font {
    regular: Typeface,
    styled: [Face; 3],
    glyphs: GlyphCache,
    wide: Vec<u8>,
    shades: Vec<(Rgb, Rgb, Box<Shades>)>,
    blending: Blending,
}
```

Unha fonte para as celas dunha grella, a un tamaño e a un DPI, nos catro estilos, coa súa caché de glifos. É o que usa o resto de meiga para debuxar texto.

- **`BLENDING`**: o gamma e o contraste do texto, ata que a subfase 8.3 os faga configurábeis. Con eles, unha liña de Cascadia Mono ao 150 % ten a mesma tinta ca no Windows Terminal, cunha diferenza menor do 0,5 % ([Tecnoloxías › Mesturar o texto co fondo](../tecnoloxias.md#30-mesturar-o-texto-co-fondo-gamma-e-contraste)).
- **`regular` e `styled`**: a fonte normal e, desde a subfase 1.6, as dos outros tres estilos, na orde de `index`: a negra, a cursiva e a negra cursiva. `Font::new` só crea a normal; as outras créanse a primeira vez que se debuxa unha fila no seu estilo (`typeface_for`, máis abaixo). Así, o arranque crea unha soa fonte, e un programa que nunca usa a cursiva nunca a crea.
- **`glyphs`**: unha soa caché para os glifos de todos os estilos, co estilo na clave ([`GlyphCache`](#glyphcache)).
- `wide`: un búfer para as dúas celas dun carácter ancho, que se rasterizan xuntas. Reutilízase.
- `shades`: as táboas de tons dos últimos 64 pares de cores (`SHADES`), a máis recente ao final. Unha pantalla dun terminal usa poucos pares; se hai máis, o máis antigo calcúlase de novo cando volta. Cada táboa ocupa 1 KB, nunha `Box`, e o vector só move punteiros.
- `new`, `family`, `cell`, `decorations` e `cached_glyphs` crean a fonte, e dan a familia atopada, o tamaño da cela, onde van o subliñado e o riscado ([`Decorations`](#line-e-decorations)) e cantos glifos hai na caché, de todos os estilos. A familia, a cela e as liñas son as da fonte normal, que comparten os outros estilos: o subliñado dunha liña vai á mesma altura no texto normal e no negro.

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
    let cell = self.cell();
    let (Ok(count), Ok(width), Ok(height)) =
        (i32::try_from(cells.len()), i32::try_from(cell.width), i32::try_from(cell.height))
    else {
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
    canvas.fill(visible, background);
    let first = ((visible.left - at.x) / width) as usize;
    let last = ((visible.right - 1 - at.x) / width) as usize;
    let Self { regular, styled, glyphs, wide, shades, blending } = self;
    let (typeface, style) = typeface_for(regular, styled, style);
    let shades = shades_for(shades, text, background, *blending);
    for (index, &c) in cells.iter().enumerate().take(last + 1).skip(first) {
        let Some(slot) = slot(glyphs, typeface, style, wide, c) else {
            continue;
        };
        let glyph = glyphs.glyph(slot);
        let x = at.x.saturating_add(width.saturating_mul(index as i32));
        canvas.draw_coverage(Point::new(x, at.y), glyph.coverage, cell.width as usize, glyph.ink, shades);
    }
}
```

**Debuxa `cells` nunha fila**, desde `at`, a esquina superior esquerda da primeira, no estilo `style` e coas cores `text` e `background`:

1. **A parte visíbel:** o rectángulo da fila, recortado polo `clip` do lenzo. Se non se ve nada, non fai nada máis: nin sequera busca os glifos.
2. **O fondo** de toda a parte visíbel, dunha vez.
3. **As celas que toca a parte visíbel**, da primeira (`first`) á última (`last`): só esas buscan o seu glifo e debuxan a súa tinta. Así, un fotograma que cambia unha cela non toca as demais da fila, e un glifo que non se ve nin se rasteriza.
4. **A fonte do estilo** (`typeface_for`), que se crea a primeira vez que se usa, e o número co que os seus glifos van na caché.
5. **A táboa de tons** do par de cores.
6. **Cada cela:** o seu *slot* na caché (`slot`, que rasteriza o glifo a primeira vez) e a súa tinta (`draw_coverage`). Unha cela en branco só ten o fondo.

- **Un estilo e un par de cores por fila.** Quen chama divide cada fila de celas en tramos co mesmo estilo e as mesmas cores, e chama a `draw` unha vez por tramo ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)). Por iso a fonte e a táboa de tons se escollen unha vez para toda a fila, e non en cada cela. Desde a subfase 1.6 recibe o estilo; antes, todo o texto era normal.
- **Os préstamos.** `let Self { regular, styled, glyphs, wide, shades, blending } = self;` separa os campos en referencias distintas: a fonte do estilo, a caché e a táboa de tons están prestadas á vez, as dúas primeiras para modificalas, e Rust permíteo porque son campos distintos. Por iso `typeface_for`, `slot` e `shades_for` son funcións que reciben campos, e non métodos: un método tomaría prestada a `Font` enteira.
- As contas das posicións son `saturating_*`: unha fila moi longa ou moi á dereita queda no máximo dun `i32`, en vez de desbordar. As divisións non dan números negativos, porque a parte visíbel está dentro da fila.
- Se DirectWrite non pode rasterizar un glifo, a cela queda co fondo e o debuxo continúa.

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

**A fonte dun estilo**, e o seu número na caché de glifos:

- O estilo normal, o 0, é a fonte normal: `checked_sub(1)` dá `None`, e o `let … else` volta con ela. Nos outros, o índice menos un, de 0 a 2, é o seu sitio en `styled`, así que `styled[index]` nunca sae do *array*.
- **A primeira vez** (`NotYet`), crea a fonte con [`Typeface::styled`](#typeface), a partir da normal. `matches!` mira a variante sen mover nada.
- **Se non se pode crear**, queda `Missing`, e non se intenta outra vez: cada intento busca na colección de fontes, e cada fila nese estilo o repetiría.
- **Sen ela, a normal e o estilo 0.** As celas dese estilo vense coma as normais, sen negra nin cursiva, pero vense; e os seus glifos son os da normal na caché, que non se rasterizan nin se gardan dúas veces.
- O tempo de vida `'a` di que a fonte que devolve está prestada dun dos dous parámetros, e non pode vivir máis ca eles. `as u8` non perde nada: o índice é como moito 3. `NotYet` non pode chegar ao último `match`, porque o `if` o cambia, pero Rust pide cubrir todas as variantes.

```rust
fn slot(
    glyphs: &mut GlyphCache,
    typeface: &mut Typeface,
    style: u8,
    wide: &mut Vec<u8>,
    c: CellChar,
) -> Option<SlotId> {
    if c == CellChar::Blank {
        return None;
    }
    if let Some(slot) = glyphs.find(c, style) {
        return Some(slot);
    }
    match c {
        CellChar::Blank => None,
        CellChar::Narrow(character) => Some(glyphs.insert(c, style, |coverage| {
            let _ = typeface.rasterize(character, 1, coverage);
        })),
        CellChar::WideLeft(character) | CellChar::WideRight(character) => {
            let cell = glyphs.cell();
            let width = cell.width as usize;
            wide.clear();
            wide.resize(2 * cell.area() as usize, 0);
            let _ = typeface.rasterize(character, 2, wide);
            let wide = &*wide;
            let half = |right: bool| {
                move |coverage: &mut [u8]| {
                    let rows = wide.chunks_exact(2 * width);
                    for (row, out) in rows.zip(coverage.chunks_exact_mut(width)) {
                        out.copy_from_slice(&row[usize::from(right) * width..][..width]);
                    }
                }
            };
            let right = matches!(c, CellChar::WideRight(_));
            let other = if right { CellChar::WideLeft(character) } else { CellChar::WideRight(character) };
            glyphs.insert(other, style, half(!right));
            Some(glyphs.insert(c, style, half(right)))
        }
    }
}
```

**O *slot* do glifo dunha cela** no estilo `style`, o da fonte `typeface`:

- Unha cela en branco non ten glifo: `None`.
- Se está na caché nese estilo, o seu *slot*. A mesma letra en normal e en negra son dous glifos, en dous *slots*.
- Un carácter estreito rasterízase directamente no seu *slot*. Se falla, o *slot* queda a cero e a cela vese co fondo, ata que a caché o substitúa. `let _ =` descarta o erro de forma explícita.
- **Un carácter ancho** rasterízase unha soa vez nas dúas celas, no búfer `wide`, e gárdanse as dúas metades: a *closure* que dá `half` copia a metade esquerda ou a dereita de cada fila ao *slot*. Gárdase primeiro a outra metade, a que non se pediu, porque o *slot* que vale é o da última inserción ([`SlotId`](#glyphcache)). A outra metade adoita debuxarse xusto despois, e xa estará na caché.

```rust
fn shades_for(cache: &mut Vec<(Rgb, Rgb, Box<Shades>)>, text: Rgb, background: Rgb, blending: Blending) -> &Shades {
    let index = match cache.iter().rposition(|&(t, b, _)| t == text && b == background) {
        Some(index) => index,
        None => {
            if cache.len() == SHADES {
                cache.remove(0);
            }
            cache.push((text, background, Box::new(Shades::new(text, background, blending))));
            cache.len() - 1
        }
    };
    &cache[index].2
}
```

A táboa de tons dun par de cores: búscaa desde o final, onde están as máis recentes (`rposition`), e calcúlaa se non está. Se xa hai 64, sae a máis antiga.

### Probas

Usan as fontes do sistema, como as de `dwrite.rs`.

| Proba | Que comproba |
|---|---|
| `a_row_paints_its_background_and_the_ink_of_its_glyphs` | Unha fila de tres celas (`a b`) nun lenzo de catro: a cela en branco só ten fondo, as outras dúas teñen píxeles da cor do texto, a cuarta non se toca, e a caché ten dous glifos. |
| `only_the_cells_inside_the_clip_are_drawn_and_rasterized` | Cun recorte que colle o final da terceira cela e a cuarta, só cambian os píxeles do recorte, e só se rasterizan dous glifos. |
| `a_wide_character_is_rasterized_once_for_both_cells` | Debuxando só a metade dereita de `中`, as dúas metades quedan na caché; debuxándoo enteiro despois, non se engade ningunha, e hai tinta nas dúas celas. |
| `each_style_has_its_glyphs` | Unha `M` en normal, en negra e en cursiva: a negra ten máis píxeles con tinta ca a normal, a cursiva é distinta da normal, e a caché ten tres glifos, un por estilo. Se a negra ou a cursiva non se puidesen crear, usarían o glifo da normal, e serían menos. As liñas da fonte son as da normal. |
| `the_shades_of_the_oldest_pair_are_dropped_first` | Con 65 pares de cores, quedan 64 e sae o primeiro; un par que xa estaba dá a súa táboa sen engadir ningunha. |
