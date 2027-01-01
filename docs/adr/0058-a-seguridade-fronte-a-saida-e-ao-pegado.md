# ADR 0058 · A seguridade fronte á saída e ao pegado

- **Estado:** Aceptado; concretado polo [ADR 0067](0067-o-tema-claro-e-o-modo.md)
- **Data:** 2026-12-30
- **Relacionados:** [ADR 0003](0003-nucleo-vt-alacritty-terminal.md), [ADR 0007](0007-integracion-coa-shell.md), [ADR 0012](0012-fachada-do-terminal.md), [ADR 0015](0015-o-rato-a-seleccion-e-o-portapapeis.md), [ADR 0029](0029-o-titulo-da-tab-e-os-titulos-gardados.md), [ADR 0032](0032-o-escaner-osc.md), [ADR 0056](0056-as-ligazons-da-saida-e-os-dialogos.md)

As doce decisións tomáronse de noite, sen ti, coa túa regra para esa noite: sen preguntar as dúbidas, en cada unha a opción recomendada, apuntada para que a revises. A decisión 7 cambia unha decisión túa, a 3 do [ADR 0032](0032-o-escaner-osc.md): `vte` xa non recibe sempre todos os bytes dunha OSC. A 8 saíu da revisión do código, que atopou un erro de `vte` cos caracteres partidos entre dúas lecturas.

## Contexto

