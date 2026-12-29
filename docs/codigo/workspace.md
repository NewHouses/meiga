# Código › configuración do workspace

> Estado: subfase 7.2, na que non cambiou a configuración da raíz: meiga le agora `session.toml` ao arrancar, co `toml`. Na 7.1, o comentario de `toml` do `Cargo.toml` raíz nomea tamén o `session.toml` e o ADR 0049. No PR #74, despois da subfase 8.4, a versión de Rust de `rust-toolchain.toml`, a 1.101.0. No PR #60, despois da subfase 6.4, coas versións 0.101.0 de `windows`, `windows-core` e `windows-sys`, e os seus crates no `Cargo.lock`. No PR #52, a versión de Rust de `rust-toolchain.toml`, a 1.100.1. Na 5.1 non cambiou a configuración da raíz: o `README.md` explica tamén o exemplo do explorador, `folders`, e o *benchmark* da lectura dos cartafoles, `listing`, de `meiga-win`. Na 4.1 chegou a dependencia `proptest`, só para as probas, cos seus crates no `Cargo.lock`. Na 3.2 chegou a dependencia `unicode-segmentation`, os grafemas dun campo de texto. Na 2.5 chegou a dependencia `toml`, que le o `config.toml`, cos seus crates no `Cargo.lock`. No mantemento M1, a versión de Rust de `rust-toolchain.toml`.

Os arquivos da raíz do repositorio configuran como se compila e se revisa todo o proxecto. Neste documento explícanse un a un.

## `Cargo.toml` (raíz)

É o **manifesto do workspace**. Non define ningún crate: só agrupa os de `crates/` e fixa a configuración común.

```toml
[workspace]
resolver = "3"
members = ["crates/*"]
```

- `[workspace]` sen sección `[package]`: é un **manifesto virtual**, xa que a raíz non é un crate.
- `members = ["crates/*"]`: calquera cartafol de `crates/` cun `Cargo.toml` forma parte do workspace. Para engadir un crate novo abonda con crear o cartafol.
- `resolver = "3"`: a versión do algoritmo que escolle as versións das dependencias. A 3 ten en conta a versión mínima de Rust do proxecto. Nun manifesto virtual hai que indicala a man, porque non hai ningunha edición da que deducila.

```toml
[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.99"
license = "LicenseRef-Proprietary"
repository = "https://github.com/NewHouses/meiga"
publish = false
```

Valores comúns que cada crate herda con `campo.workspace = true`, para non repetilos en catro sitios:

