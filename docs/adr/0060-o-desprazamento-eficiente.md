# ADR 0060 · O desprazamento eficiente

- **Estado:** Aceptado; concretado polo [ADR 0069](0069-as-tabs-en-vertical.md)
- **Data:** 2026-12-30
- **Relacionados:** [ADR 0002](0002-windows-e-renderizado-cpu.md), [ADR 0005](0005-fios-e-fotogramas.md), [ADR 0010](0010-texto-con-directwrite.md), [ADR 0017](0017-os-fotogramas-por-escritorio-remoto.md), [ADR 0052](0052-os-grafemas-e-os-emoji-en-cor.md), [ADR 0054](0054-os-temas-e-a-aparencia.md), [ADR 0059](0059-os-perfis.md)

As decisións 1, 2, 3, 5, 6 e 7 tomáchelas ti nun formulario, despois do estudo, todas coa opción recomendada; a 8 e a 9 acordáronse na 9.1, coa lista dos puntos quentes ([ADR 0059](0059-os-perfis.md), decisión 8); e a 4 saíu das medicións e das revisións do código. Que a 3 quede coma a decidiches, despois de ver o que custa co polgar da barra, e de onde collen os píxeles as filas novas, na 4, decidiuno a sesión mentres non estabas, coa opción recomendada, e confirmáchelo o 2026-12-31, despois de integralo.

## Contexto

- **O que pide o plan.** Ao desprazar, mover o *framebuffer* con `memmove` e debuxar só as liñas novas; un *hash* por fila, para as pantallas que se reescriben enteiras; e desprazar tamén na xanela, para que DWM e o Escritorio remoto non a reciban enteira. A 9.2 está feita cando a saída masiva consome menos CPU ca na fase 1. Da 9.1 veñen catro arranxos: gardar o DC da xanela, as sombras do texto sen potencias, presentar menos e unha caché dos glifos máis grande.
- **Ao desprazar, meiga debuxaba todo.** `alacritty_terminal` marca danada a pantalla enteira, e meiga comparaba cada fila coa que había no mesmo sitio: case todas cambian. Unha liña nova coa pantalla chea custaba compoñer e presentar case toda a grella.
- **Mover os píxeles custa máis da metade ca debuxalos.** Nun banco, mover os 8 MB dunha xanela de 135 × 39 celas ao 150 % levou o 62 % do que leva debuxar todo o seu texto.
- **DWM non sabe que o texto se moveu.** Unha sonda na CI (`probe-9.2`, 52732787240 e 52739221530) desprazou unha fila por fotograma con `ScrollDC`, `ScrollWindowEx` e `BitBlt` dentro da xanela, e tamén co xeito do Windows Terminal, un *swap chain* de DXGI con `Present1` e o seu rectángulo de desprazamento. En todos, *Desktop Duplication* viu cambiada a parte que se despraza e ningunha rexión movida, e DWM gastou case o mesmo ca presentándoa enteira. Eiquí, por Escritorio remoto e sen GPU, o seu servizo tamén; e cada píxel que cambia custoulles aos dous xuntos unhas dez veces máis ca a meiga presentalo.
- **DWM sabe que cambiou só ata 16 copias por fotograma.** Con máis, toma a caixa de todas (52771866837 e 52774189768). Cunha soa por rectángulo non se chega; con varias, coma cando un rectángulo está partido na memoria, si, e o polgar da barra de desprazamento, na outra punta, fai que esa caixa sexa a xanela enteira.
- **A saída masiva non gastaba menos ca na fase 1.** Na CI, imprimir 50 MB custaba entre un 6 % menos e un 13 % máis de CPU ca na 1.10, segundo o *runner* (52732787240, 52741283844, 52756566962 e os dous de 52793258962); a primeira impresión de cada proceso, entre un 17 e un 26 % máis en catro deles, e un 12 % menos no outro. Nun banco, case a metade de debuxar esa primeira impresión ía en dar forma aos caracteres que non ten a fonte das celas, os chineses, os xaponeses e os coreanos do escenario: DirectWrite le as táboas de OpenType dunha fonte a primeira vez que as precisa unha `IDWriteFontFace`, e esquéceas con ela; e meiga, desde a 8.1, facía unha nova para cada carácter e soltábaa.
- **Ninguén pode ler unha saída masiva.** Entre dous fotogramas pasan centos de pantallas, e do anterior non queda nada.

## Decisión

