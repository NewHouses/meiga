# Mantemento M5 · ConPTY 1.25.261221001

> **Entrega:** [PR #82](https://github.com/NewHouses/meiga/pull/82), despois da subfase 9.4: o ConPTY 1.25.261221001, que arranxa dúas caídas da consola; de onde sae, agora das versións do Windows Terminal en GitHub, e non de nuget.org; e unha proba para as liñas que un programa empeza a ler na pantalla alternativa. O código de meiga non cambia. As medicións fixéronse nos *runners* da CI.

## Obxectivo

Poñer ao día o ConPTY que leva meiga. O do [M4](m4-conpty.md) tiña un erro do compilador, instrucións AVX sen garda, que quedou pendente desde a [8.5](8.5-ligazons.md) ata que Microsoft publicase un paquete arranxado. Está publicado desde o 22 de decembro, coma un anexo do Windows Terminal 1.25.3551.0, pero non en nuget.org, onde o miraba a CI: atopouse ao buscar a versión do Windows Terminal para a comparación da 9.5.

- **Feito cando:** meiga pasa todas as comprobacións co ConPTY novo, sen gastar máis, e a CI avisa dunha versión nova o luns seguinte a que saia.

## Que se fixo

| Arquivo | Para que | Explicación |
|---|---|---|
| `tools/fetch-conpty.ps1` | O ConPTY 1.25.261221001, o do Windows Terminal 1.25.3551.0: a versión, a do Windows Terminal que o trae e o SHA-256 do paquete. Descárgao dos anexos desa versión, en GitHub, e `-CheckLatest` mira alí se hai outro máis novo. | [Código › ferramentas](../codigo/ferramentas.md#toolsfetch-conptyps1) |
| `.github/workflows/ci.yml` | O job *ConPTY version* dálle ao script o *token* da execución: sen el, GitHub só responde 60 preguntas por hora a cada enderezo, e os *runners* comparten os seus. | [Código › .github](../codigo/github.md#job-conpty) |
| `crates/meiga-win/tests/conpty.rs` | Unha proba nova: a liña que un programa empezou a ler na pantalla alternativa chégalle na principal, se a alternativa remata mentres agarda. Un papel novo do axudante das probas, `liner`, fai de programa. | [Código › meiga-win › `tests/conpty.rs`](../codigo/meiga-win.md#cratesmeiga-wintestsconptyrs) |
| `README.md` e `tools/about.hbs` | De onde sae o paquete, tamén nos avisos de terceiros. | [Código › ferramentas › `about.hbs`](../codigo/ferramentas.md#toolsabouthbs) |
| `docs/adr/0011-fin-e-peche-das-sesions.md` | A decisión 11, a vixilancia da versión, mira agora en GitHub. | [ADR 0011](../adr/0011-fin-e-peche-das-sesions.md) |
| `docs/tecnoloxias.md` | A versión do ConPTY; que pasa cunha liña que se empeza a ler na pantalla alternativa; e de onde sae o paquete, e por que o seu SHA-256 non é o do de nuget.org. | [§31](../tecnoloxias.md#31-conpty-a-pseudoconsola-de-windows) e [§33](../tecnoloxias.md#33-nuget-e-as-sinaturas-authenticode) |
| `docs/codigo/` | A versión, en `ferramentas.md` e `meiga-core.md`; o script, en `ferramentas.md`; o job, en `github.md`; e a proba, en `meiga-win.md`. | [Código](../codigo/README.md) |
| `docs/subfases/README.md` | Esta fila, na táboa do mantemento. | [Subfases › Mantemento](README.md#mantemento) |

## O que trae o ConPTY novo

A 1.25.261221001 é a do Windows Terminal 1.25.3551.0, publicada o 22 de decembro ([notas da versión](https://github.com/microsoft/terminal/releases/tag/v1.25.3551.0)). Entre a do M4 e ela hai dez cambios ([a comparación](https://github.com/microsoft/terminal/compare/v1.25.3521.0...v1.25.3551.0)). Estes están na consola, que vai no `OpenConsole.exe` do paquete:

- **As lecturas dunha liña e a pantalla alternativa.** Unha lectura que empezara na pantalla alternativa usaba a súa memoria despois de borrada ([microsoft/terminal#21046](https://github.com/microsoft/terminal/pull/21046)). No ConPTY de Windows, a consola cae, e con ela todos os programas da tab: pasa, por exemplo, cando unha IA na terminal abre un editor ([#21029](https://github.com/microsoft/terminal/issues/21029)). Co do M4, na proba nova, a lectura cancelábase e o programa recibía unha liña baleira.
- **As instrucións AVX sen garda** ([#21082](https://github.com/microsoft/terminal/issues/21082)): a consola caía nun procesador sen AVX. Microsoft voltou ao compilador anterior ([#21098](https://github.com/microsoft/terminal/pull/21098)).
- **Menos traballo coa saída:** non busca as ligazóns que xa non se ven cada vez que se despraza o texto, se non hai ningunha ([#20972](https://github.com/microsoft/terminal/pull/20972)), nin prepara o rexistro de cada carácter se ninguén o grava ([#20975](https://github.com/microsoft/terminal/pull/20975)).
- **`CSI 8 t`,** a secuencia coa que un programa pide outro tamaño de xanela, conserva o alto ou o ancho que non diga ([#20994](https://github.com/microsoft/terminal/pull/20994)).

`conpty.dll` ten unha función nova, `ConptyDuplicateHostProcessHandle`, que dá o proceso da consola: o Windows Terminal úsaa para darlles a todas as consolas da tab activa a prioridade de primeiro plano ([#20963](https://github.com/microsoft/terminal/pull/20963)). meiga non a chama (*Pendente*). Os demais cambios son do Windows Terminal. As táboas coas que a consola mide os grafemas, que meiga copiou na 8.1, non cambian. O paquete mide 1 755 295 bytes; `conpty.dll`, 119 608 (antes, 117 048), e `OpenConsole.exe`, 1 090 872 (antes, 1 084 256), os dous asinados por Microsoft.

**De onde sae.** Cada versión do Windows Terminal trae o seu paquete entre os anexos, desde setembro de 2025. É o mesmo ca o de nuget.org: no do 1.25.261218001, dos seus dezanove arquivos só cambia a sinatura, porque nuget.org engade a súa; por iso o SHA-256 é outro. Alí están todos; en nuget.org faltan trece dos vinte e sete: o 31 de decembro, nove días despois, o novo aínda non estaba, e o job *ConPTY version* daba por última a versión con erros.

## Como se mediu

Nunha sonda propia da CI, `probe-m5`, co mesmo `meiga.exe`, o do paquete de `main`, co PGO, e os dous ConPTY, en catro *runners* `windows-2025`, coa pantalla a 1920 × 1080 e ao 150 %: por pares seguidos, en orde ABBA, despois dun par que non conta. A saída masiva, 14 pares de tres impresións en cada *runner*; e `ai-stream` e o *spinner*, 8 pares de 30 s de cada un. Compárase a razón entre o novo e o de antes en cada par, coa media xeométrica e o test de Wilcoxon.

## Decisións e alternativas descartadas

Tomounas a sesión a noite do 30 ao 31 de decembro, coa regra desa noite: sen preguntar, coa opción recomendada de cada dúbida.

| Decisión | Alternativa descartada | Motivo |
|---|---|---|
| Actualizar agora, co paquete de GitHub | Agardar a que chegue a nuget.org | Arranxa dúas caídas da consola, e unha delas pode pasar co uso de sempre, cunha IA que abre un editor. Pode tardar, ou non chegar. |
| Coller o paquete e mirar as versións só en GitHub | Os dous sitios, ou só a descarga | Un só sitio, o que os trae todos. Con nuget.org na comprobación, a CI seguiría dicindo que a versión con erros é a última. |
| Fixar tamén a versión do Windows Terminal, `$Release` | Buscala cada vez pola API | A descarga non depende da API nin dos seus límites, e o que se fixa vese no script. |
| O *token* da execución na CI, e ningún eiquí | Sempre sen el | Os *runners* comparten enderezos, e GitHub conta as preguntas por enderezo. Eiquí abonda sen el. |
| Unha proba de integración que falla co ConPTY de antes | Ningunha, ou unha que faga caer a consola | Garda o comportamento nos ConPTY que veñan. A caída non se repite sempre: depende do que ocupe a memoria borrada. |
| Medir na CI | Medir eiquí, coma no M4 | A sesión do Escritorio remoto estaba desconectada, e desconectada meiga non debuxa. |
| Non usar aínda `ConptyDuplicateHostProcessHandle` | Darlle a prioridade de primeiro plano ás consolas da tab activa, coma o Windows Terminal | Cambia o código de meiga e hai que medilo: apuntado en *Pendente*. |

## Como comprobar que todo está ben

> **Importante: usa PowerShell 7.** Todos os comandos son para PowerShell 7 (`pwsh`), no cartafol do repositorio. Para saber cal tes aberto, executa `$PSVersionTable.PSVersion`: o primeiro número ten que ser 7.

### No navegador

1. **A CI pasa.** No [PR #82](https://github.com/NewHouses/meiga/pull/82), os cinco *checks* obrigatorios en verde.

   **Resultado esperado**, en **Build and test (Windows)**, no paso *Download the ConPTY for the tests and the package*:

   ```text
   Microsoft.Windows.Console.ConPTY 1.25.261221001: downloaded from microsoft/terminal v1.25.3551.0, 1755295 bytes, with the expected SHA-256.
   conpty.dll: version 1.25.2612.21001, 119608 bytes, signed by Microsoft Corporation.
   OpenConsole.exe: version 1.25.2612.21001, 1090872 bytes, signed by Microsoft Corporation.
   ```

### Na túa máquina

2. **O ConPTY novo:**

   ```powershell
   .\tools\fetch-conpty.ps1
   ```

   **Resultado esperado:** a primeira vez, descarga o paquete, coma na CI (paso 1). As seguintes, `the package is already in …\target\conpty.`

3. **Non hai outro máis novo:**

   ```powershell
   .\tools\fetch-conpty.ps1 -CheckLatest
   ```

   **Resultado esperado:** `OK: 1.25.261221001 is the latest stable version of Microsoft.Windows.Console.ConPTY in the releases of microsoft/terminal.` Se Microsoft publica outra, o script falla e di cal é.

4. **A proba nova, soa:**

   ```powershell
   cargo test -p meiga-win --test conpty a_line_whose_reading
   ```

   **Resultado esperado:** `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out`, nun segundo e pico.

5. **Todas as probas:**

   ```powershell
   cargo test --workspace
   ```

   **Resultado esperado:** 1 345 probas e unha ignorada, unha máis ca na 9.4, en `tests/conpty.rs`: `30 passed; 0 failed; 1 ignored`.

## Resultados

| Comprobación | Resultado |
|---|---|
| fmt, clippy e test | Pasan: 1 345 probas e a ignorada (na 9.4, 1 344). |
| A proba nova | Co ConPTY do M4 falla as tres veces que se probou, con `read:""`; co novo, pasa sempre. |
| `-CheckLatest` | Co 1.25.261218001 fixado, falla e di que hai o 1.25.261221001, da v1.25.3551.0; co novo, pasa. |
| A saída masiva | Igual. Nos 56 pares, imprimir levou un 0,1 % menos co novo (máis en 27; p = 0,70); a consola gastou o mesmo (p = 0,81), e meiga, un 1,5 % menos (p = 0,02). |
| A IA e o *spinner* | Coa IA, a consola gasta un 3,5 % menos (menos en 24 dos 32 pares; p = 0,007), e co *spinner*, un 2,8 % menos (tamén en 24 dos 32; p = 0,01). meiga e DWM, igual nos dous, e todos espertan as mesmas veces. |
| CI | Unha execución a man na rama, tamén co job *ConPTY version*, que agora mira en GitHub; e a do PR, cos cinco *jobs* obrigatorios. |

## Pendente

- **A prioridade das consolas da tab activa:** o Windows Terminal dálles ás consolas e aos programas da tab activa a prioridade de primeiro plano e a calidade de servizo da súa xanela (`SetAdditionalForegroundBoostProcesses` e a QoS das xanelas, [microsoft/terminal#20963](https://github.com/microsoft/terminal/pull/20963)). Queda para estudalo, se se nota.
- O demais segue coma na [9.4](9.4-grella.md#pendente), agás a instrución AVX, que queda arranxada.

## Seguinte paso

Un mantemento coas comprobacións con xanela que quedaron pendentes, e despois a subfase 9.5 · Informe final: a comparativa de meiga co Warp e co Windows Terminal en todos os escenarios, e a decisión sobre que se publica.
