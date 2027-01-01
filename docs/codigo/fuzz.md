# Código › fuzz

> Estado: subfase 8.7. Na 10.2 ([ADR 0067](../adr/0067-o-tema-claro-e-o-modo.md)) e na 10.3 ([ADR 0068](../adr/0068-o-anel-das-tabs-que-traballan.md)), só cambiou o dicionario ([`vt.dict`](#fuzzvtdict)).

**Responsabilidade:** o *fuzzing* das partes de meiga que len texto que meiga non controla, o que escribe un programa na súa tab e o que se pega nela ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), [Tecnoloxías › A seguridade fronte á saída e ao pegado](../tecnoloxias.md#94-a-seguridade-fronte-á-saída-e-ao-pegado)): o escáner da saída, o límite do que le o parser, o terminal enteiro, o pegado e as ligazóns, cada unha nun obxectivo. libFuzzer, o *fuzzer* de LLVM, proba en cada obxectivo millóns de entradas, que cambia guiándose pola cobertura do código: garda no corpus as que fan correr código novo, e cambia esas para facer as seguintes. Cada obxectivo comproba algo que ten que cumprirse con calquera entrada, e un *panic* é un fallo. Non é parte do programa: `meiga.exe` non leva nada deste cartafol.

O cartafol é un crate de cargo-fuzz, `meiga-fuzz`, co seu propio *workspace* e o seu `Cargo.lock`, fóra do de meiga, para que libFuzzer e o *nightly* de Rust queden eiquí (decisión 1). Compílase co *nightly*, co AddressSanitizer (ASan) de MSVC e coas *debug assertions*, desde a raíz do repositorio: `cargo +nightly fuzz build -a`. Córreos [`tools/fuzz.ps1`](ferramentas.md#toolsfuzzps1), en local, e na CI o job [`fuzz`](github.md#job-fuzz), un minuto cada un en cada PR e en cada *push*, e un cuarto de hora os luns e cando se lanza a man.

**En Windows.** cargo-fuzz funciona en `x86_64-pc-windows-msvc`: libFuzzer compílase con MSVC, e cada obxectivo liga o ASan das ferramentas de MSVC que o ligan. Cada obxectivo precisa no `PATH` a DLL do runtime do ASan, `clang_rt.asan_dynamic-x86_64.dll`: sen ela, non arranca, e remata co código 0xC0000135 (`STATUS_DLL_NOT_FOUND`); `fuzz.ps1` atópaa con `vswhere`, e pona no `PATH`. Sen o ASan (`-s none`), non liga: os contadores da cobertura dáos o runtime do ASan. Un *panic* remata co `abort` de Rust, que en Windows é `__fastfail`: libFuzzer non o colle, e non gardaría a entrada que o fixo, así que a gardan os propios obxectivos ([`src/lib.rs`](#fuzzsrclibrs)). E o ASan de Windows fai lento o obxectivo `terminal`, que crea un terminal, e con el unha reserva de 2 MiB, en cada entrada ([`terminal.rs`](#fuzzfuzz_targetsterminalrs)).

O primeiro que atopou, en 20 s, foi un erro da referencia coa que a proba de proptest compara o escáner, e non do escáner ([`scanner.rs`](#fuzzfuzz_targetsscannerrs)).

| Arquivo | Contido |
|---|---|
| [`Cargo.toml`](#fuzzcargotoml) | O crate, `meiga-fuzz`, co seu *workspace*, as súas dependencias, libfuzzer-sys e `meiga-core` coa *feature* `fuzzing`, e os cinco obxectivos. |
| [`Cargo.lock`](#fuzzcargolock) | As versións exactas: as de meiga, e libfuzzer-sys coas súas. |
| [`.gitignore`](#fuzzgitignore) | O que Git non garda: o compilado, o corpus, as entradas que fallan, a cobertura e os rexistros. |
| [`src/lib.rs`](#fuzzsrclibrs) | O que comparten os obxectivos: `run`, que garda nun arquivo a entrada dun *panic*, e `Input`, que saca os valores dun obxectivo da súa entrada. |
| [`fuzz_targets/scanner.rs`](#fuzzfuzz_targetsscannerrs) | O escáner, coa saída partida en anacos de calquera tamaño, atopa o mesmo ca `vte`. |
| [`fuzz_targets/limit.rs`](#fuzzfuzz_targetslimitrs) | O que le o parser de cada lectura, cun límite de 1 a 64 bytes: o que dá un modelo que le byte a byte; `vte` faino igual lido por partes ca dunha vez; e ningunha OSC pasa do límite. |
| [`fuzz_targets/terminal.rs`](#fuzzfuzz_targetsterminalrs) | O terminal enteiro, coa saída e o que cambia o usuario polo medio: sen ningún *panic*, e o que mostra cabe no seu tamaño. |
| [`fuzz_targets/paste.rs`](#fuzzfuzz_targetspasters) | O que envía un pegado: ningún control agás o tabulador e CR, ningún Intro que non tiña o portapapeis, e as marcas do *bracketed paste* só nos seus extremos. |
| [`fuzz_targets/link.rs`](#fuzzfuzz_targetslinkrs) | As ligazóns da saída: o que mostra meiga non agocha nada, unha que se abre no navegador non leva espazos, comiñas nin controis, e unha ruta só se abre neste equipo ou en WSL. |
| [`vt.dict`](#fuzzvtdict) | O dicionario: os anacos de saída que libFuzzer mete nas entradas. |

## `fuzz/Cargo.toml`

O manifesto do crate dos obxectivos, `meiga-fuzz`, coma o fai `cargo fuzz init`, con cinco obxectivos ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisións 1 e 2). É o seu propio *workspace*: o `Cargo.toml` da raíz só ten os crates de `crates/` ([Código › configuración do workspace](workspace.md#cargotoml-raíz)), así que `cargo build`, `cargo test` e Clippy, na raíz, non ven este crate, e libfuzzer-sys non entra no `Cargo.lock` de meiga.

```toml
# The fuzz targets of meiga (subphase 8.7, ADR 0058): cargo-fuzz, with
# libFuzzer, on the nightly toolchain and with the AddressSanitizer of MSVC.
# Run them with tools/fuzz.ps1. A workspace of its own, out of the one of
# meiga, so that libfuzzer-sys and the nightly toolchain stay here.
[package]
name = "meiga-fuzz"
version = "0.0.0"
edition = "2024"
publish = false

[package.metadata]
cargo-fuzz = true
```

- O comentario di o mesmo ca o parágrafo de enriba, e que os obxectivos se corren con `tools/fuzz.ps1`.
- `[package]`: o crate, `meiga-fuzz`, cos seus propios valores, porque non é dun *workspace* do que herdar os comúns de meiga (`version.workspace = true`…): `version = "0.0.0"`, porque nunca se distribúe; `edition = "2024"`, a mesma ca os crates de meiga; e `publish = false`, para non publicalo por erro en crates.io. O seu código, a biblioteca de [`src/lib.rs`](#fuzzsrclibrs), chámase `meiga_fuzz`, co guión baixo: Cargo cambia así o nome do paquete.
- `[package.metadata] cargo-fuzz = true`: a marca coa que cargo-fuzz recoñece o seu crate; sen ela, `cargo fuzz` di que o manifesto non parece de cargo-fuzz, e non fai nada. Cargo ignora o que vai en `[package.metadata]`.

```toml
[dependencies]
libfuzzer-sys = "0.4.13"
meiga-core = { path = "../crates/meiga-core", features = ["fuzzing"] }

[workspace]
members = ["."]

# Symbols for the stack of a panic.
[profile.release]
debug = 1
```

- **`libfuzzer-sys`**: libFuzzer, que está escrito en C++ e que o *build script* do crate compila con MSVC, co crate `cc`; e a macro `fuzz_target!`, que fai de cada obxectivo a función que chama libFuzzer. libFuzzer leva o `main` do programa: chama ao obxectivo con cada entrada, e mira que código correu cos contadores que pon cargo-fuzz ao compilar, a instrumentación da cobertura de LLVM.
- **`meiga-core`**, polo seu cartafol (`path`), sen versión, coma os crates de meiga entre eles: o código do repositorio, tal cal. Coa *feature* `fuzzing`, que compila e reexporta as referencias do escáner e do límite contra `vte`, `agrees_with_vte` e `check_limit`, que doutro xeito só están nas súas probas ([Código › meiga-core › `Cargo.toml`](meiga-core.md#cratesmeiga-corecargotoml)). Non é a `cfg` `fuzzing` que lle pasa cargo-fuzz ao compilador (`--cfg fuzzing`), que meiga non usa.
- **`[workspace] members = ["."]`**: este cartafol é un *workspace* só con este crate. Cargo busca o *workspace* dun crate cara arriba, desde o seu cartafol, e o primeiro que atopa é este; sen el, atoparía o da raíz, que non o ten entre os seus membros, e daría un erro. Así, este *workspace* ten o seu [`Cargo.lock`](#fuzzcargolock) e o seu `target\`, `fuzz\target\`, e non lle chegan as regras de `[workspace.lints]` de meiga.
- **`[profile.release] debug = 1`**: coma di o comentario, os símbolos para a pila dun *panic*. O perfil *release*, co que compila cargo-fuzz, non leva información de depuración por defecto, e a pila dun *panic* non diría en que liña estaba. `1` é `"limited"`: as funcións e as liñas, sen os tipos nin as variábeis. cargo-fuzz 0.13.2 pásalle tamén a Cargo `--config profile.release.debug="line-tables-only"`, que vai por riba do manifesto: quedan só as táboas das liñas, que tamén abondan para a pila.

```toml
[[bin]]
name = "scanner"
path = "fuzz_targets/scanner.rs"
test = false
doc = false
bench = false

[[bin]]
name = "limit"
…
```

- Cada obxectivo é un binario (`[[bin]]`), co seu nome, o que se lle dá a `cargo fuzz run`, e o seu arquivo en `fuzz_targets/`, coma os fai `cargo fuzz add`: `scanner`, `limit`, `terminal`, `paste` e `link`.
- `test = false`, `doc = false` e `bench = false`: `cargo test`, `cargo doc` e `cargo bench` non os compilan. Só valen con libFuzzer, que leva o seu `main`.

**Como se compila.** `cargo +nightly fuzz build -a`: `+nightly` escolle o *nightly*, por riba do `rust-toolchain.toml` de meiga, porque as opcións do compilador para o ASan son inestábeis, e só as ten o *nightly*. cargo-fuzz compila en *release*, co ASan, a súa opción por defecto (`-s address`), coa instrumentación da cobertura e, en MSVC, co `main` de libFuzzer (`/include:main`); e `-a` engade as *debug assertions*: un `debug_assert!` que falla, ou un enteiro que se desborda, tamén é un *panic*. Os binarios quedan en `fuzz\target\x86_64-pc-windows-msvc\release\`. Sen o ASan, con `-s none`, non ligan en Windows. E as opcións que cargo-fuzz pon en `RUSTFLAGS` substitúen os `rustflags` de `.cargo/config.toml`, coma o CRT estático de meiga ([Código › .github › Variábeis de contorno](github.md#variábeis-de-contorno)): o ASan precisa o dinámico.

## `fuzz/Cargo.lock`

As versións exactas das dependencias dos obxectivos, coma o [`Cargo.lock`](workspace.md#cargolock) da raíz: este *workspace* ten o seu. Fíxose cunha copia do da raíz, para que as versións sexan as de meiga, e Cargo engadiulle libfuzzer-sys 0.4.13 e as súas: `arbitrary` 1.5.0, e `cc` 1.16.0, que compila libFuzzer, con `find-msvc-tools`, `jobserver` e `shlex`; e quitou o que `meiga-core` non usa, coma `meiga-win`, `windows` ou `proptest`. Ten 75 paquetes, contando `meiga-fuzz` e `meiga-core`.

Dependabot só actualiza o da raíz (`directory: /`, en [`dependabot.yml`](github.md#githubdependabotyml)): as versións deste quedan coma están ata que se copie outra vez.

## `fuzz/.gitignore`

```text
target
corpus
artifacts
coverage
logs
```

- Os catro primeiros son os do `.gitignore` que fai `cargo fuzz init`: `target`, o que compila Cargo para este *workspace*; `corpus`, as entradas que garda libFuzzer, un cartafol por obxectivo; `artifacts`, as que fallan, tamén un cartafol por obxectivo; e `coverage`, o de `cargo fuzz coverage`.
- O último, `logs`, os rexistros de [`tools/fuzz.ps1`](ferramentas.md#toolsfuzzps1), un por obxectivo.
- O corpus vai fóra do repositorio ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisión 4): medra con cada execución, e son arquivos binarios. Gárdao o disco de quen o corre, e na CI unha caché ([Código › .github › Job `fuzz`](github.md#job-fuzz)).

## `fuzz/src/lib.rs`

O que comparten os cinco obxectivos, a biblioteca do crate, `meiga_fuzz`: `run`, que garda a entrada que proba un obxectivo para o *hook* dos *panics*, e `Input`, que saca os valores dun obxectivo da súa entrada.

```rust
//! What the fuzz targets of meiga share (subphase 8.7, ADR 0058): [`run`],
//! which keeps the input that a target tries for the panic hook, and
//! [`Input`], which takes the values of a target from its input.

use std::cell::Cell;
use std::fs;
use std::path::PathBuf;
use std::sync::Once;
```

- `Cell`, unha caixa cuxo valor se cambia sen `&mut`, copiándoo enteiro; `fs`, para escribir o arquivo dunha entrada; `PathBuf`, unha ruta que se pode cambiar; e `Once`, que fai algo unha soa vez.

### A entrada dun *panic*: `TRYING`, `run` e `install_hook`

**Por que.** Despois dun *panic*, libfuzzer-sys remata o proceso co `abort` de Rust, para que libFuzzer vexa a pila tal cal. En Windows, ese `abort` é `__fastfail`, que remata o proceso no momento, co código 0xC0000409 (`STATUS_STACK_BUFFER_OVERRUN`), sen pasar polos manexadores das excepcións: libFuzzer non o colle, e non garda a entrada que o fixo, coma garda a dun fallo do ASan ou dunha excepción. Sen ela, un *panic* atopado despois de horas non se podería repetir. Por iso, antes do `abort`, un *hook* propio escribe a entrada no cartafol dos artefactos, cun nome coma os de libFuzzer: `crash-` e un *hash* ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisión 3).

```rust
thread_local! {
    static TRYING: Cell<(*const u8, usize)> = const { Cell::new((std::ptr::null(), 0)) };
}
```

- **`TRYING`**: a entrada que proba este fío, polo seu comezo e a súa lonxitude, nunha variábel de cada fío (`thread_local!`): cada fío ten a súa, e só a ve el. O *hook* dun *panic* corre no fío que o fai, así que atopa nela a entrada dese fío. Unha variábel global (`static`) non podería levar un `Cell`, que non se pode compartir entre fíos.
- **Un punteiro, e non a entrada.** A entrada é un `&[u8]`, un préstamo que só vale mentres libFuzzer a proba; a variábel dura máis, e Rust non deixa gardar nela un préstamo así. Por iso garda un punteiro *cru*, `*const u8`, que Rust non segue, e a lonxitude: o punteiro nulo, `std::ptr::null()`, cando non se proba ningunha.
- `const { … }`: o valor inicial calcúlase ao compilar, e a variábel non ten que mirar en cada uso se xa o ten.

```rust
pub fn run(data: &[u8], test: impl FnOnce(&[u8])) {
    static HOOK: Once = Once::new();
    HOOK.call_once(install_hook);
    TRYING.with(|trying| trying.set((data.as_ptr(), data.len())));
    test(data);
    TRYING.with(|trying| trying.set((std::ptr::null(), 0)));
}
```

- **`run`** corre `test`, a proba dun obxectivo, con `data`, a entrada que lle dá libFuzzer. Cada obxectivo chámaa desde o seu `fuzz_target!`, coa súa proba nun peche (`|data| { … }`). `impl FnOnce(&[u8])`: calquera función ou peche que se poida chamar, unha vez, cunha entrada.
- **`HOOK.call_once(install_hook)`**: a primeira entrada instala o *hook*, e as outras non fan nada. Para entón, libFuzzer xa chamou a `LLVMFuzzerInitialize`, onde libfuzzer-sys instala o seu, así que o novo vai despois del, e pode chamalo. Un `static` dentro dunha función é un só para todo o programa, que só ve esa función.
- Antes de `test`, `TRYING` garda a entrada (`as_ptr` e `len`); despois, o punteiro nulo outra vez. Un *panic* fóra de `test`, coma un de libfuzzer-sys, non le nada.

```rust
fn install_hook() {
    let abort = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let (start, len) = TRYING.with(Cell::get);
        if !start.is_null() {
            // SAFETY: `run` set it from the slice that `test` reads, which
            // lives until `test` returns; a panic of `test` runs this hook
            // before that.
            let data = unsafe { std::slice::from_raw_parts(start, len) };
            let path = artifact_prefix().map_or_else(PathBuf::new, PathBuf::from);
            let path = PathBuf::from(format!("{}crash-{:016x}", path.display(), fnv1a(data)));
            match fs::write(&path, data) {
                Ok(()) => eprintln!("meiga-fuzz: the input is in {}", path.display()),
                Err(error) => eprintln!("meiga-fuzz: could not write {}: {error}", path.display()),
            }
        }
        abort(info);
    }));
}
```

- **O *hook* dos *panics*** é a función que chama Rust cando hai un *panic*, no fío que o fai, antes de nada máis: a de por defecto escribe a mensaxe do *panic*. libfuzzer-sys pon unha que chama á de por defecto e despois aborta o proceso. `take_hook` quita o *hook* que hai, o de libfuzzer-sys, e devólveo: `abort`; e `set_hook` pon o novo, nunha caixa (`Box`), que leva `abort` dentro (`move`).
- **O novo**, primeiro, le `TRYING`: `Cell::get` copia o par. Se se está a probar unha entrada, refai o seu `&[u8]` co punteiro e a lonxitude (`from_raw_parts`), e escríbea nun arquivo.
- **`unsafe`**: Rust non pode saber se o punteiro segue valendo. O comentario `SAFETY` di por que vale, coma no resto de meiga: `run` gardouno do anaco de memoria que le `test`, que vive ata que `test` remata, e un *panic* de `test` corre este *hook* antes diso.
- **O arquivo**: o cartafol dos artefactos que lle dá libFuzzer, coa súa última barra ([`artifact_prefix`](#o-cartafol-e-o-nome-artifact_prefix-e-fnv1a)), ou ningún, o cartafol actual, se non o di; e `crash-` co *hash* da entrada, en 16 cifras hexadecimais (`{:016x}`). libFuzzer xunta o cartafol e o nome coma dous textos, e o *hook* igual (`format!`), así que o cartafol leva a súa barra. `map_or_else(PathBuf::new, PathBuf::from)`: sen cartafol, unha ruta baleira. `fs::write` escribe os bytes da entrada, e `eprintln!` di na saída de erros onde quedou, ou por que non puido.
- **Despois, `abort(info)`**: o *hook* de libfuzzer-sys escribe a mensaxe do *panic* e aborta, coma sen o novo. [`tools/fuzz.ps1`](ferramentas.md#toolsfuzzps1) atopa o arquivo entre os artefactos do obxectivo, e di como repetilo.

### O cartafol e o nome: `artifact_prefix` e `fnv1a`

```rust
fn artifact_prefix() -> Option<String> {
    std::env::args().find_map(|arg| arg.strip_prefix("-artifact_prefix=").map(str::to_owned))
}

fn fnv1a(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
```

- **`artifact_prefix`**: o cartafol dos artefactos, coa súa última barra, coma o recibe libFuzzer: `cargo fuzz run` pásalle `-artifact_prefix=` co cartafol do obxectivo, `fuzz\artifacts\<obxectivo>\`, e libFuzzer le os argumentos do proceso, coma o *hook*. `std::env::args()` dá os argumentos, e `find_map`, o primeiro que empeza por `-artifact_prefix=`, sen ese comezo (`strip_prefix`).
- **`fnv1a`**: o *hash* FNV-1a de 64 bits da entrada, para o nome do seu arquivo. Empeza nun número fixo, e por cada byte mestúrao co *hash* (`^`, o «ou exclusivo» bit a bit) e multiplica polo primo de FNV, sen comprobar o desbordamento (`wrapping_mul`, que deixa os 64 bits de abaixo). `fold` percorre os bytes levando un valor dun ao seguinte, o *hash*; os `_` dos números só separan as súas cifras. Dúas entradas iguais dan o mesmo nome, e dúas distintas, case sempre un distinto. Non é un *hash* criptográfico, coma o SHA-1 co que nomea libFuzzer os seus, nin o necesita: só dá un nome, en catro liñas e sen dependencias.

### Os valores dunha entrada: `Input`

```rust
pub struct Input<'a>(pub &'a [u8]);

impl<'a> Input<'a> {
    pub fn byte(&mut self) -> Option<u8> {
        let (&byte, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(byte)
    }

    pub fn bytes(&mut self, len: usize) -> &'a [u8] {
        let (taken, rest) = self.0.split_at(len.min(self.0.len()));
        self.0 = rest;
        taken
    }

    pub fn rest(&mut self) -> &'a [u8] {
        std::mem::take(&mut self.0)
    }
}
```

- **`Input`**: a entrada dun obxectivo, da que este saca os seus valores pola fronte: un tamaño, cantos anacos, unha operación… É unha estrutura cun só campo, sen nome, `.0`: o que queda da entrada. `'a` é o tempo de vida da entrada: os anacos que devolve viven tanto coma ela, e non só coma o `Input`.
- **`byte`**: o seguinte byte, se queda algún. `split_first` parte o anaco no primeiro byte e no resto, ou dá `None` se está baleiro, e `?` devolve entón `None`.
- **`bytes`**: os seguintes `len` bytes, ou os que queden, se son menos: `split_at` parte o anaco nun punto, que `min` non deixa pasar do final.
- **`rest`**: todo o que queda, e deixa o `Input` baleiro: `std::mem::take` colle o valor e deixa no seu sitio o de por defecto, un anaco baleiro.
- **Toda entrada vale.** libFuzzer só dá bytes, e cambia os dunha entrada sen saber que son. Cando se acaban, os obxectivos usan un valor por defecto (`unwrap_or` e `map_or`), así que valen todas, tamén a baleira, e a mesma entrada dá sempre os mesmos valores. libfuzzer-sys trae `arbitrary`, que saca dunha entrada valores de calquera tipo; os obxectivos só sacan bytes e números pequenos, e abóndalles `Input`.

## `fuzz/fuzz_targets/scanner.rs`

O escáner da saída ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisión 2; [Código › meiga-core › `term/scanner.rs`](meiga-core.md#cratesmeiga-coresrctermscannerrs)): lido en anacos de calquera tamaño, ten que atopar as mesmas OSC da integración coa shell, OSC 7, 9;9 e 133, ca `vte`, que as le para a pantalla. É a proba de proptest do escáner ([`scanner/tests.rs`](meiga-core.md#cratesmeiga-coresrctermscannertestsrs)), coa mesma comparación, pero con entradas que libFuzzer cambia guiándose pola cobertura do código, e non ao chou.

```rust
#![no_main]

//! The scanner of the output (subphase 8.7, ADR 0058): read in parts of any
//! size, it has to find the same OSCs of the shell integration as vte,
//! which reads them for the screen.

use libfuzzer_sys::fuzz_target;
use meiga_core::term::{Agreement, agrees_with_vte};
use meiga_fuzz::{Input, run};

fuzz_target!(|data: &[u8]| {
    run(data, |data| {
        let mut input = Input(data);
        // The first byte says how many sizes of parts follow, of a byte
        // each; the rest is the output.
        let count = input.byte().map_or(0, |count| usize::from(count % 8));
        let sizes: Vec<usize> = input
            .bytes(count)
            .iter()
            .copied()
            .map(usize::from)
            .collect();
        if let Agreement::Differs { scanner, vte } = agrees_with_vte(input.rest(), &sizes) {
            panic!("the scanner found {scanner:?}, and vte {vte:?}");
        }
    });
});
```

- **`#![no_main]`**: o programa non ten `main` propio. O `main` é o de libFuzzer, que cargo-fuzz liga, en MSVC con `/include:main`. Igual nos cinco obxectivos.
- **`fuzz_target!`**, de libfuzzer-sys, fai a función que chama libFuzzer con cada entrada, `LLVMFuzzerTestOneInput`, e dálle ao peche os bytes da entrada, `data`. Os cinco obxectivos meten a súa proba en [`run`](#a-entrada-dun-panic-trying-run-e-install_hook), que garda a entrada dun *panic*.
- **A entrada**: o primeiro byte di cantos tamaños de anacos veñen despois, de 0 a 7 (`% 8`), e cada tamaño é un byte, de 0 a 255; o resto é a saída. `map_or(0, …)`: sen ningún byte, ningún tamaño. `iter().copied().map(usize::from).collect()` fai dos bytes unha lista de números (`Vec<usize>`).
- **A comparación**, `agrees_with_vte`, de `meiga-core` coa *feature* `fuzzing` ([Código › meiga-core › `scanner/reference.rs`](meiga-core.md#cratesmeiga-coresrctermscannerreferencers)): `vte` le a saída enteira, e un escáner novo, en anacos deses tamaños, un detrás doutro e outra vez desde o primeiro, ata o final; un tamaño 0 conta coma 1, e, sen tamaños, a saída vai nunha lectura. Antes, o byte que segue a un ESC e deixaría `vte` no escape pasa a ser unha `x`: o escáner non ve adrede unha OSC despois del ([ADR 0032](../adr/0032-o-escaner-osc.md)).
- **O fallo**: se atopan algo distinto (`Agreement::Differs`), un *panic* co que atopou cada un. O mesmo (`Same`) e unha OSC de 16 parámetros, que `vte` corta, e que non se pode comparar (`Skipped`), pasan.
- **Por que.** O escáner le a saída coas súas propias regras, moitos bytes á vez, e ten que ver unha OSC só cando a ve `vte`, e co mesmo texto, tamén cando chega partida entre dúas lecturas: o que le é o cartafol e o punto do *prompt* que meiga cre da shell.
- **O primeiro achado**, en 20 s: a referencia da proba de proptest, desde a 5.6 (`518e2a7`), lía unha distribución de WSL en calquera marca de OSC 133 con `wsl=`, e o escáner, ben, só nunha marca B de bash. O erro era da referencia, que desde a 8.7 le o texto coa mesma función ca o escáner; o proptest, coas súas saídas ao chou, nunca xerara unha así.

## `fuzz/fuzz_targets/limit.rs`

O límite dunha OSC e o que le o parser de cada lectura ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisións 2, 7 e 8; [Código › meiga-core › `term/limit.rs`](meiga-core.md#cratesmeiga-coresrctermlimitrs)): con calquera límite, e lida a saída en anacos de calquera tamaño, o que recibe o parser é o que dá un modelo que le a saída byte a byte; `vte` faino igual lido nesas partes ca dunha vez; e non le ningunha OSC máis longa ca o límite.

```rust
#![no_main]

//! The limit of an OSC (subphase 8.7, ADR 0058): with any limit, and read
//! in parts of any size, what the parser reads is what a model that reads
//! the output byte by byte gives; vte reads it in those parts as at once;
//! and it reads no OSC longer than the limit.

use libfuzzer_sys::fuzz_target;
use meiga_core::term::check_limit;
use meiga_fuzz::{Input, run};

fuzz_target!(|data: &[u8]| {
    run(data, |data| {
        let mut input = Input(data);
        // The first byte is the limit, from 1 to 64 bytes, so that the OSCs
        // go over it; the second says how many sizes of parts follow, of a
        // byte each; the rest is the output.
        let max = input.byte().map_or(1, |max| usize::from(max % 64) + 1);
        let count = input.byte().map_or(0, |count| usize::from(count % 8));
        let sizes: Vec<usize> = input
            .bytes(count)
            .iter()
            .copied()
            .map(usize::from)
            .collect();
        if let Err(error) = check_limit(input.rest(), &sizes, max) {
            panic!("{error}");
        }
    });
});
```

- **A entrada**: o primeiro byte é o límite, de 1 a 64 bytes (`% 64` e `+ 1`), para que as OSC o pasen, coma di o comentario: co de meiga, 8 MiB (`MAX_OSC`), as entradas de libFuzzer, de poucos KiB, nunca chegarían a el. Sen ningún byte, o límite é 1 (`map_or(1, …)`). O segundo di cantos tamaños de anacos veñen despois, coma en [`scanner`](#fuzzfuzz_targetsscannerrs); o resto é a saída.
- **A comprobación**, `check_limit`, de `meiga-core` coa *feature* `fuzzing` ([Código › meiga-core › `limit/reference.rs`](meiga-core.md#cratesmeiga-coresrctermlimitreferencers)), cun `Intake` co límite da entrada (`Intake::with_max`), que le a saída nos anacos deses tamaños, coma o terminal le cada lectura:
  1. **O modelo.** O que recibe o parser en total, co que aínda agarda, o final dun carácter de UTF-8 que a última lectura deixou incompleto, ten que ser o que dá un modelo que segue a `vte` byte a byte, sen buscar nada. O `Intake` busca moitos bytes á vez: nunha lectura non máis longa ca o límite, coma as de meiga, só mira o último ESC, CAN ou SUB; nunha máis longa, coma moitas das deste obxectivo, le ESC a ESC.
  2. **`vte` por partes.** `vte` fai co que recibe, nesas partes, o mesmo ca lido dunha vez: as mesmas chamadas, cos mesmos argumentos. Así, ningún carácter lle chega partido entre dúas lecturas, que lle faría perder o byte seguinte (decisión 8).
  3. **O límite.** Ningunha OSC que chega a `vte` pasa do límite e o `!` que vai antes do final dunha cortada, tamén a que deixa aberta a saída.
- **O fallo**: se algo non casa, `check_limit` devolve un erro (`Err`) que di que, e o obxectivo fai con el un *panic*.
- **Por que.** O límite non pode deixar que `vte` garde máis do límite, nin cortar texto que `vte` mostra; e segue a `vte` tamén nas OSC que o escáner non ve, coma `ESC \0 ]`, que senón o esquivarían cun só byte. O modelo é sinxelo de ler, e o obxectivo busca as saídas nas que o `Intake`, máis rápido, dá outra cousa.

## `fuzz/fuzz_targets/terminal.rs`

O terminal enteiro ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisión 2; [Código › meiga-core › `term/mod.rs`](meiga-core.md#cratesmeiga-coresrctermmodrs)): o que lle escribe un programa, en partes, co que cambia o usuario polo medio, o tamaño, o historial, o desprazamento, a selección e o punteiro, e tamén os reinicios e os finais das actualizacións sincronizadas. Non pode facer ningún *panic*, e o que mostra ten que caber no seu tamaño.

```rust
#![no_main]

//! The terminal (subphase 8.7, ADR 0058): what a program writes to it, in
//! parts, with what the user changes in between: the size, the history,
//! the scrolling, the selection and the pointer. It must not panic, and
//! what it shows has to fit in its size.

use libfuzzer_sys::fuzz_target;
use meiga_core::geometry::{GridPoint, GridSize, Size};
use meiga_core::term::{Screen, Scroll, SelectionKind, Side, Terminal};
use meiga_fuzz::{Input, run};

fn size(input: &mut Input) -> GridSize {
    let columns = input.byte().unwrap_or(80);
    let rows = input.byte().unwrap_or(24) % 64;
    GridSize::new(u16::from(columns), u16::from(rows))
}

fn point(input: &mut Input, size: GridSize) -> GridPoint {
    let column = u16::from(input.byte().unwrap_or(0)) % size.columns;
    let row = u16::from(input.byte().unwrap_or(0)) % size.rows;
    GridPoint { column, row }
}
```

- **`size`**: un tamaño de ata 255 columnas e 63 filas, tamén de 0: o terminal colle o seu tamaño mínimo, 2 columnas e 1 fila (`MIN_SIZE`), en vez dun máis pequeno, coma di o seu comentario. Sen bytes, 80 × 24.
- **`point`**: unha cela da pantalla, coma as dá a xanela: dentro dela. `%` co tamaño do terminal, que nunca é 0, deixa a columna e a fila dentro del.

```rust
fuzz_target!(|data: &[u8]| {
    run(data, |data| {
        let mut input = Input(data);
        let mut terminal = Terminal::new(size(&mut input));
        let mut screen = Screen::new();
        let mut responses = Vec::new();
        while let Some(op) = input.byte() {
            let side = if op & 0x80 == 0 {
                Side::Left
            } else {
                Side::Right
            };
            match op % 16 {
                // Most of the time, what the program writes.
                0..=7 => {
                    let len = input.byte().map_or(0, usize::from);
                    terminal.feed(input.bytes(len));
                }
                8 => terminal.resize(size(&mut input)),
                9 => terminal.set_history_size(usize::from(input.byte().unwrap_or(0)) * 40),
                …
                _ => match input.byte().unwrap_or(0) % 4 {
                    …
                },
            }
            terminal.take_responses(&mut responses);
            responses.clear();
            terminal.copy_damage(&mut screen);
            check(&terminal, &screen);
        }
    });
});
```

- **O comezo**: un terminal do tamaño dos dous primeiros bytes, unha pantalla (`Screen`), coma a que garda a xanela, e onde coller as respostas do terminal ao programa.
- **As operacións**: cada byte seguinte, `op`, é unha operación, ata que se acaba a entrada (`while let Some(op)`). O seu bit de enriba (`0x80`) di de que lado da cela está o punteiro, o esquerdo ou o dereito (`Side`), coma na xanela, para a selección; e o resto da división entre 16 (`op % 16`), que operación é:

  | `op % 16` | A operación | O que colle da entrada |
  |---|---|---|
  | 0–7 | O que escribe o programa, a metade das veces (`feed`), coma di o comentario | A lonxitude, de 0 a 255, e eses bytes da saída |
  | 8 | Cambia o tamaño (`resize`) | As columnas e as filas, coma `size` |
  | 9 | Cambia o historial (`set_history_size`) | De 0 a 10 200 filas, de 40 en 40 |
  | 10 | Cambia o tamaño da cela en píxeles (`set_cell_size`), co que o terminal responde aos programas que preguntan polo tamaño do texto en píxeles | O ancho e o alto, de 0 a 255 |
  | 11 | Despraza a vista (`scroll`): unhas filas, unha páxina arriba ou abaixo, ou ao principio ou ao final do historial | Cal dos cinco, e as filas, de −512 a 508, de 4 en 4: `cast_signed` le o byte coma un número con signo |
  | 12 | Leva a vista a unha fila do historial (`scroll_to`) | De 0 a 4 080, de 16 en 16 |
  | 13 | Empeza unha selección de celas, de palabras ou de liñas (`select`), esténdea (`select_to`), quítaa (`clear_selection`) ou le o seu texto (`selection_text`) | Cal dos seis, e a cela, coma `point` |
  | 14 | Leva o punteiro enriba dunha cela (`hover`) ou, co bit de enriba de `op`, busca a ligazón dunha cela (`link_at`) | A cela |
  | 15 | Remata a actualización sincronizada (`end_sync`), reinicia o terminal (`restart`), colle o que copiou o programa con OSC 52 (`take_clipboard`) ou pregunta polo título, os modos, a liña de ordes do último *prompt*, a fila do cursor e o fin da actualización sincronizada | Cal dos catro |

  `let _ = …` tira o que devolven as funcións que se chaman só para que corran co estado de cada momento.
- **Despois de cada operación**, coma a xanela: colle as respostas do terminal ao programa, e tíraas (`take_responses` e `clear`); copia na pantalla o que cambiou (`copy_damage`); e comproba que todo cabe (`check`).

```rust
fn check(terminal: &Terminal, screen: &Screen) {
    let size = terminal.size();
    assert_eq!(screen.size(), size);
    for row in 0..size.rows {
        assert_eq!(
            screen.row(row).len(),
            usize::from(size.columns),
            "row {row}"
        );
    }
    let cursor = terminal.cursor();
    assert!(
        cursor.row < size.rows && cursor.column < size.columns,
        …
    );
    let history = terminal.history();
    assert!(
        history.offset <= history.rows,
        …
    );
}
```

- **O que mostra cabe no seu tamaño**: a pantalla ten o tamaño do terminal, e cada fila, as súas columnas; o cursor está dentro del; e a vista non está máis arriba ca o historial que hai. `assert!` e `assert_eq!` fan un *panic*, coa súa mensaxe, se non se cumpren.
- **Sen ningún *panic*.** O resto compróbao o propio código: un *panic* da fachada, de `alacritty_terminal` ou de `vte`, tamén dun `debug_assert!`, coas *debug assertions*, é un fallo; e o ASan atopa os erros de memoria do código `unsafe`.
- **Vai amodo co ASan de Windows.** Cada entrada crea un terminal, e cada terminal reserva en `vte` 2 MiB para as actualizacións sincronizadas. Co ASan de Windows, unha reserva de 2 MiB custa ~0,9 ms, e `Terminal::new` leva 1,6 ms, fronte a 0,05 sen o ASan: na primeira tanda longa da 8.7, cos cinco obxectivos á vez e dous procesos cada un, `terminal` correu unhas 140 entradas por segundo, fronte ás 5 900 de [`paste`](#fuzzfuzz_targetspasters) e ás 4 200 de [`link`](#fuzzfuzz_targetslinkrs).

## `fuzz/fuzz_targets/paste.rs`

O que envía un pegado ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisión 2; [Código › meiga-core › `paste.rs`](meiga-core.md#cratesmeiga-coresrcpasters)): teña o que teña o portapapeis, ningún carácter de control agás o tabulador e CR, para que non poida enviar unha tecla coma Esc nin rematar un *bracketed paste* antes de tempo, e ningún Intro que o portapapeis non tiña.

```rust
#![no_main]

//! What a paste sends (subphase 8.7, ADR 0058): whatever the clipboard has,
//! no control character but the tab and CR, so that it cannot send a key
//! such as Esc nor end a bracketed paste before its time, and no Enter
//! that the clipboard did not have.

use libfuzzer_sys::fuzz_target;
use meiga_core::paste::Paste;
use meiga_core::term::Modes;
use meiga_fuzz::run;

fuzz_target!(|data: &[u8]| {
    run(data, |data| {
        // The first byte says whether the program asked for bracketed
        // paste; the rest is the clipboard.
        let Some((&flags, clipboard)) = data.split_first() else {
            return;
        };
        let clipboard = String::from_utf8_lossy(clipboard);
        let modes = Modes {
            bracketed_paste: flags & 1 != 0,
            ..Modes::default()
        };
        let paste = Paste::new(&clipboard, &modes);
        assert_eq!(paste.bracketed, modes.bracketed_paste);
        assert!(
            !paste
                .text
                .chars()
                .any(|c| c.is_control() && !matches!(c, '\t' | '\r')),
            "{paste:?}"
        );
        let ends = clipboard.matches(['\r', '\n']).count();
        assert!(paste.text.matches('\r').count() <= ends, "{paste:?}");
        let mut out = Vec::new();
        paste.write_to(&mut out);
        let text = if paste.bracketed {
            out.strip_prefix(b"\x1b[200~")
                .and_then(|out| out.strip_suffix(b"\x1b[201~"))
                .expect("the marks of the bracketed paste")
        } else {
            &out
        };
        assert_eq!(text, paste.text.as_bytes());
    });
});
```

- **A entrada**: o primeiro byte di se o programa pediu o *bracketed paste*, co seu bit de abaixo (`& 1`); o resto é o portapapeis. `let … else { return; }`: sen ningún byte, non hai nada que probar. `String::from_utf8_lossy` fai texto dos bytes, cun `�` no sitio dos que non son UTF-8: o portapapeis de Windows dá texto, e non bytes. Non usa `Input`.
- `Modes { bracketed_paste: …, ..Modes::default() }`: os modos do terminal, cos de por defecto agás ese. `Paste::new` fai con eles o texto que recibe o programa, coma ao pegar.
- **As comprobacións**:
  1. o pegado vai marcado se o programa o pediu, e só entón;
  2. ningún carácter de control (`is_control`: C0, DEL e C1) agás o tabulador e CR;
  3. non máis CR ca CR e LF tiña o portapapeis: cada fin de liña, CR, LF ou CRLF, dá un só Intro, e ningún sae doutro carácter;
  4. o que escribe `write_to`, o que le o programa, é o texto tal cal, entre `ESC [ 200 ~` e `ESC [ 201 ~` co *bracketed paste*: as marcas só nos seus extremos. `expect` fai un *panic* coa súa mensaxe se faltan.
- **Por que.** Co *bracketed paste*, o programa sabe que o texto é pegado, e unha shell non executa as súas liñas ata o Intro do usuario; un `ESC [ 201 ~` dentro do texto remataría o pegado antes de tempo, e o resto chegaría coma tecleado, cos seus Intros. E un Esc, ou outro control, chegaría coma unha tecla.

## `fuzz/fuzz_targets/link.rs`

As ligazóns da saída, as de OSC 8 ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisións 2 e 11; [ADR 0056](../adr/0056-as-ligazons-da-saida-e-os-dialogos.md); [Código › meiga-core › `link.rs`](meiga-core.md#cratesmeiga-coresrclinkrs)): nin unha ligazón que se abre nin o que mostra meiga dunha poden ter un carácter que agoche o que din, e unha que se abre no navegador tampouco pode desfacer a liña de comandos do programa que a abre. Unha ruta só se abre neste equipo, cunha letra de unidade, ou en WSL.

```rust
#![no_main]

//! The links of the output (subphase 8.7, ADR 0058). Neither a link that
//! opens nor what meiga shows of one can have a character that hides what
//! it says, and a link that opens in the browser cannot take apart the
//! command line of the program that opens it either. A path opens only on
//! this computer, with a drive letter, or in WSL.

use libfuzzer_sys::fuzz_target;
use meiga_core::link::{self, Target};
use meiga_fuzz::run;

fn hides(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn local(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    matches!(path.as_bytes(), [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic())
        || lower.starts_with(r"\\wsl$\")
        || lower.starts_with(r"\\wsl.localhost\")
}
```

- **`hides`**: se un carácter pode agochar o que di un texto: un de control, ou un dos que cambian a dirección do texto e fan que se lea noutra orde. U+061C, a marca árabe; U+200E e U+200F, as marcas de esquerda a dereita e de dereita a esquerda; U+202A–U+202E, as incrustacións e as sobrescrituras, coma U+202E, que mostra ao revés o que vén despois, e pode facer que un `.exe` pareza un `.jpg`; e U+2066–U+2069, os illamentos.
- **`local`**: se unha ruta é deste equipo, cunha letra de unidade (`C:\…`), ou de WSL (`\\wsl$\…` e `\\wsl.localhost\…`), sen mirar as maiúsculas. `[letter, b':', b'\\', ..]` casa cunha ruta cuxos tres primeiros bytes son calquera, `:` e `\` (`b'…'` é un byte, e `\\`, a barra escapada), e despois o que sexa (`..`); e `if` pide que o primeiro sexa unha letra de ASCII. `r"…"` é un texto cru, no que `\` é só unha barra, e non un escape. Calquera outra ruta, coma `\\servidor\…`, iría a outro equipo.

```rust
fuzz_target!(|data: &[u8]| {
    run(data, |data| {
        let Ok(uri) = std::str::from_utf8(data) else {
            return;
        };
        assert!(!link::shown(uri).chars().any(hides));
        let host = link::web_host(uri);
        if let Some(host) = &host {
            assert!(
                uri.get(host.clone()).is_some_and(|host| !host.is_empty()),
                "{host:?}"
            );
        }
        match link::target(uri) {
            Ok(Target::Web(web)) => {
                assert_eq!(web, uri);
                assert!(
                    !uri.chars()
                        .any(|c| hides(c) || c.is_whitespace() || c == '"')
                );
                let host = host.expect("the host of a web link");
                assert!(!uri[host].contains('%'));
            }
            Ok(Target::File(path)) => {
                assert!(!path.chars().any(hides) && !path.contains('/'), "{path:?}");
                assert!(local(&path), "{path:?}");
            }
            Err(_) => {}
        }
        if let Some(extension) = link::extension(uri) {
            assert!(extension.len() > 1 && link::trimmed(uri).ends_with(extension));
        }
        let _ = link::in_pathext(
            uri,
            ".COM;.EXE;.BAT;.CMD;.VBS;.VBE;.JS;.JSE;.WSF;.WSH;.MSC;.CPL",
        );
    });
});
```

- **Só texto**: unha entrada que non é UTF-8 (`from_utf8`) non é un URI, e non se proba.
- **O que mostra meiga** dunha ligazón (`link::shown`), na súa descrición emerxente e nas caixas de mensaxe, non leva ningún carácter que agoche nada: `shown` pon `�` no seu sitio.
- **O servidor** (`web_host`), se o ten, é un anaco do URI que existe e non está baleiro: `get` dá `None` se o anaco sae do texto ou corta un carácter.
- **O que abre** (`target`):
  - unha páxina web, no navegador (`Target::Web`), co URI tal cal; sen ningún carácter que agoche nada, nin espazos nin comiñas, que desfarían a liña de comandos do programa que a abre; e cun servidor sen ningún `%`: o navegador descodifica un servidor codificado, e iría a un que non se le tal cal na ligazón;
  - un arquivo ou un cartafol (`Target::File`), coa súa ruta, sen nada que agoche nada nin `/`, e só deste equipo ou de WSL (`local`);
  - ou nada (`Err`): por que, non se mira.
- **A extensión** (`extension`), se a ten, é máis ca o punto, e é o final da ruta coma a abre Windows (`trimmed`, sen os espazos, os puntos e as barras do final). Con ela e con `in_pathext`, meiga mira se o arquivo executa algo, e pregunta antes de abrilo.
- **`in_pathext`**, que di se a ruta remata nunha das extensións dunha lista coma a de `PATHEXT`, só ten que non facer ningún *panic*.
- **Por que.** Un programa pode escribir calquera ligazón na súa tab: meiga só abre as de `http`, `https` e `file`, e pregunta antes das que executan un programa ([ADR 0056](../adr/0056-as-ligazons-da-saida-e-os-dialogos.md)). O obxectivo busca un URI que pase esas regras e leve algo que non debería, coma un servidor que non é o que se mostra.

## `fuzz/vt.dict`

O dicionario de libFuzzer ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisión 4): anacos de saída que libFuzzer mete nas entradas que cambia, ademais dos seus cambios byte a byte. Sen el, tardaría moito en dar cunha secuencia coma `ESC ] 133 ; B`, que só fai algo enteira. Úsano os cinco obxectivos: [`tools/fuzz.ps1`](ferramentas.md#toolsfuzzps1) pásallo a libFuzzer con `-dict=`.

```text
# The pieces of output that the fuzz targets of meiga combine (subphase
# 8.7, ADR 0058): escapes, the OSCs of the shell integration, of the
# clipboard and of the links, modes, and pieces of URIs and paths.

# Escapes and their ends.
esc="\x1b"
csi="\x1b["
osc="\x1b]"
dcs="\x1bP"
st="\x1b\\"
…

# Characters: wide, combining, emoji with their selectors and joiners,
# the ones that change the direction of the text, and invalid UTF-8.
wide="\xe4\xb8\xad"
…
crlf="\x0d\x0a"

# Pieces of URIs and paths.
…
drive_backslash="C:\\"
…
```

- **O formato**: unha entrada en cada liña, `nome="valor"`. O nome só serve para lelo; libFuzzer usa o valor. As liñas que empezan por `#` son comentarios.
- **Os escapes**: dentro das comiñas, libFuzzer só entende tres: `\\`, unha barra; `\"`, unhas comiñas; e `\xNN`, un byte polo seu valor en hexadecimal. Non entende `\r` nin `\n`: por iso o CRLF é `\x0d\x0a`, e o ESC, `\x1b`. ST, `ESC \`, leva a barra escapada (`\x1b\\`), e a unidade `C:\`, tamén (`C:\\`). Tal cal, só acepta os caracteres de ASCII que se imprimen e os espazos: os outros van polos seus bytes de UTF-8, e 中 é `\xe4\xb8\xad`. O `$` da pregunta por un modo, `\x1b[?2031$p`, é un carácter coma outro.
- **Os anacos**, en grupos, coma din os comentarios:
  - **Os escapes e os seus finais**: ESC; CSI, OSC e DCS, cos seus dous bytes (`ESC [`, `ESC ]` e `ESC P`); ST, e BEL, CAN e SUB, que rematan unha OSC; as formas de C1 de CSI, OSC, ST e DCS, dun só byte (`\x9b`, `\x9d`, `\x9c` e `\x90`); e o comezo de SOS, PM e APC.
  - **A integración coa shell**: o comezo de OSC 7, tamén con `file://`, de OSC 9;9 e de OSC 133; as marcas A, B, C, D, co código 0, e P; `WSL_DISTRO_NAME=`; e o que di a marca B: a shell, `meiga=powershell`, `meiga=cmd` e `meiga=bash`, a distribución de WSL, `wsl=`, e onde monta as unidades, `mnt=`, que le o escáner ([`said`](meiga-core.md#o-que-di-o-texto-said)).
  - **O que di un programa do seu traballo**, desde a 10.3 ([ADR 0068](../adr/0068-o-anel-das-tabs-que-traballan.md)): o comezo de OSC 7501 e a súa pregunta; tres estados, `working`, `idle` e `clear`; o nome dunha parte do programa, `id=`, cos dous puntos que van diante; e o comezo de OSC 9;4, o progreso.
  - **O título, o portapapeis, as ligazóns e as cores**: OSC 0 e 2; OSC 52, para copiar e para preguntar polo portapapeis (`?`); OSC 8, sen `id` e con el; unha cor da paleta, con OSC 4, e a pregunta pola do texto, con OSC 10; e OSC 9, as notificacións.
  - **Os modos**: a pantalla alternativa, o *bracketed paste*, as actualizacións sincronizadas, o rato, tamén en SGR, win32-input-mode, o foco, desde a 10.2 os avisos do tema, acendidos e apagados (o modo 2031, [ADR 0067](../adr/0067-o-tema-claro-e-o-modo.md)), o salto ao final da liña, a orixe e o cursor.
  - **Movementos, rexións, borrados, desprazamentos e preguntas**: a rexión de desprazamento, o cursor ao principio e a 999;999, os borrados da pantalla, do historial e da liña, inserir e borrar liñas e caracteres, desprazar, repetir, as tabulacións, gardar e restaurar o cursor, os índices, os reinicios, `ESC c` e `ESC [ ! p`, as preguntas polo terminal, polo cursor, polos píxeles e, desde a 10.2, polo tema (996) e polo modo dos seus avisos, o título gardado e recuperado, a forma do cursor e un SGR con negra, subliñado e dúas cores.
  - **Caracteres**: un ancho, unha letra cun acento que se combina, un emoji, o ZWJ que os xunta e o selector VS16, unha bandeira, dous dos que cambian a dirección do texto, RLO e LRI, NEL, o control de C1 U+0085 en UTF-8, dous bytes que non son UTF-8 e CRLF.
  - **Anacos de URI e de rutas**: `http://`, `https://`, `file:` e `file:///`; unha unidade, con `/` e con `\`; `localhost`, `wsl$` e `wsl.localhost`; un usuario, un porto, un IPv6, unha consulta e un fragmento; `%` e as codificacións da barra, da barra invertida, de RLO e dun byte que non é UTF-8; `/../`; `.exe`; e unha lista coma a de `PATHEXT`.
