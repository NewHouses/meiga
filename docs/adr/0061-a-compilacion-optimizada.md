# ADR 0061 · A compilación optimizada

- **Estado:** Aceptado
- **Data:** 2026-12-30
- **Relacionados:** [ADR 0001](0001-rust.md), [ADR 0006](0006-licenzas-e-dependencias.md), [ADR 0059](0059-os-perfis.md), [ADR 0060](0060-o-desprazamento-eficiente.md)

As oito decisións tomounas a sesión o 2026-12-30, mentres non estabas, cada unha coa opción recomendada, e confirmáchelas o 2026-12-31, despois de integralas.

## Contexto

- **O que pide o plan.** A 9.3 ten que sacarlle todo o proveito ao compilador: PGO con `cargo-pgo`, e avaliar `target-cpu=x86-64-v3` e mimalloc fronte ao asignador do sistema; e só adopta o que mellora nas medicións. A [1.1](../subfases/1.1-xanela.md) deixoulle tamén o *segment heap* de Windows, que se pide no manifesto, e a [9.1](../subfases/9.1-perfis.md), o parser, o 65,6 % da CPU da saída masiva.
- **De onde se parte.** O perfil `release` xa pide case todo: LTO do programa enteiro, unha soa unidade de xeración de código por crate e `panic = "abort"` ([Tecnoloxías › Perfís de compilación](../tecnoloxias.md#4-perfís-de-compilación)).
- **O que lle falta ao compilador é saber que corre.** Sen un perfil, adiviña que funcións e que ramas se usan máis. Coa optimización cun perfil (PGO), o programa compílase primeiro con contadores, corre cun traballo coma o de verdade, e compílase outra vez co que contou ([Tecnoloxías › PGO](../tecnoloxias.md#97-a-optimización-cun-perfil-pgo)).
- **Un perfil só vale para a mesma compilación.** O compilador busca nel cada función polo seu nome, e os nomes levan un identificador do seu crate que cambia coa versión de Rust, coa do crate e as súas dependencias, coas súas características e con `--target`. De 24 funcións que contou un exemplo do terminal, só catro se chamaban igual no `meiga.exe`. E se non atopa ningunha, non di nada.

## Decisión

1. **PGO, si.** En catro *runners* da CI, imprimir 50 MB gasta entre un 10 e un 17 % menos de CPU ca sen el; en dous, o `ai-stream`, un 12 e un 6 % menos, aínda que no primeiro parte pode ser ruído, porque alí tamén v3 baixou un 9 %; e o *spinner*, un 3 % (52810972633 e 52814603722). E non só coa carga do adestramento: cunha saída toda de cores, un 23 e un 19 % menos; con texto normal, un 5 %; e con `brackets`, listas dentro de listas, igual nun *runner* e un 5 % menos no outro (52818923076). A memoria, o arranque e o tamaño do `meiga.exe` quedan igual.
2. **Cun script propio, `tools/pgo.ps1`,** e non con `cargo-pgo`, coma dicía o plan. `cargo-pgo` pon as dúas opcións do compilador e chama a `llvm-profdata`; o traballo é adestrar meiga, que ese non fai, e sería unha ferramenta máis que instalar eiquí e na CI. O script súmalle as opcións ás de `.cargo/config.toml` coa de Cargo para iso (`target.<tripla>.rustflags`), así que o *runtime* de C segue ligado estaticamente.
3. **O adestramento son os escenarios da liña base que cambian a pantalla:** a saída masiva, 50 MB; o `ai-stream`, 20 s; e o *spinner*, 10 s; coa xanela maximizada e con `--draw-unseen`, para que meiga debuxe tamén coa sesión bloqueada ou o Escritorio remoto desconectado. Se no perfil o terminal leu ou presentou menos do que toca, o script falla: ese perfil diría que ler ou debuxar case non importa. O explorador non entra: vai igual de rápido co PGO sen adestralo.
4. **O perfil faise cada vez, e non se garda no repositorio.** Cunha versión nova de Rust ou dunha dependencia, un gardado quedaría inútil sen que nada o dixese.
5. **`tools/package.ps1` faino por defecto:** o meiga que se distribúe leva o PGO. `cargo build --release` segue igual, sen perfil, e `package.ps1 -NoPgo` empaqueta ese.
6. **Na CI, o primeiro *job* proba o meiga co PGO,** o mesmo que empaqueta, con todas as súas comprobacións con xanela; e os de Windows 10 e do 175 %, o de `cargo build --release`. Así pasan cos dous.
7. **`target-cpu=x86-64-v3`, non.** Nin só nin co PGO cambia nada de fóra do ruído: a saída masiva, entre un 2,5 % menos e un 0,6 % máis; o `ai-stream`, un 9 % menos nun *runner* e nada no outro; e o *spinner*, entre un 1,7 % menos e un 0,8 % máis. E ese meiga non arrincaría nun procesador sen AVX2. `memchr`, que é quen máis lle podería sacar, xa escolle AVX2 cando corre.
8. **mimalloc e o *segment heap* de Windows, tampouco.** Con mimalloc, a mesma CPU, entre un 2,8 % menos e un 2,1 % máis, e entre 7 e 12 MB máis de memoria privada, ademais dunha dependencia en C. Co *segment heap*, entre un 3,2 % menos e un 3,4 % máis de CPU, e entre 0,2 e 1,1 MB menos.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| `cargo-pgo`, coma dicía o plan | Unha ferramenta máis para dúas opcións e unha orde (decisión 2). |
| Gardar o perfil no repositorio, uns 210 KB | A compilación sería sempre a mesma e máis rápida, pero o perfil deixaría de valer con cada versión nova de Rust ou dunha dependencia, sen ningún aviso (decisión 4). |
| O perfil en `.cargo/config.toml`, para que o use tamén `cargo build` | Esas opcións valen para todos os perfís de Cargo, tamén o de desenvolvemento e o das probas. |
| Adestrar coas probas ou cos *benchmarks*, sen xanela | Son outras compilacións: as súas funcións chámanse doutro xeito, e o `meiga.exe` non as atopa. |
| Un perfil por mostras (`-Cprofile-sample-use`), sen contadores | Precisa gravalo cun perfilador que LLVM saiba ler; o de Windows, WPR, non é un deles. |
| BOLT, que reordena o executábel xa ligado | Só para os executábeis de Linux. |
| `target-cpu=native` | O meiga que se compila nunha máquina podería non arrincar noutra, e v3 xa dixo que non hai nada que gañar. |

## Consecuencias

**Positivas:**

- O meiga que se distribúe gasta menos CPU en todos os escenarios que cambian a pantalla, sen cambiar o seu código.
- As decisións 7 e 8 pechan dúas ideas que viñan da 1.1 e do plan: con números, non compensan.

**Negativas e riscos:**

- Empaquetar leva unhas tres veces máis: nun *runner*, compilar meiga pasa de 58 a 167 s. O primeiro *job* da CI leva uns dous minutos máis.
- Dous paquetes do mesmo código non son iguais byte a byte: cada adestramento conta un pouco distinto.
- O que o adestramento non corre, o compilador faino máis pequeno e non máis rápido. No explorador non se notou: a tecla máis lenta do filtro tardou 1,2 e 1,1 ms ata o seu fotograma, fronte a 1,2 sen perfil, cun orzamento de 16 (52814603722).
- Quen empaqueta precisa o compoñente `llvm-tools` de rustup, e un escritorio no que abrir a xanela.

## Referencias

- [*Profile-guided Optimization*](https://doc.rust-lang.org/rustc/profile-guided-optimization.html), na guía de rustc: os catro pasos, `--target` para que os `build.rs` non leven contadores, e o aviso que LLVM non dá por defecto cando non atopa unha función.
- [`build.rustflags`](https://doc.rust-lang.org/cargo/reference/config.html#buildrustflags), na referencia de Cargo: as opcións de `target.<tripla>.rustflags` e de `target.<cfg>.rustflags` xúntanse; `RUSTFLAGS` substitúeas.
- [`cargo-pgo`](https://github.com/Kobzol/cargo-pgo).
- [mimalloc](https://github.com/microsoft/mimalloc) e o seu [crate](https://crates.io/crates/mimalloc), na versión 3.7.3.
- [`heapType`](https://learn.microsoft.com/en-us/windows/win32/sbscs/application-manifests#heaptype), no manifesto dunha aplicación.
- [Os niveis de x86-64](https://gitlab.com/x86-psABIs/x86-64-ABI), no seu ABI: v3 engade AVX2, BMI e FMA, entre outras.
