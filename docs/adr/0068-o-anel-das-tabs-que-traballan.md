# ADR 0068 · O anel das tabs que traballan

- **Estado:** Aceptado; concretado polo [ADR 0069](0069-as-tabs-en-vertical.md), que move a súa opción de sección
- **Data:** 2027-01-01
- **Relacionados:** [ADR 0005](0005-fios-e-fotogramas.md), [ADR 0025](0025-moitas-tabs-e-os-indicadores.md), [ADR 0032](0032-o-escaner-osc.md), [ADR 0036](0036-o-estado-de-cada-tab.md), [ADR 0045](0045-a-visualizacion-dos-grupos.md), [ADR 0055](0055-a-configuracion-completa.md), [ADR 0066](0066-a-paxina-de-configuracion.md)

Pedíchelo ti, o 2026-12-31: «cando copilot este traballando ou haia un comando correndo na terminal, quero que haia un spin de traballo no tab mostrando que hai un proceso correndo». O resto é da sesión.

## Contexto

- **meiga xa sabe cando corre un comando.** PowerShell e bash dino coas súas marcas, e cmd, co título ([ADR 0036](0036-o-estado-de-cada-tab.md), decisión 3). Ata agora só servía para preguntar antes de pechar e para o explorador.
- **Para Copilot non abonda.** É un comando que queda aberto horas, e case todo o tempo agarda por ti. Pasa o mesmo con vim ou con `less`.
- **Hai dúas secuencias coas que un programa di se traballa:**
  - OSC 9;4 é a de ConEmu. O Windows Terminal debuxa con ela un anel na tab. `dotnet build` escríbea sempre; Copilot e cargo, só nos terminais que coñecen, e meiga non é un deles.
  - OSC 7501, do *Program Status Protocol*, é máis nova: di con palabras o estado de cada parte do programa. Copilot escríbea sempre.
- **Na barra non se movía nada** ([ADR 0025](0025-moitas-tabs-e-os-indicadores.md), decisión 7). O que se move precisa un temporizador, e meiga non traballa en repouso.
- **Windows deixa apagar as animacións, pero non sempre as apaga quen usa o equipo.** Moitas imaxes de escritorio remoto tráenas apagadas para todos. Chrome e o Windows Terminal non miran esa opción nos seus aneis.

## Decisión

1. **Un anel que xira, antes do título da tab.** Mide dúas celas de ancho, e é da cor do título. Vese tamén na tab que se mostra, e na etiqueta dun grupo pregado, polas tabs que garda. Segue habendo un só indicador por tab: o fin do programa, a campá, o anel ou a actividade, por esta orde. Se algo remata nunha tab oculta, no sitio do anel queda o ● da actividade.
2. **Se algo traballa, dio o primeiro destes que teña algo que dicir:**
   1. os estados de OSC 7501: traballa se algún é `working`; se ningún o é, non;
   2. o progreso de OSC 9;4, cos estados 1, unha porcentaxe, e 3, sen ela. O erro e a pausa non contan;
   3. un programa interactivo, que agarda por ti: o que colle a pantalla enteira, o rato ou as teclas do cursor, ou pide que o pegado veña entre marcas, coma vim, ou coma `less`, co que se le `git log`;
   4. a shell: PowerShell e bash, desde a marca C ata a D. En cmd, se o título cambiou desde o último *prompt*, e non é o seu.

   O que dixeron os programas esquécese co seguinte *prompt* e ao reiniciar a tab. Cando o programa da tab rematou, nada traballa.
3. **Sae ao medio segundo, e vaise no momento.** Así, un `ls` non o mostra.
4. **Doce pasos, un cada 80 ms, e só mentres se ve.** Cada paso debuxa só o cadrado do anel: 14 × 28 píxeles, ao 100 %. Todos os aneis xiran xuntos, co temporizador dos fotogramas. Se non hai ningún á vista, non hai temporizador. Coa xanela minimizada ou noutro escritorio, ou coa sesión bloqueada, non se debuxa nada, coma sempre.
5. **`spinner = false` quítao.** Na páxina de configuración é a fila «Show the tabs that are working», en *Terminal*. Por defecto, hai anel.
6. **Xira aínda que Windows teña as animacións apagadas,** coma en Chrome e no Windows Terminal. Quen non queira que nada se mova ten a opción de antes.
7. **meiga dille a quen pregunta que entende OSC 7501,** antes de contestar ás outras preguntas: o programa mira que resposta chega primeiro. Del só usa o estado e o nome de cada parte, e garda ata 64 partes, o mínimo que pide. Mentres hai algunha, o progreso de OSC 9;4 non conta. No *prompt* esquéceas todas; o protocolo deixaría as que remataron ou fallaron, que meiga non mostra.

