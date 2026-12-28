Veredito: aprovado

Parecer da fase 3 inteira, Eventos e Variável aleatória, no commit `70b3555`. Não achei resultado errado, regra do CLAUDE.md violada nem item do ESPEC faltando. Ficam seis defeitos: um médio e cinco baixos. Dois deles são contas do passo a passo que não fecham, com o resultado certo.

A janela não foi aberta ao vivo. Veja "Não conferido".

## Provas

- `./scripts/verificar.sh 3`: seis etapas `ok`, "tudo certo", no começo e de novo depois de retirar os meus testes. Inclui os 16 casos da fase 3.
- Protegidos: `git diff origin/main HEAD` não mostra mudança em `referencia/`, `FASE` (continua 2), `nucleo/tests/referencia.rs`, `scripts/`, `.claude/`, CLAUDE.md, ESPEC, PLANO e DESIGN.
- `nucleo/src/referencia.rs`: só chamadas, às mesmas funções das teclas. Não achei valor de teste fixo, caso especial suspeito, `#[allow]` fora de teste, nem `unwrap`, `expect` ou `panic!` nos quatro arquivos novos.
- **Testes adaptados**: em `modos.rs`, `idioma.rs` e `comum/src/testes.rs`, nenhuma verificação dos modos antigos foi afrouxada. Com tabela, a leitura dos campos passou a ser cobrada na inclusão, que é onde ela acontece. Uma lacuna: `ans_e_lista_estranhos` dá aos modos com tabela a tabela de exemplo, e não mais lixo. Cobri com 20 mil tabelas de caracteres sorteados: nenhum pânico, NaN ou infinito.

**Varredura contra Python**, com frações exatas e logaritmos de 700 dígitos: 11.016 contas, 6.014 de Eventos e 5.002 de tabela. Havia p = 0 e 1, p até 1e−300, x negativo, repetido, fracionário e perto de 1e9, e valores com os algarismos da memória.
- Todo resultado e todo E(X), Var(X) e DP(X) do painel saem com os 10 algarismos certos. O valor que vai para MS erra no máximo 5,3e−16, relativo.
- As recusas e as respostas de `Indep.` coincidem todas com a regra, inclusive com a folga de 1e−12 para valores da memória.
- Refiz 17.480 contas do passo a passo, lidas do texto mostrado. Com valores digitados, só não fecham as do defeito 2. Com valores da memória, há também o defeito 4. As somas com "…" não dão para refazer.

Contas fora da referência:

| Entrada | Obtido | Esperado | |
|---|---|---|---|
| Bayes 0,000001; 0,999; 0,00001 | 0,09082652134 | 0,0908265213442… | certo |
| Bayes 1; 0,9; 0 (borda) | 1 | 1 | certo |
| Pelo menos um, p = 1e−10, n = 10⁹ | 0,09516258197 | 0,0951625819685… | certo |
| Chance de 0,9999999999 | 9999999999 | 9999999999 | certo |
| P(A\|B) = 0,0000000003 / 0,0000000007 | 0,4285714286 | 3/7 | certo |
| A−B: 0,3 e 0,2999999999 (cancelamento) | 1e−10 | 1e−10 | certo |
| Indep.: 1/3, 1/3 e 1/9 da memória | Sim | Sim | certo |
| Var: 1000000,5 com 0,25 e 1000000,7 com 0,75 | 0,0075 | 0,0075 | certo |
| DP: −2,5 com 0,25; 1,5 com 0,25; 1,5 com 0,5 | 1,732050808 | √3 | certo |
| H: p = 0,9999999999 e 0,0000000001 | 3,466197599e−9 | 3,4661975989690…e−9 | certo |
| H: p = 1 e 0 (borda) | 0 | 0 | certo |
| E: −0,125 com 1/3 e 2,75 com 2/3, da memória | 1,791666667 | 1,79166666… | certo |

**Passo a passo à mão**, na variância da tabela acima: 1000000,5 · 0,25 + 1000000,7 · 0,75 = 1000000,65; os quadrados somam 1000001300000,43; 1000000,65² = 1000001300000,4225; a diferença é 0,0075. Confere.

**Mensagens**: P(A∩B) maior que P(A) ou P(B), união acima de 1, P(B) = 0, B impossível em Bayes, P(A) = 1 na chance, n fora da faixa, P(x) fora de 0 a 1, soma diferente de 1 (com quanto falta ou sobra), tabela vazia, linha incompleta e tabela cheia. Todas dizem o que está errado, em português; em inglês, vi parte delas na tela e o resto pelos testes de idioma.

**Tabela no estado comum**: 420 mil comandos sorteados, 210 sequências, 60 em inglês, com incluir, tirar, corrigir, limpar, trocar de modo, histórico e memória. Nenhum pânico, e tecla apagada não muda nada. A linha recusada não entra, os campos ficam, e a ação seguinte traz a conta de volta. Com 100 linhas, a 101ª é recusada. Restaurar uma conta de outro modo não mexe na tabela.

