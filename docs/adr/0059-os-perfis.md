# ADR 0059 · Os perfís

- **Estado:** Aceptado; a lista dos puntos quentes (decisión 8), acordada contigo o 2026-12-30 ás 10:43
- **Data:** 2026-12-30
- **Relacionados:** [ADR 0005](0005-fios-e-fotogramas.md), [ADR 0017](0017-os-fotogramas-por-escritorio-remoto.md), [ADR 0028](0028-as-sesions-fora-do-fio-da-xanela.md), [ADR 0054](0054-os-temas-e-a-aparencia.md), [ADR 0057](0057-a-robustez-do-contorno.md), [ADR 0058](0058-a-seguridade-fronte-a-saida-e-ao-pegado.md)

As oito decisións tomáronse de noite, sen ti, coa túa regra para esa noite: sen preguntar as dúbidas, en cada unha a opción recomendada, apuntada para que a revises. A 8 era unha proposta, porque a 9.1 está feita cando acordamos que imos optimizar: acordámola tal cal o 2026-12-30 ás 10:43.

## Contexto

- **O que pide o plan.** A 9.1 pide perfís con WPR/WPA en todos os escenarios e unha lista priorizada de puntos quentes; entre eles, en que gasta meiga a CPU en modo núcleo no uso real, que foi as tres cuartas partes nun día de traballo ([Subfases › 2.10](../subfases/2.10-porta.md)), e de onde veñen os atrancos duns 200 ms ao crear un proceso, que desde o M3 só atrasan a primeira saída do programa. Está feita cando acordamos que imos optimizar. Outras subfases deixáronlle tamén os traballadores do *thread pool* que espertan despois dunha busca e a busca tecleada coa máquina ocupada ([Subfases › 5.7](../subfases/5.7-porta.md)), e o terminal un 14–22 % máis lento coa saída `brackets` ([Subfases › 8.7](../subfases/8.7-seguridade.md)).
- **O que tiña meiga.** Os escenarios de carga da liña base (`tools/perf/scenarios/`) e a súa medición, que di canto gasta un terminal pero non en que ([Tecnoloxías › Medición do rendemento](../tecnoloxias.md#19-medición-do-rendemento)); e o perfil `profiling` de Cargo, o de `release` cos nomes das funcións, desde a 0.3, para os perfís da fase 9 ([Tecnoloxías › Perfís de compilación](../tecnoloxias.md#4-perfís-de-compilación)).
- **WPR precisa administrador.** Gravar unha sesión do núcleo de ETW precisa unha PowerShell elevada; analizar a traza, non ([Tecnoloxías › Os perfís con WPR](../tecnoloxias.md#95-os-perfís-con-wpr)). Os *runners* de Windows de GitHub corren elevados e traen o Windows Performance Toolkit, con xperf e WPA; pero o seu Defender non ten a protección en tempo real, e neles non hai uso real.
- **Os perfís de WPR perden eventos nun *runner*.** Unha sonda (`probe-9.1`) gravou con `CPU` 30 s do `ai-stream`, e perdeu 6 108 eventos nunha traza de 128 MiB; e con `GeneralProfile` 19 s en repouso, e perdeu 249 322. xperf non le unha traza con eventos perdidos sen `-tle`.
- **Gravar tamén custa.** Para gardar a pila de cada evento, o núcleo percórrea dentro do propio proceso: unha parte das mostras de meiga no núcleo é ese camiño, que sen a gravación non existe.

## Decisión

1. **Onde se gravan** (de noite, sen ti): nos *runners* da CI, que están elevados, todos os escenarios; e eiquí, só o que alí non se ve, o uso real e os atrancos ao crear un proceso, cando poidas abrir unha PowerShell elevada. Os atrancos gravámolos o 2026-12-30, cunha PowerShell elevada que aceptaches co UAC; o uso real queda pendente.
2. **Un perfil de WPR propio** (de noite, sen ti), `tools/perf/meiga.wprp`: as mostras da CPU, os cambios de contexto e os fíos listos, coas súas pilas, e os procesos, os fíos e as imaxes, que dan os nomes; nada máis, con 128 búferes de 1 MB, a un arquivo. Nos *runners*, ningún evento perdido, con trazas de 24 a 114 MB por minuto.
3. **Os escenarios da liña base, e o arranque** (de noite, sen ti): `tools/perf/profile.ps1` arranca meiga, do perfil `profiling`, coma na liña base da 0.8, con 5 tabs de PowerShell 7 sen perfil e a primeira diante: o repouso; o *spinner* a 10 Hz na primeira; o *spinner* en 5 tabs de fondo; o `ai-stream`; e a saída masiva, un arquivo de 50 MB. Grava 60 s de cada un, coma cada fiestra da liña base, despois de 5 s de quecemento; a saída masiva, mentres se imprime. E o arranque, meiga aberta e pechada dez veces.
4. **O resumo, con xperf** (de noite, sen ti): `tools/perf/profile-report.ps1` le cada traza sen administrador, cos símbolos de meiga e os de Microsoft, e escribe en Markdown e CSV a CPU de cada proceso, a de meiga en modo usuario e núcleo e por módulo, as súas funcións exclusivas e inclusivas, as chamadas ao sistema que custan CPU no núcleo, e o que custan os camiños das pilas de ETW.
5. **Os símbolos** (de noite, sen ti): os de meiga, do `.pdb` do perfil `profiling`, que vai coa traza; os de Microsoft, do seu servidor público, gardados en `.perf\symbols`, fóra de Git.
6. **Na CI, un *job* que só corre a man** (de noite, sen ti), *Profiles (Windows)*: grava os seis, resúmeos e sube as trazas, cos informes, `meiga.exe` e o seu `.pdb`, para abrilas en WPA. Non é obrigatorio, e non corre en cada PR: os perfís non xulgan nada, e gravalos leva uns 9 minutos.
7. **O que custa gravar, á parte** (de noite, sen ti): o resumo separa as mostras dos camiños das pilas de ETW, do 3 % das de meiga coa saída masiva ao 40 % co *spinner* de fondo.
8. **A lista dos puntos quentes** (acordada contigo), por orde: gardar o DC da xanela, que agora se pide e se solta en cada fotograma; calcular unha vez a táboa da gama das sombras do texto, que agora se calcula en cada cor nova; presentar menos, coma xa pide a 9.2; e máis *slots* na caché dos glifos, que coa saída masiva se queda curta: cada bloque do escenario precisa 5 065, e ten 4 096. Os catro, na 9.2. O parser, na 9.3, co PGO. Ler menos as tabs de fondo, o arranque e o espertar da xanela, nada agora. Os números e o porqué de cada un, en [Subfases › 9.1](../subfases/9.1-perfis.md).

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Gravar só eiquí | Precisa unha PowerShell elevada, que de noite non hai; e as probas fainas a sesión, non ti. |
| Gravar só na CI | Os *runners* non teñen o antivirus en tempo real nin o uso real: os atrancos ao crear un proceso e a CPU do núcleo no uso real só se ven eiquí. |
| Os perfís `CPU` ou `GeneralProfile` de WPR | Perderon eventos nun *runner*, cos seus búferes. |
| Só o `ai-stream`, o máis parecido ao uso real con Copilot CLI | O plan pide todos os escenarios, e cada un mostra unha parte: o *spinner*, presentar; o de fondo, ler; a saída masiva, o parser e os glifos. |
| wpaexporter, que exporta as táboas de WPA | Precisa un `.wpaProfile` feito en WPA, á man. |
| TraceProcessor, a biblioteca de .NET que le os `.etl` | Un paquete de NuGet máis para algo que xperf xa dá. |
| O *job* en cada PR, ou nos luns | Uns 9 minutos e centos de megas cada vez, para uns perfís que non xulgan nada. |

## Consecuencias

**Positivas:**

- Hai perfís de todos os escenarios da liña base e do arranque, nunha CI que se pode repetir, e un resumo de cada un, con meiga e os seus nomes.
- Saben en que vai a CPU de meiga en modo núcleo: presentar cada fotograma, pedir o DC da xanela, espertala e ler a saída.
- Atoparon tres arranxos pequenos e seguros: o DC, a táboa da gama e unha caché dos glifos máis grande para a saída masiva.
- Nos *runners*, meiga queda moi por debaixo dos seus orzamentos en todos os escenarios.

**Negativas e riscos:**

- O uso real segue sen perfil: precisa unha PowerShell elevada eiquí e un día de traballo mentres WPR grava, con trazas de varios GB.
- Os traballadores do *thread pool* despois dunha busca e a busca coa máquina ocupada (5.7) tampouco teñen perfil: o kit do explorador non corre na CI.
- Os números dos *runners* cambian dun a outro, coma toda a CI: a saída masiva imprimiuse en 0,775 s nunha sonda e en 1,381 s noutra.
- Con poucas mostras, as porcentaxes dos escenarios lixeiros son aproximadas: o *spinner* de fondo ten 87 en 60 s.
- O primeiro resumo baixa 1 GB de símbolos de Windows.

## Referencias

- [Windows Performance Recorder](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/windows-performance-recorder) e [*Authoring Recording Profiles*](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/authoring-recording-profiles).
- [Windows Performance Toolkit](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/) e [xperf](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/xperf-command-line-reference).
- [*Event Tracing for Windows*](https://learn.microsoft.com/en-us/windows/win32/etw/event-tracing-portal).
- O perfil de WPR do Windows Terminal: [`src/Terminal.wprp`](https://github.com/microsoft/terminal/blob/main/src/Terminal.wprp).
