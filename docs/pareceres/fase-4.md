Veredito: aprovado

Segundo parecer da fase 4, Dados e Regressão, no commit `56ecf12`. O primeiro, em `84f0e7d`, reprovou por três números errados sem aviso: milhares em inglês, mediana zerada e t igual a 0. Os três estão corrigidos, e os outros seis defeitos também, salvo uma parte da colagem (defeito 2). Não achei conta errada, regra do CLAUDE.md violada nem item do ESPEC faltando. Ficam dois defeitos médios e três baixos, todos em volta da colagem e do aviso de ajuste quase perfeito.

A janela não foi aberta ao vivo. Veja "Não conferido".

## Provas

- `./scripts/verificar.sh 4`: seis etapas `ok`, "tudo certo", em 78 s.
- **Protegidos**: de `84f0e7d` a `56ecf12` nada mudou em `referencia/`, `FASE` (continua 3), `nucleo/tests/referencia.rs`, `scripts/`, `.claude/`, ESPEC e CLAUDE.md. `sha256sum -c` passa.
- **Mudança na referência**, no commit `84f0e7d`: três linhas `dad.as` de `f4_numerico.tsv` e o hash. Segundo a sessão principal, o Dante a aprovou e aplicou; o commit é dele, e o DECISOES registra a aprovação. Está certa: 0 para 1000000,1 a 1000000,4 (m₃ = 0 em frações exatas), 0,608317346856117033 e 0,588110567033377046 com 50 dígitos. Uma cópia do gerador reproduz todos os arquivos.
- **Reaproveitado do primeiro parecer**, porque o diff não toca: a conferência da referência e do gerador, a leitura de `nucleo/src/referencia.rs` (só chamadas), a lista de teclas contra o ESPEC, os retratos estreitos e mínimos, e a comparação com o R. O resto foi refeito.

**Os defeitos do primeiro parecer**, com as mesmas entradas:

| Defeito | Agora |
|---|---|
| 1. `Revenue`, `1,200`, `1,350` em inglês | recusado, com a linha |
| 2. Mediana de 0,0001 a 0,0004 e 142857142857,14285 | 0,0003; quartis e AIQ certos |
| 3. t com y = 1,00000000000001… | 1,458649915e14, p = 4,7e−29, com aviso |
| 4. s de 0,123456789012341, …342, …344 | 1,527525232e−15 |
| 5. `10 ,5 ,7` e `1 234,5` com espaço não separável | recusados |
| 6. MG na memória | erro relativo até 3,2e−16 |
| 7. Conta da curtose | fecha em toda a varredura |
| 8. Moda e ρ com 0,3 e 0,30000000000000004 | valores diferentes, por decisão registrada |
| 9. MH de 5e−324 e 1e−323 | 6,666666667e−324, passo `2 / 3e323` |

**Varredura contra Python** (frações exatas e 80 dígitos), a que faltava, com 64.800 pedidos de 12 a 17 algarismos: escalas de 1e−300 a 1e300, valores que só diferem no fim, longos misturados com curtos, e retas com ruído de 1e−17 a 1e−3.
- Todo visor sai com os 10 algarismos certos. Toda recusa é devida. Nenhum pânico.
- O valor para MS erra no máximo 3,1e−16, relativo. O p-valor, 1,9e−13.
- As contas dos passos chegam aos 10 algarismos do visor. Em poucos casos o 12º algarismo de uma conta intermediária difere em algumas unidades.
- Repeti a varredura de números comuns, com 43.200 pedidos: o mesmo resultado, com erro até 3,2e−16.
- **Histograma**: de novo 4 mil listas, todas certas. **Tempo**: 1000 linhas de 17 algarismos em 5 ms, na versão otimizada.

**Aviso de ajuste quase perfeito**
- Em 2700 ajustes, coincide sempre com o critério do DECISOES, calculado à parte.
- Em 3000 tabelas comuns (anos, datas em número, milissegundos, x perto de 1e6 com 5 casas), não disparou nenhuma vez.
- Em 16 mil retas exatas arredondadas a 15 ou 17 algarismos, todas saem como perfeitas ou com aviso, menos 3 (defeito 4).

Contas fora da referência:

| Entrada | Obtido | Esperado | Via | |
|---|---|---|---|---|
| p-valor do caso 3 acima (cauda) | 4,7e−29 | 4,7e−29 | à mão, 2 g.l.: p ≈ 1/t² | certo |
| p-valor, 40 pares, y = 3x + sen(x)/1000 (cauda) | 1,077131885e−179 | 1,07713188532e−179 | R, `lm`, no primeiro parecer | certo |
| MG de 5e−324 e 1e−323 (borda) | 7,071067812e−324 | √50 · 10⁻³²⁴ | à mão | certo |
| MG de 1000 vezes 1,7e308 (borda) | 1,7e308 | 1,7e308 | à mão | certo |
| s de 0,123456789012341, …342, …344 | 1,527525232e−15 | √(7/3) · 10⁻¹⁵ | à mão | certo |
| MH de 0,0001 a 0,0004 e 142857142857,14285 | 0,00024 | 5/20833,33… | à mão | certo |