1. **Unha táboa de filas** (decidido contigo): os píxeles do *framebuffer* non se moven. Unha táboa di en que fila da memoria está cada fila de píxeles; desprazar é cambiar a táboa, e só se compoñen as filas novas e a franxa da barra de desprazamento. O lenzo (`Canvas`) e as copias á xanela seguen a táboa, así que o resto do código non a ve. As filas voltan á súa orde ao debuxalo todo.
2. **As filas que se moveron atópanse polo contido** (parte da decisión 1): o *hash* do texto de cada fila vota a que distancia foi, e as celas, unha a unha, deciden. Así vale tamén para un editor que despraza unha parte da pantalla, para un programa que reescribe todas as súas filas máis arriba, coma moitas ferramentas de IA, e para a roda no historial. Sobre o degradado, no que o fondo depende da fila, co lampo da campá, e cun menú, o panel do explorador ou unha descrición emerxente por riba do terminal, nada se move, e debúxase coma antes.
3. **A xanela desprázase con `ScrollDC`** (decidido contigo): Windows copia os píxeles que xa ten, e só se presentan as filas novas. Se antes hai que pintar unha parte da xanela, ou Windows avisa de que non puido copiar algo, coma cunha parte dela fóra da pantalla, preséntase todo o que se desprazou; e se menos da metade das filas chegan ao seu sitio, non se despraza. DWM recibe igual a parte enteira, pero sae igual ou máis barato ca presentala: nun banco eiquí, por Escritorio remoto, un 44 % menos para meiga, un 10 % para DWM e un 16 % para o servizo; e en catro escenarios na CI, tamén por Escritorio remoto (52797107917), entre un 1 % máis e un 5,5 % menos para os tres xuntos. Na sesión do *runner*, sen Escritorio remoto, igual ou menos tamén, salvo no `ai-stream` co historial curto: alí DWM gasta entre un 13 e un 30 % máis ca na 9.1, porque o polgar da barra de desprazamento cambia en cada fila mentres o historial é curto (52787536572). Sen o polgar, ou cun historial longo, no que xa ten a súa lonxitude mínima e non cambia, a diferenza desaparece.
4. **Seis cortes na táboa, como moito** (das medicións e das revisións, despois do código): a primeira versión deixaba no seu sitio as filas en branco que non cambian, e a táboa ía quedando en moitos anacos; cada rectángulo era unha copia por anaco, pasábase das 16, e DWM recibía a xanela enteira. Agora as filas en branco van coas do lado; unha fila nova colle os píxeles da que estaba debaixo da que colle a de riba, se están libres, así que unha fila que cambia no medio, coma a liña actual dun editor, xira coas outras; e se aínda así a táboa pasa de sete anacos, debúxase todo unha vez, en orde. Mentres se despraza sempre a mesma distancia, unha parte queda en catro anacos, e dúas, en sete.
5. **10 fotogramas por segundo coa saída masiva** (decidido contigo): cando os saltos de liña desprazaron a pantalla enteira dúas veces ou máis entre dous fotogramas, en tres seguidos, os seguintes van cada 100 ms. Voltan ao ritmo do [ADR 0017](0017-os-fotogramas-por-escritorio-remoto.md) en canto pasan menos de dúas pantallas entre dous fotogramas, e durante un segundo desde a última tecla ou o último movemento do rato na xanela, que adianta tamén o que xa agardaba.
6. **As fontes de reserva, vivas** (decidido contigo; non estaba na lista da 9.1): `FontSystem` garda as últimas 32 `IDWriteFontFace` que escolleu a reserva, comparadas con `IDWriteFont3::Equals`. As formas son as mesmas.
7. **A caché dos glifos, de 8 192 ocos** (acordado na 9.1, e confirmado contigo cun dato novo: unha impresión do escenario só usa uns 2 600 ocos, que xa cabían, e axuda cando a saída dura). A memoria só medra cos glifos que se usan.
8. **O DC da xanela, gardado** (acordado na 9.1): a clase da xanela leva `CS_OWNDC`, e os fotogramas gardan o seu contexto; se Windows non colle un fotograma, o seguinte pídeo outra vez.
9. **As sombras do texto, sen unha potencia por cada unha** (acordado na 9.1): a fonte garda unha vez a luz de cada valor dunha canle, e a menor luz que se redondea a cada valor. Con máis cobertura, a luz só vai cara á do texto, así que o seu valor séguese paso a paso.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Mover os píxeles con `memmove`, coma dicía o plan | Só aforra un terzo do que custa compoñer a pantalla enteira; a táboa, o 97 %. |
| Seguir o que escribe o programa (os saltos de liña, as rexións e as ordes de desprazar) en vez do contido | Non ve os programas que reescriben as súas filas, nin a vista do historial; e habería que seguir cada orde do terminal. |
| Un *swap chain* de DXGI, coma o Windows Terminal | DWM e o Escritorio remoto gastaron o mesmo, meiga máis, e precisa Direct3D, que o [ADR 0002](0002-windows-e-renderizado-cpu.md) descarta. |
| Non desprazar a xanela, e presentar o que cambia | Por Escritorio remoto custa máis: cun log, un 31 % para meiga e un 6 % para o conxunto; na sesión dun *runner*, case o mesmo. |
| Desprazala só se non cambia nada máis no fotograma, coma o polgar da barra | Arranxa o `ai-stream` co historial curto, sen Escritorio remoto; pero por Escritorio remoto gasta ata un 4 % máis ca desprazala sempre. |
| Debuxar o polgar da barra menos veces mentres o texto se despraza | Só aforra ata que o historial ten unhas mil filas ao 150 %, ou unhas dúas mil ao 100 %, e o polgar chegaría tarde; queda anotado en [Subfases › 9.2](../subfases/9.2-desprazamento.md). |
| Un rectángulo por fila, só ata onde chega o seu texto | Serían entre un 12 e un 36 % menos de píxeles ca xuntándoos en oito, pero DWM xúntaos el en catro ou cinco, e con 17 toma a caixa de todos. |
| Tamén 15 fotogramas por segundo cun log rápido, por Escritorio remoto | DWM e o Escritorio remoto farían a metade do traballo tamén aí, pero o movemento veríase menos fluído; non o escolliches. |
| Non cambiar o ritmo coa saída masiva | O resto dos cambios só a deixaba un 3 % por debaixo da fase 1. |
| `GetTextComplexity`, para non dar forma ao texto simple, coma o Windows Terminal | Coas fontes vivas, aforraría un 10 % máis de debuxar a primeira saída masiva, a cambio doutro camiño para as mesmas formas. |