**Terminal simulado**: 110×34, 80×24, 60×24, 40×20, 34×14 e 20×8, mais o inglês em 110 e 80 colunas. Tudo cabe; em 20×8 aparece o pedido para aumentar. A linha escolhida, F9, Del e o clique funcionam, e F9 com o menu aberto não tira nada.

**Janela simulada**: quatro tamanhos, de 340×560 a 800×800, nos dois idiomas, com valores longos e recusas. Nenhum texto vaza. Com 100 linhas, corrigir a primeira funciona. A recusa aparece por teclado e por mouse. Vi cinco retratos desenhados fora da tela.

**Tempo**: tabela de 100 linhas com 17 algarismos leva até 2,4 ms por conta na versão otimizada e 15 ms na de depuração.

**ESPEC**: as dez teclas de Eventos e as cinco de Variável aleatória, com os argumentos na ordem pedida, entropia em bits e recusa de tabela que não soma 1.

## Defeitos (gravidade, arquivo e linha, como reproduzir)

Nenhum reprova.

**1. Média: corrigir uma linha e, antes de incluí-la, corrigir outra apaga a primeira.** `comum/src/estado.rs:654`.
Abrir Variável aleatória, aba Valores, apertar a linha 0 e depois a linha 2. A linha `0 0,1` some da tabela e dos campos, sem aviso, e não há como desfazer. O mesmo ocorre com uma linha nova digitada e ainda não incluída. A soma diferente de 1 denuncia a falta, mas não diz qual linha era. Sugestão: devolver à tabela a linha em correção, ou trocar no lugar.

**2. Baixa: com variância 0, a subtração mostrada pode não fechar.** `nucleo/src/modos/variavel.rs:282`.
Tabela só com x = 1000019 e P(x) = 1, tecla Var(X): o passo diz `1,00003800036e12 − 1000019² = 0`, e à mão dá −361. Com x = 999999999,3, também. O resultado 0 está certo. As parcelas ficam com 12 algarismos porque não há variância para medir quantos a subtração come. Só acontece com um único x de muitos algarismos.

**3. Baixa: `Indep.` pode mostrar um número diferente dele mesmo.** `nucleo/src/modos/eventos.rs:335`.
P(A) = P(B) = 0,9999999999 e P(A∩B) = 0,9999999998: responde Não, o que está certo, mas o passo é `0,9999999998 ≠ 0,9999999998`. O produto exato é 0,99999999980000000001, e a tela corta em 15 algarismos. O contrário também ocorre com valor da memória: `0,111111111111111 = 0,111111111111`, sem dizer que houve folga.

**4. Baixa: com valor da memória, a conta mostrada pode não chegar no resultado.** `nucleo/src/modos/eventos.rs:151` e `d` em `nucleo/src/modos/variavel.rs`.
P(A) = 0,9999999999999922, tecla Aᶜ: mostra `1 − 0,999999999999992 = 7,8e−15`, e à mão dá 8e−15. O valor é escrito com 15 algarismos e a conta usa os 17. Aparece com p muito perto de 1, também na chance, em Bayes, em Total, em "pelo menos um" e na entropia. O número do visor é o certo para o valor guardado.

**5. Baixa: na janela não dá para levar a memória à tabela, e o DESIGN diz que dá.** `app/src/teclado.rs:337`, `docs/DESIGN.md:48`.
`Tirar` ocupa o lugar de MR, e não há atalho. P(x) = 1/3, que o DECISOES prevê vindo da memória, só entra pelo terminal, com F7. É o defeito 4 da fase 2, agora em mais um modo. A troca está no DECISOES; falta corrigir o DESIGN ou dar um atalho.

**6. Baixa: no terminal em 80 colunas, a célula cortada esconde o expoente.** `tui/src/tela.rs`, em `valores`.
P(x) da memória aparece como `0,3333333333333…`. Pelo mesmo corte, um valor como 1,234567890123456e−7 perde o `e−7` e parece 1,23. Só vi na tela o caso de 1/3; o outro é pela leitura do código.

Observações, sem defeito:
- A linha corrigida volta para o fim da tabela, e não para o lugar dela.
- União de 1/3 e 2/3 da memória, com P(A∩B) = 0, dá 1 no visor e `Nenhum dos dois = 1e−16` no painel: é o que falta nos números arredondados.
- O README diz que F4 mostra "plot, steps or history"; em Variável aleatória, a última aba é Valores. O resto de README, CHANGELOG, DECISOES e DESIGN bate com o que vi.
- Tabela de 100 linhas com expoentes de −307 a 307 leva até 0,1 s por tecla, em depuração. Só a memória traz valores assim.

## Não conferido

- **A janela ao vivo**: mouse, teclado físico, foco e cópia só nos testes simulados. Nos retratos, não vi o tema escuro nem o inglês dos dois modos.
- O terminal de verdade, com cores e mouse reais.
- O texto de `docs/TRANSLATING.md`, linha por linha contra o código: só pelos testes e pela leitura do diff.
- As somas do passo a passo com mais de seis parcelas, que terminam em "…".
- Os números do gráfico da tabela, além dos testes existentes e do desenho visto na tela.
- Leitor de tela, Windows e macOS.