- `version`: a versión de meiga. Todos os crates comparten versión porque se distribúen xuntos.
- `edition = "2024"`: a edición de Rust (ver [Tecnoloxías › Rust](../tecnoloxias.md#1-rust)).
- `rust-version = "1.99"`: a versión mínima de Rust (*MSRV*). Se alguén compila cunha versión máis antiga, Cargo dá un erro claro en vez de fallos estraños. O resolvedor 3 tamén a usa para escoller versións das dependencias.
- `license = "LicenseRef-Proprietary"`: o identificador SPDX dunha licenza propia (SPDX reserva o prefixo `LicenseRef-` para as licenzas que non están na súa lista). O texto real está no arquivo `LICENSE`.
- `repository`: a URL do código fonte, como metadato.
- `publish = false`: impide publicar por erro algún crate en crates.io.

```toml
[workspace.dependencies]
# The terminal core: parser, grid and terminal logic (ADR 0003). Pinned, because
# its API is 0.x, and without serde, which meiga does not use.
alacritty_terminal = { version = "=0.26.0", default-features = false }
meiga-core = { path = "crates/meiga-core" }
meiga-render = { path = "crates/meiga-render" }
meiga-win = { path = "crates/meiga-win" }
memchr = "2.8.3"
# Tests that try many random inputs, and shrink the one that fails to the
# smallest that still fails. Only `std`: without the forks, the timeouts and
# their dependencies (ADR 0032).
proptest = { version = "1.12.0", default-features = false, features = ["std"] }
# The parser of config.toml and session.toml, without serde: meiga takes the
# values that it knows from the tables that it gives, with their places in the
# file (ADR 0022 and ADR 0049).
toml = { version = "1.2.1", default-features = false, features = ["parse", "std"] }
unicode-segmentation = "1.13.3"
unicode-width = { version = "0.2.3", default-features = false }
windows = "0.101.0"
windows-core = "0.101.0"
windows-sys = "0.101.0"
```

Declara unha soa vez onde está cada dependencia e que versión se usa:

- Os crates internos, polo seu cartafol (`path`). Cada crate que o necesite escribe só `meiga-core.workspace = true`.
- As dependencias externas, coa súa versión, para que todos os crates usen a mesma. Cada crate escolle as súas *features*: por exemplo, `meiga-win` usa `windows-sys = { workspace = true, features = [...] }` (ver [Código › meiga-win](meiga-win.md#cratesmeiga-wincargotoml)).
  - `windows-sys`, desde a subfase 1.1, para Win32 e GDI (ver [Tecnoloxías › windows-sys](../tecnoloxias.md#21-windows-sys-as-apis-de-windows-desde-rust)).
  - `windows` e `windows-core`, desde a 1.3, para DirectWrite (ver [Tecnoloxías › COM e o crate `windows`](../tecnoloxias.md#28-com-e-o-crate-windows)). As dúas teñen a mesma versión, porque `windows` depende de `windows-core`, e comparten `windows-link` con `windows-sys`. Por iso Dependabot non propón as versións novas de `windows-core` soas, só os seus parches (ver [Código › .github](github.md#githubdependabotyml)): o seu PR #58 subía só `windows` e `windows-sys` á 0.101.0, e non compilaba, porque `meiga-render` mesturaba tipos de `windows-core` 0.62.2 e 0.101.0; o PR #60 subiu tamén a man `windows-core`. Desde a versión 101 de windows-rs, todos os seus crates teñen a mesma versión, e desde o PR #60 as tres van na 0.101.0; ata entón, `windows` e `windows-core` ían na 0.62.2, e `windows-sys` na 0.61.2. `windows` e `windows-sys` gardan os metadatos de antes, cos que se fan as súas declaracións, e os novos van noutro crate, `windows-default`, que meiga non usa: as *features* seguen chamándose igual, e meiga compila sen cambios.
  - `unicode-width`, desde a 1.3, para o ancho dos caracteres. `default-features = false` quita a *feature* `cjk`, as táboas para os contextos CJK, que meiga non usa (ver [Tecnoloxías › O ancho dos caracteres](../tecnoloxias.md#29-o-ancho-dos-caracteres-unicode-width)). Neste caso as opcións van no `Cargo.toml` raíz, porque un crate pode engadir *features* pero non quitar as que trae por defecto. Desde a 1.5, iso mesmo pasa con `alacritty_terminal`, que pide as *features* por defecto de `unicode-width`: Cargo compílao coa unión das *features* dos dous, así que `cjk` volta estar activa, e `meiga.exe` leva esas táboas, cerca de 1 KB.
  - `alacritty_terminal`, desde a 1.5, o núcleo do terminal (ver [Tecnoloxías › `alacritty_terminal` e `vte`](../tecnoloxias.md#34-alacritty_terminal-e-vte-o-núcleo-do-terminal)). `"=0.26.0"` fixa exactamente esa versión: nas versións 0.x, calquera actualización pode cambiar a API, e só a fachada de `meiga-core` a usa, así que actualizala é unha decisión, non algo que pase só. `default-features = false` quita `serde`, para gardar a configuración, que meiga non usa.
  - `memchr`, desde a 1.5, para atopar rápido os ESC no escáner do terminal.
  - `unicode-segmentation`, desde a 3.2, para os grafemas de Unicode, entre os que para o cursor dun campo de texto ([ADR 0030](../adr/0030-o-campo-de-texto.md), decisión 2; [Tecnoloxías › Os grafemas e as palabras dun campo de texto](../tecnoloxias.md#66-os-grafemas-e-as-palabras-dun-campo-de-texto)). Non ten *features* por defecto que quitar. Na 3.2, `meiga.exe` aínda non usa o campo, e o enlazado de todo o programa (LTO) deixa fóra as súas táboas; desde a 3.3, que o usa na tab, suman uns 29,7 KB.
  - `toml`, desde a 2.5, para ler o arquivo de configuración, `%APPDATA%\meiga\config.toml` ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 1). Sen serde: `default-features = false` quita as *features* por defecto, entre elas `serde`, que pasa o TOML aos tipos dun programa, e `display`, que escribe TOML, e meiga só pide `parse`, o parser, e `std`, a biblioteca estándar de Rust. O parser dá as táboas do arquivo, con cada chave e cada valor e o seu sitio nel, e meiga colle a man os valores que coñece; con ese sitio, di a liña e a columna de cada erro, e segue cos outros ([Código › meiga-core › `config.rs`](meiga-core.md#cratesmeiga-coresrcconfigrs)). Con serde e as estruturas feitas con `derive`, a lectura pararía no primeiro erro, e ocuparía máis: nun programa de proba co perfil *release* de meiga, o parser sumou uns 116 KB, e con serde e `derive`, 193 KB ([Tecnoloxías › Os perfís e a configuración](../tecnoloxias.md#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)). Coma en `unicode-width`, `default-features = false` vai no `Cargo.toml` raíz. Desde a 7.1, o parser le tamén o arquivo da sesión gardada, `%LOCALAPPDATA%\meiga\session.toml`, coma di o comentario desde `44103c4`, co ADR 0049; e desde a 7.2, meiga leo ao arrancar, para restaurar a sesión ([ADR 0050](../adr/0050-a-restauracion-preguiceira.md)): ata entón, só o lían as probas e o banco do gardado. O seu texto escríbeo meiga ela mesma, sen `display` ([ADR 0049](../adr/0049-o-gardado-da-sesion.md), decisión 12; [Código › meiga-core › `saved.rs`](meiga-core.md#cratesmeiga-coresrcsavedrs)).
  - `proptest`, desde a 4.1, só para as probas de `meiga-core`, nas súas `[dev-dependencies]`: proba moitas entradas ao chou e, se unha falla, redúcea á máis pequena que aínda falla ([ADR 0032](../adr/0032-o-escaner-osc.md), decisión 6). `default-features = false` e só `std` deixan fóra as probas en procesos á parte, os tempos límite e as súas dependencias.
- `"0.101.0"` significa «0.101.0 ou unha versión compatíbel posterior»: nas versións 0.x, as 0.101.*. A versión exacta que se usa é a do `Cargo.lock`. O `=` de `"=0.26.0"` só admite esa.

```toml
[workspace.lints.rust]
rust_2018_idioms = { level = "warn", priority = -1 }
unsafe_op_in_unsafe_fn = "deny"

[workspace.lints.clippy]
dbg_macro = "deny"
expect_used = "warn"
todo = "deny"
undocumented_unsafe_blocks = "deny"
unimplemented = "deny"
unwrap_used = "deny"
```

As regras de calidade para todo o código. O significado de cada unha está en [Tecnoloxías › *Lints*](../tecnoloxias.md#7-lints-rustc-e-clippy). Detalles da sintaxe:

- `priority = -1` aplica primeiro un grupo de regras (`rust_2018_idioms`), para que as regras individuais declaradas despois poidan cambiar o nivel dalgunha delas.
- Estas regras non se aplican soas: cada crate ten que declarar `[lints] workspace = true`.

```toml
[profile.release]
codegen-units = 1
lto = "fat"
panic = "abort"

# Release build with debug information, for profiling with WPR/WPA.
[profile.profiling]
inherits = "release"
debug = "limited"
```

- `[profile.release]`: as opcións da compilación final, explicadas en [Tecnoloxías › Perfís](../tecnoloxias.md#4-perfís-de-compilación). `opt-level = 3` non aparece porque xa é o valor por defecto en *release*.
- `[profile.profiling]`: un perfil propio. `inherits = "release"` copia todas as opcións de *release* e `debug = "limited"` engade os nomes das funcións e os números de liña para os perfiladores. Úsase con `cargo build --profile profiling`, e o resultado vai a `target\profiling\`.

## `Cargo.lock`

Xérao Cargo automaticamente e **non se edita a man**. Garda a versión exacta de cada crate do workspace e de cada dependencia, coa súa suma de comprobación (*checksum*). Súbese ao repositorio para que as compilacións sexan reproducíbeis. Agora contén os catro crates propios e 92 dependencias, 88 ata o PR #60:

- `windows-sys` e `windows-link`, desde a subfase 1.1. Desde o PR #60, meiga e os crates de windows-rs usan as súas versións 0.101.0, e as que usaba meiga ata entón, a 0.61.2 de `windows-sys` e a 0.2.1 de `windows-link`, quedan para os crates que trae `alacritty_terminal` (máis abaixo);
- desde a 1.3, `unicode-width` e o crate `windows` cos seus: `windows-core`, `windows-collections`, `windows-future`, `windows-implement`, `windows-interface`, `windows-numerics`, `windows-result`, `windows-strings` e `windows-threading` e, desde o PR #60, `windows-reference` e `windows-time`, coa licenza MIT ou Apache-2.0, coma os outros; máis catro que só se usan ao compilar as macros (`proc-macro2`, `quote`, `syn` e `unicode-ident`);
- desde a 1.5, `memchr`, `alacritty_terminal` e 44 máis que trae este. Para Windows x64 compílanse 29 deles: `vte`; `base64` (para OSC 52), `bitflags` e `log`, que usa o terminal; `regex-automata` e `aho-corasick`, para a súa busca de texto; e os do PTY e do bucle de eventos propios do Alacritty, como `polling`, `piper`, `miow` ou `parking_lot`, que meiga non usa, e o ligador elimina o seu código. Os outros 15 son para outros sistemas, como `rustix` e `signal-hook`, para Linux e macOS, ou as variantes de `windows-targets` para outras arquitecturas: o `Cargo.lock` garda as dependencias de todas as plataformas.
- desde a 2.5, `toml` e 11 máis que trae este. Coas *features* de meiga, para Windows x64 compílanse só `toml` e catro deles: `toml_parser`, o parser; `winnow`, a biblioteca de parsers coa que está feito; `toml_datetime`, as datas de TOML; e `serde_spanned`, o `Spanned`, que garda o sitio de cada valor no arquivo e que, sen as súas *features*, non usa serde. Os outros sete son das *features* que meiga non activa, e non se compilan: `serde_core`, de `serde`; `toml_writer`, de `display`; `indexmap`, con `equivalent` e `hashbrown`, de `preserve_order`, que gardaría as chaves na orde do arquivo; e `serde_derive`, con `syn` 3.0.10, que `serde_core` nomea só para que as súas versións vaian xuntas, nunha condición que non se cumpre nunca (`cfg(any())`). En `THIRD-PARTY-NOTICES.txt` ([Código › ferramentas](ferramentas.md#toolsthird-party-noticesps1)) só van os cinco que se compilan, todos coa licenza MIT ou Apache-2.0, que xa permitían `deny.toml` e `about.toml`.
- desde a 3.2, `unicode-segmentation`, que non depende de ningún outro crate, coa licenza MIT ou Apache-2.0.
- desde a 4.1, `proptest` e 11 máis que trae este, só para as probas: `meiga.exe` non leva ningún. Para Windows x64 compílanse todos menos `r-efi`, que é para UEFI: `rand`, `rand_core`, `rand_xorshift` e `chacha20`, os números ao chou; `getrandom`, que lle pide ao sistema a semente; `num-traits`, con `autocfg`, que só se usa ao compilar; `unarray`; e `cpufeatures` e `core_detect`, que miran as instrucións que ten o procesador.

`alacritty_terminal` usa `windows-sys` 0.59, e tres dos crates que trae, `home`, `miow` e `polling`, a 0.61; e meiga, desde o PR #60, a 0.101, así que agora hai tres versións. De `windows-link` hai dúas: a 0.2.1, a da `windows-sys` 0.61 e de `parking_lot_core`, e a 0.101.0, a dos crates de windows-rs. `cargo deny check` avisa das dúas cousas, sen fallar (ver [Tecnoloxías › cargo-deny](../tecnoloxias.md#9-cargo-deny)). Ata o PR #60, meiga usaba a `windows-sys` 0.61, coma eses tres crates, así que había dúas versións dela, e unha de `windows-link`, que compartían. Desde a 2.5, o `Cargo.lock` ten tamén dúas versións de `syn`, a 2 e a 3.0.10, pero esta só a trae `serde_derive`, que non se compila: `cargo deny check`, que só mira as dependencias que se compilan para Windows x64 (ver [`deny.toml`](#denytoml)), non avisa dela, e dá só o aviso de `windows-sys` e, desde o PR #60, o de `windows-link`.

## `rust-toolchain.toml`

```toml
[toolchain]
channel = "1.101.0"
components = ["clippy", "rustfmt"]
profile = "minimal"
```

Fixa a versión exacta do compilador e os compoñentes necesarios. rustup lé este arquivo cada vez que se executa `cargo` dentro do repositorio. Explicación completa en [Tecnoloxías › rustup](../tecnoloxias.md#2-rustup-e-rust-toolchaintoml).

## `.cargo/config.toml`

```toml
# Link the C runtime statically so that meiga.exe does not depend on the
# Visual C++ redistributable.
[target.'cfg(all(windows, target_env = "msvc"))']
rustflags = ["-C", "target-feature=+crt-static"]
```

- `.cargo/config.toml` é a configuración de Cargo para este repositorio. Aplícase a todas as compilacións feitas dentro del.
- `[target.'cfg(…)']` aplica as opcións só cando o destino cumpre a condición: Windows co compilador de Microsoft (MSVC).
- `rustflags` pasa opcións directamente ao compilador. `+crt-static` liga o *runtime* de C dentro do `.exe` (ver [Tecnoloxías › CRT](../tecnoloxias.md#5-runtime-de-c-ligado-estaticamente-crt-static)).

## `rustfmt.toml`

```toml
use_field_init_shorthand = true
use_try_shorthand = true
```

Opcións do formateador, explicadas en [Tecnoloxías › rustfmt](../tecnoloxias.md#8-rustfmt). O resto de opcións usan os valores por defecto, que son o estilo estándar de Rust.

## `clippy.toml`

```toml
allow-expect-in-tests = true
allow-unwrap-in-tests = true
```

Fai que as regras `unwrap_used` e `expect_used` non se apliquen nas probas. Nunha proba, que `unwrap()` provoque un pánico é precisamente o que se quere: a proba falla e mostra onde.

Clippy só o aplica ás funcións de proba (`#[test]`) e aos módulos `#[cfg(test)]`. As funcións auxiliares das probas de integración (`tests/*.rs`), fóra deles, non contan como probas: por iso [`crates/meiga-win/tests/conpty.rs`](meiga-win.md#cratesmeiga-wintestsconptyrs) permite as dúas regras en todo o arquivo.

## `deny.toml`

A política de dependencias que revisa `cargo deny check`. Cada sección explícase en [Tecnoloxías › cargo-deny](../tecnoloxias.md#9-cargo-deny). Resumo:

| Sección | Que fai |
|---|---|
| `[graph] targets` | Só considera as dependencias que se compilan para Windows x64. |
| `[advisories]` | Erro se unha dependencia ten unha vulnerabilidade coñecida ou se a súa versión foi retirada (`yanked = "deny"`). `ignore = []`: non se ignora ningún aviso. |
| `[licenses]` | Lista de licenzas permitidas (só permisivas), limiar de recoñecemento do 93 % e sen avisos polas licenzas que aínda non se usan. |
| `[licenses.private]` | Non revisa os crates propios, que non se publican. |
| `[bans]` | Aviso se hai dúas versións da mesma dependencia; erro se unha versión usa comodíns. |
| `[sources]` | Só se permiten dependencias de crates.io. |

## `about.toml`

Configuración de `cargo-about` para xerar os avisos de terceiros. Explicada en [Tecnoloxías › cargo-about](../tecnoloxias.md#10-cargo-about-e-handlebars). A lista `accepted` debe coincidir sempre coa de `deny.toml`. Por iso hai un comentario no propio arquivo que o lembra.

## `.gitattributes` e `.gitignore`

Explicados en [Tecnoloxías › Git e GitHub](../tecnoloxias.md#12-git-e-github).

## `README.md`, `LICENSE` e `SECURITY.md`

- `README.md` (en inglés): que é meiga, estado, obxectivos, requisitos (entre eles, PowerShell 7 para os scripts de `tools/`), como compilalo e empaquetalo, as comprobacións que debe pasar cada cambio (desde a subfase 1.4, despois de descargar o ConPTY con `fetch-conpty.ps1`), o exemplo de consola do ConPTY e, desde a subfase 1.5, como gravar con el e o exemplo que lle dá unha gravación ao terminal; os exemplos que proban a man o modelo das tabs, desde a 2.1, o campo de texto, desde a 3.2, e o explorador, `folders`, desde a 5.1; como medir un terminal co arnés e cos escenarios de carga; e os *benchmarks* do escáner, desde a 4.1, e da lectura dos cartafoles, `listing`, desde a 5.1. Leva unha insignia (*badge*) co estado da CI en `main` e unha ligazón a esta documentación.
- `LICENSE`: todos os dereitos reservados. O código vese en GitHub, pero non se concede permiso para usalo, copialo nin distribuílo. A única excepción son os dereitos que os termos de servizo de GitHub dan a calquera usuario: ver o repositorio e facer un *fork* dentro de GitHub. O último parágrafo lembra que os compoñentes de terceiros manteñen as súas propias licenzas, e que os seus avisos se distribúen cos binarios en `THIRD-PARTY-NOTICES.txt`.
- `SECURITY.md`: como informar dun problema de seguridade de forma privada.