Isto cambia catro cousas doutros ADR: a barra non tiña animacións, e un indicador que se move estaba descartado (ADR 0025, decisión 7); entre a campá e a actividade hai agora outro indicador (a mesma decisión); o escáner le tamén OSC 7501 e 9;4 (ADR 0032, decisións 1 e 4); e en cmd un título que non é o seu non abonda para o anel, aínda que si para preguntar antes de pechar e para o explorador, que non cambian (ADR 0036, decisión 3).

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Só as marcas da shell | Con Copilot aberto, o anel xiraría sempre. |
| Só o que din os programas, coma o Windows Terminal | Poucos o din: `dotnet build` si, pero `git`, `gh` e `ping` non. |
| Mirar se sae texto, ou canta CPU gasta | Un comando que calcula calado non traballaría, e un reloxo na pantalla traballaría sempre. |
| Mirar que procesos ten abertos a shell | Habería que preguntarllo a Windows cada pouco, e un programa que agarda por ti tamén é un proceso. |
| En cmd, calquera título que non sexa o seu | Despois de `title`, que cambia o de cmd, xiraría sempre. |
| Un símbolo quieto | Pedíchelo que xirase, e parecería o da actividade. |
| Os puntos de braille que xiran en moitos programas | Dependen da fonte. O anel debúxao meiga, igual con todas. |
| A porcentaxe no anel, coma o Windows Terminal | Dina poucos programas, e en 14 píxeles case non se ve. Pódese engadir despois. |
| Non xirar coas animacións de Windows apagadas | En moitos escritorios remotos non habería anel, sen que ninguén o pedise. |
| Mostralo sen agardar | Aparecería e marcharía con cada comando. |

## Consecuencias

**Positivas:**

- Vese dunha ollada que tabs traballan e cales agardan por ti, tamén as de Copilot.
- Calquera outro programa que escriba OSC 7501 ou 9;4 ten o seu anel, sen tocar meiga.
- Sen dependencias nin fíos novos, e en repouso segue sen correr nada.
- `check-spinner.ps1` comproba na CI, na xanela de verdade, cando sae o anel, que xira, que só se debuxa el e que para.

**Negativas e riscos:**

- Mentres se ve un anel, meiga debuxa 12,5 veces por segundo, tamén se outra xanela a tapa. Medido: arredor do 0,2 % dun núcleo, sen contar o que lle custa a Windows poñelo na pantalla. Sen ningún anel, cero.
- Un programa de pantalla completa que non di nada, coma vim ou htop, non ten anel, aínda que estea traballando.
- Un programa que agarda por ti e non se nota, coma o PowerShell que abres dentro doutro, teno ata que o pechas.
- Nunha tab sen as marcas da shell, coma a de ssh, só hai anel se o programa di que traballa.
- Se un programa morre dicindo que traballa, o anel queda ata o seguinte *prompt*.
- O título móvese tres celas cando sae o anel, e outra vez cando marcha.

## Referencias

- [Program Status Protocol](https://www.superlogical.com/rex/docs/build/program-status): OSC 7501.
- OSC 9;4: [ConEmu](https://conemu.github.io/en/AnsiEscapeCodes.html#ConEmu_specific_OSC) e [o anel do Windows Terminal](https://learn.microsoft.com/windows/terminal/tutorials/progress-bar-sequences).
- cargo 0.93.0: [en que terminais escribe o progreso](https://github.com/rust-lang/cargo/blob/0.93.0/src/cargo/core/shell.rs#L598-L604).
- Os aneis que non miran as animacións de Windows: [o das tabs de Chromium 159.0.8154.59](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/ui/views/tabs/tab/tab_icon.cc) e [o de WinUI 2](https://github.com/microsoft/microsoft-ui-xaml/blob/winui2/main/dev/ProgressRing/ProgressRing.cpp), que é o do Windows Terminal.
- As animacións apagadas para todos: [Virtual Desktop Optimization Tool](https://github.com/The-Virtual-Desktop-Team/Virtual-Desktop-Optimization-Tool/blob/main/2009/ConfigurationFiles/DefaultUserSettings.json), en `UserPreferencesMask`.
- WCAG 2.2: [poder parar ou agochar o que se move](https://www.w3.org/TR/WCAG22/#pause-stop-hide).
- Tecnoloxías: [O estado dos programas](../tecnoloxias.md#103-o-estado-dos-programas-osc-7501-e-94).
- Código › meiga-core: [`term/work.rs`](../codigo/meiga-core.md#cratesmeiga-coresrctermworkrs) e [`ui/spinner.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcuispinnerrs).
- Código › meiga: [`tabs.rs`](../codigo/meiga.md#cratesmeigasrctabsrs) e [`tabbar.rs`](../codigo/meiga.md#cratesmeigasrctabbarrs).
