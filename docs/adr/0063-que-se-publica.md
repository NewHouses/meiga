# ADR 0063 · Que se publica

- **Estado:** Aceptado
- **Data:** 2026-12-31
- **Relacionados:** [ADR 0006](0006-licenzas-e-dependencias.md), [ADR 0059](0059-os-perfis.md), [ADR 0062](0062-a-grella-compacta.md)

As decisións 1, 2 e 4 tomáchelas ti nun formulario, o 2026-12-31. A 3 é da sesión, e vai coa 2.

## Contexto

- **O que pide o plan.** A 9.5, a última subfase, ten que comparar meiga co Warp e co Windows Terminal en todos os escenarios, e decidir que se publica.
- **O que xa era público:** o código, con todos os dereitos reservados, e no README, que meiga gastou 636 veces menos CPU ca o Warp nun día de traballo ([2.10](../subfases/2.10-porta.md)). As medicións do teu ordenador quedaban no plan, fóra do repositorio, porque os seus arquivos levan os nomes dos programas que corren nel.
- **Os termos do Warp**, os do 1 de decembro de 2026, restrinxen o uso con medios automáticos (sección 1.3), e de publicar medicións non din nada.
- **Unha versión para descargar** sería o primeiro que se distribúe: ata agora só hai o zip de cada cambio nos artefactos da CI, que caducan.

## Decisión

1. **O Warp non se abre outra vez** (decidido contigo). A comparación usa o que xa se mediu: os cinco escenarios da liña base, no mesmo ordenador, o 7 de novembro de 2026, coa versión v0.2026.10.14, e o uso real: o do Warp, de antes da 0.8, e o de meiga, da 2.10. O informe di de cando é cada número.
2. **Publícanse as porcentaxes** (decidido contigo): as da CI e tamén as do teu ordenador, cos tres terminais. O que segue sen publicarse son os arquivos das medicións, e calquera outro dato do ordenador ou do que corre nel.
3. **A comparación co Windows Terminal pódese repetir.** Os scripts quedan no repositorio, `tools/perf/compare.ps1` e os que o acompañan, e a CI córreos cando se lanza a man, na pantalla e por Escritorio remoto, co meiga do paquete da CI. Non corre con cada cambio: leva máis dunha hora, e un número que cambia dun *runner* a outro non pode ser un *check*.
4. **Ningunha versión para descargar, por agora** (decidido contigo). O código segue público, con todos os dereitos reservados. A licenza, a sinatura e a instalación con winget son a F5 do plan, para cando queiras.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Medir o Warp de agora, abríndoo ti e lendo eu a súa CPU | Unha versión máis nova dun número que xa pasa de sobra do obxectivo, por 20 minutos do teu tempo (decisión 1). |
| Medilo cun script que o abra | Os seus termos restrinxen os medios automáticos (decisión 1). |
| Só os números da CI, e do Warp só a razón | Era a opción recomendada. Escolliches publicar tamén os do teu ordenador, que é onde se mediron os tres (decisión 2). |
| Ningunha comparación con nome | O README xa a ten, e é o obxectivo do proxecto. |
| Unha 0.1.0 en GitHub Releases | Sen sinatura, Windows avisa ao abrila, e hoxe non fai falta (decisión 4). |
| Unha licenza aberta | Non ten volta atrás para o que xa se publicase (decisión 4). |

## Consecuencias

**Positivas:**

- Calquera pode comprobar os números fronte ao Windows Terminal, e repetilos con cada versión nova del ou de meiga.
- A comparación da CI usa o paquete que fai a CI, e non unha compilación á parte.

**Negativas e riscos:**

- Os números do Warp quedan vellos: son dunha versión de outubro, e un Warp de agora pode gastar menos ou máis.
- Os do teu ordenador non os pode repetir ninguén máis.
- `compare-rdp.ps1` cambia a configuración da máquina para abrir unha sesión do Escritorio remoto. Por iso só corre nun *runner*, que se tira ao rematar.

## Referencias

- [Os termos do servizo do Warp](https://www.warp.dev/legal/terms-of-service), do 1 de decembro de 2026: a sección 1.3.
- O [Windows Terminal 1.25.3551.0](https://github.com/microsoft/terminal/releases/tag/v1.25.3551.0), o que se compara, e [o seu modo portátil](https://learn.microsoft.com/windows/terminal/distributions#windows-terminal-portable).