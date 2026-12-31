# ADR 0064 · A icona

- **Estado:** Aceptado
- **Data:** 2026-12-31
- **Relacionados:** [ADR 0006](0006-licenzas-e-dependencias.md), [ADR 0054](0054-os-temas-e-a-aparencia.md)

A decisión 1 tomáchela ti nun formulario, o 2026-12-31, despois de ver tres debuxos nunha páxina. As outras son da sesión.

## Contexto

- **meiga non tiña ningunha icona.** Nin `meiga.exe` nin a súa xanela levaban ningunha, e Windows poñía na barra de tarefas, en Alt+Tab e no Explorador a dos programas que non a teñen. Tampouco levaba o seu nome nin a súa versión: o Administrador de tarefas e as propiedades do arquivo só tiñan «meiga.exe».
- **De onde a colle Windows.** O Explorador e os accesos directos, do `.exe`: o primeiro grupo de iconas dos seus recursos. A barra de tarefas e Alt+Tab, da xanela, salvo que o programa estea ancorado na barra: pídenlla coa mensaxe `WM_GETICON`. Un programa pode darlle antes a Windows unha pequena e unha grande (`WM_SETICON`), e entón contesta Windows por el.
- **Cada barra de tarefas pregunta cos puntos por polgada do seu monitor,** que van na mensaxe. E mostra a icona a 24 píxeles ao 100 %, e non a 32, o tamaño que di Windows para a grande (`SM_CXICON`): en capturas, unha de 32 sae reducida, e algo borrosa; unha de 24, tal cal.
- **O Windows Terminal** (v1.25.3551.0, `src/cascadia/WindowsTerminal/icon.cpp`, L32–56) carga os dous tamaños dos seus recursos con `LoadImageW` e dállos á xanela con `WM_SETICON`. Usa a escala do sistema, e non a do monitor da xanela, e ten outras dúas iconas para o alto contraste.
- **Unha icona en PNG custa.** Un `.ico` pode gardar cada tamaño coma un mapa de bits ou coma un PNG. Medido cunha sonda: ao cargar un PNG, `LoadImageW` carga no proceso `windowscodecs.dll` e `iconcodecservice.dll`; cun mapa de bits, nada.

## Decisión

1. **A pota da queimada** (decidido contigo): unha pota co lume azul, e o `>_` dun terminal nela, sobre o índigo do tema queimada. Os outros dous debuxos eran un chapeu de meiga, só e no sitio do cursor dun `>_`.
2. **Dous debuxos propios, en SVG,** feitos con formas para meiga: `assets/icon/meiga.svg` e, ata 28 píxeles, `meiga-small.svg`, sen bordo, coa pota máis grande e o `>_` máis groso. A 16 píxeles, o grande non se lía.
3. **O `.ico` vai en Git, e faino `tools/make-icon.ps1`,** que debuxa os SVG con WPF, de .NET. A compilación non precisa nada máis.
4. **Dezaoito tamaños, de 16 a 256 píxeles:** os das dúas iconas da xanela a cada escala ata o 200 %, e os do Explorador. Os de ata 48 píxeles, entre os que están eses, van sen comprimir; os maiores, en PNG.
5. **`build.rs` escribe el mesmo os recursos,** un `.res` coa icona, o nome e a versión, e dállo ao ligador, coma xa facía co manifesto. O formato son unhas cabeceiras de poucos bytes, documentadas.
6. **A xanela contesta ela mesma cando lle piden a icona,** coa do tamaño de quen pregunta: así, cada barra de tarefas ten a do seu monitor. A grande é a da barra, de 24 píxeles ao 100 %. Cada tamaño cárgase a primeira vez que o piden.
7. **meiga non crea accesos directos.** O README di como facer un.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Un arquivo `.rc` compilado con `rc.exe`, cun crate coma `embed-resource` ou `winresource` | Unha dependencia e outra ferramenta para escribir uns 90 KB de datos que xa están feitos. |
| Facer o `.ico` ao compilar | Precisaría .NET, ou unha biblioteca que debuxe SVG, en cada compilación, para un arquivo que case nunca cambia. |
| Debuxar os SVG cun navegador sen xanela | Probouse: o resultado depende da versión do navegador, e o Edge non sempre debuxa sen xanela. |
| Darlle as iconas a Windows con `WM_SETICON`, coma o Windows Terminal | Foi o primeiro deseño. Hai unha soa icona para todas as barras de tarefas: cun monitor ao 100 % e outro ao 150 %, a unha delas non lle vale. E hai que cambiala cada vez que cambia a escala. |
| A icona grande de 32 píxeles, a de `SM_CXICON` | A barra de tarefas redúcea. |
| Todos os tamaños en PNG | O `.exe` tería uns 30 KB menos, a cambio de dúas DLL máis en cada meiga aberto. |
| `LR_SHARED`, coma o Windows Terminal | A súa documentación di que pode dar o primeiro tamaño que se cargou, sen mirar o que se pide. Probado nun Windows 11, dá o que se pide, pero nada o garante. |
| Variantes para o alto contraste | O fondo escuro e a pota clara xa se distinguen. |
| Que meiga cree o seu acceso directo a primeira vez | Un programa que escribe no escritorio sen preguntar molesta. |

## Consecuencias

**Positivas:**

- meiga recoñécese na barra de tarefas, en Alt+Tab, no Explorador e no Administrador de tarefas.
- A barra de tarefas mostra a icona tal cal está no `.ico`, píxel a píxel. Comprobado en capturas de dous *runners*, un coa barra de Windows 10 e outro coa de Windows 11, ao 100, 125, 150 e 175 %.
- Abrir meiga non leva máis tempo: 38,0 ms de mediana sen a icona e 38,5 con ela, nun *runner*, con 120 arranques de cada un, alternados. A diferenza non se distingue do ruído. A memoria, os *handles* e as DLL cargadas son as mesmas.

**Negativas e riscos:**

- `meiga.exe` medra uns 92 KB, un 5,5 %.
- Nalgúns sitios Windows escala a icona, e vese algo menos nítida: en Alt+Tab, na barra cos botóns pequenos e, en Windows 11, na dun segundo monitor con outra escala. meiga non o pode evitar: a mensaxe non di para que sitio é.
- Se cambia un debuxo, hai que correr `make-icon.ps1` a man. `check-icon.ps1` só mira que o `.exe` leve o `.ico` que hai en Git.

## Referencias

- [`RESOURCEHEADER`](https://learn.microsoft.com/windows/win32/menurc/resourceheader), [os formatos dos recursos](https://learn.microsoft.com/windows/win32/menurc/resource-file-formats) e [`VS_VERSIONINFO`](https://learn.microsoft.com/windows/win32/menurc/vs-versioninfo).
- [`WM_GETICON`](https://learn.microsoft.com/windows/win32/winmsg/wm-geticon), [`WM_SETICON`](https://learn.microsoft.com/windows/win32/winmsg/wm-seticon) e [`LoadImageW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-loadimagew).
- [`icon.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3551.0/src/cascadia/WindowsTerminal/icon.cpp#L32-L56), do Windows Terminal.
- [Os tamaños das iconas en Windows](https://learn.microsoft.com/windows/apps/design/iconography/app-icon-construction): 24 píxeles na barra de tarefas, ao 100 %.