## Consecuencias

**Positivas:**

- Compoñer unha liña máis nunha pantalla chea custa un 97 % menos nun banco.
- Na CI, a saída masiva gasta entre un 22 e un 26 % menos ca na fase 1, e DWM, entre un 68 e un 71 % menos con ela; por Escritorio remoto, o seu servizo, un 77 % menos ca na 9.1; os números, en [Subfases › 9.2](../subfases/9.2-desprazamento.md).
- Os fotogramas pequenos, coma os do cursor ou dun *spinner*, tampouco piden nin soltan o DC, nin calculan potencias nunha cor nova.
- O primeiro carácter dunha fonte de reserva segue custando o mesmo; os seguintes, moito menos.

**Negativas e riscos:**

- O obxectivo do plan de que DWM e o Escritorio remoto non reciban a xanela enteira ao desprazar non se cumpre: ningún xeito de presentar o conseguiu. Só baixa coa saída masiva, porque son menos fotogramas.
- Ao rematar unha saída masiva, o último fotograma pode tardar ata 100 ms, en vez de 33 ou 17.
- Hai máis estado que ten que cadrar: a táboa, o que se moveu, o que queda por debuxar e o que queda por presentar. Por iso, unhas probas comparan cada fotograma dunha saída aleatoria con debuxalo todo, en celas e en píxeles, e `check-scroll.ps1` compara a xanela de verdade.
- A pantalla garda unha segunda copia das súas celas para comparalas, 123 KB cunha grella de 135 × 39.
- Cun menú, o panel do explorador ou unha descrición abertos, e sobre o degradado, desprazar custa coma antes.

## Referencias

- [`ScrollDC`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-scrolldc), [`GetUpdateRect`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getupdaterect) e [*Private Display Device Contexts*](https://learn.microsoft.com/en-us/windows/win32/gdi/private-display-device-contexts) (`CS_OWNDC`).
- [`IDXGISwapChain1::Present1`](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/nf-dxgi1_2-idxgiswapchain1-present1), [*Enhancing presentation with the flip model, dirty rectangles, and scrolled areas*](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/dxgi-1-2-presentation-improvements) e [*Desktop Duplication API*](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/desktop-dup-api).
- [`IDWriteFont3::Equals`](https://learn.microsoft.com/en-us/windows/win32/api/dwrite_3/nf-dwrite_3-idwritefont3-equals) e [`IDWriteTextAnalyzer1::GetTextComplexity`](https://learn.microsoft.com/en-us/windows/win32/api/dwrite_1/nf-dwrite_1-idwritetextanalyzer1-gettextcomplexity).
- O Windows Terminal v1.25.3131.0: [`AtlasEngine.r.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/AtlasEngine.r.cpp) (`_present`) e [`AtlasEngine.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/renderer/atlas/AtlasEngine.cpp) (`_mapRegularText`, con `GetTextComplexity`).
- foot: [*Faster rendering of scroll damage*](https://codeberg.org/dnkl/foot/issues/12).
- xterm: [`fastScroll`](https://invisible-island.net/xterm/manpage/xterm.html).