- **O que pide o plan.** A 8.7 pide resistir texto malicioso: *fuzzing* do escáner, con cargo-fuzz se funciona en Windows, e se non, con proptest; e revisar OSC 52, as ligazóns e o pegado. Está feita cando hai horas de *fuzzing* sen fallos e as políticas están revisadas.
- **O que tiña meiga.** O escáner le a saída antes de `vte`, e unha proba de proptest compárao con el en saídas partidas ao chou ([ADR 0032](0032-o-escaner-osc.md)). `vte` 0.15, con `std`, garda o texto dunha OSC nun `Vec` sen límite mentres non remata, e conserva despois a súa memoria: o ADR 0032 decidiu non limitalo, coma o Windows Terminal, porque unha copia de máis de 1 MiB con OSC 52 non copiaría nada (decisión 3). Os outros búferes que enche a saída teñen límite: os parámetros dunha secuencia, 32; o texto dunha DCS, SOS, PM ou APC, que non garda; unha actualización sincronizada, 2 MiB, que reserva ao crear cada terminal; os títulos, 1 000 unidades de UTF-16 e 10 gardados ([ADR 0029](0029-o-titulo-da-tab-e-os-titulos-gardados.md)); e as ligazóns, un URI de 2 083 bytes e un `id` de 250 ([ADR 0056](0056-as-ligazons-da-saida-e-os-dialogos.md)). OSC 52 só copia, e só desde a tab que se mostra, coa xanela enfocada e en primeiro plano; o dunha tab oculta descártase. O pegado quita os caracteres de control agás o tabulador e os fins de liña, que pasan a CR; sen *bracketed paste*, quita os brancos do final dunha soa liña, e pregunta antes de pegar varias ([ADR 0015](0015-o-rato-a-seleccion-e-o-portapapeis.md), decisión 6).
- **cargo-fuzz en Windows.** Funciona en `x86_64-pc-windows-msvc` co *nightly* e co AddressSanitizer de MSVC: libFuzzer compílase con MSVC, e o binario precisa no `PATH` o runtime do ASan das ferramentas que o ligaron; sen ASan non liga. Un *panic* remata co `abort` de Rust, que en Windows é `__fastfail`: libFuzzer non o colle, e non garda a entrada que o fixo. Co ASan de Windows, cada reserva de 2 MiB custa ~0,9 ms: `Terminal::new`, coa de `vte`, leva 1,6 ms, e sen ASan 0,05. O modo `-fork` de libFuzzer reparte un obxectivo entre varios procesos, tamén en Windows.
- **`vte` 0.15.** Empeza unha OSC nun `]` despois dun ESC, ou dun ESC e bytes que non saen do escape: os controis, que executa, agás CAN e SUB, que o rematan, e ESC, que o empeza outra vez; e DEL e os bytes desde 0x80, que ignora, coma `ESC \0 ]`, que o escáner non ve; e remátaa en BEL, CAN, SUB ou ESC. Cun carácter de dous bytes partido entre dúas chamadas, e despois del un byte por baixo de 0x80 e outro desde 0x80, trágase o primeiro deses dous (`advance_partial_utf8`): o espazo de «á é», ou un ESC, e entón mostra coma texto a súa secuencia.
- **Os outros terminais** ([Tecnoloxías › A seguridade fronte á saída e ao pegado](../tecnoloxias.md#94-a-seguridade-fronte-á-saída-e-ao-pegado)). O Windows Terminal copia con OSC 52, sen límite, coa xanela enfocada; Alacritty só copia; kitty garda ata 512 MiB, e pregunta antes de deixar ler; xterm non o deixa; foot, co foco do teclado. O texto dunha OSC: xterm, 20 000 bytes; GNOME VTE, 4 096 caracteres; kitty, 256 KiB; Ghostty, 8 MiB; o Windows Terminal, sen límite. Pegar: o Windows Terminal pregunta antes dun texto de máis de 5 120 unidades de UTF-16, tamén co *bracketed paste*, e dun de varias liñas sen el, e cando son as dúas cousas, só a das liñas; kitty pode preguntar con máis de 16 KiB. O Windows Terminal ten un *fuzzer* de libFuzzer para o seu parser; Alacritty e `vte`, ningún.

## Decisión

1. **O *fuzzing*, con cargo-fuzz en Windows** (de noite, sen ti): un crate propio, `fuzz/`, co seu *workspace* e o seu `Cargo.lock`, fóra do de meiga, para que libFuzzer e o *nightly* queden alí; os obxectivos compílanse co *nightly*, co ASan de MSVC e coas *debug assertions*. Un script, `tools/fuzz.ps1`, atopa o runtime do ASan con `vswhere`, compílaos e córreos á vez o tempo que se lle diga, con varios procesos cada un se se lle pide, e di se algún fallou e como repetilo.
2. **Cinco obxectivos** (de noite, sen ti): `scanner`, o escáner, coa saída partida en anacos ao chou, atopa o mesmo ca `vte`; `limit`, o que le o parser de cada lectura, cun límite de 1 a 64 bytes para que se alcance, é o que dá un modelo que le byte a byte, `vte` faino igual lido por partes ca dunha vez, e ningunha OSC pasa do límite; `terminal`, o terminal enteiro, coa saída e, polo medio, os cambios de tamaño e de historial, os desprazamentos, a selección, o punteiro, os reinicios e os finais das actualizacións sincronizadas: sen ningún *panic*, e o que mostra cabe no seu tamaño; `paste`, o texto pegado non leva controis agás o tabulador e CR, nin máis Intros ca fins de liña tiña o portapapeis, e as marcas do *bracketed paste* só van nos seus extremos; e `link`, o que mostra meiga dunha ligazón non agocha nada, unha que abre no navegador non leva espazos, comiñas nin controis, e unha ruta só abre neste equipo ou en WSL. Fóra das probas, as referencias de `scanner` e `limit` só se compilan coa *feature* `fuzzing` de `meiga-core`, que nada máis usa.
3. **Un *panic* garda a súa entrada** (de noite, sen ti): antes do `abort`, un *hook* dos obxectivos escribe a entrada que o fixo, `crash-` e o seu *hash*, no cartafol dos artefactos que lle dá libFuzzer.
4. **Un dicionario, e o corpus fóra do repositorio** (de noite, sen ti): `fuzz/vt.dict`, con escapes e os seus finais, as OSC da integración coa shell, do título, de OSC 52 e das ligazóns, modos, secuencias, caracteres anchos, de combinación, emoji e os que cambian a dirección do texto, e anacos de URI e de rutas. O corpus, os artefactos e os rexistros, no `.gitignore`.
5. **Na CI, un *job* que non é obrigatorio** (de noite, sen ti), *Fuzz (Windows)*: un minuto cada obxectivo en cada PR e en cada *push*, e 15 minutos os luns e a man, co corpus que deixan as execucións de `main` nunha caché; cargo-fuzz 0.13.2, desde o seu zip de GitHub, co seu SHA-256 fixado no fluxo. Non obrigatorio, porque o *nightly* pode romper só.
6. **As horas** (de noite, sen ti): cada obxectivo, polo menos 3 horas eiquí, os cinco á vez, con dous procesos cada un, sobre o código final; un fallo, arranxado e cunha proba que falla sen o arranxo.
7. **O límite dunha OSC: 8 MiB** (de noite, sen ti): os bytes do texto dunha OSC despois dos primeiros 8 MiB non chegan a `vte`, e antes do seu final vai un `!`, que ningún base64 leva: unha copia cortada con OSC 52 non copia nada, en vez dun anaco do texto. Cópiase ata 6 MiB de texto, en base64. O límite segue a `vte` exactamente, tamén nas OSC que o escáner non ve, coma `ESC \0 ]`, que senón o esquivarían cun só byte: ao final de cada lectura busca cara atrás o último ESC, CAN ou SUB, cun `memrchr3`, e mira se `vte` queda dentro dunha OSC e cantos bytes leva; nunha lectura non máis longa ca o límite, unha OSC que empeza e remata nela non o pode pasar, así que non mira cada ESC; unha máis longa, si. Os outros textos dunha OSC tan longa xa se ignoraban: un título de máis de 1 000 unidades, unha ligazón de máis de 2 083 bytes, unha cor que non casa. Isto cambia a decisión 3 do [ADR 0032](0032-o-escaner-osc.md), decidida contigo: revertelo é cambiar unha constante.
8. **Os caracteres partidos entre lecturas** (de noite, sen ti, despois da revisión do código): o final dun carácter de UTF-8 que unha lectura deixa incompleto, como moito 3 bytes, agarda pola seguinte, e `vte` recibe sempre os caracteres enteiros. Sen isto, `vte` perdía o byte despois do carácter, coma o espazo de «á é», e o límite podía cortar texto que `vte` mostraba, sen deixar pasar nunca máis do que garda. O mesmo fai `vte` cun carácter partido nunha OSC ou noutra secuencia: agardar non cambia o que le.
9. **OSC 52, coma ata agora** (de noite, sen ti): só copiar, nunca ler, coma o Windows Terminal e Alacritty; só desde a tab que se mostra, coa xanela enfocada e en primeiro plano; a copia dunha tab oculta descártase. Co límite da decisión 7, como moito 6 MiB de texto.
10. **Unha pregunta antes de pegar un texto longo** (de noite, sen ti), coma o Windows Terminal (`warning.largePaste`): de máis de 5 120 unidades de UTF-16, xa limpo, tamén co *bracketed paste*, coa mesma vista previa que a das liñas; se tamén ten varias liñas e o programa non pediu o *bracketed paste*, só a pregunta das liñas, que xa o mostra. Sen chave en `config.toml`, coma a das liñas. Isto concreta o [ADR 0015](0015-o-rato-a-seleccion-e-o-portapapeis.md) (decisión 6).
11. **As ligazóns, coma na 8.5** (de noite, sen ti): a política do [ADR 0056](0056-as-ligazons-da-saida-e-os-dialogos.md) queda, agora co obxectivo `link`. O que `check-links.ps1` non mira da descrición emerxente queda pendente: é da aparencia, e non da seguridade.
12. **O paso 13 do documento da 8.6** (de noite, sen ti): corríxese. O 200 % dunha sesión do Escritorio remoto vén do cliente, e eiquí non se pode cambiar.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Só proptest, coma ata agora | Non se guía pola cobertura do código, e o plan pídeo só se cargo-fuzz non funciona en Windows. |
| cargo-fuzz en WSL ou en Linux | meiga é de Windows, e o *fuzzing* ten que ir onde vai a CI; en Windows funciona. |
| Sen ASan (`-s none`) | Non liga en Windows: os contadores da cobertura dáos o runtime do ASan. |
| Só o obxectivo do escáner, o mínimo do plan | O texto malicioso chega ao terminal enteiro, ao límite, ao pegado e ás ligazóns. |
| O corpus no repositorio | Medra con cada execución, e son arquivos binarios; a caché da CI e o disco local gárdano. |
| Instalar cargo-fuzz na CI con `cargo install` | Un minuto ou dous máis en cada execución, para a mesma versión. `taiki-e/install-action` non o ten, e iría por `cargo-binstall`, sen *hash*. |
| Deixar a OSC sen límite, coma `vte` e o Windows Terminal (o ADR 0032) | Unha saída que empeza unha OSC e non a remata enche a memoria ata que meiga, con todas as súas tabs, cae. |
| 1 MiB ou menos, coma xterm (20 000 bytes) ou GNOME VTE (4 096 caracteres) | Corta as copias grandes con OSC 52, coma xa dixo o ADR 0032. |
| Gardar a OSC en meiga ata o seu final, e pasarlla a `vte` só se cabe | O dobre de memoria, e o límite estaría igual en meiga. |
| Cortar no escáner | O escáner non ve as OSC con bytes entre o ESC e o `]` (ADR 0032), e velas en cada `]` custaba un 8 % con listas e JSON; e parar en cada ESC, un 3–5 %. O límite só mira o último ESC de cada lectura. |
| Rematar a OSC cortada cun CAN, e pasar o resto coma texto | O resto chegaría á pantalla: megas de base64. |
| Cortar sen o `!` | Unha base64 cortada nun múltiplo de 4 bytes copia un anaco do texto: unha proba copiaba 6 291 453 bytes. |
| Deixar os caracteres partidos coma ata agora, e dicir que o límite pode cortar máis ca `vte` | `vte` seguiría perdendo un byte despois deles, tamén en texto normal. |
| Corrixir `vte` | É doutro proxecto, que meiga usa a través de `alacritty_terminal`; o arranxo en meiga son poucas liñas, e pódese levar alí despois. |
| A pregunta dos textos longos só sen *bracketed paste* | O Windows Terminal pregunta nos dous casos, e un texto moi longo pegado sen querer tamén sorprende a un programa que o recibe marcado. |
| Outro límite para o pegado, coma os 16 KiB de kitty | Os 5 KiB do Windows Terminal son os que coñece quen o usa en Windows. |
| Unha chave en `config.toml` para a pregunta | Coma a das liñas, que tampouco a ten (ADR 0015). |
| Deixar ler o portapapeis con OSC 52 | Un programa leríao sen que o usuario o saiba; nin o Windows Terminal nin Alacritty o fan. |

## Consecuencias

**Positivas:**

- O *fuzzing* atopou, en 20 s, un erro na referencia do proptest do escáner, desde a 5.6 (`518e2a7`): lía unha distribución de WSL en calquera marca 133, e o escáner, ben, só nunha B de bash.
- Tres horas de *fuzzing* dos cinco obxectivos á vez, con dous procesos cada un, sobre o código final, sen ningún fallo: uns 89,7 millóns de entradas ([Subfases › 8.7](../subfases/8.7-seguridade.md)).
- Unha saída maliciosa xa non enche a memoria cunha OSC sen fin: `vte` garda como moito 8 MiB por tab.
- Unha copia cortada con OSC 52 non copia nada, en vez dun anaco.
- Os dous ConPTY, o empaquetado e o de Windows, deixan pasar enteira e sen cambios unha copia con OSC 52 de 8 MiB, así que o límite que conta é o de meiga: unha sonda copiou os 6 242 304 bytes do texto dunha que cabe, e nada dunha que o pasa ([Subfases › 8.7](../subfases/8.7-seguridade.md)).
- `vte` xa non perde o byte despois dun carácter partido entre dúas lecturas.
- Pegar un texto longo pregunta antes, coma no Windows Terminal.
- Cada PR pasa un minuto de *fuzzing* por obxectivo, e os luns, quince.

**Negativas e riscos:**

- Unha copia con OSC 52 de máis de 6 MiB de texto non copia nada (a decisión 3 do ADR 0032 cambia).
- `vte` conserva a memoria da súa OSC máis longa, ata 8 MiB, ata que se pecha a tab.
- O `!` chega a `vte` coma parte do texto dunha OSC cortada: un título ou unha ligazón tan longos xa se ignoraban.
- O escáner segue sen ver as OSC 7, 9;9 e 133 con bytes entre o ESC e o `]`, coma decidiu o ADR 0032.
- O obxectivo `terminal` vai amodo co ASan de Windows, pola reserva de 2 MiB de cada terminal.
- O *job* da CI depende do *nightly*, que pode romper só; por iso non é obrigatorio.
- Unha pregunta máis ao pegar textos longos.
- Unha copia con OSC 52 de 8 MiB tarda uns segundos en pasar por ConPTY: de 6 a 8,5 s na sonda, co arranque de PowerShell; e o empaquetado entrégaa en lecturas de 1 KiB como moito, de 256 bytes de media.
- O que le o parser custa o 0,11–0,16 % do tempo do terminal, e o 1 % cunha copia OSC 52 de 4 MiB, que percorre enteira (medido co *benchmark* do escáner).

## Referencias

- `vte` v0.15.0: [o texto dunha OSC](https://github.com/alacritty/vte/blob/v0.15.0/src/lib.rs#L44-L66), [o escape](https://github.com/alacritty/vte/blob/v0.15.0/src/lib.rs#L339-L391), [a OSC](https://github.com/alacritty/vte/blob/v0.15.0/src/lib.rs#L407-L434), [os caracteres partidos](https://github.com/alacritty/vte/blob/v0.15.0/src/lib.rs#L668-L718), [a actualización sincronizada](https://github.com/alacritty/vte/blob/v0.15.0/src/ansi.rs#L35-L48) e [OSC 52](https://github.com/alacritty/vte/blob/v0.15.0/src/ansi.rs#L1482-L1494).
- [O *Rust Fuzz Book*, cargo-fuzz e Windows](https://rust-fuzz.github.io/book/cargo-fuzz/setup.html) e [cargo-fuzz 0.13.2](https://github.com/rust-fuzz/cargo-fuzz/releases/tag/0.13.2).
- Windows Terminal v1.25.3521.0: [as preguntas antes de pegar](https://github.com/microsoft/terminal/blob/v1.25.3521.0/src/cascadia/TerminalApp/TerminalPage.cpp#L2966-L3045).
- [Tecnoloxías › A seguridade fronte á saída e ao pegado](../tecnoloxias.md#94-a-seguridade-fronte-á-saída-e-ao-pegado).
- [Código › meiga-core › `term/limit.rs`](../codigo/meiga-core.md#cratesmeiga-coresrctermlimitrs), [› `term/scanner.rs`](../codigo/meiga-core.md#cratesmeiga-coresrctermscannerrs) e [› `paste.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcpasters); [Código › meiga › `clipboard.rs`](../codigo/meiga.md#cratesmeigasrcclipboardrs); [Código › fuzz](../codigo/fuzz.md); [Código › ferramentas › `fuzz.ps1`](../codigo/ferramentas.md#toolsfuzzps1); e [Código › .github › `ci.yml`](../codigo/github.md#githubworkflowsciyml).
- [Subfases › 8.7 · Seguridade](../subfases/8.7-seguridade.md).
