# ADR 0071 · As caixas de mensaxe coas cores do tema

- **Estado:** Aceptado; concretado polo [ADR 0072](0072-o-idioma.md)
- **Data:** 2027-01-02
- **Relacionados:** [ADR 0015](0015-o-rato-a-seleccion-e-o-portapapeis.md), [ADR 0022](0022-os-perfis-e-a-configuracion.md), [ADR 0046](0046-a-xestion-dos-grupos.md), [ADR 0054](0054-os-temas-e-a-aparencia.md), [ADR 0056](0056-as-ligazons-da-saida-e-os-dialogos.md), [ADR 0067](0067-o-tema-claro-e-o-modo.md)

Pedíchelo ti, o 2027-01-02: «como podes ver na imaxe meiga usa o desenho por defeito de windows para as mensaxes de advertencia e deberia de usar un propio coa cor do tema que este seleccionada». O resto é da sesión.

## Contexto

- **As caixas eran as de `MessageBoxW`**, que son sempre claras. Coa xanela nun tema escuro, desentoaban. A función non deixa cambiar as cores.
- **Hai tres sitios que as abren:** as preguntas e os avisos da xanela, os erros sen xanela, coma cando meiga non pode arrancar, e o fío que abre arquivos e ligazóns, que non agarda pola xanela.
- **O código conta con que a caixa para todo.** Quen pregunta agarda a resposta ([ADR 0015](0015-o-rato-a-seleccion-e-o-portapapeis.md), decisión 13), e o programa xa compensa os eventos que se perden mentres tanto.
- **O ADR 0015 descartara unha xanela propia** porque a de Windows xa ten o teclado, a escala e a accesibilidade. Iso segue contando.

## Decisión

1. **Todas as caixas de mensaxe son de meiga e levan as cores do tema da xanela**, o escuro ou o claro. Tamén as de erro e as do fío que abre arquivos.
2. **Seguen sendo caixas de diálogo de Windows** (`DialogBoxIndirectParamW`), cos controis e os identificadores da de `MessageBoxW`. O teclado, os lectores de pantalla, o bucle de mensaxes e a dona desactivada son os de Windows, e quen as abre non cambia.
3. **meiga debuxa o que hai dentro:** o fondo, a icona e os botóns, co aspecto dos da páxina de configuración e coa fonte da barra e dos menús. A icona de aviso leva a cor da campá, e a de erro, a dun programa que rematou mal.
4. **A barra de título segue sendo a de Windows, coas cores que lle pide meiga a DWM.** En Windows 11 son as do tema. En Windows 10 só pode ser clara ou escura.
5. **O comportamento é o de antes:** *Cancel* escollido nas preguntas, Esc e o botón de pechar cancelan, Ctrl+C copia o texto, e soa o son de Windows.
6. **Os botóns van en inglés, *OK* e *Cancel*,** coma o resto de meiga. Antes ían no idioma de Windows, debaixo dun texto en inglés.
7. **Se Windows non pode crear a caixa de meiga, sae a de `MessageBoxW`.** O que di importa máis ca as súas cores.
8. **Unha caixa que se abre antes de ler a configuración leva o tema por defecto.** E unha que está aberta cando cambia o tema queda coas cores que tiña.

Isto cambia o [ADR 0015](0015-o-rato-a-seleccion-e-o-portapapeis.md): a caixa da decisión 6 xa non é a de Windows, e a alternativa da xanela propia xa non se descarta. Do [ADR 0046](0046-a-xestion-dos-grupos.md), decisión 8, só cambia o aspecto da caixa.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Debuxar a caixa dentro da xanela, coma a páxina de configuración | Non serve cando non hai xanela nin para o outro fío. Habería que facer de novo a accesibilidade, e partir en dous todo o código que agora agarda a resposta. |
| Unha xanela propia que non sexa un diálogo | O mesmo resultado, pero o teclado, o foco e o bucle de mensaxes serían nosos. |
| Cambiar as cores da caixa de `MessageBoxW` desde un gancho | Os botóns e a icona seguirían sendo os de Windows, e dependería de como está feita por dentro. |
| `TaskDialogIndirect` | Tampouco deixa escoller as cores, e traería `comctl32.dll`. |
| Poñer só a barra de título escura | O corpo seguiría sendo branco. |

## Consecuencias

**Positivas:**

- As caixas teñen o aspecto do resto de meiga, en calquera tema.
- As comprobacións de `tools/` que len as caixas e premen os seus botóns serven sen cambios.
- Sen dependencias, *features* de `windows-sys` nin DLL novas.

**Negativas e riscos:**

- É código noso para algo que daba Windows: as escalas, os textos longos e o debuxo dos botóns.
- En Windows 10 a barra de título non leva a cor do tema.
- As cores de alto contraste de Windows non se aplican ás caixas, coma xa non se aplicaban ao resto da xanela.

## Referencias

- Microsoft Learn: [`MessageBoxW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-messageboxw), [`DialogBoxIndirectParamW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-dialogboxindirectparamw), [`WM_CTLCOLORDLG`](https://learn.microsoft.com/windows/win32/dlgbox/wm-ctlcolordlg), [`WM_DRAWITEM`](https://learn.microsoft.com/windows/win32/controls/wm-drawitem), [`DwmSetWindowAttribute`](https://learn.microsoft.com/windows/win32/api/dwmapi/nf-dwmapi-dwmsetwindowattribute) e [`DWMWINDOWATTRIBUTE`](https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute).
- Código › meiga-win: [`dialog.rs`](../codigo/meiga-win.md#cratesmeiga-winsrcdialogrs) e [`dwm.rs`](../codigo/meiga-win.md#cratesmeiga-winsrcdwmrs).
- Código › meiga: [`tabs.rs`](../codigo/meiga.md#cratesmeigasrctabsrs).