**Passo a passo à mão**, na curtose de 0,3; 0,30000000000000004; 0,5; 0,3: os desvios são −0,05 três vezes e 0,15; m₄ = 0,000525/4 = 0,00013125; σ⁴ = 0,0075² = 0,00005625; a razão menos 3 dá −0,6666666667. Confere.

**Visor e histórico com 17 algarismos**: em Dados e Regressão um valor da lista ganha algarismos quando pareceria igual ao vizinho. Em Probabilidade, Eventos e Expressão, colar 0,30000000000000004, guardar com `=` e restaurar devolve o campo inteiro e o mesmo resultado. Dados e Regressão não guardam histórico.

## Defeitos (gravidade, arquivo e linha, como reproduzir)

Nenhum reprova.

**1. Média: cabeçalho comum com símbolo solto trava a colagem.** `nucleo/src/colagem.rs:43`, em `titulo`.
`Taxa %`, `Preço / un`, `Altura – cm` e, em inglês, `Revenue ($)` e `Growth %` são recusados, porque cada pedaço precisa ter uma letra. A versão anterior os aceitava. A mensagem engana: "“Taxa” não é um número". Nada entra errado. Bastaria exigir uma letra na linha, e não em cada pedaço.

**2. Média: em inglês, número com vírgula decimal ainda vira dois valores, sem aviso.** `nucleo/src/colagem.rs:86`.
Em Data, `1,25` e `2,5` em duas linhas entram como 1, 25, 2, 5; `1.234,56` entra como 1.234 e 56. Também `3.5,1,200` vira 3.5, 1, 200. É a regra escrita no arquivo (em inglês toda vírgula separa), e `1,25` é um CSV válido; por isso não reprova. Mas quem usa o sistema em alemão ou espanhol recebe o programa em inglês (`comum/src/idioma.rs`) e cola assim. Uma coluna em que toda linha tem a forma `d,d` merecia recusa ou aviso.

**3. Baixa: recusas de listas legítimas.** `nucleo/src/colagem.rs`, em `ambiguo`.
- Em inglês, `100,200,300` e as linhas CSV `1,150` e `2,160` são recusadas. A dúvida é real, e a mensagem diz como corrigir.
- Em português, `1`, `,5`, `,7` separados por tabulação são recusados, embora a tabulação não deixe dúvida.

**4. Baixa: o aviso de ajuste quase perfeito pode faltar com 3 pares.** `nucleo/src/regressao.rs`, em `quase_perfeito`.
Com x perto de 1e6 e y arredondado a 15 algarismos, 3 de 500 retas exatas ficaram sem aviso: sₑ divide por n − 2, e o limite por n. O t mostrado é o certo para os valores da tabela.

**5. Baixa: valor que falta na primeira linha some se for escrito por extenso.** `nucleo/src/colagem.rs:43`.
`ND`, `n.d.`, `S/D` e `missing` passam por cabeçalho. `NA`, `N/A`, `NaN`, `null` e `#N/D` são recusados.

Observações, sem defeito:
- Um cabeçalho só de número, como `2024`, entra como valor. Não há como distinguir.
- `1 234,5` com espaço comum vira 1 e 234,5: o espaço separa, pela regra.
- Resíduo de conta em `f64` aparece como está na tabela: a assimetria de 0,1; 0,2; 0,30000000000000004 é 2,449489743e−16, e o CV de 0,1; 0,2; −0,30000000000000004 é 1,98e16. São os valores certos desses decimais, e só Regressão avisa.

## Não conferido

- **A janela ao vivo**: mouse, teclado físico, foco, colar e copiar pelo sistema. Vi retratos desenhados fora da tela; no commit atual, Dados como abre e Regressão com o aviso, que cabe.
- O terminal: só pelos testes automáticos. Não abri o histograma, a dispersão em braille nem o aviso novo.
- Os dois modos em inglês na tela, e as abas Passo a passo e Valores na janela.
- `docs/TRANSLATING.md` contra o código, linha por linha. As mensagens da colagem e o aviso de ajuste quase perfeito não estão nele.
- Colagem vinda de programas de verdade (Excel, LibreOffice, navegador): só textos escritos à mão.
- Leitor de tela, Windows e macOS.
