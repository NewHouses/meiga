# Tecnoloxías

> Estado: subfase 6.3. Este documento crece con cada PR: cada tecnoloxía nova engádese cando se empeza a usar. No M3 chegaron [§63](#63-crear-os-procesos-fóra-do-fío-da-interface), crear os procesos fóra do fío da interface, e [§64](#64-a-cobertura-e-os-mutantes), a cobertura e os mutantes; na 3.1, [§65](#65-os-títulos-da-tab), os títulos da tab; na 3.2, [§66](#66-os-grafemas-e-as-palabras-dun-campo-de-texto), os grafemas e as palabras dun campo de texto; na 3.3, [§67](#67-renomear-unha-tab-noutros-programas), renomear unha tab noutros programas; na 4.1, [§68](#68-o-cartafol-e-o-prompt-que-di-a-shell), o cartafol e o *prompt* que di a shell; na 4.2, [§69](#69-a-integración-de-powershell-noutros-programas), a integración de PowerShell noutros programas; na 4.3, [§70](#70-a-integración-de-cmd-noutros-programas), a integración de cmd noutros programas; na 4.4, [§71](#71-a-integración-de-bash-noutros-programas), a integración de bash noutros programas; na 4.5, [§72](#72-o-estado-de-cada-tab-noutros-programas), o estado de cada tab noutros programas; na 5.1, [§73](#73-os-cartafoles-noutros-programas), os cartafoles noutros programas; na 5.2, [§74](#74-os-paneis-de-cartafoles-noutros-programas), os paneis de cartafoles noutros programas; na 5.3, [§75](#75-os-filtros-difusos-noutros-programas), os filtros difusos noutros programas; na 5.4, [§76](#76-as-buscas-recursivas-noutros-programas), as buscas recursivas noutros programas; na 5.5, [§77](#77-levar-a-shell-a-un-cartafol-noutros-programas), levar a shell a un cartafol noutros programas; na 5.6, [§78](#78-as-rutas-de-wsl-noutros-programas), as rutas de WSL noutros programas; na 5.7, [§79](#79-medir-unha-xanela-sen-ninguén-diante), medir unha xanela sen ninguén diante, e, en [§46](#46-o-portapapeis-de-windows), os formatos que traen os textos copiados por OLE e por .NET, os que deixan un texto fóra do historial do portapapeis, cos que marcan os seus segredos os xestores de contrasinais, o que fan `Get-Clipboard` e `Set-Clipboard` mentres outro programa o ten aberto, e abrilo sen xanela; na 6.1, [§80](#80-os-grupos-de-tabs-noutros-programas), os grupos de tabs noutros programas; na 6.2, [§81](#81-os-grupos-na-barra-de-chrome-e-de-firefox), os grupos na barra de Chrome e de Firefox; e na 6.3, [§82](#82-a-xestión-dos-grupos-en-chrome-en-firefox-e-no-windows-terminal), a xestión dos grupos en Chrome, en Firefox e no Windows Terminal.

Para cada tecnoloxía explícase que é, por que a usamos e como está configurada en meiga. A explicación liña a liña de cada arquivo está en [Código](codigo/README.md).

## 1. Rust

**Que é.** Unha linguaxe de programación compilada a código máquina, coma C ou C++, pero sen os seus erros típicos de memoria. Non ten recolector de lixo (*garbage collector*): cada valor libérase automaticamente cando o seu dono sae de ámbito, nun punto que xa se coñece ao compilar. O compilador comproba as regras de **propiedade** (*ownership*: cada valor ten un único dono) e de **préstamos** (*borrowing*: pódese prestar un valor a moitos lectores ou a un único escritor, nunca aos dous á vez). Se o código as incumpre, non compila. Grazas a iso desaparecen erros como usar memoria xa liberada ou que dous fíos modifiquen o mesmo dato á vez (*data races*).

**Por que.**

- **Rendemento** comparábel ao de C e C++, sen pausas do recolector de lixo.
- **Seguridade de memoria.** Un terminal procesa texto que non controlamos (a saída de calquera programa); un erro de memoria podería converterse nunha vulnerabilidade.
- **Concorrencia segura.** O compilador impide compartir datos entre fíos de forma insegura.
- **Bindings oficiais de Microsoft** (os crates `windows` e `windows-sys`) para chamar ás APIs de Windows.
- **Ecosistema:** bibliotecas de terminal xa optimizadas, como `alacritty_terminal`.

**Alternativas descartadas:** C++ (mesmo rendemento, pero sen seguridade de memoria), Zig (ecosistema e bindings de Windows menos maduros), C# e .NET (recolector de lixo, máis memoria e arranque máis lento) e Electron ou tecnoloxías web (moito máis pesadas).

**Edición 2024.** As edicións de Rust permiten introducir cambios incompatíbeis na linguaxe sen romper o código antigo: cada crate declara a súa edición, e crates de edicións distintas poden usarse xuntos. A 2024 é a máis recente.

## 2. rustup e `rust-toolchain.toml`

**Que é.** `rustup` instala e xestiona versións do compilador de Rust (*toolchains*) e os seus compoñentes. O arquivo `rust-toolchain.toml` indica que versión usar nun proxecto: ao executar `cargo` dentro do cartafol, rustup usa esa versión e, se non está instalada, descárgaa. Tamén se pode instalar explicitamente con `rustup toolchain install`, que le o mesmo arquivo: é o que fai a CI.

**Configuración en meiga.**

- `channel = "1.100.1"`: unha versión exacta, non simplemente "a última estábel". Así todas as compilacións, en calquera equipo e na CI, usan o mesmo compilador, e unha versión nova de Rust non pode romper a compilación sen avisar. Para actualizala, cámbiase a versión nun PR propio.
- `components = ["clippy", "rustfmt"]`: instala tamén o analizador Clippy e o formateador rustfmt.
- `profile = "minimal"`: non descarga a documentación local nin outros extras, para que a instalación sexa máis rápida e pequena.

## 3. Cargo e os *workspaces*

**Cargo** é o xestor de paquetes e o sistema de compilación de Rust: descarga as dependencias, compila, executa as probas e as ferramentas.

**Un *workspace*** agrupa varios crates que comparten:

- un único `Cargo.lock`, polo que todos usan as mesmas versións das dependencias;
- un único cartafol `target/` coas compilacións;
- configuración común (perfís, *lints*, metadatos).

O `Cargo.toml` da raíz de meiga é un **manifesto virtual**: non describe ningún crate, só o workspace. Os crates están en `crates/`.

**Herdanza.** A sección `[workspace.package]` define valores comúns (versión, edición, licenza…), e cada crate recólleos con `version.workspace = true`. Do mesmo xeito, `[workspace.dependencies]` declara unha soa vez onde está cada dependencia.

**Resolvedor 3.** O *resolver* é o algoritmo que escolle que versión de cada dependencia se usa. A versión 3 ten en conta a versión mínima de Rust do proxecto (`rust-version`) e prefire versións das dependencias compatíbeis con ela.

**`Cargo.lock`.** Garda a versión exacta de cada dependencia, incluídas as indirectas. Súbese ao repositorio porque meiga é un programa: así cada compilación é reproducíbel. Coa opción `--locked`, Cargo falla se o `Cargo.lock` non está ao día, en vez de cambialo en silencio. Úsana a CI e os scripts de `tools/`.

## 4. Perfís de compilación

Un perfil é un conxunto de opcións do compilador.

| Perfil | Comando | Para que | Opcións |
|---|---|---|---|
| `dev` | `cargo build` | Desenvolvemento: compila rápido. | Sen optimizar e con información de depuración. |
| `release` | `cargo build --release` | O programa que se distribúe. | Optimización máxima (ver abaixo). |
| `profiling` | `cargo build --profile profiling` | Medir onde se vai o tempo. | Igual que `release` e, ademais, información de depuración. |

**Opcións do perfil `release`:**

- **`lto = "fat"`** (*Link-Time Optimization*). Normalmente cada crate optimízase por separado. Co LTO completo, o compilador optimiza o programa enteiro no momento de ligalo: pode integrar funcións dun crate dentro doutro (*inlining*) e eliminar o código que ninguén usa. O resultado é máis rápido e máis pequeno, a cambio de compilar máis lento.
- **`codegen-units = 1`.** Para compilar máis rápido, o compilador divide cada crate en varios anacos que procesa en paralelo, pero así perde oportunidades de optimización entre eses anacos. Con 1 non se divide nada.
- **`panic = "abort"`.** En Rust, un *pánico* é un erro irrecuperábel (por exemplo, acceder fóra dos límites dun vector). Por defecto, o programa "desenrola a pila" (*unwinding*): vai saíndo das funcións e liberando os recursos de cada unha. Con `abort`, o proceso remata no momento. O binario é máis pequeno e o código máis rápido, porque o compilador non ten que xerar o código e as táboas do desenrolado. A consecuencia é que un pánico pecha meiga enteiro, con todas as súas tabs. Por iso o código debe evitar os pánicos, e de aí veñen as regras contra `unwrap()` (sección 7).

O perfil `profiling` herda de `release` e engade `debug = "limited"`: os nomes das funcións e os números de liña. Con eles, ferramentas como WPR/WPA (o perfilador de Windows) poden mostrar en que funcións se gasta o tempo.

## 5. *Runtime* de C ligado estaticamente (`+crt-static`)

**Que é.** Os programas que se compilan para Windows co compilador de Microsoft (MSVC) usan o *runtime* de C (CRT): funcións básicas de memoria, cadeas… Por defecto ligan con el de forma dinámica, a través de `vcruntime140.dll` e do *Universal CRT*. Por iso moitos programas piden instalar o *Visual C++ Redistributable*.

**Configuración en meiga.** A opción `-C target-feature=+crt-static` mete o CRT dentro do propio `.exe`. Está en `.cargo/config.toml` (e non nunha variábel de contorno) para que forme parte do repo e se aplique sempre. A condición `cfg(all(windows, target_env = "msvc"))` limítaa ao compilador de Microsoft.

**Comprobación.** `dumpbin /dependents target\release\meiga.exe` mostra que só depende de DLL do sistema. Da biblioteca estándar de Rust veñen `KERNEL32.dll`, `ntdll.dll` e `api-ms-win-core-synch-l1-2-0.dll`. Esta última non é unha DLL que haxa que instalar, senón un *API set*: un nome lóxico que Windows resolve internamente cara ás súas propias bibliotecas. Desde a subfase 1.1, a xanela engade `user32.dll` e `gdi32.dll` e, en minúsculas, outra vez `kernel32.dll`; desde a 1.5, as dúas entradas de `kernel32.dll` son unha soa (ver a [sección 21](#21-windows-sys-as-apis-de-windows-desde-rust)). Ningunha é do *Visual C++ Redistributable*.

## 6. Subsistema de Windows

Cada `.exe` de Windows declara un subsistema:

- **`console`**: Windows asígnalle unha consola (ou a do terminal desde o que se lanza).
- **`windows`**: aplicación gráfica, sen consola.

meiga usa `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`. Na compilación *release* (`debug_assertions` desactivado) é unha aplicación gráfica: ao abrila non aparece ningunha xanela negra de consola. Na de depuración mantén a consola, para poder ver mensaxes de diagnóstico mentres se desenvolve. A CI comproba o subsistema do `meiga.exe` de *release* en cada cambio, con `tools/check-window.ps1` (ver [Código › ferramentas](codigo/ferramentas.md#toolscheck-windowps1)).

## 7. *Lints*: rustc e Clippy

**Que é un *lint*.** Unha regra que detecta un patrón de código problemático. Cada *lint* ten un nivel: `allow` (ignorar), `warn` (aviso), `deny` (erro) ou `forbid` (erro que ningún arquivo pode desactivar). **Clippy** é o analizador oficial de Rust, con centos de *lints* adicionais aos do compilador.

**Onde se configuran.** En `[workspace.lints]` do `Cargo.toml` raíz, e cada crate adóptaos con `[lints] workspace = true`.

**Regras do compilador (rustc):**

- `rust_2018_idioms` (aviso): un grupo de regras de estilo moderno. Leva `priority = -1` para que se aplique primeiro e as regras concretas poidan sobrescribila.
- `unsafe_op_in_unsafe_fn` (erro): dentro dunha función marcada como `unsafe`, cada operación insegura tamén ten que ir no seu propio bloque `unsafe { … }`. Así, cada operación perigosa queda localizada e xustificada.

**Regras de Clippy:**

| Regra | Nivel | Por que |
|---|---|---|
| `unwrap_used` | erro | `unwrap()` provoca un pánico se o valor non existe. Con `panic = "abort"`, un pánico pecharía o terminal con todas as súas tabs. Os erros trátanse de forma explícita. |
| `expect_used` | aviso | Como `unwrap()`, pero cunha mensaxe. Pode estar xustificado nalgún caso (cun comentario que explique por que nunca falla). |
| `undocumented_unsafe_blocks` | erro | Cada bloque `unsafe` debe ir precedido dun comentario `// SAFETY:` que explique por que é seguro. |
| `dbg_macro`, `todo`, `unimplemented` | erro | Restos de depuración ou código a medias que non deben chegar a `main`. |

**`clippy.toml`** permite `unwrap()` e `expect()` nas probas, onde un pánico é xusto o comportamento que se busca: a proba falla.

Na validación úsase `cargo clippy … -- -D warnings`, que converte calquera aviso en erro.

## 8. rustfmt

**Que é.** O formateador oficial de Rust: reescribe o código cun estilo único (sangrías, espazos, saltos de liña). Así non hai discusións de estilo e os cambios nos PR son só cambios reais. `cargo fmt --all --check` comproba o formato sen modificar nada.

**Configuración** (`rustfmt.toml`):

- `use_field_init_shorthand = true`: escribe `Punto { x, y }` en vez de `Punto { x: x, y: y }`.
- `use_try_shorthand = true`: usa o operador `?` en vez da macro antiga `try!`.

**Saltos de liña.** O repo garda LF (ver a sección 12), pero en Windows os arquivos poden ter CRLF no cartafol de traballo. rustfmt usa por defecto `newline_style = "Auto"`, que respecta o que atopa en cada arquivo, así que funciona igual nos dous casos.

## 9. cargo-deny

**Que é.** Unha ferramenta que revisa as dependencias do proxecto en catro aspectos:

| Comprobación | Que revisa |
|---|---|
| `advisories` | Vulnerabilidades coñecidas (base de datos RustSec), crates abandonados e versións retiradas polo seu autor (*yanked*). |
| `licenses` | Que todas as licenzas estean na lista permitida. |
| `bans` | Versións duplicadas dunha mesma dependencia e versións con comodín (`*`). |
| `sources` | Que as dependencias só veñan de crates.io. |

**Por que só licenzas permisivas.** MIT, Apache-2.0, BSD, ISC, Zlib e similares permiten usar o código nun produto comercial e de código pechado, coa condición de incluír o seu aviso de licenza. As licenzas *copyleft* (GPL, LGPL, MPL…) poden obrigar a publicar o código propio ou complicar a venda. Por iso non se admiten.

**Configuración** (`deny.toml`):

- `[graph] targets`: só se teñen en conta as dependencias que se compilan para Windows x64.
- `yanked = "deny"`: unha versión retirada polo seu autor é un erro.
- `confidence-threshold = 0.93`: cando ten que recoñecer o texto dunha licenza, esixe un 93 % de coincidencia.
- `[licenses.private] ignore = true`: non revisa os nosos propios crates, que son propietarios e nunca se publican (`publish = false`).
- `unused-allowed-license = "allow"`: a lista é unha política, non un inventario, así que non avisa das licenzas que aínda non usa ningunha dependencia.
- `wildcards = "deny"`, con `allow-wildcard-paths = true`: prohíbe os comodíns nas versións, agás nas dependencias internas por ruta.
- `multiple-versions = "warn"`: avisa, sen bloquear, se se compilan dúas versións dun mesmo crate. Cada copia engade código ao binario, pero ás veces é inevitábel (dúas dependencias piden versións incompatíbeis), así que se revisa caso a caso. Desde a subfase 1.5 hai un: `windows-sys` 0.59, que pide `alacritty_terminal` para o seu propio PTY, que meiga non usa, e 0.61, a de meiga e doutras dependencias. Do que non se chama, o ligador non deixa nada no binario.
- `unknown-registry` e `unknown-git` = `"deny"`, con `allow-registry` apuntando ao índice de crates.io: só se admiten dependencias de crates.io.

## 10. cargo-about e Handlebars

**Para que.** As licenzas permisivas obrigan a incluír o seu texto e o aviso de *copyright* cando se distribúe o programa. `cargo-about` recolle eses textos de todas as dependencias e xera o arquivo `THIRD-PARTY-NOTICES.txt` a partir dun modelo.

**Handlebars** é unha linguaxe de modelos sinxela:

- `{{#each licenses}} … {{/each}}` repite o bloque para cada elemento dunha lista.
- `{{#if crate.repository}} … {{/if}}` mostra o bloque só se o valor existe.
- `{{{text}}}`, con **tres chaves**, insire o texto tal cal. Con dúas chaves, Handlebars "escaparía" os caracteres especiais para HTML (`<` convertiríase en `&lt;`), e o arquivo de texto quedaría estragado.

**Configuración** (`about.toml`):

- `accepted`: as mesmas licenzas que `deny.toml`.
- `targets`: como en `deny.toml`, só as dependencias que se compilan para Windows x64.
- `ignore-build-dependencies = false`: inclúe tamén as dependencias que só se usan ao compilar. Algunhas xeran código que acaba dentro do binario, e é mellor que sobre un aviso a que falte.
- `ignore-dev-dependencies = true`: exclúe as dependencias que só usan as probas, porque non se distribúen.
- `private.ignore = true`: non inclúe os nosos crates.

**Comprobación.** Cunha dependencia temporal (`memchr`), o arquivo xerado incluíu a licenza MIT co seu aviso de *copyright* e sen caracteres escapados. O arquivo non se garda no repo: xérao `tools/package.ps1` ao empaquetar o programa.

## 11. PowerShell 7

Os scripts de `tools/` escríbense para PowerShell 7 (`pwsh`). Todos seguen o mesmo patrón para que un erro nunca pase desapercibido:

- `Set-StrictMode -Version Latest`: produce un erro ao usar variábeis que non existen, en vez de tratalas como baleiras.
- `$ErrorActionPreference = 'Stop'`: calquera erro dun *cmdlet* detén o script.
- Comprobación de `$LASTEXITCODE` despois de cada programa externo (`cargo`, `git`…): PowerShell non detén o script cando un programa externo falla, así que hai que comprobalo a man.
- As rutas relativas resólvense con `$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath()`, nunca con funcións de .NET como `[System.IO.Path]::GetFullPath()`. Estas usan o cartafol de traballo do proceso, que PowerShell non actualiza ao facer `cd` (detalle en [Código › ferramentas](codigo/ferramentas.md#toolsthird-party-noticesps1)).

**PowerShell 7 e Windows PowerShell 5.1.** Windows trae Windows PowerShell 5.1 (`powershell.exe`), e PowerShell 7 (`pwsh.exe`) instálase á parte: son dous programas distintos que conviven. Se un script de `tools/` se abre con 5.1, non se executa e mostra o comando exacto para executalo con `pwsh`. Para que 5.1 chegue a mostrar esa mensaxe, os scripts:

- usan só a sintaxe que tamén entende 5.1, sen os operadores `?:`, `??` nin `&&`;
- están escritos en ASCII: 5.1 le os arquivos sen marca de bytes como Windows-1252, e algúns caracteres en UTF-8 converteríanse en comiñas tipográficas, que PowerShell trata como comiñas de verdade;
- non usan `$PSScriptRoot` nos valores por defecto dos parámetros, porque 5.1 o deixa baleiro nese momento.

`tools/check-powershell.ps1` compróbao en cada PR (ver [Código › ferramentas](codigo/ferramentas.md#toolscheck-powershellps1)).

## 12. Git e GitHub

**`.gitattributes`:**

- `* text=auto eol=lf`: Git detecta os arquivos de texto e gárdaos con saltos de liña LF. Ao extraelos no cartafol de traballo (*checkout*) tamén os deixa con LF, en Windows igual que en Linux.
- `*.bat` e `*.cmd` con CRLF, porque `cmd.exe` o necesita.
- Imaxes (`*.ico`, `*.png`) como binarios, para que Git nunca as modifique.

**`.gitignore`:** exclúe `target/` e `dist/` (compilacións e paquetes), `.perf/` (resultados de medicións locais, que conteñen datos da máquina) e os arquivos de editores e do sistema.

**Configuración do repositorio en GitHub:**

- **Só *squash merge*:** cada PR convértese nun único commit en `main`, así que o historial é lineal e lexíbel, cun commit por subfase.
- **Borrado automático da rama** ao integrar o PR.
- **Alertas e actualizacións de seguridade de Dependabot** (ver a [sección 16](#16-dependabot)).
- ***Secret scanning* con *push protection*:** GitHub rexeita un *push* que conteña un segredo (por exemplo, un *token*).
- **Notificación privada de vulnerabilidades:** permite informar dun problema de seguridade sen facelo público (ver `SECURITY.md`).
- **Regras da rama `main`** (ver a [sección 17](#17-regras-da-rama-main-rulesets)).

## 13. MSVC e o Windows SDK

Rust en Windows (o *target* `x86_64-pc-windows-msvc`) usa o ligador de Microsoft (`link.exe`) e as bibliotecas do Windows SDK. Instálanse con Visual Studio ou coas *Build Tools*, coa carga de traballo "Desenvolvemento para o escritorio con C++".

- **`dumpbin`**, das mesmas ferramentas, mostra a estrutura dun executábel, por exemplo as DLL das que depende (`/dependents`). Non está no `PATH` dunha consola normal, só na *Developer PowerShell for VS*.
- **`vswhere`** (`%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe`) é a ferramenta oficial para localizar as instalacións de Visual Studio. Os scripts úsana para atopar `dumpbin` sen depender dunha versión concreta de Visual Studio.
- **O manifesto.** `link.exe` pode incrustar o manifesto da aplicación no `.exe` (`/MANIFEST:EMBED`); `meiga` pídello desde o seu `build.rs` (ver a [sección 23](#23-manifesto-da-aplicación-e-dpi)). **`mt.exe`**, do Windows SDK, traballa cos manifestos: `mt.exe -inputresource:meiga.exe;#1 -out:arquivo.manifest` extrae o que leva un executábel. Tampouco está no `PATH` dunha consola normal: está en `%ProgramFiles(x86)%\Windows Kits\10\bin\<versión>\x64\`.

## 14. Preparar o contorno de desenvolvemento

1. Instalar [rustup](https://rustup.rs/). A versión de Rust do proxecto instálase soa a primeira vez que se executa `cargo` no cartafol.
2. Instalar Visual Studio ou as *Build Tools* coa carga de traballo de C++.
3. Instalar as ferramentas de revisión:

   ```powershell
   cargo install --locked cargo-deny
   cargo install --locked cargo-about --features cli
   ```

4. Comprobar que todo funciona:

   ```powershell
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo deny check
   .\tools\check-docs.ps1      # ligazóns da documentación
   .\tools\package.ps1         # compila en release e crea o zip en dist\
   .\tools\check-imports.ps1   # meiga.exe non depende do runtime de Visual C++
   .\tools\check-window.ps1    # meiga.exe abre a súa xanela e péchase ben
   ```

## 15. GitHub Actions

**Que é.** O sistema de integración continua (CI) de GitHub: executa tarefas automaticamente cando pasa algo no repositorio, como un PR, un *push* ou unha hora programada.

| Concepto | Que é |
|---|---|
| *Workflow* | Un proceso automático, definido nun arquivo YAML en `.github/workflows/`. |
| Evento | O que lanza o workflow: `pull_request`, `push`, `schedule`… |
| *Job* | Un conxunto de pasos que se executa nunha máquina. Os jobs dun workflow corren en paralelo, salvo que un dependa doutro. |
| *Runner* | A máquina virtual onde corre un job. GitHub crea unha nova e limpa para cada job e destrúea ao rematar. |
| Paso (*step*) | Un comando (`run`) ou unha *action* (`uses`). |
| *Action* | Un compoñente reutilizábel publicado nun repositorio de GitHub, como `actions/checkout`. |
| Artefacto | Un arquivo xerado por unha execución, que se pode descargar desde a web. |
| *Check* | O resultado, correcto ou fallido, de cada job. Aparece no PR. |

**Por que.** Cada PR compílase e próbase nunha máquina limpa e sempre igual, sen depender do estado do equipo de ninguén. Nos repositorios públicos é gratuíto.

**En meiga** hai un workflow (`ci.yml`) con tres jobs en paralelo:

- **Build and test (Windows):** ligazóns da documentación, a comprobación de que os scripts piden PowerShell 7, as probas do arnés de medición e dos escenarios de carga en PowerShell, formato, Clippy, probas, compilación *release*, paquete `.zip`, comprobación das DLL e subida do paquete como artefacto.
- **Load scenarios (bash):** ShellCheck e as probas dos escenarios de carga en bash, nunha máquina Linux.
- **Dependency policy (cargo-deny):** a política de dependencias, nunha máquina Linux. Ademais de en cada PR, execútase cada semana para detectar vulnerabilidades novas.

A explicación liña a liña está en [Código › .github](codigo/github.md).

### Seguridade do workflow

Un workflow executa código de terceiros (as actions) cun *token* de acceso ao repositorio. Por iso protéxese en varias capas:

- **Permisos mínimos:** `permissions: contents: read`. O *token* só pode ler o código.
- **Actions fixadas por SHA.** Unha etiqueta como `v7.0.1` pódese mover: quen controle o repositorio da action pode apuntala a outro commit. Pasou en marzo de 2025 coa action `tj-actions/changed-files`: un atacante moveu as súas etiquetas a un commit malicioso que escribía os segredos dos workflows nos rexistros, en miles de repositorios. O SHA completo identifica un commit concreto e non se pode cambiar. A versión queda nun comentario, e Dependabot actualiza os dous.
- **Sen credenciais gardadas:** `persist-credentials: false` ao descargar o código.
- **Sen segredos:** a CI non usa ningún.
- **Tempo máximo** en cada job (`timeout-minutes`).
- **Ferramentas verificadas:** `taiki-e/install-action` comproba o SHA-256 de cada binario que descarga.
- **Sen `RUSTFLAGS`:** esa variábel anularía as opcións de `.cargo/config.toml` (ver [Código › .github](codigo/github.md#variábeis-de-contorno)).

Antes de subilo, o workflow revisouse con dúas ferramentas de análise:

- [actionlint](https://github.com/rhysd/actionlint): erros de sintaxe, expresións e referencias incorrectas.
- [zizmor](https://github.com/zizmorcore/zizmor): problemas de seguridade (permisos, credenciais, inxección de código, actions sen fixar…).

### Imaxes dos runners

Úsanse `windows-2025` e `ubuntu-24.04`, non `windows-latest` e `ubuntu-latest`. As etiquetas `-latest` cambian de versión do sistema cando GitHub o decide, e iso pode romper a compilación sen ningún cambio no repositorio. Coa versión fixada, o cambio faise nun PR cando GitHub anuncia a retirada dunha imaxe.

### Caché e artefactos

- **Caché:** `Swatinem/rust-cache` garda entre execucións as dependencias e as compilacións, e só se garda desde `main`.
- **Artefactos:** o `.zip` de cada execución consérvase 30 días. Mentres non haxa versións publicadas (mellora futura F5), é a forma de obter un `meiga.exe` compilado pola CI.

## 16. Dependabot

**Que é.** O servizo de GitHub que vixía as dependencias. Ten tres funcións:

| Función | Que fai | En meiga |
|---|---|---|
| Alertas | Avisa se unha dependencia ten unha vulnerabilidade coñecida. | Activadas desde a subfase 0.2. |
| Actualizacións de seguridade | Abre automaticamente un PR que actualiza unha dependencia vulnerábel. | Activadas na subfase 0.4. |
| Actualizacións de versión | Abre PR periódicos coas versións novas, aínda que non haxa vulnerabilidades. | Configuradas en `.github/dependabot.yml`. |

**Configuración.** Tres ecosistemas: os crates de Rust, as actions dos workflows e a versión de Rust de `rust-toolchain.toml`. Revísanse unha vez por semana, cun único PR por ecosistema. Para os crates e as actions, só se propoñen versións publicadas hai polo menos 7 días (*cooldown*): se unha versión resulta ser maliciosa ou estar rota, adoita retirarse nese tempo. Ademais, desde o mantemento M1, Dependabot non propón as versións *minor* nin *major* de `windows-core`, só os seus parches, porque ten que ser a versión que usa o crate `windows` ([§28](#28-com-e-o-crate-windows)). Detalle en [Código › .github](codigo/github.md#githubdependabotyml).

Os PR de Dependabot pasan pola mesma CI e pola mesma revisión que calquera outro: nada se integra automaticamente.

## 17. Regras da rama `main` (*rulesets*)

**Que é.** Un *ruleset* é un conxunto de regras que GitHub aplica a unhas ramas concretas. É o mecanismo recomendado actualmente, en substitución da antiga "protección de ramas". As regras compróbanse no servidor de GitHub, así que se aplican sexa cal sexa a ferramenta coa que se traballe.

**Regras de `main`:**

| Regra | Efecto |
|---|---|
| PR obrigatorio | Ninguén pode facer *push* directo a `main`: todo cambio entra por un PR. Non se esixen aprobacións, porque en GitHub o autor dun PR non pode aprobalo, e o propietario do repositorio é quen abre os PR. A revisión faise igualmente antes de integrar. |
| Só *squash merge* | Cada PR entra como un único commit. |
| Conversas resoltas | Non se pode integrar un PR con comentarios de revisión pendentes. |
| *Checks* obrigatorios | Os tres jobs da CI teñen que pasar (o de bash, desde a subfase 0.7). Só contan se os informa GitHub Actions, non outra aplicación que use o mesmo nome. |
| Rama ao día | O PR ten que incluír o último commit de `main`, para que a CI valide exactamente o que quedará en `main`. |
| Historial lineal | Non se admiten *merge commits*. |
| Sen *force push* | Ninguén pode reescribir o historial de `main`. |
| Sen borrado | Ninguén pode borrar `main`. |
| Sen excepcións | As regras aplícanse tamén aos administradores. |
| Aprobación extra para PR de Copilot | Valor por defecto de GitHub: se o axente de Copilot abre un PR coa súa propia identidade, e non en nome dunha persoa, esíxese unha aprobación máis. Non afecta aos PR que abre a conta propietaria. |

Comprobación: un *push* directo a `main` é rexeitado con `GH013: Repository rule violations found for refs/heads/main`, indicando que os cambios deben entrar por un PR e que faltan os *checks* obrigatorios.

## 18. Markdown, Mermaid e ADR

**Markdown** é o formato de texto de toda a documentación: títulos con `#`, listas, táboas, ligazóns `[texto](destino)` e bloques de código. GitHub móstrao xa formatado.

**Anclas dos títulos.** GitHub crea unha ancla para cada título, e unha ligazón pode apuntar a ela con `#`: `tecnoloxias.md#16-dependabot`. A ancla sae do texto do título: en minúsculas, sen signos de puntuación e cos espazos cambiados por guións. As letras con acento mantéñense. Se dous títulos dan a mesma ancla, o segundo leva `-1`, o terceiro `-2`, etc.

**Mermaid** é unha linguaxe de texto para debuxar diagramas: fluxos, secuencias, dependencias… Escríbese dentro dun bloque de código marcado como `mermaid`, e GitHub debúxao directamente. Ao ser texto, os diagramas revísanse nos PR coma o resto da documentación.

**Comprobación automática.** `tools/check-docs.ps1` comproba en cada PR que as ligazóns internas apuntan a arquivos e anclas que existen, distinguindo maiúsculas e minúsculas como fai GitHub (ver [Código › ferramentas](codigo/ferramentas.md#toolscheck-docsps1)).

**ADR** (*Architecture Decision Record*): un documento curto por cada decisión importante, co seu contexto, alternativas e consecuencias. Están en [`docs/adr/`](adr/README.md).

## 19. Medición do rendemento

**Por que.** O rendemento é a prioridade número 1 de meiga, e só se pode comparar o que se mide. `tools/perf/measure.ps1` mide sempre da mesma maneira calquera terminal (meiga, o Warp, o Windows Terminal), para comparalos e para comprobar os orzamentos de cada fase. O código explícase en [Código › medición](codigo/perf.md).

### Que se mide

| Métrica | Que é | Por que importa |
|---|---|---|
| Tempo de CPU | O tempo que os fíos dun proceso estiveron nun procesador, en modo usuario (o código do programa) e en modo núcleo (o código de Windows ao que chama). Exprésase en **% dun núcleo**: 100 % é un núcleo ocupado todo o tempo, e 200 %, dous. | É o que fai que o equipo vaia lento. |
| Ciclos | Os ciclos de procesador que usaron os fíos. | Miden mellor os consumos moi pequenos (ver embaixo). |
| Cambios de contexto | As veces que un fío entrou nun procesador. Un fío que espera bloqueado non entra ata que ten algo que facer, así que, en repouso, cada cambio de contexto é un **espertar**. | O obxectivo de meiga en repouso son 0 espertares por segundo: cada espertar gasta CPU e non deixa descansar o procesador. |
| Memoria privada | A memoria que o proceso reservou só para el (*Private Bytes*; no Xestor de tarefas, *Commit size*), estea na RAM ou no arquivo de paxinación. | É o que consome de verdade o programa. |
| *Working set* | As páxinas do proceso que están na RAM nese momento, incluídas as que comparte con outros procesos, como as DLL do sistema. | Baixa cando Windows lle retira RAM ao proceso, así que serve de referencia, pero non como orzamento. |
| Fíos | Cantos fíos ten o proceso. | Un fío que espera non gasta, pero moitos fíos adoitan significar moito traballo en paralelo e moitos espertares. |

**% dun núcleo e o Xestor de tarefas.** O Xestor de tarefas mostra a CPU en porcentaxe de **toda** a máquina. Nunha máquina con 8 procesadores lóxicos, un núcleo ocupado aparece como 12,5 % (100 / 8). `measure.ps1` indica ao final entre canto hai que dividir.

**Tempo de CPU e ciclos.** Windows conta o tempo de CPU de cada fío ao ritmo do reloxo do sistema, que por defecto marca cada 15,625 ms. Un fío que esperta moitas veces para traballar uns microsegundos pode non sumar nada nalgúns tics e un tic enteiro noutros, así que, para consumos pequenos, o tempo de CPU é pouco preciso. Os ciclos lense dun contador do propio procesador (a instrución `RDTSC`), que nos procesadores actuais avanza a un ritmo constante ([QueryThreadCycleTime](https://learn.microsoft.com/windows/win32/api/realtimeapiset/nf-realtimeapiset-querythreadcycletime) e [o que conta en realidade](https://devblogs.microsoft.com/oldnewthing/20160429-00/?p=93385)). Non se deben converter a tempo, pero son a mellor forma de comparar consumos pequenos entre dúas medicións na mesma máquina.

### Como se le: `NtQuerySystemInformation`

Unha chamada a `NtQuerySystemInformation`, de `ntdll.dll`, coa clase `SystemProcessInformation`, devolve todos os procesos co detalle de todos os seus fíos: os mesmos datos que mostran o Xestor de tarefas e o Process Explorer. Leva uns milisegundos e non necesita abrir os procesos, así que funciona sen permisos de administrador tamén cos procesos protexidos, como `dwm.exe`.

| Alternativa | Por que non |
|---|---|
| `Get-Process` | Non pode ler a CPU dos procesos protexidos, como `dwm.exe`, sen permisos de administrador, e non dá os cambios de contexto. |
| Contadores de rendemento por WMI (`Win32_PerfRawData_PerfProc_Thread`) | Dan os cambios de contexto de cada fío, pero a consulta leva decenas de segundos. Usáronse para comprobar os valores. |
| `Get-Counter` | Os nomes dos contadores dependen do idioma de Windows, e os dos fíos tamén son lentos. |
| ETW, WPR e WPA | Rexistran cada evento do sistema con moito detalle. Serán a ferramenta para buscar onde se vai o tempo na Fase 9, pero son demasiado para unha medición de minutos que se repite moitas veces. |

Microsoft documenta esta función só en parte e avisa de que pode cambiar. Porén, as estruturas que se usan non cambiaron desde Windows 7, e moitas ferramentas dependen delas. Por iso os valores compróbanse con outras fontes (ver [Código › medición](codigo/perf.md#toolsperftest-measureps1)).

### C# dentro de PowerShell

`Add-Type -Path` compila un arquivo C# en memoria e carga as súas clases na sesión de PowerShell. Así, o traballo que se repite en cada fotografía vai en código compilado, moito máis rápido ca un bucle de PowerShell, e segue sendo un arquivo de texto que se le e se revisa como un script. Unha ferramenta en Rust tería que compilarse antes de cada medición e sería outro programa que manter.

.NET compila cada método a código máquina a primeira vez que se chama e, un pouco despois, recompila en segundo plano os que máis se usan, con máis optimizacións (*tiered compilation*). Ese traballo continúa uns instantes despois de que o script remate de preparar a medición. Por iso `measure.ps1` executa unha vez o código da medición e agarda 2 s antes de empezar a medir.

### O camiño ata a pantalla no Escritorio remoto

Cando un terminal debuxa, o traballo non acaba no seu proceso:

```mermaid
flowchart LR
    term["Terminal<br/>debuxa a súa xanela"] --> dwm["dwm.exe<br/>compón a pantalla"]
    dwm --> rdp["Escritorio remoto<br/>WUDFHost.exe e TermService:<br/>detectar os cambios,<br/>comprimilos e envialos"]
    rdp --> rede["Rede"]
```

- **DWM** (*Desktop Window Manager*): compón as xanelas de todos os programas na imaxe final da pantalla.
- **Adaptador de pantalla do Escritorio remoto** (*Microsoft Remote Display Adapter*): un *driver* de pantalla que corre en modo usuario dentro dun `WUDFHost.exe`, o proceso que aloxa os *drivers* en modo usuario.
- **Servizo de Escritorio remoto** (`TermService`): xestiona a conexión e envía os cambios da pantalla.

Un terminal que redebuxa moito fai traballar tamén estes procesos, e iso tamén é custo do terminal. Por iso `measure.ps1` mídeos como grupos propios, ademais do total da máquina.

### Resultados en CSV

Windows en galego ou en castelán usa a coma como separador decimal, e `Export-Csv` escribiría `1,5`. O CSV usa sempre o punto (a **cultura invariante**), para que outros scripts e programas o lean igual en calquera máquina. A táboa que se mostra na consola si usa o formato do teu idioma.

### Limitacións

- Un proceso que nace e remata entre dúas fotografías non se ve. Na práctica só afecta ao grupo `shells`: un comando curto nunha shell pode non aparecer.
- Un proceso que remata perde a CPU que gastou despois da súa última fotografía, e un fío que remata, os seus cambios de contexto. Por iso existe a columna `exited`.
- Medir tamén consome: aparece no grupo `harness` e non se suma a `system`.
- O grupo `system` inclúe todo o que corre na máquina (antivirus, actualizacións…). Para comparar terminais, repítense as medicións e mírase cada grupo.

### Tempo ata o primeiro fotograma

Canto tarda un programa en abrir a súa xanela, desde que se crea o proceso ata que a xanela está pintada. `tools/perf/measure-startup.ps1` mídeo con [`WaitForInputIdle`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-waitforinputidle), unha función de Windows que agarda a que o fío da interface dun proceso remate de arrancar e quede esperando mensaxes, sen ningunha pendente.

- Funciona porque meiga pinta a xanela **antes** de entrar no bucle de mensaxes (`UpdateWindow`, ver [Código › meiga-win](codigo/meiga-win.md#windowrun)). Un programa que pintase despois, desde o bucle, daría un tempo menor có real.
- Inclúe todo o que pasa dentro do proceso: crealo, cargar o executábel e as DLL, e o código de meiga ata o primeiro fotograma. Non inclúe o que pasa despois fóra del: que o DWM compoña a pantalla e, por Escritorio remoto, que se envíe.
- Crear un proceso xa custa uns milisegundos, que dependen da máquina e do antivirus. Por iso o script fai varios arranques, descarta os primeiros (o quecemento) e dá a mediana e o percentil 95, en vez da media (ver [Código › medición](codigo/perf.md#toolsperfmeasure-startupps1)).

### Escenarios de carga

Para comparar terminais, todos teñen que facer o mesmo traballo. Os **escenarios de carga** de `tools/perf/scenarios/` son esa carga, reproducíbel e igual en PowerShell e en bash (WSL):

| Escenario | Imita | Que lle esixe ao terminal |
|---|---|---|
| `idle` | O terminal aberto sen facer nada, por exemplo con 5 tabs. | Nada: o ideal son 0 espertares por segundo. |
| `spinner` | O indicador de progreso dunha ferramenta que traballa. | Redebuxar unha liña 10 veces por segundo. |
| `ai-stream` | Unha IA que responde nun terminal. | Redebuxar unha zona de 4 liñas 10 veces por segundo, desprazar o texto e debuxar cores, emoji, caracteres CJK e de caixa. |
| `bigfile` | Imprimir un rexistro enorme. | Procesar e mostrar uns 50 MiB tan rápido como poida. |

Os escenarios debuxan con **secuencias de escape VT**, as mesmas que usan as ferramentas de liña de comandos: mover o cursor, borrar partes da pantalla e cambiar as cores (ver a táboa en [Código › escenarios de carga](codigo/escenarios.md#que-debuxan-as-secuencias-de-escape)).

`tools/perf/run-scenario.ps1` mide varias veces seguidas (por defecto, 3 medicións de 60 s) e dá un veredicto: os resultados son **estábeis** se os ciclos do terminal varían entre medicións como moito un 10 % da media, ou un millón por segundo se iso é máis; en bigfile, se o tempo de imprimir varía como moito un 10 %. Úsanse os ciclos e non o tempo de CPU polo explicado máis arriba en *Tempo de CPU e ciclos*: un terminal gasta tan pouco que o seu tempo de CPU dá saltos dunha medición a outra. Unha medición soa pode coincidir cunha actualización de Windows ou co antivirus; varias medicións parecidas dan confianza no resultado.

## 20. bash, WSL e ShellCheck

**WSL** (*Windows Subsystem for Linux*) executa distribucións de Linux, como Ubuntu, nunha máquina virtual lixeira integrada en Windows. Unha tab de Ubuntu nun terminal de Windows lanza `wsl.exe`, que conecta a consola co Linux da máquina virtual. Os escenarios de carga teñen unha versión en **bash**, a shell habitual de Linux, para medir tamén ese camiño.

- **bash 5.** Os scripts necesitan bash 5 ou posterior (Ubuntu tráeo desde a versión 20.04), pola variábel `EPOCHREALTIME`: a hora con microsegundos, que se le sen lanzar ningún proceso.
- **Sen procesos.** En bash é habitual lanzar programas para tarefas pequenas (`date`, `sleep`), e cada un custa milisegundos de CPU. Os escenarios non lanzan ningún mentres corren: a hora sae de `EPOCHREALTIME`, e as esperas fanse cun `read` con tempo máximo sobre unha tubaxe que nunca recibe datos.
- **O disco de Windows desde WSL.** O disco de Windows vese en `/mnt/c/` a través do protocolo **9P**, moito máis lento ca o disco propio de Linux. Por iso bigfile copia o arquivo a `/tmp` antes de imprimilo, e os escenarios só miran os arquivos de coordinación unha vez por segundo.
- **Rutas.** `wslpath` converte unha ruta de Windows na de WSL (`C:\Users` → `/mnt/c/Users`). A variábel `WSLENV` indica que variábeis de contorno pasan de Windows a WSL; coa opción `/p`, a ruta tradúcese ao pasar.
- **Fins de liña.** bash non acepta os fins de liña de Windows (CRLF). O `.gitattributes` do repositorio fai que Git garde e descargue todos os arquivos con LF, así que os scripts funcionan tamén desde `/mnt/c/`.

**ShellCheck** é un analizador estático de scripts de shell: atopa erros que bash non detecta ata que chega a executar a liña, como variábeis sen comiñas que se parten en varias palabras, comandos que fallan sen que ninguén o note ou sintaxe que non é de bash. A CI pásao aos scripts de bash coas regras por defecto. Cada aviso ten un código (por exemplo, `SC2034`) cunha páxina que o explica na [wiki de ShellCheck](https://www.shellcheck.net/wiki/). Cando un aviso non se aplica, desactívase só nesa liña cun comentario `# shellcheck disable=…` e unha explicación.

## 21. `windows-sys`: as APIs de Windows desde Rust

**Que é.** Microsoft publica dous crates coas declaracións das APIs de Windows para Rust. Xéranse automaticamente desde os metadatos oficiais de Windows, así que cobren todas as funcións, estruturas e constantes, cos mesmos nomes da documentación:

| Crate | Que trae | Cando convén |
|---|---|---|
| `windows-sys` | Só as declaracións, igual que en C: funcións, estruturas, constantes e tipos. Todas as funcións son `unsafe`, e os erros indícanse como en C. | Win32 clásico: xanelas, mensaxes, GDI, procesos, arquivos. Compila en segundos. |
| `windows` | O mesmo con envoltorios máis cómodos: erros como `Result`, cadeas, e as interfaces COM con conta de referencias automática. | APIs baseadas en COM, como DirectWrite. Compila máis lento. |

**Por que `windows-sys` en `meiga-win` e `meiga-render`.** A xanela, o bucle de mensaxes e a presentación con GDI usan unhas poucas ducias de funcións Win32, que os dous crates envolven en funcións seguras. `windows-sys` non engade capas e compila moi rápido. Desde a subfase 1.3, `meiga-render` usa tamén o crate `windows`, só para DirectWrite, que é unha API COM na que os seus envoltorios aforran moito código delicado ([§28](#28-com-e-o-crate-windows)). Os dous son de Microsoft, coa licenza MIT ou Apache-2.0, e están permitidos na política de dependencias ([ADR 0006](adr/0006-licenzas-e-dependencias.md)).

**Features.** `windows-sys` divide as APIs nos mesmos espazos de nomes da documentación de Microsoft, e cada *feature* activa un (por exemplo, `Win32_UI_WindowsAndMessaging`). Só se compila o que se activa. As listas de cada crate explícanse en [Código › meiga-win](codigo/meiga-win.md#cratesmeiga-wincargotoml) e [Código › meiga-render](codigo/meiga-render.md#cratesmeiga-rendercargotoml).

**Sen bibliotecas de importación.** Para chamar a unha función dunha DLL, o ligador necesita normalmente unha **biblioteca de importación** (`.lib`) que diga en que DLL está. `windows-sys` non as usa: declara cada función co nome da súa DLL, e o compilador de Rust xera a importación el mesmo (`raw-dylib`). Encárgase o pequeno crate `windows-link`, tamén de Microsoft. Por iso `dumpbin /dependents` mostra `kernel32.dll`, de `windows-sys`, e `KERNEL32.dll`, da biblioteca estándar, que usa a biblioteca de importación do Windows SDK: son dúas entradas para a mesma DLL, que Windows carga unha soa vez, porque non distingue maiúsculas nos nomes dos arquivos. Iso foi así ata a subfase 1.4. Desde a 1.5, `alacritty_terminal` trae outra versión, `windows-sys` 0.59, que si usa unha biblioteca de importación, a do crate `windows-targets` (`windows.0.52.0.lib`), cos nomes en minúsculas. O ligador colle cada función da primeira biblioteca que a ten, e esta vai antes ca a do Windows SDK: as funcións da biblioteca estándar tamén saen dela, e `kernel32.dll` queda nunha soa entrada.

**Versión.** A 0.61.2, declarada no `Cargo.toml` raíz ([Código › workspace](codigo/workspace.md#cargotoml-raíz)), coma a 0.62.2 do crate `windows`: as dúas usan a mesma versión de `windows-link`. Dependabot propón as versións novas.

**A versión 0.100.** En setembro de 2026, o proxecto windows-rs pasou o resto dos seus crates, coma `windows-core`, á versión 0.100, con metadatos novos sacados directamente das cabeceiras do Windows SDK, e deixou `windows` e `windows-sys` para máis tarde, ata probalos ben ([Rust for Windows, agosto de 2026](https://github.com/microsoft/windows-rs/issues/4867)). Cando saian, cambiarán moito: as *features* levarán o nome das cabeceiras, coma `endpointvolume` en vez de `Win32_Media_Audio_Endpoints`, e moitas funcións cambiarán a súa forma. Adaptar meiga a eles será un PR propio; outra opción será xerar só as funcións que usa con `windows-bindgen`, coma o proxecto lles recomenda ás bibliotecas.

## 22. Xanelas Win32 e o bucle de mensaxes

**Win32** é a API clásica de Windows para os programas con xanelas. Segue sendo a base de todo: os *frameworks* modernos (WinUI, WPF, Electron, os navegadores) crean xanelas Win32 por debaixo. meiga úsaa directamente, sen ningún *framework* ([ADR 0002](adr/0002-windows-e-renderizado-cpu.md)).

| Concepto | Que é |
|---|---|
| Xanela | Un rectángulo que recibe mensaxes. Identifícase cun *handle*, o `HWND`. |
| Clase de xanela | O molde das xanelas: o nome, o *window procedure*, o cursor e a brocha do fondo. Rexístrase unha vez (`RegisterClassExW`) e cada xanela créase a partir dunha clase (`CreateWindowExW`). |
| Mensaxe | Un aviso de Windows ao programa: un número (`WM_PAINT`, `WM_SIZE`, `WM_KEYDOWN`…) e dous datos, `wParam` e `lParam`. Unhas mensaxes chegan pola cola do fío (o teclado, o rato, `WM_PAINT`, `WM_QUIT`) e outras envíanse directamente ao *window procedure* (por exemplo, as do cambio de tamaño). |
| *Window procedure* | A función que trata as mensaxes das xanelas dunha clase. O que non trata pásallo a `DefWindowProcW`, o comportamento por defecto de Windows. |
| Bucle de mensaxes | Coller a seguinte mensaxe (`GetMessageW` ou `PeekMessageW`) → `TranslateMessage` → `DispatchMessageW`, ata que chega `WM_QUIT`. Cando non hai mensaxes, o fío espera. |
| Fío da interface | Unha xanela pertence ao fío que a crea, e as súas mensaxes só se tratan nese fío. Por iso meiga ten un único fío para a interface, e os outros fíos avisarano publicando unha mensaxe ([ADR 0005](adr/0005-fios-e-fotogramas.md)). |

**Por que non gasta nada en repouso.** Mentres espera, o fío está bloqueado dentro do núcleo de Windows: Windows non o planifica, e o fío non usa ningún ciclo nin esperta. `GetMessageW` espera así ata que chega unha mensaxe. meiga, desde a subfase 1.2, espera con `MsgWaitForMultipleObjectsEx`, que esperta tamén co temporizador dos fotogramas; o temporizador só está activo mentres hai un fotograma pendente (ver [§26](#26-temporizadores-e-a-espera-do-fío-da-interface)). Se ninguén toca a xanela, non chega ningunha mensaxe. A alternativa, preguntar unha e outra vez se hai mensaxes (`PeekMessageW` nun bucle, como fan moitos xogos), ocuparía un núcleo enteiro ou, cunha pausa entre preguntas, espertaría o fío decenas de veces por segundo. Por iso meiga non usa temporizadores periódicos nin *polling*: o obxectivo de 0 espertares por segundo en repouso depende diso.

**Como se pinta.** Windows non garda o contido das xanelas dos programas: cando hai que mostrar unha parte (a xanela aparece, medra…), márcaa como **inválida** e envía `WM_PAINT`.

- `WM_ERASEBKGND`: antes de pintar, Windows pide borrar o fondo. `DefWindowProcW` énchea coa brocha da clase.
- `WM_PAINT`: o programa pinta a parte inválida. `DefWindowProcW` só a marca como válida, sen pintar nada.
- `UpdateWindow`: envía `WM_PAINT` no momento, se hai algo inválido, en vez de agardar á cola.
- Co DWM, cada xanela debúxase nunha superficie propia que o DWM compón na pantalla. Por iso, cando outra xanela deixa de tapala, non fai falta voltar pintala.

Na subfase 1.1, a brocha da clase pintaba toda a xanela. Desde a 1.2, meiga pinta desde o seu propio *framebuffer*, e a clase xa non ten brocha (ver [§25](#25-pintar-nunha-xanela-wm_paint-e-dwm)).

**GDI** (*Graphics Device Interface*) é a API clásica de debuxo en 2D de Windows: brochas, *bitmaps* e copias de rectángulos entre eles (`BitBlt`). Na subfase 1.1, meiga usábaa para pintar o fondo; desde a 1.2, para presentar o seu *framebuffer* ([ADR 0002](adr/0002-windows-e-renderizado-cpu.md), ver [§24](#24-dib-sections-e-gdi-o-framebuffer-e-a-súa-presentación)).

**Textos.** As funcións de Win32 existen en dúas versións: as que rematan en `A`, que usan a páxina de códigos do sistema, e as que rematan en `W` (*wide*), que usan UTF-16. meiga usa sempre as `W`, para que calquera carácter funcione igual en calquera Windows. Os textos de Rust son UTF-8, así que hai que convertelos (ver [Código › meiga-win](codigo/meiga-win.md#conversións)).

## 23. Manifesto da aplicación e DPI

**O manifesto** é un XML que vai dentro do `.exe`, como un recurso (de tipo `RT_MANIFEST` e número 1). Windows leo ao crear o proceso, antes de executar ningunha instrución do programa, e decide con el como executalo: os permisos, a compatibilidade e a escala. O de meiga explícase en [Código › meiga](codigo/meiga.md#cratesmeigameigaexemanifest).

**Como se incrusta.** O `build.rs` de `meiga` pídelle ao ligador que o incruste (`/MANIFEST:EMBED` e `/MANIFESTINPUT`, ver [Código › meiga](codigo/meiga.md#cratesmeigabuildrs)).

| Alternativa | Por que non |
|---|---|
| Un arquivo de recursos (`.rc`) compilado con `rc.exe`, cun crate como `embed-resource` | Unha dependencia e outra ferramenta para algo que xa fai o ligador. |
| O crate `embed-manifest` | Unha dependencia para algo que xa fai o ligador. |
| Un arquivo `meiga.exe.manifest` xunto ao `.exe` | Pódese perder ao copiar o programa. |
| Chamar a `SetProcessDpiAwarenessContext` ao comezo de `main` | Funciona, pero Microsoft recomenda o manifesto: aplícase antes de que se execute nada, tamén o código das DLL que se cargan ao arrancar. |

**UAC.** O Control de contas de usuario (*User Account Control*) fai que os programas corran cos permisos limitados do usuario, aínda que sexa administrador. Para correr como administrador, un programa ten que pedilo (elevación), e Windows mostra un aviso. `asInvoker` declara que meiga nunca o pide.

**DPI e escala.** A densidade dun monitor mídese en **DPI** (puntos por polgada). Para que as cousas teñan o mesmo tamaño físico en todos os monitores, Windows aplica unha **escala**: ao 150 %, cada píxel lóxico ocupa 1,5 píxeles reais. Cada programa declara como a trata:

| Modo | Que fai Windows | Resultado |
|---|---|---|
| Sen declarar | Debuxa o programa ao 100 % e estira a imaxe. | Borroso en pantallas con escala. |
| *System aware* | O programa escala ao arrancar segundo o monitor principal; nos outros, Windows estira a imaxe. | Borroso ao mover a xanela a un monitor con outra escala. |
| *Per monitor* (v1) | O programa escala en cada monitor e recibe `WM_DPICHANGED`. Windows non escala nada, nin a barra de título. | Nítido, pero o programa ten que escalar ata a barra de título. |
| *Per monitor* v2 | Como a v1 e, ademais, Windows escala a barra de título, os bordos e as caixas de diálogo. | Nítido e co mínimo traballo. É o que recomenda Microsoft. |

meiga usa ***per monitor* v2**: o texto ten que verse nítido a calquera escala, tamén por Escritorio remoto, e os glifos debúxanse ao seu tamaño real. A fonte créase co DPI do monitor da xanela, que dá [`GetDpiForWindow`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getdpiforwindow): 96 ao 100 %, 120 ao 125 % e 144 ao 150 %. Del sae o tamaño da cela ([§27](#27-directwrite-fontes-e-glifos)). Cando a xanela pasa a un monitor con outra escala, chega `WM_DPICHANGED`, e meiga aplica o tamaño que suxire Windows (ver [Código › meiga-win](codigo/meiga-win.md#window_proc)); desde a subfase 1.9, crea antes a fonte para a escala nova ([§50](#50-a-escala-cambia-wm_dpichanged)).

**Como se comproba.** `tools/check-window.ps1` pídelle a Windows o contexto de escala da xanela de meiga (`GetWindowDpiAwarenessContext`). Tamén se ve no Xestor de tarefas, na lapela *Detalles*, engadindo a columna *DPI Awareness*: para `meiga.exe`, *Per-Monitor (v2)*.

## 24. *DIB sections* e GDI: o *framebuffer* e a súa presentación

**O *framebuffer*.** meiga debuxa todo nunha imaxe propia en memoria, do tamaño da xanela, cun número de 32 bits por píxel. Debuxar é escribir nesa memoria, sen chamar a Windows; **presentar** é copiar á xanela as zonas que cambiaron. Así, o traballo de cada fotograma depende dos píxeles que cambian, e non do tamaño da xanela ([ADR 0002](adr/0002-windows-e-renderizado-cpu.md)).

**A *DIB section*.** Un DIB (*Device-Independent Bitmap*) é unha imaxe cun formato descrito por unha cabeceira, `BITMAPINFOHEADER`: o ancho, o alto e os bits por píxel. Unha ***DIB section***, creada con [`CreateDIBSection`](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-createdibsection), é un DIB que serve para as dúas cousas á vez: GDI pode copiar desde el, e o programa pode ler e escribir os seus píxeles directamente, porque `CreateDIBSection` lle dá a súa dirección. É a forma clásica de ter un *framebuffer* propio en Windows e presentalo con GDI.

| Formato | Que significa |
|---|---|
| 32 bits por píxel, sen compresión (`BI_RGB`) | Cada píxel ocupa 4 bytes: azul, verde, vermello e un byte que non se usa. Lido como un número de 32 bits, `0x00RRGGBB`. |
| Alto negativo | As filas van na memoria de arriba abaixo (*top-down*), como as coordenadas da xanela. Cun alto positivo, a primeira fila da memoria sería a de abaixo ([`BITMAPINFOHEADER`](https://learn.microsoft.com/windows/win32/api/wingdi/ns-wingdi-bitmapinfoheader)). |

- **A memoria.** 4 bytes por píxel: unha xanela de 1920 × 1080 son uns 8 MB. É memoria do proceso, así que conta na súa memoria privada, como a que mide `measure.ps1`.
- **Os contextos de dispositivo.** GDI debuxa e copia entre **contextos de dispositivo** (`HDC`): unha xanela ten o seu, e a *DIB section* selecciónase nun contexto en memoria (`CreateCompatibleDC` e `SelectObject`).

**Presentar con `BitBlt`.** [`BitBlt`](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-bitblt) (*bit block transfer*) copia un rectángulo de píxeles dun contexto a outro. meiga fai unha copia por cada zona que cambiou, desde o contexto da *DIB section* ata o da xanela, ao mesmo sitio e sen escalar. Por iso convén xuntar as zonas próximas: cada copia ten un custo fixo, ademais do dos seus píxeles (ver [Código › meiga-core](codigo/meiga-core.md#cratesmeiga-coresrcdamagers)).

**`GdiFlush`.** GDI pode acumular operacións e facelas máis tarde. Mentres unha copia estea pendente, o programa non debe cambiar os píxeles da *DIB section*: [`GdiFlush`](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-gdiflush) espera a que rematen todas. meiga chámaa cada vez que copia á xanela (ver [Código › meiga-render](codigo/meiga-render.md#fit-e-surface)).

**Por que GDI.** Sen GPU, como nunha máquina virtual por Escritorio remoto, Direct2D e Direct3D debuxan por software, cun rasterizador xeral (WARP). GDI fai xusto o que meiga necesita, copiar rectángulos dunha imaxe á xanela, e nada máis. O backend para equipos con GPU (F2) presentará doutra forma, detrás da mesma interface ([ADR 0002](adr/0002-windows-e-renderizado-cpu.md)).

## 25. Pintar nunha xanela: `WM_PAINT` e DWM

**A rexión inválida.** Windows leva a conta das partes de cada xanela que hai que pintar: a **rexión inválida**. Crece cando a xanela aparece ou medra, ou cando o programa chama a `InvalidateRect`. Mentres non estea baleira, a cola do fío dá [`WM_PAINT`](https://learn.microsoft.com/windows/win32/gdi/wm-paint), pero só cando non hai outras mensaxes: varias peticións xúntanse nun só repintado.

**`BeginPaint` e `EndPaint`.** Ao tratar `WM_PAINT`, [`BeginPaint`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-beginpaint) dá o contexto de dispositivo da xanela, recortado á rexión inválida, e o rectángulo que a contén (`rcPaint`). Ademais, valida a rexión: se o programa non a validase, Windows enviaría `WM_PAINT` unha e outra vez. `EndPaint` remata o repintado.

- O rectángulo pode incluír partes que non hai que pintar: cando a xanela medra en ancho e en alto, a rexión ten forma de L, e o rectángulo é o que a contén. meiga copia o rectángulo enteiro, e GDI recórtao á rexión.
- **`WM_ERASEBKGND`.** Dentro de `BeginPaint`, se fai falta, Windows pide borrar o fondo. `DefWindowProcW` faino coa brocha da clase, que meiga xa non ten. meiga contesta que o fondo xa está borrado e non fai nada: o seu `WM_PAINT` copia o *framebuffer* enteiro na zona pedida, e un borrado antes só faría pestanexar a xanela.

**Pintar fóra de `WM_PAINT`.** Un programa tamén pode pintar cando quere: [`GetDC`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getdc) dá o contexto da xanela, e `ReleaseDC` devólveo. É o que fai meiga en cada fotograma: presenta as zonas que cambiaron no momento, sen pasar por `WM_PAINT`. `WM_PAINT` queda para cando o pide Windows: cando a xanela aparece, medra ou se restaura.

**DWM.** Desde Windows 8, o ***Desktop Window Manager*** compón sempre a pantalla: cada xanela pinta nunha superficie propia, fóra da pantalla, e DWM xúntaas todas, cos seus efectos, na imaxe que se ve ([Desktop Window Manager](https://learn.microsoft.com/windows/win32/dwm/dwm-overview)). Para meiga, iso significa que:

- o que pinta non chega á pantalla no momento, senón cando DWM compón a seguinte imaxe;
- unha xanela tapada segue pintando na súa superficie, e Windows non lle avisa de que está tapada ([ADR 0009](adr/0009-xanela-que-non-se-ve.md));
- cando outra xanela deixa de tapala, DWM usa a superficie que garda, e non fai falta voltar pintala;
- ao restaurar unha xanela minimizada, Windows pide pintala enteira: comprobouse co rexistro dos fotogramas.

**Por Escritorio remoto.** O servizo de Escritorio remoto envía ao outro equipo as zonas da pantalla que cambian, codificadas. Canto máis píxeles cambian, máis traballo ten: un fotograma completo de meiga custa ao servizo moito máis ca un parcial (mídese con [`measure-frames.ps1`](codigo/perf.md#toolsperfmeasure-framesps1)). É o motivo principal de presentar só o que cambia.

## 26. Temporizadores e a espera do fío da interface

**O reloxo do sistema.** Windows planifica os fíos e fai vencer os temporizadores nos **tics** do reloxo do sistema: por defecto, 64 por segundo, un cada 15,625 ms. Un temporizador normal só vence nun tic: un de 33,3 ms adoita vencer no terceiro, aos 46,9 ms.

| Temporizador | Como avisa | Cando vence |
|---|---|---|
| [`SetTimer`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-settimer) | Cunha mensaxe, `WM_TIMER`, que só se entrega cando non hai outras mensaxes. | No seguinte tic. |
| *Waitable timer* ([`CreateWaitableTimerExW`](https://learn.microsoft.com/windows/win32/api/synchapi/nf-synchapi-createwaitabletimerexw) e `SetWaitableTimer`) | É un obxecto do núcleo, que se sinala: un fío pode esperar por el. | No seguinte tic. |
| *Waitable timer* de alta resolución (`CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`, desde Windows 10 1803) | Igual. | Case no momento pedido, sen cambiar o reloxo do sistema. |
| [`timeBeginPeriod(1)`](https://learn.microsoft.com/windows/win32/api/timeapi/nf-timeapi-timebeginperiod) | Non é un temporizador: fai que o reloxo vaia máis rápido. | Cada milisegundo, para os temporizadores do proceso, a cambio de máis cambios de tarefa e menos aforro de enerxía. |

meiga usa un *waitable timer* de alta resolución para os fotogramas, e só o activa mentres hai un fotograma pendente ([ADR 0008](adr/0008-temporizador-dos-fotogramas.md)).

**A espera do fío da interface.** O fío da interface ten que esperar dúas cousas á vez: as mensaxes da xanela e o temporizador. [`MsgWaitForMultipleObjectsEx`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-msgwaitformultipleobjectsex) bloquea o fío ata que chega unha mensaxe ou se sinala un dos obxectos que se lle pasan, que en meiga é só o temporizador. Sen fotogramas pendentes, o temporizador non está activo, e a espera é coma a de `GetMessageW`: o fío non esperta ([§22](#22-xanelas-win32-e-o-bucle-de-mensaxes)).

**Os bucles modais.** Mentres o usuario move ou redimensiona unha xanela, ou ten aberto o seu menú, Windows executa un bucle de mensaxes propio, ata que remata. Ese bucle trata as mensaxes, pero non espera polo temporizador de meiga. Por iso, entre `WM_ENTERSIZEMOVE` e `WM_EXITSIZEMOVE`, e entre `WM_ENTERMENULOOP` e `WM_EXITMENULOOP`, meiga programa tamén os fotogramas con `SetTimer`: mentres tanto, van ao ritmo dos tics, un cada 47 ms aproximadamente.

**As sesións remotas.** `GetSystemMetrics(SM_REMOTESESSION)` di se o programa corre nunha sesión de Escritorio remoto. meiga pregúntao en cada fotograma para escoller o intervalo de `max_fps = "auto"`: 30 fotogramas por segundo en remoto e 60 en local ([ADR 0005](adr/0005-fios-e-fotogramas.md), [ADR 0017](adr/0017-os-fotogramas-por-escritorio-remoto.md)). Pregúntase cada vez porque unha sesión pode pasar de local a remota sen pechar os programas: abonda con conectarse a ela por Escritorio remoto.

**O límite do Escritorio remoto.** Por defecto, o Escritorio remoto non lle envía ao cliente máis de 30 fotogramas por segundo, faga o que faga o programa. O valor `DWMFRAMEINTERVAL` (`REG_DWORD`) da clave `HKLM\SYSTEM\CurrentControlSet\Control\Terminal Server\WinStations`, no equipo ao que se conecta, sobe ese límite a 60 cando vale 15 ([Microsoft Learn](https://learn.microsoft.com/troubleshoot/windows-server/remote/frame-rate-limited-to-30-fps)). meiga non o le: aínda que a sesión permita 60, usa 30, porque, cando a xanela enteira cambia en cada fotograma, coma cando o texto se despraza durante moito tempo, 60 custarían arredor do dobre a meiga e máis ao DWM e ao Escritorio remoto, e para escribir ou cos *spinners* non cambian nada ([ADR 0017](adr/0017-os-fotogramas-por-escritorio-remoto.md)).

## 27. DirectWrite: fontes e glifos

**Que é.** DirectWrite é a API de texto de Windows: atopa as fontes instaladas, mide os seus glifos e rasterízaos. Úsana Direct2D, o Windows Terminal e os navegadores. meiga úsaa para dúas cousas: medir a fonte, para saber o tamaño da cela, e rasterizar cada glifo unha vez ([ADR 0010](adr/0010-texto-con-directwrite.md)). Está en `dwrite.dll`, que vén con Windows, e é unha API COM ([§28](#28-com-e-o-crate-windows)).

| Concepto | Que é |
|---|---|
| Factoría | O punto de entrada, que crea os demais obxectos (`DWriteCreateFactory`). A factoría compartida é a do proceso, coas súas cachés. meiga usa `IDWriteFactory2`, de Windows 8.1, a primeira co *fallback* de fontes do sistema e con antialiasing en grises en `CreateGlyphRunAnalysis`. |
| Colección de fontes do sistema | As fontes instaladas, agrupadas en familias. |
| Familia e cara (*font face*) | Unha familia, como Cascadia Mono, ten varias fontes: normal, negra, cursiva… A cara (`IDWriteFontFace`) é unha delas, coa que se miden e se debuxan os glifos. |
| Glifo | O debuxo dun carácter nunha fonte, identificado polo seu número dentro dela. `GetGlyphIndices` dá o número de cada carácter, e o 0 indica que a fonte non o ten. |
| Unidades de deseño | As medidas dunha fonte danse en unidades dun cadrado, o *em*: en Cascadia Mono, 2 048 por em. |

**De puntos a píxeles.** Un punto tipográfico é 1/72 de polgada, e o DPI di cantos píxeles ten unha polgada ([§23](#23-manifesto-da-aplicación-e-dpi)). Por iso o em mide `puntos × DPI / 72` píxeles: unha fonte de 12 puntos ten un em de 16 píxeles a 96 DPI (100 %), de 20 a 120 DPI (125 %) e de 24 a 144 DPI (150 %).

**A cela.** `GetMetrics` dá as medidas verticais da fonte: o **ascenso**, canto sobe por riba da **liña base**, a liña sobre a que se apoian as letras; o **descenso**, canto baixa por debaixo dela, para letras como a `g`; e o **espazo entre liñas** (*line gap*). `GetDesignGlyphMetrics` dá o **avance** de cada glifo: canto se move o cursor despois del, que nunha fonte monoespazada é igual para todos. meiga calcula a cela así ([Código › meiga-render](codigo/meiga-render.md#typeface)):

- o ancho, o avance do `0`, redondeado;
- a liña base, o ascenso máis a metade do espazo entre liñas, redondeada primeiro, para que o descenso tamén caiba;
- o alto, a liña base máis o descenso e a outra metade do espazo, redondeado.

| Escala | DPI | Cela de Cascadia Mono a 12 puntos |
|---|---|---|
| 100 % | 96 | 9 × 19 píxeles |
| 125 % | 120 | 12 × 24 píxeles |
| 150 % | 144 | 14 × 28 píxeles |

**Rasterizar un glifo.** `IDWriteFactory2::CreateGlyphRunAnalysis` recibe unha secuencia de glifos (*glyph run*: a cara, o tamaño do em e os números dos glifos) e a posición da liña base, e calcula a **cobertura** de cada píxel: canto o tapa o glifo, de 0 (nada) a 255 (enteiro). `GetAlphaTextureBounds` dá o rectángulo que ocupa a cobertura, e `CreateAlphaTexture` escríbea nun búfer en memoria. Non fai falta ningún dispositivo gráfico: todo é cálculo na CPU.

| Opción | En meiga | Que significa |
|---|---|---|
| Modo de renderizado | `NATURAL_SYMMETRIC` | Antialiasing en horizontal e en vertical: os bordos curvos e inclinados quedan suaves nas dúas direccións. |
| Modo de medida | `NATURAL` | As posicións dos glifos son as do deseño, sen axustalas a píxeles enteiros. |
| Axuste á grella | `ENABLED` | O *hinting* da fonte: instrucións que moven un pouco os contornos para que caian nos píxeles, e que fan nítido o texto pequeno. |
| Antialiasing | `GRAYSCALE` | Unha cobertura por píxel. ClearType daría tres, unha por subpíxel ([ADR 0010](adr/0010-texto-con-directwrite.md)). |
| Textura | `DWRITE_TEXTURE_ALIASED_1x1` | Un byte por píxel. A documentación descríbea para o texto sen antialiasing, no que cada byte vale 0 ou 255; co antialiasing en grises leva tamén os valores intermedios, como comproba unha proba. |

**O *fallback* de fontes.** Ningunha fonte ten todos os caracteres. Cando á da cela lle falta un, o *fallback* do sistema (`GetSystemFontFallback`) di, con `MapCharacters`, que fonte instalada o ten: por exemplo, unha fonte xaponesa, chinesa ou coreana para os ideogramas, ou Segoe UI Symbol para moitos símbolos. Para escoller entre varias, ten en conta a configuración rexional (*locale*): o mesmo ideograma debúxase distinto en chinés e en xaponés. DirectWrite le o texto a través dunha interface que implementa o programa, `IDWriteTextAnalysisSource` ([§28](#28-com-e-o-crate-windows)). A primeira consulta dun proceso carga os datos do *fallback* e leva uns milisegundos; as seguintes, microsegundos. Se ningunha fonte ten o carácter, debúxase o glifo 0 da fonte da cela, o dos caracteres que faltan (*.notdef*), normalmente un rectángulo.

**Por que unha caché.** Rasterizar un glifo leva microsegundos; copiar os seus píxeles xa calculados, moito menos. Por iso meiga rasteriza cada glifo a primeira vez que o debuxa e garda a súa cobertura nunha caché ([Código › meiga-render](codigo/meiga-render.md#cratesmeiga-rendersrcglyphsrs)).

**A negra e a cursiva.** Cada fonte dunha familia ten un peso (*weight*: 400 a normal, 700 a negra), un estilo (normal, cursiva ou oblicua) e un ancho. `IDWriteFontFamily::GetFirstMatchingFont` dá a fonte da familia máis parecida a un peso, un ancho e un estilo. Se a familia non ten negra ou cursiva, DirectWrite simúlaas: engrosa os contornos ou inclínaos, e `GetSimulations` dío. Cascadia Mono, nas versións actuais de Windows, é unha fonte variábel: un só arquivo cun eixe de peso, e DirectWrite mostra as súas instancias con nome (Light, Regular, SemiBold, Bold…), tamén as cursivas, coma fontes da familia. Consolas ten catro arquivos: normal, negra, cursiva e negra cursiva. meiga crea a negra, a cursiva e a negra cursiva só a primeira vez que as necesita, co tamaño de cela e a liña base da normal, para que todas encaixen na mesma grella ([Código › meiga-render](codigo/meiga-render.md#cratesmeiga-rendersrctextrs)).

**O subliñado e o riscado.** As métricas da fonte (`DWRITE_FONT_METRICS`) dan a posición e o grosor do subliñado (`underlinePosition` e `underlineThickness`) e do riscado (`strikethroughPosition` e `strikethroughThickness`), en unidades de deseño e desde a liña base cara arriba: a do subliñado é negativa, debaixo dela. meiga toma a posición coma o bordo superior da liña, como di a táboa `post` de OpenType, convértea a píxeles e mantena dentro da cela, cun grosor dun píxel polo menos.

## 28. COM e o crate `windows`

**COM** (*Component Object Model*) é o modelo de obxectos binarios de Windows: unha forma de usar os obxectos doutro código, escrito en calquera linguaxe, compartindo só unha táboa de funcións. Moitas APIs de Windows son COM: DirectWrite, Direct2D, Direct3D, WIC…

| Concepto | Que é |
|---|---|
| Interface | Un conxunto de métodos, identificado por un GUID. Un obxecto é un punteiro a unha táboa de punteiros ás súas funcións, a *vtable*. |
| `IUnknown` | A interface base de todas: `QueryInterface` (pedir outra interface do mesmo obxecto), `AddRef` e `Release`. |
| Conta de referencias | Quen garda un obxecto chama a `AddRef`, e a `Release` cando o deixa. Cando a conta chega a cero, o obxecto destrúese. |
| `HRESULT` | O resultado dun método: un número de 32 bits, negativo se é un erro. Por exemplo, `0x8007000E` significa que non hai memoria. |

**O crate `windows`.** Como `windows-sys` ([§21](#21-windows-sys-as-apis-de-windows-desde-rust)), xérase desde os metadatos oficiais de Windows, pero envolve as interfaces COM en tipos de Rust:

- cada interface é un tipo, como `IDWriteFontFace`, que fai `AddRef` ao clonalo e `Release` ao destruílo (`Drop`): a conta de referencias non se pode esquecer;
- os métodos que devolven un `HRESULT` devolven un `windows_core::Result`, cuxo erro garda o `HRESULT` e a súa mensaxe;
- un parámetro de saída que recibe un obxecto pasa a ser o valor de retorno, cando é posíbel: `DWriteCreateFactory` devolve a factoría.

Chamar aos métodos segue sendo `unsafe`, porque o compilador non pode comprobar os punteiros que se lles pasan, e cada bloque explica por que é seguro nun comentario `// SAFETY:` ([Código › meiga-render](codigo/meiga-render.md#cratesmeiga-rendersrcdwriters)). O crate divide as APIs en *features*, como `windows-sys`.

**Estruturas con obxectos.** Algunhas estruturas levan dentro un obxecto COM, como a cara dun *glyph run* (`DWRITE_GLYPH_RUN`). O crate `windows` declara eses campos como `ManuallyDrop<Option<…>>`: a estrutura non libera o obxecto ao destruírse, porque en C estas estruturas só o prestan. Quen a enche cun obxecto propio ten que liberalo despois de usala.

**Implementar unha interface: `#[implement]`.** O *fallback* de fontes pídelle o texto ao programa a través de `IDWriteTextAnalysisSource`, así que meiga ten que crear un obxecto COM. A macro `#[implement(IDWriteTextAnalysisSource)]`, sobre unha estrutura de Rust, xera a *vtable*, `IUnknown` e a conta de referencias, e o programa só escribe os métodos da interface, no trait `IDWriteTextAnalysisSource_Impl`. O código que xera nomea o crate `windows-core`, e por iso `meiga-render` depende tamén del. Ten que ser o mesmo `windows-core` que usa o crate `windows`: con dúas versións, as interfaces de `windows` implementan o trait `Interface` dunha, a macro pide o da outra, e non compila. Por iso Dependabot só propón os parches de `windows-core`, que valen coa versión de `windows`; as versións novas soben a man, xunto co `windows` ([§16](#16-dependabot)).

**As DLL.** Como `windows-sys`, o crate `windows` importa as funcións sen bibliotecas de importación (`windows-link`). Ademais de `dwrite.dll`, por el `meiga.exe` importa dúas DLL do sistema:

- `combase.dll`, polo *free-threaded marshaler* de COM (`CoCreateFreeThreadedMarshaler`). Os obxectos de `#[implement]` pódense usar desde calquera fío (son *áxiles*), e o código que lles pide interfaces inclúeo sempre, tamén para as referencias débiles. Desactivalo (`Agile = false`) non quita a importación, comprobouse;
- `oleaut32.dll`, polas descricións dos erros: ao converter un `HRESULT` nun erro, `windows-core` le a que deixou o obxecto, se a hai (`GetErrorInfo`), nunha cadea de COM (`SysStringLen` e `SysFreeString`).

## 29. O ancho dos caracteres: `unicode-width`

Nun terminal, cada carácter ocupa unha cela ou dúas, e algúns ningunha. Unicode dá a cada carácter unha propiedade, o seu **ancho de Asia oriental** ([UAX #11](https://www.unicode.org/reports/tr11/)), e os terminais decídeno con ela:

| Caracteres | Celas | Exemplos |
|---|---|---|
| Anchos (*Wide*) e de ancho completo (*Fullwidth*) | 2 | Os ideogramas CJK (`中`), os silabarios xaponeses, o hangul e a maioría dos emoji (`😀`). |
| Os demais | 1 | As letras latinas, gregas e cirílicas, os díxitos, a puntuación, as frechas e as liñas de caixa. |
| Sen ancho | 0 | Os acentos que se combinan coa letra anterior (`e` seguida de U+0301 vese como `é`), o espazo de ancho cero e o *zero width joiner*. |
| De control | — | O tabulador, o salto de liña… Non se debuxan: son ordes para o terminal. |

- Os caracteres **ambiguos** (*Ambiguous*), como as letras gregas ou `°`, ocupan unha cela fóra dos contextos CJK, como recomenda o propio UAX #11.
- **Por que importa.** O ancho co que meiga debuxa ten que ser o mesmo que usan o núcleo do terminal, para colocar os caracteres na grella, e ConPTY, para mover o cursor. Se non coinciden, o cursor desaxústase e o texto móvese. `alacritty_terminal` usa o crate **`unicode-width`** ([ADR 0003](adr/0003-nucleo-vt-alacritty-terminal.md)), e meiga usa o mesmo, na mesma versión 0.2. O ConPTY empaquetado mide igual co *flag* `PSEUDOCONSOLE_GLYPH_WIDTH_WCSWIDTH`; o de Windows ignórao ([§31](#31-conpty-a-pseudoconsola-de-windows)).
- **Sen a *feature* `cjk`.** Por defecto, `unicode-width` trae tamén táboas para os contextos CJK, nos que os ambiguos ocupan dúas celas. meiga non as usa, e desactívaas (`default-features = false`). Pero Cargo compila cada crate unha soa vez, coa unión das *features* que piden todos os que o usan, e desde a subfase 1.5 `alacritty_terminal` pide as de por defecto: as táboas CJK voltan estar, cerca de 1 KB máis en `meiga.exe`. O ancho que dá `width()`, o que usan meiga e `alacritty_terminal`, é o mesmo con elas ou sen elas.
- **Os grafemas.** O que unha persoa ve como un carácter pode ser varios: unha letra e un acento que se combina con ela, unha bandeira (dous indicadores rexionais) ou unha familia de emoji unidos con *zero width joiner*. Xuntalos nunha cela é traballo da subfase 8.1; ata entón, os caracteres sen ancho non ocupan ningunha cela e non se debuxan.

## 30. Mesturar o texto co fondo: gamma e contraste

**A cobertura dá a cor.** Un píxel cunha cobertura do 50 % está a metade dentro do glifo. A súa cor ten que estar entre a do fondo e a do texto, pero onde?

- **Mestura lineal:** a media dos valores dos dous píxeles, canle a canle. É o máis simple, pero os valores dos píxeles non son proporcionais á luz que emite a pantalla: o espazo de cor sRGB codifícaa cun gamma de arredor de 2,2, e 128 é moito menos da metade da luz de 255. Por iso, coa mestura lineal, o texto claro sobre fondo escuro vese máis fino, e o escuro sobre fondo claro, máis groso.
- **Mestura con gamma:** as dúas cores elévanse a un expoñente, o **gamma**, mestúranse segundo a cobertura e o resultado elévase ao inverso. É mesturar en algo máis próximo á luz. DirectWrite e Direct2D fano co gamma do sistema, así que o resultado depende da cor do texto.
- **Contraste:** ademais, DirectWrite reforza a cobertura do texto escuro, que co gamma quedaría demasiado fino.

**A táboa de tons.** meiga fai a mestura unha vez por cada par de cores: calcula os 256 tons entre o fondo e o texto, un por cada cobertura, e gárdaos nunha táboa (ver [Código › meiga-render](codigo/meiga-render.md#blending-e-shades)). Debuxar un píxel de texto é ler a táboa coa súa cobertura. Para a cobertura *a*, cun gamma *γ* e un contraste *k*:

- a cobertura reforzada é *a′* = *a* (*k* + 1) / (*a k* + 1);
- en cada canle, coas cores entre 0 e 1, o ton é ((1 − *a′*) · fondo^*γ* + *a′* · texto^*γ*)^(1/*γ*);
- o contraste só se aplica ao texto escuro: *k* = 0,5 × (1 − luminosidade), coa luminosidade (0,30 R + 0,59 G + 0,11 B) / 255. Para o texto branco, *k* é 0, e para o negro, 0,5.

**Os valores.** γ = 1,5 e un contraste de 0,5, escollidos comparando capturas de meiga e do Windows Terminal coa mesma fonte, o mesmo tamaño e as mesmas cores. A rasterización é exactamente a mesma (o mesmo número de píxeles cubertos, enteiros e parciais), e a suma da cobertura dunha liña, a súa **tinta**, coincide cunha diferenza menor do 0,5 %, en texto claro sobre fondo escuro e ao revés. Serán configurábeis na subfase 8.3 ([ADR 0010](adr/0010-texto-con-directwrite.md)).

**Por que non os valores do sistema.** `CreateRenderingParams` dá o gamma e o contraste que o usuario axusta co axustador de texto ClearType, pero leva uns milisegundos ao arrancar, e a corrección que aplica Direct2D é máis complexa. A táboa simple, axustada contra o Windows Terminal, dá a mesma tinta.

## 31. ConPTY: a pseudoconsola de Windows

**Que é.** En Unix, un terminal fala cos programas a través dun **pseudoterminal**: o programa escribe texto con secuencias de escape (VT) para mover o cursor, cambiar a cor ou borrar, e o terminal interprétaas e debúxaas. O que escribe o usuario chega ao programa polo mesmo camiño. Os programas de consola de Windows non funcionan así: chaman á API de consola (escribir nunha posición, cambiar a cor dunha cela, ler os eventos do teclado…), que atende o **anfitrión da consola**, `conhost.exe`, e este debuxa na súa propia xanela. **ConPTY** (Windows 10 1809) é un anfitrión da consola sen xanela: atende a API de consola dos programas e traduce o que mostran a texto con secuencias VT, que escribe nunha tubaxe. Ao revés, le doutra tubaxe o que envía o terminal (texto e as secuencias das teclas) e convérteo en eventos de entrada.

| Concepto | Que é |
|---|---|
| Pseudoconsola (`HPCON`) | O *handle* que devolve `CreatePseudoConsole`, que recibe o tamaño en celas, as dúas tubaxes e uns *flags*. |
| Anfitrión | O proceso que fai de consola: `conhost.exe`, o de Windows, ou `OpenConsole.exe`, o empaquetado. ConPTY arráncao sen xanela (`--headless`), un por pseudoconsola. |
| Programa | O que se lanza na pseudoconsola, con `CreateProcessW` e o atributo `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE`. El e os programas que lance conéctanse á consola. |
| Tubaxe de entrada | meiga escribe nela, e ConPTY le. |
| Tubaxe de saída | ConPTY escribe nela texto UTF-8 con secuencias VT, e meiga le. |
| Pechar | `ClosePseudoConsole` envía `CTRL_CLOSE_EVENT` a cada programa conectado. Cando remataron todos, o anfitrión remata e a tubaxe de saída péchase. |

**Os dous ConPTY** ([ADR 0004](adr/0004-conpty-empaquetado.md) e [ADR 0011](adr/0011-fin-e-peche-das-sesions.md)):

| | O de Windows | O empaquetado |
|---|---|---|
| Onde está | En `kernel32.dll`: `CreatePseudoConsole`, `ClosePseudoConsole`… | En `conpty.dll`, ao lado de `meiga.exe`: `ConptyCreatePseudoConsole`, `ConptyClosePseudoConsole`… |
| Anfitrión | `conhost.exe`, de Windows. | `OpenConsole.exe`, ao lado de `conpty.dll`. |
| Versión | A do Windows de cada máquina. | A do paquete NuGet, a mesma en todas ([§33](#33-nuget-e-as-sinaturas-authenticode)). |
| `ClosePseudoConsole` | Volta de inmediato desde Windows 11 24H2; antes, espera ata que remata o anfitrión. Desde o mantemento M2, meiga chámao nun fío propio. | Volta de inmediato. |
| Medir os caracteres con `wcswidth` | Non: ignora o *flag*. | Si. |
| A pregunta dun programa polos atributos do terminal (*DA1*, `ESC [ c`) | Respóndea o anfitrión, coa súa resposta, coma `ESC [ ? 61 ; 6 ; 7 ; 21 ; … c`: non chega ao terminal. Viuse no mantemento M2, co paso 5 de [`check-tabs.ps1`](codigo/ferramentas.md#toolscheck-tabsps1). | Pásaa ao terminal, e a resposta deste, ao programa: con meiga, `ESC [ ? 6 c`. |

meiga usa o empaquetado se os dous arquivos están ao lado de `meiga.exe`, e se non, o de Windows. Fan falta os dous: sen `OpenConsole.exe`, `conpty.dll` arrancaría sen avisar o `conhost.exe` de Windows.

**Os *flags*.** O ConPTY empaquetado acepta estes, que declara o `conpty.h` do paquete:

| *Flag* | Valor | Que fai |
|---|---|---|
| `PSEUDOCONSOLE_INHERIT_CURSOR` | `0x1` | Empeza na posición do cursor que xa tiña o terminal, e espera a que o terminal lla diga. meiga non o usa. |
| `PSEUDOCONSOLE_GLYPH_WIDTH_GRAPHEMES` | `0x08` | Mide o texto por grafemas, como o Windows Terminal. |
| `PSEUDOCONSOLE_GLYPH_WIDTH_WCSWIDTH` | `0x10` | Mide cada carácter co seu ancho de Unicode, como `wcswidth` e como `unicode-width` ([§29](#29-o-ancho-dos-caracteres-unicode-width)). meiga usa este. |
| `PSEUDOCONSOLE_GLYPH_WIDTH_CONSOLE` | `0x18` | Mide como a consola clásica. |
| `PSEUDOCONSOLE_AMBIGUOUS_IS_WIDE` | `0x20` | Os caracteres ambiguos ocupan dúas celas. |

O ConPTY empaquetado pásalle a medida ao seu anfitrión como unha opción (`--textMeasurement wcswidth`). O de Windows non coñece estes *flags*: a pseudoconsola créase igual, sen ningunha opción para o anfitrión.

**O que escribe ao arrancar.** Antes de nada, o ConPTY empaquetado escribe `ESC [ 1 t`, unha orde *XTWINOPS* que di que a xanela non está minimizada. Despois pídelle ao terminal os seus atributos (*DA1*, `ESC [ c`) e activa os eventos de foco (`ESC [ ? 1004 h`) e o **win32-input-mode** (`ESC [ ? 9001 h`), co que o terminal pode enviar cada tecla como un evento completo de Windows ([ADR 0004](adr/0004-conpty-empaquetado.md)). Non espera a resposta de DA1, pero desde a versión 1.25.261109001 úsaa cando chega, para saber se o terminal fai operacións rectangulares, coma copiar unha rexión da pantalla (*DECCRA*); ata entón ignorábaa, por un erro ([microsoft/terminal#20772](https://github.com/microsoft/terminal/issues/20772)). A resposta de meiga, `ESC [ ? 6 c`, é a dun VT102, que non as fai. Ao rematar, desactiva os dous modos (`ESC [ ? 1004 l` e `ESC [ ? 9001 l`). O de Windows activa os mesmos modos, sen DA1, e empeza borrando a pantalla (`ESC [ 2 J`). Desde a subfase 1.5, o terminal de meiga entende todo isto e responde a DA1 ([§35](#35-as-secuencias-de-control)); o exemplo da 1.4 móstrao tal cal ([Código › meiga-win](codigo/meiga-win.md#cratesmeiga-winexamplesconptyrs)).

**Os desprazamentos.** Un programa da consola pode mover unha rexión da pantalla con [`ScrollConsoleScreenBuffer`](https://learn.microsoft.com/windows/console/scrollconsolescreenbuffer), coma vi ao desprazar o texto, ou PowerShell con `$Host.UI.RawUI.ScrollBufferContents`. O ConPTY ten que facelo na súa consola e contarllo ao terminal: se o terminal fai operacións rectangulares, con elas; se non, lendo a rexión e escribíndoa outra vez no seu sitio. Ata a versión 1.25.260930003, ese segundo camiño escribía as filas desaliñadas cando o destino quedaba en parte fóra da rexión permitida: ao subir unha rexión unha fila, as filas quedaban onde estaban e a última perdíase baixo o recheo, na consola e na pantalla do terminal ([microsoft/terminal#20773](https://github.com/microsoft/terminal/issues/20773)). A 1.25.261109001 arránxao; e cando o programa despraza a pantalla enteira e enche con espazos, envía `ESC [ H` e `ESC [ n M` ou `ESC [ n L`, borrar ou inserir *n* liñas arriba, en vez de escribila enteira. meiga usa esa versión desde o mantemento M1 ([Subfases › M1](subfases/m1-mantemento.md)).

**A entrada.** O ConPTY acepta tanto texto e secuencias VT clásicas como os eventos do win32-input-mode. Intro envíase como `CR` (`\r`), que é o que envía esa tecla nun terminal.

**Pechar.** `ClosePseudoConsole` envía `CTRL_CLOSE_EVENT` aos programas conectados, como cando se pecha a xanela dunha consola: dun en dun, do máis novo ao máis vello. Windows dálle a cada un o tempo de `SPI_GETHUNGAPPTIMEOUT`, 5 s, para atendelo, e despois remátao e pasa ao seguinte. Un programa que remata así sae co código `0xC000013A` ([§32](#32-procesos-tubaxes-e-eventos)).

- Antes de Windows 11 24H2, o `ClosePseudoConsole` de Windows espera ata que remata o anfitrión, e o anfitrión non remata mentres teña saída pendente que ninguén le. Por iso non se pode chamar no fío da interface nin no fío que le a saída. Microsoft dío na documentación de [`ClosePseudoConsole`](https://learn.microsoft.com/en-us/windows/console/closepseudoconsole), e vese no código do ConPTY: na versión 1.18.10301.0, [`ConptyClosePseudoConsole`](https://github.com/microsoft/terminal/blob/v1.18.10301.0/src/winconpty/winconpty.cpp#L556-L559) pecha con `INFINITE`, e [`_ClosePseudoConsoleMembers`](https://github.com/microsoft/terminal/blob/v1.18.10301.0/src/winconpty/winconpty.cpp#L352-L385) pecha os *handles* e despois agarda polo proceso do anfitrión, e había outro peche cun límite de tempo, [`ConptyClosePseudoConsoleTimeout`](https://github.com/microsoft/terminal/blob/v1.18.10301.0/src/winconpty/winconpty.cpp#L568-L571); na 1.25.3131.0, a do empaquetado, [`_ClosePseudoConsoleMembers`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/winconpty/winconpty.cpp#L395-L415) só pecha os *handles*, e o peche con límite xa non está. Windows tampouco ten un peche con límite.
- Se a pseudoconsola se pecha nos primeiros milisegundos dun programa, mentres aínda se está a conectar a ela, o anfitrión e o programa poden quedar esperando un polo outro. Pode ser o programa da sesión ou un que este acaba de arrancar. Se pasan 10 s sen que remate ningún dos programas que tiña a sesión ao pechala, meiga remata todos os do seu *job* ([§32](#32-procesos-tubaxes-e-eventos) e [ADR 0011](adr/0011-fin-e-peche-das-sesions.md)), tamén despois de pechar a xanela: desde o mantemento M2, meiga agarda por iso antes de saír ([§61](#61-o-fin-dun-proceso-e-dos-seus-fíos) e [ADR 0026](adr/0026-o-peche-das-sesions-ao-sair.md)).
- Os dous puntos xuntos: co ConPTY de Windows anterior a 24H2, o peche dunha sesión bloqueada non volta ata que rematan os seus programas, e quen os remata é o escritor, despois de pechar. Por iso, desde o M2, co ConPTY de Windows, o escritor pecha a pseudoconsola nun fío propio, curto, que ninguén agarda ([ADR 0026](adr/0026-o-peche-das-sesions-ao-sair.md), decisión 6). Co empaquetado, péchaa el mesmo.

**Liberar a referencia.** O Windows Terminal chama a `ConptyReleasePseudoConsole` despois de arrancar a shell: así, o anfitrión remata cando se desconecta o último programa da consola, aínda que a shell xa saíse. meiga non o fai: as súas sesións rematan cando remata a shell ([ADR 0011](adr/0011-fin-e-peche-das-sesions.md)).

## 32. Procesos, tubaxes e eventos

**Os *handles*.** Windows identifica cada obxecto do núcleo que abre un programa (un proceso, unha tubaxe, un evento, un arquivo…) cun *handle*, e o obxecto vive mentres alguén teña un aberto. Cada *handle* péchase unha vez, con `CloseHandle`. En Rust, `OwnedHandle`, da biblioteca estándar, é un *handle* que se pecha só ao destruílo.

**As tubaxes.** `CreatePipe` crea unha tubaxe anónima: dous *handles*, un para escribir e outro para ler, cun búfer entre eles do tamaño que se pide, aproximadamente.

- `ReadFile` bloquea o fío ata que hai algo que ler, e devolve o que haxa, ata o tamaño do búfer. Cando se pecharon todos os *handles* do outro extremo e xa non queda nada, falla con `ERROR_BROKEN_PIPE`: é o fin da tubaxe. Unha lectura de 0 bytes non é o fin: significa que o outro lado escribiu 0 bytes.
- `WriteFile` bloquea ata que o escribiu todo. Se o búfer está cheo, espera a que o outro lado lea.
- Son **síncronas**: cada operación bloquea o fío ata que remata. Un fío bloqueado non gasta CPU, e por iso cada sesión ten un fío para ler e outro para escribir ([ADR 0005](adr/0005-fios-e-fotogramas.md)). A alternativa, a E/S **solapada** (`OVERLAPPED`), permite que un mesmo fío faga varias operacións á vez, a cambio de bastante máis código.

**A herdanza.** Un *handle* pode ser herdábel: cando un proceso crea outro con `bInheritHandles` a `TRUE`, o novo recibe unha copia de todos os herdábeis. Se un programa herdase o extremo de escritura da tubaxe de saída, a tubaxe non se pecharía cando remata o ConPTY, e `ReadFile` esperaría para sempre. Por iso meiga crea as tubaxes sen herdanza e lanza os programas con `bInheritHandles` a `FALSE`.

**Lanzar un programa.** `CreateProcessW` recibe a liña de comandos (o programa e os seus argumentos, nun único texto que pode modificar, así que ten que ser unha copia escribíbel) e unha `STARTUPINFOEXW`:

- Se o programa non leva ruta, búscao no cartafol de meiga, no cartafol actual, nos do sistema e no `PATH`, e engade `.exe` se non ten extensión.
- Desde a subfase 2.5, meiga dálle tamén o contorno do programa novo, coma un bloque de variábeis (`lpEnvironment`, coa opción `CREATE_UNICODE_ENVIRONMENT`), e o cartafol onde empeza (`lpCurrentDirectory`) ([§57](#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)). Ata entón, o programa herdaba os de meiga.
- A **lista de atributos** leva opcións extra para o proceso novo. `InitializeProcThreadAttributeList` chámase dúas veces: a primeira só di cantos bytes necesita para o número de atributos que se lle pide, e a segunda prepara a lista na memoria reservada. `UpdateProcThreadAttribute` engade un atributo, e `DeleteProcThreadAttributeList` libera a lista ao final. meiga usa dous: `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE`, co `HPCON` como valor, e `PROC_THREAD_ATTRIBUTE_JOB_LIST`, co *job* da sesión. O valor dun atributo pode ser un punteiro, e entón o que apunta ten que durar tanto coma a lista.
- `EXTENDED_STARTUPINFO_PRESENT` dille que a estrutura é a ampliada, a que leva a lista.
- `STARTF_USESTDHANDLES` con *handles* nulos: o programa non ten entrada nin saída estándar propias, e usa as da pseudoconsola. Sen isto, podería quedar coas de meiga.
- Devolve dous *handles*, o do proceso e o do seu primeiro fío, e o identificador do proceso.

**Os eventos e as esperas.** Un **evento** (`CreateEventW`) é un obxecto que está sinalado ou non. `SetEvent` sinálao. Se é de **reinicio automático**, a espera que o atopa sinalado volta deixalo sen sinalar; se é de **reinicio manual**, segue sinalado ata que alguén o reinicia, e todas as esperas o atopan sinalado. `WaitForSingleObject` e `WaitForMultipleObjects` bloquean o fío ata que se sinala un dos obxectos, ou ata un tempo máximo; se hai varios sinalados, `WaitForMultipleObjects` di o primeiro da lista, e agarda como moito 64 obxectos á vez ([§61](#61-o-fin-dun-proceso-e-dos-seus-fíos)). Con `bWaitAll` a `TRUE`, `WaitForMultipleObjects` espera ata que estean sinalados todos. O *handle* dun proceso sinálase cando o proceso remata: un fío pode esperar á vez por un evento e polo fin dun proceso, sen gastar nada mentres tanto.

**Os *jobs*.** Un *job* (`CreateJobObjectW`) agrupa procesos para tratalos xuntos. Un proceso pode crearse xa nun *job*, co atributo `PROC_THREAD_ATTRIBUTE_JOB_LIST` (desde Windows 10), e os procesos que crea entran nel tamén. Un proceso non pode saír dun *job*, pero os que crea si, se o piden (`CREATE_BREAKAWAY_FROM_JOB`) e o *job* o permite: `JOB_OBJECT_LIMIT_BREAKAWAY_OK`, un dos límites **estendidos**, que se fixan con `SetInformationJobObject` e a estrutura `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`. Se non o permite, o programa que o pide non arranca. `TerminateJobObject` remata todos os procesos do *job* á vez, co código que se lle diga, e `QueryInformationJobObject` con `JobObjectBasicProcessIdList` dá a lista dos seus procesos. Para esperar por un proceso que non creou, un programa ábreo con `OpenProcess`, pedindo só o dereito `SYNCHRONIZE`: mentres teña ese *handle*, Windows non reutiliza o identificador do proceso. Pechar o último *handle* dun *job* non remata os seus procesos, salvo co límite `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. Desde Windows 8, un proceso pode estar en varios *jobs* aniñados, así que meiga pode crealos aínda que el mesmo xa corra nun *job*. Cada sesión de meiga ten un, sen ese límite: só se usa para rematar unha sesión bloqueada ([ADR 0011](adr/0011-fin-e-peche-das-sesions.md)).

**Os códigos de saída.** `GetExitCodeProcess` dá o código co que rematou un proceso, ou `STILL_ACTIVE` (259) se aínda non rematou. `TerminateProcess` remata un proceso no momento, co código que se lle diga, sen deixarlle facer nada máis; `TerminateJobObject` fai o mesmo con todos os do *job*.

| Código | Que significa |
|---|---|
| 0 | O programa rematou sen erros. |
| 1, 2… | O programa rematou cun erro; cada programa ten os seus códigos. meiga remata co 1 os programas dunha sesión bloqueada ([ADR 0011](adr/0011-fin-e-peche-das-sesions.md)). |
| `0xC000013A` (`STATUS_CONTROL_C_EXIT`) | Un programa de consola que rematou por un Ctrl+C ou porque se pechou a súa consola. |
| `0xC0000142` (`STATUS_DLL_INIT_FAILED`) | O programa non chegou a arrancar: por exemplo, porque a súa consola se pechou mentres se conectaba a ela. |

**Cargar unha DLL.** `LoadLibraryExW` carga unha DLL e `GetProcAddress` dá a dirección dunha das súas funcións, que en Rust se converte nun punteiro a función coa súa firma (`mem::transmute`). meiga carga `conpty.dll` coa ruta completa e coas opcións `LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR` e `LOAD_LIBRARY_SEARCH_SYSTEM32`: as DLL que ela necesite só se buscan no seu cartafol e en System32, nunca no cartafol actual nin no `PATH`, onde alguén podería deixar unha DLL falsa.

**Os fíos en Rust.** `std::thread::Builder` crea un fío cun nome, que se ve nos depuradores e nos perfís de WPA, e devolve o seu `JoinHandle`, co que se pode agardar a que remate ([§61](#61-o-fin-dun-proceso-e-dos-seus-fíos)). O nome pono o propio fío cando arranca ([§63](#63-crear-os-procesos-fóra-do-fío-da-interface)). Os datos que comparten varios fíos van nun `Arc`, unha conta de referencias atómica, e, se cambian, nun `Mutex`. Se un fío falla (*panic*) co `Mutex` collido, o `Mutex` queda **envelenado**, e quen o colla despois recibe un erro. En meiga, os datos dos seus `Mutex` nunca quedan a medias, así que se collen igual (`PoisonError::into_inner`).

## 33. NuGet e as sinaturas Authenticode

**NuGet** é o xestor de paquetes de .NET, e nuget.org, o seu repositorio público. Microsoft publica alí o ConPTY do Windows Terminal, `Microsoft.Windows.Console.ConPTY`, coa licenza MIT ([ADR 0004](adr/0004-conpty-empaquetado.md)).

- **O paquete** (`.nupkg`) é un arquivo zip cos arquivos do paquete, un `.nuspec` cos seus datos (versión, licenza, autores) e a sinatura de nuget.org (`.signature.p7s`). O do ConPTY leva `conpty.dll` e `OpenConsole.exe` para x86, x64 e ARM64, e o `conpty.h` coas declaracións das funcións. meiga só usa os dous arquivos de x64.
- **As versións** do ConPTY seguen as do Windows Terminal: a 1.25.261109001, a que usa meiga desde o mantemento M1, é a do Windows Terminal 1.25.3131.0, da serie 1.25. As de proba levan un sufixo, como `1.26.260930004-preview`, e as demais son **estábeis**. Microsoft segue publicando arranxos da serie anterior (1.24), así que a última versión publicada non é sempre a estábel máis nova.
- **As APIs.** nuget.org ten a API v3, en `api.nuget.org`, e mantén a v2, en `www.nuget.org/api/v2`: `package/<id>/<versión>` descarga un paquete, e `FindPackagesById()` lista as versións dun paquete nun XML (Atom), en páxinas unidas por ligazóns `next`. `tools/fetch-conpty.ps1` usa a v2, porque nalgunhas redes a conexión con `api.nuget.org` falla.

**O SHA-256** é unha función *hash* criptográfica: o mesmo arquivo dá sempre os mesmos 32 bytes, e na práctica é imposíbel atopar outro arquivo co mesmo resultado. O script garda a versión e o SHA-256 do paquete (`Get-FileHash`), e falla se o arquivo descargado non é exactamente o mesmo. Así, a versión fixada non pode cambiar sen que se note, nin por un erro nin por un ataque.

**Authenticode** é a sinatura de código de Windows: unha sinatura dixital dentro do propio `.exe` ou `.dll`, co certificado de quen o asina. `Get-AuthenticodeSignature` comproba que o arquivo non cambiou despois de asinalo e que o certificado é de confianza (`Status` `Valid`), e di quen o asinou (`SignerCertificate.Subject`). O script comproba que `conpty.dll` e `OpenConsole.exe` están asinados por Microsoft Corporation: se algún día se fixase por erro un paquete que non fose de Microsoft, fallaría.

## 34. `alacritty_terminal` e `vte`: o núcleo do terminal

Dous crates do proxecto Alacritty fan o traballo central do terminal ([ADR 0003](adr/0003-nucleo-vt-alacritty-terminal.md)), detrás da fachada de meiga ([ADR 0012](adr/0012-fachada-do-terminal.md)):

| Crate | Que fai | Licenza |
|---|---|---|
| `vte` 0.15.0 | O **parser**: separa o texto das secuencias de control e chama a unha función por cada orde. | Apache-2.0 ou MIT |
| `alacritty_terminal` 0.26.0 | O **terminal**: a grella, o historial, o cursor, os modos e as respostas. Usa `vte`, e reexpórtao. | Apache-2.0 |

**O parser.** `vte` é unha máquina de estados, a que describiu Paul Williams para os terminais VT de DEC: le byte a byte e, segundo o estado no que está (texto, despois dun ESC, dentro dunha secuencia CSI, dentro dunha cadea OSC…), cada byte é texto, parte dunha secuencia ou unha orde. Garda o estado entre unha lectura e a seguinte, así que unha secuencia partida en dúas lecturas lese igual. Tamén decodifica o UTF-8. Enriba, `ansi::Processor` entende cada secuencia e chama ao método correspondente dun `Handler`: `input` para cada carácter, `goto` para mover o cursor, `set_title`, `terminal_attribute` para as cores e os estilos… O `Term` de `alacritty_terminal` é un `Handler`.

**A grella.** `Term` garda a pantalla nunha `Grid` de filas (`Row`) de celas (`Cell`), e enriba dela o historial, ata as liñas que se lle digan: meiga garda 10 000. Cada cela ten:

| Campo | Que é |
|---|---|
| `c` | O carácter. Unha cela baleira ten un espazo, e a cela onde empezou un tabulador, `\t`. |
| `fg`, `bg` | As cores do texto e do fondo: unha con nome (`Named`: as 16 da paleta e as cores por defecto), unha das 256 da paleta (`Indexed`) ou unha RGB (`Spec`). |
| `flags` | Os estilos (negra, tenue, cursiva, os subliñados, riscado, inverso e oculto) e as marcas dos caracteres anchos: `WIDE_CHAR` na metade esquerda, `WIDE_CHAR_SPACER` na dereita, e `LEADING_WIDE_CHAR_SPACER` na última cela dunha fila cando un carácter ancho non cabía nela e pasou á seguinte. |
| `extra` | O que teñen poucas celas: os caracteres de ancho cero que se combinan co anterior, a cor do subliñado e a ligazón (OSC 8). |

**O tamaño.** `Term::new` e `Term::resize` reciben o tamaño a través do trait `Dimensions`: as filas da pantalla, as columnas e o total de liñas. O mínimo son dúas columnas (`MIN_COLUMNS`) e unha fila: un carácter ancho ocupa dúas celas, e nunha grella dunha columna escribiríase fóra da fila. Cando cambia o ancho, `alacritty_terminal` volta repartir o texto das liñas longas (*reflow*).

**O que cambia (*damage*).** `Term::damage` di que cambiou desde que se lle dixo que xa se leu (`reset_damage`): a pantalla enteira (`Full`) ou, para cada fila, a columna da esquerda e a da dereita do que cambiou (`Partial`). Márcase a pantalla enteira cando todo se move ou pode cambiar: ao desprazar o texto (un salto de liña na última fila desprázao), ao cambiar á pantalla alternativa, ao borrala, ao cambiar o tamaño ou a paleta e ao reiniciar o terminal. O texto que se escribe non se marca cela a cela: márcanse as posicións polas que pasa o cursor, e as columnas do medio quedan dentro do rango da fila. Algúns efectos secundarios quedan fóra: escribir sobre unha metade dun carácter ancho borra a outra metade, e esa cela non se marca. Por iso meiga compara as filas enteiras que cambiaron ([ADR 0012](adr/0012-fachada-do-terminal.md)).

**Os eventos.** O que non é a grella, o `Term` avísao a un `EventListener`, que recibe cada `Event` por referencia (`&self`):

| Evento | Que é | En meiga |
|---|---|---|
| `PtyWrite` | Unha resposta para o programa ([§35](#35-as-secuencias-de-control)). | Gárdase, para enviarlla. |
| `Title`, `ResetTitle` | O programa cambiou o título, ou volta ao do terminal. | Ata a 3.1, o título que dá o programa. Desde a 3.1, non se usan: o título lévao o terminal ([§65](#65-os-títulos-da-tab)). |
| `Bell` | A campá. | Un aviso, desde a fase 2. |
| `ClipboardStore` | Copiar un texto (OSC 52) ao portapapeis ou á selección primaria. | Só ao portapapeis. |
| `ClipboardLoad` | Ler o portapapeis para o programa. | Nunca chega: `Osc52::OnlyCopy`. |
| `ColorRequest`, `TextAreaSizeRequest` | Preguntas polas cores e polo tamaño en píxeles, que necesitan o renderizador. | Respóndense coa paleta e co tamaño da cela, no seu lugar entre as outras respostas ([ADR 0013](adr/0013-da-saida-a-pantalla.md)). |
| `CursorBlinkingChange`, `MouseCursorDirty`, `Wakeup`, `Exit`, `ChildExit` | Para a interface e o bucle de eventos de Alacritty. | Non se usan. |

**O que meiga non usa.** `alacritty_terminal` ten tamén o seu propio PTY e o seu bucle de eventos (`tty` e `event_loop`, cos crates `polling`, `miow` e `piper`), a selección, o modo vi e a busca con expresións regulares (`regex-automata`). meiga só usa o `Term` e o parser: compílase todo, pero o ligador elimina o que non se chama. Sen as *features* por defecto, non usa `serde`.

**A memoria.** Cada `Processor` reserva 2 MiB ao crearse, para gardar a saída das actualizacións sincronizadas ([§35](#35-as-secuencias-de-control)), aínda que o programa nunca as use. Esa memoria cóntase como reservada (*commit*), pero non entra no *working set* mentres ninguén a escribe.

## 35. As secuencias de control

Os programas de consola mesturan co texto **secuencias de control**, que o terminal non mostra, senón que executa. Todas empezan cun carácter de control, case sempre ESC (`0x1B`):

| Tipo | Forma | Exemplos |
|---|---|---|
| Carácter de control (C0) | Un byte de `0x00` a `0x1F` | `BEL` (`0x07`) fai soar a campá; `CR` leva o cursor ao principio da liña; `LF` báixao unha liña; `HT` é o tabulador e `BS` retrocede unha cela. |
| Escape | `ESC` e un carácter | `ESC c` (*RIS*) reinicia o terminal; `ESC 7` e `ESC 8` gardan e recuperan a posición do cursor. |
| CSI | `ESC [`, números separados por `;` (ou por `:`, os subparámetros), algún byte intermedio e un byte final | `ESC [ 2 ; 3 H` leva o cursor á fila 2, columna 3; `ESC [ 31 m` pon o texto en vermello. |
| OSC | `ESC ]`, un número, `;`, un texto, e `BEL` ou `ESC \` ao final | `ESC ] 0 ; título BEL` cambia o título. |

CAN (`0x18`) e SUB (`0x1A`) cancelan a secuencia que se estaba a ler, e un ESC no medio dunha secuencia empeza outra. Os outros caracteres de control execútanse sen interromper a secuencia. `vte` ignora unha secuencia CSI con máis de 32 números ou con máis de 2 bytes intermedios.

**Cores e estilos** (*SGR*, `ESC [ … m`):

| Código | Que fai |
|---|---|
| `0` | Volta ao texto normal. |
| `1`, `2`, `3` | Negra, tenue, cursiva. |
| `4`, e `4:2`, `4:3`, `4:4` ou `4:5` | Subliñado; dobre, ondulado, de puntos ou de trazos. |
| `7`, `8`, `9` | Inverso (troca as cores do texto e do fondo), oculto, riscado. |
| `30`–`37`, `90`–`97` | A cor do texto: as 8 normais e as 8 brillantes, as 16 primeiras da paleta. |
| `40`–`47`, `100`–`107` | O mesmo, para o fondo. |
| `38;5;n`, `48;5;n` | Unha das 256 cores da paleta: 0–15, as anteriores; 16–231, un cubo de 6 × 6 × 6; e 232–255, grises. |
| `38;2;r;g;b`, `48;2;r;g;b` | Unha cor polas súas compoñentes (*truecolor*). |
| `39`, `49` | A cor por defecto do texto e do fondo. |

**Os modos.** `ESC [ ? n h` activa o modo privado *n*, e `ESC [ ? n l` desactívao (*DECSET* e *DECRST*). Os que meiga ofrece:

| Modo | Para que |
|---|---|
| `1` | As frechas envían as secuencias do modo aplicación. |
| `25` | Mostrar o cursor. |
| `1000`, `1002`, `1003` | O programa quere os clics do rato; tamén os movementos cun botón premido; ou todos os movementos. Activar un desactiva os outros. |
| `1004` | Avisar ao programa cando a xanela gaña ou perde o foco. |
| `1005`, `1006` | Os informes do rato en UTF-8 ou co formato SGR. Activar un desactiva o outro. |
| `1007` | Na pantalla alternativa, a roda do rato envía frechas. Está activo ao principio. |
| `1049` | A pantalla alternativa, a dos programas a pantalla completa, como vim, htop ou less. |
| `2004` | *Bracketed paste*: marcar o principio e o fin do texto pegado. |
| `2026` | As actualizacións sincronizadas, máis abaixo. |
| `9001` | *win32-input-mode*: as teclas como eventos completos de Windows ([§31](#31-conpty-a-pseudoconsola-de-windows)). `alacritty_terminal` ignórao, e sígueo meiga no *handler* de `vte`, que lle dá os modos na súa orde ([ADR 0032](adr/0032-o-escaner-osc.md)). |

Ademais, `ESC =` e `ESC >` activan e desactivan o modo aplicación do teclado numérico; `ESC [ 20 h`, que un salto de liña leve tamén o cursor ao principio da liña (*LNM*); e `ESC [ n SP q` (*DECSCUSR*) cambia a forma do cursor: bloque (1 e 2), subliñado (3 e 4) ou barra (5 e 6), pestanexando (os impares) ou fixo (os pares). O 0 volta á forma por defecto, que en meiga é a barra que pestanexa ([§38](#38-o-cursor-de-windows-pestanexo-tempo-e-grosor)).

**As respostas.** Algunhas secuencias son preguntas, e o terminal responde escribindo na entrada do programa, como se fose o teclado:

| Pregunta | Resposta | Que di |
|---|---|---|
| `ESC [ c` (*DA1*) | `ESC [ ? 6 c` | Que terminal é: un compatíbel co VT102. O ConPTY pregunta ao arrancar. |
| `ESC [ > c` (*DA2*) | `ESC [ > 0 ; 2600 ; 1 c` | A versión: a de `alacritty_terminal`, 0.26.0. |
| `ESC [ 5 n` (*DSR*) | `ESC [ 0 n` | Que todo está ben. |
| `ESC [ 6 n` (*DSR*) | `ESC [ fila ; columna R` | A posición do cursor. |
| `ESC [ 18 t` (*XTWINOPS*) | `ESC [ 8 ; filas ; columnas t` | O tamaño da grella. |
| `ESC [ 14 t` (*XTWINOPS*) | `ESC [ 4 ; alto ; ancho t` | O tamaño da grella en píxeles: as celas polo tamaño dunha cela. |
| `ESC ] 4 ; n ; ? ST` | `ESC ] 4 ; n ; rgb:rrrr/gggg/bbbb ST` | A cor *n* da paleta, con catro cifras hexadecimais por compoñente: `#16181D` é `rgb:1616/1818/1d1d`. |
| `ESC ] 10 ; ? ST`, `ESC ] 11 ; ? ST` e `ESC ] 12 ; ? ST` | `ESC ] 10 ; rgb:… ST`, e o mesmo co 11 e o 12 | A cor do texto, a do fondo e a do cursor. |

`ST` é o final dunha OSC: a resposta remata coma a pregunta, con `BEL` ou con `ESC \`. A orde das respostas é a das preguntas: moitos programas preguntan pola cor do fondo e despois polos atributos do terminal (`ESC [ c`), á que responden todos, para saber, se esta chega primeiro, que o terminal non responde a outra ([ADR 0013](adr/0013-da-saida-a-pantalla.md)).

`ESC [ 22 t` e `ESC [ 23 t` gardan e recuperan o título ([§65](#65-os-títulos-da-tab)). `ESC [ 1 t`, que o ConPTY envía ao arrancar, pide restaurar a xanela se está minimizada, e ignórase.

**O título e o portapapeis.** `ESC ] 0 ; texto BEL` e `ESC ] 2 ; texto BEL` cambian o título; con un texto baleiro, a tab volta ao seu ([§65](#65-os-títulos-da-tab)). `ESC ] 52 ; c ; base64 BEL` copia ao portapapeis un texto codificado en base64. Con `?` no lugar do texto, pediría lelo, e meiga nunca o permite: calquera programa, tamén un servidor remoto ao que te conectas por SSH, podería ler o que copiaches. `p` e `s` no lugar de `c` son a selección primaria de X11, que Windows non ten.

**As actualizacións sincronizadas.** Un programa que redebuxa moito, como un editor ou unha IA que reescribe a súa zona de estado, pode escribir `ESC [ ? 2026 h` antes e `ESC [ ? 2026 l` despois: o terminal garda o que hai entre as dúas e móstrao de vez, sen fotogramas a medio debuxar. Se o fin non chega, móstrao igual aos 150 ms, ou cando xa garda 2 MiB. Cada `ESC [ ? 2026 h` que chega mentres está aberta pon a hora límite outros 150 ms despois: un programa que a abre unha e outra vez mantena aberta ata eses 2 MiB. `vte` garda a saída e coñece a hora límite, pero non ten temporizador: antes de cada fotograma, meiga consúltaa (`sync_deadline`) e, se xa pasou, remata a actualización (`end_sync`); se non, programa o temporizador dos fotogramas para esa hora ([ADR 0012](adr/0012-fachada-do-terminal.md), [ADR 0013](adr/0013-da-saida-a-pantalla.md)). Faino tamén coa xanela minimizada, que non debuxa fotogramas: mentres a actualización está aberta, `vte` garda tamén as preguntas do programa, e este esperaría a resposta ata que se restaurase a xanela. Desde a subfase 2.3, ao mostrar unha tab, meiga remata no momento a que deixase aberta o seu programa: o que escribiu nela mentres a tab estaba oculta conta coma escrito oculta ([ADR 0020](adr/0020-a-barra-de-tabs.md), decisión 10).

**O escáner de meiga.** Antes do parser, un escáner le os mesmos bytes para atopar o que di a shell e `vte` ignora: o cartafol e as marcas do *prompt*, OSC 7, 9;9 e 133 ([ADR 0007](adr/0007-integracion-coa-shell.md) e [ADR 0032](adr/0032-o-escaner-osc.md)). Busca o `]` con `memchr`, un crate que compara 16 ou 32 bytes á vez con instrucións SIMD, e mira se ten un ESC xusto diante, ou, nunha lectura con moitos `]` sen ESC, busca a parella `ESC ]` con `memmem`, do mesmo crate; así non se para nas outras secuencias; desde alí le cada OSC coas mesmas regras ca `vte`, así que ve un OSC só cando `vte` o vería ([§68](#68-o-cartafol-e-o-prompt-que-di-a-shell) e [Código › meiga-core](codigo/meiga-core.md#cratesmeiga-coresrctermscannerrs)). Ata a 4.1 seguía `?9001`, e parábase en cada ESC: con saída chea de cores, iso custaba arredor do 3 % do tempo do terminal.

## 36. Avisar á xanela desde outro fío: `PostMessage`

Cada xanela pertence ao fío que a creou: só ese fío recibe as súas mensaxes, e é o que debe debuxar nela ([§22](#22-xanelas-win32-e-o-bucle-de-mensaxes)). Os outros fíos, como o lector dunha sesión, teñen que pedirllo. Windows ofrece tres formas:

| Función | Que fai | Por que non, ou por que si |
|---|---|---|
| [`SendMessageW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-sendmessagew) | Chama ao procedemento da xanela, no fío da xanela, e agarda a que remate. | O fío que a envía queda bloqueado: se a interface agarda por algo que ten ese fío, ningún dos dous avanza. |
| [`PostThreadMessageW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-postthreadmessagew) | Deixa a mensaxe na cola do fío, sen xanela, e volta de inmediato. | Microsoft avisa de que se perde se o fío está nun bucle modal, como o que fai Windows mentres se move ou se redimensiona a xanela ([§26](#26-temporizadores-e-a-espera-do-fío-da-interface)). |
| [`PostMessageW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-postmessagew) | Deixa a mensaxe na cola da xanela e volta de inmediato. | A que usa meiga. A cola admite como moito 10 000 mensaxes publicadas, así que non se pode enviar unha por cada bloque de saída. |

**As mensaxes propias.** Os números desde [`WM_APP`](https://learn.microsoft.com/windows/win32/winmsg/wm-app) (`0x8000`) ata `0xBFFF` son para as mensaxes privadas dun programa, que ningún control nin Windows usa; os desde `WM_USER` (`0x0400`) son das clases de xanela, e os controles úsanos. meiga usa `WM_APP` para o aviso do fío lector, `WM_WAKE`.

**Cando chega.** A mensaxe espera na cola ata que o fío da interface a colle: se chega antes de que empece o bucle de mensaxes, por exemplo porque o programa escribiu moi rápido, atende cando empeza. `MsgWaitForMultipleObjectsEx` esperta cunha mensaxe publicada ([§26](#26-temporizadores-e-a-espera-do-fío-da-interface)). Se a xanela xa non existe, `PostMessageW` falla sen máis.

**Un aviso, non unha cola de traballo.** O aviso só leva un dato, no `wParam`, que ten 64 bits: desde a 2.2, o número da tab do fío lector. Só di «mira o terminal desta tab». O fío lector só o envía se non había outro pendente, cunha marca que comparte coa interface baixo o mesmo *lock* ca o terminal, e a interface quítaa cando o le. Así, por moita saída que chegue, nunca hai máis dun aviso de cada tipo e de cada tab na cola ([ADR 0013](adr/0013-da-saida-a-pantalla.md)). Mentres unha tab está oculta, a interface non quita as marcas da súa pantalla, do seu título nin do seu portapapeis, e a saída do seu programa non a volta espertar por elas ([ADR 0019](adr/0019-varias-sesions-e-tabs-en-segundo-plano.md)).

## 37. A paleta e os estilos das celas

**As 16 cores.** As secuencias de cor do terminal (*SGR*, [§35](#35-as-secuencias-de-control)) non din que cor exacta é «vermello»: cada terminal ten a súa paleta. meiga usa a do esquema *Campbell*, a de por defecto no Windows Terminal e na consola de Windows, coas súas propias cores para o texto e o fondo:

| | Normais (`30`–`37`) | Brillantes (`90`–`97`) |
|---|---|---|
| Negro | `#0C0C0C` | `#767676` |
| Vermello | `#C50F1F` | `#E74856` |
| Verde | `#13A10E` | `#16C60C` |
| Amarelo | `#C19C00` | `#F9F1A5` |
| Azul | `#0037DA` | `#3B78FF` |
| Magenta | `#881798` | `#B4009E` |
| Cian | `#3A96DD` | `#61D6D6` |
| Branco | `#CCCCCC` | `#F2F2F2` |

O texto e o fondo por defecto (`39` e `49`) non son ningunha delas: en meiga, `#D4D7DD` e `#16181D`. O cursor é da cor do texto.

**As 256 cores.** Despois das 16 vén un cubo de 6 × 6 × 6 cores, da 16 á 231: a cor `16 + 36 r + 6 g + b`, onde cada compoñente, de 0 a 5, vale `00`, `5F`, `87`, `AF`, `D7` ou `FF`. Da 232 á 255, 24 grises, de `8` a `238` en pasos de 10. Son as do xterm, e todos os terminais as usan. As cores *truecolor* (`38;2;r;g;b`) non pasan pola paleta.

**Cambiar a paleta.** Un programa pode cambiar a cor *n* da paleta (`ESC ] 4 ; n ; cor ST`), a do texto (`ESC ] 10`), a do fondo (`ESC ] 11`) e a do cursor (`ESC ] 12`), e voltar á orixinal (`ESC ] 104`, `110`, `111` e `112`). A cor escríbese como `#RRGGBB` ou `rgb:RR/GG/BB`. As celas gardan o número da cor, non a cor, así que o texto que xa está na pantalla cambia tamén, coma no xterm: meiga compara a paleta en cada copia do que cambiou, e se cambiou, volta debuxalo todo, marxes incluídas.

**Os estilos.** Así debuxa meiga cada cela ([Código › meiga](codigo/meiga.md#cratesmeigasrcviewrs)):

| Estilo | Como se debuxa |
|---|---|
| Negra (`1`), cursiva (`3`) | Coa fonte negra, cursiva ou negra cursiva da familia ([§27](#27-directwrite-fontes-e-glifos)), sen cambiar a cor. |
| Inverso (`7`) | O texto coa cor do fondo, e o fondo coa do texto. |
| Tenue (`2`) | A cor do texto, despois do inverso, un terzo do camiño cara á do fondo. |
| Oculto (`8`) | Só o fondo. |
| Subliñado (`4`, `4:2`–`4:5`) | Unha liña simple, dobre, ondulada, de puntos ou de trazos, da cor do texto, onde di a fonte. Os puntos e as ondas van sempre nos mesmos sitios da fila, contados desde a esquerda da xanela, aínda que un fotograma debuxe só unha parte dela. |
| Riscado (`9`) | Unha liña da cor do texto, onde di a fonte. |
| Carácter ancho | Ocupa dúas celas ([§29](#29-o-ancho-dos-caracteres-unicode-width)), e o cursor sobre el tamén. |

Os terminais non coinciden en todo: o xterm, por exemplo, pode debuxar a negra coa cor brillante en vez de coa fonte negra.

## 38. O cursor de Windows: pestanexo, tempo e grosor

Windows chama *caret* ao cursor do texto (o *cursor* é o do rato), e ten catro axustes del:

| Axuste | Como se le | Que é |
|---|---|---|
| Pestanexo activado | [`GetSystemMetrics`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getsystemmetrics)`(SM_CARETBLINKINGENABLED)` | Distinto de 0 se o cursor debe pestanexar. O Escritorio remoto pode desactivalo, para aforrar eses fotogramas. |
| Tempo do pestanexo | [`GetCaretBlinkTime`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getcaretblinktime) | Os milisegundos de cada metade do pestanexo, visíbel e oculto: 530 por defecto. `INFINITE` se non pestanexa, e 0 se hai un erro. |
| Tempo de espera | [`SystemParametersInfoW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow)`(SPI_GETCARETTIMEOUT)` | Os milisegundos sen actividade despois dos que o cursor deixa de pestanexar: 5 000 por defecto. |
| Grosor | `SystemParametersInfoW(SPI_GETCARETWIDTH)` | O ancho do cursor en píxeles á escala do 100 %: o «grosor do cursor de texto» da configuración de accesibilidade, 1 por defecto. |

**Como os usa meiga** ([ADR 0013](adr/0013-da-saida-a-pantalla.md)). O cursor só pestanexa se a xanela ten o foco, se o pestanexo está activado e o seu tempo vai de 1 a 10 000 ms, coma no Windows Terminal, e se o programa non pediu un cursor fixo. Deixa de pestanexar, visíbel, cando pasa o tempo de espera sen ningún cambio na pantalla: así, en repouso, a xanela non esperta. O grosor da barra, do subliñado e do contorno escálase co DPI da xanela, redondeado: 2 píxeles ao 150 % co grosor de 1. meiga le os axustes ao arrancar e cada vez que a xanela recupera o foco, porque poden cambiar mentres corre: por exemplo, ao conectarse á sesión por Escritorio remoto.

**As formas.** O programa escolle a forma con *DECSCUSR* ([§35](#35-as-secuencias-de-control)) e ocúltao con `ESC [ ? 25 l`. Sen o foco, meiga debuxa sempre un rectángulo baleiro, que non pestanexa, coma o Windows Terminal. Co bloque, o carácter de debaixo debúxase coa cor do fondo sobre a do cursor.

## 39. O foco e o título da xanela

**O foco** é a xanela que recibe o teclado. Cando unha xanela o gaña, Windows envíalle [`WM_SETFOCUS`](https://learn.microsoft.com/windows/win32/inputdev/wm-setfocus), e cando o perde, `WM_KILLFOCUS`. meiga usa o foco para o cursor ([§38](#38-o-cursor-de-windows-pestanexo-tempo-e-grosor)) e, desde a subfase 1.7, para avisar ao programa que o pediu (`ESC [ ? 1004 h`, [§42](#42-as-teclas-no-terminal-win32-input-mode-e-vt)). Só a xanela que ten o foco recibe o teclado ([§41](#41-o-teclado-en-windows)).

**O primeiro plano.** A xanela de primeiro plano é a que está a usar a persoa, a da barra de título activa ([`GetForegroundWindow`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getforegroundwindow)). Cada fío ten a súa xanela activa e a súa xanela co foco, que normalmente son a de primeiro plano ou ningunha. Pero unha xanela que abre un programa en segundo plano, coma unha comprobación automática, pode ser a activa do seu fío e recibir `WM_SETFOCUS` sen estar en primeiro plano; e pode non haber ningunha en primeiro plano, por exemplo co cliente do Escritorio remoto minimizado. Por iso, antes de deixar que un programa copie ao portapapeis, meiga mira as dúas cousas ([ADR 0015](adr/0015-o-rato-a-seleccion-e-o-portapapeis.md)).

**O título.** [`SetWindowTextW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setwindowtextw) cambia o texto da barra de título, que tamén mostra a barra de tarefas. Envíalle `WM_SETTEXT` á xanela, así que meiga chámaa desde o fío da interface, despois de que o fío lector avise de que o programa cambiou o título ([§36](#36-avisar-á-xanela-desde-outro-fío-postmessage)). Desde a subfase 2.3, no seguinte fotograma, e non co aviso: así, un programa que cambia o título sen parar fai como moito unha chamada por intervalo de fotograma, e non miles por segundo ([ADR 0020](adr/0020-a-barra-de-tabs.md)). Se o programa non pon ningún, o título é «meiga». Desde a subfase 2.9, a xanela non ten a barra de título de Windows, e o título só se ve na barra de tarefas e en Alt+Tab ([§62](#62-o-marco-da-xanela-e-a-barra-de-título)).

## 40. A liña de comandos en Windows

**Un texto, non unha lista.** En Windows, un programa recibe a súa liña de comandos coma un só texto ([`GetCommandLineW`](https://learn.microsoft.com/windows/win32/api/processenv/nf-processenv-getcommandlinew)), e é el quen a divide en argumentos. Os programas en C e en Rust (`std::env::args_os`) divídena coas regras do *runtime* de C de Microsoft, as mesmas ca [`CommandLineToArgvW`](https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-commandlinetoargvw):

- os espazos e os tabuladores separan os argumentos, salvo entre comiñas dobres;
- unha barra invertida só é especial xusto antes dunhas comiñas: `2n` barras e unhas comiñas son `n` barras e o principio ou o fin dun texto entre comiñas; `2n + 1` barras e unhas comiñas son `n` barras e unhas comiñas no argumento;
- o primeiro, o nome do programa, é distinto: chega ata o seguinte espazo, ou vai entre comiñas, sen barras especiais. Por iso non pode ter comiñas.

**Lanzar un programa cos seus argumentos.** [`CreateProcessW`](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw) tamén recibe un só texto. meiga recibe o programa e os seus argumentos xa divididos, e ten que xuntalos outra vez de forma que o programa os divida igual ([Código › meiga-core](codigo/meiga-core.md#cratesmeiga-coresrcshellrs)): un argumento sen espazos, tabuladores nin comiñas, e non baleiro, vai tal cal; os outros, entre comiñas, cunha barra antes de cada comiña e as barras que van antes dunha comiña, ou do final, dobradas. Así, `C:\my scripts\a.ps1` vai como `"C:\my scripts\a.ps1"`, e `say "hi"` como `"say \"hi\""`. `cmd.exe` é a excepción: le o resto da liña coas súas propias regras (`cmd /?`).

**Onde busca o programa.** Se o nome non leva ruta, `CreateProcessW` búscao no cartafol de `meiga.exe`, no cartafol actual, nos cartafoles do sistema e de Windows e, por último, nos do `PATH`, e engádelle `.exe` se non ten extensión. Se non o atopa, falla co erro 2, «non se atopa o arquivo»: ata a subfase 2.4, era o que facía que meiga probase Windows PowerShell (`powershell`) cando PowerShell 7 (`pwsh`) non estaba instalado. Desde a 2.5, os perfís que atopa meiga levan a ruta completa de cada shell ([§57](#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)).

**O fin das opcións.** `--` é un costume dos programas de Unix, que tamén segue meiga: o que vén despois non son opcións, aínda que empece por `-`. meiga le as súas opcións ata o primeiro argumento que non o é, que é o programa: as opcións que veñen despois son do programa.

## 41. O teclado en Windows

**As mensaxes das teclas.** A xanela que ten o foco ([§39](#39-o-foco-e-o-título-da-xanela)) recibe unha mensaxe cando unha tecla baixa e outra cando sobe ([*Keyboard Input Overview*](https://learn.microsoft.com/windows/win32/inputdev/about-keyboard-input)):

| Mensaxe | Cando |
|---|---|
| [`WM_KEYDOWN`](https://learn.microsoft.com/windows/win32/inputdev/wm-keydown) e `WM_KEYUP` | Unha tecla baixa ou sobe. Mentres segue premida, o teclado repítea, e chegan máis `WM_KEYDOWN`. |
| [`WM_SYSKEYDOWN`](https://learn.microsoft.com/windows/win32/inputdev/wm-syskeydown) e `WM_SYSKEYUP` | O mesmo, con Alt premido, e para F10: as **teclas do sistema**. |
| [`WM_CHAR`](https://learn.microsoft.com/windows/win32/inputdev/wm-char) e `WM_SYSCHAR` | O carácter que escribe unha tecla, sen Alt ou con el. |
| [`WM_DEADCHAR`](https://learn.microsoft.com/windows/win32/inputdev/wm-deadchar) e `WM_SYSDEADCHAR` | Unha tecla morta, máis abaixo. |

As das teclas levan dous datos:

- **O código de tecla virtual** (*virtual-key code*, `VK_…`, no `wParam`): que tecla é na distribución do teclado. A tecla que escribe A é `0x41` en calquera distribución; as que non teñen unha letra nin un número levan códigos `OEM`, e a ñ do teclado español é `VK_OEM_3` ([lista](https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes)). Alt é `VK_MENU`.
- **O `lParam`:** as repeticións (bits 0–15), o **código de exploración** (*scan code*, bits 16–23), que di onde está a tecla no teclado, sexa cal sexa a distribución; se é unha **tecla estendida** (bit 24): as que non tiñan os primeiros teclados do PC, coma as frechas, Insert, Supr, Inicio, Fin, RePáx e AvPáx fóra do teclado numérico, o Ctrl e o Alt dereitos, e o Intro e a / do teclado numérico; se Alt está premido (bit 29); se a tecla xa estaba abaixo (bit 30); e se sobe (bit 31).

**Os caracteres.** O bucle de mensaxes chama a [`TranslateMessage`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-translatemessage) antes de lle dar a mensaxe á xanela ([§22](#22-xanelas-win32-e-o-bucle-de-mensaxes)). Se a tecla que baixa escribe algo na distribución do fío, `TranslateMessage` publica na cola `WM_CHAR`, co carácter en UTF-16: unha unidade ou, para os de fóra do plano básico, coma a maioría dos emoji, dúas mensaxes, unha con cada metade (*surrogate*). Ctrl cunha letra escribe o seu código de control (Ctrl+C, `0x03`). Na cola, as mensaxes publicadas van antes ca as do teclado e do rato, así que, co teclado de verdade, o carácter é a seguinte mensaxe que recibe a xanela.

**As teclas mortas.** No teclado español e galego, ´ e ¨ non escriben nada ao baixar: `TranslateMessage` publica `WM_DEADCHAR`, e a tecla seguinte escribe o carácter composto (´ e a, á). Se non se poden xuntar, a tecla seguinte escribe dous: ´ e x escriben ´x. A tecla morta pendente é parte do estado do teclado do fío.

**AltGr.** Windows describe AltGr coma o Ctrl esquerdo e o Alt dereito premidos á vez. Por iso Ctrl e Alt cunha tecla poden escribir un carácter: AltGr+2, @, no teclado español.

**O teclado numérico con Alt.** Alt e un número no teclado numérico, por exemplo 0225, escriben ese carácter, á, cando Alt sobe: o `WM_CHAR` chega despois de soltar Alt, a única tecla que escribe ao subir.

**O estado das teclas.** [`GetKeyboardState`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getkeyboardstate) dá 256 bytes, un por tecla: o bit alto, se está abaixo, e o baixo, se está activada (Bloq Maiús, Bloq Num e Bloq Despr). É o estado de cando se publicou a mensaxe que se está a tratar, non o do teclado neste instante. [`ToUnicodeEx`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-tounicodeex) di que escribe unha tecla cun estado; desde Windows 10 1607, cun *flag* (o bit 2), sen cambiar a tecla morta pendente.

**As teclas do sistema.** `DefWindowProcW` dálles significado: Alt+F4 pecha a xanela; Alt+Espazo abre o seu menú, que lle pide antes á xanela cun `WM_SYSCOMMAND` ([§62](#62-o-marco-da-xanela-e-a-barra-de-título)); Alt só e F10 entran no modo do menú; e Alt cunha letra busca no menú unha tecla de acceso e, se non a hai, fai soar un aviso. meiga só lle pasa as dúas primeiras ([ADR 0014](adr/0014-o-teclado.md)) e, desde a 2.9, abre ela o menú que pide Alt+Espazo ([ADR 0027](adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md)).

**A distribución do teclado.** Cada fío ten unha distribución activa, que identifica un número (*HKL*): o idioma na metade baixa e o teclado na alta. `040A0456`, por exemplo, é o galego (`0x0456`) co teclado español (`0x040A`). Por defecto, cambiar a distribución cámbiaa en toda a sesión, salvo que se permita unha por xanela (en *Configuración*, *Hora e idioma*, *Escritura*, *Configuración avanzada do teclado*). Unha xanela pídelle a outra que cambie a súa con `WM_INPUTLANGCHANGEREQUEST`.

**Simular teclas.** `SendInput` simula o teclado de verdade, pero as teclas van á xanela que ten o foco. Outro programa tamén pode publicar as mensaxes das teclas nunha xanela, sen o foco, con `PostMessageW`, e `TranslateMessage` convérteas en caracteres coma as de verdade. Hai dúas diferenzas: as mensaxes publicadas non cambian o estado das teclas, así que as modificadoras hai que poñelas á parte, con [`AttachThreadInput`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-attachthreadinput), que fai que dous fíos compartan ese estado, e [`SetKeyboardState`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setkeyboardstate); e os caracteres que publica `TranslateMessage` quedan despois das mensaxes que xa estaban publicadas, así que a seguinte mensaxe pode ser outra tecla. Así funciona `check-keyboard.ps1` ([Código › ferramentas](codigo/ferramentas.md#toolscheck-keyboardps1)).

## 42. As teclas no terminal: win32-input-mode e VT

**Os eventos da consola.** Os programas de consola de Windows len cada tecla coma un evento ([`KEY_EVENT_RECORD`](https://learn.microsoft.com/windows/console/key-event-record-str)): se baixa ou sobe, as repeticións, o código de tecla virtual, o de exploración, o carácter en UTF-16 e as teclas modificadoras e de bloqueo:

| Bit | Tecla |
|---|---|
| `0x0001`, `0x0002` | Alt dereito, Alt esquerdo. |
| `0x0004`, `0x0008` | Ctrl dereito, Ctrl esquerdo. |
| `0x0010` | Maiús. |
| `0x0020`, `0x0040`, `0x0080` | Bloq Num, Bloq Despr e Bloq Maiús activados. |
| `0x0100` | Unha tecla estendida ([§41](#41-o-teclado-en-windows)). |

Cada pulsación son polo menos dous eventos, ao baixar e ao subir, e tamén as teclas modificadoras teñen os seus. Ao subir, o evento leva o carácter que escribe a tecla.

**O win32-input-mode.** O ConPTY pídelle ao terminal eses eventos tal cal ao arrancar, con `ESC [ ? 9001 h` ([§31](#31-conpty-a-pseudoconsola-de-windows)): cada un nunha secuencia `ESC [ Vk ; Sc ; Uc ; Kd ; Cs ; Rc _`, co código de tecla virtual, o de exploración, o carácter, 1 ou 0 para baixar ou subir, as modificadoras e as repeticións, en decimal ([especificación](https://github.com/microsoft/terminal/blob/v1.25.2733.0/doc/specs/%234999%20-%20Improved%20keyboard%20handling%20in%20Conpty.md)). A tecla A do teclado español, por exemplo, é `ESC [ 65 ; 30 ; 97 ; 1 ; 0 ; 1 _` ao baixar e `ESC [ 65 ; 30 ; 97 ; 0 ; 0 ; 1 _` ao subir. Un número que falta vale 0, e as repeticións, 1. O ConPTY convérteas de novo en eventos para os programas.

**Como as le .NET.** PowerShell e PSReadLine len as teclas con `[Console]::ReadKey`, que dá un `ConsoleKeyInfo`: o carácter, a tecla (`ConsoleKey`, que son os códigos de tecla virtual) e as modificadoras, Alt, Maiús e Ctrl. Só dá os eventos das teclas que baixan, e non os das modificadoras soas; dos que soben, só o de Alt cun carácter, o do teclado numérico. AltGr chega coma Ctrl e Alt, e unha tecla morta, coma unha tecla sen carácter.

**As teclas en VT.** Un terminal de Unix só envía texto: o carácter da tecla, en UTF-8, ou unha secuencia para as que non escriben ningún. Son as do xterm ([*XTerm Control Sequences*](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html), *PC-Style Function Keys*):

| Tecla | Envía |
|---|---|
| Intro, Tab, Esc | `CR`, `HT`, `ESC`. Maiús+Tab, `ESC [ Z`. |
| Retroceso | `DEL` (`0x7F`); con Ctrl, `BS` (`0x08`). |
| Frechas, Inicio e Fin | `ESC [ A`–`D`, `H` e `F`; no modo aplicación (`?1`, [§35](#35-as-secuencias-de-control)), `ESC O` en vez de `ESC [`. |
| Insert, Supr, RePáx, AvPáx | `ESC [ 2 ~`, `3 ~`, `5 ~` e `6 ~`. |
| F1–F4 | `ESC O P`–`S`. |
| F5–F12 | `ESC [ 15 ~`, `17 ~`, `18 ~`, `19 ~`, `20 ~`, `21 ~`, `23 ~` e `24 ~`: saltan algúns números por razóns históricas. |
| Coas modificadoras | Un parámetro, 1 máis 1 por Maiús, 2 por Alt e 4 por Ctrl: Ctrl+frecha esquerda é `ESC [ 1 ; 5 D`, e Maiús+Supr, `ESC [ 3 ; 2 ~`. |
| Alt cunha tecla | Un `ESC` diante do que envía a tecla: Alt+f é `ESC f`. |
| Ctrl cunha tecla | O código de control: Ctrl+A–Z, do 1 ao 26; Ctrl+Espazo e Ctrl+2, `NUL`; Ctrl+3 a Ctrl+7, de `ESC` a `US`; Ctrl+8, `DEL`. |

En VT non hai teclas que soben nin modificadoras soas, e moitas combinacións envían o mesmo: Maiús+Intro e Intro, ou Ctrl+Espazo e Ctrl+2. Por iso o ConPTY prefire o win32-input-mode, e por iso meiga só usa VT antes de que o ConPTY o active, ou se un programa o desactiva ([ADR 0014](adr/0014-o-teclado.md)).

**Os eventos de foco.** Se o programa os pide (`ESC [ ? 1004 h`), o terminal envíalle `ESC [ I` cando a xanela gaña o foco e `ESC [ O` cando o perde. O ConPTY pídeos ao arrancar ([§31](#31-conpty-a-pseudoconsola-de-windows)).

## 43. O IME e o panel de emoji

**Que é un IME.** Un método de entrada (*Input Method Editor*) serve para escribir en linguas con moitos caracteres, coma o chinés, o xaponés ou o coreano: as teclas compoñen un texto nunha xanela de composición, e o usuario escolle os caracteres que van ao programa. O panel de emoji (Win + .) e o ditado (Win + H) tamén son servizos de texto. Windows ofrece dúas APIs para os programas: a moderna, o [*Text Services Framework*](https://learn.microsoft.com/windows/win32/tsf/text-services-framework) (TSF), e a antiga, o [*Input Method Manager*](https://learn.microsoft.com/windows/win32/intl/input-method-manager) (IMM32). Cun programa que non coñece o TSF, Windows tradúceo a IMM32.

**Como lle chega o texto a meiga.** meiga non usa ningunha das dúas: as mensaxes do IME (`WM_IME_STARTCOMPOSITION`, `WM_IME_COMPOSITION`…) van a `DefWindowProcW`, que mostra a composición nunha xanela propia e converte o texto escollido en `WM_IME_CHAR` e despois en `WM_CHAR`: caracteres que chegan sen ningunha tecla. Mentres un IME colle unha tecla, a xanela recibe `VK_PROCESSKEY` no seu lugar, que meiga non envía ao programa. Desde a 4.2, cada carácter sen tecla chega ao programa coma unha tecla que baixa e sobe no momento: con só a pulsación que baixa, PSReadLine, o editor de liñas de PowerShell, convertía dous caracteres iguais seguidos en tres ([ADR 0033](adr/0033-a-integracion-de-powershell.md), decisión 11). O Windows Terminal tamén manda só a que baixa, cunha tecla se a atopa ([`Terminal.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalCore/Terminal.cpp#L727-L780)).

**O que custa.** Windows carga a pila de entrada de texto, uns 11 módulos, cando se crea a xanela, non cando recibe o foco. Despois non fai nada mentres non se usa: con foco e en repouso, meiga segue sen espertar. [`ImmDisableIME`](https://learn.microsoft.com/windows/win32/api/imm/nf-imm-immdisableime), antes de crear a xanela, evitaría cargala e aforraría uns milisegundos no arranque, pero o panel de emoji deixaría de escribir, e os IME non funcionarían. meiga mantena ([ADR 0014](adr/0014-o-teclado.md)).

**A xanela de composición** vai onde Windows decide, porque meiga non lle di onde está o cursor: queda para as melloras futuras.

## 44. O rato en Windows

**As mensaxes do rato.** Windows envíalle á xanela que está debaixo do punteiro unha mensaxe por cada cousa que fai o rato ([*About Mouse Input*](https://learn.microsoft.com/windows/win32/inputdev/about-mouse-input)):

| Mensaxe | Cando |
|---|---|
| [`WM_LBUTTONDOWN`](https://learn.microsoft.com/windows/win32/inputdev/wm-lbuttondown) e `WM_LBUTTONUP` | O botón esquerdo baixa ou sobe. Co dereito, `WM_RBUTTONDOWN` e `WM_RBUTTONUP`, e co do medio, `WM_MBUTTONDOWN` e `WM_MBUTTONUP`. |
| [`WM_MOUSEMOVE`](https://learn.microsoft.com/windows/win32/inputdev/wm-mousemove) | O punteiro móvese por riba da área cliente. |
| [`WM_MOUSEWHEEL`](https://learn.microsoft.com/windows/win32/inputdev/wm-mousewheel) e [`WM_MOUSEHWHEEL`](https://learn.microsoft.com/windows/win32/inputdev/wm-mousehwheel) | A roda xira, ou inclínase cara a un lado. |

Levan o punto no `lParam`, en píxeles desde a esquina superior esquerda da área cliente e con signo: fóra da xanela pode ser negativo. No `wParam`, os botóns que están premidos (`MK_LBUTTON`, `MK_RBUTTON` e `MK_MBUTTON`), Maiús (`MK_SHIFT`) e Ctrl (`MK_CONTROL`). Alt non vai nas mensaxes: dio o estado da tecla, `GetKeyState(VK_MENU)`, tal como estaba cando se publicou a mensaxe ([§41](#41-o-teclado-en-windows)). As da roda son distintas: van á xanela que ten o foco ou, coa opción de Windows que despraza as xanelas inactivas ao pasar por riba delas, activa por defecto, á que está debaixo do punteiro; o punto vén en coordenadas da pantalla, e hai que pasalo á área cliente (`ScreenToClient`); e o xiro, con signo, vai na metade alta do `wParam`, en 120 avos dunha parte (*notch*, `WHEEL_DELTA`): adiante e á dereita son positivos. Algúns ratos e *touchpads* xiran a anacos, que hai que sumar ata facer unha parte enteira.

**A captura.** Cando o punteiro sae da xanela, ela deixa de recibir as mensaxes do rato. Unha xanela que chama a [`SetCapture`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setcapture) cando baixa un botón recíbeas todas, tamén fóra dela, ata que chama a `ReleaseCapture` ou outra xanela colle o rato; entón recibe [`WM_CAPTURECHANGED`](https://learn.microsoft.com/windows/win32/inputdev/wm-capturechanged). Así pode seguir unha selección que se arrastra ata fóra da xanela. A captura é da xanela enteira, non dunha parte dela: `ReleaseCapture` sóltaa quen a chame, e se dúas partes da xanela a usan, coma a barra de tabs e o terminal de meiga desde a subfase 2.3, cada unha ten que lembrar se a colleu ela e soltar só a súa ([ADR 0020](adr/0020-a-barra-de-tabs.md), decisión 6). Windows tamén envía `WM_MOUSEMOVE` sen que o rato se mova, por exemplo cando cambia a captura, coa posición do punteiro nese momento: un programa non pode supor que cada `WM_MOUSEMOVE` é un movemento.

**Os dobres clics.** Se a clase da xanela ten `CS_DBLCLKS`, Windows converte o segundo clic en `WM_LBUTTONDBLCLK` cando chega dentro do tempo do dobre clic ([`GetDoubleClickTime`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getdoubleclicktime), 500 ms por defecto) e dentro dun rectángulo arredor do primeiro (`SM_CXDOUBLECLK` e `SM_CYDOUBLECLK`, 4 × 4 píxeles por defecto). Non detecta os triplos clics. meiga non usa `CS_DBLCLKS`: conta os clics coas mesmas medidas ([ADR 0015](adr/0015-o-rato-a-seleccion-e-o-portapapeis.md)).

**A roda.** As preferencias do rato din cantas liñas despraza cada parte da roda ([`SystemParametersInfoW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow) con `SPI_GETWHEELSCROLLLINES`: 3 por defecto, ou unha pantalla, se dá `WHEEL_PAGESCROLL`) e cantos caracteres cara aos lados (`SPI_GETWHEELSCROLLCHARS`: 3). Estas preferencias e as dos dobres clics poden cambiar mentres meiga corre, por exemplo ao conectarse por Escritorio remoto: meiga léas outra vez cada vez que a xanela recupera o foco, coma as do cursor ([§38](#38-o-cursor-de-windows-pestanexo-tempo-e-grosor)).

**O punteiro.** Cada vez que o rato se move por riba dunha xanela, Windows envíalle [`WM_SETCURSOR`](https://learn.microsoft.com/windows/win32/menurc/wm-setcursor) para que escolla o punteiro, e `DefWindowProcW` pon o da clase. meiga pon a barra de texto (`IDC_IBEAM`) cando os clics seleccionan texto, e a frecha (`IDC_ARROW`) cando van ao programa e, desde a subfase 2.3, sobre a barra de tabs, só na área cliente (`HTCLIENT`): nos bordos e na barra de título, Windows pon os seus. Desde a subfase 2.9, tamén nas partes libres da barra de tabs, na banda de arriba e nos botóns da xanela, que xa non son área cliente para Windows ([§62](#62-o-marco-da-xanela-e-a-barra-de-título)). O punteiro novo vese no seguinte movemento.

**Simular o rato.** Coma coas teclas ([§41](#41-o-teclado-en-windows)), outro programa pode publicar as mensaxes do rato nunha xanela con `PostMessageW`, sen mover o punteiro. Hai dúas trampas. Windows escala as coordenadas coa escala do fío que as publica: a comprobación pon o seu fío *per monitor* v2, coma meiga ([§23](#23-manifesto-da-aplicación-e-dpi)). E os `WM_MOUSEMOVE` que crea Windows coa posición real do punteiro poden mesturarse coas mensaxes publicadas: por iso `check-mouse.ps1` publica cada acción de vez, co fío de meiga suspendido, e aparta o punteiro fóra da xanela, por riba dela, e non á barra de título, que desde a subfase 2.9 é a de meiga ([Código › ferramentas](codigo/ferramentas.md#toolscheck-mouseps1)).

## 45. O rato nos programas: modos e formatos

**Os modos.** Un programa que quere o rato pídeo cun modo privado ([§35](#35-as-secuencias-de-control)): `?1000`, os clics e a roda; `?1002`, tamén os movementos cun botón premido; e `?1003`, todos os movementos. Mentres un está activo, o terminal non selecciona texto co rato: envíalle ao programa un **informe** de cada clic ou movemento, na súa entrada, coma se fose unha tecla ([*Mouse Tracking*](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html#h2-Mouse-Tracking)). O modo máis antigo, `?9`, só cos clics, non o ofrece `alacritty_terminal`.

**O informe** leva o que fixo o rato nun número, e a columna e a fila:

| Número | Que fixo |
|---|---|
| 0, 1, 2 | Premeu o botón esquerdo, o do medio ou o dereito. |
| 3 | Soltou un botón, nos formatos que non din cal. |
| 32 + o botón, ou 35 | Moveuse cun botón premido, ou sen ningún. |
| 64, 65 | A roda, adiante e atrás; 66 e 67, cara á esquerda e cara á dereita. |
| + 4, + 8, + 16 | Con Maiús, con Alt e con Ctrl. |

**Os formatos.** A columna e a fila contan desde 1:

| Formato | Modo | Forma | Ata |
|---|---|---|---|
| O do primeiro xterm | ningún | `ESC [ M` e tres bytes: o número, a columna e a fila, cada un con 32 máis | A columna e a fila 223, que caben nun byte. |
| UTF-8 | `?1005` | O mesmo, coa columna e a fila coma caracteres en UTF-8 | 2 015: os caracteres de ata dous bytes. |
| SGR | `?1006` | `ESC [ < número ; columna ; fila M`, en decimal, e `m` ao soltar | Sen límite, e a soltura di o botón. |

Un clic co botón dereito na columna 5 e na fila 3 é `ESC [ M " % #` no primeiro formato (34, 37 e 35) e `ESC [ < 2 ; 5 ; 3 M` en SGR, e ao soltalo, `ESC [ M # % #` e `ESC [ < 2 ; 5 ; 3 m`.

**O que fai o ConPTY.** Comprobado de extremo a extremo co 1.25:

- **Os programas que len a entrada coma un terminal**, coma os de WSL: o ConPTY pásalle ao terminal os modos que activan, e a eles, os informes tal cal, en calquera formato.
- **Os programas da consola de Windows** len o rato coma eventos ([`MOUSE_EVENT_RECORD`](https://learn.microsoft.com/windows/console/mouse-event-record-str)), se activan `ENABLE_MOUSE_INPUT` e desactivan a edición rápida con [`SetConsoleMode`](https://learn.microsoft.com/windows/console/setconsolemode). Entón, o ConPTY pídelle ao terminal `ESC [ ? 1003 ; 1006 h`, e converte cada informe SGR nun evento: a posición desde 0, os botóns que están premidos (`0x1` o esquerdo e `0x2` o dereito), as teclas modificadoras e un *flag*: `MOUSE_MOVED`, `MOUSE_WHEELED`, co xiro na metade alta dos botóns, ou `DOUBLE_CLICK`, que calcula o ConPTY. Só le os informes SGR: os outros chegarían ao programa coma texto.
- **A entrada é UTF-8.** Un byte desde 128 só non é un carácter, e o ConPTY convérteo noutro: no primeiro formato, a columna 96 (o byte 128) xa non chega ben. meiga non envía os informes que non caben: nese formato, alén da columna ou da fila 95.

**A roda sen o rato** (`?1007`). Na pantalla alternativa, un programa que non pediu o rato, coma `less`, recibe a roda coma frechas: por cada parte, as liñas das preferencias de Windows ([§44](#44-o-rato-en-windows)). Está activo ao principio, coma no xterm e no Windows Terminal.

**Maiús.** Con Maiús, os clics seleccionan texto aínda que o programa teña o rato, coma no xterm e no Windows Terminal. Desde a subfase 1.9, a roda con Maiús, ou co punteiro sobre a barra de desprazamento, tamén é de meiga: despraza o historial ([§52](#52-a-barra-de-desprazamento-e-o-zoom)).

## 46. O portapapeis de Windows

**Os formatos.** O portapapeis garda un dato en varios formatos á vez ([*Standard Clipboard Formats*](https://learn.microsoft.com/windows/win32/dataxchg/standard-clipboard-formats)). O texto vai en `CF_UNICODETEXT`, en UTF-16, con CR LF ao final de cada liña e un NUL ao final de todo, e Windows convérteo aos formatos antigos (`CF_TEXT` e `CF_OEMTEXT`) para os programas que os piden. A constante, 13, está na *feature* `Win32_System_Ole` de `windows-sys`, que traería miles de declaracións por ela: meiga defínea no seu código ([§21](#21-windows-sys-as-apis-de-windows-desde-rust)). Un texto simple copiado por un programa de OLE vén tamén cos formatos rexistrados `DataObject` e `Ole Private Data`, e, se o programa é de .NET, con `System.String`: formatos que non levan contido propio.

**Copiar e pegar** ([*Using the Clipboard*](https://learn.microsoft.com/windows/win32/dataxchg/using-the-clipboard)):

1. [`OpenClipboard`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-openclipboard) abre o portapapeis para unha xanela. Só o pode ter aberto unha xanela á vez: se outra o ten, falla. meiga téntao outra vez despois de 10, 20, 40 e 80 ms, como moito 150 ms, coma o Windows Terminal.
2. Para copiar, `EmptyClipboard` baleira o portapapeis e fai a xanela a súa dona, e [`SetClipboardData`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setclipboarddata) pon o texto: unha memoria global ([`GlobalAlloc`](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-globalalloc) con `GMEM_MOVEABLE`), que desde ese momento é do portapapeis.
3. Para pegar, `GetClipboardData(CF_UNICODETEXT)` dá a memoria do texto, que se le entre `GlobalLock` e `GlobalUnlock` mentres o portapapeis está aberto. Se non hai texto, por exemplo cunha imaxe, non dá nada.
4. `CloseClipboard` pecha o portapapeis.

**Quen máis o le.** O historial do portapapeis (Win + V) e a sincronización entre dispositivos len cada texto novo, e para iso abren o portapapeis un intre. O Escritorio remoto tamén o le, para levalo ao outro equipo.

**Fóra do historial.** Un programa pode deixar o que pon no portapapeis fóra do historial e da sincronización entre dispositivos, o portapapeis na nube, con tres formatos rexistrados que Windows coñece polo seu nome; o número de cada un dao [`RegisterClipboardFormatW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registerclipboardformatw), coma o de calquera formato rexistrado ([*Cloud Clipboard and Clipboard History Formats*](https://learn.microsoft.com/windows/win32/dataxchg/clipboard-formats#cloud-clipboard-and-clipboard-history-formats)):

| Formato | O dato | Que fai |
|---|---|---|
| `ExcludeClipboardContentFromMonitorProcessing` | Calquera | Nada do que hai no portapapeis vai ao historial nin aos outros dispositivos. |
| `CanIncludeInClipboardHistory` | Un `DWORD`, 0 ou 1 | Con 0, nada do que hai no portapapeis vai ao historial; con 1, pide que vaia. Non cambia a sincronización. |
| `CanUploadToCloudClipboard` | Un `DWORD`, 0 ou 1 | Con 0, nada do que hai no portapapeis vai aos outros dispositivos; con 1, pide que vaia. Non cambia o historial. |

Desde a 5.7, o kit de medición do explorador e as comprobacións con xanela que pegan poñen os seus textos co primeiro, tamén o que devolven ao final ([Código › medición › `measure-explorer.ps1`](codigo/perf.md#toolsperfmeasure-explorerps1); [Código › ferramentas](codigo/ferramentas.md)). O que copia meiga vai ao historial, coma o da maioría dos programas.

**Os contrasinais.** Os xestores de contrasinais, coma KeePass, marcan os seus segredos con estes formatos, e con `Clipboard Viewer Ignore`, o dos xestores do portapapeis doutros programas ([KeePass 2.44](https://keepass.info/news/n200120_2.44.html)); e bórranos do portapapeis despois dun tempo, se aínda ten o que copiaron ([*Why is the clipboard not cleared…?*](https://keepass.info/help/kb/faq.html#clipovr)). Unha ferramenta que colle un deses textos e o devolve despois deixa o segredo no portapapeis despois do borrado. As ferramentas de meiga poñen cos seus textos unha marca rexistrada propia, `MeigaToolsText`, para distinguilos, e non collen un texto que algún deses formatos deixa fóra do historial, se non leva a marca. Os dous `Can…` levan un `DWORD`, 0 para deixar o texto fóra e 1 para pedir que vaia alí, mentres que os outros dous, `ExcludeClipboardContentFromMonitorProcessing` e `Clipboard Viewer Ignore`, déixano fóra só con estar alí: as ferramentas len ese `DWORD`, e un texto cun 1 non é un segredo.

**`Get-Clipboard` e `Set-Clipboard`.** Os de PowerShell 7 abren o portapapeis sen xanela e, se outro programa o ten aberto, téntano outra vez cinco veces seguidas, sen agardar; despois, non fallan: `Get-Clipboard` dá un texto baleiro, coma se o portapapeis o tivese, e `Set-Clipboard` non pon nada ([`Clipboard.cs`](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/Microsoft.PowerShell.Commands.Management/commands/management/Clipboard.cs), en PowerShell 7.7.0). Un script que garda o texto do portapapeis para devolvelo despois non distingue así un portapapeis ocupado dun baleiro: por iso o kit e as comprobacións o len e o poñen coas funcións de Windows, con `OpenClipboard`, que di cando falla.

**Abrilo sen xanela.** O bloqueo do portapapeis compara a xanela que o abriu: dous procesos que o abren sen xanela ábreno os dous á vez (comprobouse eiquí). Así, quen o fai ocupado para os demais é un programa que o abre cunha xanela, coma meiga.

## 47. Pegar no terminal: o filtro e o *bracketed paste*

**Pegar é teclear.** O terminal envía o texto pegado á entrada do programa, coma se se tecleara. Un texto podería levar caracteres de control que o programa tomaría por teclas, coma Esc ou Ctrl+C, ou secuencias enteiras. E cada fin de liña é un Intro: nunha shell, executa a liña.

**O filtro,** o mesmo do Windows Terminal: quítanse os caracteres de control C0 (`0x00`–`0x1F`), DEL (`0x7F`) e C1 (`0x80`–`0x9F`), salvo o tabulador e os fins de liña; CR LF e LF pasan a ser CR, o que envía Intro. Se o programa non pediu o *bracketed paste*, un texto dunha liña perde tamén os brancos do final, e con eles o seu fin de liña: unha liña copiada enteira non se executa soa.

**O *bracketed paste*** (`?2004`, [*Bracketed Paste Mode*](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html#h2-Bracketed-Paste-Mode)). O programa pídelle ao terminal que marque o texto pegado entre `ESC [ 200 ~` e `ESC [ 201 ~`. Así sabe que non se tecleou, e non executa as liñas ao recibilas: bash e vim, por exemplo. Como o filtro quita os ESC, o texto non pode pechar a marca antes de tempo. Un pegado baleiro envíase igual: algúns programas, ao recibilo, len unha imaxe do portapapeis.

**Na consola de Windows non hai *bracketed paste*.** O ConPTY non o coñece: aos programas que len a entrada coma un terminal pásalles as marcas tal cal, pero aos da consola de Windows quítallas, e o texto chega coma teclas. PSReadLine, por exemplo, executa cada liña cando lle chega o seu Intro. Por iso, se o programa non pediu o *bracketed paste*, meiga pregunta antes de pegar varias liñas ([ADR 0015](adr/0015-o-rato-a-seleccion-e-o-portapapeis.md)).

**A caixa de mensaxe.** [`MessageBoxW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-messageboxw) mostra unha caixa de Windows cun texto e uns botóns, coma *OK* e *Cancel*, cun deles escollido, e espera a resposta. Mentres está aberta, o seu propio bucle de mensaxes reparte tamén as da xanela de meiga, pero o código que a abriu segue esperando: as mensaxes da xanela non chegan a el. Ao pechala, meiga redebuxa a xanela e le o que cambiou mentres tanto, e, desde a subfase 1.9, colle o tamaño e a escala que ten entón a xanela.

**OSC 52.** Un programa pode copiar texto ao portapapeis ([§35](#35-as-secuencias-de-control)). meiga só o permite desde a xanela que se está a usar, a que ten o foco e está en primeiro plano ([§39](#39-o-foco-e-o-título-da-xanela)).

## 48. Cambiar o tamaño do ConPTY: o seu *reflow* e a pregunta polo cursor

**`ResizePseudoConsole`.** O tamaño dunha pseudoconsola cámbiase con [`ResizePseudoConsole`](https://learn.microsoft.com/windows/console/resizepseudoconsole), co tamaño novo en celas nun `COORD`, coma ao creala ([§31](#31-conpty-a-pseudoconsola-de-windows)); no ConPTY empaquetado, `ConptyResizePseudoConsole`, coa mesma firma. Escribe o tamaño na tubaxe de sinais que a une co anfitrión, e volta sen esperar: o anfitrión aplícao cando le a mensaxe.

**O búfer do anfitrión.** Nunha pseudoconsola, o búfer da consola ten o tamaño da pseudoconsola: non ten historial, e as filas que saen por arriba pérdense para o anfitrión. O historial gárdao o terminal. Ao cambiar o tamaño, o anfitrión volta repartir as liñas longas ao ancho novo (*reflow*), co texto arriba:

| Cambio | Que fai o anfitrión |
|---|---|
| Máis estreito | As liñas longas pártense en máis filas, que baixan cara ás baleiras de abaixo. As de arriba só se perden cando o texto e o cursor xa non caben. |
| Máis ancho | As filas dunha liña partida xúntanse, e quedan filas baleiras abaixo. |
| Máis baixo | Quítanse primeiro as filas baleiras de abaixo, e despois as de arriba, pero nunca a do cursor. |
| Máis alto | Engádense filas baleiras abaixo. |

As filas que se perden non voltan. Para o anfitrión, unha fila só de espazos está baleira, aínda que teñan cor, e os espazos do final dunha liña quítanse ao repartila. Comprobouse co ConPTY 1.25, comparando despois de cada cambio o búfer da consola coa pantalla do terminal.

**Non lle escribe nada ao terminal.** Ao cambiar o tamaño, o anfitrión non redebuxa a pantalla nin move o cursor do terminal: supón que o terminal repartiu o texto coma el. Só apunta que a posición do cursor pode estar mal ([`screenInfo.cpp`](https://github.com/microsoft/terminal/blob/v1.25.2733.0/src/host/screenInfo.cpp#L1380-L1392)).

**A pregunta polo cursor.** Coa posición apuntada coma dubidosa, a seguinte vez que un programa pide os datos do búfer ([`GetConsoleScreenBufferInfo`](https://learn.microsoft.com/windows/console/getconsolescreenbufferinfo)), o anfitrión pregúntalle ao terminal onde ten o cursor, con `ESC [ 6 n` ([`VtIo.cpp`](https://github.com/microsoft/terminal/blob/v1.25.2733.0/src/host/VtIo.cpp#L740-L750)), espera ata 500 ms a resposta, `ESC [ fila ; columna R`, e colle esa posición ([`screenInfo.cpp`](https://github.com/microsoft/terminal/blob/v1.25.2733.0/src/host/screenInfo.cpp#L1456-L1516)). Así, o cursor do anfitrión segue o do terminal, pero o resto do texto non: se o terminal colocou as filas noutro sitio, o que escribe despois o programa cae onde non debe. Por iso meiga coloca a pantalla e o cursor coma o anfitrión, e responde a pregunta coma as outras, desde o fío lector ([ADR 0013](adr/0013-da-saida-a-pantalla.md) e [ADR 0016](adr/0016-o-historial-o-tamano-e-o-zoom.md)).

**A pantalla alternativa.** Mentres un programa mostra a pantalla alternativa (`?1049h`, [§35](#35-as-secuencias-de-control)), o anfitrión non reparte a principal: garda o último tamaño ([`screenInfo.cpp`](https://github.com/microsoft/terminal/blob/v1.25.2733.0/src/host/screenInfo.cpp#L612-L619)) e dállo unha vez, cando o programa volta a ela ([`screenInfo.cpp`](https://github.com/microsoft/terminal/blob/v1.25.2733.0/src/host/screenInfo.cpp#L1855-L1891)). A alternativa nunca se reparte: córtase ou énchese pola dereita e por abaixo.

**Os programas.** Con cada cambio, o anfitrión pon na entrada da consola un evento [`WINDOW_BUFFER_SIZE_EVENT`](https://learn.microsoft.com/windows/console/window-buffer-size-record-str) co tamaño novo ([`output.cpp`](https://github.com/microsoft/terminal/blob/v1.25.2733.0/src/host/output.cpp#L260-L272)), para os programas que o pediron (`ENABLE_WINDOW_INPUT`), que poden mostrarse de novo para el. Os programas a pantalla completa, coma Copilot CLI, redebuxan todo. O tamaño tamén se pode preguntar en calquera momento: en cmd, `mode con` móstrao.

**O Windows Terminal** coloca a súa pantalla coma o anfitrión: a primeira fila é a que era a primeira, salvo que o texto e o cursor non caiban, e mentres se ve a pantalla alternativa deixa a principal para cando o programa volta a ela ([`Terminal.cpp`](https://github.com/microsoft/terminal/blob/v1.25.2733.0/src/cascadia/TerminalCore/Terminal.cpp#L293-L477)). Cambia primeiro o seu búfer e despois o ConPTY ([`ControlCore.cpp`](https://github.com/microsoft/terminal/blob/v1.25.2733.0/src/cascadia/TerminalControl/ControlCore.cpp#L1230-L1260)). meiga fai o mesmo ([§49](#49-o-historial-de-alacritty_terminal-a-vista-e-o-reflow)).

## 49. O historial de `alacritty_terminal`: a vista e o *reflow*

**O historial.** A grella de `alacritty_terminal` ([§34](#34-alacritty_terminal-e-vte-o-núcleo-do-terminal)) garda as filas da pantalla e, enriba delas, as que saíron por arriba, ata un límite: en meiga, 10 000. As filas cóntanse cun `Line`: desde 0, as da pantalla, e con números negativos, as do historial, desde −1, a máis recente. Só a pantalla principal ten historial. A memoria resérvase a medida que se enche, polo menos 1 000 filas de cada vez, e cada cela ocupa 24 bytes, aínda que estea baleira: un historial cheo de 100 columnas son uns 24 MB.

**A vista.** O que se mostra pode empezar máis arriba ca a pantalla: `display_offset` di cantas filas, e con 0 vese a pantalla, onde escribe o programa. `scroll_display` móvea unhas filas (`Delta`, cara arriba se son positivas), unha pantalla (`PageUp` e `PageDown`), ao principio do historial (`Top`) ou á pantalla (`Bottom`), sen pasar dos extremos. Mentres a vista está arriba, as filas que entran no historial súbena tamén, e segue mostrando as mesmas filas. Cunha rexión de desprazamento que non empeza na primeira fila (`ESC [ superior ; inferior r`), as filas que saen dela non entran no historial, pero `alacritty_terminal` sube igual a vista: con cada fila, a vista mostraría a de enriba, e podería pasar do principio do historial. meiga déixaa onde estaba: segue onde empeza a rexión, que `alacritty_terminal` garda nun campo privado, e devolve a vista despois de cada orde que a despraza ([Código › meiga-core](codigo/meiga-core.md#manter-a-vista-view_to_keep-e-keep_view)). meiga move a vista coa roda, coas teclas e coa barra de desprazamento ([§52](#52-a-barra-de-desprazamento-e-o-zoom)).

**O *reflow*.** `Term::resize` cambia primeiro as columnas e despois as filas. A última cela dunha fila que continúa na seguinte leva o *flag* `WRAPLINE`: ao estreitar, as liñas longas pártense en máis filas, e ao ensanchar, xúntanse. Reparte a pantalla e o historial enteiros, así que canto máis longo é o historial, máis leva. Pero coloca a pantalla doutra maneira ca o ConPTY ([§48](#48-cambiar-o-tamaño-do-conpty-o-seu-reflow-e-a-pregunta-polo-cursor)): mantén abaixo a fila do cursor. Cando a pantalla medra, trae filas do historial; cando as liñas se parten, empurra as de arriba ao historial, aínda que haxa filas baleiras debaixo do cursor; e reparte tamén a pantalla principal mentres se ve a alternativa. Se moitas filas debaixo do cursor se parten, o cursor sae da pantalla por arriba, e `alacritty_terminal` déixao na primeira fila, que xa non é a súa.

**Como segue meiga as filas** ([ADR 0016](adr/0016-o-historial-o-tamano-e-o-zoom.md)). Antes de repartir, marca dúas celas: a primeira da pantalla e a do cursor. Para iso usa un *flag* que `alacritty_terminal` non usa, o último dos 16 bits de `Flags` (`0x8000`); e na cela do cursor pon, ademais, U+FFFF, un carácter que Unicode reserva para usos internos (*noncharacter*) e que os programas non escriben: así a cela está ocupada, e o *reflow* consérvaa coma texto, cos brancos de antes dela, coma o ConPTY. Despois de repartir, busca as marcas, de abaixo arriba, e move a pantalla: `Grid::scroll_up` sobe filas ao historial, e `Grid::resize` sen *reflow* trae filas del. Ao final, quita as marcas e devólvelle á cela do cursor o seu carácter.

**A pantalla principal, á parte.** Mentres se ve a pantalla alternativa, meiga garda a principal á parte, sen repartila, e deixa no seu sitio unha grella baleira sen historial. `alacritty_terminal` só a dá a través de `swap_alt`, o cambio entre as dúas pantallas. Cando o programa volta á principal (`?1049l`), ou reinicia o terminal (`ESC c`), meiga ten que devolvela nese momento, porque a saída que vén despois xa é para ela. Por iso pon o seu propio `Handler` ([§34](#34-alacritty_terminal-e-vte-o-núcleo-do-terminal)) entre o parser e o `Term`: pásalle todas as ordes e, despois desas dúas, devolve a principal ([Código › meiga-core](codigo/meiga-core.md#cratesmeiga-coresrctermhandlerrs)).

**A selección.** `alacritty_terminal` move a selección co texto ao cambiar o tamaño, pero meiga quítaa, coma o Windows Terminal.

## 50. A escala cambia: `WM_DPICHANGED`

**Cando chega.** Unha xanela *per monitor* v2 ([§23](#23-manifesto-da-aplicación-e-dpi)) recibe [`WM_DPICHANGED`](https://learn.microsoft.com/windows/win32/hidpi/wm-dpichanged) cando pasa a un monitor con outra escala, ou cando cambia a escala do seu monitor, por exemplo en *Configuración › Sistema › Pantalla › Escala*. Nunha sesión de Escritorio remoto, a escala vén do cliente, e tamén pode cambiar ao reconectarse desde outra pantalla.

**O que leva.** No `wParam`, o DPI novo dúas veces, o horizontal e o vertical, que son iguais; no `lParam`, un punteiro a un `RECT` co tamaño e a posición que suxire Windows para que a xanela manteña o seu tamaño físico. O programa aplícao con `SetWindowPos`, e `WM_SIZE` chega dentro desa chamada, antes de que volte.

**En meiga, primeiro a escala.** A xanela pásalle o DPI novo á vista antes de aplicar o tamaño suxerido (`Event::DpiChanged`), e a vista crea a fonte, a barra de desprazamento e o cursor para el; despois, o cambio de tamaño (`Event::Resized`) calcula a grella coas celas novas. Ao revés, a grella cambiaría dúas veces, a primeira coas celas vellas, e o terminal e o programa repartirían o texto para un tamaño que non dura. Polo mesmo, entre os dous non se debuxa: un fotograma no medio daríalles a grella das celas novas na xanela vella. meiga pídelle o fotograma ao temporizador, que vence despois do tamaño novo; se o tamaño da xanela non cambia, ese fotograma dálles a grella das celas novas na mesma xanela.

**O que depende do DPI:** o tamaño da fonte e da cela ([§27](#27-directwrite-fontes-e-glifos)), o grosor do cursor ([§38](#38-o-cursor-de-windows-pestanexo-tempo-e-grosor)), as medidas da barra de desprazamento e a velocidade da selección que se despraza soa ([§52](#52-a-barra-de-desprazamento-e-o-zoom)), que se dan en píxeles ao 100 %.

**Como se comproba.** `WM_DPICHANGED` leva un punteiro, e non se pode publicar desde outro programa: unha proba de `meiga-win` envíalla á xanela desde o seu propio fío, e comproba a orde dos eventos ([Código › meiga-win](codigo/meiga-win.md#window_proc)). Na revisión do código da 1.9, unha copia temporal de meiga envioulla á súa xanela desde outro fío, coma Windows, cun programa no terminal que apuntaba os tamaños que recibía ([Subfase 1.9](subfases/1.9-historial.md)). O resto compróbase a man, cambiando a escala.

## 51. O punteiro sae da xanela: `TrackMouseEvent`

**Sen aviso.** Windows envía `WM_MOUSEMOVE` mentres o punteiro se move por riba da área cliente ([§44](#44-o-rato-en-windows)), pero nada cando sae dela: salvo que teña o rato capturado, a xanela non sabe que o punteiro xa non está.

**`TrackMouseEvent`.** Unha xanela pode pedir un aviso con [`TrackMouseEvent`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-trackmouseevent) e `TME_LEAVE`: cando o punteiro sae da área cliente, Windows envíalle unha vez [`WM_MOUSELEAVE`](https://learn.microsoft.com/windows/win32/inputdev/wm-mouseleave), e o seguimento remata; para a seguinte, hai que pedilo outra vez. A captura do rato tamén pode rematalo: meiga pídeo outra vez ao soltar o botón sobre a franxa da barra de desprazamento ou, desde a subfase 2.3, sobre a barra de tabs, e desde a 2.4, en calquera sitio, se o menú dunha tab segue aberto.

**A constante.** `TrackMouseEvent` e `TME_LEAVE` están na *feature* de `windows-sys` que meiga xa usa para o teclado e o rato, pero `WM_MOUSELEAVE` (`0x02A3`) está en `Win32_UI_Controls`, que traería miles de declaracións por ela: meiga defínea no seu código, coma `CF_UNICODETEXT` ([§46](#46-o-portapapeis-de-windows)).

**En meiga.** Úsao a barra de desprazamento: o polgar ensánchase cando o punteiro entra na franxa e estréitase cando sae, tamén cando sae da xanela directamente desde ela, cando non chega ningún outro `WM_MOUSEMOVE`. meiga só pide o aviso ao entrar na franxa: fóra dela, nin mensaxes nin temporizadores. Desde a subfase 2.3, tamén a barra de tabs, ao entrar o punteiro nela, para quitar o resalte da tab ou do botón cando sae da xanela desde a barra ([§55](#55-as-barras-de-tabs-chrome-e-o-windows-terminal)). E desde a 2.4, o menú dunha tab, mentres está aberto, ao entrar o punteiro na xanela, para quitar o resalte do elemento cando sae dela ([§56](#56-os-menús-windows-winui-e-chrome)).

**Fóra da área cliente.** `TME_LEAVE` só segue a área cliente. Con `TME_NONCLIENT`, que vai na mesma *feature*, segue a área non cliente, e o aviso é [`WM_NCMOUSELEAVE`](https://learn.microsoft.com/windows/win32/inputdev/wm-ncmouseleave) (`0x02A2`), que si está nunha *feature* que meiga xa usa, `Win32_UI_WindowsAndMessaging`. Desde a subfase 2.9, os botóns da xanela van na barra de tabs, pero non son área cliente para Windows: meiga pide `TME_NONCLIENT` co punteiro neles, e non toma por unha saída o `WM_MOUSELEAVE` que publica Windows cando o punteiro pasa da área cliente a un botón, que chega antes ca o movemento sobre el ([§62](#62-o-marco-da-xanela-e-a-barra-de-título)).

**Se o punteiro non está na xanela.** Se o punteiro de verdade non está sobre a área cliente cando a xanela pide o aviso, Windows envía `WM_MOUSELEAVE` en seguida. Pasa nas comprobacións, que publican os movementos do rato sen mover o punteiro ([§44](#44-o-rato-en-windows)): o resalte que pon un movemento publicado quítao o aviso que chega despois, así que non contan con que quede ([Código › ferramentas](codigo/ferramentas.md#toolscheck-tabbarps1)).

## 52. A barra de desprazamento e o zoom

**A barra de Windows.** Unha xanela co estilo `WS_VSCROLL` ten unha barra de desprazamento de Windows, fóra da área cliente, que se move con `SetScrollInfo` e avisa con `WM_VSCROLL`. Windows debúxaa co seu tema, clara e con frechas, tan ancha coma `SM_CXVSCROLL`. O Windows Terminal debuxa a súa, fina, e meiga tamén ([ADR 0016](adr/0016-o-historial-o-tamano-e-o-zoom.md)).

**A de meiga.** Unha franxa á dereita da área cliente, sempre reservada: a grella non a usa. As súas medidas danse en píxeles ao 100 % e escálanse co DPI, redondeando, polo menos a un píxel:

| Medida | Ao 100 % | Ao 150 % |
|---|---|---|
| A franxa | 12 | 18 |
| O polgar, fino e ancho | 3 e 8 | 5 e 12 |
| A marxe por riba e por debaixo do polgar | 2 | 3 |
| O polgar máis curto | 24 | 36 |

**O polgar** mide o que se ve: da franxa sen as marxes, a parte que son as filas da pantalla entre todas, as do historial e as da pantalla, polo menos o polgar máis curto. Está abaixo de todo cando a vista mostra a pantalla, e arriba de todo no principio do historial. É fino (`#4E535C`), ancho mentres o punteiro está sobre a franxa (`#6E747F`), e máis claro mentres se arrastra (`#8E949F`). Arrastralo leva a vista á fila máis próxima.

**As páxinas.** Un clic na franxa, fóra do polgar, despraza unha pantalla cara ao punteiro; mentres o botón segue premido, repítese aos 250 ms e despois cada 50 ms, co temporizador dos fotogramas ([§26](#26-temporizadores-e-a-espera-do-fío-da-interface)), ata que o polgar chega ao punteiro, coma nas barras de Windows.

**Debuxala.** meiga debuxa a franxa no seu *framebuffer*, despois da grella, e só cando o polgar se move, cambia de tamaño ou de aspecto: entón, o fotograma presenta o rectángulo que xunta o polgar de antes e o novo ([§24](#24-dib-sections-e-gdi-o-framebuffer-e-a-súa-presentación)).

**O zoom.** O tamaño da fonte cámbiase en puntos, e o em mide `puntos × DPI / 72` píxeles ([§27](#27-directwrite-fontes-e-glifos)). meiga crea a fonte outra vez, e coa cela nova cambia a grella que enche a xanela, que mantén o seu tamaño. A fonte nova ten a súa caché de glifos, baleira: os glifos rasterízanse de novo a medida que se debuxan. Se DirectWrite non pode crear a fonte, queda a de antes.

**As teclas do zoom.** Os atallos usan os códigos de tecla virtual, non os caracteres ([§41](#41-o-teclado-en-windows)): `VK_OEM_PLUS` (`0xBB`) é a tecla de `+` no teclado español e a de `=` no estadounidense; `VK_OEM_MINUS` (`0xBD`), a de `-` nos dous; `VK_ADD` e `VK_SUBTRACT`, as do teclado numérico; e `VK_0` e `VK_NUMPAD0`, os dous ceros. Así, o zoom usa as mesmas teclas en calquera distribución, teñan o carácter que teñan.

## 53. Xenéricos e contadores atómicos

**Os xenéricos.** Un tipo xenérico ten un parámetro que é outro tipo: `Window<T>` é unha xanela cun contido de tipo `T` en cada tab, e quen a usa escolle `T`. Nas probas, `T` é un texto (`Window<&str>`) ou un número; no exemplo `tabs`, un `String`; e no programa, desde a subfase 2.2, o terminal e a sesión de cada tab. O compilador xera unha copia do código para cada tipo que se usa (*monomorfización*), así que ao executar non hai ningún custo: nin punteiros a funcións nin conversións, coma se o código se escribise á man para ese tipo. O custo está na compilación, que compila unha copia por tipo.

**Os contadores atómicos.** Unha variábel `static` existe unha soa vez en todo o programa. Para que calquera fío poida cambiala, sen `unsafe` e sen un `Mutex`, ten que ser atómica: `AtomicU64::fetch_add(1, …)` súmalle 1 e devolve o valor de antes nunha soa instrución do procesador (`lock xadd` en x86-64), así que dous fíos nunca reciben o mesmo número. O segundo argumento, a orde da memoria (`Ordering`), di que outras escrituras teñen que verse antes ou despois desta noutros fíos. Un contador que só ten que dar números distintos non necesita ningunha, e chega `Relaxed`, a máis barata. Rust numera así os seus fíos (`std::thread::ThreadId`): os números nunca se repiten, aínda que o fío remate.

**As funcións coma parámetro.** Unha función pode recibir outra, normalmente unha *closure* (`|id| …`, unha función sen nome que pode levar dentro valores do sitio onde se escribe). `impl FnOnce(TabId) -> Result<T, E>` acepta calquera que reciba un `TabId` e devolva un `T` ou un erro. Tamén é un xenérico: cada *closure* ten o seu propio tipo, e o compilador xera unha copia para cada unha, así que a chamada pode ir en liña, sen punteiro a función. `FnOnce` di que se chama unha vez como moito, así que a *closure* pode mover ao seu resultado o que leva dentro; `FnMut` e `Fn` deixarían chamala varias veces, pero non mover o que leva.

**En meiga.** O modelo das tabs (`meiga_core::model`, desde a 2.1) é xenérico no contido de cada tab, e os identificadores das tabs e das xanelas saen de dous contadores atómicos ([ADR 0018](adr/0018-o-modelo-das-tabs.md)). Con 64 bits, a un millón de tabs por segundo, o contador duraría máis de 500 000 anos. `Window::try_open_with` recibe a *closure* que fai o contido dunha tab nova co seu identificador. Explícase en [Código › meiga-core](codigo/meiga-core.md#cratesmeiga-coresrcmodelmodrs).

## 54. A prioridade dos fíos: `SetThreadPriority`

**Como escolle Windows.** Cada fío ten unha prioridade, de 0 a 31. Windows dálles o procesador, por quendas, aos fíos de máis prioridade que están listos para correr, e só cando ningún deles o está, aos da seguinte. Se un fío de máis prioridade queda listo, colle o procesador no momento, sen esperar a que remate a quenda do que corría ([*Scheduling Priorities*](https://learn.microsoft.com/en-us/windows/win32/procthread/scheduling-priorities)). Un fío bloqueado, coma un lector que espera en `ReadFile`, non está listo: non compite con ninguén.

**A prioridade base** sae de dúas cousas: a clase de prioridade do proceso, que case sempre é `NORMAL_PRIORITY_CLASS`, e o nivel do fío dentro dela, que cambia [`SetThreadPriority`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setthreadpriority). Todos os fíos nacen co nivel normal. Nun proceso normal:

| Nivel do fío | Valor | Prioridade base |
|---|---|---|
| `THREAD_PRIORITY_IDLE` | -15 | 1 |
| `THREAD_PRIORITY_LOWEST` | -2 | 6 |
| `THREAD_PRIORITY_BELOW_NORMAL` | -1 | 7 |
| `THREAD_PRIORITY_NORMAL` | 0 | 8 |
| `THREAD_PRIORITY_ABOVE_NORMAL` | 1 | 9 |
| `THREAD_PRIORITY_HIGHEST` | 2 | 10 |
| `THREAD_PRIORITY_TIME_CRITICAL` | 15 | 15 |

**As subidas.** Windows escolle coa prioridade dinámica, que empeza na base. Sóbea un momento para que o sistema responda e para que ningún fío quede sen procesador ([*Priority Boosts*](https://learn.microsoft.com/en-us/windows/win32/procthread/priority-boosts)): a do proceso da xanela en primeiro plano, a do fío dunha xanela que recibe unha tecla, o rato ou un temporizador, e a dun fío cuxa espera remata, coma a dunha lectura do disco ou do teclado. Despois, baixa un nivel con cada quenda que corre o fío, ata a súa base, nunca por debaixo.

**A inversión de prioridades** ([*Priority Inversion*](https://learn.microsoft.com/en-us/windows/win32/procthread/priority-inversion)). Un fío de prioridade alta espera por un recurso, coma un *lock*, que ten un fío de prioridade baixa; e un terceiro, de prioridade media e sen nada que ver, non deixa correr o de baixa, que non pode soltar o recurso: o de alta queda esperando por el. Windows aténuao co *AutoBoost*: mentres un fío de máis prioridade espera por un recurso, coma unha sección crítica, o que o ten sobe á prioridade do que espera, ata que o solta.

**En meiga.** Os fíos lectores das tabs ocultas corren con `THREAD_PRIORITY_BELOW_NORMAL`, e o da tab que se ve, co nivel normal, coma a interface ([ADR 0019](adr/0019-varias-sesions-e-tabs-en-segundo-plano.md)). A prioridade non aforra CPU: o lector le e analiza a mesma saída, e se hai procesadores libres corre igual. Só fai que, coa máquina ocupada, vaian primeiro a interface e o lector da tab que se ve. Coa máis baixa, `THREAD_PRIORITY_IDLE`, un lector oculto podería quedar moito tempo sen correr, e o seu programa pararía coa tubaxe chea. Antes de coller o *lock* do terminal dunha tab, a interface sobe o seu lector ao nivel normal: ao mostrar a tab, e tamén cando atende unha oculta, para rematar a súa actualización sincronizada, e entón o lector volta baixar en canto a interface solta o *lock*. Así, a interface nunca espera por un fío de menos prioridade ca ela. Non pode contar co *AutoBoost*: en Windows, o `Mutex` da biblioteca estándar de Rust ([§32](#32-procesos-tubaxes-e-eventos)) é un byte co seu estado, sen o fío que o ten, e espera con [`WaitOnAddress`](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitonaddress), que dorme o fío mentres o byte teña o mesmo valor, ata que outro o esperte con `WakeByAddressSingle`. Windows só ve un enderezo da memoria, e non sabe a quen subir. `Pty::set_reader_priority` cambia a prioridade desde a interface, co *handle* do fío que garda o seu `JoinHandle`: vale no momento, tamén mentres o lector traballa, e se o lector xa rematou non fai nada. Explícase en [Código › meiga-win](codigo/meiga-win.md#cratesmeiga-winsrcconptyrs).

## 55. As barras de tabs: Chrome e o Windows Terminal

**Para que mirar outras.** Unha barra de tabs ten moitas regras pequenas que a xente xa sabe sen pensalo: onde vai o botón +, que pasa cando as tabs non caben, ou que fai cada botón do rato. meiga colle as de dúas barras que se usan a diario, a de Chrome e a do Windows Terminal ([ADR 0020](adr/0020-a-barra-de-tabs.md)).

**O Windows Terminal** usa o control [`TabView`](https://learn.microsoft.com/windows/apps/design/controls/tab-view) de WinUI 2, a biblioteca de controis XAML de Windows. As súas medidas danse en píxeles a escala 100 %, que Windows escala co DPI ([as do `TabView`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView_themeresources.xaml#L257-L267), na versión 2.8.4):

| Medida | `TabView` | meiga |
|---|---|---|
| O alto das tabs | 32 (`TabViewItemMinHeight`) | A barra, 32. Cada tab debúxase con 28, desde 4 por debaixo do bordo de arriba, e ocupa os 32 para o rato. |
| O ancho das tabs | De 100 a 240 (`TabViewItemMinWidth` e `TabViewItemMaxWidth`) | Ata 240, sen mínimo ata a subfase 2.8, que pon o de 100 ([§60](#60-moitas-tabs-noutros-terminais)). |
| O título | 12 (`TabViewItemHeaderFontSize`), en Segoe UI | 12: Cascadia Mono a 9 puntos, que son 9 × 96 / 72 píxeles. |
| O botón de pechar | 32 de ancho e 24 de alto | Un cadrado de 24, co resalte de 20 e a cruz de 8. |

E tres axustes, cos seus valores por defecto ([`MTSMSettings.h`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/MTSMSettings.h#L38), na versión 1.25.3131.0, e [os seus nomes en JSON](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/TerminalSettingsSerializationHelpers.h#L287-L292)):

- `alwaysShowTabs`, `true`: a barra vese tamén cunha soa tab.
- `tabWidthMode`, `equal`: todas as tabs teñen o mesmo ancho. Con `titleLength`, cada unha o do seu título; con `compact`, as inactivas encóllense ata a súa icona.
- `showCloseButton`, nas propiedades `tab` dun tema, `always`: o botón de pechar en todas as tabs. Tamén pode ir só na que ten o punteiro (`hover`) ou na activa (`activeOnly`).

O botón do medio do rato pecha unha tab: o `TabViewItem` captura o punteiro ao premelo, e pecha a tab ao soltalo ([`TabViewItem.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabViewItem.cpp#L436-L466)).

**Chrome** (Chromium 158.0.8127.37) mostra unha tab en canto se preme o botón esquerdo sobre ela, sen esperar a soltalo ([`tab.cc`](https://github.com/chromium/chromium/blob/158.0.8127.37/chrome/browser/ui/views/tabs/tab.cc#L768-L770)). O botón do medio pecha a tab só se se solta enriba dela: como di o seu código, o comportamento normal de Windows é descartar o que se preme nun elemento e se solta fóra del ([`tab.cc`](https://github.com/chromium/chromium/blob/158.0.8127.37/chrome/browser/ui/views/tabs/tab.cc#L802-L807)). O botón de pechar vai sempre na tab activa, aínda que sexa estreita ([`tab.cc`](https://github.com/chromium/chromium/blob/158.0.8127.37/chrome/browser/ui/views/tabs/tab.cc#L1390-L1391)); nas inactivas, desaparece cando o seu contido mide menos de 68 píxeles, porque máis pequeno sería doado de premer sen querer ([`tab.h`](https://github.com/chromium/chromium/blob/158.0.8127.37/chrome/browser/ui/views/tabs/tab.h#L76-L79)). O botón + vai xusto despois da última tab, e as tabs que non caben encóllense todas por igual.

**Premer e soltar.** Nun botón, o clic é ao soltar: premelo só o marca, e se o punteiro sae del antes de soltalo, o clic desfaise. Así, quen preme onde non quería pode arrepentirse apartando o punteiro. Para saber onde se solta, aínda que sexa fóra da xanela, o botón captura o rato mentres está premido ([§44](#44-o-rato-en-windows)).

**En meiga:**

| Regra | De onde vén |
|---|---|
| A barra, sempre visíbel | O Windows Terminal (`alwaysShowTabs`) |
| Tabs iguais, de ata 240 píxeles de ancho e 32 de alto | O Windows Terminal (`tabWidthMode` e o `TabView`) |
| Se non caben, encóllense todas por igual | Chrome e o Windows Terminal |
| O × en todas as tabs, mentres caiba | O Windows Terminal (`showCloseButton`) |
| O + xusto despois da última tab | Chrome |
| O botón esquerdo mostra a tab ao premelo | Chrome |
| O × e o + actúan ao soltalos enriba deles | Os botóns de Windows |
| O botón do medio pecha a tab ao soltalo enriba dela | Chrome e o Windows Terminal |

O código explícase en [Código › meiga › `tabbar.rs`](codigo/meiga.md#cratesmeigasrctabbarrs) e en [Código › meiga-core › `ui/tabbar.rs`](codigo/meiga-core.md#cratesmeiga-coresrcuitabbarrs).

## 56. Os menús: Windows, WinUI e Chrome

**Para que mirar outros.** Un menú contextual tamén ten regras que a xente xa sabe sen pensalo: con que se abre, onde aparece, que botón escolle un elemento ou que fai un clic fóra. meiga colle as dos menús de Windows, as dos de WinUI, que son os do Windows Terminal, e o contido do menú dunha tab en Chrome ([ADR 0021](adr/0021-os-menus-e-o-menu-da-tab.md)).

**Windows** pídelle o menú contextual a unha xanela coa mensaxe [`WM_CONTEXTMENU`](https://learn.microsoft.com/en-us/windows/win32/menurc/wm-contextmenu). `DefWindowProcW` envíaa cando o botón dereito sobe (`WM_RBUTTONUP`), cando se teclea Maiús+F10, e cando a tecla de menú (`VK_APPS`) baixa e sobe. Se vén do teclado, as súas coordenadas son -1, e o menú vai no sitio do que está seleccionado, e non no do punteiro. A xanela pode mostrar entón un menú de Windows con [`TrackPopupMenuEx`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-trackpopupmenuex), que escolle un elemento co botón esquerdo e, con `TPM_RIGHTBUTTON`, tamén co dereito. Mentres está aberto, Windows corre o seu propio bucle de mensaxes, coma cando se move a xanela ([§26](#26-temporizadores-e-a-espera-do-fío-da-interface)).

**WinUI** debuxa os menús do Windows Terminal co control `MenuFlyout`. As súas medidas danse en píxeles a escala 100 % ([`MenuFlyout_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/CommonStyles/MenuFlyout_themeresources.xaml#L291-L298), na versión 2.8.4):

| Medida | `MenuFlyout` | meiga |
|---|---|---|
| O bordo | 1 (`MenuFlyoutPresenterBorderThemeThickness`) | 1 |
| Por riba do primeiro elemento e por debaixo do último | 2 (`MenuFlyoutPresenterThemePadding`) | 2 |
| Arredor de cada elemento, fóra do seu resalte | 4 aos lados, e 2 por riba e por debaixo (`MenuFlyoutItemMargin`) | O mesmo |
| O texto, dentro do resalte | 11 aos lados; e por riba e por debaixo, 4 e 5 co rato e co teclado (`MenuFlyoutItemThemePaddingNarrow`), e 8 e 9 co dedo (`MenuFlyoutItemThemePadding`) | 11 aos lados, e centrado nun resalte de 28 de alto |
| A liña que separa dous grupos | 1 (`MenuFlyoutSeparatorHeight`), con 1 por riba e por debaixo (`MenuFlyoutSeparatorThemePadding`) | O mesmo, de lado a lado dentro do bordo |
| A fonte | `ControlContentThemeFontSize`, 14 píxeles, en Segoe UI | 12: Cascadia Mono a 9 puntos, a da barra de tabs |

A marxe máis estreita do texto só se usa cando o menú se abriu co rato, cun lapis ou co teclado ([o comentario do modelo](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/CommonStyles/MenuFlyout_themeresources.xaml#L421-L428)). Un menú de WinUI péchase cun toque ou un clic fóra del, e con Esc, sen escoller nada: é o *light dismiss* ([*Flyouts › Light dismiss behavior*](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/dialogs-and-flyouts/flyouts#light-dismiss-behavior)). O toque que o pecha normalmente non lle chega ao que hai debaixo: se había un botón, premelo necesita outro toque. Unha aplicación pode deixar pasar ese toque a algúns elementos, pero Microsoft avisa de que os botóns destrutivos, coma pechar ou borrar, non deberían actuar con el.

**O Windows Terminal** (1.25.3131.0) abre co botón dereito sobre unha tab un `MenuFlyout` con, entre outros, *Duplicate tab* e, ao final, despois dunha liña, un submenú *Close*, con *Close tabs to the right*, *Close other tabs* e *Close pane*, e *Close tab* ([`Tab.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Tab.cpp#L1794-L1806)). *Close other tabs* vese desactivado cunha soa tab, e *Close tabs to the right*, na última ([`Tab.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Tab.cpp#L1837-L1846)). A copia dunha tab vai ao final ou, con `newTabPosition` en `afterCurrentTab`, xusto despois da orixinal, e móstrase ([`TabManagement.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TabManagement.cpp#L278-L293)).

**Chrome** (Chromium 158.0.8127.37) ten no menú dunha tab, entre outros, *Duplicate* e, ao final, despois dunha liña, *Close tab*, *Close other tabs* e *Close tabs to the right*, este último desactivado se non hai tabs á dereita ([`tab_menu_model.cc`](https://github.com/chromium/chromium/blob/158.0.8127.37/chrome/browser/ui/tabs/tab_menu_model.cc#L700-L717)). Duplicar pon a copia xusto despois da orixinal ([`browser_commands.cc`](https://github.com/chromium/chromium/blob/158.0.8127.37/chrome/browser/ui/browser_commands.cc#L1724-L1726)), e móstraa ([`browser_commands.cc`](https://github.com/chromium/chromium/blob/158.0.8127.37/chrome/browser/ui/browser_commands.cc#L385-L408)).

**En meiga**, o menú debúxase dentro da xanela, no seu *framebuffer*, e non nunha xanela propia nin cun menú de Windows: así non hai outro bucle de mensaxes nin outra superficie que presentar, e o compoñente serve tamén para os perfís e o explorador. As súas regras:

| Regra | De onde vén |
|---|---|
| O botón dereito abre o menú da tab ao soltalo enriba dela | Windows (`WM_CONTEXTMENU`) |
| A tecla de menú e Maiús+F10 abren o da tab que se mostra, debaixo dela; meiga ábreo en canto baixa a tecla | Windows (`WM_CONTEXTMENU` desde o teclado) |
| Co rato, coa esquina no punteiro; e se non cabe, ao outro lado | Os menús de Windows |
| As medidas | WinUI (`MenuFlyout`) |
| *Duplicate tab*, unha liña, e *Close tab*, *Close other tabs* e *Close tabs to the right*, sen submenú | Chrome, cos textos do Windows Terminal |
| O que non se pode usar, desactivado | O Windows Terminal e Chrome |
| A copia, xusto á dereita da orixinal, e mostrada | Chrome, e o Windows Terminal con `afterCurrentTab` |
| O botón esquerdo e o dereito escollen un elemento ao soltalos enriba del | Os menús de Windows con `TPM_RIGHTBUTTON` |
| Un clic fóra pecha o menú e non fai nada máis; Esc tamén o pecha | WinUI (*light dismiss*) |

O código explícase en [Código › meiga › `menu.rs`](codigo/meiga.md#cratesmeigasrcmenurs) e en [Código › meiga-core › `ui/menu.rs`](codigo/meiga-core.md#cratesmeiga-coresrcuimenurs).

## 57. Os perfís e a configuración: TOML, o contorno e as shells de Windows

**Que é un perfil.** Nun terminal, un perfil é unha forma de abrir unha tab: un nome, a liña de comandos dunha shell e o cartafol onde empeza. meiga fai un perfil de cada shell que atopa instalada, e un arquivo de configuración pode cambialos, ocultalos ou engadir outros ([ADR 0022](adr/0022-os-perfis-e-a-configuracion.md)).

**TOML** ([*Tom's Obvious, Minimal Language*](https://toml.io/en/v1.1.0)) é un formato de texto para arquivos de configuración, feito para lelo e escribilo a man: os `Cargo.toml` tamén o usan ([§3](#3-cargo-e-os-workspaces)). Ten pares `chave = valor`; táboas, que empezan cunha liña `[nome]`; e listas de táboas, cunha liña `[[nome]]` por cada elemento. Os comentarios empezan por `#`. As cadeas van entre comiñas dobres, nas que a barra invertida empeza un escape, coma `\n` ou `\"`, ou entre comiñas simples, nas que non: así se escriben tal cal as rutas de Windows. O arquivo ten que ser texto UTF-8. Este `config.toml` fai de Ubuntu o perfil por defecto, oculta o Command Prompt e engade un perfil, «Build», que corre un script de PowerShell nun cartafol:

```toml
default_profile = "Ubuntu"

[[profiles]]
name = "Command Prompt"
hidden = true

[[profiles]]
name = "Build"
command = 'pwsh -NoExit -File "%USERPROFILE%\build.ps1"'
directory = 'C:\src\meiga'
```

**O crate `toml`** (1.2.3, coa licenza MIT ou Apache-2.0) le a versión 1.1.0 de TOML. Adoita usarse con **serde**, a biblioteca de Rust que pasa os datos dun formato aos tipos dun programa: as súas estruturas levan `#[derive(Deserialize)]`, e o compilador xera o código que as enche. Pero así a lectura para no primeiro erro, e ese código ocupa: nun programa de proba co perfil *release* de meiga, o parser de `toml` sumou uns 116 KB, e con serde e `derive`, 193 KB. meiga usa só o parser (`default-features = false` e as *features* `parse` e `std`): `DeTable::parse` dá a táboa do arquivo, con cada chave e cada valor nun `Spanned`, que garda o anaco do arquivo onde está. meiga colle a man os valores que coñece, e con esa posición di a liña e a columna de cada erro, e segue cos outros ([Código › meiga-core › `config.rs`](codigo/meiga-core.md#cratesmeiga-coresrcconfigrs)). Compílanse cinco crates: `toml`; `toml_parser`, o parser; `winnow`, a biblioteca de parsers coa que está feito, coa licenza MIT; `toml_datetime`, as datas de TOML; e `serde_spanned`, o `Spanned`, que sen as súas *features* non usa serde. `Cargo.lock` lista outros sete, os das *features* que meiga non activa, coma serde: non se compilan.

**Onde deixan as shells os seus instaladores.** Un terminal pode atopar as shells de dúas maneiras: lanzando programas que as listan, coma `wsl.exe -l -q`, ou mirando os sitios onde as deixan os seus instaladores e o rexistro de Windows. Lanzar un programa custa: pode arrancar o servizo de WSL e tardar segundos, e o Windows Terminal deixou de facelo por iso ([`WslDistroGenerator.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/WslDistroGenerator.cpp#L231-L236)); VS Code aínda lanza `wsl.exe -l -q`, cun límite de 1 s ([`terminalProfiles.ts`](https://github.com/microsoft/vscode/blob/d03edc4b18d687c45af067195bad9544b5b07475/src/vs/platform/terminal/node/terminalProfiles.ts#L357-L399)). meiga mira os sitios, coma o Windows Terminal ([Código › meiga-win › `profiles.rs`](codigo/meiga-win.md#cratesmeiga-winsrcprofilesrs)):

| Shell | Onde a deixa o seu instalador | Como a atopa meiga |
|---|---|---|
| PowerShell 7 | O MSI e o ZIP, en `%ProgramFiles%\PowerShell\<versión>`, coma `7` ou `7-preview`; a Microsoft Store, en `%LOCALAPPDATA%\Microsoft\WindowsApps\Microsoft.PowerShell_8wekyb3d8bbwe`; scoop, en `%USERPROFILE%\scoop\apps\pwsh\current`; e .NET, coma ferramenta global, en `%USERPROFILE%\.dotnet\tools` | O primeiro `pwsh.exe` que existe, nesa orde, empezando pola versión máis alta de `%ProgramFiles%`, e despois as *preview*. O Windows Terminal busca nos mesmos sitios ([`PowershellCoreProfileGenerator.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/PowershellCoreProfileGenerator.cpp#L265-L287)). Só o MSI escribe no rexistro ([`Product.wxs`](https://github.com/PowerShell/PowerShell/blob/v7.6.10/assets/wix/Product.wxs#L386-L404)), e desde a 7.7 xa non hai MSI ([PowerShell#27213](https://github.com/PowerShell/PowerShell/pull/27213)). |
| Windows PowerShell e Command Prompt | No cartafol do sistema, `%SystemRoot%\System32`: `WindowsPowerShell\v1.0\powershell.exe` e `cmd.exe` | No cartafol que dá `GetSystemDirectoryW`. |
| As distribucións de WSL | No rexistro, en `HKCU\Software\Microsoft\Windows\CurrentVersion\Lxss`: unha subchave por distribución, cun GUID por nome, co nome da distribución (`DistributionName`) e o seu estado (`State`); e o GUID da por defecto, en `DefaultDistribution` | Só as instaladas, co `State` 1, e non as que se están instalando (3) ou desinstalando (4) ([`wslservice.idl`](https://github.com/microsoft/WSL/blob/fb4a30feeb88b424a81e19be5eed033cc978d75a/src/windows/service/inc/wslservice.idl#L36-L46)); sen as de Docker Desktop e Rancher Desktop, que son os seus motores, coma o Windows Terminal ([`WslDistroGenerator.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/WslDistroGenerator.cpp#L92-L105)); a por defecto primeiro, e as outras polo seu nome. Ábrese cada unha con `wsl.exe -d <nome>`. |
| Git Bash | O instalador de Git for Windows garda o seu cartafol en `InstallPath`, en `HKLM\Software\GitForWindows` se se instalou para todos os usuarios, e en `HKCU` se non ([`install.iss`](https://github.com/git-for-windows/build-extra/blob/4ba7538365f3e55e02f7623cbb864e228932bbd4/installer/install.iss#L157-L162)); scoop, en `%USERPROFILE%\scoop\apps\git\current` | `bin\bash.exe` en `HKLM`, en `HKCU` e en scoop, nesa orde, con `-i -l`: interactiva e de inicio de sesión, coma no perfil do Windows Terminal que escribe o instalador ([`install.iss`](https://github.com/git-for-windows/build-extra/blob/4ba7538365f3e55e02f7623cbb864e228932bbd4/installer/install.iss#L2988-L2999)). |

Os programas da Microsoft Store son **alias de execución**: arquivos especiais (*reparse points*) que Windows sabe executar, e que `GetFileAttributesW` atopa coma calquera outro, sen abrilos.

**O que lles din os terminais aos seus programas.** Non hai un estándar, pero si costumes:

- `TERM_PROGRAM` di que terminal é, e `TERM_PROGRAM_VERSION`, a súa versión. VS Code pon `vscode` ([`terminalEnvironment.ts`](https://github.com/microsoft/vscode/blob/d03edc4b18d687c45af067195bad9544b5b07475/src/vs/workbench/contrib/terminal/common/terminalEnvironment.ts#L62-L71)), e WezTerm, `WezTerm` ([`config.rs`](https://github.com/wezterm/wezterm/blob/e1eae81a56be8b5487dc77a29616afa568fb57b7/config/src/config.rs#L1583-L1622)). Un programa pode miralo para usar o que só funciona nalgúns terminais.
- `COLORTERM=truecolor` di que o terminal entende as cores de 24 bits ([§37](#37-a-paleta-e-os-estilos-das-celas)). Púñano xa VTE, Konsole e iTerm2, e é o que se lles recomenda mirar aos programas ([*Terminal Colors*](https://github.com/termstandard/colors/blob/caf0bb949ad64307d938a055f7fbec76ce65d91e/README.md#L94-L100)). Póñeno VS Code, WezTerm e Alacritty ([`tty/mod.rs`](https://github.com/alacritty/alacritty/blob/aa5d942f46c40184a3f214830ff5f7989f4733a1/alacritty_terminal/src/tty/mod.rs#L99-L109)); o Windows Terminal, non.
- `TERM` dilles o tipo de terminal aos programas de Unix. WezTerm e Alacritty póñeno tamén en Windows. Os programas de Windows non o usan, e WSL pono para os de Linux: `xterm-256color`.
- O Windows Terminal pon `WT_SESSION`, un GUID de cada sesión, e `WT_PROFILE_ID`, o do seu perfil ([`ConptyConnection.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalConnection/ConptyConnection.cpp#L56-L148)). Un programa pode mirar `WT_SESSION` para saber se corre nel.

**`WSLENV`.** Cando un programa de Windows lanza un de Linux con WSL, o de Linux só recibe as variábeis que nomea `WSLENV` ([§20](#20-bash-wsl-e-shellcheck)), separadas por `:`, cada unha cunhas opcións despois dunha `/`: `/p` traduce unha ruta, `/l` unha lista de rutas, `/u` pasa a variábel só de Windows a Linux, e `/w`, só de Linux a Windows ([*Share Environment Vars between WSL and Windows*](https://devblogs.microsoft.com/commandline/share-environment-vars-between-wsl-and-windows/)). Microsoft recomenda engadir os nomes aos que xa ten, e non substituílos. O Windows Terminal pon os seus diante dos que xa estaban; WezTerm, os seus ao final.

**O contorno en Windows.** Cada proceso ten un **contorno**: unha lista de variábeis, `NOME=valor`, que copia do proceso que o lanza. `GetEnvironmentStringsW` dá o do proceso coma un **bloque**: as variábeis unha detrás doutra, cada unha rematada nun carácter nulo, e outro nulo ao final. As variábeis dun bloque van ordenadas polo nome, sen distinguir maiúsculas ([*Changing Environment Variables*](https://learn.microsoft.com/en-us/windows/win32/procthread/changing-environment-variables)), e `CreateProcessW` pode recibir un para o proceso novo (`lpEnvironment`), en UTF-16 coa opción `CREATE_UNICODE_ENVIRONMENT` ([`CreateProcessW`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw)). Os nomes non distinguen maiúsculas, e poden empezar por `=`: `cmd.exe` garda o cartafol actual de cada unidade en variábeis coma `=C:` ([*What are these strange =C: environment variables?*](https://devblogs.microsoft.com/oldnewthing/20100506-00/?p=14133)). Nun texto, `%NOME%` substitúese polo valor da variábel coma fai `ExpandEnvironmentStringsW`: sen distinguir maiúsculas, e un nome que non é unha variábel queda tal cal, coas súas porcentaxes ([`ExpandEnvironmentStringsW`](https://learn.microsoft.com/en-us/windows/win32/api/processenv/nf-processenv-expandenvironmentstringsw)). O Windows Terminal fai por defecto o contorno de cada tab de novo desde o rexistro, coma o dunha sesión nova de Windows ([`ConptyConnection.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalConnection/ConptyConnection.cpp#L297-L317), co axuste `compatibility.reloadEnvironmentVariables`, que vale `true` por defecto, en [`MTSMSettings.h`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/MTSMSettings.h#L104)); meiga usa o seu, que colle unha vez ao arrancar ([Código › meiga-core › `environment.rs`](codigo/meiga-core.md#cratesmeiga-coresrcenvironmentrs)).

**O cartafol onde empeza.** `CreateProcessW` recibe tamén o cartafol onde empeza o programa (`lpCurrentDirectory`); sen el, o do proceso que o lanza. Ten que ser un cartafol de Windows: un de Linux só llo pode dar WSL, con `wsl.exe --cd <cartafol>`, onde `~` é o persoal de Linux. Cando un perfil é `wsl.exe` sen `--cd`, o Windows Terminal pásalle o cartafol do perfil coma `--cd` ([`utils.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/types/utils.cpp#L1020-L1108)), e meiga fai o mesmo.

**A ordenación.** As funcións `sort` e `sort_by` da biblioteca estándar de Rust usan algoritmos feitos para listas longas e, coma calquera función xenérica, xeran unha copia para cada tipo que ordenan ([§53](#53-xenéricos-e-contadores-atómicos)): en meiga, con cinco tipos, sumaban uns 32 KB. As listas que ordena meiga son curtas, coma as variábeis do contorno, as distribucións de WSL ou os erros do arquivo, e unha ordenación por inserción, tamén estábel, abonda e ocupa moito menos ([Código › meiga-core › `sort.rs`](codigo/meiga-core.md#cratesmeiga-coresrcsortrs)).

**En meiga:**

| Regra | De onde vén |
|---|---|
| Atopar as shells sen lanzar ningún proceso | O Windows Terminal |
| PowerShell 7, nos sitios dos seus instaladores, e un só, «PowerShell» | O Windows Terminal, que fai un perfil por cada un e lle chama «PowerShell» ao mellor ([`PowershellCoreProfileGenerator.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/PowershellCoreProfileGenerator.cpp#L337-L346)) |
| As distribucións de WSL, no rexistro, sen as de Docker Desktop e Rancher Desktop | O Windows Terminal, que non mira `State` |
| Git Bash, con `-i -l` | O perfil que escribe o instalador de Git for Windows |
| O perfil por defecto: PowerShell ou, se non está, Windows PowerShell | O Windows Terminal ([`CascadiaSettingsSerialization.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/CascadiaSettingsSerialization.cpp#L274-L308)) |
| Os perfís, no cartafol persoal, e os de WSL, co `--cd` | O Windows Terminal |
| O + dividido; o ▾ abre o menú dos perfís, co por defecto en negra; e Ctrl+Maiús+Espazo tamén | O Windows Terminal ([`TabRowControl.xaml`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TabRowControl.xaml#L55-L81), [`TerminalPage.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TerminalPage.cpp#L1236-L1240) e [`defaults.json`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/defaults.json#L726-L749)) |
| `TERM_PROGRAM`, `TERM_PROGRAM_VERSION` e `COLORTERM=truecolor` | VS Code e WezTerm |
| Os seus nomes, ao final do `WSLENV`, se aínda non están nel | WezTerm, e a recomendación de Microsoft |

E dúas diferenzas co Windows Terminal. meiga quita `WT_SESSION` e `WT_PROFILE_ID`, que herda se se abre desde el, tamén do `WSLENV`: con eles, os seus programas crerían que corren no Windows Terminal. E un erro no arquivo non o desfai enteiro: o Windows Terminal, cun erro de sintaxe ou de tipo ao arrancar, usa só os seus valores por defecto e móstrao nun diálogo ([`AppLogic.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/AppLogic.cpp#L219-L261)); meiga ignora só o valor que está mal, e o arquivo enteiro só se non o pode ler: se non é TOML, se non é UTF-8 ou se pasa de 1 MiB. Os erros móstraos unha caixa de mensaxe ([§47](#47-pegar-no-terminal-o-filtro-e-o-bracketed-paste)), da xanela de meiga, que se abre cando a xanela xa está na pantalla, para que se vexa diante dela.

O código explícase en [Código › meiga › `shells.rs`](codigo/meiga.md#cratesmeigasrcshellsrs), en [Código › meiga-core › `config.rs`](codigo/meiga-core.md#cratesmeiga-coresrcconfigrs), [› `profile.rs`](codigo/meiga-core.md#cratesmeiga-coresrcprofilers), [› `environment.rs`](codigo/meiga-core.md#cratesmeiga-coresrcenvironmentrs) e [› `sort.rs`](codigo/meiga-core.md#cratesmeiga-coresrcsortrs), e en [Código › meiga-win › `profiles.rs`](codigo/meiga-win.md#cratesmeiga-winsrcprofilesrs).

## 58. Os atallos de teclado: as teclas virtuais, AltGr e os doutros programas

**Que é un atallo.** Unha combinación de teclas que o terminal colle para si, no canto de enviarlla ao programa que corre nel: Ctrl+Maiús+T abre unha tab, e o programa non a recibe. Cada tecla que colle o terminal é unha tecla que perde o programa, así que hai que escoller ben cales colle, e deixar que cada quen as cambie. meiga ten os seus atallos, e a táboa `[shortcuts]` do `config.toml` ([§57](#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)) pode engadir outros, cambiarlles a acción ou liberalos ([ADR 0023](adr/0023-os-atallos-de-teclado.md)):

```toml
[shortcuts]
"ctrl+t" = "new_tab"          # outro atallo para abrir unha tab
"ctrl+6" = "none"             # Ctrl+6 chega outra vez ao programa
"ctrl+alt+1" = "tab_1"        # Ctrl+Alt+1 mostra a primeira tab, coma no Windows Terminal
```

**Como se escribe un atallo.** O Windows Terminal escribe os seus coma texto, `ctrl+shift+t`: os modificadores `ctrl`, `alt`, `shift` e `win`, e unha tecla, unidos con `+` ([*Windows Terminal Actions*](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/actions)). A tecla é unha letra ou un díxito; un nome, coma `enter`, `pgup` ou `numpad_plus`; `vk(N)`, unha tecla virtual polo seu número ([§41](#41-o-teclado-en-windows)); `sc(N)`, un código de exploración; ou un carácter calquera, que busca na distribución do teclado de agora con [`VkKeyScanW`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-vkkeyscanw) ([`KeyChordSerialization.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/KeyChordSerialization.cpp#L124-L234)). meiga le a mesma sintaxe, sen `win`, porque as teclas Windows son de Windows, e sen `vk()`, `sc()` nin os caracteres: un carácter depende da distribución, e o mesmo arquivo daría outra tecla noutro equipo, ou ningunha. Para as teclas que escriben un signo, o Windows Terminal ten catro nomes que valen en calquera distribución, `plus`, `comma`, `minus` e `period` ([`KeyChordSerialization.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/KeyChordSerialization.cpp#L22-L88)): as teclas virtuais `VK_OEM_PLUS`, `VK_OEM_COMMA`, `VK_OEM_MINUS` e `VK_OEM_PERIOD`, que Windows define, para calquera país ou rexión, coma a tecla que escribe ese signo ([*Virtual-Key Codes*](https://learn.microsoft.com/en-us/windows/win32/inputdev/virtual-key-codes)). No teclado español, a tecla `+` está ao lado do Intro; no estadounidense, é a do `=`. Así, meiga busca os atallos pola tecla virtual, e non polo carácter: `ctrl+shift+2` é a tecla do 2 en calquera distribución, aínda que con Maiús escriba `"` no teclado español e `@` no estadounidense.

**AltGr e Ctrl+Alt.** Windows dá AltGr coma o Ctrl esquerdo e o Alt dereito ([§41](#41-o-teclado-en-windows)), así que un atallo con Ctrl+Alt colle tamén as teclas que se escriben con AltGr: no teclado español, AltGr+1, AltGr+2 e AltGr+3 escriben `|`, `@` e `#`, e un atallo `ctrl+alt+2` impediría escribir a arroba. Por iso Raymond Chen explica que os programas non deben usar Ctrl+Alt nos seus atallos ([*Why Ctrl+Alt shouldn't be used as a shortcut modifier*](https://devblogs.microsoft.com/oldnewthing/20040329-00/?p=40003)), e Chromium déixao escrito no seu código ([`accelerator_table.cc`](https://github.com/chromium/chromium/blob/158.0.8127.37/chrome/browser/ui/accelerator_table.cc#L42-L43)). O Windows Terminal usa Ctrl+Alt+1…9 para mostrar a tab N, pero non mira os atallos mentres están premidos o Ctrl esquerdo e o Alt dereito, estean ou non os outros dous ([`TermControl.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalControl/TermControl.cpp#L1800-L1814) e [`ControlKeyStates.hpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalCore/ControlKeyStates.hpp#L124-L127)): AltGr segue escribindo, e os seus atallos fanse co Alt esquerdo. meiga fai o mesmo, pero conta coma AltGr só o Ctrl esquerdo e o Alt dereito sen o Ctrl dereito nin o Alt esquerdo, coma o seu teclado desde a 1.7 ([ADR 0014](adr/0014-o-teclado.md)); calquera outra combinación de Ctrl e Alt é Ctrl+Alt. Nun teclado sen AltGr, coma o estadounidense, o Alt dereito é un Alt normal, pero o Ctrl esquerdo co Alt dereito segue sendo AltGr para os dous terminais: un atallo `ctrl+alt+…` faise co Alt esquerdo.

**O que perden os programas.** As teclas que non colle meiga chegan ao programa enteiras, no win32-input-mode, e os programas que len VT, coma os de WSL, reciben o que traduce o ConPTY ([§42](#42-as-teclas-no-terminal-win32-input-mode-e-vt)). Con Ctrl, os díxitos do 2 ao 8 dan códigos de control, os mesmos ca Ctrl e os signos que os daban nos terminais de antes, e o 1 e o 9 dan o propio díxito ([`terminalInput.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/input/terminalInput.cpp#L497-L521)). Algúns programas usan esas teclas, e os atallos novos da 2.6 cóllenas:

| Teclas | O que recibe un programa que le VT | Quen o usa |
|---|---|---|
| Ctrl+2 | `NUL`, coma Ctrl+@ | readline, en bash: `set-mark`, a marca da rexión ([manual de bash](https://www.gnu.org/software/bash/manual/html_node/Miscellaneous-Commands.html)) |
| Ctrl+6 | `RS`, coma Ctrl+^ | vim: volta ao arquivo anterior ([`CTRL-^`](https://vimhelp.org/editing.txt.html#CTRL-%5E)) |
| Ctrl+7 | `US`, coma Ctrl+_ | readline: `undo`, desfai |
| Ctrl+RePáx e Ctrl+AvPáx | `ESC [ 5 ; 5 ~` e `ESC [ 6 ; 5 ~` | vim: a páxina de tabs anterior e a seguinte ([`CTRL-<PageUp>`](https://vimhelp.org/tabpage.txt.html#CTRL-%3CPageUp%3E) e [`CTRL-<PageDown>`](https://vimhelp.org/tabpage.txt.html#CTRL-%3CPageDown%3E)); PSReadLine, que as recibe coma eventos: despraza a xanela da consola unha liña ([`KeyBindings.cs`](https://github.com/PowerShell/PSReadLine/blob/v2.4.5/PSReadLine/KeyBindings.cs#L256-L261)) |

Ctrl+3, Ctrl+4, Ctrl+5 e Ctrl+8 dan `ESC`, `FS`, `GS` e `DEL`, e Ctrl+1 e Ctrl+9, o díxito. Quen as queira no programa libéraas con `"none"`. Alt cos díxitos, en cambio, segue indo ao programa: no PSReadLine e en bash dá un argumento numérico, as veces que se repite a orde seguinte ([`KeyBindings.cs`](https://github.com/PowerShell/PSReadLine/blob/v2.4.5/PSReadLine/KeyBindings.cs#L220-L230) e [`digit-argument`](https://www.gnu.org/software/bash/manual/html_node/Numeric-Arguments.html)).

**Os atallos das tabs noutros programas:**

| Programa | Atallos das tabs |
|---|---|
| Chrome 158 | Ctrl+1…8, a tab N, e Ctrl+9, a última, tamén cos díxitos do teclado numérico; Ctrl+Tab e Ctrl+AvPáx, a seguinte, e Ctrl+Maiús+Tab e Ctrl+RePáx, a anterior ([`accelerator_table.cc`](https://github.com/chromium/chromium/blob/158.0.8127.37/chrome/browser/ui/accelerator_table.cc#L76-L100)); en Linux, tamén Alt+1…9 ([`accelerator_table.cc`](https://github.com/chromium/chromium/blob/158.0.8127.37/chrome/browser/ui/accelerator_table.cc#L257-L278)). |
| Windows Terminal 1.25 | Ctrl+Alt+1…8, a tab N, e Ctrl+Alt+9, a última; Ctrl+Tab e Ctrl+Maiús+Tab; Ctrl+Maiús+1…9, o perfil N do seu menú; e Ctrl+Maiús+D, duplicar a tab ([`defaults.json`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/defaults.json#L739-L761)). |
| Warp, en Windows | Ctrl+1…8 e Ctrl+9, e Ctrl+RePáx e Ctrl+AvPáx ([a súa documentación](https://github.com/warpdotdev/docs/blob/9894bc06861026ac727b9ea6cb7fac26bc6abe51/src/content/docs/getting-started/keyboard-shortcuts.mdx#L337-L355)). |

**Cando a tab ou o perfil N non existe.** Chrome non fai nada ([`browser_commands.cc`](https://github.com/chromium/chromium/blob/158.0.8127.37/chrome/browser/ui/browser_commands.cc#L1584-L1619)). O Windows Terminal mostra a última tab ([`TabManagement.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TabManagement.cpp#L539-L562)), e, se o perfil N non existe, non abre nada e deixa a tecla para o programa ([`AppActionHandlers.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/AppActionHandlers.cpp#L459-L478)). meiga non fai nada nos dous casos, e a tecla tampouco lle chega ao programa: así, o que recibe o programa non depende de cantas tabs haxa abertas, nin de cantas shells atope meiga en cada equipo.

**As repeticións.** Mentres se mantén unha tecla, chegan máis `WM_KEYDOWN`, co bit 30 do `lParam` posto ([§41](#41-o-teclado-en-windows)). meiga repite só as accións que se fan pouco a pouco: a tab seguinte e a anterior, o historial e o zoom, menos o tamaño do principio. As outras fanse unha vez, e unha tecla mantida un pouco de máis non abre nin pecha varias tabs. As teclas dun atallo non lle chegan ao programa nin mentres repiten nin cando soben. E, ao revés, unha tecla que baixou para o programa é súa ata que sobe: as súas repeticións non buscan atallos, tamén cos modificadores que se premen mentres tanto, e o programa recibe a súa soltura.

**En meiga:**

| Regra | De onde vén |
|---|---|
| Os atallos, nunha táboa do arquivo, e `"none"` para liberar un | O Windows Terminal, que libera un atallo cun `"command": null` ([`ActionMap.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/ActionMap.cpp#L802-L827)) |
| A sintaxe, `ctrl+shift+t`, e os nomes das teclas | O Windows Terminal, sen `win`, `vk()`, `sc()` nin os caracteres |
| Os atallos, pola tecla virtual | O Windows Terminal, salvo cun carácter |
| Ctrl+1…8, a tab N, e Ctrl+9, a última, só cos díxitos de arriba | Chrome e o Warp; Chrome, tamén cos do teclado numérico |
| Ctrl+RePáx e Ctrl+AvPáx, a anterior e a seguinte | Chrome e o Warp |
| Ctrl+Maiús+1…9, o perfil N, e Ctrl+Maiús+D, duplicar a tab | O Windows Terminal |
| Ningún atallo con AltGr | O Windows Terminal; e Chromium e Raymond Chen, que non usan Ctrl+Alt |
| Unha tab N que non existe non fai nada | Chrome |

E dúas diferenzas co Windows Terminal: a tab N vai con Ctrl, e non con Ctrl+Alt, por AltGr; e un perfil N que non existe tampouco deixa a tecla para o programa. Atopar a acción dunha tecla é percorrer unha lista dunhas cincuenta entradas, só cando unha tecla baixa: en repouso, nada.

O código explícase en [Código › meiga-core › `shortcut.rs`](codigo/meiga-core.md#cratesmeiga-coresrcshortcutrs) e [› `config.rs`](codigo/meiga-core.md#cratesmeiga-coresrcconfigrs), e en [Código › meiga › `view.rs`](codigo/meiga.md#cratesmeigasrcviewrs), [› `tabs.rs`](codigo/meiga.md#cratesmeigasrctabsrs) e [› `shells.rs`](codigo/meiga.md#cratesmeigasrcshellsrs).

## 59. O fin do programa, o código de saída e o reinicio noutros terminais

**O código de saída.** Cando un programa remata, deixa un número: 0 se todo foi ben e, se non, o que escolla el. `GetExitCodeProcess` dáo, ou `STILL_ACTIVE` (259) mentres o programa segue vivo ([§32](#32-procesos-tubaxes-e-eventos)). Unha shell sae co número que lle dea `exit` e, sen el, cun que depende da shell. Co exemplo `conpty` de `meiga-win`, escribindo as liñas:

| Shell | `exit` sen número |
|---|---|
| PowerShell 7 e Windows PowerShell | 0, tamén despois dun comando que falla, coma `cmd /c exit 3` ou `Get-Item` dun arquivo que non existe |
| cmd | O `ERRORLEVEL` do último comando: 1 despois dun `dir` que falla, e 3 despois de `cmd /c exit 3` |
| bash | O código do último comando: 1 despois de `false` |

Así, se só o 0 pecha a tab, `exit` despois dun erro déixaa aberta en cmd e en bash, e péchaa en PowerShell.

**Cando remata o programa, noutros terminais:**

| Terminal | O que fai |
|---|---|
| Windows Terminal 1.25 | Co código 0, a conexión queda *Closed*; con outro, *Failed* ([`ConptyConnection.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalConnection/ConptyConnection.cpp#L537-L551)). Nos dous casos escribe, nunha fila nova, `[process exited with code N (0x…)]` e, debaixo, «You can now close this terminal with Ctrl+D, or press Enter to restart.» ([`Resources.resw`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalConnection/Resources/en-US/Resources.resw#L206-L218)): `\r\n`, as dúas liñas e outro `\r\n`, coas cores, os caracteres e os modos que deixase o programa, e sen borrar nada ([`ConptyConnection.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalConnection/ConptyConnection.cpp#L517-L528)). A opción `closeOnExit` de cada perfil decide se pecha o panel ([`TerminalPaneContent.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TerminalPaneContent.cpp#L228-L253)): `automatic`, a de por defecto ([`MTSMSettings.h`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/MTSMSettings.h#L94)), e `graceful` péchano con *Closed*; `always`, sempre; e `never`, nunca. Un programa que non arranca escribe ``[error … when launching `…']`` e, con algúns erros, unha liña que o explica, sen o aviso; e nunca pecha o panel, para que unha configuración mal non abra e peche o terminal no momento. |
| VS Code 1.146 | Pecha o terminal con calquera código; cun que non é 0, mostra unha notificación, salvo se o último que se escribiu foi Ctrl+D ([`terminalInstance.ts`](https://github.com/microsoft/vscode/blob/1.146.0/src/vs/workbench/contrib/terminal/browser/terminalInstance.ts#L1735-L1821)). |
| WezTerm 20240203-110809-5046fc22 | `exit_behavior`: `Close`, o de por defecto, pecha o panel; `CloseOnCleanExit`, só co 0 e cos códigos que engada `clean_exit_codes`, baleiro por defecto; e `Hold`, nunca ([`config.rs`](https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/config/src/config.rs#L1893-L1903) e [`localpane.rs`](https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/mux/src/localpane.rs#L286-L322)). A súa documentación avisa de que as shells saen co código do último comando ([`exit_behavior`](https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/docs/config/lua/config/exit_behavior.md)). |
| Alacritty 0.17 | Pecha a xanela, salvo con `--hold` ([`alacritty.1.scd`](https://github.com/alacritty/alacritty/blob/v0.17.0/extra/man/alacritty.1.scd#L20-L22)). |

**Un programa que sae da súa consola.** O Windows Terminal solta a pseudoconsola despois de arrancar o programa ([`ConptyConnection.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalConnection/ConptyConnection.cpp#L451)): `ConptyReleasePseudoConsole` pecha o *handle* que mantén vivo o ConPTY, que remata entón cando sae del o último proceso ([`winconpty.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/winconpty/winconpty.cpp#L558-L577)). Nese momento, a conexión mira o código do programa. Un programa que saíu da súa consola (`FreeConsole`) e segue vivo ten aínda `STILL_ACTIVE`, que o Windows Terminal trata coma o 0: o panel pecha, e o programa segue. meiga non a solta: a sesión remata cando remata o programa ([ADR 0011](adr/0011-fin-e-peche-das-sesions.md), decisión 5), e un programa así deixa a súa tab coma mentres estaba nela, ata que remata. Por iso, en meiga, un fin sen código só chega se falla o ConPTY, e non é un fin limpo ([ADR 0024](adr/0024-o-fin-do-programa-e-o-reinicio.md), decisión 1).

**O reinicio do Windows Terminal.** Co panel *Closed* ou *Failed*, Ctrl+D (0x04) pecha o panel e Intro reinicia ([`ControlCore.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalControl/ControlCore.cpp#L520-L541)), coma *Restart connection*, no menú do terminal, que só aparece entón ([`TerminalPage.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TerminalPage.cpp#L5504-L5507)); a acción `restartConnection` non ten atallo ([`defaults.json`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/defaults.json#L626)). O reinicio fai dúas cousas ([`TerminalPage.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TerminalPage.cpp#L3862-L3881)): un reinicio do terminal que non borra o texto (`HardResetWithoutErase`), cos modos e as cores coma nun terminal novo; e unha conexión nova, co mesmo perfil e a mesma liña de comandos, no cartafol actual se o coñece ([`TerminalPage.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TerminalPage.cpp#L1578-L1619)), que herda o cursor: o ConPTY (`PSEUDOCONSOLE_INHERIT_CURSOR`) pregúntalle ao terminal onde está (`ESC [ 6 n`) e agarda a resposta ata 1 s, e o programa novo empeza debaixo do texto de antes ([`ConptyConnection.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalConnection/ConptyConnection.cpp#L264-L273) e [`VtIo.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/host/VtIo.cpp#L183-L217)). meiga empeza nunha pantalla limpa, coma o ConPTY cando arranca, e o texto de antes pasa ao historial: `ESC [ 2 J`, na pantalla principal de `alacritty_terminal`, sube ao historial as filas ata a última con texto ([`term/mod.rs`](https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/mod.rs#L1788-L1804) e [`grid/mod.rs`](https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/grid/mod.rs#L309-L333)), mentres que `ESC c` borraría tamén o historial ([`term/mod.rs`](https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/mod.rs#L1833-L1858)).

**En meiga:**

| Regra | De onde vén |
|---|---|
| Só o código 0 é un fin limpo, e pecha a tab | O Windows Terminal, co seu `closeOnExit` por defecto, e WezTerm con `CloseOnCleanExit` |
| A última tab pecha a xanela, e meiga sae co 0 | O Windows Terminal |
| Con outro fin, a liña do código e, debaixo, «You can now close this tab with Ctrl+D, or press Enter to restart.» | O Windows Terminal, coa tab no canto do terminal |
| A liña do fin nunha fila nova só se o cursor non está ao principio dunha fila baleira; coas cores, os caracteres e o paso á fila seguinte por defecto e a rexión de desprazamento enteira; e borrando desde ela ata o final da pantalla o que deixou o programa | Propio: o Windows Terminal empeza sempre unha fila nova, deixa todo coma o deixou o programa e non borra nada |
| Sen programa, Intro reinicia e Ctrl+D pecha a tab | O Windows Terminal |
| Un programa que non arranca mostra tamén o aviso | O Windows Terminal, onde Intro e Ctrl+D fan o mesmo, pero sen o aviso |
| *Restart tab*, no menú da tab, desactivado mentres corre o programa | O Windows Terminal, que só mostra *Restart connection* cando se pode usar |
| Reiniciar repite o perfil, a liña de comandos e o cartafol | O Windows Terminal, que usa o cartafol actual se o coñece; meiga, o do perfil, coma *Duplicate tab* |
| O programa novo, nunha pantalla limpa, co texto de antes no historial | O ConPTY, que empeza así |

E tres diferenzas co Windows Terminal: un fin sen código non é limpo; a liña do fin lese igual deixe o que deixe o programa, e borra o que había debaixo dela; e o programa novo non herda o cursor. O fin non engade ningún fío nin temporizador: chega co aviso que xa enviaba o fío lector.

O código explícase en [Código › meiga › `session.rs`](codigo/meiga.md#cratesmeigasrcsessionrs), [› `tabs.rs`](codigo/meiga.md#cratesmeigasrctabsrs) e [› `view.rs`](codigo/meiga.md#cratesmeigasrcviewrs), e en [Código › meiga-core › `term/mod.rs`](codigo/meiga-core.md#cratesmeiga-coresrctermmodrs).

## 60. Moitas tabs noutros terminais

**Cando as tabs non caben.** Unha barra con moitas tabs ten que escoller: encollelas sen límite, ata que non se ve nada delas; non mostrar as que sobran; desprazalas; ou poñelas en varias filas. E, ao pechar varias seguidas co rato, se as outras corren ou agardan, para que o seguinte × quede debaixo do punteiro. meiga colle as súas regras de catro barras: a do Windows Terminal, coa `TabView` de WinUI 2.8.4 ([§55](#55-as-barras-de-tabs-chrome-e-o-windows-terminal)), a de Chrome, a de Firefox e a do Warp ([ADR 0025](adr/0025-moitas-tabs-e-os-indicadores.md)). As medidas van en píxeles a escala 100 %, ou en DIP, que son o mesmo; e Chrome, Firefox e o Warp, co seu código do 17 de novembro de 2026.

**O ancho das tabs:**

| Barra | Ancho | Cando nin así caben |
|---|---|---|
| Windows Terminal 1.25 | De 100 a 240 ([`TabView_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView_themeresources.xaml#L258-L259)), todas iguais: `(ancho − 8) / N`, entre eses dous ([`TabView.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView.cpp#L1106-L1111)) | Aparecen dous botóns de desprazamento, un a cada lado das tabs ([`TabView.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView.cpp#L1138-L1148)) |
| Chrome | Ata 256 DIP; a activa, polo menos 56, e as outras, 32, solapadas 18 ([`tab_style.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/tabs/tab_style.cc#L27-L114)). Unha tab que non é a activa só ten o × se mide polo menos 108 ([`tab.h`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/tabs/tab.h#L76-L80)) | As que sobran non se ven ([`tab_container.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/tabs/tab_container.cc#L1740-L1750)). Unha barra nova, desactivada por defecto ([`features.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/tabs/features.cc#L23)), desprázaas |
| Firefox | De 76 ([`firefox.js`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/app/profile/firefox.js#L1171)) a 225 ([`tabs.css`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/themes/shared/tabbrowser/tabs.css#L182-L190)). Cando non caben, ou miden 140 ou menos, só a escollida ten o × ([`tabs.mjs`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/components/tabbrowser/content/tabs.mjs#L1456-L1498)) | Desprázanse, entre dúas frechas |
| Warp | Ata 200, sen mínimo ([`tab.rs`](https://github.com/warpdotdev/warp/blob/429ade6e6a89eabb21d72db34eb49b2cb775efe0/app/src/tab.rs#L2356-L2414)); por debaixo de 42, só a icona ([`tab.rs`](https://github.com/warpdotdev/warp/blob/429ade6e6a89eabb21d72db34eb49b2cb775efe0/app/src/tab.rs#L270-L271)) | Seguen apertándose: a barra é unha fila sen desprazamento ([`view.rs`](https://github.com/warpdotdev/warp/blob/429ade6e6a89eabb21d72db34eb49b2cb775efe0/app/src/workspace/view.rs#L21177-L21476)) |

**Desprazar as tabs:**

| Barra | Os botóns | A roda | A tab escollida |
|---|---|---|---|
| Windows Terminal | Dous `RepeatButton` de 32 × 24, que só se ven cando as tabs non caben, e que repiten mentres seguen premidos: aos 50 ms e despois cada 100 ([`TabView.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView.xaml#L254-L286)). Cada clic move 50 píxeles, media tab ([`TabView.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView.cpp#L21-L22)), e o da esquerda desactívase ao principio, e o da dereita ao final ([`TabView.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView.cpp#L646-L691)) | A do `ScrollViewer` de Windows, sen código propio. Cambiar de tab coa roda é unha [petición](https://github.com/microsoft/terminal/issues/5924) aberta desde 2020 | Vai á vista ao escollela ([`TabViewItem.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabViewItem.cpp#L178-L182)) e ao cambiar o tamaño ([`TabView.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView.cpp#L693-L703)), e o Windows Terminal lévaa á vista en cada cambio de tab ([`TabManagement.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TabManagement.cpp#L973)) |
| Chrome, a barra nova | Frechas nos extremos, só cando as tabs non caben; cada clic move o ancho visíbel menos 32 DIP, o mínimo dunha tab que non é a activa ([`tab_scroll_button_container.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/tabs/horizontal/tab_scroll_button_container.cc#L302-L306)) | A vertical despraza en horizontal ([`scroll_view.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/ui/views/controls/scroll_view.cc#L1043-L1064) e [`tab_strip_view.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/tabs/common/tab_strip_view.cc#L775)) | A activa, sempre á vista ([`tab_strip_view.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/tabs/common/tab_strip_view.cc#L471-L503)) |
| Firefox | Frechas nos extremos, só cando as tabs non caben ([`arrowscrollbox.css`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/toolkit/themes/shared/arrowscrollbox.css#L7-L8)); cada clic leva á vista a seguinte tab oculta ([`arrowscrollbox.js`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/toolkit/content/widgets/arrowscrollbox.js#L340-L376)) | A vertical despraza en horizontal ([`arrowscrollbox.js`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/toolkit/content/widgets/arrowscrollbox.js#L667-L745)), 76 píxeles por liña ([`tabs.mjs`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/components/tabbrowser/content/tabs.mjs#L155-L157)) | Sempre á vista ([`tabs.mjs`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/components/tabbrowser/content/tabs.mjs#L1504-L1526)) |

O botón que abre unha tab non se despraza: no Windows Terminal vai despois da columna das tabs ([`TabRowControl.xaml`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TabRowControl.xaml#L48-L136) e [`TabView.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView.xaml#L45-L50)), e en Firefox, cando as tabs non caben, móstrase o da barra de ferramentas, fóra do desprazamento ([`tabs.css`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/themes/shared/tabbrowser/tabs.css#L3323-L3330)). Ningunha das catro mostra outra tab coa roda.

**Pechar varias seguidas.** Cando se pecha unha tab co seu ×, as da súa dereita corren á esquerda e, se non estaban no seu ancho máximo, medran: o × da seguinte xa non queda debaixo do punteiro. Por iso tres das catro deixan as tabs co seu ancho mentres o punteiro segue na barra:

| Barra | Que queda quieto, e cando | Ata cando |
|---|---|---|
| Windows Terminal | O ancho das tabs, ao pechar co × ou co botón do medio co punteiro na fila das tabs ([`TabView.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView.cpp#L737-L780) e [`TabViewItem.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabViewItem.cpp#L349)); non se a tab era a última, nin con Ctrl+F4 ([`TabView.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView.cpp#L1424)) | Ata que o punteiro sae da fila, sen temporizador ([`TabView.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.4/dev/TabView/TabView.cpp#L577-L588)) |
| Chrome | O ancho dispoñíbel para as tabs, ao pechar co rato, e non co teclado nin co menú ([`tab_container.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/tabs/tab_container.cc#L750-L775)) | 300 ms despois de que o punteiro saia da barra, cunha marxe de 40 DIP por debaixo e 60 á dereita ([`mouse_watcher.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/ui/views/mouse_watcher.cc#L24-L26) e [`tab_container.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/tabs/tab_container.cc#L1628-L1649)); cun clic fóra dela, no momento |
| Firefox | O ancho das tabs, ao pechar co × ou co botón do medio ([`tabs.mjs`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/components/tabbrowser/content/tabs.mjs#L614-L631) e [`Tabbrowser.sys.mjs`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/components/tabbrowser/Tabbrowser.sys.mjs#L6555-L6568)), e cun dobre clic se se activa, que por defecto non ([`firefox.js`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/app/profile/firefox.js#L1147)); co menú e co teclado, non | Ata que o punteiro pasa á páxina ou sae da xanela, sen temporizador ([`tabs.mjs`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/components/tabbrowser/content/tabs.mjs#L254-L274)), ou ata outro cambio na barra, coma abrir unha tab ([`tabs.mjs`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/components/tabbrowser/content/tabs.mjs#L1528-L1646)) |
| Warp | O ancho das tabs, só mentres o punteiro está nun × ([`view.rs`](https://github.com/warpdotdev/warp/blob/429ade6e6a89eabb21d72db34eb49b2cb775efe0/app/src/workspace/view.rs#L25735-L25744)) | Ata que o punteiro sae do × |

**Os indicadores:**

| Barra | Que mostra unha tab |
|---|---|
| Windows Terminal | Á esquerda do título, varios á vez: o progreso, a campá, o zoom, só lectura, o programa rematado e a difusión da entrada ([`TabHeaderControl.xaml`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TabHeaderControl.xaml#L17-L76)), e ningún de actividade ([`TerminalTabStatus.idl`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TerminalTabStatus.idl#L10-L18)). O programa rematado, cando un panel quedou aberto despois do fin do seu programa ([`Tab.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Tab.cpp#L1297-L1308)); e a campá, ata que a tab colle o foco ([`Tab.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Tab.cpp#L344-L366)), e na que xa o ten, 2 s ([`Tab.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Tab.cpp#L488)) |
| Chrome | Un punto de 6 DIP na esquina da icona ([`tab_icon.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/tabs/tab/tab_icon.cc#L285-L311)), cando a tab pide atención e, se non é a activa, cando a bloquea un diálogo ([`tab.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/tabs/tab.cc#L1467-L1476)); e só unha icona de alerta, coma o son ou a gravación: a de máis prioridade ([`tab_alert_controller.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/tabs/alert/tab_alert_controller.cc#L328-L339)) |
| Firefox | Un punto de 4 píxeles debaixo da icona ([`tabs.css`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/themes/shared/tabbrowser/tabs.css#L1321-L1357)), cando cambia o título dunha tab que non é a escollida ([`Tabbrowser.sys.mjs`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/components/tabbrowser/Tabbrowser.sys.mjs#L9987-L9990)) ou a tab pide atención ([`Tabbrowser.sys.mjs`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/components/tabbrowser/Tabbrowser.sys.mjs#L10046)), ata que se escolle ([`Tabbrowser.sys.mjs`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/components/tabbrowser/Tabbrowser.sys.mjs#L2066-L2067)) |
| Warp | Un só oco, para o indicador de máis prioridade ([`tab.rs`](https://github.com/warpdotdev/warp/blob/429ade6e6a89eabb21d72db34eb49b2cb775efe0/app/src/tab.rs#L1030-L1231)), coma un triángulo cando un comando rematou mal ([`tab.rs`](https://github.com/warpdotdev/warp/blob/429ade6e6a89eabb21d72db34eb49b2cb775efe0/app/src/tab.rs#L1641-L1670)) |

**A campá.** O carácter BEL (0x07) toca a campá do terminal, salvo dentro dunha secuencia OSC, que remata coma con ST (`ESC \`): un título posto con `ESC ] 0 ; … BEL` non a toca. `alacritty_terminal` avisa co evento `Bell`, e a fachada de meiga, coa marca `bell` dos cambios que devolve `feed`. No Windows Terminal, `bellStyle` ([`MTSMSettings.h`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/MTSMSettings.h#L96), por defecto `audible`) decide o que fai ([`TerminalPaneContent.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TerminalPaneContent.cpp#L264-L299)): soa, ilumina o terminal durante 1 s ([`TermControl.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalControl/TermControl.cpp#L3392-L3438)) ou fai destellar a barra de tarefas, só se a xanela non ten o foco ([`IslandWindow.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/IslandWindow.cpp#L919-L924)); e como moito unha vez por segundo ([`TermControl.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalControl/TermControl.cpp#L367-L378)).

**A roda.** Cada paso da roda trae 120 (`WHEEL_DELTA`) en `WM_MOUSEWHEEL`, adiante, e en `WM_MOUSEHWHEEL`, á dereita; as rodas de alta precisión e os *touchpads* envían anacos máis pequenos, que hai que sumar ([§44](#44-o-rato-en-windows)).

**En meiga:**

| Regra | De onde vén |
|---|---|
| As tabs, de 100 a 240 píxeles, todas iguais | O Windows Terminal |
| Cando nin así caben, unha franxa entre dous botóns de desprazamento, que só aparecen entón; o + e o ▾ van á dereita, sempre no mesmo sitio | O Windows Terminal e Firefox |
| Os botóns, máis escuros e sen resalte mentres a franxa non se pode desprazar cara ao seu lado | O Windows Terminal, que os desactiva |
| Un clic leva á vista, enteira, a seguinte tab que a franxa oculta por ese lado | Firefox; o Windows Terminal move media tab |
| Mantido, repite aos 250 ms e despois cada 100 | A franxa da barra de desprazamento de meiga ([§52](#52-a-barra-de-desprazamento-e-o-zoom)), e os botóns do Windows Terminal |
| A roda despraza unha tab por paso, sumando os anacos, e non mostra ningunha: a vertical adiante, cara á primeira; a horizontal, cara ao seu lado | Firefox e a barra nova de Chrome, que desprazan coa roda vertical |
| A tab que se mostra, sempre á vista | O Windows Terminal, Chrome e Firefox |
| Ao pechar co × ou co botón do medio, as outras quedan co seu ancho ata que o punteiro sae da barra, sen temporizador; co teclado e co menú, non; e pechar a última recolócaas no momento | O Windows Terminal |
| Un indicador antes do título, só un: o fin, a campá ou a actividade, por esa orde | O Warp e Chrome, que mostran só un, por prioridade |
| O fin, unha × vermella, tamén na tab que se mostra | O indicador do programa rematado do Windows Terminal |
| A campá, 🔔 en ámbar, e a actividade, ●, só das tabs ocultas, ata que se mostran | O punto de Chrome e de Firefox, e a campá do Windows Terminal, ata que a tab colle o foco |
| A campá na tab que se mostra non fai nada | Propio: na 8.4, se fai falta, coma o `bellStyle` do Windows Terminal |

Sen fíos nin temporizadores novos: os botóns repiten co temporizador dos fotogramas, só mentres seguen premidos; e unha tab oculta esperta a xanela, desde que se oculta, unha vez pola súa primeira saída e outra pola súa primeira campá.

O código explícase en [Código › meiga › `tabbar.rs`](codigo/meiga.md#cratesmeigasrctabbarrs), [› `tabs.rs`](codigo/meiga.md#cratesmeigasrctabsrs) e [› `session.rs`](codigo/meiga.md#cratesmeigasrcsessionrs), e en [Código › meiga-core › `ui/tabbar.rs`](codigo/meiga-core.md#cratesmeiga-coresrcuitabbarrs).

## 61. O fin dun proceso e dos seus fíos

**Cando sae un proceso.** Cando un proceso de Windows sae, os seus outros fíos rematan no momento, sen acabar o que estaban a facer, e péchanse todos os *handles* que tiña abertos ([`ExitProcess`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-exitprocess)). Nun programa de Rust, isto pasa cando remata o fío principal, ao voltar `main`: remata o programa enteiro, aínda que sigan correndo outros fíos ([`std::thread`](https://doc.rust-lang.org/std/thread/index.html)). Un fío que debe acabar algo antes de que saia o programa ten que ter a alguén que agarde por el.

**`JoinHandle`.** Crear un fío ([§32](#32-procesos-tubaxes-e-eventos)) devolve un [`JoinHandle`](https://doc.rust-lang.org/std/thread/struct.JoinHandle.html), o permiso para agardar por el:

| | Que fai |
|---|---|
| `join` | Agarda a que remate o fío, e devolve o que devolveu a súa función, ou un erro se fallou cun *panic*. Se o fío xa rematou, volta no momento. Consome o `JoinHandle`. |
| `is_finished` | Di, sen agardar, se a función do fío xa voltou. Pode dicir que si un intre antes de que o fío remate de todo, pero un `join` despois só agardaría ese intre. |
| Soltalo | O fío queda ceibe (*detached*): segue correndo, pero xa non hai forma de agardar por el. |

En Windows, cada `JoinHandle` garda aberto un *handle* do seu fío ata que se solta ou se agarda por el: con el cambia meiga a prioridade dos lectores ([§54](#54-a-prioridade-dos-fíos-setthreadpriority)).

**Agardar por varios obxectos á vez.** [`WaitForMultipleObjects`](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitformultipleobjects) agarda por unha lista de obxectos, coma eventos ou procesos ([§32](#32-procesos-tubaxes-e-eventos)):

- A lista ten polo menos un obxecto, e como moito 64 (`MAXIMUM_WAIT_OBJECTS`).
- Con `bWaitAll` a `FALSE`, volta en canto se sinala calquera deles, coa súa posición na lista (`WAIT_OBJECT_0` máis a posición); se hai varios sinalados, coa do primeiro. Con `TRUE`, agarda a que estean sinalados todos á vez.
- Un obxecto que queda sinalado, coma un proceso que rematou ou un evento de reinicio manual, fai que a seguinte espera volte no momento con el outra vez: para agardar polos outros, hai que quitalo da lista.
- Se pasa o tempo máximo, volta con `WAIT_TIMEOUT`, e se falla, con `WAIT_FAILED`.

**Os avisos dun *job*.** Un *job* pode avisar nun porto de completado ([`JOBOBJECT_ASSOCIATE_COMPLETION_PORT`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_associate_completion_port)) cando entra ou sae del cada proceso, ou cando xa non lle queda ningún. Pero, salvo os dos seus límites de notificación, Microsoft di que a súa entrega non está garantida: que non chegue un aviso non quere dicir que non pasase.

**O Windows Terminal ao pechar unha conexión.** [`ConptyConnection::Close`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalConnection/ConptyConnection.cpp#L667-L702) pecha a pseudoconsola, para que o ConPTY lles envíe `CTRL_CLOSE_EVENT` aos seus programas; despois, mentres o seu fío da saída non remata, cancela as súas lecturas (`CancelIoEx`) e agarda por el ata 1 s, outra vez e outra; e por último solta o *handle* do programa e a tubaxe. Non usa *jobs* nin remata ningún programa.

**En meiga** ([ADR 0026](adr/0026-o-peche-das-sesions-ao-sair.md)):

| Regra | Por que |
|---|---|
| Antes de saír, `main` agarda polos escritores das sesións que se pecharon (`conpty::wait_for_closed_sessions`), sen límite de tempo | Ao saír, os escritores rematarían no medio da súa espera, e unha sesión bloqueada quedaría así para sempre, co seu ConPTY e os seus programas |
| Cada sesión garda o `JoinHandle` do seu escritor; ao pechala, pasa a unha lista, da que saen os que xa remataron (`is_finished`) | Ata a 2.8 soltábase ao arrancar o fío, e ninguén podía agardar por el |
| Só os escritores, e non os lectores | Un lector remata cando se pecha a saída, e un ConPTY que non a pecha nunca deixaría meiga sen saír; o escritor xa asegura o fin |
| O escritor agarda nunha soa chamada a saída, o programa e ata 62 dos programas que tiña a sesión ao pechala; os que se sinalan saen da lista, e cada programa que remata dálle á sesión outros 10 s | 64 obxectos como moito; e así ve cada fin no momento, e non esperta mentres non remata ningún |
| Os programas que pasan de 62 cóntanse só cando pasan 10 s sen que remate ningún | Non caben na mesma espera |
| Sen porto de completado | Un aviso perdido faría parecer bloqueada unha sesión que avanza |
| Co ConPTY de Windows, o escritor pecha a pseudoconsola nun fío propio, e ninguén agarda por ese fío | Antes de Windows 11 24H2, o peche agarda a que remate o ConPTY ([§31](#31-conpty-a-pseudoconsola-de-windows)), e nunha sesión bloqueada o escritor quedaría nel para sempre; e se meiga agardase polo fío do peche, non sairía nunca cun ConPTY que mantén vivo un programa que saíu do *job* |

O código explícase en [Código › meiga-win › `conpty.rs`](codigo/meiga-win.md#cratesmeiga-winsrcconptyrs) e en [Código › meiga › `main.rs`](codigo/meiga.md#cratesmeigasrcmainrs).

## 62. O marco da xanela e a barra de título

**A área cliente e a non cliente.** Unha xanela de Windows ([§22](#22-xanelas-win32-e-o-bucle-de-mensaxes)) ten dúas partes. A área cliente debúxaa o programa. A non cliente debúxaa e atende Windows: o marco, que redimensiona a xanela, e a barra de título, co título, os botóns de minimizar, maximizar e pechar, e o menú da xanela. Un programa que quere a súa propia barra de título, coma o Windows Terminal, Chrome ou o Warp, cambia onde vai a súa área cliente (`WM_NCCALCSIZE`) e dille a Windows que é cada punto da xanela (`WM_NCHITTEST`). Microsoft Learn ten un exemplo enteiro, co marco do DWM estendido na área cliente ([Custom Window Frame Using DWM](https://learn.microsoft.com/en-us/windows/win32/dwm/customframe)). O código que se cita eiquí é o do Windows Terminal v1.25.3131.0, o de Chrome e o de Firefox do 17 de novembro de 2026, e o do Warp do 19.

**As medidas.** En Windows 11, o marco dunha xanela que se pode redimensionar mide en cada lado `SM_CXPADDEDBORDER` máis `SM_CXSIZEFRAME` píxeles ([`GetSystemMetricsForDpi`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getsystemmetricsfordpi)). Windows só debuxa o seu bordo: o resto é invisíbel, pero redimensiona a xanela. Para o alto non hai unha métrica coma a primeira, «there isn't a SM_CYPADDEDBORDER for the Y axis», di o Windows Terminal ([`_GetResizeHandleHeight`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/NonClientIslandWindow.cpp#L605-L610)), que usa `SM_CXPADDEDBORDER` e `SM_CYSIZEFRAME`. Coa barra de título de Windows, a parte non cliente de arriba mide `SM_CYCAPTION` máis o marco: 45 píxeles a 144 DPI. E `SM_CXMINTRACK` e `SM_CYMINTRACK` son o tamaño máis pequeno ao que se pode redimensionar unha xanela co rato. Ás escalas habituais, en píxeles:

| Escala (DPI) | `SM_CYCAPTION` | `SM_CYSIZEFRAME` | `SM_CXPADDEDBORDER` | O marco | `SM_CXMINTRACK` × `SM_CYMINTRACK` |
|---|---|---|---|---|---|
| 100 % (96) | 23 | 4 | 4 | 8 | 136 × 39 |
| 125 % (120) | 29 | 4 | 5 | 9 | 166 × 47 |
| 150 % (144) | 34 | 5 | 6 | 11 | 198 × 56 |
| 175 % (168) | 40 | 5 | 7 | 12 | 232 × 64 |
| 200 % (192) | 45 | 5 | 8 | 13 | 258 × 71 |

`SM_CXSIZEFRAME` mide o mesmo ca `SM_CYSIZEFRAME`.

**`WM_NCCALCSIZE`.** Windows pregúntalle á xanela onde vai a súa área cliente con [`WM_NCCALCSIZE`](https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-nccalcsize) cada vez que hai que calculala: ao crear a xanela, ao cambiar o seu tamaño, e cando un programa lle pide que calcule o marco outra vez, con [`SetWindowPos`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowpos) e `SWP_FRAMECHANGED`. A mensaxe ten dúas formas:

| `wParam` | O `lParam` apunta a | Á volta |
|---|---|---|
| `FALSE` | Un `RECT`, o rectángulo proposto para a xanela | O `RECT` ten a área cliente, en coordenadas da pantalla, e a xanela devolve 0 |
| `TRUE` | Un [`NCCALCSIZE_PARAMS`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-nccalcsize_params), cos rectángulos da xanela nova, da xanela de antes e da área cliente de antes | O primeiro rectángulo ten a área cliente nova, e os outros dous, o que se pode conservar da vella; a xanela devolve 0, que conserva a área cliente vella na esquina superior esquerda da nova, ou unha combinación de `WVR_*` |

Con `TRUE`, unha xanela pode facer de toda ela a área cliente: «When wParam is TRUE, simply returning 0 without processing the NCCALCSIZE_PARAMS rectangles will cause the client area to resize to the size of the window, including the window frame», di Microsoft Learn. Pero entón perde tamén o marco dos lados, e ten que redimensionar ela a xanela nunha marxe propia, coma o Warp. O Windows Terminal e Chrome deixan que `DefWindowProcW` calcule a área cliente co marco de Windows, e despois soben o seu bordo de arriba ao da xanela, que gardaron antes: o marco queda nos lados e abaixo, e arriba non hai barra de título. Os dous fan o mesmo cos rectángulos, pero non coas dúas formas da mensaxe:

- o Windows Terminal só atende a de `TRUE`: `if (!wParam) { return 0; }`, en [`_OnNcCalcSize`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/NonClientIslandWindow.cpp#L615-L727);
- Chrome atende as dúas coa mesma conta, `mode ? &rgrc[0] : (RECT*)l_param`, pero a primeira déixalla a Windows: «Let User32 handle the first nccalcsize for captioned windows so it updates its internal structures (specifically caption-present) Without this Tile & Cascade windows won't work.» ([`OnNCCalcSize`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/ui/views/win/hwnd_message_handler.cc#L2706-L2790)).

Restaurada, ningún dos dous deixa nada arriba, porque «if there is any nonclient area, Windows will draw a full native titlebar outside the client area», di Chrome ([`GetClientAreaInsets`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/frame/browser_desktop_window_tree_host_win.cc#L339-L368)): a banda que redimensiona a xanela desde arriba vai dentro da área cliente, e é a xanela a que lle di a Windows que está alí. No prototipo da subfase 2.9, a primeira `WM_NCCALCSIZE`, a que envía `CreateWindowExW`, chegou con `wParam` 0, e as seguintes, tamén a de `SWP_FRAMECHANGED`, con 1.

**Maximizada.** Unha xanela maximizada é algo máis grande ca a área de traballo do seu monitor: Windows deixa o seu marco fóra del. «When a window is maximized, its size is actually a little bit more than the monitor's work area. The window is positioned and sized in such a way that the resize handles are outside of the monitor and then the window is clipped to the monitor so that the resize handle do not appear because you don't need them (because you can't resize a window when it's maximized unless you restore it).», di o Windows Terminal ([`_OnNcCalcSize`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/NonClientIslandWindow.cpp#L649-L655)). No prototipo, a 144 DPI, a xanela maximizada empezaba en (−11, −11), o grosor do marco. Se a área cliente chega ao bordo de arriba da xanela, os seus primeiros píxeles quedan fóra do monitor: maximizada, o Windows Terminal baixa o bordo de arriba o grosor do marco (`newSize.top += _GetResizeHandleHeight();`), e Chrome tamén, porque «For maximized windows, Windows outdents the window rect from the screen's client rect by |frame_thickness| on each edge, meaning |insets| must contain |frame_thickness| on all sides (including the top) to avoid the client area extending onto adjacent monitors.» ([`GetClientAreaInsets`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/frame/browser_desktop_window_tree_host_win.cc#L339-L368)).

**A barra de tarefas que se oculta.** Unha barra de tarefas que se oculta soa non lle quita nada á área de traballo do monitor, así que unha xanela maximizada tápao enteiro, e a barra de tarefas xa non se mostra ao levar o punteiro ao seu bordo. Maximizados, o Windows Terminal e Chrome deixan libres 2 píxeles nese bordo ([`AutohideTaskbarSize`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/NonClientIslandWindow.cpp#L21) e [`kAutoHideTaskbarThicknessPx`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/ui/views/win/hwnd_message_handler.cc#L236-L237)): «GH#1438 - Attempt to detect if there's an autohide taskbar, and if there is, reduce our size a bit on the side with the taskbar, so the user can still mouse-over the taskbar to reveal it.», di o Windows Terminal ([`_OnNcCalcSize`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/NonClientIslandWindow.cpp#L658-L722)); e Chrome, «Find all auto-hide taskbars along the screen edges and adjust in by the thickness of the auto-hide taskbar on each such edge, so the window isn't treated as a "fullscreen app", which would cause the taskbars to disappear.» ([`OnNCCalcSize`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/ui/views/win/hwnd_message_handler.cc#L2706-L2790)).

Quen sabe da barra de tarefas é o Explorador, e pregúntaselle con [`SHAppBarMessage`](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shappbarmessage), de `shell32.dll`, e unha estrutura `APPBARDATA`:

| Mensaxe | Que di |
|---|---|
| [`ABM_GETSTATE`](https://learn.microsoft.com/en-us/windows/win32/shell/abm-getstate) (4) | Se a barra de tarefas se oculta soa (`ABS_AUTOHIDE`, 1). Desde Windows 7 xa non di se vai sempre enriba (`ABS_ALWAYSONTOP`) |
| [`ABM_GETTASKBARPOS`](https://learn.microsoft.com/en-us/windows/win32/shell/abm-gettaskbarpos) (5) | O rectángulo da barra de tarefas do sistema, e só desa; a área de traballo dáa `GetMonitorInfo` |
| [`ABM_GETAUTOHIDEBAR`](https://learn.microsoft.com/en-us/windows/win32/shell/abm-getautohidebar) (7) | A barra que se oculta nun bordo (`uEdge`) do monitor da barra de tarefas principal, ou NULL |
| [`ABM_GETAUTOHIDEBAREX`](https://learn.microsoft.com/en-us/windows/win32/shell/abm-getautohidebarex) (11) | A barra que se oculta nun bordo do monitor do rectángulo `rc`, ou NULL |

O Windows Terminal pregunta en `WM_NCCALCSIZE`, no fío da xanela: `ABM_GETSTATE` e, só se se oculta, `ABM_GETAUTOHIDEBAREX` en cada bordo do monitor da xanela, o máis próximo, para que «this will still find the right monitor even when we're restoring from minimized» ([`_OnNcCalcSize`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/NonClientIslandWindow.cpp#L661-L663)). Chrome pregunta noutro fío: «We use the SHAppBarMessage API to get the taskbar autohide state. This API spins a modal loop which could cause callers to be reentered. To avoid that we retrieve the taskbar state in a worker thread.» ([`GetAppbarAutohideEdges`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/chrome_views_delegate_win.cc#L159-L185)). E sen `ABM_GETAUTOHIDEBAREX`, porque «it appears to not work at least some of the time (erroneously returning NULL)» ([`MonitorHasAutohideTaskbarForEdge`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/chrome_views_delegate_win.cc#L22-L93)): pregunta con `ABM_GETAUTOHIDEBAR` e, se non atopa nada, con `ABM_GETSTATE` e `ABM_GETTASKBARPOS`; e despois mira se a barra que atopou está no monitor da xanela.

**O monitor.** Windows envía `WM_NCCALCSIZE` antes de mover a xanela: o primeiro rectángulo da mensaxe é «the proposed new window coordinates», e o segundo, o que a xanela aínda ten ([`NCCALCSIZE_PARAMS`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-nccalcsize_params)). O monitor da xanela é, logo, o de onde está, non o de onde vai. Cando se restaura desde a barra de tarefas unha xanela minimizada, «WM_NCCALCSIZE is sent before the window coordinates are restored to their previous values, so our (left,top) would probably be (-32000,-32000) like all minimized windows», di Chrome, e daquela pide o monitor do rectángulo da mensaxe ([`OnNCCalcSize`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/ui/views/win/hwnd_message_handler.cc#L2730-L2747)): `MonitorFromWindow` non atopa ningún, aínda que a súa documentación di que, cunha xanela minimizada, usa o rectángulo de antes de minimizala ([`MonitorFromWindow`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-monitorfromwindow)). O monitor máis próximo a ese punto, o que colle o Windows Terminal, é o bo cun só monitor, pero pode ser outro se hai un á esquerda do principal. E cando Win+Maiús+frecha leva a xanela maximizada a outro monitor, a xanela aínda está no que deixa.

meiga pregunta coma o Windows Terminal, só coa xanela maximizada, pero, desde a revisión da subfase 2.9, no monitor da área cliente que vai ter a xanela ([`MonitorFromRect`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-monitorfromrect)), que vale nos dous casos. Carga `shell32.dll` coma `conpty.dll` ([§32](#32-procesos-tubaxes-e-eventos)), con [`LoadLibraryExW`](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw) e `GetProcAddress`, pero só do cartafol do sistema (`LOAD_LIBRARY_SEARCH_SYSTEM32`), a primeira vez que se maximiza unha xanela, e non a solta. `APPBARDATA` está na *feature* `Win32_UI_Shell` de `windows-sys`, que meiga non usa: defínea no seu código, cos 48 bytes que mide en x64, que se comproban ao compilar. Na máquina da subfase, a barra de tarefas non se oculta: os 2 píxeles comprobáronse unha vez, coa barra de tarefas oculta un momento no bordo de abaixo dun só monitor. Con dous monitores non se comprobou nada.

**`WM_NCHITTEST`.** Cada vez que o punteiro se move, que se preme ou se solta un botón, ou que un programa chama a `WindowFromPoint`, Windows pregúntalle á xanela que está debaixo do punteiro, ou á que ten o rato capturado, que é ese punto, con [`WM_NCHITTEST`](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-nchittest). O punto vai no `lParam`, en coordenadas da pantalla e con signo, e a resposta é un destes valores, entre outros:

| Resposta | Valor | O punto está | O que fai Windows |
|---|---|---|---|
| `HTCLIENT` | 1 | Na área cliente | Envía as mensaxes do rato de sempre ([§44](#44-o-rato-en-windows)) |
| `HTCAPTION` | 2 | Na barra de título | Arrastra a xanela, e co dobre clic maximízaa ou restáuraa |
| `HTMINBUTTON`, `HTMAXBUTTON` e `HTCLOSE` | 8, 9 e 20 | Nos botóns da xanela | Preme o botón, e ao soltalo minimiza, maximiza ou pecha; sobre o de maximizar, Windows 11 mostra os *snap layouts* |
| `HTLEFT`, `HTRIGHT`, `HTTOP` e `HTBOTTOM` | 10, 11, 12 e 15 | Nun bordo | Redimensiona a xanela por ese lado |
| `HTTOPLEFT`, `HTTOPRIGHT`, `HTBOTTOMLEFT` e `HTBOTTOMRIGHT` | 13, 14, 16 e 17 | Nunha esquina | Redimensiona a xanela en diagonal |
| `HTNOWHERE` | 0 | En ningunha parte da xanela | Nada |

`HTTRANSPARENT` (−1) e `HTERROR` (−2) son negativos: a resposta é un `LRESULT`, con signo.

Fóra da área cliente, as mensaxes do rato levan `NC` no nome: [`WM_NCMOUSEMOVE`](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-ncmousemove), `WM_NCLBUTTONDOWN`, `WM_NCLBUTTONUP`, `WM_NCRBUTTONUP`…, co punto en coordenadas da pantalla e a resposta de `WM_NCHITTEST` no `wParam`. `DefWindowProcW` fai con elas o que fai esa parte, coma arrastrar ou redimensionar a xanela, nun bucle de mensaxes de seu ([§26](#26-temporizadores-e-a-espera-do-fío-da-interface)). O dobre clic chega coma [`WM_NCLBUTTONDBLCLK`](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-nclbuttondblclk), tamén sen `CS_DBLCLKS`: «A window need not have the CS_DBLCLKS style to receive WM_NCLBUTTONDBLCLK messages». E o punteiro: [`WM_SETCURSOR`](https://learn.microsoft.com/en-us/windows/win32/menurc/wm-setcursor) leva a resposta de `WM_NCHITTEST` na metade baixa do `lParam`, e `DefWindowProcW` pon o de cada parte, coma as frechas dobres nos bordos.

O Windows Terminal pregúntalle antes a `DefWindowProcW`: «This will handle the left, right and bottom parts of the frame because we didn't change them.» ([`_OnNcHitTest`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/NonClientIslandWindow.cpp#L737-L788)). O que este di que é área cliente é para el a banda (`HTTOP`), se a xanela non está maximizada, ou a barra de título (`HTCAPTION`), e nunca unha esquina. No prototipo, co marco de Windows, `WM_NCHITTEST` deu `HTTOPLEFT` nos 19 primeiros píxeles do bordo de arriba, a 96 e a 144 DPI, e ningunha métrica mide 19; co marco propio, `DefWindowProcW` só o dá no marco da esquerda.

**O rato fóra da área cliente.** `TrackMouseEvent` con `TME_LEAVE` avisa cando o punteiro sae da área cliente ([§51](#51-o-punteiro-sae-da-xanela-trackmouseevent)); con `TME_NONCLIENT`, cando sae da non cliente, con [`WM_NCMOUSELEAVE`](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-ncmouseleave): «The same meaning as WM_MOUSELEAVE except this is for the nonclient area» ([`TrackMouseEvent`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-trackmouseevent)). Cada aviso remata todo o seguimento, e o seguinte hai que pedilo co punteiro na parte que se segue: se está noutra, o aviso chega no momento. O Windows Terminal pide os dous para os seus botóns, porque «TME_NONCLIENT is absolutely critical here. In my experimentation, we'd get WM_MOUSELEAVE messages after just a HOVER_DEFAULT timeout even though we're not requesting TME_HOVER, which kinda ruined the whole point of this.»; e non lle pasa a Windows as mensaxes do rato sobre eles: «NB: *Shouldn't be forwarding these* when they're not over the caption because they can inadvertently take action using the system's default metrics instead of our own.» ([`NonClientIslandWindow.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/NonClientIslandWindow.cpp#L208-L239)). No prototipo, `WM_NCMOUSELEAVE` só chegou pedíndoo con `TME_NONCLIENT`; e cando o punteiro pasaba da área cliente a un botón, o `WM_MOUSELEAVE` que publica Windows chegaba antes ca o `WM_NCMOUSEMOVE` do botón: nese intre, a xanela aínda non sabe onde está o punteiro.

**O menú da xanela.** Windows abre o menú da xanela co botón dereito na súa barra de título e con Alt+Espazo: *Restore*, *Move*, *Size*, *Minimize*, *Maximize* e *Close*, na lingua de Windows. Cada elemento é unha orde que chega á xanela con [`WM_SYSCOMMAND`](https://learn.microsoft.com/en-us/windows/win32/menurc/wm-syscommand), e os botóns da barra de título envían as mesmas: `SC_SIZE` (0xF000), `SC_MOVE` (0xF010), `SC_MINIMIZE` (0xF020), `SC_MAXIMIZE` (0xF030), `SC_CLOSE` (0xF060) e `SC_RESTORE` (0xF120); e Alt+Espazo, `SC_KEYMENU` (0xF100), co carácter da tecla no `lParam`, o espazo: «If the wParam is SC_KEYMENU, lParam contains the character code of the key that is used with the ALT key to display the popup menu.» Os catro bits baixos do `wParam` son de Windows, así que a orde é `wParam & 0xFFF0`, e `DefWindowProcW` fai as predefinidas.

[`GetSystemMenu`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getsystemmenu) dá o menú dunha xanela: con `FALSE`, unha copia que se pode cambiar; con `TRUE`, Windows volta poñelo coma por defecto, destrúe a copia e devolve NULL. «The system automatically grays items on the standard window menu, depending on the situation», e un programa pode facelo el ao recibir [`WM_INITMENU`](https://learn.microsoft.com/en-us/windows/win32/menurc/wm-initmenu), antes de que se mostre o menú. Pero o botón dereito nunha barra de título propia non o abre: «The `DefWindowProc` function doesn't open the system menu for some reason so we have to do it ourselves.», di o Windows Terminal ([`NonClientIslandWindow.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/NonClientIslandWindow.cpp#L980-L987)), e no prototipo tampouco chegou `WM_CONTEXTMENU`. Alt+Espazo si o abre, pero debaixo de onde estaría a barra de título de Windows, enriba da propia; e, despois de pechalo con Esc, o fío da xanela segue no modo menú de Windows, coma coa barra de Windows desde a 1.7: [`GetGUIThreadInfo`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getguithreadinfo) dío, con `GUI_INMENUMODE` en [`GUITHREADINFO`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-guithreadinfo), e a tecla seguinte non lle chega ao programa. No Windows Terminal, Alt+Espazo é o atallo dunha acción súa, [`openSystemMenu`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/defaults.json#L537), que se pode cambiar coma os outros ([`defaults.json`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/defaults.json#L733)), e abre o mesmo menú sen coordenadas ([`_OpenSystemMenu`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/AppHost.cpp#L1085-L1089)): `OpenSystemMenu` ponlle entón a esquina de arriba á esquerda da xanela (`GetWindowRect`).

| Menú | Elementos activos | En negra |
|---|---|---|
| O de Windows, con Alt+Espazo | Os que se poden usar | *Close* |
| O do Windows Terminal ([`OpenSystemMenu`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/IslandWindow.cpp#L1741-L1788)) | *Restore*, maximizada; *Move*, *Size* e *Maximize*, restaurada; *Minimize* e *Close*, sempre | Ningún: `SetMenuDefaultItem(systemMenu, UINT_MAX, FALSE)` |
| O de Chrome ([`OnInitMenu`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/ui/views/win/hwnd_message_handler.cc#L2427-L2450)) | *Restore*, minimizada ou maximizada; *Move* e *Size*, restaurada; *Maximize*, se non está maximizada nin a pantalla completa; *Minimize*, se non está minimizada | *Restore*, maximizada, e se non, *Maximize* |

O Windows Terminal ábreo con [`TrackPopupMenu`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-trackpopupmenu), que corre un bucle de mensaxes de seu ata que se pecha ([§56](#56-os-menús-windows-winui-e-chrome)) e, con `TPM_RETURNCMD`, devolve a orde escollida, ou 0, en vez de enviala; despois publica o seu `WM_SYSCOMMAND`.

**O tamaño mínimo.** Antes de cambiar o tamaño ou a posición dunha xanela, Windows pregúntalle os seus límites con [`WM_GETMINMAXINFO`](https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-getminmaxinfo), nun [`MINMAXINFO`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-minmaxinfo) que ela cambia. `ptMinTrackSize`, o tamaño máis pequeno ao redimensionala, trae `SM_CXMINTRACK` × `SM_CYMINTRACK`, e é o da xanela enteira, co marco. Para os *snap layouts*, Microsoft Learn pide que a xanela admita un ancho mínimo de como moito 500 píxeles efectivos, e mellor de 330 ou menos ([Snap layouts](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-snap-layout-menu)). O Windows Terminal pon un ancho mínimo de 460, «This minimum width allows for width the tabs fit» ([`IslandWindow.h`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/IslandWindow.h#L157-L163)), e ningún alto ([`_OnGetMinMaxInfo`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/IslandWindow.cpp#L443-L475)); Firefox, 500 ([`browser-shared.css`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/themes/shared/browser-shared.css#L46-L50)); e o Warp, 480 × 192 ([`windowing/mod.rs`](https://github.com/warpdotdev/warp/blob/0356d03ba7b921b84b7fb6a06340c996c68d429a/crates/warpui/src/windowing/mod.rs#L8-L20)).

**O DWM.** O DWM compón as xanelas e debuxa o seu bordo ([§25](#25-pintar-nunha-xanela-wm_paint-e-dwm)). O Windows Terminal estende o marco do DWM na área cliente ([`DwmExtendFrameIntoClientArea`](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmextendframeintoclientarea)), cunha barra de título baleira: «This is LOAD-BEARING. By having the titlebar a totally empty rect, DWM will know that we don't have the traditional titlebar, and will use NCHITTEST to determine where to place the Snap Flyout. The drag rect will handle that.» ([`NonClientIslandWindow.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/NonClientIslandWindow.cpp#L925-L943)). Chrome debuxa a súa barra de título, e fai opaca a superficie da xanela: «…but this requires that we leave part of the client surface transparent. If we draw this ourselves, we can make the client surface fully opaque and avoid the power consumption needed for DWM to blend the window contents.» ([`browser_frame_view_win.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/frame/browser_frame_view_win.cc#L613-L639)). No prototipo, por Escritorio remoto, os *snap layouts* aparecían tamén sen estender o marco. Sen estendelo, o DWM debuxaba o seu bordo enriba das dúas primeiras filas da área cliente, e cambiábao ao perder e coller o foco; estendelo cun fondo transparente aclaraba a barra, e cun opaco quedaba igual. As esquinas eran cadradas, tamén pedíndolle ao DWM que as redondease (`DWMWA_WINDOW_CORNER_PREFERENCE`, en [`DWMWINDOWATTRIBUTE`](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute)); e o modo escuro, `DWMWA_USE_IMMERSIVE_DARK_MODE`, sen a barra de título de Windows só escurece o bordo.

**O foco.** Cando a xanela se activa ou se desactiva, Windows envíalle [`WM_NCACTIVATE`](https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-ncactivate), para que a súa área non cliente o mostre. O Windows Terminal cambia con ela a súa barra ([`NonClientIslandWindow.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/NonClientIslandWindow.cpp#L961-L966)). Microsoft Learn: sen o foco, o contido da barra de título vese apagado ([Title bar](https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design)). E o título da xanela, que xa non se ve dentro dela, segue na barra de tarefas e en Alt+Tab ([§39](#39-o-foco-e-o-título-da-xanela)).

**As barras de título propias:**

| Programa | O marco | Os botóns da xanela | Para arrastrar | O menú da xanela | O ancho mínimo |
|---|---|---|---|---|---|
| Windows Terminal | O de Windows nos lados e abaixo; arriba, restaurada, unha banda do grosor do marco | Seus, de 46 × 40, e maximizada, 32 ([`MinMaxCloseControl.xaml`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/MinMaxCloseControl.xaml#L148-L161) e [`MinMaxCloseControl.xaml`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/MinMaxCloseControl.xaml#L272-L276)), cos glifos da fonte de símbolos de Windows ([`MinMaxCloseControl.xaml`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/MinMaxCloseControl.xaml#L138-L141)) | Polo menos 45 libres despois das tabs ([`TitlebarControl.xaml`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TitlebarControl.xaml#L37-L40)) | O de Windows, que abre el; ningún en negra | 460 |
| Chrome | O de Windows nos lados e abaixo; arriba, restaurada, unha banda propia, coas esquinas de 16 ([`browser_frame_view_win.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/frame/browser_frame_view_win.cc#L291-L293)) | Seus, de 45 × 29 DIP restaurada ([`window_frame_util.h`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/frame/window_frame_util.h#L18-L20)) | Polo menos 42 DIP, «even if the tabstrip is full» ([`horizontal_tab_strip_region_view.cc`](https://github.com/chromium/chromium/blob/4f989bd74874c202e62536b0b8ae0535de99a1a2/chrome/browser/ui/views/frame/horizontal_tab_strip_region_view.cc#L104-L110)) | O de Windows, con *Restore* ou *Maximize* en negra | Non se mirou |
| Firefox | Non se mirou | Os tres, 138 ([`browser-shared.css`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/themes/shared/browser-shared.css#L46-L50)) | 40 despois das tabs, salvo nunha xanela de 500 ou menos, e restaurada, outros 40 antes delas ([`browser-shared.css`](https://github.com/mozilla-firefox/firefox/blob/889724fd195b636bc6685a867c2bc1d34573293e/browser/themes/shared/browser-shared.css#L428-L460)) | Non se mirou | 500 |
| Warp | Sen o de Windows ([`app.rs`](https://github.com/warpdotdev/warp/blob/0356d03ba7b921b84b7fb6a06340c996c68d429a/crates/warpui_core/src/core/app.rs#L2516-L2528)): redimensiona nunha marxe propia de 4 dentro dos bordos, salvo maximizada ([`window.rs`](https://github.com/warpdotdev/warp/blob/0356d03ba7b921b84b7fb6a06340c996c68d429a/crates/warpui/src/windowing/winit/window.rs#L51-L54)) | No seu código non hai `HTMAXBUTTON` | Unha franxa invisíbel de 35 arriba ([`window.rs`](https://github.com/warpdotdev/warp/blob/0356d03ba7b921b84b7fb6a06340c996c68d429a/crates/warpui/src/windowing/winit/window.rs#L700-L714)), que move a xanela, e cun dobre clic a maximiza e a restaura el mesmo ([`event_loop/mod.rs`](https://github.com/warpdotdev/warp/blob/0356d03ba7b921b84b7fb6a06340c996c68d429a/crates/warpui/src/windowing/winit/event_loop/mod.rs#L1642-L1669)) | No seu código non hai un | 480 × 192 |

**En meiga** ([ADR 0027](adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md)):

| Regra | De onde vén |
|---|---|
| A barra de tabs é a barra de título: en `WM_NCCALCSIZE`, con calquera `wParam`, meiga garda o bordo de arriba, deixa que `DefWindowProcW` calcule a área cliente e volta poñelo; o marco de Windows queda nos lados e abaixo | O Windows Terminal e Chrome; con calquera `wParam`, Chrome |
| A xanela créase co marco de Windows, que responde a primeira `WM_NCCALCSIZE`, e pasa ao propio cunha marca nos bytes extra da xanela e `SWP_FRAMECHANGED`; sen ela, coma nos modos `--bench`, queda co de Windows | Chrome, que lle deixa a Windows a primeira |
| Restaurada, unha banda do grosor do marco, por riba das tabs, redimensiona a xanela (`HTTOP`), e en diagonal nos seus 19 primeiros píxeles desde o bordo esquerdo da xanela (`HTTOPLEFT`) | O Windows Terminal; a esquina, o marco de Windows |
| Maximizada, sen banda: a área cliente empeza o grosor do marco máis abaixo, no bordo do monitor | O Windows Terminal e Chrome |
| Maximizada, 2 píxeles libres en cada bordo cunha barra de tarefas que se oculta, preguntando no fío da xanela con `ABM_GETSTATE` e `ABM_GETAUTOHIDEBAREX`, no monitor da área cliente que vai ter a xanela (`MonitorFromRect`) | O Windows Terminal; o monitor, Chrome, que o pide co rectángulo de `WM_NCCALCSIZE` cando se restaura a xanela desde minimizada, e a revisión da subfase |
| `shell32.dll`, só a primeira vez que se maximiza unha xanela, e só do cartafol do sistema | Propio: as xanelas que nunca se maximizan non a cargan |
| `WM_NCHITTEST`, en `meiga-win`, sen chamar ao programa: primeiro `DefWindowProcW`, e só onde este di `HTCLIENT`, a barra que deu o programa despois do último evento | O Windows Terminal, que pregunta antes a Windows |
| Os botóns da xanela, de 46 píxeles de ancho a escala 100 %, debuxados por meiga: `HTMINBUTTON`, `HTMAXBUTTON` e `HTCLOSE`, para os *snap layouts*, pero as súas mensaxes do rato van á barra, que actúa ao soltar | O Windows Terminal |
| `TME_NONCLIENT` co punteiro nun botón; e un aviso de saída co punteiro aínda na xanela non é unha saída | O Windows Terminal, e o prototipo |
| As partes libres da barra, `HTCAPTION`, salvo cun menú de meiga aberto; despois do ▾, sempre polo menos 45 píxeles para arrastrar | O Windows Terminal |
| O botón dereito nelas abre, ao soltalo e no punteiro, o menú da xanela, o de Windows, cos elementos activos e *Close* en negra coma no que abre Windows | O Windows Terminal, que o abre el; *Close*, o menú que abre Windows |
| Alt+Espazo segue indo a Windows, que lle pide o menú á xanela (`SC_KEYMENU`, co espazo); meiga ábreo debaixo da barra, desde o lado esquerdo da xanela, sen nada resaltado, e só lle deixa a Windows abrilo sen a barra propia ou coa xanela minimizada | O Windows Terminal, que o abre el, na esquina e sen nada resaltado, mentres o de Windows resalta o primeiro elemento; e o prototipo, no que o de Windows quedaba enriba da barra e deixaba o fío no modo menú |
| A área cliente, polo menos 395 píxeles de ancho a escala 100 %, e o alto da barra: a xanela, 411 × 48 | Propio: o que necesita a barra, menos ca o máximo de Microsoft Learn |
| Sen o DWM: nin o marco estendido nin `dwmapi.dll`, e a superficie, opaca | Chrome |
| Sen o foco (`WM_KILLFOCUS`), só se apagan os glifos dos botóns da xanela, á metade de camiño entre o texto e o fondo da barra; `WM_NCACTIVATE` queda para `DefWindowProcW` | Microsoft Learn, que apaga o contido da barra |

Sen fíos, temporizadores nin *polling* novos: `WM_NCHITTEST` respóndese sen chamar ao programa, e `shell32.dll` só se carga a primeira vez que se maximiza a xanela. O punteiro sobre os botóns da xanela só debuxa eses botóns, e o foco, os tres e o cursor do terminal.

O código explícase en [Código › meiga-win › `window.rs`](codigo/meiga-win.md#cratesmeiga-winsrcwindowrs), en [Código › meiga-core › `ui/titlebar.rs`](codigo/meiga-core.md#cratesmeiga-coresrcuititlebarrs) e [› `ui/tabbar.rs`](codigo/meiga-core.md#cratesmeiga-coresrcuitabbarrs), e en [Código › meiga › `tabbar.rs`](codigo/meiga.md#cratesmeigasrctabbarrs) e [› `tabs.rs`](codigo/meiga.md#cratesmeigasrctabsrs).

## 63. Crear os procesos fóra do fío da interface

**O que leva crear un proceso.** `CreateProcessW` ([§32](#32-procesos-tubaxes-e-eventos)) non volta ata que Windows creou o proceso e o seu primeiro fío, aínda que o programa empece a correr despois; e `CreatePseudoConsole` ([§31](#31-conpty-a-pseudoconsola-de-windows)) crea outro proceso, o do anfitrión. Cada un leva normalmente uns milisegundos. Pero Windows deixa que os controladores apunten unha función á que chama cada vez que se crea un proceso ([`PsSetCreateProcessNotifyRoutineEx`](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/nf-ntddk-pssetcreateprocessnotifyroutineex)), coma os dos antivirus, e esa función corre «in the context of the thread that created the new process»: mentres non remata, `CreateProcessW` agarda. Na porta 2.10, unha sonda viu que crear un proceso se atrancaba ás veces, case sempre o mesmo tempo, tamén sen o ConPTY ([Subfases › 2.10](subfases/2.10-porta.md)): seguramente unha desas funcións, sen comprobar.

**Por que importa o fío.** O fío que crea o proceso agarda. Se é o da interface, a xanela non debuxa nin atende o rato e o teclado mentres tanto, e o que se escribe agarda na cola das mensaxes ([§22](#22-xanelas-win32-e-o-bucle-de-mensaxes)).

| Programa | Onde crea os procesos | Que fai mentres tanto |
|---|---|---|
| O Windows Terminal v1.25.3131.0 | No fío da interface: [`ConptyConnection::Start`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalConnection/ConptyConnection.cpp#L400-L512) crea a pseudoconsola e o programa cando o control da tab xa ten tamaño | A interface agarda. Antes de conectar, a conexión garda o tamaño que recibe e descarta a entrada |
| Chromium | Nun fío dedicado a lanzar procesos ([`GetProcessLauncherTaskRunner`](https://github.com/chromium/chromium/blob/e0736bcb2fad0b3b201465ce341b763086604ce8/content/browser/child_process_launcher_helper.cc#L565-L588)), coa prioridade *USER_BLOCKING*; o peche do navegador agarda polos lanzamentos que están en marcha (*BLOCK_SHUTDOWN*) | Quen o pediu segue, e recibe o resultado despois; se xa non o quere, Chromium remata o proceso |
| meiga, desde o mantemento M3 | No fío escritor de cada sesión | A xanela mostra a tab no momento; a entrada e o tamaño agardan na sesión |

**Calcular un valor unha vez.** [`std::sync::OnceLock`](https://doc.rust-lang.org/std/sync/struct.OnceLock.html) garda un valor que se calcula a primeira vez que alguén o pide (`get_or_init`): se varios fíos o piden á vez, só un o calcula, e os outros agardan por el e reciben o mesmo.

**O nome dun fío.** [`SetThreadDescription`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setthreaddescription) ponlle nome a un fío, desde el mesmo ou desde outro, e `GetThreadDescription` léo: veno os depuradores, os perfís de Windows e as ferramentas que buscan un fío polo seu nome. [`std::thread::Builder::name`](https://doc.rust-lang.org/std/thread/struct.Builder.html#method.name) dálle o nome dentro do propio fío, cando arranca ([§32](#32-procesos-tubaxes-e-eventos)): un nome que outro fío lle dese antes desaparece.

**Pechar mentres o programa se conecta.** Un programa de consola non se conecta á súa consola no momento no que Windows o crea, senón un intre despois, ao arrancar, unhas decenas de milisegundos, antes de executar código seu. E o ConPTY non empeza a falar co terminal ata que se lle conecta o primeiro programa: mentres atende a súa conexión, antes de responderlle, escribe `ESC [ c`, `ESC [ ? 1004 h` e `ESC [ ? 9001 h` ([`ConsoleHandleConnectionRequest`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/server/IoDispatchers.cpp#L405-L544) e [`VtIo::StartIfNeeded`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/host/VtIo.cpp#L154-L243)), e despois respóndelle sen agardar a que o terminal o lea. Pechar a pseudoconsola, ou romper a tubaxe da entrada, envíalles `CTRL_CLOSE_EVENT` aos programas da consola, só unha vez ([`VtIo::SendCloseEvent`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/host/VtIo.cpp#L300-L322)); e un programa que aínda se está a conectar non reacciona a el, coma di un comentario do propio `StartIfNeeded`, tamén despois desa secuencia. Un terminal que crea o programa fóra do fío da interface pinta antes, e pode pechar a tab nese intre: o programa seguiría nunha consola que ninguén le. Coa máquina ocupada, ese intre é máis longo: agardar a secuencia para pechar non abonda.

**En meiga** ([ADR 0028](adr/0028-as-sesions-fora-do-fio-da-xanela.md)):

| Regra | Por que |
|---|---|
| O fío que abre a sesión só fai o que non agarda por outros procesos: as comprobacións, os eventos, o *job*, as tubaxes e os dous fíos | A xanela nunca agarda por Windows ao abrir, duplicar ou reiniciar unha tab, nin ao arrancar |
| O escritor crea a pseudoconsola, coa última grella que recibiu a sesión, e o programa nela, e despois envía a entrada coma sempre | Sen fíos novos; e a pseudoconsola créase e péchase no mesmo fío |
| O que se escribe mentres tanto gárdao a sesión, e o tamaño tamén | Ata o M3 agardaba na cola da xanela: non se perde nada |
| Se non pode crealos, o escritor apunta por que, e o lector dío cando se pecha a saída (`Output::failed`) | Os métodos do `Output` corren no lector, un detrás doutro, e o fallo vai despois do que xa escribise o ConPTY |
| O ConPTY que está ao lado do executábel cárgao unha vez o primeiro escritor que o precisa, nun `OnceLock` | A carga ía no fío da xanela antes do primeiro fotograma, e mirar os arquivos en cada tab non serve de nada |
| O escritor dálles aos dous fíos o número do programa en canto o crea, baixo o *lock* da sesión; e o lector póñeo el mesmo ao arrancar, se xa o hai | A biblioteca estándar pon o nome dun fío cando arranca, e borraría o que lle dese antes o escritor; e as comprobacións atopan o lector dunha tab por ese número |
| Ao pechar a sesión apúntase se o lector xa viu `ESC [ ? 9001 h` nos primeiros 1024 bytes da saída. Se non, o escritor agarda a que o programa se conecte, ou remate, ou remate o ConPTY, como moito 1 s, sen pechar a pseudoconsola nin soltar a tubaxe da entrada; e se se conecta, remata os programas do *job* e despois pecha a pseudoconsola, xa sen eles | O ConPTY perde un peche que chega mentres se lle conecta o primeiro programa, tamén xusto despois da secuencia, e a sesión bloquearíase ata que o escritor a rematase, 10 s despois; normalmente, o programa aínda non executou nada seu, e rematalo non perde nada, pero se o lector ve tarde a secuencia, o programa pode ter empezado, e remata igual. Case sempre o programa conectouse moito antes, e pechar é coma sempre. Un programa que non se conecta, coma un con xanela propia, recibe o peche ao segundo, e segue |

O código explícase en [Código › meiga-win › `conpty.rs`](codigo/meiga-win.md#cratesmeiga-winsrcconptyrs) e en [Código › meiga › `session.rs`](codigo/meiga.md#cratesmeigasrcsessionrs).

## 64. A cobertura e os mutantes

**A cobertura** di que partes do código executan as probas: as liñas, as funcións e as rexións, cada anaco que corre de seguido, coma unha rama dun `if`. Non di se as probas comproban o que fai ese código, só que o executaron: unha liña que corre nunha proba sen ningunha comprobación sobre ela conta coma cuberta.

**A cobertura de Rust.** Con `-C instrument-coverage`, o compilador mete un contador en cada rexión e garda no executábel o mapa das rexións no código ([*Instrumentation-based Code Coverage*](https://doc.rust-lang.org/rustc/instrument-coverage.html)). Cando o programa remata, escribe os contadores nun arquivo `.profraw`, onde di a variábel `LLVM_PROFILE_FILE` (`%p` é o número do proceso, e `%m`, a sinatura do executábel). Un proceso que se remata desde fóra, con `TerminateProcess`, non o escribe. As ferramentas de LLVM, `llvm-profdata` e `llvm-cov`, do compoñente `llvm-tools` de rustup, xuntan os arquivos e fan o informe.

**[`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov)** (0.9.1, Apache-2.0 ou MIT) fai todo isto con Cargo: compila o *workspace* coa instrumentación nun cartafol propio, corre as probas e fai o informe, en texto, HTML, `lcov` ou JSON.

- Desde a 0.7, só instrumenta os *crates* do *workspace*, cun envoltorio de `rustc` (`RUSTC_WRAPPER`), e non con `RUSTFLAGS` ([#471](https://github.com/taiki-e/cargo-llvm-cov/pull/471)): os *flags* de `.cargo/config.toml`, coma `+crt-static`, seguen valendo.
- `show-env` dá as variábeis para compilar e correr outros programas coa instrumentación, coma `meiga.exe` nas comprobacións con xanela, e `report` fai despois o informe con todos os `.profraw`. Con `CARGO_TARGET_DIR`, todo vai a outro cartafol.

**Os mutantes.** Unha proba de mutación cambia o código a propósito, un pouco de cada vez, e mira se algunha proba falla. Se ningunha falla, o cambio, o **mutante**, sobrevive: as probas non distinguen ese erro do código bo. **[`cargo-mutants`](https://mutants.rs/)** (27.1.0, MIT) xéraos: cambia o corpo dunha función polo valor por defecto do que devolve (`()`, `Ok(())`, `None`, `Default::default()`…), cambia operadores (`==` por `!=`, `&&` por `||`…) e borra `!`; e compila e proba cada un nunha copia do código. Cada mutante dá *caught*, se algunha proba falla; *missed*, se ningunha falla; *unviable*, se non compila; ou *timeout*, se as probas non rematan ([*Using the results*](https://mutants.rs/using-results.html)). Con `--in-diff`, só cambia as liñas dun *diff*. Desde a 1.2, meiga proba tamén as súas comprobacións con xanela con copias estragadas a man, que cada comprobación ten que fallar no seu paso.

**En meiga**, desde o mantemento M3:

| Regra | Por que |
|---|---|
| Cada subfase leva probas de todo o que engade ou cambia, tamén dos casos raros e dos erros; e cada erro que se atopa, unha proba que falla sen o arranxo | Que as probas collan os erros antes ca ninguén |
| A cobertura das liñas que cambian mídese coas probas e coas comprobacións con xanela, cunha compilación instrumentada en *release* | Moito do programa só corre cunha xanela, e as comprobacións necesitan o subsistema gráfico, que só ten a compilación *release* |
| `cargo mutants --in-diff` co *diff* de cada subfase, e copias estragadas a man para o que só ven as comprobacións | Que as probas distingan os erros, e non só que executen o código |
| Na CI, un job non obrigatorio, *Coverage (Windows)*, corre as probas coa cobertura e garda o informe | Ver a cobertura de cada PR sen compilar nada; as comprobacións con xanela necesitarían outra compilación, e quedan para a medición en local |

O job explícase en [Código › GitHub](codigo/github.md#job-coverage).

## 65. Os títulos da tab

**As secuencias.** OSC 0 cambia o título da xanela e o da icona; OSC 2, só o da xanela; OSC 1, só o da icona; e OSC 21 (*DECSWT*, do VT520), o da xanela. `CSI 22 ; n t` garda o título nunha pila do terminal, e `CSI 23 ; n t` volta dar o último gardado (*XTWINOPS*): con `n` 0, os dous; 1, o da icona; e 2, o da xanela ([*Xterm Control Sequences*](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html)). Así, un programa que cambia o título pode voltar deixar o que había ao saír, sen ter que lelo: vim, por exemplo, garda o título da xanela e o da icona ao entrar, `CSI 22 ; 2 t` e `CSI 22 ; 1 t`, e vóltaos dar ao saír ([`term.c`](https://github.com/vim/vim/blob/v9.2.1411/src/term.c#L543-L546)).

**O reinicio, `ESC c`** (*RIS*), deixa o terminal coma ao arrancar: a pantalla, o historial, os modos e as cores. O título non é da pantalla, senón da xanela, e os terminais mantéñeno, polo seu código:

| Terminal | Título despois de `ESC c` | Títulos gardados | Gardados despois de `ESC c` | Títulos longos |
|---|---|---|---|---|
| Windows Terminal 1.25 | Mantense ([`HardReset`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/adapter/adaptDispatch.cpp#L3029-L3122)) | Non ten: `CSI 22 t` e `CSI 23 t` non fan nada ([`WindowManipulation`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/adapter/adaptDispatch.cpp#L3469-L3513)) | — | Máis de 1000 caracteres UTF-16: ignórase, «coma en xterm» ([`SetWindowTitle`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/adapter/adaptDispatch.cpp#L2613-L2622)) |
| xterm 412 | Mantense | 10, nun anel que sobrescribe o máis vello ([`xtermPushTitle`](https://github.com/ThomasDickey/xterm-snapshots/blob/xterm-412/misc.c#L7972-L8033)) | Mantéñense: só se borran ao pechar a xanela ([`VTDestroy`](https://github.com/ThomasDickey/xterm-snapshots/blob/xterm-412/charproc.c#L12126-L12148)) | Máis de 1000 bytes: ignórase ([`misc.c`](https://github.com/ThomasDickey/xterm-snapshots/blob/xterm-412/misc.c#L6141-L6145)) |
| Kitty 0.51.1 | Mantense | 10; ao pasar, vaise o máis vello ([`window.py`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/kitty/window.py#L876)) | Mantéñense ([`on_reset`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/kitty/window.py#L1804-L1812)) | — |
| Alacritty 0.17 | A xanela mantéño, pero o modelo de `alacritty_terminal` baléirao, sen avisar ([`reset_state`](https://github.com/alacritty/alacritty/blob/v0.17.0/alacritty_terminal/src/term/mod.rs#L1833-L1858)) | 4096 | Baléiranse | Sen límite |
| WezTerm, xterm.js e VS Code | Mantense | Non, ou opcional | — | — |

No Windows Terminal, OSC 1 e OSC 21 cambian o título coma OSC 0 e OSC 2 ([`ActionOscDispatch`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/parser/OutputStateMachineEngine.cpp#L763-L774)), e un título baleiro mostra o de partida, o `tabTitle` ou o nome do perfil.

**O que fai `vte`.** Pásalle ao terminal o título de OSC 0 e OSC 2 sen os espazos dos extremos, xuntando con `;` as partes do texto, tamén se queda baleiro; OSC 1 e OSC 21 non os pasa ([`ansi.rs`](https://github.com/alacritty/vte/blob/v0.15.0/src/ansi.rs#L1344-L1363)). `CSI 22 t` e `CSI 23 t` pásaos sen o seu segundo número ([`ansi.rs`](https://github.com/alacritty/vte/blob/v0.15.0/src/ansi.rs#L1739-L1744)). E garda todo o texto dun OSC mentres chega, sen límite, e conserva esa memoria para o seguinte ([`lib.rs`](https://github.com/alacritty/vte/blob/v0.15.0/src/lib.rs#L543-L559)).

**O ConPTY** 1.25 le o texto do programa co seu analizador, para levar a súa consola, e despois pásallo ao terminal tal cal ([`WriteCharsVT`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/host/_stream.cpp#L389-L464)): o terminal recibe todas estas secuencias, e despois de `ESC c`, ademais, `ESC [ ? 1004 h ESC [ ? 9001 h`, os modos que o ConPTY necesita. O título da consola, o de `GetConsoleTitle`, lévao el, co mesmo código ca o Windows Terminal: `ESC c` non o cambia, un baleiro volta ao título orixinal da consola ([`SetWindowTitle`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/host/outputStream.cpp#L185-L189)) e un de máis de 1000 caracteres ignórase. Un programa que chama a `SetConsoleTitle` fai que o ConPTY lle escriba ao terminal `ESC ] 0 ; título ESC \`, sen os caracteres de control ([`WriteWindowTitle`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/host/VtIo.cpp#L759-L764)).

**En meiga**, desde a 3.1 ([ADR 0029](adr/0029-o-titulo-da-tab-e-os-titulos-gardados.md)):

| Regra | Por que |
|---|---|
| O terminal leva o título e os gardados, e `alacritty_terminal` xa non os recibe | O modelo de `alacritty_terminal` baleiraba os dous con `ESC c` sen avisar: a tab mantiña o título, pero un programa que despois o gardaba e o voltaba dar deixaba a tab co nome do perfil |
| `ESC c` mantén o título e os gardados | Coma todas as referencias e o ConPTY, o título; e coma xterm e Kitty, os gardados: son da xanela, e non da pantalla |
| O reinicio da sesión na tab déixaa sen título e sen gardados | Coma nun terminal novo: un programa novo non volta dar títulos do anterior |
| Como moito, 10 gardados; gardar outro quita o máis vello | Coma xterm e Kitty. Un programa garda un ou dous, e cada un pode ter ata 1000 caracteres |
| Un título de máis de 1000 unidades de UTF-16 ignórase | Coma o Windows Terminal, xterm e o ConPTY, que conta coma Windows: a tab e a consola seguen co mesmo título, e un programa non pode encher a memoria con títulos |
| Un título baleiro, ou só de espazos, é «sen título»: a tab mostra o nome do seu perfil | Coma o Windows Terminal |
| Dar outra vez o mesmo título non é un cambio | O terminal non avisa del, e nunha tab oculta un programa que o dá unha e outra vez xa non esperta a xanela |
| OSC 1 e OSC 21 non fan nada | `vte` non os pasa, e na 4.1 decidiuse que seguen así ([ADR 0032](adr/0032-o-escaner-osc.md)): en kitty e Ghostty, OSC 21 son as cores |

O código explícase en [Código › meiga-core › `term/title.rs`](codigo/meiga-core.md#cratesmeiga-coresrctermtitlers).

## 66. Os grafemas e as palabras dun campo de texto

**Que é un grafema.** O que unha persoa le coma un carácter pode ser varios puntos de código de Unicode: unha letra e un acento combinado (`e` e U+0301 fan `é`), un emoji co seu ton de pel (👍 e 🏽), unha secuencia de emoji unidos con ZWJ (👨‍👩‍👧, cinco puntos de código), dous indicadores rexionais que fan unha bandeira (🇪 e 🇸), unha sílaba coreana escrita en *jamo* ou un conxunto dos alfabetos da India (क्ष, tres puntos de código). O anexo 29 de Unicode, [*Text Segmentation*](https://www.unicode.org/reports/tr29/tr29-47.html) (UAX #29), chámalle *grapheme cluster* a cada un, e dá as regras para saber onde acaba un e empeza o seguinte: por exemplo, nunca antes dunha marca que estende o anterior (a regra GB9), entre dous emoji unidos con ZWJ (GB11) nin dentro dunha parella de indicadores rexionais (GB12 e GB13). Os *extended* son os que usan os editores de hoxe.

**Por que nun campo de texto.** O cursor dun editor para entre grafemas: se parase entre unha letra e o seu acento, o que se escribise alí quedaría no medio dun carácter. Chrome móveo así, e borra con Supr o grafema seguinte ([`TextfieldModel::Delete`](https://github.com/chromium/chromium/blob/145.0.7632.45/ui/views/controls/textfield/textfield_model.cc#L449-L478)); en Windows, Retroceso borra só o último punto de código ([`RangeToDeleteBackwards`](https://github.com/chromium/chromium/blob/145.0.7632.45/ui/views/style/platform_style.cc#L49-L55)), así que un `é` escrito coma `e` e un acento perde só o acento, para corrixilo.

**`unicode-segmentation`** é o crate dos mesmos autores ca `unicode-width` ([§29](#29-o-ancho-dos-caracteres-unicode-width)) coas regras de UAX #29 para os grafemas, as palabras e as frases, coas táboas de Unicode 17 ([documentación](https://docs.rs/unicode-segmentation/1.13.3/unicode_segmentation/)). Ten licenza MIT ou Apache-2.0, coma as outras dependencias ([ADR 0006](adr/0006-licenzas-e-dependencias.md)), e non depende de ningún outro crate. meiga usa dúas partes:

- **`GraphemeCursor`**, que, nunha posición dun texto, dá o límite seguinte (`next_boundary`), o anterior (`prev_boundary`) ou se alí hai un (`is_boundary`). Recibe o texto a anacos, e pide outro se o necesita; meiga dállo enteiro, así que nunca pide máis.
- **`grapheme_indices(true)`**, os grafemas dun texto, cada un co seu inicio; `true` pide os *extended*.

**O que custa.** As táboas dos grafemas engaden uns 29,7 KB a `meiga.exe`, e as das palabras de UAX #29, que meiga non usa, uns 24 KB máis: medido cunha compilación de proba que as usaba. Co enlazado de todo o programa (LTO), só entran se algunha parte de `meiga.exe` usa o campo: na 3.2, ningunha; desde a 3.3, a tab.

**As palabras.** UAX #29 tamén dá as palabras: un apóstrofo ou un punto entre letras, ou un punto entre números, non as separan. Chrome usa as de ICU, que son estas, con dicionarios para o chinés, o xaponés, o tailandés ou o khmer, e en Windows, Ctrl+→ e Ctrl+← paran ao principio dunha palabra ([`AdjacentWordSelectionModel`](https://github.com/chromium/chromium/blob/145.0.7632.45/ui/gfx/render_text_harfbuzz.cc#L1636-L1670)). Nun campo de meiga, que leva nomes e filtros de arquivos, as palabras son máis simples ([ADR 0030](adr/0030-o-campo-de-texto.md), decisión 3): as letras, os números e `_` fan palabras; cada grupo doutros signos, outra; e os espazos sepáranas. Cada grafema ten a clase do seu primeiro carácter (`char::is_whitespace` e `char::is_alphanumeric`), e unha marca sen letra antes, coma un acento solto, vai coas letras.

| Texto | As palabras de UAX #29 | As de meiga |
|---|---|---|
| `main.rs` | `main.rs` | `main` · `.` · `rs` |
| `can't` | `can't` | `can` · `'` · `t` |
| `3.14` | `3.14` | `3` · `.` · `14` |
| `foo_bar-baz` | `foo_bar` · `-` · `baz` | `foo_bar` · `-` · `baz` |
| `C:\Users\x` | `C` · `:` · `\` · `Users` · `\` · `x` | `C` · `:\` · `Users` · `\` · `x` |
| `中文` | `中` · `文` | `中文` |

Ctrl+→ vai ao principio da palabra seguinte, despois do resto da palabra onde está o cursor e dos espazos que a seguen; Ctrl+← volta ao principio da anterior, coma en Windows. Nun filtro, `main.rs` e Ctrl+Retroceso borran `rs`, e non o nome enteiro.

O código explícase en [Código › meiga-core › `ui/field/segment.rs`](codigo/meiga-core.md#cratesmeiga-coresrcuifieldsegmentrs).

## 67. Renomear unha tab noutros programas

**O Windows Terminal** 1.25 abre a edición cun dobre clic na tab ([`Tab.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Tab.cpp#L158-L163)) ou con *Rename tab* no seu menú ([`Tab.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Tab.cpp#L1673-L1682)); as accións `renameTab`, cun título ou sen el, que quita o nome, e `openTabRenamer`, que abre a edición, non teñen atallo por defecto ([`AppActionHandlers.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/AppActionHandlers.cpp#L721-L753)). A edición é un `TextBox` de XAML no sitio do título, que empeza co título enteiro seleccionado ([`BeginRename`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TabHeaderControl.cpp#L70-L83)): Intro e perder o foco gardan o texto, e Esc cancela ([`TabHeaderControl.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TabHeaderControl.cpp#L18-L55)). Só atende un Intro que sobe se baixou na caixa: así, o Intro que escolleu *Rename tab* no menú non a pecha. O texto gardado é o nome da tab, que manda sobre o título do programa mentres non estea baleiro ([`Tab.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Tab.cpp#L1008-L1028)): un nome de espazos é un nome, e Intro sen cambiar o texto garda o título dese momento coma nome, porque non o compara antes. A xanela leva o nome ([`TerminalPage.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TerminalPage.cpp#L2840-L2849)), e duplicar a tab cópiao ([`TabManagement.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TabManagement.cpp#L278-L301)). É distinto de `suppressApplicationTitle`, unha opción do perfil coa que o programa non cambia o título.

**Os outros:**

| Programa | Como se abre | Onde | Un nome baleiro | Intro, Esc e o foco |
|---|---|---|---|---|
| VS Code 1.148 | *Rename* no menú, ou F2 na lista dos terminais | Na lista dos terminais | Volta ao título do programa; un de espazos, segundo a mensaxe, tamén, pero no código é un nome | Intro garda e Esc cancela; un clic fóra garda; se a xanela perde o foco, segue ([`inlineEditInputBox.ts`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/browser/parts/views/inlineEditInputBox.ts#L81-L132)) |
| Kitty 0.51 | Ctrl+Maiús+Alt+T | Nunha liña aparte, debaixo | Volta ao título da xanela ([`tabs.py`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/kitty/tabs.py#L669-L688)) | — |
| WezTerm | Sen atallo: unha receita con `PromptInputLine` | Nunha liña aparte | Volta ao título do panel ([`tabbar.rs`](https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/wezterm-gui/src/tabbar.rs#L106-L124)) | — |
| Chrome 145, o nome dun grupo de tabs ou dunha xanela | O menú do grupo, ou *Name window* | Nun globo, ou nunha caixa de diálogo | Un grupo sen nome, ou a xanela co título da súa páxina | No globo, cada cambio vese ao momento, e Esc non o desfai |

En todos eles, un nome manda sobre os títulos que dá o programa, que seguen chegando: cando se quita o nome, vese o último.

**A edición das etiquetas de Windows.** Nunha lista ou nunha árbore de Windows (`ListView` e `TreeView`), F2, ou un clic no elemento escollido, abren unha caixa no sitio do texto; Intro garda, Esc cancela, e Intro sen cambiar o texto é coma Esc: a xanela recibe `LVN_ENDLABELEDIT` sen texto ([`LVN_ENDLABELEDIT`](https://learn.microsoft.com/en-us/windows/win32/controls/lvn-endlabeledit)). Que facer cun texto baleiro decídeo cada programa.

**O dobre clic e o cursor**, coma os de Windows, explícanse en [§44](#44-o-rato-en-windows) e en [§38](#38-o-cursor-de-windows-pestanexo-tempo-e-grosor). Sen `CS_DBLCLKS`, a xanela recibe os dous clics coma `WM_LBUTTONDOWN`, e conta ela mesma o segundo, co tempo e o rectángulo do dobre clic de Windows. Para Windows, un dobre clic son catro mensaxes, baixar, subir, o dobre clic e subir ([Double-Click Messages](https://learn.microsoft.com/en-us/windows/win32/inputdev/about-mouse-input#double-click-messages)): o clic seguinte volta ser o primeiro dun par. E nas partes da xanela que non son área cliente, coma a barra de título, Windows manda os seus clics a `DefWindowProcW`, que move ou maximiza a xanela ([§62](#62-o-marco-da-xanela-e-a-barra-de-título)): un campo dentro da xanela non se entera, salvo que a xanela o avise antes.

**En meiga**, desde a 3.3 ([ADR 0031](adr/0031-o-nome-das-tabs.md)):

| Regra | Por que |
|---|---|
| Ábrese cun dobre clic na tab, con *Rename tab*, o primeiro do seu menú, e con Ctrl+Maiús+R (`rename_tab`) | O plan; o dobre clic e o menú, coma o Windows Terminal |
| O campo, no sitio do título, co texto que mostra a tab todo seleccionado | Coma o Windows Terminal e VS Code |
| Os espazos dos extremos van fóra, e un nome baleiro, ou só de espazos, volta ao título do programa | Coma os títulos ([§65](#65-os-títulos-da-tab)): un nome que non se ve deixaría a tab baleira |
| Intro sen cambiar o texto non fai nada | Coma a edición das etiquetas de Windows: abrir e confirmar sen querer non fixa o título dese momento |
| Un clic fóra garda o nome, e despois fai o seu, tamén onde manexa o rato Windows, que despois move, maximiza ou redimensiona a xanela; perder o foco da xanela non remata | Coma o Windows Terminal e VS Code, o clic; coma VS Code, o foco |
| Todas as teclas son do campo, e as que estaban abaixo ao abrilo non fan nada mentres se repiten | Coma co menú aberto; e coma o Windows Terminal co Intro que escolleu *Rename tab* |
| A xanela leva o nome, e duplicar a tab cópiao | Coma o Windows Terminal |
| Arrastrar fóra do campo segue mostrando texto cada 100 ms | Coma Chrome |

O código explícase en [Código › meiga › `rename.rs`](codigo/meiga.md#cratesmeigasrcrenamers).

## 68. O cartafol e o prompt que di a shell

**As secuencias.** Unha shell pode dicirlle ao terminal onde está e que fai, con secuencias OSC que escribe no seu *prompt* ([ADR 0007](adr/0007-integracion-coa-shell.md)):

- **OSC 7**: o cartafol coma URL, `file://equipo/ruta`, co que non pode ir nunha URL coma `%XX`. É o costume dos terminais de Linux e de macOS: para iTerm2, «a file URL with a hostname and a path» ([iTerm2](https://iterm2.com/documentation-escape-codes.html#shell-integrationfinalterm)).
- **OSC 9;9**: o cartafol coma ruta de Windows, a convención de ConEmu ([«Inform ConEmu about shell current working directory»](https://conemu.github.io/en/AnsiEscapeCodes.html#ConEmu_specific_OSC)) que usa o Windows Terminal, normalmente entre comiñas: `ESC ] 9 ; 9 ; "C:\Users" ESC \`. A receita de Microsoft para cmd é `set PROMPT=$e]9;9;$P$e\%PROMPT%`, e para WSL, a ruta de `wslpath -w` ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/terminal/tutorials/new-tab-same-directory)).
- **OSC 133**: as marcas de FinalTerm arredor do *prompt* e das ordes: A, o *prompt* empeza; B, remata, e empeza a orde que se escribe; C, a orde corre, e empeza a súa saída; e D, a orde rematou, co seu código de saída se a shell o dá. A [proposta dos *semantic prompts*](https://gitlab.freedesktop.org/Per_Bothner/specifications/-/raw/4d2e1d75d4861a1d924895e106f8f016880e12a7/proposals/semantic-prompts.md) engade outras letras (L, N, P e I) e opcións (`aid=`, `cl=`, `k=`, `err=`), e pide que un terminal ignore as opcións que non coñece.

**O Windows Terminal** 1.25 le OSC 9;9 e ignora OSC 7 adrede, «bad idea due to WSL compat» ([`OutputStateMachineEngine.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/parser/OutputStateMachineEngine.cpp#L867-L870)). Da ruta de 9;9 colle ata o primeiro `;`, quítalle as comiñas de arredor se dentro hai algo, e rexeita os caracteres que non pode levar unha ruta, sen mirar se existe ([`adaptDispatch.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/adapter/adaptDispatch.cpp#L3553-L3616)); con ela, duplica e reinicia a tab ou o panel nese cartafol ([`TerminalPage.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TerminalPage.cpp#L3673-L3689)). Coas marcas de 133 pon marcas na barra de desprazamento, salta dunha orde a outra e selecciona unha orde ou a súa saída; un D sen código deixa a orde sen el ([`adaptDispatch.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/adapter/adaptDispatch.cpp#L3679-L3746)). E trata OSC 0, 1, 2 e 21 coma o título ([`OutputStateMachineEngine.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/parser/OutputStateMachineEngine.cpp#L763-L774)). O seu analizador só remata un OSC con BEL ou con `ESC \`: un ESC seguido doutra cousa, CAN ou SUB descártano ([`stateMachine.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/parser/stateMachine.cpp#L1488-L1533)).

**O ConPTY** pásalle ao terminal o texto do programa tal cal ([§65](#65-os-títulos-da-tab)): co que leva meiga, o 1.25.261109001, os OSC 7, 9;9, 133, 1 e 21 dun programa chegan enteiros, en orde e nun só bloque. O ConPTY de Windows tamén os pasa, agás OSC 1, que traga.

**`vte` 0.15.0** non trata ningunha delas: o seu `osc_dispatch` só recoñece 0, 2, 4, 8, 10–12, 22, 50, 52, 104 e 110–112 ([`ansi.rs`](https://github.com/alacritty/vte/blob/v0.15.0/src/ansi.rs#L1329-L1524)). Un OSC empeza en `ESC ]` e remata en BEL, en CAN, en SUB ou en calquera ESC, sen esperar polo `\` de ST, e nos catro casos chega ao `osc_dispatch`; dentro, ignora os outros controis, e garda o texto enteiro, sen límite, nun `Vec` que conserva a súa memoria ([`lib.rs`](https://github.com/alacritty/vte/blob/v0.15.0/src/lib.rs#L407-L434)).

**Noutros terminais**, cos seus códigos:

| | OSC 7 | OSC 9 | OSC 133 |
|---|---|---|---|
| WezTerm 20240203 | Garda a URL; para usala, compara o dominio, non o equipo, e quita a `/` de `/C:/…` ([`mux/src/lib.rs`](https://github.com/wez/wezterm/blob/20240203-110809-5046fc22/mux/src/lib.rs#L1129-L1157)) | Unha notificación cun só texto: 9;9 non vale para nada ([`osc.rs`](https://github.com/wez/wezterm/blob/20240203-110809-5046fc22/termwiz/src/escape/osc.rs#L276-L315)) | L, A, N, P, B, I, C e D; un D sen código vale 0 ([`osc.rs`](https://github.com/wez/wezterm/blob/20240203-110809-5046fc22/termwiz/src/escape/osc.rs#L670-L745)) |
| kitty 0.51 | Descodifica a ruta, e non mira o equipo ([`utils.py`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/kitty/utils.py#L1048-L1059)) | 9;9, o cartafol, sen as comiñas e só se é unha ruta absoluta de POSIX; 9;4, o progreso ([`vt-parser.c`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/kitty/vt-parser.c#L603-L621)) | A, C e D; un A pode rematar unha orde ([`screen.c`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/kitty/screen.c#L3883-L3943)) |
| GNOME VTE 0.84 | Só `file`, sen mirar o equipo ([`vteseq.cc`](https://github.com/GNOME/vte/blob/0.84.2/src/vteseq.cc#L7637-L7647)) | | |
| foot 1.15 | Só sen equipo, con `localhost` ou co nome deste ([`osc.c`](https://github.com/neonkore/foot/blob/1.15.0/osc.c#L418-L438)) | | |
| Ghostty 1.4 | Só `file` ou `kitty-shell-cwd`, deste equipo; en Windows, sen facer ([`stream_handler.zig`](https://github.com/ghostty-org/ghostty/blob/v1.4.0/src/termio/stream_handler.zig#L1534-L1594)) | Primeiro as de ConEmu, e o resto, notificacións ([`osc9.zig`](https://github.com/ghostty-org/ghostty/blob/v1.4.0/src/terminal/osc/parsers/osc9.zig#L253-L286)) | Todas as letras e opcións, e ignora as que non entende ([`semantic_prompt.zig`](https://github.com/ghostty-org/ghostty/blob/v1.4.0/src/terminal/osc/parsers/semantic_prompt.zig#L326-L400)) |
| iTerm2 3.6 | O equipo, o usuario e a ruta, se se lle permite ([`VT100ScreenMutableState.m`](https://github.com/gnachman/iTerm2/blob/v3.6.11/sources/VT100ScreenMutableState.m#L3544-L3566)) | Unha notificación; 9;4, o progreso ([`+TerminalDelegate.m`](https://github.com/gnachman/iTerm2/blob/v3.6.11/sources/VT100ScreenMutableState%2BTerminalDelegate.m#L1259-L1299)) | C, só durante unha orde; D sen orde, unha orde cancelada ([`VT100Terminal.m`](https://github.com/gnachman/iTerm2/blob/v3.6.11/sources/VT100Terminal.m#L4462-L4514)) |

VS Code 1.148 le as marcas de 133 e as súas, as de 633, e de D só colle o código se é o único que leva ([`shellIntegrationAddon.ts`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/platform/terminal/common/xterm/shellIntegrationAddon.ts#L406-L436)).

**OSC 1 e OSC 21.** Para xterm, OSC 1 é o nome da icona, e OSC 21 é DECSWT, o título do VT520, que só cambia o título se emula un VT520 ou máis ([`misc.c`](https://github.com/ThomasDickey/xterm-snapshots/blob/xterm-412/misc.c#L4162-L4179)):

| | OSC 1 | OSC 21 |
|---|---|---|
| Windows Terminal | O título | O título |
| iTerm2 | O título da tab, coma nome da icona | Nada |
| WezTerm | Un título da icona, aparte | Nada |
| kitty e Ghostty | Nada | As cores, co protocolo de kitty ([kitty](https://sw.kovidgoyal.net/kitty/color-stack/#setting-and-querying-colors)) |
| Alacritty | Nada | Nada |

Cun terminal que tome OSC 21 coma título, unha pregunta de cores de kitty, `OSC 21 ; foreground=? ST`, pasaría a ser o título.

**O texto máis longo dun OSC:**

| | Límite | Un máis longo |
|---|---|---|
| xterm 412 | 20 000 bytes, ou 600 000 con ReGIS ou Sixel | Ignórase enteiro ([`charproc.c`](https://github.com/ThomasDickey/xterm-snapshots/blob/xterm-412/charproc.c#L5288-L5319)) |
| GNOME VTE 0.84 | 4096 caracteres | Ignórase enteiro ([`parser.hh`](https://github.com/GNOME/vte/blob/0.84.2/src/parser.hh#L1086-L1092)) |
| kitty 0.51 | 256 KiB mentres non remata | Ignórase, salvo OSC 52, que le a anacos ([`vt-parser.c`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/kitty/vt-parser.c#L470-L497)) |
| Ghostty 1.4 | 2048 bytes, ou 8 MiB nos que o precisan | Ignórase o resto ([`osc.zig`](https://github.com/ghostty-org/ghostty/blob/v1.4.0/src/terminal/osc.zig#L780-L800)) |
| mintty 3.8 | Uns 4,4 MB | Úsase o anaco ([`termout.c`](https://github.com/mintty/mintty/blob/3.8.3/src/termout.c#L70-L95)) |
| Windows Terminal, WezTerm e `vte` | Ningún | — |

**En meiga**, desde a 4.1 ([ADR 0032](adr/0032-o-escaner-osc.md)):

| Regra | Por que |
|---|---|
| Un escáner busca `ESC ]` antes ca `vte`, co `]` e `memchr`, ou coa parella e `memmem` se hai moitos `]`, e le cada OSC coma el, tamén partido entre lecturas | Só se para nos OSC, e ve o mesmo ca `vte`: custa o 0,1–0,25 % do tempo do terminal con texto, con listas, cunha saída real chea de cores e coa máis densa, unha cor para cada carácter |
| `?9001` e `ESC c` chegan desde o *handler* de `vte` | Na súa orde e sen custo: o escáner xa non se para en cada ESC |
| OSC 7: só `file://`, co equipo e a ruta descodificados, de calquera equipo | Coma kitty, WezTerm e VTE: WSL e SSH dan o seu |
| OSC 9;9: a ruta sen as comiñas de arredor, enteira, tamén con `;` | Coma o Windows Terminal e kitty, as comiñas; unha ruta de Windows pode levar `;` |
| OSC 133: A, B, C e D, co código de D se é un número de 32 bits | Coma pide a proposta; os códigos de Windows, coma o `i32` que garda |
| OSC 1 e OSC 21 non cambian o título | Coma Alacritty, kitty e Ghostty; en kitty e Ghostty, OSC 21 son as cores |
| Garda como moito 128 KiB do texto dun OSC, e ignora un máis longo enteiro | Cabe a ruta máis longa de Windows, e nunca usa un anaco |

O código explícase en [Código › meiga-core › `scanner.rs`](codigo/meiga-core.md#cratesmeiga-coresrctermscannerrs).

## 69. A integración de PowerShell noutros programas

**Como lle di PowerShell a un terminal o que fai.** PowerShell escribe o seu *prompt* co texto que devolve a función `prompt`, e PSReadLine, o editor de liñas que leva desde Windows 10, le cada orde a través da función `PSConsoleHostReadLine`: a consola de PowerShell busca unha función con ese nome antes de ler a orde ela mesma, e se a función falla ou non devolve nada, le a orde ela mesma; un `$null` tómao coma unha liña cancelada con Ctrl+C ([`ConsoleHostUserInterface.cs`](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/Microsoft.PowerShell.ConsoleHost/host/msh/ConsoleHostUserInterface.cs#L2187-L2218)). Unha integración envolve unha ou as dúas, despois dos perfís do usuario, que PowerShell executa antes do `-Command` co que arranca ([`ConsoleHost.cs`](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/Microsoft.PowerShell.ConsoleHost/host/msh/ConsoleHost.cs#L1950-L1993)), e escribe as marcas de OSC 133 e o cartafol ([§68](#68-o-cartafol-e-o-prompt-que-di-a-shell)). Despois dunha orde, `$?` di se foi ben, e `$LASTEXITCODE`, o código do último programa.

**Noutros programas:**

| | Como se carga | Que escribe | D, o fin da orde | Unha liña baleira |
|---|---|---|---|---|
| VS Code 1.148 | Inxéctao el, `-noexit -command 'try { . "<script>" } catch {}'`, só se o perfil non ten argumentos, ou ten `-NoLogo` ou `-Login` ([`terminalEnvironment.ts`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/platform/terminal/node/terminalEnvironment.ts#L338-L359)) | As súas marcas, OSC 633: A, B, C e D, a orde (E) e o cartafol (P), con BEL ([`shellIntegration.ps1`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/contrib/terminal/common/scripts/shellIntegration.ps1#L106-L165)) | 0 ou 1, de `$?` | C e D sen código |
| Windows Terminal 1.25 | Nada: dá receitas para o perfil ([marcas](https://github.com/MicrosoftDocs/terminal/blob/d70676da9338424cb266b85dff37289373eb04a1/TerminalDocs/tutorials/shell-integration.md#L101-L150), [cartafol](https://github.com/MicrosoftDocs/terminal/blob/0cf143a8fbcfa2739f9b5e93fab64d711594fab1/TerminalDocs/tutorials/new-tab-same-directory.md#L51-L67)) | D, A, 9;9 entre comiñas e B, sen C | 0 se `$?`; −1 se o último erro é da última orde; se non, `$LastExitCode` | D sen código |
| oh-my-posh 33.4 | O seu `prompt`, desde o perfil; as marcas, só con `shell_integration` ([`config.go`](https://github.com/JanDeDobbeleer/oh-my-posh/blob/v33.4.1/src/config/config.go#L194-L206)) | A, B, C coa orde (`cmdline_url=`) e D, con BEL; e con `pwd: osc99`, 9;9 sen comiñas ([`formats.go`](https://github.com/JanDeDobbeleer/oh-my-posh/blob/v33.4.1/src/shell/formats.go#L80-L100)) | O seu estado: 1 para un erro de PowerShell | C e D sen código |
| starship 1.27 | O seu `prompt`, desde o perfil ([`starship.ps1`](https://github.com/starship/starship/blob/v1.27.0/src/init/starship.ps1#L126-L167)) | Nada | — | — |
| Warp | Arranca PowerShell con `-NoLogo -NoProfile -NoExit -Command`, e carga el os perfís ([`shell.rs`](https://github.com/warpdotdev/Warp/blob/6b5d34ec803dd4957b6c32ade1edb373b72c9237/crates/warp_terminal/src/local_tty/shell.rs#L799-L815), [`pwsh.ps1`](https://github.com/warpdotdev/Warp/blob/6b5d34ec803dd4957b6c32ade1edb373b72c9237/app/assets/bundled/bootstrap/pwsh.ps1#L9-L29)) | A e B, e as súas mensaxes en OSC 9278 | — | — |
| WezTerm | Unha receita para o perfil ([`shell-integration.md`](https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/docs/shell-integration.md#L115-L150)) | Só o cartafol, con OSC 7 | — | — |

oh-my-posh e starship gardan `$LASTEXITCODE` e devólveno ao final do seu `prompt`; VS Code devolve o `$?` falso antes do `prompt` do usuario cun `Write-Error` que ignora.

**PSReadLine** chama outra vez a `prompt` sen ningunha orde: con Ctrl+L, con `InvokePrompt`, que tamén usan o *prompt* transitorio de oh-my-posh e de starship, e cando o *prompt* sae da pantalla ([`ReadLine.cs`](https://github.com/PowerShell/PSReadLine/blob/v2.4.5/PSReadLine/ReadLine.cs#L1061-L1108)): A e B poden repetirse, e un D ten que ir só despois dunha orde. Para medir o texto, só salta as secuencias `ESC [ … m` ([`Render.Helper.cs`](https://github.com/PowerShell/PSReadLine/blob/v2.4.5/PSReadLine/Render.Helper.cs#L49-L99)): un OSC en `PromptText` ou en `ContinuationPrompt` mediríase mal; no *prompt*, non, porque PSReadLine colle a posición do cursor despois de escribilo. A versión 2.4.5 pásalle `$?` ao seu `ReadLine` ([`PSReadLine.psm1`](https://github.com/PowerShell/PSReadLine/blob/v2.4.5/PSReadLine/PSReadLine.psm1#L1-L10)); a 2.0.0, a de Windows PowerShell, non. Garda o historial nos datos do usuario, nun cartafol que non toma de `APPDATA`, e non garda as liñas que parecen levar un segredo, coma as que din *password*, *token* ou *secret*.

**O que PSReadLine e o depurador miran do `prompt`.** Mentres a liña ten un erro, PSReadLine pon en vermello o final do *prompt*, `PromptText`: se ninguén o dá, cólleo a primeira vez que le unha liña, só se a función `prompt` non ten ordes nin chamadas a métodos ([`ReadLine.cs`](https://github.com/PowerShell/PSReadLine/blob/v2.4.5/PSReadLine/ReadLine.cs#L861-L886)). E cando o depurador para, pon `[DBG]: ` diante do *prompt* só se a función `prompt` é a de PowerShell, que recoñece comparando o seu texto ([`debugger.cs`](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/System.Management.Automation/engine/debugger/debugger.cs#L1805-L1845)). Un envoltorio do `prompt` deixa sen os dous o *prompt* de PowerShell, se non os fai el. Despois dunha orde, `$Error` garda os erros coma rexistros, pero un que detén a orde, coma a excepción que a detén, co rexistro dentro; e unha liña que non se analiza deixa `$?` coma estaba.

**As directivas de execución** ([`about_Execution_Policies`](https://github.com/MicrosoftDocs/PowerShell-Docs/blob/9a8a7830dbbb55ab46555c79e800ca0b0bd0552e/reference/5.1/Microsoft.PowerShell.Core/About/about_Execution_Policies.md#L61-L94)): Restricted deixa executar ordes, pero ningún `.ps1`, tampouco os perfís; AllSigned, só os que levan sinatura; e RemoteSigned, os do equipo, e os descargados só con sinatura, se levan a marca da web. Nun Windows de escritorio, Windows PowerShell ten Restricted mentres ninguén a cambie; e o motor de PowerShell 7.7 tamén dá Restricted cando ningún ámbito di nada ([`SecuritySupport.cs`](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/System.Management.Automation/security/SecuritySupport.cs#L204-L214)). `[scriptblock]::Create` co texto dun arquivo non pasa pola directiva, aínda que si por AMSI ([`scriptblock.cs`](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/System.Management.Automation/engine/lang/scriptblock.cs#L101-L109)); e `-EncodedCommand` é algo que buscan as regras dos antivirus de empresa ([Sigma](https://github.com/SigmaHQ/sigma/blob/ddf1d4f87fd283513ac1dbf7e178c8a4064047df/rules/windows/process_creation/proc_creation_win_powershell_base64_encoded_cmd.yml#L16-L44)).

**En meiga**, desde a 4.2 ([ADR 0033](adr/0033-a-integracion-de-powershell.md)):

| Regra | Por que |
|---|---|
| O script vai dentro de `meiga.exe`, que o escribe en `%LOCALAPPDATA%\meiga\meiga.ps1` se non está ou é outro | Sen a marca da web, que RemoteSigned bloquearía, e tamén con `cargo run` |
| `-NoExit -Command "try { . '<script>' } catch {}"`, coma VS Code | Respecta a directiva, en silencio; sen `-EncodedCommand` |
| Só a `pwsh` e `powershell` sen argumentos, ou con `-NoLogo` e `-NoProfile` | Con outros argumentos xa podería executar algo |
| Envolve `prompt` e `PSConsoleHostReadLine`, despois dos perfís | C só cando PSReadLine devolve unha orde, e D só despois dun C |
| Se PSReadLine falla ao ler, o envoltorio non devolve nada | A consola le a liña ela mesma, coma sen o script |
| D: 0, −1 para un erro de PowerShell, ou `$LASTEXITCODE` se non é 0 | Coma a receita do Windows Terminal: o código dos programas; un que remata con 0 non fai fallar a orde |
| Nin C nin D para unha liña baleira ou Ctrl+C | O código da última orde queda |
| Ningún cmdlet que cargue un módulo, e o que só se precisa despois, despois | O primeiro *prompt*, só un 9–12 % máis tarde en PowerShell 7, e un 13–15 % en Windows PowerShell |
| O `PromptText` de PSReadLine e o `[DBG]:` do depurador, coma sen o script | O usuario non nota nada |
| Só coa linguaxe completa | Na restrinxida, os seus métodos non se poden chamar |
| `shell_integration = false` en `config.toml` | Para quen non a queira |

O código explícase en [Código › `shell-integration/meiga.ps1`](codigo/shell-integration.md#meigaps1).

## 70. A integración de cmd noutros programas

**Como lle di cmd a un terminal o que fai.** cmd escribe o seu *prompt* co texto da variábel `PROMPT`, que le do seu contorno, cos seus códigos, en maiúsculas ou en minúsculas: `$E` é o ESC, `$P` o cartafol, `$G` o `>`, `$_` un salto de liña, `$$` un `$`, e outros, coma `$T`, a hora, ou `$+`, a fondura de `pushd` ([`prompt`](https://github.com/MicrosoftDocs/windowsserverdocs/blob/b640f2cf0c08a765e9281dca814d7e3f379e5a52/WindowsServerDocs/administration/windows-commands/prompt.md#L29-L58)). Sen `PROMPT`, ou cun baleiro, pon `$P$G`, e defíneo no seu contorno: os programas que lanza herdano. As variábeis, coma `%ERRORLEVEL%`, expándeas ao ler a orde que garda o `PROMPT`, e non en cada *prompt* ([`cmd`](https://github.com/MicrosoftDocs/windowsserverdocs/blob/b640f2cf0c08a765e9281dca814d7e3f379e5a52/WindowsServerDocs/administration/windows-commands/cmd.md#L268-L270)): o *prompt* non pode dicir o código da última orde. Tampouco hai ningún gancho antes de cada orde, onde escribir C. Ao arrancar, se non leva `/d`, cmd executa as ordes do AutoRun do rexistro, que poden cambiar o *prompt*; con `/k`, unha orde, e despois queda aberto, sen a súa cabeceira ([`cmd`](https://github.com/MicrosoftDocs/windowsserverdocs/blob/b640f2cf0c08a765e9281dca814d7e3f379e5a52/WindowsServerDocs/administration/windows-commands/cmd.md#L25-L40)). Un lote con `echo on` mostra o *prompt*, coas súas secuencias, antes de cada liña; con `echo off`, ningún. E mentres corre cada orde, cmd pon no título da consola «`<título> - <orde>`», que o ConPTY manda coma OSC 0.

**Noutros programas:**

| | Como o fai | Que escribe | D, o fin da orde |
|---|---|---|---|
| Windows Terminal 1.25 | Nada: o perfil de cmd lanza `cmd.exe` só ([`defaults.json`](https://github.com/microsoft/terminal/blob/9a8127f201b7ef2c38e32280b9a72bf35db53d00/src/cascadia/TerminalSettingsModel/defaults.json#L45-L50)), e dá receitas para que o usuario poña o seu `PROMPT` ([marcas](https://github.com/MicrosoftDocs/terminal/blob/c341a6362f9f0346a17ecc5e1e74d2cd9372c8f9/TerminalDocs/tutorials/shell-integration.md#L197-L216), [cartafol](https://github.com/MicrosoftDocs/terminal/blob/c341a6362f9f0346a17ecc5e1e74d2cd9372c8f9/TerminalDocs/tutorials/new-tab-same-directory.md#L33-L49)) | D, A, 9;9 sen comiñas e B; ou só 9;9, diante do `PROMPT` do usuario | Sen código. Para as shells sen C, pode tomar o Intro coma o principio da saída (`autoMarkPrompts`, [`Terminal.cpp`](https://github.com/microsoft/terminal/blob/9a8127f201b7ef2c38e32280b9a72bf35db53d00/src/cascadia/TerminalCore/Terminal.cpp#L745-L775)) |
| ConEmu | Unha DLL dentro de cmd, ConEmuHk, sabe o cartafol ([`ShellWorkDir`](https://github.com/ConEmu/ConEmu.github.io/blob/64d7db1668b95924835c33ecc41e88a03da4861e/en/ShellWorkDir.md#L76-L103)); a súa tarefa de cmd corre `CmdInit.cmd` con `/k` ([`CmdInit.cmd`](https://github.com/ConEmu/ConEmu/blob/c8cebb921e69d26fde43ba0a2af79115d1a07977/Release/ConEmu/CmdInit.cmd#L14-L52)) | Un *prompt* con cores, e OSC 9;12 ao final | — |
| Clink 1.9 | Unha DLL dentro de cmd, que escribe ela o *prompt* e le as ordes ([`clink.md`](https://github.com/chrisant996/clink/blob/v1.9.37/docs/clink.md#L4158-L4168)) | 9;9 sen comiñas, e A e B se o *prompt* non as ten ([`prompt.lua`](https://github.com/chrisant996/clink/blob/v1.9.37/clink/app/scripts/prompt.lua#L240-L253)); C e D ([`rl_module.cpp`](https://github.com/chrisant996/clink/blob/v1.9.37/clink/lib/src/rl/rl_module.cpp#L556-L589)). Por defecto, todas só no Windows Terminal, e 9;9 en ConEmu; noutro terminal, con `terminal.shell_integration on` ([`win_screen_buffer.cpp`](https://github.com/chrisant996/clink/blob/v1.9.37/clink/terminal/src/win_screen_buffer.cpp#L148-L217)) | Co código, que pide cunha orde agochada, `echo %errorlevel%`, antes de cada *prompt* ([`host.cpp`](https://github.com/chrisant996/clink/blob/v1.9.37/clink/app/src/host/host.cpp#L768-L827)); escríbeo xusto antes del ([`display_readline.cpp`](https://github.com/chrisant996/clink/blob/v1.9.37/clink/lib/src/display_readline.cpp#L3302-L3314)) |
| Cmder | Clink, ou sen el, un *prompt* propio ([`init.cmd`](https://github.com/cmderdev/cmder/blob/5655c5eb90a075b8bcdd8617bd331bd3dd96c5c2/vendor/init.cmd#L233-L243)) | Sen Clink, se ve `WT_SESSION`, D, A, 9;9 e B | Sen código |
| oh-my-posh | Desde Clink ([`shell.mdx`](https://github.com/JanDeDobbeleer/oh-my-posh/blob/ae06996669b885e315a66af8900d185838a4f97f/website/docs/installation/shell.mdx#L144-L155)) | Coa súa `shell_integration`, as marcas; e con `pwd: osc99`, 9;9 ([`general.mdx`](https://github.com/JanDeDobbeleer/oh-my-posh/blob/ae06996669b885e315a66af8900d185838a4f97f/website/docs/configuration/general.mdx#L127-L137)) | Co código que lle dá Clink |
| WezTerm | Unha receita: un `PROMPT` no contorno de todos os programas ([`shell-integration.md`](https://github.com/wezterm/wezterm/blob/9c3ede5f05ba5db43bd53caeca6d7253a18a8a73/docs/shell-integration.md#L99-L112)), ou Clink | O cartafol, con OSC 7 | — |
| VS Code 1.148 | Nada: só inxecta en PowerShell e bash ([`terminalEnvironment.ts`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/platform/terminal/node/terminalEnvironment.ts#L107-L141)) | — | — |
| Warp | Non arranca cmd ([`mod.rs`](https://github.com/warpdotdev/Warp/blob/6b5d34ec803dd4957b6c32ade1edb373b72c9237/crates/warp_terminal/src/shell/mod.rs#L246-L252)) | — | — |

O analizador de 9;9 do Windows Terminal parte o texto en cada `;`, e colle só o anaco seguinte ([`adaptDispatch.cpp`](https://github.com/microsoft/terminal/blob/9a8127f201b7ef2c38e32280b9a72bf35db53d00/src/terminal/adapter/adaptDispatch.cpp#L3569-L3632)): unha ruta con `;` córtase, e unha entre comiñas, que entón non pechan, non vale. O de meiga colle a ruta enteira ([§68](#68-o-cartafol-e-o-prompt-que-di-a-shell)).

**En meiga**, desde a 4.3 ([ADR 0034](adr/0034-a-integracion-de-cmd.md)):

| Regra | Por que |
|---|---|
| A, o cartafol con OSC 9;9 e `$P` entre comiñas, o *prompt* do usuario e B: `$E]133;A$E\$E]9;9;"$P"$E\`, o *prompt*, e `$E]133;B$E\` | O cartafol e onde empeza e remata o *prompt*, coma pide a 4.5 |
| Sen D nin C | cmd non sabe o código nin cando empeza unha orde; e un D sen código borraríalle o seu a Clink |
| No contorno das tabs cuxo programa é cmd, con calquera argumento, e en ningunha outra | A liña de ordes non cambia, cmd mantén a súa cabeceira, e os outros programas non o levan |
| O `PROMPT` do contorno de meiga, ou `$P$G`, coas marcas que aínda non escribe: A, o cartafol, se non escribe nin 9;9 nin OSC 7, e B | Coma fai Clink: o usuario ve o seu *prompt*, as marcas non se repiten, e a receita do cartafol do Windows Terminal leva tamén as do *prompt* |
| Un `PROMPT` que xa as escribe todas queda como está | Coma o dun meiga arrancado desde unha tab de cmd, ou a receita completa do Windows Terminal |
| `shell_integration = false` en `config.toml` | O mesmo interruptor ca PowerShell |

O código explícase en [Código › meiga-core › `shell.rs`](codigo/meiga-core.md#cratesmeiga-coresrcshellrs).

## 71. A integración de bash noutros programas

**Como lle di bash a un terminal o que fai.** Antes de cada *prompt*, bash executa o `PROMPT_COMMAND`, que desde a 5.1 pode ser unha lista: bash dálle a cada elemento o `$?`, o `PIPESTATUS` e o `$_` da última orde, aínda que o anterior os cambie ([NEWS](https://github.com/GitMirroring/bash/blob/9c465866b7d849378369ef700cbe2965aa9691e3/NEWS#L468-L471), [`parse.y`](https://github.com/GitMirroring/bash/blob/9c465866b7d849378369ef700cbe2965aa9691e3/parse.y#L3010-L3023)). Despois mostra o `PS1`, cos seus códigos: `\w` é o cartafol, e o que vai entre `\[` e `\]` non ocupa sitio para readline; sen edición de liña, coma con `bash --noediting`, con `set +o emacs` ou na shell de Emacs, bash quita `\[` e `\]` ([`parse.y`](https://github.com/GitMirroring/bash/blob/9c465866b7d849378369ef700cbe2965aa9691e3/parse.y#L6609-L6615)). Cos códigos xa cambiados, expande o resultado coma un texto entre comiñas dobres, cos seus `$` e as súas ordes, `$(…)` ([`parse.y`](https://github.com/GitMirroring/bash/blob/9c465866b7d849378369ef700cbe2965aa9691e3/parse.y#L6681-L6689)); por iso, `\w` e `\W` escapan cunha barra invertida o `$` do nome do cartafol ([`parse.y`](https://github.com/GitMirroring/bash/blob/9c465866b7d849378369ef700cbe2965aa9691e3/parse.y#L6525-L6535)), e unha barra invertida que quede ao final dunha marca escapa o que vai detrás. E desde a 4.4, `PS0`, despois de ler unha orde e antes de executala, na saída de erros; non para unha liña baleira nin para un comentario ([`eval.c`](https://github.com/GitMirroring/bash/blob/9c465866b7d849378369ef700cbe2965aa9691e3/eval.c#L147-L175)). En `PS0`, `\[` e `\]` escriben os bytes 0x01 e 0x02, que readline non quita ([`readline.h`](https://github.com/GitMirroring/bash/blob/9c465866b7d849378369ef700cbe2965aa9691e3/lib/readline/readline.h#L906-L909)). `wsl.exe` sen orde arranca a shell do usuario coma shell de *login* ([`WslClient.cpp`](https://github.com/microsoft/WSL/blob/3.0.5/src/windows/common/WslClient.cpp#L1822-L1857)), que le o `~/.profile`, e o de Ubuntu le o `~/.bashrc` ([`skel.profile`](https://git.launchpad.net/ubuntu/+source/bash/tree/debian/skel.profile?id=969bbeea7f844257b90ce15bffec2f6fab7b5465#n1)). WSL pásalle a Linux as variábeis que nomea `WSLENV`, e as que levan `/p`, coma rutas traducidas: `C:\Users\ana` é `/mnt/c/Users/ana` ([`util.cpp`](https://github.com/microsoft/WSL/blob/3.0.5/src/linux/init/util.cpp#L2219-L2283)).

**Noutros programas:**

| | Como o carga | As marcas | O cartafol |
|---|---|---|---|
| VS Code 1.148 | Inxecta o seu script co `--init-file` do bash que lanza el, e imita o arranque de *login*; nos perfís de `wsl.exe` de Windows, non ([`terminalEnvironment.ts`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/platform/terminal/node/terminalEnvironment.ts#L124-L160)). Ou unha liña no `~/.bashrc`, só con `TERM_PROGRAM=vscode` ([`shell-integration.md`](https://github.com/microsoft/vscode-docs/blob/1fe2a3edbeaf6c255e968d706ee350fb862b5d2c/docs/terminal/shell-integration.md#L33-L45)) | As súas, OSC 633: A e B no `PS1`, e C, D e E cunha trampa DEBUG ([script](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/contrib/terminal/common/scripts/shellIntegration-bash.sh#L429-L494)) | 633 P, e en Git Bash, con `cygpath -m` |
| Windows Terminal 1.25 | Nada: unha receita para o `~/.bashrc` ([titorial](https://github.com/MicrosoftDocs/terminal/blob/d70676da9338424cb266b85dff37289373eb04a1/TerminalDocs/tutorials/shell-integration.md#L217-L292)) | D, A e B no `PS1`, e C en `PS0`, con `\[ \]` | Non: ignora OSC 7 ([`OutputStateMachineEngine.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/parser/OutputStateMachineEngine.cpp#L867-L870)) |
| WezTerm | O usuario carga `wezterm.sh`, ou un paquete pono en `/etc/profile.d` ([`shell-integration.md`](https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/docs/shell-integration.md#L14-L29)) | A, B, C, D e P, con bash-preexec ([`wezterm.sh`](https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/assets/shell-integration/wezterm.sh#L463-L523)) | OSC 7, sen codificar se non está o seu programa ([`wezterm.sh`](https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/assets/shell-integration/wezterm.sh#L447-L458)) |
| kitty 0.51 | Inxecta bash en modo POSIX, co script en `ENV` ([`shell-integration.rst`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/docs/shell-integration.rst#L178-L190)) | D co `$?` e A no `PS1`, e C en `PS0` ([`kitty.bash`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/shell-integration/bash/kitty.bash#L218-L247)) | OSC 7 cun esquema propio, `kitty-shell-cwd://` |
| Ghostty 1.4 | Coma kitty ([README](https://github.com/ghostty-org/ghostty/blob/v1.4.0/src/shell-integration/README.md#L13-L35)) | D, A, B e C, en `PS0` desde bash 4.4 ([`ghostty.bash`](https://github.com/ghostty-org/ghostty/blob/v1.4.0/src/shell-integration/bash/ghostty.bash#L223-L282)) | `kitty-shell-cwd://` |
| iTerm2 | Un menú corre o seu instalador, despois de «Continue», que engade unha liña ao `~/.bash_profile` ou ao `~/.profile`, sen mirar o terminal ([`install_shell_integration.sh`](https://github.com/gnachman/iTerm2-shell-integration/blob/ef4c5d42c6602311a3361844775c22c67c3b3c5b/shell_integration/install_shell_integration.sh#L141-L155)) | As súas | OSC 7 con `?machineID=` |
| starship 1.27 e oh-my-posh 33.4 | Reescriben o `PS1` en cada *prompt*; oh-my-posh pon tamén `PS0` ([`starship.bash`](https://github.com/starship/starship/blob/v1.27.0/src/init/starship.bash#L64-L87), [`omp.bash`](https://github.com/JanDeDobbeleer/oh-my-posh/blob/v33.4.1/src/shell/scripts/omp.bash#L19-L23)) | oh-my-posh, coa súa `shell_integration` | oh-my-posh, con `pwd: osc7`; en WSL, a ruta de Windows ([`engine.go`](https://github.com/JanDeDobbeleer/oh-my-posh/blob/v33.4.1/src/prompt/engine.go#L137-L167)) |

**En meiga**, desde a 4.4 ([ADR 0035](adr/0035-a-integracion-de-bash.md)):

| Regra | Por que |
|---|---|
| `meiga.bash`, dentro de `meiga.exe`, en `%LOCALAPPDATA%\meiga`, coma `meiga.ps1`; e a súa ruta en `MEIGA_BASH`, que `WSLENV` (`/p`) traduce a Linux, no contorno de todas as tabs | Carga sempre o script da versión de meiga que corre, e un `wsl` aberto desde outra tab tamén |
| Unha liña ao final do `~/.bashrc`, que engade o propio script se o usuario o acepta (`bash "$MEIGA_BASH"`) | Fóra de meiga, ou coa integración apagada, non fai nada; a liña de ordes da tab non cambia |
| Un elemento ao final do `PROMPT_COMMAND`, en bash 5.1 ou máis novo | Ve o código de verdade, e despois dos temas, que reescriben o `PS1` |
| D co código só se bash executou unha orde, polo número de orde, `\#` | Nin C nin D para unha liña baleira, un comentario, Ctrl+C ou un erro de sintaxe, coma en PowerShell |
| OSC 7 con `file://`, o equipo e o cartafol codificados byte a byte | O escáner da 4.1 le `file://` ([§68](#68-o-cartafol-e-o-prompt-que-di-a-shell)); un ESC ou un BEL no nome dun cartafol non corta a secuencia |
| A e B arredor do `PS1`, e C ao final de `PS0`, sen `\[ \]`; as tres, rematadas en BEL | O *prompt* vese igual, e `PS0` non escribe 0x01 nin 0x02; e coa barra invertida de ST, `PS0` escaparía o `$` do que outra ferramenta engade despois, e o `PS1` sen edición de liña, o principio do *prompt* do usuario |
| `shell_integration = false` en `config.toml` | O mesmo interruptor ca PowerShell e cmd |

O código explícase en [Código › `shell-integration`](codigo/shell-integration.md).

## 72. O estado de cada tab noutros programas

**O que din as shells, e o que falta.** Coa integración das subfases 4.2–4.4, as catro shells din o seu cartafol, e PowerShell e bash tamén cando empeza e remata cada orde ([§68](#68-o-cartafol-e-o-prompt-que-di-a-shell)); cmd non escribe C nin D. Os títulos que deixan: PowerShell 7 e Windows PowerShell non dan ningún, pero despois dun programa de consola, coma `cmd /c`, a consola deixa a ruta do seu programa, `C:\Program Files\PowerShell\7\pwsh.exe`; cmd, mentres corre cada orde, tamén as internas, `C:\WINDOWS\system32\cmd.exe - <orde>`, e despois a súa ruta; e o `~/.bashrc` de Ubuntu pon `usuario@equipo: cartafol` en cada *prompt*. `wsl.exe --cd "<cartafol>"` arranca nun cartafol de Linux, tamén con espazos, acentos, `'` e `;`, pero non cunha `"`, que rompe a súa liña de ordes; nun que non existe, escribe `chdir(…) failed 2` e arranca en `/`. O equipo do OSC 7 de WSL é o nome de Windows, pero cada distribución pode ter outro ([`wsl-config.md`](https://github.com/MicrosoftDocs/WSL/blob/50342fc53e0f5ab857529ddb567b2ccec1774c9a/WSL/wsl-config.md#L63-L67)), e o RFC 8089 avisa de que un `file://` doutro equipo non é un arquivo local ([§3](https://www.rfc-editor.org/rfc/rfc8089.html#section-3)). E unha xanela de Win32 recibe `WM_CLOSE` co seu botón, Alt+F4 ou o menú da barra de tarefas, e `DefWindowProcW` destrúea; un programa que non lla pasa queda aberto ([`WM_CLOSE`](https://learn.microsoft.com/windows/win32/winmsg/wm-close)).

**Noutros programas:**

| | A copia e o cartafol | Ao pechar | O título de reserva |
|---|---|---|---|
| Windows Terminal 1.25 | Duplicar e reiniciar usan o último cartafol de OSC 9;9; as tabs novas, o do perfil ([`TerminalPage.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TerminalPage.cpp#L3673-L3695)). A un `wsl.exe` engádelle `--cd` ([`utils.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/types/utils.cpp#L1020-L1107)). Non comproba que o cartafol exista, porque en WSL podía deterse ([`TerminalPage.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TerminalPage.cpp#L1578-L1618)) | Pregunta ao pechar unha xanela con varias tabs, sen mirar as ordes (`confirmCloseAllTabs`, [`MTSMSettings.h`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/MTSMSettings.h#L38-L42)) | O nome do perfil ([`TerminalSettings.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsAppAdapterLib/TerminalSettings.cpp#L306-L316)) |
| WezTerm | Unha tab nova herda o cartafol se é do mesmo dominio; a un de WSL, con `--cd` ([`domain.rs`](https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/mux/src/domain.rs#L260-L303)) | Polos procesos: pregunta sempre, menos se só corren bash, cmd, pwsh ou powershell ([`skip_close_confirmation_for_processes_named.md`](https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/docs/config/lua/config/skip_close_confirmation_for_processes_named.md#L9-L32)) | O nome do programa en primeiro plano ([`localpane.rs`](https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/mux/src/localpane.rs#L445-L458)) |
| kitty 0.51 | `new_tab_with_cwd`, co cartafol que deu a shell no *prompt* ([`window.py`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/kitty/window.py#L154-L211)) | Conta as xanelas que non están no *prompt* (`confirm_os_window_close`, [`definition.py`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/kitty/options/definition.py#L2099-L2116)) | O nome do programa ([`window.py`](https://github.com/kovidgoyal/kitty/blob/v0.51.1/kitty/window.py#L252-L260)) |
| Ghostty 1.4 | As tabs, as xanelas e as divisións novas herdan o cartafol, e só os do equipo local ([`stream_handler.zig`](https://github.com/ghostty-org/ghostty/blob/v1.4.0/src/termio/stream_handler.zig#L1534-L1594)) | Pregunta se o cursor non está nun *prompt*, e sen integración, sempre (`confirm-close-surface`, [`Surface.zig`](https://github.com/ghostty-org/ghostty/blob/v1.4.0/src/Surface.zig#L993-L1012)) | A ruta enteira do cartafol, mentres o programa non dea título ([`stream_handler.zig`](https://github.com/ghostty-org/ghostty/blob/v1.4.0/src/termio/stream_handler.zig#L1591-L1607)) |
| VS Code 1.148 | `splitCwd`: `inherited` colle o cartafol que deu a shell ([`terminalInstance.ts`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/contrib/terminal/browser/terminalInstance.ts#L2414-L2428)) | Polos procesos fillos (`confirmOnKill`, [`terminalConfiguration.ts`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/contrib/terminal/common/terminalConfiguration.ts#L402-L423)) | O programa, e o nome do cartafol na descrición (`${cwdFolder}`, [`terminalConfiguration.ts`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/contrib/terminal/common/terminalConfiguration.ts#L21-L31)) |
| iTerm2 3.7 | Cada perfil escolle o persoal, un cartafol, ou o da sesión de antes ([`iTermInitialDirectory.m`](https://github.com/gnachman/iTerm2/blob/v3.7.9/sources/SessionCreation/iTermInitialDirectory.m#L79-L95)) | Sempre, nunca, ou se corre algo máis ca a shell | O programa; o cartafol, con `~`, se se escolle ([`iTermSessionTitleBuiltInFunction.m`](https://github.com/gnachman/iTerm2/blob/v3.7.9/sources/Language/BuiltInFunctions/iTermSessionTitleBuiltInFunction.m#L370-L408)) |

**En meiga**, desde a 4.5 ([ADR 0036](adr/0036-o-estado-de-cada-tab.md)):

| Regra | Por que |
|---|---|
| Cada tab garda o último cartafol deste equipo que deu a súa shell, tamén despois de rematar o seu programa: un de Windows (OSC 9;9), ou un de Linux (OSC 7) sen equipo, de `localhost` ou do primeiro equipo que deu a sesión | O reinicio necesítao despois do fin; un de SSH non é deste equipo |
| O `~` de Linux é onde empezou a shell dunha sesión de `wsl.exe` que empeza no persoal: o primeiro cartafol de OSC 7 que deu | Sen preguntarlle o `$HOME` a Linux, e aínda que dea outro cartafol antes do primeiro fotograma |
| A copia e o reinicio empezan nese cartafol: un de Windows, se o programa pode arrancar nel, para un programa que non é `wsl.exe`, o que proba o fío que crea o programa; un de Linux, coma `--cd`, sen comprobalo, para un `wsl.exe`; senón, no do perfil | `wsl.exe` comproba o seu; un de Windows que xa non está daría a copia coma un erro (2.7); e un de rede que non responde detería a xanela, se o probase ela |
| As tabs novas, no cartafol do seu perfil | Coma o Windows Terminal: só a copia e o reinicio son «esta tab outra vez» |
| Pechar tabs, ou a xanela, cando nalgunha a shell ten unha orde en marcha, pregunta antes, cunha soa caixa con OK e Cancel, e Cancel escollido | C sen D en PowerShell e bash; en cmd, o seu título `<cmd.exe> - <orde>`. O fin dun programa nunca pregunta |
| Un programa sen integración nunca pregunta | meiga non sabe se ten unha orde en marcha |
| Mentres o programa non dá título, ou dá só a súa ruta, a tab e a xanela mostran o nome do cartafol: o último anaco, `C:\` nunha raíz, `share` en `\\server\share`, `/` en Linux e `~` no persoal | As catro shells vense igual, e o nome cabe nunha tab |
| `WM_CLOSE` pregúntalle á xanela de meiga (`Handler::close_requested`) | O botón, Alt+F4 e a barra de tarefas tamén preguntan |

O código explícase en [Código › meiga › `tabs.rs`](codigo/meiga.md#cratesmeigasrctabsrs).

## 73. Os cartafoles noutros programas

**Como se le un cartafol en Windows.** Abrindo o cartafol e pedíndolle as súas entradas por bloques: cada rexistro trae o nome dunha entrada e os seus atributos, e, se é un punto de reanálise, coma unha ligazón ou un arquivo de OneDrive, a súa etiqueta, no lugar do tamaño dos atributos estendidos, que non pode ter ([MS-FSCC, `FileFullDirectoryInformation`](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fscc/e8d926d1-3a22-4654-be9c-58317a85540b)). `FindFirstFileExW` pídeas de 4 KiB en 4 KiB, ou de 64 KiB en 64 KiB con `FIND_FIRST_EX_LARGE_FETCH` ([`FINDEX_INFO_LEVELS`](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ne-minwinbase-findex_info_levels), e [Raymond Chen](https://devblogs.microsoft.com/oldnewthing/20131024-00/?p=2843)), e copia cada unha nun `WIN32_FIND_DATAW` de 592 bytes; `std::fs::read_dir`, de Rust, usa `FindFirstFileExW` sen `FIND_FIRST_EX_LARGE_FETCH` e fai ademais un `OsString` de cada nome ([`readdir`](https://github.com/rust-lang/rust/blob/1.100.0/library/std/src/sys/fs/windows.rs#L1219-L1283)); e `GetFileInformationByHandleEx` con `FileFullDirectoryInfo` enche un bloque do tamaño que se lle dá ([`GetFileInformationByHandleEx`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex)). Na 5.1, con bloques de 32 KiB, esta foi arredor de 1,6 veces máis rápida ca `FindFirstFileExW` e de dúas ca `read_dir`; cos de 64 KiB, máis lenta. En `C:\Windows\System32` manda o sistema de arquivos, e van case igual; e polas rutas de WSL, que van por 9P, a latencia de WSL. As rutas de máis de 260 caracteres precisan `\\?\` diante, que `std::fs` pon el só. Unha raíz non ten nin `.` nin `..`, así que nunha baleira, coma a dunha memoria USB nova, a primeira petición non atopa nada, e Windows responde que non atopou ningún arquivo, e non que xa non hai máis ([FastFAT, `dirctrl.c`](https://github.com/microsoft/Windows-driver-samples/blob/d49bb7d72f3651952b2b6e4ad28d14fe2247eb69/filesys/fastfat/dirctrl.c#L793-L812)): `std::fs` e .NET tómano coma un cartafol baleiro ([rust-lang/rust#120040](https://github.com/rust-lang/rust/issues/120040), [`FileSystemEnumerator.Windows.cs`](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Private.CoreLib/src/System/IO/Enumeration/FileSystemEnumerator.Windows.cs#L99-L110)). E un antivirus pode vixiar máis un programa chamado `explorer.exe`, o nome do Explorador: na 5.1, a primeira lectura dun exemplo tardou centos de veces máis con ese nome.

**A orde do Explorador.** O Explorador de Windows ordena coma `StrCmpLogicalW` ([`StrCmpLogicalW`](https://learn.microsoft.com/en-us/windows/win32/api/shlwapi/nf-shlwapi-strcmplogicalw)), e `CompareStringEx` con `SORT_DIGITSASNUMBERS` dá a mesma orde ([`CompareStringEx`](https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-comparestringex)), na lingua do usuario: primeiro os símbolos, despois os números polo seu valor (`file2` antes ca `file10`; cos mesmos valores, primeiro o que ten máis ceros diante: `001`, `01`, `1`) e despois as letras, sen distinguir maiúsculas; os acentos só desempatan (`cancion`, `canción`, `cancionero`); o `-` e o `'` non contan (`file1`, `file-1`, `file2`); e os números de máis de 19 cifras ordénanse mal. As claves de ordenación de `LCMapStringEx` dan a mesma orde, unha vez para cada nome ([`LCMapStringEx`](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-lcmapstringex)). Microsoft avisa de que esta orde pode cambiar noutra versión de Windows.

**Noutros programas:**

| | A orde | Os ocultos |
|---|---|---|
| O Explorador de Windows | Os cartafoles primeiro, coma `StrCmpLogicalW` | O atributo oculto, agochados por defecto; os ocultos de sistema, coma `desktop.ini`, teñen a súa propia opción ([`_SHCONTF`](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/ne-shobjidl_core-_shcontf)) |
| VS Code 1.148 | Os cartafoles primeiro, cos números polo seu valor (`Intl.Collator`), e cos mesmos valores, primeiro o máis curto ([`explorerViewer.ts`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/contrib/files/browser/views/explorerViewer.ts#L1450-L1468), [`comparers.ts`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/base/common/comparers.ts#L23-L59)) | Os da opción `files.exclude`, coma `.git` ([`files.contribution.ts`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/contrib/files/browser/files.contribution.ts#L169-L175)); os outros que empezan por punto vense |
| Yazi 26.9 | Os cartafoles primeiro, en orde alfabética, ou natural con `,n` ([`yazi-default.toml`](https://github.com/sxyazi/yazi/blob/v26.9.1/yazi-config/preset/yazi-default.toml#L6-L15)) | En Windows, os ocultos ou de sistema; nos outros, os que empezan por punto ([`kind.rs`](https://github.com/sxyazi/yazi/blob/v26.9.1/yazi-fs/src/cha/kind.rs#L20-L43)); agochados, e `.` móstraos |
| lf r42 | Natural, os cartafoles primeiro ([`doc.md`](https://github.com/gokcehan/lf/blob/r42/doc.md#L315-L320)) | En Windows, o atributo oculto; nos outros, os que empezan por punto ([`doc.md`](https://github.com/gokcehan/lf/blob/r42/doc.md#L264-L277)); agochados, e `zh` móstraos |
| ranger 1.9 | Natural, sen maiúsculas, os cartafoles primeiro ([`rc.conf`](https://github.com/ranger/ranger/blob/v1.9.4/ranger/config/rc.conf#L33-L37)) | Os que empezan por punto, e algúns de copia e de caché; `zh` móstraos |
| nnn 5.3 | Os cartafoles e as súas ligazóns primeiro; os números, se se escolle ([`nnn.c`](https://github.com/jarun/nnn/blob/v5.3/src/nnn.c#L3492-L3498)) | Os que empezan por punto |

Git para Windows marca oculto o cartafol `.git`, e os outros que empezan por punto non ([`core.hideDotFiles`](https://github.com/git/git/blob/v2.56.1/Documentation/config/core.adoc#L23-L27)).

**En meiga**, desde a 5.1 ([ADR 0037](adr/0037-a-listaxe-dos-cartafoles.md)):

| Regra | Por que |
|---|---|
| Le con `GetFileInformationByHandleEx` e `FileFullDirectoryInfo`, en bloques de 32 KiB, coa ruta con `\\?\` diante | A maneira máis rápida das medidas; e `\\?\`, para as rutas longas e os nomes que rematan nun punto ou nun espazo |
| Cada entrada leva o seu nome e se é cartafol, ligazón (pola súa etiqueta), oculta, ou cun nome que non é UTF-16 válido; nunca abre unha entrada | Abrir as entradas dun cartafol de OneDrive podería traelas da rede |
| A orde, a das claves de `LCMapStringEx` con `SORT_DIGITSASNUMBERS`, na lingua do usuario; os cartafoles primeiro; dúas claves iguais, polos nomes | A orde do Explorador, en todas as escrituras, sen táboas de Unicode en meiga |
| Ordena cunha ordenación por mestura propia, que non mestura as metades que xa están en orde | O sistema de arquivos dá as entradas case ordenadas: máis rápida e máis pequena ca as de Rust |
| Ocultos, os que teñen o atributo oculto, tamén os de sistema; agochados por defecto, e ao mostralos, todos; os que empezan por punto vense | Coma o Explorador; en Windows, `.github` ou `.vscode` non son ocultos |
| Un fío por lectura, que remata con ela; unha nova cancela a anterior, cada resposta leva o número da súa petición, e ao saír agárdase por todas | Ningún fío en repouso, e un cartafol que non responde só detén o seu |
| A listaxe chega enteira e ordenada, e mentres tanto o explorador mostra o que mostraba | A orde non cambia diante do usuario, e a selección non salta |

O código explícase en [Código › meiga-core](codigo/meiga-core.md) e [Código › meiga-win](codigo/meiga-win.md).

## 74. Os paneis de cartafoles noutros programas

**Onde van.** Os editores teñen o explorador nunha barra lateral á esquerda: VS Code abre o seu con Ctrl+Maiús+E ([`userinterface.md`](https://github.com/microsoft/vscode-docs/blob/8012cbd1f5704f82f0c4916839efcad26abe2468/docs/editing/getting-started/userinterface.md#L28-L44)), coma Zed ([`project-panel.md`](https://github.com/zed-industries/zed/blob/c7bb7fe2f8138f8c5fc4cd09a780833530aaea44/docs/src/project-panel.md#L8-L29), [`default-windows.json`](https://github.com/zed-industries/zed/blob/c7bb7fe2f8138f8c5fc4cd09a780833530aaea44/assets/keymaps/default-windows.json#L691-L700)), e Warp ten unha árbore na súa barra de ferramentas ([File Tree](https://docs.warp.dev/code/code-editor/file-tree/)). Os exploradores de terminal ocupan todo o panel: kitty, co seu escolledor ([`choose-files.rst`](https://github.com/kovidgoyal/kitty/blob/a3e20028ae4ebf322916980a3335df828e55416a/docs/kittens/choose-files.rst#L8-L44)), yazi, lf, ranger e nnn. As paletas, coma a de ordes de Windows Terminal ([`command-palette.md`](https://github.com/MicrosoftDocs/terminal/blob/886e4d1083adcf5d0ea6bd80a33d499a87b01da0/TerminalDocs/command-palette.md#L8-L14)) ou o Quick Open de VS Code, son unha caixa arriba no centro. Wave mostra os cartafoles nun bloque do seu mosaico ([`widgets.mdx`](https://github.com/wavetermdev/waveterm/blob/9f1c9670d407be3b93cf090319a63ef30bf54d0e/docs/docs/widgets.mdx#L53-L100)); WezTerm non ten explorador, só unha lista xenérica que configura o usuario ([`InputSelector.md`](https://github.com/wezterm/wezterm/blob/b65608c35ff43c8cc746945b48f1f6d96472e116/docs/config/lua/keyassignment/InputSelector.md#L10-L31)).

**As teclas e o rato:**

| | Entrar e subir | Ocultos e ler outra vez | Rato |
|---|---|---|---|
| O Explorador de Windows | Intro abre; Alt+↑ sobe; Retroceso volta atrás no historial ([atallos de teclado](https://support.microsoft.com/en-us/accessibility/windows/keyboard-shortcuts-in-windows)) | Ocultos no menú Ver; F5 | Dobre clic abre; migas de pan na ruta |
| Far Manager | Intro abre; Ctrl+RePáx sobe ([`FarEng.hlf.m4`](https://github.com/FarGroup/FarManager/blob/2519315020b14bc5a712e7276fb476defd3a733b/far/FarEng.hlf.m4#L350-L409)) | Ctrl+H; Ctrl+R | A roda despraza |
| Total Commander | Intro abre; Retroceso sobe | F2 le outra vez | Migas de pan que se poden premer ([capturas](https://www.ghisler.com/screenshots_new/en/09.html)) |
| kitty 0.45 | Tab entra, Maiús+Tab sobe, Intro acepta e insire a ruta | Lembra os ocultos | Un clic |
| yazi 26.9 | ← e → ([`keymap-default.toml`](https://github.com/sxyazi/yazi/blob/59fb32105725453098c544cc27eda3fd4db8dd20/yazi-config/preset/keymap-default.toml#L16-L42)); Intro abre cun programa | `.` | Un clic selecciona; a roda move a selección |
| lf r42 | ← e → ([`doc.md`](https://github.com/gokcehan/lf/blob/8b8780299a834a589c4bcfdc54e59164bef89c8b/doc.md#L408-L435)) | `zh`; Ctrl+R | Apagado por defecto |
| nnn 5.3 | ← e → ([`nnn.1`](https://github.com/jarun/nnn/blob/a93d0bd4c1871bc442165c792c1433984bd1cde5/nnn.1#L223-L255)) | `.` | Un clic selecciona, dobre abre; premer a ruta sobe |
| Wave | Alt+↑ sobe; Intro abre ([`preview-directory.tsx`](https://github.com/wavetermdev/waveterm/blob/9f1c9670d407be3b93cf090319a63ef30bf54d0e/frontend/app/view/preview/preview-directory.tsx#L586-L695)) | Un botón | Un clic selecciona, dobre abre |

**Mentres le.** Ningún mostra que le ao instante: VS Code pon a icona de carga nun nodo lento despois de 800 ms ([`asyncDataTree.ts`](https://github.com/microsoft/vscode/blob/8a54d5abd3a5a01a293ee60ec5686ce5e2caf6e8/src/vs/base/browser/ui/tree/asyncDataTree.ts#L1141-L1181)); ranger mostra `...`, e `not accessible` se falla ([`browsercolumn.py`](https://github.com/ranger/ranger/blob/4bd20bb023bcbaddb03a5bf6680817fc8a68d9e8/ranger/gui/widgets/browsercolumn.py#L62-L105)); yazi distingue «Loading…», «No items» e «Error: …» ([`current.lua`](https://github.com/sxyazi/yazi/blob/59fb32105725453098c544cc27eda3fd4db8dd20/yazi-plugin/preset/components/current.lua#L13-L24)); e Wave, unha capa «Cannot Read Directory» ([`preview-model.tsx`](https://github.com/wavetermdev/waveterm/blob/9f1c9670d407be3b93cf090319a63ef30bf54d0e/frontend/app/view/preview/preview-model.tsx#L227-L257)).

**En meiga**, desde a 5.2 ([ADR 0038](adr/0038-o-panel-do-explorador.md)):

| Regra | Por que |
|---|---|
| Un panel á esquerda, por riba do terminal, desde a barra ata abaixo, dun terzo do ancho entre 240 e 480 píxeles ao 100 % | Coma VS Code e Zed, co mesmo atallo; o terminal non cambia de tamaño, e debúxase á dereita sen redebuxar o panel |
| Abre no cartafol da tab: o último de Windows que deu a súa shell, ou onde empezou o seu programa | O cartafol onde traballa o usuario |
| As teclas: ↑↓, RePáx e AvPáx, Inicio e Fin; → e Intro entran; ←, Retroceso e Alt+↑ soben; Ctrl+H, ocultos; F5, ler outra vez; Esc pecha | As do plan, e as do Explorador e de Far |
| Un clic selecciona, o dobre entra; a roda despraza sen mover a selección; as partes da ruta levan aos seus cartafoles; a barra de desprazamento do terminal | Coma o Explorador e os de terminal con rato |
| Por riba das raíces, This PC, coas letras das unidades | Ir a outra unidade sen escribir |
| «Reading…» só despois de 0,3 segundos, sen animación | Nin escintila nos cartafoles rápidos, nin parece parado nos de rede |
| Modal coma o menú, pero non se pecha ao perder o foco nin ao cambiar o tamaño | As teclas non chegan ao programa, e a navegación non se perde |

O código explícase en [Código › meiga-core](codigo/meiga-core.md) e [Código › meiga](codigo/meiga.md).

## 75. Os filtros difusos noutros programas

**Casar as letras.** Un buscador difuso busca as letras do filtro en orde, con calquera cousa entre elas: `cfg` casa con `config.toml`. fzf ten dous algoritmos ([`algo.go`](https://github.com/junegunn/fzf/blob/4ed1e6e8ce1d92845c2639cd7a6c7d8246f46238/src/algo/algo.go#L8-L77)): a versión 1 busca o primeiro final onde caben todas as letras, e desde el, cara atrás, o principio máis próximo; a versión 2, coma o algoritmo de Smith–Waterman das secuencias de ADN, garda en cada letra do nome a mellor puntuación ata ela, e volta atrás desde a mellor para atopar as letras ([L722–741](https://github.com/junegunn/fzf/blob/4ed1e6e8ce1d92845c2639cd7a6c7d8246f46238/src/algo/algo.go#L722-L741)). As dúas puntúan igual ([L113–153](https://github.com/junegunn/fzf/blob/4ed1e6e8ce1d92845c2639cd7a6c7d8246f46238/src/algo/algo.go#L113-L153)): 16 puntos por letra, e unha bonificación ao principio dunha palabra (8; 9 despois de `/`, `,`, `:`, `;` ou `|`; e 10 ao principio ou despois dun espazo), nun signo (8), nunha maiúscula despois dunha minúscula ou nun díxito despois doutra cousa (7), e nas letras seguidas (polo menos 4); a primeira letra do filtro conta a súa dúas veces, e cada oco resta 3 polo primeiro carácter e 1 por cada un dos seguintes. A paleta de ordes do Windows Terminal ten a súa copia en C++ da versión 2 ([`fzf.cpp`](https://github.com/microsoft/terminal/blob/69c0cf8e1402938bec81ee57ff922596dc7e10f0/src/cascadia/fzf/fzf.cpp#L343-L431)), e Zed e Helix usan nucleo, que tamén busca o mellor xeito ([`lib.rs`](https://github.com/helix-editor/nucleo/blob/8c16d47cdfa9607d3e44df5f81c635c6f43c65ee/matcher/src/lib.rs#L107-L122)). VS Code ten o seu, cunhas regras parecidas ([`filters.ts`](https://github.com/microsoft/vscode/blob/9ae533a5ef3a6d11228aa7534e09f21b9373c917/src/vs/base/common/filters.ts#L896-L959)). Os exploradores de arquivos, coma lf, nnn e Total Commander, buscan por defecto as letras seguidas ([`nav.go`](https://github.com/gokcehan/lf/blob/8b8780299a834a589c4bcfdc54e59164bef89c8b/nav.go#L1742-L1763)); yazi e ranger, unha expresión regular; e Far, o principio do nome ([`fastfind.cpp`](https://github.com/FarGroup/FarManager/blob/92f1b0b88739be3a250adf24637ecc5b3ae9ab0b/far/fastfind.cpp#L184-L221)).

**Os acentos.** Unicode pode escribir `á` coma un só carácter (NFC) ou coma un `a` e un acento combinado (NFD); quitarlle as marcas á forma descomposta dá a letra base. fzf ten unha táboa propia das letras latinas, e Helix outra, pero só a usan cando a letra do filtro non leva acento: `cancion` atopa `canción`, e `canción` só atopa `canción` ([`normalize.go`](https://github.com/junegunn/fzf/blob/4ed1e6e8ce1d92845c2639cd7a6c7d8246f46238/src/algo/normalize.go#L175-L180), [`pattern.rs`](https://github.com/helix-editor/nucleo/blob/8c16d47cdfa9607d3e44df5f81c635c6f43c65ee/matcher/src/pattern.rs#L14-L78)). lf ignora sempre os acentos latinos, coa súa táboa ([`diacritics.go`](https://github.com/gokcehan/lf/blob/8b8780299a834a589c4bcfdc54e59164bef89c8b/diacritics.go#L3-L13)); yazi só xunta as formas NFC e NFD ([`normalizer.rs`](https://github.com/sxyazi/yazi/blob/702452740848795e917ab992ba64721b7d65cb84/yazi-fs/src/normalizer.rs#L138-L160)); e o Windows Terminal, VS Code e nnn non os ignoran.

**A orde e o resaltado.** fzf, a paleta do Windows Terminal, Zed e Helix ordenan pola puntuación, e seleccionan a mellor; os exploradores deixan a orde do cartafol: o de VS Code, yazi, lf, ranger e Total Commander. nnn, no seu modo difuso, pon os cartafoles primeiro e logo ordena ([`nnn.c`](https://github.com/jarun/nnn/blob/a93d0bd4c1871bc442165c792c1433984bd1cde5/src/nnn.c#L3538-L3594)). O Quick Open de VS Code pinta as letras que casan en negra e en azul (`#2AAAFF` no tema escuro, [`quickInput.css`](https://github.com/microsoft/vscode/blob/9ae533a5ef3a6d11228aa7534e09f21b9373c917/src/vs/platform/quickinput/browser/media/quickInput.css#L368-L372), [`listColors.ts`](https://github.com/microsoft/vscode/blob/9ae533a5ef3a6d11228aa7534e09f21b9373c917/src/vs/platform/theme/common/colors/listColors.ts#L81-L83)), e o seu explorador cun fondo detrás ([`views.css`](https://github.com/microsoft/vscode/blob/9ae533a5ef3a6d11228aa7534e09f21b9373c917/src/vs/workbench/browser/parts/views/media/views.css#L20-L24)).

**As teclas.** A paleta do Windows Terminal borra o texto co primeiro Esc e pecha co segundo ([`CommandPalette.cpp`](https://github.com/microsoft/terminal/blob/69c0cf8e1402938bec81ee57ff922596dc7e10f0/src/cascadia/TerminalApp/CommandPalette.cpp#L338-L359)); fzf e Helix pechan co primeiro. nnn borra o filtro ao entrar noutro cartafol ([`nnn.c`](https://github.com/jarun/nnn/blob/a93d0bd4c1871bc442165c792c1433984bd1cde5/src/nnn.c#L8613-L8626)), e yazi e lf lembran o de cada cartafol ([`cd.rs`](https://github.com/sxyazi/yazi/blob/702452740848795e917ab992ba64721b7d65cb84/yazi-actor/src/mgr/cd.rs#L37-L50)). Far non deixa escribir unha letra coa que non casaría ningunha entrada ([`filelist.cpp`](https://github.com/FarGroup/FarManager/blob/92f1b0b88739be3a250adf24637ecc5b3ae9ab0b/far/filelist.cpp#L3709-L3758)).

**En meiga**, desde a 5.3 ([ADR 0039](adr/0039-o-filtro-do-explorador.md)):

| Regra | Por que |
|---|---|
| As letras en orde, con ocos, e o mellor xeito de casalas, por programación dinámica, coas regras e os números de fzf | Atopar escribindo poucas letras, coa mellor entrada arriba, coma fzf, a paleta do Windows Terminal, Zed e Helix |
| Sen maiúsculas nin acentos, igual no filtro e nos nomes: unha táboa propia das letras latinas con marcas, tamén as do trazo (ø, ł), e as marcas soltas, fóra | «cancion» atopa «canción», e «canción» atopa «cancion», tamén nos nomes escritos en NFD |
| A mellor entrada arriba e seleccionada; as que puntúan igual, na orde do panel | As letras e Intro levan a ela; e na 5.4 mestúranse polo mesmo os resultados de máis abaixo |
| As letras que casan, en azul e en negra | Coma o Quick Open de VS Code |
| Unha fila para o filtro só mentres ten texto, coa conta das entradas | Sen quitarlles unha fila ás entradas mentres non se filtra |
| Esc borra o filtro, e sen el pecha; o filtro bórrase ao cambiar de cartafol | Coma a paleta do Windows Terminal e nnn |
| Menos de 16 ms por tecla con 5 000 entradas, nun *benchmark* que corre a CI | A porta da subfase |

O código explícase en [Código › meiga-core](codigo/meiga-core.md) e [Código › meiga](codigo/meiga.md).

## 76. As buscas recursivas noutros programas

**Percorrer unha vez ou en cada busca.** fzf, co seu percorrido propio, garda o que atopa nunha lista en memoria, e con cada tecla volta empezar o filtrado, non o percorrido ([`core.go`](https://github.com/junegunn/fzf/blob/4ed1e6e8ce1d92845c2639cd7a6c7d8246f46238/src/core.go#L199-L210), [`matcher.go`](https://github.com/junegunn/fzf/blob/4ed1e6e8ce1d92845c2639cd7a6c7d8246f46238/src/matcher.go#L58-L77)). Helix percorre unha vez, nun fío, e pasa os nomes a nucleo, que os filtra outra vez con cada tecla ([`mod.rs`](https://github.com/helix-editor/helix/blob/ffcec2edeb996a0169ca50e5d3e707cf1a1fb4b4/helix-term/src/ui/mod.rs#L228-L265)); e Telescope lanza unha soa orde, `rg --files` ou `fd`, e filtra o que deu ([`__files.lua`](https://github.com/nvim-telescope/telescope.nvim/blob/1e1bab730218eaf97fce743be3f56e51075928ac/lua/telescope/builtin/__files.lua#L280-L335)). O Quick Open de VS Code garda nunha caché o que percorreu `rg --files`, e úsaa outra vez mentres se escribe ([`ripgrepFileSearch.ts`](https://github.com/microsoft/vscode/blob/c1d88802ee93862e8227cc99c3bfbf7c6df5a8cb/src/vs/workbench/services/search/node/ripgrepFileSearch.ts#L18-L83), [`anythingQuickAccess.ts`](https://github.com/microsoft/vscode/blob/c1d88802ee93862e8227cc99c3bfbf7c6df5a8cb/src/vs/workbench/contrib/search/browser/anythingQuickAccess.ts#L706-L762)), e Zed busca no que mantén o seu explorador, que percorre en segundo plano ([`worktree.rs`](https://github.com/zed-industries/zed/blob/95da82609153baead930e68fd862219dccc39dc1/crates/worktree/src/worktree.rs#L1368-L1393)). En cambio, fd e ripgrep percorren en cada orde, con varios fíos ([`walk.rs`](https://github.com/sharkdp/fd/blob/c7b1b2ea368431541c30f230601a6ed2f3307e7b/src/walk.rs#L345-L400)), e broot fai outra vez a súa árbore en cada busca ([`browser_state.rs`](https://github.com/Canop/broot/blob/deed4752b19d72fbbc4f9f59cb58b9061ab13709/src/browser/browser_state.rs#L317-L332)). O Explorador de Windows busca no índice de Windows Search ([indexación](https://support.microsoft.com/en-us/windows/experience/performance-optimization/search-indexing-in-windows)), e Everything, nunha base de datos dos nomes, que fai coa táboa de arquivos de NTFS e mantén co seu diario de cambios, co seu servizo ou con permisos de administrador ([voidtools](https://www.voidtools.com/forum/viewtopic.php?p=33525#p33525)).

**O que saltan.** fzf salta `.git` e `node_modules`, e non le os `.gitignore` ([`options.go`](https://github.com/junegunn/fzf/blob/4ed1e6e8ce1d92845c2639cd7a6c7d8246f46238/src/options.go#L221-L225)); fd, ripgrep e Helix usan o *crate* `ignore`, cos `.gitignore`, os `.ignore` e os ocultos, que en Windows son os que empezan por un punto ou teñen o atributo de oculto ([`pathutil.rs`](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/crates/ignore/src/pathutil.rs#L41-L76)); e VS Code deixa fóra `.git`, `.svn`, `.hg` e `.jj`, e ao buscar, tamén `node_modules` ([`files.contribution.ts`](https://github.com/microsoft/vscode/blob/c1d88802ee93862e8227cc99c3bfbf7c6df5a8cb/src/vs/workbench/contrib/files/browser/files.contribution.ts#L169-L175), [`search.common.contribution.ts`](https://github.com/microsoft/vscode/blob/c1d88802ee93862e8227cc99c3bfbf7c6df5a8cb/src/vs/workbench/contrib/search/browser/search.common.contribution.ts#L26-L83)). fzf e Helix entran nas ligazóns, e miran os ciclos; fd e ripgrep, non.

**Cantos mostran, e como o din.** O Quick Open de VS Code mostra os 512 mellores ([`anythingQuickAccess.ts`](https://github.com/microsoft/vscode/blob/c1d88802ee93862e8227cc99c3bfbf7c6df5a8cb/src/vs/workbench/contrib/search/browser/anythingQuickAccess.ts#L569-L600)), Zed os 100 ([`file_finder.rs`](https://github.com/zed-industries/zed/blob/95da82609153baead930e68fd862219dccc39dc1/crates/file_finder/src/file_finder.rs#L1335-L1380)) e Telescope 250 ([`config.lua`](https://github.com/nvim-telescope/telescope.nvim/blob/1e1bab730218eaf97fce743be3f56e51075928ac/lua/telescope/config.lua#L797-L813)); a busca de VS Code para en 20 000, e avisa ([`searchView.ts`](https://github.com/microsoft/vscode/blob/c1d88802ee93862e8227cc99c3bfbf7c6df5a8cb/src/vs/workbench/contrib/search/browser/searchView.ts#L1965-L1967)). Helix mostra `(running) matched/total` mentres percorre ([`picker.rs`](https://github.com/helix-editor/helix/blob/ffcec2edeb996a0169ca50e5d3e707cf1a1fb4b4/helix-term/src/ui/picker.rs#L1080-L1097)), e Zed, un indicador mentres percorre o proxecto. Helix agarda como moito 30 ms polos primeiros nomes, e despois segue nun fío ([`mod.rs`](https://github.com/helix-editor/helix/blob/ffcec2edeb996a0169ca50e5d3e707cf1a1fb4b4/helix-term/src/ui/mod.rs#L269-L318)); fd garda a súa saída ata 100 ms antes de mostrala ([`walk.rs`](https://github.com/sharkdp/fd/blob/c7b1b2ea368431541c30f230601a6ed2f3307e7b/src/walk.rs#L195-L242)); e broot para ao redor dos 900 ms, se xa enche unha pantalla ([`builder.rs`](https://github.com/Canop/broot/blob/deed4752b19d72fbbc4f9f59cb58b9061ab13709/src/tree_build/builder.rs#L310-L378)).

**A prioridade.** Microsoft recomenda o modo de fondo, `THREAD_MODE_BACKGROUND_BEGIN`, que o fío pon el mesmo, para o traballo de fondo que le o disco: baixa as prioridades do procesador, do disco e da memoria; `THREAD_PRIORITY_LOWEST` e `THREAD_PRIORITY_IDLE` só baixan a do procesador ([`SetThreadPriority`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setthreadpriority)). Ningún dos programas de enriba di que o use.

**En meiga**, desde a 5.4 ([ADR 0040](adr/0040-a-busca-recursiva-do-explorador.md)):

| Regra | Por que |
|---|---|
| Coa primeira letra, un fío percorre os cartafoles de debaixo, en anchura, e garda os nomes; cada tecla filtra o gardado e o que chega | Coma fzf, Helix, VS Code e Zed: as letras seguintes non agardan polo disco, e o máis próximo chega antes |
| Casa o nome, co algoritmo do filtro, e o cartafol só se mostra | De 4 a 7 veces máis barato ca a ruta enteira |
| Mesturados coas entradas do cartafol pola puntuación, os 1 000 mellores, e a conta, de todos | A mellor arriba, veña de onde veña, coma deixou preparado a 5.3 |
| 10 cartafoles de fondo, 100 000 entradas e 5 segundos | Un custo coñecido; o «+» da conta di cando paran |
| Salta `.git`, `.hg`, `.jj`, `.svn`, `.vs`, `bin`, `node_modules`, `obj` e `target`, que `config.toml` cambia; os ocultos, sen Ctrl+H; e non entra nas ligazóns nin nos cartafoles que están na nube | Os cartafoles grandes que case nunca se buscan, e nada dúas veces nin sen fin |
| O modo de fondo de Windows | Non molesta ao que fai o usuario, tampouco no disco |
| «N of M…» mentres busca, «+» se para nun límite, e «Searching…» sen nada que case aínda | Coma o `(running) matched/total` de Helix, sen animación |

O código explícase en [Código › meiga-core](codigo/meiga-core.md), [Código › meiga-win](codigo/meiga-win.md) e [Código › meiga](codigo/meiga.md).

## 77. Levar a shell a un cartafol noutros programas

**Cando escriben.** VS Code, para correr unha orde no terminal, agarda o *prompt* que lle di a integración da shell, ou un tempo; se non hai integración, ou se a liña xa ten texto, manda Ctrl+C, agarda 100 ms e escribe a orde; para escribir só, `sendText`, non baleira nada ([`terminalInstance.ts`](https://github.com/microsoft/vscode/blob/5a00014003d14da9c50fe33be1df567a3aaac4f7/src/vs/workbench/contrib/terminal/browser/terminalInstance.ts#L1021-L1076), [o Ctrl+C](https://github.com/microsoft/vscode/blob/5a00014003d14da9c50fe33be1df567a3aaac4f7/src/vs/workbench/contrib/terminal/browser/terminalInstance.ts#L1419-L1435)). Midnight Commander leva a súa subshell ao cartafol do panel só cando está no *prompt*, que lle di un gancho do *prompt* por un tubo ([`panel.c`](https://github.com/MidnightCommander/mc/blob/fc7e0bc5a5ed7a86fd770f48d790a9e9eb7086f5/src/filemanager/panel.c#L3376-L3395), [`common.c`](https://github.com/MidnightCommander/mc/blob/fc7e0bc5a5ed7a86fd770f48d790a9e9eb7086f5/src/subshell/common.c#L1556-L1581)); antes baleira a liña con Ctrl+E e Ctrl+U, se garda o que se escribira, ou con Ctrl+C, e agarda ([`common.c`](https://github.com/MidnightCommander/mc/blob/fc7e0bc5a5ed7a86fd770f48d790a9e9eb7086f5/src/subshell/common.c#L1575-L1585)). O Windows Terminal escribe as rutas que se soltan nel coma un pegado, sen mirar se hai un programa na pantalla alternativa ([`ControlCore.cpp`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/cascadia/TerminalControl/ControlCore.cpp#L1468-L1483)), e o `send-text` de kitty tampouco a mira ([`send_text.py`](https://github.com/kovidgoyal/kitty/blob/47caef8823e8ac32653eba950121a6a6104f3f79/kitty/rc/send_text.py#L249-L263)). A pantalla alternativa acéndese cos modos 47, 1047 e 1049 ([`InputHandler.ts`](https://github.com/xtermjs/xterm.js/blob/196f7bca6f8c60137c8ee7dbfdbb7859c5b2fe7b/src/common/InputHandler.ts#L2014-L2028)), pero un programa tamén pode ler as teclas na principal: só as marcas da integración, coma as que usa VS Code, din que a shell está no *prompt* ([a integración da shell](https://code.visualstudio.com/docs/terminal/shell-integration)).

**Unha tab nova, ou ao saír.** O «Open in Integrated Terminal» do explorador de VS Code abre un terminal novo co cartafol coma `cwd`, e non lle manda `cd` a ningunha shell ([`externalTerminal.contribution.ts`](https://github.com/microsoft/vscode/blob/5a00014003d14da9c50fe33be1df567a3aaac4f7/src/vs/workbench/contrib/externalTerminal/browser/externalTerminal.contribution.ts#L54-L78)); Zed abre unha shell nova no cartafol, ou no do arquivo ([`project_panel.rs`](https://github.com/zed-industries/zed/blob/9790dd1aee86f8dd2caf07fbeaa3233e759aaaa7/crates/project_panel/src/project_panel.rs#L4229-L4255), [`terminal_panel.rs`](https://github.com/zed-industries/zed/blob/9790dd1aee86f8dd2caf07fbeaa3233e759aaaa7/crates/terminal_view/src/terminal_panel.rs#L624-L644)); e Wave, un terminal novo desde o menú dun cartafol, mentres Intro abre o elemento ([`widgets.mdx`](https://github.com/wavetermdev/waveterm/blob/9f1c9670d407be3b93cf090319a63ef30bf54d0e/docs/docs/widgets.mdx#L58-L64), [o menú](https://github.com/wavetermdev/waveterm/blob/9f1c9670d407be3b93cf090319a63ef30bf54d0e/docs/docs/widgets.mdx#L98-L104)). O Windows Terminal abre as tabs novas e as copias no seu cartafol inicial, e a un `wsl.exe` pásallo en `--cd "…"`, salvo que xa leve `--cd` ou `~` ([`utils.cpp`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/types/utils.cpp#L1020-L1092)); a copia colle o cartafol que dixo a shell ([`TerminalPage.cpp`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/cascadia/TerminalApp/TerminalPage.cpp#L3676-L3689)). yazi, lf, ranger e nnn non escriben nunha shell en marcha: un envoltorio na shell de fóra cambia o seu cartafol cando saen ([yazi](https://yazi-rs.github.io/docs/quick-start/), [`lfcd.sh`](https://github.com/gokcehan/lf/blob/8b8780299a834a589c4bcfdc54e59164bef89c8b/etc/lfcd.sh#L17-L20), [`shell_automatic_cd.sh`](https://github.com/ranger/ranger/blob/4bd20bb023bcbaddb03a5bf6680817fc8a68d9e8/examples/shell_automatic_cd.sh#L13-L19), [`nnn.h`](https://github.com/jarun/nnn/blob/a93d0bd4c1871bc442165c792c1433984bd1cde5/src/nnn.h#L285-L292)); e Tabby e Warp non mandan `cd` desde os seus paneis ([`sftpPanel.component.ts`](https://github.com/Eugeny/tabby/blob/4f0654da4b95ed5b68a34abd09e15d268535c82d/tabby-ssh/src/components/sftpPanel.component.ts#L171-L184), [a árbore de Warp](https://docs.warp.dev/code/code-editor/file-tree/)).

**A tecla que baleira a liña.** No PSReadLine, Esc é *RevertLine* no modo Windows, o de por defecto, pero un prefixo de atallos no Emacs, e o paso ao modo de ordes no Vi; Ctrl+C é *CopyOrCancelLine* no Windows e no Emacs, e *CancelLine* no Vi ([`KeyBindings.cs`](https://github.com/PowerShell/PSReadLine/blob/a2d143f78904f8a954f8d4b055e55ceca6939bfc/PSReadLine/KeyBindings.cs#L177-L205), [Emacs](https://github.com/PowerShell/PSReadLine/blob/a2d143f78904f8a954f8d4b055e55ceca6939bfc/PSReadLine/KeyBindings.cs#L267-L330), [`KeyBindings.vi.cs`](https://github.com/PowerShell/PSReadLine/blob/a2d143f78904f8a954f8d4b055e55ceca6939bfc/PSReadLine/KeyBindings.vi.cs#L56-L79)). *RevertLine* pecha antes unha lista de predicións, e Ctrl+C copia, e non cancela, se hai texto seleccionado; *CancelLine* deixa o texto á vista, escribe `^C` en vermello e volta ao *host*, que mostra outro *prompt* ([`BasicEditing.cs`](https://github.com/PowerShell/PSReadLine/blob/a2d143f78904f8a954f8d4b055e55ceca6939bfc/PSReadLine/BasicEditing.cs#L55-L97), [`Prediction.cs`](https://github.com/PowerShell/PSReadLine/blob/a2d143f78904f8a954f8d4b055e55ceca6939bfc/PSReadLine/Prediction.cs#L472-L492), [`KillYank.cs`](https://github.com/PowerShell/PSReadLine/blob/a2d143f78904f8a954f8d4b055e55ceca6939bfc/PSReadLine/KillYank.cs#L710-L723)). Windows PowerShell 5.1 trae o PSReadLine 2.0.0 ([a súa documentación](https://learn.microsoft.com/en-us/powershell/module/psreadline/about/about_psreadline?view=powershell-5.1)), e o PSReadLine non pide o *bracketed paste* ([issue 1471](https://github.com/PowerShell/PSReadLine/issues/1471)). En cmd, Esc baleira a liña, ou pecha a lista do historial se está aberta, e Ctrl+C remata a lectura ([`readDataCooked.cpp`](https://github.com/microsoft/terminal/blob/7c07af94372b8454a5fcf6f5decce74f8d2e7c41/src/host/readDataCooked.cpp#L534-L546), [Ctrl+C](https://github.com/microsoft/terminal/blob/7c07af94372b8454a5fcf6f5decce74f8d2e7c41/src/host/readDataCooked.cpp#L1574-L1578)). En readline, Ctrl+U mata só o que hai antes do cursor, e `kill-whole-line` non ten tecla ([as ordes que matan](https://www.gnu.org/software/bash/manual/html_node/Commands-For-Killing.html)); e no modo Vi, Esc pasa ao modo de ordes, e Ctrl+E é outra cousa ([o modo Vi](https://www.gnu.org/software/bash/manual/html_node/Readline-vi-Mode.html), [`vi_keymap.c`](https://github.com/gnu-mirror-unofficial/readline/blob/5263c0d88064fda96292335d12eec1733f91cdc9/vi_keymap.c#L312-L342)). Ademais, o ConPTY pode ler un Esc seguido doutro carácter coma Alt e ese carácter ([`InputStateMachineEngine.cpp`](https://github.com/microsoft/terminal/blob/7c07af94372b8454a5fcf6f5decce74f8d2e7c41/src/terminal/parser/InputStateMachineEngine.cpp#L313-L337)).

**As comiñas.** VS Code, ao soltar unha ruta con espazos ou apóstrofos nunha PowerShell, escribe `& '…'`, unha orde, e o seu selector de cartafoles recentes pon `cd` diante ([`terminalEnvironment.ts`](https://github.com/microsoft/vscode/blob/5a00014003d14da9c50fe33be1df567a3aaac4f7/src/vs/workbench/contrib/terminal/common/terminalEnvironment.ts#L338-L386), [`terminalRunRecentQuickPick.ts`](https://github.com/microsoft/vscode/blob/5a00014003d14da9c50fe33be1df567a3aaac4f7/src/vs/workbench/contrib/terminalContrib/history/browser/terminalRunRecentQuickPick.ts#L351-L365)); en POSIX usa `'\''`, pero quita algúns caracteres, e en WSL traduce as rutas con `wslpath` ([`terminalEnvironment.ts`](https://github.com/microsoft/vscode/blob/5a00014003d14da9c50fe33be1df567a3aaac4f7/src/vs/platform/terminal/common/terminalEnvironment.ts#L30-L40), [`ptyService.ts`](https://github.com/microsoft/vscode/blob/5a00014003d14da9c50fe33be1df567a3aaac4f7/src/vs/platform/terminal/node/ptyService.ts#L519-L546)). O Windows Terminal traduce as rutas que se soltan segundo `pathTranslationStyle`, coma `/mnt/c` con `wsl`, entre comiñas simples con `'\''`; sen traducir, van entre comiñas dobres só se teñen un espazo; e varias, separadas por espazos, sen espazo ao final ([`TermControl.cpp`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/cascadia/TerminalControl/TermControl.cpp#L93-L146), [`pathTranslationStyle`](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/profile-advanced#path-translation)); a raíz das unidades en WSL cámbiaa `wsl.conf` ([a configuración de WSL](https://learn.microsoft.com/en-us/windows/wsl/wsl-config)). Midnight Commander escribe ` cd $'…'`, cun espazo diante, para que non quede no historial co `HISTCONTROL=ignoreboth` que pon ([`common.c`](https://github.com/MidnightCommander/mc/blob/fc7e0bc5a5ed7a86fd770f48d790a9e9eb7086f5/src/subshell/common.c#L1351-L1389)). PowerShell toma por comiñas simples tamén U+2018, U+2019, U+201A e U+201B, e dobradas, conserva as cinco ([`CharTraits.cs`](https://github.com/PowerShell/PowerShell/blob/a9cd0454d4d8e47d158b36b913dd3b73638ed01c/src/System.Management.Automation/engine/parser/CharTraits.cs#L263-L272), [`tokenizer.cs`](https://github.com/PowerShell/PowerShell/blob/a9cd0454d4d8e47d158b36b913dd3b73638ed01c/src/System.Management.Automation/engine/parser/tokenizer.cs#L2322-L2338)), e `-LiteralPath` non le `[` e `]` coma comodíns ([`Set-Location`](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.management/set-location?view=powershell-5.1)). En cmd, as comiñas non paran `%VAR%`, nin `!VAR!` coa expansión atrasada ([`cd`](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cd), [`cmd`](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cmd)), pero un `^%` fóra delas, coma en `"^%"`, si; e `cd` non vai a unha ruta de rede, á que `pushd` monta unha unidade temporal ([`pushd`](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/pushd)). En bash, entre comiñas simples nada é especial ([as comiñas simples](https://www.gnu.org/software/bash/manual/html_node/Single-Quotes.html)), e readline 8.1 acende o *bracketed paste* por defecto ([readline 8.1](https://lists.gnu.org/archive/html/info-gnu/2020-12/msg00002.html)).

**En meiga**, desde a 5.5 ([ADR 0041](adr/0041-as-accions-do-explorador.md)):

| Regra | Por que |
|---|---|
| Escribe só despois dun B no que a integración de meiga di a súa shell (`133;B;meiga=…`), sen orde en marcha nin pantalla alternativa; e en cmd, co seu título propio | Coma Midnight Commander: só a shell que le a liña pode dicir que está no *prompt*, e cal é; e cmd non di cando corre unha orde máis ca co seu título |
| Ctrl+C, se se escribiu algo desde B, e o `cd` co *prompt* seguinte, como moito en 2 s | Cancela nas tres shells e en todos os modos; e o *prompt* novo di cando, mellor ca un tempo fixo |
| `Set-Location -LiteralPath '…'`, `cd /d "…"`, con `"^%"`, ou `pushd` nas rutas de rede, e `cd '…'` | As comiñas de cada shell, sen comodíns nin variábeis |
| Ningunha ruta cun carácter que Windows non deixa nos nomes, coma `"` | Un cartafol que vén da saída dun programa non pode pechar as comiñas |
| A ruta dun arquivo, sempre entre comiñas, sen espazo despois | Coma o Windows Terminal, e sen executar nada |
| Ctrl+Intro, unha tab nova co perfil da tab, e `--cd` para WSL | Coma Zed, Wave, VS Code e o Windows Terminal: vale sempre |
| `/mnt/c` para o bash de WSL; as outras rutas, na 5.6 | Coma o `pathTranslationStyle` `wsl` do Windows Terminal |

O código explícase en [Código › meiga-core](codigo/meiga-core.md), [Código › meiga-win](codigo/meiga-win.md) e [Código › meiga](codigo/meiga.md).

## 78. As rutas de WSL noutros programas

**O cartafol e a distribución da shell.** O Windows Terminal 1.25 le o OSC 9;9 de ConEmu, cunha ruta de Windows ([`adaptDispatch.cpp`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/terminal/adapter/adaptDispatch.cpp#L3595-L3616)), e non OSC 7: decidiuse que era mala idea pola compatibilidade con WSL ([`OutputStateMachineEngine.cpp`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/terminal/parser/OutputStateMachineEngine.cpp#L867-L870)). A súa rama `main`, sen publicar, xa le OSC 7, coa función de Windows que converte un URL `file:` nunha ruta de MS-DOS ([`adaptDispatch.cpp`](https://github.com/microsoft/terminal/blob/69aede5a3f336606336cb0bbee758559a2680221/src/terminal/adapter/adaptDispatch.cpp#L2631-L2641), [`utils.cpp`](https://github.com/microsoft/terminal/blob/69aede5a3f336606336cb0bbee758559a2680221/src/types/utils.cpp#L1254-L1271), [`PathCreateFromUrlW`](https://learn.microsoft.com/en-us/windows/win32/api/shlwapi/nf-shlwapi-pathcreatefromurlw)). VS Code 1.149 colle só a ruta do URL do OSC 7, sen mirar o equipo ([`shellIntegrationAddon.ts`](https://github.com/microsoft/vscode/blob/fd90a6deb021003d28f232fd2199a70348aa3d28/src/vs/platform/terminal/common/xterm/shellIntegrationAddon.ts#L716-L739)); e WezTerm 20240203 garda o URL, e para unha tab nova no mesmo dominio usa só a súa ruta ([`performer.rs`](https://github.com/wezterm/wezterm/blob/5046fc225992db6ba2ef8812743fadfdfe4b184a/term/src/terminalstate/performer.rs#L918-L923), [`lib.rs`](https://github.com/wezterm/wezterm/blob/5046fc225992db6ba2ef8812743fadfdfe4b184a/mux/src/lib.rs#L1129-L1160)). Dentro de cada distribución, o init de WSL 3.0.5 pon o nome da distribución en `WSL_DISTRO_NAME` ([`config.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/config.cpp#L880-L887)). En WSL 2, o nome do equipo é o de DNS de Windows ([`WslCoreVm.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/windows/service/exe/WslCoreVm.cpp#L603), [`filesystem.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/windows/common/filesystem.cpp#L896-L906), [`GetComputerNameExW`](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getcomputernameexw)), ou o de `[network] hostname` en `/etc/wsl.conf` ([a configuración de WSL](https://learn.microsoft.com/en-us/windows/wsl/wsl-config#network-settings)), limpo: letras, números, guións e un punto, coas súas maiúsculas, ata 64 caracteres ([`config.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/config.cpp#L775-L811), [`stringshared.h`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/shared/inc/stringshared.h#L409-L466)); o nome NetBIOS, o que dá `GetComputerName`, ten como moito 15 ([`GetComputerNameW`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getcomputernamew), [os nomes NetBIOS](https://learn.microsoft.com/en-us/troubleshoot/windows-server/active-directory/naming-conventions-for-computer-domain-site-ou#netbios-computer-names)).

**Traducir as rutas.** O Windows Terminal traduce as rutas que se soltan nel segundo `pathTranslationStyle`: `none`, o de por defecto, `wsl`, `cygwin`, `msys2` ou `mingw` ([`pathTranslationStyle`](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/profile-advanced#path-translation)); os perfís que fai para WSL levan `wsl` ([`WslDistroGenerator.cpp`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/cascadia/TerminalSettingsModel/WslDistroGenerator.cpp#L62-L83)). Con `wsl`, `C:\x` é sempre `/mnt/c/x`; de `\\wsl.localhost\<distribución>\…` e de `\\wsl$\…` quita o prefixo e a distribución, sexa ou non a da shell; e unha ruta de rede queda en `//servidor/recurso/…` ([`TermControl.cpp`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/cascadia/TerminalControl/TermControl.cpp#L93-L157)). O prefixo só vale en minúsculas, porque `til::starts_with` distingue maiúsculas ([`string.h`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/inc/til/string.h#L101-L116)). VS Code pregúntalle a `wslpath`, cun `wsl.exe -e wslpath` para cada ruta, e `wslpath -w` no outro sentido, sen `-d`: na distribución por defecto, que pode non ser a da shell ([`ptyService.ts`](https://github.com/microsoft/vscode/blob/fd90a6deb021003d28f232fd2199a70348aa3d28/src/vs/platform/terminal/node/ptyService.ts#L519-L572), [a distribución por defecto](https://learn.microsoft.com/en-us/windows/wsl/basic-commands#set-default-linux-distribution)); e para mostrar no Explorador un arquivo dunha xanela conectada a WSL, fai `\\wsl$\<distribución>\…` ([`fileCommands.ts`](https://github.com/microsoft/vscode/blob/fd90a6deb021003d28f232fd2199a70348aa3d28/src/vs/workbench/contrib/files/electron-browser/fileCommands.ts#L31-L53)). `wslpath` busca primeiro unha montaxe de DrvFs ou de Plan 9 en `/proc/self/mountinfo` ([`util.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/util.cpp#L3062-L3075), [`mountutil.h`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/mountutil/mountutil.h#L4-L5)), e se non a hai, usa `\\wsl.localhost\` e a distribución de `WSL_DISTRO_NAME` ([o prefixo](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/util.cpp#L3176-L3207)); cara a Linux, colle `\\wsl.localhost\` e `\\wsl$\` coa súa distribución, sen distinguir maiúsculas, e falla con outra, ou cunha ruta de rede sen montaxe ([o outro sentido](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/util.cpp#L3208-L3238)); e cara a Windows, por defecto, segue antes as ligazóns, con `realpath` ([`wslpath.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/wslpath.cpp#L428), [o `realpath`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/wslpath.cpp#L583-L616)). WSL monta as unidades en `/mnt/`, salvo que `[automount] root` diga outra raíz, ou que `enabled=false` as apague ([a configuración de WSL](https://learn.microsoft.com/en-us/windows/wsl/wsl-config#automount-settings)). E os caracteres que Windows non deixa nos nomes, de 0x01 a 0x1F e `" * : < > ? \ |`, van coma U+F000 máis o carácter, coa convención de DrvFs, que tamén usa `wslpath`; e ao revés, só eses ([`escape.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/escape.cpp#L20-L163), [o escape](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/escape.cpp#L196-L253), [ao revés](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/escape.cpp#L298-L340)).

**Abrir unha tab nun cartafol de WSL.** A copia dunha tab do Windows Terminal colle o cartafol que dixo a shell co OSC 9;9 ([`TerminalPage.cpp`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/cascadia/TerminalApp/TerminalPage.cpp#L3676-L3689)), e a un `wsl.exe` pásallo en `--cd "…"`, con `\` nas rutas `//wsl$/…` e `//wsl.localhost/…` ([`utils.cpp`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/types/utils.cpp#L1074-L1092)): dun bash que só di OSC 7, a copia non vai ao seu cartafol. Os perfís de WSL do Windows Terminal saen do rexistro, sen as distribucións de Docker e de Rancher, e lanzan `wsl.exe -d <nome>` ([`WslDistroGenerator.cpp`](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/cascadia/TerminalSettingsModel/WslDistroGenerator.cpp#L62-L105), [o rexistro](https://github.com/microsoft/terminal/blob/f88b209f1e57e1d8ca35977260c3cddacccaeb31/src/cascadia/TerminalSettingsModel/WslDistroGenerator.cpp#L107-L229)). WezTerm fai un dominio para cada distribución que dá `wsl.exe -l -v` ([`wsl.rs`](https://github.com/wezterm/wezterm/blob/5046fc225992db6ba2ef8812743fadfdfe4b184a/config/src/wsl.rs#L18-L57)), e abre as súas tabs con `wsl.exe --distribution <d> --cd <ruta>` ([`domain.rs`](https://github.com/wezterm/wezterm/blob/5046fc225992db6ba2ef8812743fadfdfe4b184a/mux/src/domain.rs#L260-L289)). `wsl.exe --cd` colle `~`, unha ruta de Linux absoluta ou unha de Windows absoluta ([a súa axuda](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/localization/strings/en-US/Resources.resw#L419-L424)); cunha de Windows, `wsl.exe` entra nela el mesmo, con `SetCurrentDirectoryW`, e falla se non pode ([`WslClient.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/windows/common/WslClient.cpp#L208-L227)), e despois init tradúcea coma `wslpath`: a dunha distribución que non é a súa non se traduce, e a shell empeza no cartafol persoal ([`init.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/init.cpp#L1022-L1041), [o cartafol persoal](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/init.cpp#L846-L874)); e se o `chdir` de Linux falla, segue igual. Files 4.3, se o Windows Terminal é o terminal por defecto, abre `wt.exe -d <ruta>`, coa ruta de Windows, tamén nos cartafoles de WSL ([`OpenTerminalAction.cs`](https://github.com/files-community/Files/blob/cbfb4ba54a89632fbceb82ea94ada60a9bae3737/src/Files.App/Actions/Open/OpenTerminalAction.cs#L77-L99)).

**As distribucións e o 9P.** WSL garda as distribucións de cada usuario no rexistro, en `HKCU\Software\Microsoft\Windows\CurrentVersion\Lxss\{GUID}`, co nome en `DistributionName`, e a por defecto en `DefaultDistribution`, un GUID ([`wslservice.idl`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/windows/service/inc/wslservice.idl#L148), [`DistributionRegistration.h`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/windows/service/exe/DistributionRegistration.h#L91-L106), [`DistributionRegistration.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/windows/service/exe/DistributionRegistration.cpp#L119-L136)). Files 4.3 lista as distribucións de alí, porque abrir `\\wsl$\<distribución>` a arrancaría ([`WSLDistroManager.cs`](https://github.com/files-community/Files/blob/cbfb4ba54a89632fbceb82ea94ada60a9bae3737/src/Files.App/Utils/Global/WSLDistroManager.cs#L26-L61)), e le os seus cartafoles con `FindExInfoBasic` e `FIND_FIRST_EX_LARGE_FETCH`, coma os outros, pero sen a autenticación dos da rede ([`ShellViewModel.cs`](https://github.com/files-community/Files/blob/cbfb4ba54a89632fbceb82ea94ada60a9bae3737/src/Files.App/ViewModels/ShellViewModel.cs#L2277-L2325)). Os arquivos dunha distribución están en `\\wsl$\<distribución>` desde a compilación 18342 de Windows, e en `\\wsl.localhost\…` desde a 21354, que substituíu o `\\wsl` da 20175 para non chocar cun equipo da rede chamado `wsl`; `\\wsl$` segue valendo ([a 18342](https://learn.microsoft.com/en-us/windows/wsl/release-notes#build-18342), [a 20175](https://learn.microsoft.com/en-us/windows/wsl/release-notes#build-20175), [a 21354](https://learn.microsoft.com/en-us/windows/wsl/release-notes#build-21354)). Cada distribución, de WSL 1 ou de WSL 2, ten un servidor de Plan 9 en Linux, e o redirector `p9rdr.sys` rexistra os dous prefixos; entrar nunha distribución arráncaa ([`plan9.md`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/doc/docs/technical-documentation/plan9.md#L3-L17)), e o acceso vai co usuario por defecto da distribución ([`WslCoreInstance.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/windows/service/exe/WslCoreInstance.cpp#L561-L568)), que pode non ser o da shell. O servidor denega as montaxes de DrvFs, de 9P e de virtiofs, coma a de `/mnt/c`, e as probas de WSL compróbano ([`p9file.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/plan9/p9file.cpp#L242-L258), [`Plan9Tests.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/test/windows/wsl/Plan9Tests.cpp#L284-L307)); ao listar un cartafol, dá os atributos de cada entrada sen seguir as ligazóns ([a listaxe](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/plan9/p9file.cpp#L587-L626)); e cada operación cruza a máquina virtual: nas medidas dun usuario, percorrer 3 000 arquivos levou 104 ms por `\\wsl.localhost`, e 4 ms dentro de WSL ([microsoft/WSL#41480](https://github.com/microsoft/WSL/issues/41480)). En Linux, `ls` non mostra os nomes que empezan por punto, salvo con `-a` ([`ls`](https://www.gnu.org/software/coreutils/manual/html_node/Which-files-are-listed.html)).

**systemd e `/tmp`.** Con `[boot] systemd=true` en `/etc/wsl.conf`, WSL arranca systemd coma o proceso 1 da distribución ([a configuración de WSL](https://learn.microsoft.com/en-us/windows/wsl/wsl-config#boot-settings), [`init.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/init.cpp#L2365-L2368)), e o Ubuntu que instala `wsl --install` tráeo acendido ([systemd en WSL](https://learn.microsoft.com/en-us/windows/wsl/systemd)); pero agarda pola primeira sesión, para non facer todo o arranque cando a distribución arranca porque se entrou en `\\wsl.localhost` ([`init.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/init.cpp#L2453-L2462)). Ao arrancar, systemd 255 corre `systemd-tmpfiles --create --remove --boot` ([`systemd-tmpfiles-setup.service`](https://github.com/systemd/systemd/blob/387a14a7b67b8b76adaed4175e14bb7e39b2f738/units/systemd-tmpfiles-setup.service#L10-L24)), e `--remove` baleira os cartafoles marcados con `D` ([`tmpfiles.d(5)`](https://github.com/systemd/systemd/blob/387a14a7b67b8b76adaed4175e14bb7e39b2f738/man/tmpfiles.d.xml#L200-L204), [`systemd-tmpfiles(8)`](https://github.com/systemd/systemd/blob/387a14a7b67b8b76adaed4175e14bb7e39b2f738/man/systemd-tmpfiles.xml#L131-L140)). Ubuntu 24.04 marca así `/tmp`, que no `tmp.conf` de systemd vai sen `D`, e non limpa `/var/tmp` ([o de Ubuntu](https://git.launchpad.net/ubuntu/+source/systemd/tree/tmpfiles.d/tmp.conf?id=b7da9ea580f53668cd765dd27d97b272bc4dc482#n10), [o de systemd](https://github.com/systemd/systemd/blob/387a14a7b67b8b76adaed4175e14bb7e39b2f738/tmpfiles.d/tmp.conf#L10-L12)): o que escribise o 9P en `/tmp` dunha distribución que arrancou el desaparece coa primeira sesión. WSL protexe o seu `/tmp/.X11-unix`, que systemd tamén baleira ao arrancar ([`x11.conf`](https://github.com/systemd/systemd/blob/387a14a7b67b8b76adaed4175e14bb7e39b2f738/tmpfiles.d/x11.conf#L10-L15)), cunha unidade que o monta outra vez despois de `systemd-tmpfiles-setup.service` ([`init.cpp`](https://github.com/microsoft/WSL/blob/e7ef9a88db1e5e5745ed93bdce3eb9d8ee5f8aee/src/linux/init/init.cpp#L395-L413)). En cambio, os arquivos de `/var/tmp` consérvanse dun arranque a outro, e non se deben borrar ao arrancar ([FHS 3.0](https://refspecs.linuxfoundation.org/FHS_3.0/fhs/ch05s15.html)).

**En meiga**, desde a 5.6 ([ADR 0042](adr/0042-as-rutas-de-wsl.md)):

| Regra | Por que |
|---|---|
| A integración de bash di a distribución na marca B, de `WSL_DISTRO_NAME`, sen ningún proceso: `133;B;meiga=bash;wsl=Ubuntu`; o equipo do OSC 7 xa non conta | O Windows Terminal non le OSC 7, e VS Code e WezTerm non miran o equipo; o `COMPUTERNAME` ten 15 caracteres, e WSL dá o nome de DNS, de ata 64, ou o de `wsl.conf` |
| Tamén di a raíz das unidades, da primeira montaxe de DrvFs nun cartafol coa súa letra en `/proc/self/mounts`: `mnt=/mnt/`; sen ningunha, as unidades non teñen ruta de Linux | Coma `wslpath`, as montaxes de verdade: `wsl.conf` cambia a raíz ou apaga as unidades, e o Windows Terminal escribe sempre `/mnt/` |
| `/mnt/c/x` ↔ `C:\x`, e o resto ↔ `\\wsl.localhost\<distribución>\…`, cos nomes que Windows non deixa coma U+F000 máis o carácter; ao revés, tamén `\\wsl$\…` e `\\?\UNC\…`, sen distinguir maiúsculas | Coma `wslpath` e a convención de DrvFs, pero sen un `wsl.exe` para cada ruta: o B xa di a distribución e a raíz das unidades |
| O OSC 7 de bash, coma `pwd -P`, sen as ligazóns de Linux; e no panel as ligazóns non se abren: → non entra, e Intro insire a súa ruta | O 9P dá as ligazóns sen seguilas, e Windows non as abre; `wslpath` tamén as segue antes de traducir cara a Windows |
| Nun bash de WSL, un cartafol doutra distribución ou da rede leva a nota «This shell has no path for it.» | `wslpath` tampouco os traduce, e o Windows Terminal levaría a shell a outro cartafol |
| Ctrl+Intro, a copia e o reinicio dunha tab de WSL, co `--cd` da ruta de Linux na distribución do bash; se o `wsl.exe` da tab di outra distribución, Ctrl+Intro leva a nota, e a copia e o reinicio, o cartafol do perfil; e un nome que o `--cd` non pode levar, cunha `"`, un `\` ao final ou un carácter de control, a nota «meiga cannot write this name.» | Coma WezTerm. Cunha ruta de Windows, `wsl.exe` entra nela antes, e init non traduce a doutra distribución |
| This PC lista, despois das unidades, as distribucións do rexistro, sen arrancalas e sen as de Docker e Rancher, se o cartafol do sistema ten `wsl.exe` | Coma Files e os perfís do Windows Terminal: entrar nunha distribución arráncaa; e sen `wsl.exe` non arranca ningunha |
| Na distribución da tab, `\\wsl.localhost\Ubuntu\mnt\c` leva a `C:\` | O 9P denega a propósito as montaxes das unidades |
| Nos cartafoles de WSL, os nomes que empezan por punto son ocultos: Ctrl+H móstraos, e a busca recursiva sáltaos | Coma `ls`; o 9P non lles pon o atributo de oculto |
| A busca recursiva, cos límites de Windows; e os *benchmarks*, tamén por 9P, cun cartafol en `/var/tmp`, e a busca en 3 roldas | Cada operación do 9P cruza a máquina virtual: na 5.6, 5 000 entradas en 21,96 ms, e en Windows 4,85 ms; a 5.7 decide. E systemd baleira `/tmp` coa primeira sesión, pero non `/var/tmp` |

O código explícase en [Código › meiga-core](codigo/meiga-core.md), [Código › meiga-win](codigo/meiga-win.md), [Código › meiga](codigo/meiga.md) e [Código › shell-integration](codigo/shell-integration.md).

## 79. Medir unha xanela sen ninguén diante

**Por que sen ninguén.** Unha medición da tecla ao fotograma repítese moitas veces, e o rato e as teclas de verdade, ou outra xanela, meteríanse polo medio. Coa sesión do Escritorio remoto conectada, nin sequera se pode deixar soa: na porta da 2.10, o equipo desde o que se usaba apagaba a pantalla se ninguén o tocaba, e a entrada que a mantiña acesa chegaba tamén á sesión ([Subfases › 2.10](subfases/2.10-porta.md)). Por iso as medicións do explorador da 5.7 corren coa sesión desconectada ou bloqueada, coma as da 2.10, e as teclas chegan á xanela doutra maneira ([ADR 0043](adr/0043-os-orzamentos-do-explorador.md), decisión 1). meiga debuxa igual sen ninguén diante: unha xanela tapada, ou nunha sesión desconectada ou bloqueada, segue debuxando ([ADR 0009](adr/0009-xanela-que-non-se-ve.md)).

**As teclas, coma mensaxes.** [`SendInput`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) simula o teclado e o rato de verdade: mete os seus eventos na entrada do sistema, que vai ao escritorio que a recibe, o *input desktop*, e alí á xanela que ten o foco ([§39](#39-o-foco-e-o-título-da-xanela)). Só un escritorio da sesión recibe a entrada á vez, e os programas do usuario non poden entrar no de Winlogon, o do inicio de sesión e de Ctrl+Alt+Supr ([*Desktops*](https://learn.microsoft.com/en-us/windows/win32/winstation/desktops)). Sen ninguén diante, as teclas de `SendInput` non lle chegan á xanela: unha sesión desconectada non ten teclado, e nunha bloqueada a entrada vai á pantalla de bloqueo. En cambio, [`PostMessageW`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-postmessagew) deixa a mensaxe na cola da xanela, sen pasar pola entrada nin polo foco ([§36](#36-avisar-á-xanela-desde-outro-fío-postmessage)), e só pide que os dous procesos estean no mesmo escritorio: «Window messages can be sent only between processes that are on the same desktop» ([*Desktops*](https://learn.microsoft.com/en-us/windows/win32/winstation/desktops)). Vale igual coa sesión conectada, desconectada ou bloqueada. Así publican as teclas as comprobacións con xanela ([§41](#41-o-teclado-en-windows), *Simular teclas*), e así as publicou a porta da 2.10.

**O estado das teclas.** Unha tecla publicada non cambia o estado das teclas do fío que a recibe ([*You can't simulate keyboard input with PostMessage*](https://devblogs.microsoft.com/oldnewthing/20050530-11/?p=35513)): ese estado cambia mentres o fío le as mensaxes da súa entrada ([`GetKeyState`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getkeystate)), e con el `TranslateMessage` escribe o carácter dunha tecla, e o programa sabe se van Ctrl ou Maiús con ela ([§41](#41-o-teclado-en-windows)). Por iso quen publica as teclas pon tamén o estado, nestes pasos:

| Paso | Que fai | Por que |
|---|---|---|
| [`AttachThreadInput`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-attachthreadinput), unha vez | Une a entrada do fío de quen publica coa do fío da xanela: comparten o estado das teclas e a xanela co foco. | Falla se algún dos dous non ten cola de mensaxes, que Windows crea coa primeira chamada dun fío a unha función de USER ou de GDI, coma `PeekMessageW`; non une fíos de escritorios distintos; e, ao unilos, o estado das teclas volta a cero. |
| [`SuspendThread`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-suspendthread) e [`GetThreadContext`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getthreadcontext) | Paran o fío da xanela. | `SuspendThread` só lle pide ao planificador que o pare, e volta sen agardar; `GetThreadContext`, que le os rexistros do fío parado, agarda a que o estea ([*The SuspendThread function suspends a thread, but it does so asynchronously*](https://devblogs.microsoft.com/oldnewthing/20150205-00/?p=44743)). |
| [`SetKeyboardState`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setkeyboardstate) | Pon o estado das teclas: as modificadoras da tecla abaixo, e as demais arriba. | Cambia o estado do fío que a chama, que agora é tamén o do fío da xanela. |
| `PostMessageW` | Publica todas as mensaxes da tecla: as modificadoras que baixan, a tecla que baixa e sobe, e as modificadoras que soben. | Co fío parado, non trata ningunha antes de que estean todas. |
| [`ResumeThread`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-resumethread) | Deixa seguir o fío da xanela. | Un fío le as mensaxes publicadas antes ca as da entrada ([`PeekMessageW`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-peekmessagew)): trata as da tecla co estado que se lle puxo, antes ca nada que o cambie. |

Microsoft avisa de que `SuspendThread` é para os depuradores, e non para sincronizar fíos: un fío que agarda por algo que ten o fío suspendido queda bloqueado ([`SuspendThread`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-suspendthread)). Eiquí, o fío parado é o dunha xanela doutro proceso, e quen o para non agarda por nada del: só cambia o estado das teclas e publica mensaxes.

**A sesión: conectada, desconectada ou bloqueada.** [`WTSQuerySessionInformationW`](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsquerysessioninformationw) dá un dato dunha sesión, do servidor local (`WTS_CURRENT_SERVER_HANDLE`) e da sesión de quen a chama (`WTS_CURRENT_SESSION`), nunha memoria que hai que liberar con `WTSFreeMemory`; e falla se o servizo de Escritorio remoto non corre. Dous deles ([`WTS_INFO_CLASS`](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/ne-wtsapi32-wts_info_class)):

| Dato | Que dá | Valores |
|---|---|---|
| `WTSConnectState` (8) | O estado da conexión, un [`WTS_CONNECTSTATE_CLASS`](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/ne-wtsapi32-wts_connectstate_class). | 0, `WTSActive`: alguén iniciou a sesión e está conectado a ela; 1, `WTSConnected`: a sesión está conectada a un cliente; 4, `WTSDisconnected`: a sesión segue, pero o cliente desconectouse. |
| `WTSSessionInfoEx` (25) | Un [`WTSINFOEXW`](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/ns-wtsapi32-wtsinfoexw) de nivel 1, cuxo [`WTSINFOEX_LEVEL1_W`](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/ns-wtsapi32-wtsinfoex_level1_w) leva en `SessionFlags` se a sesión está bloqueada. | 0, `WTS_SESSIONSTATE_LOCK`: bloqueada; 1, `WTS_SESSIONSTATE_UNLOCK`: desbloqueada; `0xFFFFFFFF`, `WTS_SESSIONSTATE_UNKNOWN`. En Windows 7 e Windows Server 2008 R2, un erro troca os dous primeiros. |

**Os espertares e as esperas dos fíos.** [`NtQuerySystemInformation`](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntquerysysteminformation), coa clase `SystemProcessInformation`, dá cada proceso seguido dunha estrutura `SYSTEM_THREAD_INFORMATION` por cada un dos seus fíos ([§19](#como-se-le-ntquerysysteminformation)): o identificador do fío; os seus cambios de contexto, nun campo que Microsoft deixa reservado, que en repouso son os seus espertares ([§19](#que-se-mide)); o seu estado, `ThreadState`; e o motivo da súa espera, `WaitReason`. O estado é un `KTHREAD_STATE`, no que 5, `Waiting`, é que agarda ([`ThreadState`](https://learn.microsoft.com/en-us/dotnet/api/microsoft.windows.eventtracing.cpu.threadstate?view=trace-processor-dotnet-1.0)); e o motivo, un `KWAIT_REASON` ([`KernelWaitReason`](https://learn.microsoft.com/en-us/dotnet/api/microsoft.windows.eventtracing.cpu.kernelwaitreason?view=trace-processor-dotnet-1.0)), que di que tipo de espera é, pero non por que obxecto. Tres deles, que se ven en meiga:

| Motivo | Valor | Onde |
|---|---|---|
| `Executive` | 0 | O fío da busca do explorador, mentres percorre os cartafoles, agarda polo disco con el, entre outros, ás veces máis de 200 ms. |
| `WrQueue` | 15 | Os traballadores do *thread pool* de Windows que espertaron na medición do repouso da 5.7 agardaban con el. |
| `WrAlertByThreadId` | 37 | O fío da busca, cando percorreu e filtrou todo, agarda outro filtro na súa variábel de condición: a da biblioteca estándar de Rust, que en Windows agarda con [`WaitOnAddress`](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitonaddress), coma o seu `Mutex` ([§54](#54-a-prioridade-dos-fíos-setthreadpriority); [`condvar/futex.rs`](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/sync/condvar/futex.rs) e [`futex/windows.rs`](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/sync/futex/windows.rs), en Rust 1.100.1). |

.NET le os fíos do mesmo xeito (`Process.Threads`), pero `ProcessThread.WaitReason` só coñece os motivos ata o 19: os demais, tamén `WrAlertByThreadId`, dáos coma `Unknown`, xunto con outros coma `WrResource` (27) ou `WrPushLock` (28) ([`ProcessManager.Windows.cs`](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Diagnostics.Process/src/System/Diagnostics/ProcessManager.Windows.cs), en .NET 10). Con el mira `check-explorer.ps1`, desde a 5.7, se o fío da busca agarda na súa variábel de condición ([Código › ferramentas](codigo/ferramentas.md#toolscheck-explorerps1)).

**O *thread pool* de Windows.** Cada proceso ten un *thread pool* por defecto: uns traballadores que corren o traballo que lle dan, unha cola de traballo e un *worker factory* que os xestiona; e é o sistema quen decide canto vive cada traballador ([*Thread Pools*](https://learn.microsoft.com/en-us/windows/win32/procthread/thread-pools)). meiga non lle dá traballo: os traballadores que ten son de Windows, que o usa para o seu propio traballo dentro do proceso, e retira uns segundos despois os que xa non usa, que espertan e rematan ([ADR 0043](adr/0043-os-orzamentos-do-explorador.md)). Na medición do repouso da 5.7, co panel aberto despois dunha busca, dous deles espertaron uns segundos despois dela, agardando con `WrQueue`, mentres outros remataban; despois, nada. Nunca espertou o fío da xanela nin os do explorador. Que os crea queda para os perfís de WPR da 9.1 ([Subfases › 5.7](subfases/5.7-porta.md)).

**O nome dun fío.** O explorador le cada cartafol nun fío propio, `folder reader`, que remata coa lectura, e busca debaixo do cartafol noutro, `folder search`, un por panel, que agarda outro filtro cando o percorreu todo, e que pechar o panel remata ([ADR 0037](adr/0037-a-listaxe-dos-cartafoles.md), [ADR 0040](adr/0040-a-busca-recursiva-do-explorador.md)); e a biblioteca estándar de Rust dálles eses nomes ([§63](#63-crear-os-procesos-fóra-do-fío-da-interface), *O nome dun fío*). [`GetThreadDescription`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getthreaddescription) le o nome doutro fío, cun *handle* co permiso `THREAD_QUERY_LIMITED_INFORMATION`, e o texto que devolve libérase con `LocalFree`. Os nomes non teñen que ser únicos, e poden cambiar en calquera momento: por iso o kit conta os fíos de cada nome, e le outra vez os de todos os fíos de meiga cada vez que os busca.

**En meiga**, desde a 5.7 ([ADR 0043](adr/0043-os-orzamentos-do-explorador.md)):

| Regra | Por que |
|---|---|
| `tools/perf/measure-explorer.ps1` publica as teclas na xanela de meiga con `PostMessageW`, e nunca as simula con `SendInput` | Coa sesión desconectada ou bloqueada, só as mensaxes chegan á xanela; e non necesitan o foco |
| Cada tecla vai co fío da xanela parado, e co seu estado das teclas, compartido con `AttachThreadInput`; `GetThreadContext` agarda a que pare | Windows non garda o estado das teclas publicadas, e o fío ten que ler todas as mensaxes dunha tecla con el, antes ca a entrada de Windows |
| Con `-Away`, cada parte agarda a que a sesión leve 60 s desconectada ou bloqueada, e para no momento se cambia o estado da conexión ou o do bloqueo, que mira, como moito, unha vez cada 250 ms; despois corre outra vez enteira | Sen ninguén diante, nada se mete polo medio; e unha medición interrompida non vale |
| Os espertares de cada fío, polos seus cambios de contexto: os do fío da xanela e os dos fíos do explorador, que atopa polos seus nomes, contra 0; os dos outros, só no total de meiga, sen orzamento | Os fíos de Windows, coma os do *thread pool*, espertan e rematan sós (decisión 5) |
| A busca rematou cando o seu fío leva 200 ms agardando con `WrAlertByThreadId` sen ningún cambio de contexto, ou 2 s sen ningún, agarde polo que agarde | Mentres percorre, tamén agarda polo disco, con `Executive`, ás veces máis de 200 ms: ata `e02ac3b`, calquera espera de 200 ms contaba, e a memoria despois dunha busca tomábase no medio do percorrido |

O código explícase en [Código › medición › `measure-explorer.ps1`](codigo/perf.md#toolsperfmeasure-explorerps1).

## 80. Os grupos de tabs noutros programas

**Que é un grupo, en Chrome.** En Chromium 159.0.8154.59, o Chrome estábel do día do estudo, un grupo ten un título, unha cor e se está pregado ([`TabGroupVisualData`](https://github.com/chromium/chromium/blob/159.0.8154.59/components/tab_groups/tab_group_visual_data.h#L18-L48)), e un identificador ao chou, que podería coincidir co doutro grupo, aínda que é case imposíbel ([`GenerateNew`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L2161-L2166)). Ten nove cores: gris, azul, vermello, amarelo, verde, rosa, morado, cian e laranxa, a última que chegou; os seus números gárdanse no disco, e un que non coñece le gris ([`TabGroupColorId`](https://github.com/chromium/chromium/blob/159.0.8154.59/components/tab_groups/tab_group_color.h#L18-L51)). Un grupo novo vai sen título, coa cor que menos usan os grupos da xanela ([`AddToNewGroupImpl`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L5147-L5153), [`GetNextColor`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_group_model.cc#L78-L101)), e entre elas a primeira desta orde: azul, morado, rosa, vermello, laranxa, amarelo, verde, cian e gris, coa función `TabGroupColorRefresh`, acesa por defecto ([`ui_features.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/ui_features.cc#L137)); sen ela, a dos números, co gris primeiro ([`GetColorOrdering`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_group_model.cc#L105-L128)). Na barra, o grupo leva diante o seu nome ou, se non ten nome, un cadrado da súa cor coas esquinas redondas ([`tab_group_header.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L764-L784)), que a axuda de Chrome chama círculo; pregado, só se ve iso, e un clic nel prega e desprega o grupo ([Manage tabs in Chrome](https://support.google.com/chrome/answer/2391819?hl=en&co=GENIE.Platform%3DDesktop)). As tabs dun grupo van sempre seguidas: Chromium gárdaas nunha árbore de coleccións, coas tabs fixadas e os grupos, que substitúe a lista de antes, «propensa a erros» coma as tabs non seguidas dun grupo ([README de `components/tabs`](https://github.com/chromium/chromium/blob/159.0.8154.59/components/tabs/README.md)), e comproba despois de cada cambio que as fixadas van ao principio, os grupos seguidos e a selección ben ([`CompleteModelUpdateTransaction`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.h#L1388-L1390)).

**Meter, quitar e mover, en Chrome.** Un grupo novo leva as tabs ao sitio da primeira, ou, se esta está dentro doutro grupo, xusto despois del ([`AddToNewGroupImpl`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L5160-L5186)). Meter unha tab nun grupo lévaa ao seu principio se vén da esquerda, e ao seu final se vén da dereita ([`AddToExistingGroupImpl`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L5199-L5250)), tamén desde o menú ([`ExecuteAddToExistingGroupCommand`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L3595-L3653)); e quitala lévaa á beira máis próxima: antes do grupo, se estaba na súa primeira metade, e despois del, se non ([`RemoveFromGroupImpl`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L2223-L2274), [`SeparateTabsByVisualPosition`](https://github.com/chromium/chromium/blob/159.0.8154.59/components/tabs/impl/tab_group_tab_collection.cc#L32-L49)). Mover unha tab ([`MoveWebContentsAt`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L1142-L1161)) dálle o grupo que di [`GetGroupToAssign`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L6040-L6078): entre dúas tabs doutro grupo, ese grupo; fóra do seu, ningún, salvo que sexa a súa única tab, e entón o grupo vai con ela. Mover un grupo enteiro non mira se o sitio parte outro, como di o seu comentario ([`MoveGroupTo`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L1206-L1231), [`tab_strip_model.h`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.h#L429-L431)). Unha tab nova cun grupo queda dentro del, e unha sen grupo, entre dúas tabs dun grupo, entra nel ([`AddTab`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L1856-L1870)). A que se abre desde unha ligazón colle o grupo da activa, que a abriu ([L1843–1847](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L1843-L1847)), e vai despois dela; e Ctrl+T abre ao final, fóra dos grupos ([`DetermineInsertionIndex`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L6160-L6199)). A copia dunha tab vai xusto despois dela, co seu grupo ([`DuplicateTabAt`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/browser_commands.cc#L388-L411), [o seu sitio](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/browser_commands.cc#L1729-L1730)). E pechar un grupo que ten todas as tabs da xanela abre antes unha tab nova fóra del, para que a xanela non peche ([`CloseAllTabsInGroup`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L1380-L1406)).

**Pregar e activar, en Chrome.** Ao pregar o grupo da tab activa, Chrome activa a visíbel máis próxima, á dereita e despois á esquerda, e, se non hai ningunha, abre unha tab nova fóra dos grupos ([`ToggleTabGroupCollapsedState`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/browser_tab_strip_controller.cc#L359-L419), [`GetNextExpandedActiveTab`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L4015-L4049)). Activar unha tab dun grupo pregado desprega o grupo ([`SetSelection`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_strip.cc#L1570-L1588)), e meter a tab activa nun grupo pregado tamén ([`AddTabToGroup`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_strip.cc#L1439-L1455)). Ctrl+Tab e Ctrl+Maiús+Tab saltan as tabs dos grupos pregados ([`SelectRelativeTab`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L4704-L4737)), e unha tab arrastrada non se pode soltar dentro dun deles ([`tab_strip.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_strip.cc#L1081-L1084)). Mover a activa cun atallo, na beira dun grupo despregado, primeiro métea nel ou sácaa del, sen movela, e salta enteiro un grupo pregado ([`MoveTabRelative`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L4739-L4814)). E, ao pechar a activa, a que a substitúe é, por orde ([`DetermineNewSelectedIndex`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L6208-L6363)): unha relacionada con ela pola tab que abriu cada unha (o *opener*); outra do seu grupo, a da dereita ou, se non, a da esquerda, aínda que estea pregado; a visíbel máis próxima, á dereita e despois á esquerda; e, se non hai ningunha, a da dereita, ou a da esquerda se era a última.

**Edge.** Microsoft Edge está feito sobre Chromium, o mesmo proxecto ca Chrome ([Microsoft Edge security for your business](https://learn.microsoft.com/en-us/deployedge/ms-edge-security-for-business)). Os seus grupos fanse coma en Chrome, co menú dunha tab, *Add tab to group*, cun nome e unha cor, que se cambian con *Edit*, no menú do nome ou pasando o punteiro por el; e un clic no nome prega e desprega o grupo. Engade *Organize tabs*, que agrupa as tabs pola súa relación e dálle a cada grupo un nome e unha cor; e os grupos van tamén nas tabs verticais ([Tab groups](https://explore.microsoft.com/en-us/edge/features/tab-groups)). O seu código non é público: as súas regras non se poden ver alén das de Chromium.

**Firefox.** Firefox empezou a dar os grupos na 137, con nome e cor, gardados sempre, que se poden pechar e abrir despois ([notas da 137](https://www.firefox.com/en-US/firefox/137.0/releasenotes/)), e na 138 xa a todos, con grupos novos ao soltar unha tab enriba doutra e grupos enteiros que se moven arrastrándoos ([notas da 138](https://www.firefox.com/en-US/firefox/138.0/releasenotes/)); o nome é opcional ([Tackle tab overload with Firefox Tab Groups](https://www.firefox.com/en-US/blog/firefox-tab-groups/)). En Firefox 161, un grupo é un elemento da barra que contén as súas tabs, cun identificador feito coa hora e un número ao chou ([`addTabGroup`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L4358-L4422)). Ten nove cores, azul, morado, cian, laranxa, amarelo, rosa, verde, gris e vermello ([`COLORS`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/content/tabgroup-menu.js#L35-L45)), e un grupo novo colle a primeira que non usa ningún grupo, ou, se as usan todas, unha ao chou ([`nextUnusedColor`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/content/tabgroup-menu.js#L831-L847)). O grupo novo dunha tab que está noutro vai antes del ([`moveTabsToNewGroup`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/content/tab-context-menu.js#L1383-L1409)); meter unha tab nun grupo lévaa ao seu final, veña de onde veña ([`moveTabToExistingGroup`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L8440-L8468)), e quitala, despois del ([`ungroupTab`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L4495-L4503)). A copia dunha tab vai no seu grupo ([`duplicateTab`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/sessionstore/SessionStore.sys.mjs#L4064-L4102)), xusto despois dela ([`duplicateSelectedTabs`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/content/tab-context-menu.js#L1284-L1293)); pero unha tab nova que entra nun grupo pregado desprégao ([`#insertTabAtIndex`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L5692-L5697)). Un clic no nome prega e desprega o grupo ([`on_click`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L808-L823)) sen cambiar a tab activa ([`collapsed`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L416-L452)), que desde a 142 segue á vista, ao carón do seu grupo pregado, cun contador das outras ([notas da 142](https://www.firefox.com/en-US/firefox/142.0/releasenotes/#note-791068), [`isTabVisibleInGroup`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L622-L635), [o contador](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L526-L555)); e desde a 143 pódese soltar unha tab nun grupo pregado sen despregalo ([Firefox tab groups just got an upgrade](https://www.firefox.com/en-US/blog/tab-groups-updates/), [`tabs.js`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_143_0_RELEASE/browser/components/tabbrowser/content/tabs.js#L3148-L3166)); as notas da 144 anuncian as dúas cousas ([notas da 144](https://www.firefox.com/en-US/firefox/144.0/releasenotes/#note-791189)). Pasar á tab seguinte e á anterior salta as ocultas ([`advanceSelectedTab`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/toolkit/content/widgets/tabbox.js#L1253-L1280), [`visible`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/content/tab.mjs#L278-L284)), e Ctrl+1…8 contan só as que se ven ([`browser-sets.js`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/base/content/browser-sets.js#L421-L437), [`selectTabAtIndex`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L7906-L7927)). Ao pechar a activa, Firefox non prefire o seu grupo: despois da súa sucesora ou da súa dona, se as ten, a seguinte das que se ven, á dereita e despois á esquerda, e só despois as dos grupos pregados ([`_findTabToBlurTo`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L7285-L7373)). E borrar un grupo que ten todas as tabs da xanela pecha as tabs, pero non a xanela, que queda cunha tab nova ([`removeTabGroup`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L4453-L4457), [a última tab](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_1_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L6825-L6850)).

**Os terminais.** O Windows Terminal 1.25 non ten grupos: ningunha das súas accións fala deles, e as das tabs abren, duplican, pechan, moven, renomean, buscan e colorean tabs ([`AllShortcutActions.h`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/AllShortcutActions.h#L26-L116)); e as tabs novas van ao final, salvo que `newTabPosition` as poña despois da actual ([`MTSMSettings.h`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/MTSMSettings.h#L39), [`GlobalAppSettings.idl`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/GlobalAppSettings.idl#L47-L51)). iTerm2 tenos desde a 3.7.0, «Chrome/Firefox-style» ([o seu *changelog*](https://iterm2.com/downloads/stable/iTerm2-3_7_0.changelog)): diante de cada grupo vai unha etiqueta co seu nome e a súa cor, e as súas tabs sempre seguidas; un grupo novo pide un nome, e propón o título da tab, e colle unha cor que non usa ningún outro grupo da xanela, ou, se as usan todas, en roda ([a súa documentación](https://iterm2.com/documentation-tab-groups.html), [`iTermTabGroupColorChooser`](https://github.com/gnachman/iTerm2/blob/v3.7.9/sources/TabGroups/iTermTabGroup.swift#L39-L59)); e un grupo pode ter subgrupos, dun só nivel. Coma en meiga, cada tab leva o seu grupo; en iTerm2, tamén o seu nome e a súa cor, sen ningunha lista dos grupos ([`iTermTabGroup`](https://github.com/gnachman/iTerm2/blob/v3.7.9/sources/TabGroups/iTermTabGroup.swift#L10-L16)), e unha reparación xunta despois de cada reordenación as tabs de cada grupo arredor da primeira ([`iTermTabGroupOrdering`](https://github.com/gnachman/iTerm2/blob/v3.7.9/sources/TabGroups/iTermTabGroupOrdering.swift#L5-L48)). Unha tab que se solta entra nun grupo só entre dúas tabs del, e na súa beira sae, tamén a única dun grupo, que desaparece ([`iTermTabGroupContiguity`](https://github.com/gnachman/iTerm2/blob/v3.7.9/sources/TabGroups/iTermTabGroupContiguity.swift#L5-L39)); e mover a activa cun atallo, na beira dun grupo, métea nel ou sácaa del sen movela, coma en Chrome, e a única tab dun grupo móvese co grupo, saltando enteiro o grupo do lado ([`singleTabMove`](https://github.com/gnachman/iTerm2/blob/v3.7.9/sources/TabGroups/iTermTabGroupOrdering.swift#L166-L276)). Pregar o grupo da tab activa leva a selección á visíbel máis próxima fóra del e, se non hai ningunha, non prega ([`indexOfNearestTabOutsideGroup`](https://github.com/gnachman/iTerm2/blob/v3.7.9/sources/TabGroups/iTermTabGroupOrdering.swift#L90-L134)); activar unha tab oculta desprega o seu grupo, para que a activa nunca quede oculta; e unha tab que se solta nun grupo pregado déixao pregado, salvo que sexa a activa ([a documentación](https://iterm2.com/documentation-tab-groups.html)). Warp ten grupos con nome e cor, que se pregan cun clic na súa cabeceira, tamén nas tabs verticais; as cores das tabs son seis do tema, vermello, verde, amarelo, azul, maxenta e cian, e colorear unha tab dun grupo colorea o grupo; desagrupar deixa as tabs, e os grupos pódense fixar ao principio da barra ([Tabs](https://docs.warp.dev/terminal/windows/tabs/#tab-groups)).

**En meiga**, desde a 6.1 ([ADR 0044](adr/0044-o-modelo-dos-grupos.md)):

| Regra | Por que |
|---|---|
| Unha lista plana: cada tab garda o seu grupo, e a xanela os datos dos grupos, na orde da barra; ningunha operación separa as tabs dun grupo, e as probas compróbano despois de cada cambio | `tabs()` segue sendo unha porción, e nin a barra nin o programa cambian. A árbore de Chromium faríao por construción, pero cambiaría todo; iTerm2 tamén garda o grupo en cada tab, e repara a orde despois (decisións 1 e 11) |
| Un grupo ten un identificador dun contador, un nome que pode estar baleiro, unha cor e se está pregado; sempre ten tabs | Os datos dun grupo de Chrome; e un contador, coma o das tabs, que nunca se repite, no canto dos identificadores ao chou de Chrome, Firefox e iTerm2 (decisión 2) |
| Oito cores, as de Chrome sen o gris, na orde na que Chrome as dá: azul, morado, rosa, vermello, laranxa, amarelo, verde e cian; un grupo novo colle a que menos usan os da xanela, e entre elas a primeira | Coma Chrome, que deixa o gris para o final; Firefox e iTerm2 collen a primeira libre e, sen ningunha, unha ao chou ou en roda (decisión 3) |
| Un grupo novo leva a súa tab, e vai xusto despois do grupo onde estaba; meter unha tab lévaa ao principio do grupo desde a esquerda, e ao final desde a dereita; quitala, á beira máis próxima; e desagrupar deixa as tabs onde están | As regras de Chrome, coas súas probas; Firefox pon o grupo novo antes do outro, mete sempre ao final e quita sempre despois (decisión 4) |
| Pregar coma Firefox: a tab activa segue á vista ao carón do seu grupo; pregar non cambia a activa, e activar unha tab oculta non desprega o seu grupo; pasar á seguinte e á anterior salta as ocultas, coma en Chrome | Nun terminal, pregar non debe levar a outra shell, coma Chrome e iTerm2, nin abrir unha nova, coma Chrome; e o modelo ten menos casos (decisión 5) |
| Ao pechar a tab activa, outra do seu grupo, a da dereita ou a da esquerda; se non hai, a máis próxima das que se ven, á dereita e despois á esquerda; e, se non se ve ningunha, a da dereita, ou a da esquerda se era a última | Coma Chrome, que queda no grupo; Firefox non o prefire. Sen grupos, o mesmo ca desde a 2.1 (decisión 6) |
| Pechar un grupo que ten todas as tabs non pecha nada, e dío (`GroupClose::AllTabs`) | Chrome abre antes unha tab nova, e Firefox deixa unha; o modelo non crea sesións, e que facer decídeo a 6.3 (decisión 7) |
| Mover unha tab dálle o grupo coma `GetGroupToAssign`; mover un grupo enteiro rexeita o sitio que partiría outro grupo, ou que levaría as súas tabs máis alá da última | As regras de Chrome, que non comproba nada ao mover un grupo (decisión 8) |
| A copia e a tab de Ctrl+Intro, xusto despois da súa tab e no seu grupo, que se desprega se está pregado; o + e Ctrl+Maiús+T, ao final e fóra dos grupos | Coma a copia en Chrome e en Firefox, e Ctrl+T en Chrome; e Firefox desprega o grupo dunha tab nova, para que se vexa (decisións 9 e 13) |

O código explícase en [Código › meiga-core](codigo/meiga-core.md) e [Código › meiga](codigo/meiga.md).

## 81. Os grupos na barra de Chrome e de Firefox

**A etiqueta, en Chrome.** En Chromium 159.0.8154.59, coa barra de tabs de por defecto, e non coa nova ([`features.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/features.cc#L23)), a etiqueta dun grupo é unha pastilla da súa cor, de 20 DIP de alto (píxeles a escala 100 %, coma en [§60](#60-moitas-tabs-noutros-terminais)), no medio do alto da barra, coas esquinas de radio 6 e 6 DIP a cada lado do nome ([`tab_group_style.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/common/tab_group_style.cc#L21-L29), [o seu sitio e as súas marxes](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/common/tab_group_style.cc#L110-L124), [`tab_group_header.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L657-L663)), que Skia enche coas esquinas suavizadas ([`background.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/background.cc#L64-L90)). O nome vai na fonte da interface de Windows, a das caixas de mensaxes, a 12 DIP ([`chrome_typography_provider.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/chrome_typography_provider.cc#L64-L74), [`system_fonts_win.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/gfx/system_fonts_win.cc#L261-L266)), e mide como moito 119 DIP, a metade dunha tab de 256 sen os 18 do seu solapamento ([L848–856](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L848-L856), [`tab_style.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_style.cc#L27-L45), [o solapamento](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_style.cc#L101-L114)); o que non cabe esvaece, sen «…» ([L237–241](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L237-L241)). Vai en branco ou en `#202124`, o que máis contraste coa cor ([L707–719](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L707-L719), [`color_utils.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/gfx/color_utils.cc#L616-L622), [`color_palette.h`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/gfx/color_palette.h#L71)). Sen nome, a pastilla é un cadrado de 20 × 20 coas mesmas esquinas ([L764–784](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L764-L784), [`tab_group_style_views.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_style_views.cc#L87-L91)), que a axuda de Chrome aínda chama círculo ([Manage tabs in Chrome](https://support.google.com/chrome/answer/2391819?hl=en&co=GENIE.Platform%3DDesktop)). Baixo o punteiro, a pastilla non cambia: Chrome mostra unha tarxeta co nome, a conta das tabs e os títulos das primeiras ([L957–970](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L957-L970), [`hover_card_anchor_target.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/hovercard/hover_card_anchor_target.cc#L187-L221)). Na barra, a etiqueta vai antes da primeira tab do grupo ([`tab_strip_layout_helper.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_strip_layout_helper.cc#L127-L133)), nun sitio de ancho fixo, a pastilla e 32 DIP máis ([L413–422](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L413-L422), [L652–655](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L652-L655)), que se solapa 18 coas tabs veciñas, coma elas entre si ([`tab_strip_layout.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_strip_layout.cc#L147-L156)), para deixar 10 DIP entre a pastilla e as tabs ([`tab_group_style_views.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_style_views.cc#L115-L120)); e as tabs dun grupo pregado quedan co ancho do solapamento, que non ocupa nada ([`tab_width_constraints.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_width_constraints.cc#L29-L36)).

**A liña e a tab activa, en Chrome.** A liña dun grupo mide 2 DIP de alto, cos extremos redondos ([`tab_group_underline.h`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_underline.h#L28-L29), [`focus_ring.h`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/focus_ring.h#L42-L44), [`tab_group_style_views.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_style_views.cc#L71-L77)), e vai 1 DIP por riba do fondo da barra, desde 2 DIP dentro da pastilla da etiqueta ata a última tab do grupo ([`tab_group_underline.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_underline.cc#L61-L117), [`tab_group_style.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/common/tab_group_style.cc#L142-L160)). A tab activa debúxase por riba de todo, tamén da liña ([`z_orderable_tab_container_element.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/z_orderable_tab_container_element.cc#L46-L57)), e a dun grupo leva un trazo de 2 DIP da cor do grupo polo seu contorno: os lados, a parte de arriba e as curvas dos seus pés, que baixan ata a altura da liña e se xuntan con ela ([`horizontal_tab_style_views.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/common/horizontal_tab_style_views.cc#L658-L662), [a cor](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/common/horizontal_tab_style_views.cc#L743-L763), [o contorno](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/common/horizontal_tab_style_views.cc#L205-L336)). Cando un grupo pregado só deixa a súa etiqueta, non hai liña ([`tab_group_style_views.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_style_views.cc#L51-L68)).

**Pregar, en Chrome.** Un grupo pregado deixa só a súa etiqueta, sen ningunha conta das súas tabs; só a dun grupo compartido con outras persoas pode levar, pregada, un indicador de atención ([L635–645](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L635-L645), [L836–846](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L836-L846)). O botón esquerdo prega ou desprega o grupo ao soltalo na etiqueta, se non a arrastrou, sen mirar se é un dobre clic: cada clic conta; o dereito abre o editor do grupo; e o do medio non fai nada, porque a etiqueta non o colle ao baixar ([L304–357](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L304-L357), [o editor](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L483-L523)). Co foco do teclado na etiqueta, Espazo e Intro tamén pregan e despregan o grupo ([L270–280](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L270-L280)). Ctrl+1…8 e Ctrl+9 ([`accelerator_table.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/accelerator_table.cc#L76-L100), [`browser_command_controller.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/browser_command_controller.cc#L849-L869)) contan só as tabs que non están nun grupo pregado, e sen tab nese sitio non fan nada ([`SelectNumberedTab` e `SelectLastTab`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/browser_commands.cc#L1587-L1622), [`IsTabSelectable`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/browser_commands.cc#L586-L604)): como pregar o grupo da activa leva a outra tab ([§80](#80-os-grupos-de-tabs-noutros-programas)), son as tabs que se ven.

**As cores.** Chrome ten dúas paletas das súas nove cores, unha clara e outra escura ([`tab_group_color_ids.h`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/color/tab_group_color_ids.h#L13-L87)), coa función `TabGroupColorRefresh`, acesa por defecto ([`ui_features.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/ui_features.cc#L137), [`chrome_color_mixer.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/color/chrome_color_mixer.cc#L154-L215)). Escolle a escura cando o fondo das tabs inactivas é escuro, e cada marco pola súa conta, o da xanela activa e o da inactiva ([L317–323](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/color/chrome_color_mixer.cc#L317-L323), [`color_transform.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/color/color_transform.cc#L246-L268)). O texto, o que máis contrasta, é `#202124` en todas as escuras, e branco nas claras, menos na amarela e na laranxa. Firefox 161 colle cada cor coa función `light-dark()` de CSS, segundo o esquema de cores, claro ou escuro ([`light-dark()`](https://developer.mozilla.org/en-US/docs/Web/CSS/color_value/light-dark)): no claro, un ton medio, co texto branco; e no escuro, un ton claro, co texto nun ton moi escuro da mesma cor ([`tab.tokens.css`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tab.tokens.css#L120-L143), [`tokens-shared.css`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/toolkit/themes/shared/design-system/dist/tokens-shared.css#L886-L1001), [`tabgroup.mjs`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L321-L348)). Os dous teñen ademais o gris, que meiga non ten:

| Cor | Chrome, clara | Chrome, escura | Firefox, clara | Firefox, escura, e o seu texto |
|---|---|---|---|---|
| Azul | `#436BD7` | `#A8BCFF` | `#455FE7` | `#7BB2FF`, `#111524` |
| Morado | `#9D39F3` | `#CB93FF` | `#9540C8` | `#D490FF`, `#1A1220` |
| Rosa | `#C809A8` | `#FF96DE` | `#B32E9F` | `#F585D3`, `#1E111B` |
| Vermello | `#DB1B2B` | `#FF928B` | `#C52D4F` | `#FF8998`, `#211014` |
| Laranxa | `#FF9436` | `#FFB379` | `#CD4208` | `#FF9565`, `#250E0B` |
| Amarelo | `#FFD036` | `#FFDD7A` | `#B26100` | `#F3A81E`, `#270F00` |
| Verde | `#188129` | `#87EB84` | `#008865` | `#4ACCA6`, `#001E12` |
| Cian | `#007B83` | `#88E3EB` | `#0A809F` | `#4CC4E1`, `#011C23` |

**Firefox.** Firefox 161 debuxa os grupos co seu deseño novo, Nova, aceso por defecto ([`firefox.js`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/app/profile/firefox.js#L2290)). A etiqueta mide 32 píxeles de alto, o alto mínimo das tabs ([`tabs.css`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tabs.css#L9-L24)), coas esquinas de radio 16, menos a de abaixo do principio, de 4, e 8 píxeles a cada lado dun nome en seminegra, de como moito 10 em, que se corta con «…» ([L83–85](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tabs.css#L83-L85), [L2317–2350](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tabs.css#L2317-L2350)); sen nome, leva un espazo de ancho cero ([`tabgroup.mjs`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L389-L401)) e queda no seu ancho mínimo, 32: un círculo cunha esquina de radio 4. Baixo o punteiro colle a súa cor `-hover`, máis escura. Á súa esquerda deixa 3 píxeles, e á súa dereita outros 3, por onde a liña segue ata a primeira tab ([L2129–2139](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tabs.css#L2129-L2139)). A liña, de 2 píxeles, vai 1 por riba do fondo ([L55–56](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tabs.css#L55-L56), [L1991–2005](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tabs.css#L1991-L2005)), desde a esquerda da etiqueta e baixo cada tab do grupo, tamén a seleccionada, que non leva ningún trazo ([`tab.mjs`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tab.mjs#L26-L32), [L2157–2163](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tabs.css#L2157-L2163)). As tabs dun grupo pregado quedan sen ancho, menos a seleccionada ([L2057–2063](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tabs.css#L2057-L2063)), que segue á vista despois da etiqueta, cun contador «+N» das outras tabs do grupo despois dela, e a liña baixo os tres ([L1943–1958](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tabs.css#L1943-L1958), [`tabgroup.mjs`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L93-L104), [a conta](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L526-L545)); sen a seleccionada dentro, queda só a etiqueta, sen liña. O contador é un círculo de polo menos 24 píxeles, da cor do grupo ao 10 %, co número nesa cor ([L2175–2180](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tabs.css#L2175-L2180), [L2238–2249](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/themes/shared/tabbrowser/tabs.css#L2238-L2249)). O botón esquerdo prega e desprega o grupo, co evento `click`, na etiqueta e no contador ([L808–823](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L808-L823)), e o dereito abre o editor do grupo ([L200–204](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L200-L204)). E Ctrl+1…8 e Ctrl+9 contan só as tabs que se ven, tamén a seleccionada dun grupo pregado, e un número sen tab leva á última ([`browser-sets.inc.xhtml`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/base/content/browser-sets.inc.xhtml#L385-L399), [`browser-sets.js`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/base/content/browser-sets.js#L421-L446), [`selectTabAtIndex`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L7906-L7921), [`visibleTabs`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabs.mjs#L957-L962), [`visible`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tab.mjs#L278-L284), [`isTabVisibleInGroup`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L622-L635)).

**Edge.** Microsoft Edge está feito sobre Chromium ([§80](#80-os-grupos-de-tabs-noutros-programas)), e da súa barra só di que o nome e a cor fan que un grupo se vexa dunha ollada, e que un clic no nome o prega e o desprega ([Tab groups](https://explore.microsoft.com/en-us/edge/features/tab-groups)). O seu código non é público: as súas medidas e as súas cores non se poden comprobar.

**Os terminais.** O Windows Terminal 1.25 non ten grupos ([§80](#80-os-grupos-de-tabs-noutros-programas)). En iTerm2 3.7, unha etiqueta co nome e a cor encabeza cada grupo, e un grupo pregado deixa só a súa etiqueta, que di cantas tabs ten ([a súa documentación](https://github.com/gnachman/iterm2-website/blob/3087e81fb8394d8cdd620a7b0d0eda9e03dd58be/source/_includes/3.7/documentation-tab-groups.md#L1), [pregar](https://github.com/gnachman/iterm2-website/blob/3087e81fb8394d8cdd620a7b0d0eda9e03dd58be/source/_includes/3.7/documentation-tab-groups.md#L44-L52)): o nome e o número, ou só o número sen nome, cunha frecha cara abaixo ([`PSMTahoeTabStyle.swift`](https://github.com/gnachman/iTerm2/blob/v3.7.9/ThirdParty/PSMTabBarControl/source/PSMTahoeTabStyle.swift#L952-L1058)). Non subliña as tabs: rodéaas, coa etiqueta, cun contorno de 1 punto da cor do grupo. No estilo Tahoe da súa barra, o contorno é unha pastilla, e o nome vai nunha cápsula da cor da barra ([L827–858](https://github.com/gnachman/iTerm2/blob/v3.7.9/ThirdParty/PSMTabBarControl/source/PSMTahoeTabStyle.swift#L827-L858), [L1085–1185](https://github.com/gnachman/iTerm2/blob/v3.7.9/ThirdParty/PSMTabBarControl/source/PSMTahoeTabStyle.swift#L1085-L1185)); nos outros, Yosemite, Dark, Compact e Minimal, é un rectángulo, e o nome vai nun bloque da cor, en branco ou en negro segundo o seu brillo ([`PSMYosemiteTabStyle.m`](https://github.com/gnachman/iTerm2/blob/v3.7.9/ThirdParty/PSMTabBarControl/source/PSMYosemiteTabStyle.m#L1348-L1401), [`NSColor+PSM.m`](https://github.com/gnachman/iTerm2/blob/v3.7.9/ThirdParty/PSMTabBarControl/source/NSColor+PSM.m#L49-L58)). A documentación do Warp só di que cada grupo ten unha cabeceira, co nome e a cor, que o prega e o desprega cun clic, e que as cores saen do tema ([`tabs.mdx`](https://github.com/warpdotdev/docs/blob/b5abe8ec2c303d07af84feaca1a16e4a35c728c8/src/content/docs/terminal/windows/tabs.mdx#L89-L143)); non di como os debuxa.

**As esquinas redondas, por CPU.** Un píxel do bordo dunha figura queda só en parte dentro dela: sen suavizar, píntase enteiro ou nada, e o bordo fai chanzos; suavizado, mestura a cor da figura coa do fondo segundo a parte del que cobre, a súa cobertura. Por CPU, Skia, a biblioteca coa que debuxa Chrome, calcúlaa coma unha área: converte as curvas en segmentos rectos e, en franxas horizontais, calcula a área exacta de cada píxel baixo os trapecios que quedan ([`SkScan_AntiPath.cpp`](https://github.com/google/skia/blob/0426edc17189413179d678b2cb18ba27d97a364b/src/core/SkScan_AntiPath.cpp#L59-L135), [`SkScan_AAAPath.cpp`](https://github.com/google/skia/blob/0426edc17189413179d678b2cb18ba27d97a364b/src/core/SkScan_AAAPath.cpp#L33-L88), na versión de Chromium 159, [`DEPS`](https://github.com/chromium/chromium/blob/159.0.8154.59/DEPS#L325)). Para a GPU, cos rectángulos de esquinas redondas, Skia fai algo máis barato ([`GrRRectEffect.cpp`](https://github.com/google/skia/blob/0426edc17189413179d678b2cb18ba27d97a364b/src/gpu/ganesh/effects/GrRRectEffect.cpp#L171-L217), [o radio](https://github.com/google/skia/blob/0426edc17189413179d678b2cb18ba27d97a364b/src/gpu/ganesh/effects/GrRRectEffect.cpp#L382-L383)): a cobertura dun píxel dunha esquina é o radio, máis medio píxel, menos a distancia do medio do píxel ao centro do círculo, entre 0 e 1. Cun bordo recto, paralelo a un lado do píxel, iso é xusto a parte que cobre: medio píxel, máis o que o bordo pasa do medio; nun arco de varios píxeles, case. `Canvas::fill_rounded`, de meiga, fai o mesmo por CPU: enche o corpo con tres rectángulos, e calcula os píxeles dunha esquina, radio por radio, unha vez para as catro; os de fóra do arco quedan coma estaban, e os do bordo mesturan a cor co fondo que xa teñen. Cun radio de 3, o píxel do canto queda fóra, e os dous seguintes do bordo cobren 0,58 e 0,95: en branco sobre negro, 149 e 242 de 255, como comproban as súas probas.

**En meiga**, desde a 6.2 ([ADR 0045](adr/0045-a-visualizacion-dos-grupos.md)):

| Regra | Por que |
|---|---|
| Ctrl+1…8 e Ctrl+9 contan só as tabs que mostra a barra, tamén a activa dun grupo pregado; sen tab nese sitio, non fan nada | Coma Firefox, que conta as que se ven, e coma Chrome, que salta as dos grupos pregados, onde nunca queda a activa; e, sen tab, coma Chrome, e non coma Firefox, que leva á última (decisión 2) |
| As oito cores, as da paleta escura de Chrome; o texto das etiquetas, tamén o dos seus indicadores, en `#202124` | Chrome usa esa paleta sobre un fondo escuro coma o da barra de meiga, e nela o texto que máis contrasta é sempre `#202124`; o vermello da cruz e o ámbar da campá non se verían nalgunhas cores (decisión 3) |
| A etiqueta: unha pastilla de 20 píxeles de alto, no medio das tabs, coas esquinas de radio 6, e 6 píxeles a cada lado do nome, que vai na fonte dos títulos, en celas, ata 120 píxeles, e cortado con «…»; sen nome, un cadrado de 20 × 20; 8 píxeles a cada lado na fila, que tamén son dela para o punteiro; e baixo el, un quinto do camiño cara ao branco | As medidas de Chrome, pero o nome coma os títulos das tabs: cortado coma en Firefox, e non esvaecido coma en Chrome. Resáltase coma os botóns de meiga, onde Chrome mostra unha tarxeta e Firefox a escurece; e as tabs, que son rectángulos, non se solapan con ela coma as de Chrome (decisión 4) |
| As esquinas, con `Canvas::fill_rounded`: a cobertura de cada píxel pola súa distancia ao centro do círculo, calculada unha vez para as catro esquinas | A fórmula dos rectángulos redondos de Skia por GPU, por CPU coma todo meiga ([ADR 0002](adr/0002-windows-e-renderizado-cpu.md)): cun radio de 6, son 36 píxeles por esquina (decisión 4) |
| A liña: 2 píxeles, 1 por riba do fondo da barra, desde a esquerda da pastilla ata a dereita da última tab que se ve, ou do contador; a tab activa tápaa, cun trazo de 2 píxeles da cor por riba e polos lados, ata o fondo; sen liña se só se ve a etiqueta | Coma Chrome, onde o trazo baixa polas curvas dos pés da tab ata a liña: une a activa ao seu grupo e ao terminal. Firefox pasa a liña tamén baixo a tab seleccionada (decisión 5) |
| Pregado, só a etiqueta; coa activa dentro, a etiqueta, a activa e un contador «+N» das outras tabs do grupo: unha pastilla coma a etiqueta, da cor a un quinto sobre a barra, ou a un terzo baixo o punteiro, co «+N» da cor, que desprega o grupo | Coma Firefox, onde o contador é un círculo da cor ao 10 %. En Chrome a activa nunca queda nun grupo pregado, e a etiqueta non mostra ningunha conta; a de iTerm2 di cantas tabs ten o grupo (decisión 6) |
| O botón esquerdo prega ou desprega o grupo ao subir na etiqueta onde baixou, e cada clic conta; o do medio e o dereito non fan nada nela | Coma Chrome, que tampouco mira o dobre clic, e coma os botóns de meiga. O dereito de Chrome e de Firefox abre o editor do grupo; o de meiga, desde a 6.3, o menú do grupo ([§82](#82-a-xestión-dos-grupos-en-chrome-en-firefox-e-no-windows-terminal)) (decisión 7) |
| A etiqueta dun grupo pregado mostra, antes do nome, o primeiro indicador das súas tabs ocultas | Nin Chrome nin Firefox din na etiqueta nada das tabs ocultas: Chrome só pon un indicador de atención nos grupos compartidos (decisión 8) |
| Unha fila de elementos: as tabs que se ven, a etiqueta de cada grupo antes das súas tabs, e o contador; as tabs, todas do mesmo ancho, o que deixan as etiquetas e os contadores, de 100 a 240 píxeles; as ocultas, sen sitio; separadores só entre dúas tabs; e a franxa desprázase por elementos | Coma Chrome, onde a etiqueta ten un ancho fixo e as tabs dun grupo pregado non ocupan nada; e a franxa, coma desde a 2.8 ([§60](#60-moitas-tabs-noutros-terminais)), onde agora unha etiqueta é un paso, coma unha tab (decisión 9) |

O código explícase en [Código › meiga-core › `ui/tabbar.rs`](codigo/meiga-core.md#cratesmeiga-coresrcuitabbarrs), [Código › meiga › `tabbar.rs`](codigo/meiga.md#cratesmeigasrctabbarrs) e [Código › meiga-render › `canvas.rs`](codigo/meiga-render.md#cratesmeiga-rendersrccanvasrs).

## 82. A xestión dos grupos en Chrome, en Firefox e no Windows Terminal

**O menú dunha tab, en Chrome.** En Chromium 159.0.8154.59, o menú dunha tab ten no seu primeiro bloque *Add tab to new group*, se non hai ningún grupo onde meter a tab, nin nesta xanela nin noutra, ou, se o hai, o submenú *Add tab to group*; e despois *Remove from group*, só se a tab está nun grupo ([`Build`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_menu_model.cc#L324-L515), [os do grupo](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_menu_model.cc#L437-L483), [`ShouldShowSubmenu`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/existing_tab_group_sub_menu_model.cc#L189-L225), [os textos](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/app/generated_resources.grd#L11545-L11572)). O submenú empeza por *New group* e unha liña ([`existing_base_sub_menu_model.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/existing_base_sub_menu_model.cc#L75-L79)), e segue cos grupos da xanela, sen o da tab, na orde na que se crearon, e non na da barra, e despois cos das outras xanelas ([`existing_tab_group_sub_menu_model.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/existing_tab_group_sub_menu_model.cc#L67-L101), [os grupos](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/existing_tab_group_sub_menu_model.cc#L119-L144), [`ListTabGroups`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_group_model.cc#L25-L54)). Cada grupo leva antes do seu nome unha icona da súa cor, de 14 DIP ([`kIconSize`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/existing_tab_group_sub_menu_model.cc#L50), [`CreateMenuItemInfo`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/existing_tab_group_sub_menu_model.cc#L172-L186)); e un sen nome, no seu lugar, o título da súa primeira tab entre comiñas, cortado a 30 caracteres, e cantas outras ten: `"Title" and 2 other tabs`, `"Title" and 1 other tab` ou só `"Title"` ([L146–169](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/existing_tab_group_sub_menu_model.cc#L146-L169), [`GetGroupContentString`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/groups/tab_group_accessibility.cc#L27-L40), [o texto](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/app/generated_resources.grd#L11585-L11587)). O corte é o de `gfx::ElideString`, que quita os caracteres do medio e deixa tres puntos no seu sitio: con 10 caracteres, `Hello my name is Tom` queda en `Hell...Tom` ([`text_elider.h`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/gfx/text_elider.h#L104-L115), [`text_elider.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/gfx/text_elider.cc#L293-L329)). *Add tab to new group* e *New group* fan o grupo e abren xa o seu editor ([`ExecuteCommand`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/existing_base_sub_menu_model.cc#L47-L53), [`AddToNewGroupFromTab`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L3551-L3593)).

**O menú dunha tab, en Firefox.** Firefox 161 (`FIREFOX_161_0_RELEASE`) pon o mesmo despois de *New Tab to Right*: *Add Tab to New Group*, se non hai ningún grupo onde meter a tab, nin aberto nin pechado, ou, se o hai, o submenú *Add Tab to Group*; e *Remove from Group*, se a tab está nun grupo ([`main-popupset.inc.xhtml`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/base/content/main-popupset.inc.xhtml#L8-L51), [`tab-context-menu.js`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tab-context-menu.js#L683-L720), [L758–769](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tab-context-menu.js#L758-L769), [os textos](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/locales/en-US/browser/tabbrowser.ftl#L302-L322), [*Remove from Group*](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/locales/en-US/browser/tabbrowser.ftl#L383-L389)). O submenú ten *New Group*, unha liña, os grupos abertos de todas as xanelas, sen o da tab, primeiro o que se usou máis recentemente, outra liña e *Closed Groups*, un submenú cos grupos gardados ([`tabContextMenu.ftl`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/locales/en-US/browser/tabContextMenu.ftl#L12-L14), [L640–659](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tab-context-menu.js#L640-L659), [L722–742](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tab-context-menu.js#L722-L742), [`getAllTabGroups`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L4637-L4658), [*Closed Groups*](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/locales/en-US/browser/tabbrowser.ftl#L351-L352)). Cada grupo leva a súa cor e o seu nome, ou *Unnamed group* se non ten nome ([`_createTabGroupMenuItem`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tab-context-menu.js#L1221-L1256), [o texto](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/locales/en-US/browser/tabbrowser.ftl#L285-L286)). *Add Tab to New Group* e *New Group* fan o grupo e abren xa o seu panel ([`main-popupset.js`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/base/content/main-popupset.js#L55-L57), [L611–618](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/base/content/main-popupset.js#L611-L618), [`moveTabsToNewGroup`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tab-context-menu.js#L1383-L1409), [`addTabGroup`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L4402-L4409), [L9572–9574](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L9572-L9574)).

**O editor dun grupo.** Ningún dos dous ten un menú contextual do grupo: o botón dereito na etiqueta abre debaixo dela o editor do grupo, o mesmo que se abre ao crear un, en Chrome ao soltar o botón ([`tab_group_header.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L336-L357), [`tabgroup.mjs`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup.mjs#L200-L204)). O de Chrome é un globo co campo do nome, *Name this group*, que colle o foco, as nove cores e, debaixo, nun perfil normal, *New tab in group*, *Move group to new window*, *Close group*, unha liña e *Ungroup*, entre outros que dependen das funcións acesas e de se o grupo está gardado ou compartido, coma *Delete group* ([`tab_group_editor_bubble_view.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/groups/tab_group_editor_bubble_view.cc#L572-L706), [o sitio](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/groups/tab_group_editor_bubble_view.cc#L296-L305), [o foco](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/groups/tab_group_editor_bubble_view.cc#L232-L234), [os textos](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/app/generated_resources.grd#L12178-L12246)). O de Firefox é un panel, *Manage tab group*, co campo *Name*, as nove cores, *New tab in group*, *Move group to new window*, *Copy link in group*, *Save and close group*, *Ungroup tabs*, unha liña e *Delete group* ([`tabgroup-menu.js`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup-menu.js#L61-L137), [o panel](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup-menu.js#L227-L293), [o sitio](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup-menu.js#L853-L860), [os textos](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/locales/en-US/browser/tabbrowser.ftl#L233-L240), [L353–373](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/locales/en-US/browser/tabbrowser.ftl#L353-L373)). Nos dous, *New tab in group* abre unha tab despois da última do grupo, e móstraa ([`NewTabInGroupPressed`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/groups/tab_group_editor_bubble_view.cc#L1009-L1020), [`#handleNewTabInGroup`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup-menu.js#L1107-L1122), [`addAdjacentNewTab`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L3691-L3709)), e o nome cambia con cada tecla: nun grupo que xa existía, Esc pecha o editor, pero non desfai o que se escribiu ([`TitleFieldController`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/groups/tab_group_editor_bubble_view.cc#L1331-L1364), [`UpdateGroupVisuals`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/groups/tab_group_editor_bubble_view.cc#L420-L452), [L452–456](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup-menu.js#L452-L456), [L1071–1092](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup-menu.js#L1071-L1092)). Ao crear un grupo, o panel de Firefox chámase *Create tab group*, e ten *Cancel* e *Done*: *Cancel* e Esc desfán o grupo, e as súas tabs quedan fóra del; *Done*, Intro ou un clic fóra déixano ([`openCreateModal`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup-menu.js#L908-L929), [L1013–1069](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup-menu.js#L1013-L1069)). As súas probas comproban *Cancel*, Esc e pechar o panel doutro xeito ([`browser_tab_group_menu.js`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/test/browser/tabs/browser_tab_group_menu.js#L108-L136)).

**Pechar un grupo.** En Chrome, *Close group* pecha as tabs do grupo sen preguntar, e Alt+Maiús+W tamén ([`CloseGroupPressed`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/groups/tab_group_editor_bubble_view.cc#L1085-L1104), [`CloseTabGroup`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/browser_commands.cc#L1846-L1856)); se o grupo ten todas as tabs da xanela, abre antes unha tab nova fóra del, e móstraa, para que a xanela non peche ([`CloseAllTabsInGroup`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_strip_model.cc#L1380-L1406)). Chrome só pregunta ao borrar ou ao desagrupar un grupo gardado: *Delete tab group?* ou *Ungroup tab group?*, con *Cancel*, *Delete group* ou *Ungroup*, e *Don't ask again*, para non preguntar máis ([`DeleteSavedGroup`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/saved_tab_groups/saved_tab_group_utils.cc#L247-L327), [`UngroupSavedGroup`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/saved_tab_groups/saved_tab_group_utils.cc#L203-L244), [`MaybeShowDialog`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_group_deletion_dialog_controller.cc#L406-L432), [a caixa](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/tabs/tab_group_deletion_dialog_controller.cc#L491-L525), [os textos](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/app/generated_resources.grd#L12129-L12166)). En Firefox, *Delete group* tampouco pregunta: só os manexadores `beforeunload` das páxinas poden deter o peche ([`tabgroup-menu.js`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabgroup-menu.js#L531-L537), [`removeTabGroup`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/Tabbrowser.sys.mjs#L4433-L4451)); e un grupo con todas as tabs deixa a xanela aberta, cunha tab nova ([§80](#80-os-grupos-de-tabs-noutros-programas)).

**O teclado.** Os atallos dos grupos de Chrome, en Windows, son Alt+Maiús+C, unha tab nova no grupo da activa; Alt+Maiús+P, un grupo novo cunha tab nova, que abre o editor; Alt+Maiús+X e Alt+Maiús+Z, que mostran a primeira tab do grupo seguinte e a do anterior, dando a volta; e Alt+Maiús+W, que pecha o grupo da activa ([`accelerator_table.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/accelerator_table.cc#L312-L322), [`browser_commands.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/browser_commands.cc#L1824-L1923)). Chrome e Firefox teñen ademais un foco do teclado na barra: cunha etiqueta enfocada, Espazo e Intro pregan e despregan o grupo, e a tecla de menú abre o editor; en Chrome, tamén Maiús+F10, e Ctrl+← e Ctrl+→ moven o grupo; e en Firefox, Ctrl coas frechas leva o foco polas tabs e polas etiquetas ([`tab_group_header.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L270-L302), [L483–523](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab_group_header.cc#L483-L523), [`root_view.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/widget/root_view.cc#L206-L237), [`tabs.mjs`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabs.mjs#L577-L602), [L643–664](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabs.mjs#L643-L664), [L825–834](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/tabbrowser/content/tabs.mjs#L825-L834)). Nos dous, Ctrl+Maiús+G é *Find previous*, buscar cara atrás na páxina ([`accelerator_table.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/accelerator_table.cc#L66-L67), [`browser-sets.inc.xhtml`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/base/content/browser-sets.inc.xhtml#L281), [`browserSets.ftl`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/locales/en-US/browser/browserSets.ftl#L38-L39)).

**O Windows Terminal.** O Windows Terminal 1.25 non ten grupos ([§80](#80-os-grupos-de-tabs-noutros-programas)), pero o menú dunha tab empeza por *Change tab color* e *Rename tab* ([`Tab.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Tab.cpp#L1652-L1688), [a orde](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Tab.cpp#L1792-L1797), [os textos](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Resources/en-US/Resources.resw#L233-L244)). *Change tab color* é un elemento, e non un submenú coma o *Close* do mesmo menú ([§56](#56-os-menús-windows-winui-e-chrome)): abre debaixo da tab un panel con 16 cadrados de cor, en catro filas de catro, *Reset*, que quita a cor que se lle deu, e *Custom*, que abre ao seu lado un selector de cor, co seu código hexadecimal e *OK* ([`ColorPickupFlyout.xaml`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/ColorPickupFlyout.xaml#L1-L10), [os cadrados](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/ColorPickupFlyout.xaml#L20-L118), [o selector](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/ColorPickupFlyout.xaml#L120-L143), [`AttachColorPicker`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/Tab.cpp#L820-L853)). *Rename tab* abre o campo no sitio do título de [§67](#67-renomear-unha-tab-noutros-programas).

**Os submenús e as caixas de Windows.** Un menú de Windows abre o submenú dun elemento cando o punteiro leva nel o tempo de `SPI_GETMENUSHOWDELAY`, en milisegundos, que cambia `SPI_SETMENUSHOWDELAY` ([`SystemParametersInfoW`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow)). Os menús de Chrome len ese tempo en Windows, e, se Windows non o dá, esperan 400 ms ([`menu_config_win.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/menu/menu_config_win.cc#L24), [`menu_config.h`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/menu/menu_config.h#L172-L174)); Firefox tamén o le, e se falla usa 400 ms, «the Windows' default» ([`nsLookAndFeel.cpp`](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/widget/windows/nsLookAndFeel.cpp#L544-L548)). Chrome espérao cada vez que o punteiro cambia de elemento, antes de abrir o seu submenú e antes de pechar o que estaba aberto; e, segundo o seu comentario, coma os menús de Windows, deixa aberto un submenú aínda que o punteiro se afaste del ou pase por onde non hai elementos, polos camiños imprecisos do rato ([`menu_controller.cc`](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/menu/menu_controller.cc#L4452-L4467), [L2202–2213](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/menu/menu_controller.cc#L2202-L2213), [L2997–3054](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/menu/menu_controller.cc#L2997-L3054), [L3264–3268](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/menu/menu_controller.cc#L3264-L3268)). Co teclado, → e Intro ábreno co seu primeiro elemento marcado, e ← e Esc péchano; e Esc, sen submenú, pecha o menú ([L2408–2428](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/menu/menu_controller.cc#L2408-L2428), [L2443–2464](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/menu/menu_controller.cc#L2443-L2464), [L2487–2499](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/menu/menu_controller.cc#L2487-L2499), [L3892–3925](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/menu/menu_controller.cc#L3892-L3925)). O submenú vai á dereita do elemento, co seu primeiro elemento á altura del, ou á esquerda se non cabe na pantalla ([L3333–3368](https://github.com/chromium/chromium/blob/159.0.8154.59/ui/views/controls/menu/menu_controller.cc#L3333-L3368)). Nunha barra de menús de Windows, ← e → pasan ao menú anterior e ao seguinte, dando a volta, e Intro nun elemento que abre un menú ábreo co primeiro elemento marcado ([*Standard Keyboard Interface*](https://learn.microsoft.com/en-us/windows/win32/menurc/about-menus#standard-keyboard-interface)). E na caixa de mensaxe de Windows ([§47](#47-pegar-no-terminal-o-filtro-e-o-bracketed-paste)), `MB_OKCANCEL` pon *OK* e *Cancel*, e o botón escollido é o primeiro, salvo que `MB_DEFBUTTON2` escolla o segundo; Esc dá *Cancel* ([`MessageBoxW`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-messageboxw)).

**En meiga**, desde a 6.3 ([ADR 0046](adr/0046-a-xestion-dos-grupos.md)):

| Regra | Por que |
|---|---|
| No menú dunha tab, despois de *Restart tab*, unha liña e tres elementos que están sempre: *Add tab to new group*; *Add tab to group* ▸, cos outros grupos da xanela, na orde da barra, desactivado se non hai; e *Remove from group*, desactivado se a tab non está nun grupo | Chrome e Firefox mostran un ou outro dos dous primeiros, e o terceiro só cando vale; en meiga, coma no resto do menú, cada elemento está sempre no seu sitio ([§56](#56-os-menús-windows-winui-e-chrome)). Chrome pon os grupos na orde na que se crearon, e Firefox, primeiro o último que se usou; meiga, na orde na que se ven (decisión 1) |
| O botón dereito na etiqueta dun grupo ou no seu contador «+N», ao subir, abre no punteiro o menú do grupo: *Rename group*, *Colour* ▸, unha liña, *New tab in group*, *Collapse group* ou *Expand group*, unha liña, *Ungroup* e *Close group*. *New tab in group* abre unha tab co perfil por defecto despois da última do grupo, que se desprega, e móstraa | No canto do editor de Chrome e de Firefox, debaixo da etiqueta, que sería un control novo, co seu foco e as súas teclas, cando os menús e o campo das tabs xa estaban; e no punteiro, coma os menús de Windows. *New tab in group* fai o mesmo ca nos dous, e *Collapse group*, que eles non teñen, prega co teclado (decisión 2) |
| Os submenús, cun chevrón ▸ de 4 × 8 píxeles nunha columna de 16 que o menú só deixa se ten un: ábreos un clic, de seguido; →, Intro ou Espazo, co primeiro elemento marcado; e o punteiro, despois da pausa de `SPI_GETMENUSHOWDELAY`, que meiga le ao abrir a xanela e ao coller o foco, ou de 400 ms se Windows non a dá. Péchaos ←, Esc e o punteiro noutro elemento, despois da mesma pausa, salvo que volte antes; fóra dos elementos, seguen abertos. Van á dereita do menú, co primeiro elemento á altura do que os abre, que segue marcado, ou á esquerda se non caben na xanela | Coma os menús de Windows, que esperan esa pausa para abrir un submenú, e os de Chrome, que a esperan tamén para pechalo e o deixan aberto fóra dos elementos; Firefox tamén a le. Chrome mira se o submenú cabe na pantalla, e meiga, na súa xanela, onde debuxa os menús; e Espazo, que en Chrome non o abre, en meiga fai coma Intro (decisión 3) |
| Antes do texto de cada grupo e de cada cor, un cadrado de 12 × 12 da súa cor, nunha columna de 20 que o menú só deixa se ten algún; a cor que ten o grupo, en negra | Chrome pon antes de cada grupo unha icona da súa cor, de 14 DIP, e Firefox tamén lle pon a súa cor; e a negra, coma o perfil por defecto no menú dos perfís, no canto dunha marca (decisión 3) |
| Un grupo sen nome, nas listas: o título da súa primeira tab entre comiñas, cortado a 30 caracteres, o último «…», e cantas outras ten: `"pwsh" and 2 other tabs`, `"pwsh" and 1 other tab` ou só `"pwsh"` | Coma Chrome, onde o título di que hai no grupo; Firefox pon *Unnamed group*. Pero cortado polo final, coma os títulos das tabs, e non polo medio con tres puntos, coma Chrome (decisión 4) |
| *Rename group* abre un campo na etiqueta, co nome todo seleccionado, coas regras e as teclas do campo das tabs: Intro garda, e Esc non; mentres, a etiqueta ten o seu ancho máximo, 120 píxeles de texto, tamén nun grupo sen nome | Chrome e Firefox teñen o campo no seu editor, e cambian o nome con cada tecla, así que Esc xa non o desfai; meiga ten o campo no sitio do nome, coma o *Rename tab* do Windows Terminal e o das súas tabs ([§67](#67-renomear-unha-tab-noutros-programas)) (decisión 5) |
| *Add tab to new group* abre xa o campo do nome do grupo novo; Intro sen nome, ou Esc, déixano sen nome | Coma Chrome e Firefox, que abren o editor ao crear un grupo; e Esc deixa o grupo, coma en Chrome, onde queda tamén o que se escribiu, e non coma en Firefox, onde *Cancel* e Esc desfán o grupo (decisión 6) |
| Ctrl+Maiús+G (`group_menu`), que se pode cambiar ou liberar no `config.toml` ([§58](#58-os-atallos-de-teclado-as-teclas-virtuais-altgr-e-os-doutros-programas)), abre o menú do grupo da tab que se mostra ou, se non está nun, o do grupo máis próximo, á dereita e se non á esquerda, debaixo da súa etiqueta e co primeiro elemento marcado; nel, ← e → abren o menú do grupo anterior e o do seguinte, dando a volta; sen grupos, non fai nada | Chrome e Firefox chegan ás etiquetas co foco do teclado na barra, e alí a tecla de menú abre o editor; meiga non ten ese foco, e as frechas fan coma nunha barra de menús de Windows, e dan a volta coma Alt+Maiús+X e Alt+Maiús+Z en Chrome. Nos dous navegadores, Ctrl+Maiús+G é *Find previous* (decisión 7) |
| Pechar un grupo pregunta sempre, cunha caixa de Windows con OK e Cancel, e Cancel escollido (`MB_DEFBUTTON2`): `Close the group "build" and its 3 tabs?`; e, se a shell dalgunha das súas tabs ten unha orde en marcha, dío despois | Chrome e Firefox pechan sen preguntar, e Chrome só pregunta ao borrar ou ao desagrupar un grupo gardado; pero un grupo pode ter moitas tabs, e o plan pide a confirmación. A caixa é a de pechar tabs ([§72](#72-o-estado-de-cada-tab-noutros-programas)) (decisión 8) |
| Pechar un grupo que ten todas as tabs abre antes unha tab co perfil por defecto, ao final e fóra do grupo, e móstraa | Coma Chrome, e coma Firefox, que tamén deixa unha tab nova: pechar un grupo non pecha a xanela (decisión 9) |

O código explícase en [Código › meiga-core › `ui/menu.rs`](codigo/meiga-core.md#cratesmeiga-coresrcuimenurs), [Código › meiga › `menu.rs`](codigo/meiga.md#cratesmeigasrcmenurs), [› `tabs.rs`](codigo/meiga.md#cratesmeigasrctabsrs), [› `tabbar.rs`](codigo/meiga.md#cratesmeigasrctabbarrs) e [› `rename.rs`](codigo/meiga.md#cratesmeigasrcrenamers), e en [Código › meiga-win › `window.rs`](codigo/meiga-win.md#cratesmeiga-winsrcwindowrs).
