Veredito: aprovado

Segundo parecer da fase 2, válido para o commit `917c56b`. O primeiro foi sobre `f91fdbb`. O defeito 1 dele (`1−P` no quantil mudava o x) está corrigido para tudo que se digita. Sobra um caso com p vindo da memória, nas discretas: é o defeito 1 de agora. Não achei número errado, regra do CLAUDE.md violada nem item do ESPEC faltando. Ficam sete defeitos, um médio e seis baixos.

A janela não foi aberta ao vivo: vi retratos desenhados fora da tela. Veja "Não conferido".

## Provas

- `./scripts/verificar.sh 2`: seis etapas `ok`, "tudo certo", em 47 s, rodado de novo em `917c56b`. Inclui os 320 casos da fase 2.
- Protegidos (`referencia/`, `FASE`, `nucleo/tests/referencia.rs`, `scripts/`, `.claude/`), por base de comparação:

| Comparação | O que mostra | Resultado |
|---|---|---|
| `b23414d` → `85bb906` | só o trabalho da fase 2 | nada mudou, nem CLAUDE.md, ESPEC ou PLANO |
| `b23414d` → `7503c34` | só o que veio de origin/main | protegidos iguais; ESPEC e PLANO ganharam a tecla `ate`, da Contagem |
| `7503c34` → `917c56b` | a fase 2 e os commits depois do merge, contra o main | protegidos, CLAUDE.md, ESPEC e PLANO iguais |
| `b23414d` → `917c56b` | tudo desde o começo da fase | protegidos iguais |

  A mudança do ESPEC e do PLANO não é da fase 2 e não toca em Probabilidade. Os SHA256 de `referencia/` conferem.
- `nucleo/src/referencia.rs`: só chamadas, às mesmas funções que as teclas usam. Não achei valor de teste fixo nem caso especial suspeito em `distribuicoes.rs` e `especiais.rs`; as tabelas de constantes citam a DLMF. `#[allow]` só em testes.
- Sem `unwrap`, `expect` ou `panic!` em `distribuicoes.rs`, `probabilidade.rs`, `estado.rs`, `eixo.rs` e nos dois `grafico.rs`.

**O que vale do primeiro parecer**: de `f91fdbb` a `917c56b`, `distribuicoes.rs`, `especiais.rs`, `referencia.rs`, `app/` e `tui/` não mudaram. Por isso não repeti as varreduras contra o Arb e o R, os limites dos parâmetros, as contas da tabela, os retratos nem a leitura do merge. O estado eu refiz.

**Troca no quantil (`917c56b`)**, li o diff inteiro e rodei o `Estado` de verdade fora das interfaces:
- 130 mil casos sorteados nas 15 distribuições, metade em inglês, com p digitado, vindo de uma probabilidade por MS e MR, ou de uma conta em Expressão.
- Com p digitado, nenhum x mudou, e a volta devolve o p digitado.
- Com p da memória, as exceções são os defeitos 1 e 3.
- Tecla apagada: não muda nada, e ≤ e > seguem funcionando. Com p = 1e−20, o `termical` mostra `1−P` com a marca de apagada e F9 não faz nada.
- Ida e volta: 20 mil trocas seguidas em 200 valores deixam p com erro relativo de até 3e−14. Nada se acumula até o visor.
- Histórico: restaurar depois de trocar de distribuição e de modo devolve a conta guardada, sem falha.
- ≤ e > dentro do quantil não levam p, e cada cauda mostra o último valor dela. Depois de `1−P`, a outra cauda fica com o valor levado. Campo vazio ou p fora de (0; 1): troca sem levar nada.

**Varredura contra Arb** (aritmética de bolas, pela Arblib do Julia; hipergeométrica com inteiros exatos). Leis sorteadas, com caudas até perto de 1e−250: densidade, as duas caudas, a…b, complemento, quantil pelos dois lados, média e desvio.
- N, Exp, LogN, Weib, Geo e Hiper: 400 leis de cada, com 1.200 pontos por distribuição, salvo Weib, com 1.158.
- U, t, BinN, Bin, Beta, Poi, χ², Gama e F: até 60 leis de cada. A F foi a menos coberta, com 59 pontos e 96 quantis.
- Maior erro relativo: 1,6e−11, numa faixa da log-normal de probabilidade 3e−245. O visor mostra 10 algarismos. No resto, quase sempre abaixo de 1e−12.
- Todo quantil discreto conferido é o menor k que atende.
- 98 contas ficaram sem resposta do Arb no limite de precisão que usei, e não contam como conferidas.

**Contra o R**: 9.378 pontos de t, χ², F, Gama, Beta, Bin, Poi e BinN. Doze diferem mais que 1e−9. Dez são a densidade infinita da beta em x = 1, igual nos dois. As outras duas são caudas da beta coladas em 1, menores que 1e−120; refeitas no Arb, o erro do programa ali é menor que 3e−14, e quem erra é o R.

**Limites dos parâmetros**: 2.520 contas nas pontas das faixas. Nenhum pânico, NaN ou infinito na tela; a mais lenta levou 0,28 ms (versão otimizada).

**Estado**, refeito em `917c56b`: 830 mil comandos sorteados em `comum/src/estado.rs` com os três modos. Nenhum pânico, tecla apagada não muda o resultado, e restaurar devolve a conta e o resultado guardados.

**Merge**: li os trechos resolvidos à mão em `estado.rs`, `main.rs` e `tela.rs`, sem achar perda de nenhum lado. No programa `termical`, num terminal simulado: F8 copia `0,02499789515` e, de novo, `X ~ N(0; 1): P(X > 1,96) = 0,02499789515`; F9 troca para P(X ≤ 1,96) e tira o aviso; F10 abre o quantil, e F10 de novo volta. F6 e F7 seguem ligadas à memória no código.

Contas fora da referência:

| Entrada | Obtido | Esperado | Via | |
|---|---|---|---|---|
| Hiper(1200; 37; 90), P(X > 17) (cauda) | 5,878818336e−12 | 5,8788183357059691e−12 | Python, inteiros | certo |
| BinN(4; 0,037), P(X > 600) (cauda) | 3,478951224e−7 | 3,4789512240665661e−7 | Python, frações: menos de 4 sucessos em 600 | certo |
| Bin(700; 0,001), P(X ≥ 9) | 5,680142285e−8 | 5,6801422853676228e−8 | Python, frações | certo |
| Geo(0,03), P(X > 1500) (cauda) | 1,437478638e−20 | 1,4374786376562760e−20 | 0,97^1500 exato | certo |
| Beta(3; 4), P(X ≤ 0,001) | 1,995503599e−8 | 1,9955035990e−8 | Python, frações: soma binomial | certo |
| χ²(6), P(X > 150) (cauda) | 7,737242864e−30 | 7,7372428641826331e−30 | fórmula fechada, 50 dígitos | certo |
| F(2; 7), P(X > 4000) (cauda) | 1,975598739e−11 | 1,9755987389542734e−11 | (1 + 2x/7)^(−7/2) | certo |
| LogN(0,4; 1,3), P(X > 7,25) | 0,1119629457 | 0,1119629456737713 | R | certo |
| Bin(20; 0,3), quantil de 0,9 | 9 | 9 | Python, frações | certo |
| Hiper(10; 8; 5), P(X ≤ 3) (borda: menor valor possível) | 0,2222222222 | 2/9 | à mão | certo |
| Hiper(10; 8; 5), P(X ≤ 2); Bin(10; 1), P(X ≤ 9); Beta(0,5; 0,5), P(X > 1) (bordas) | 0, 0 e 0 | 0, 0 e 0 | à mão | certo |

Critério do PLANO: P(X > 8) na normal mostra 6,220960574e−16, e não zero.

**Passo a passo refeito**, P(3 ≤ X ≤ 5) na Bin(700; 0,001): os três passos listam X = 3, 4, 5, a fórmula C(700; k) · 0,001^k · 0,999^(700 − k) e a soma 0,0283416206998 + 0,00494347087781 + 0,000688819966158. A soma à mão dá 0,033973911543768, e a fração exata, 0,033973911543731. O visor mostra 0,03397391154. Confere.

**ESPEC, item por item**: as 15 distribuições, com os parâmetros na ordem da tabela; `pdf` ou `pmf`, `cdf`, `sf`, `quantil` e `ln_gama`; ν não inteiro na t; β como taxa na Gama; k e λ na Weibull; Geo e BinN contando tentativas, a partir de 1 e de r; `N(100; 15²)` no visor; quantil discreto como o menor k; `1−P` e `P→x`; ≤ e < diferentes nas discretas e iguais nas contínuas; mensagens que dizem o que corrigir. O gráfico pinta a região do evento, com barras nas discretas.

## Defeitos (gravidade, arquivo e linha, como reproduzir)

Nenhum reprova.

**1. Média: nas discretas, com p igual a uma acumulada vinda da memória, `1−P` ainda muda o x.** `nucleo/src/modos/probabilidade.rs:425` com `nucleo/src/distribuicoes.rs:1283` e `:1300`.
No `termical`, Poi(4), P(X ≤ 11), F6, F10, F7: P(X ≤ x) = 0,99908477085273 dá x = 11. F9: P(X > x) = 0,00091522914727 dá x = 12.
- Causa: a acumulada verdadeira é 0,99908477085272994, um nada abaixo do p guardado. O quantil perdoa esse erro com uma folga absoluta, mas só na cauda oposta à digitada. Depois da troca, a cauda que decide fica sem ela.
- Em 14 leis, 189 de 737 acumuladas da memória mudaram de k. Com as acumuladas exatas que cabem no campo, 0 de 65.
- Não é número errado: refiz com frações 123 dessas respostas (Bin, Geo e BinN), e o k novo é sempre o que o ESPEC manda para o número escrito. Mas contraria o "o x não muda" do DECISOES e a folga que existe para este caso.
- Só ocorre no terminal: na janela, Probabilidade não tem MR. Sugestão: dar a mesma folga às duas caudas quando p tem mais de 12 casas.

**2. Baixa: a tecla apagada não diz por quê.** `nucleo/src/modos/probabilidade.rs:444`.
Com p = 1e−20 na memória, `1−P` se apaga, como o DECISOES manda, mas nada explica que 1 − p não caberia. O rodapé do terminal continua mostrando `F9 1−P` como se valesse. Também se apaga com p abaixo de uns 1e−5 que tenha muitos algarismos.

**3. Baixa: com p da memória perto de 1e−5, o último algarismo do x pode mudar.** `nucleo/src/modos/probabilidade.rs:21`.
Exp(1), P(X ≤ x) = 5,17738773077e−6: 5,177401133e−6 vira 5,177401134e−6 depois de `1−P`. O comentário de `FOLGA_DA_TROCA` diz que o erro "não chega aos algarismos do visor", e chega ao décimo. Foram poucas dezenas em 65 mil casos, a maioria em leis de cauda pesada.

**4. Baixa: na janela, Probabilidade não tem MS nem MR.** `app/src/teclado.rs:326`.
`1−P` e `P→x` ocupam o lugar das duas teclas e não há atalho de teclado para a memória. O DESIGN (linha 48) diz que `MR` vale "inclusive em outro modo". A troca segue a tela aprovada e está no DECISOES; falta corrigir o DESIGN ou dar um atalho. No terminal, F6 e F7 resolvem.

**5. Baixa: o visor do quantil arredonda demais quando x é muito maior que o desvio.** `nucleo/src/modos/probabilidade.rs:690`.
N(1000000; 0,001²), quantil de 0,975: o visor mostra 1000000,002, e o x é 1000000,00195996. O arredondamento está certo, mas P(X ≤ 1000000,002) é 0,9772. O passo "Confira" já usa mais algarismos; o visor e a cópia, não.

**6. Baixa: em 80 colunas o rodapé do terminal não mostra F9 e F10.** `tui/src/tela.rs:332`.
Abrir em 80×24: o rodapé acaba em `Ctrl+Q sai`. As teclas `1−P` e `P→x` aparecem no teclado da tela, clicáveis, mas sem dizer o atalho.

**7. Baixa: comentário desatualizado.** `app/src/grafico.rs:35`.
Diz que o contrato não define `reta`; `nucleo/src/modo.rs` agora diz "(inclinação, intercepto)". Só importa na fase 4.

Observações, sem defeito: com p de mais de 12 casas (só por MR), o quantil discreto aceita uma folga absoluta de 2,2e−16, como está no DECISOES (`nucleo/src/distribuicoes.rs:1536`); o efeito dela com `1−P` é o defeito 1. Na janela, o χ da fonte quase não desce da linha, e `χ²` pode ser lido como x².

## Não conferido

- **A janela ao vivo.** Não abri o programa. Vi quatro retratos: Probabilidade com e sem painel e dois do modo de teste (barras no escuro, janela baixa). Mouse, teclado físico, foco e a cópia com F8 ficam só com os testes simulados. O retrato não desenha a logo.
- A aba Passo a passo e o histórico da janela, em imagem. Os textos foram lidos pelo núcleo e pelo terminal.
- O terminal de verdade: usei um simulador simples, sem cores, mouse nem logo. Não sei se algum terminal ou área de trabalho captura F10 antes do programa.
- A tecla `1−P` apagada na janela, em imagem: pelo código, ela usa o mesmo `disponivel` e a mesma cor de toda tecla apagada, e um teste simulado cobre o caso de `Modo::troca`. No terminal, vi a marca sem cores de 24 bits; com elas, só pelo código.
- Os textos em inglês e a tabela de `docs/TRANSLATING.md`: só pelos testes existentes.
- F, χ², Gama e Beta com parâmetros perto de 1.000.000 foram conferidas sobretudo pelo R, em precisão dupla.
- O que veio de origin/main além dos conflitos (modo direto, binários, Sixel, cor do terminal): não é da fase 2, e só rodei os testes.
- Windows e macOS.

## Adendo

**Aprovado.** Revi `0c0d12f` (centro da beta e da F, já no `main` por `410565e`) e `3ebf15a` (`git diff 410565e 3ebf15a`: `1−P` nas discretas, rodapé e comentário). Não achei número errado nem regra violada. Os defeitos 1, 6 e 7 do parecer estão corrigidos; 2, 3, 4 e 5 continuam. Há um defeito novo, baixo.

### Provas

- `./scripts/verificar.sh 2` em `3ebf15a`: seis etapas `ok`, "tudo certo". Desde `7503c34`, dos arquivos protegidos só `FASE` mudou, de 1 para 2, no commit `410565e`, que veio depois do parecer.
- **O k não muda.** Sorteei 1,23 milhão de trocas nas cinco discretas, nas duas direções, em português e inglês, com n, λ e N até 1.000.000 e p até 1e−6. Os p eram acumuladas, vizinhas a até 3 e a até 200 ulp, contas perto de uma acumulada, valores soltos e digitados. Quando a tecla estava acesa, o k não mudou nenhuma vez, nem em 12 idas e voltas seguidas. O sorteio que dava 189 trocas erradas em 737 agora dá 0 em 737. Mais 189 mil casos pelo `Estado`, nas 15 leis, também não mudaram o k.
- **A probabilidade levada é o complemento.** |p + levada − 1| não passou de 4,4e−16, os 2 ulp prometidos. Contra a outra cauda calculada no R, em 778 acumuladas de 8 leis, a diferença máxima foi 4e−15, na Poi(250000), e o k do quantil foi sempre o da acumulada.
- **Idas e voltas.** Nas discretas, p volta com desvio de até 4,4e−16. A deriva de até 3e−14 em 20 mil trocas, já vista antes, continua e não aparece no visor.
- **O argumento do autor está certo, e a minha sugestão estava errada.** Com folga de 2,2e−16 também na cauda pedida, P(X > x) = 1e−20 na Poi(4) daria k = 29. O certo, pelo R, é 34.
- **Custo.** `leva` leva até 0,22 ms no pior caso (Poi(1000000)), com mediana de 0,02 ms nas leis grandes, em versão otimizada. `disponivel` na Hiper(1000000; 500000; 500000) leva 0,14 ms. São poucas chamadas por desenho, contra 16 ms de um quadro a 60 Hz: não atrapalha.
- **Centro simétrico.** `a == b && x == y` só vale no centro, e ali a resposta é 0,5. Em 64.800 pontos a até 40 ulp do centro, F e Beta, 827 x vizinhos também dão 0,5 porque a conversão de x arredonda para o centro; o erro é da ordem de 1e−16, e nenhum algarismo do visor muda. Na binomial e na binomial negativa a condição pede p = 0,5 e k no meio, onde 0,5 é exato: conferi 13 casos. A t não passa por `beta`.
- **Rodapé.** Vi em 100, 80, 60, 40 e 34 colunas, em português e inglês, nas três abas. Com `1−P` apagada (a…b), vi em 120, 80, 60 e 40. F9 e F10 aparecem a partir de 60 colunas, e F9 some quando `1−P` apaga. Nenhuma dica sai cortada.

### Defeito

**8. Baixa: em alguns casos `1−P` funciona uma vez e apaga na volta.** `nucleo/src/modos/probabilidade.rs`, em `leva`, no teste de `FOLGA_DA_TROCA`.
Poi(4), `≤`, a = 16, MS, `P→x`, MR: P(X ≤ x) = 0,999998867168471, x = 16. `1−P` leva a P(X > x) = 1,13283152916981e−6, x = 16, e a tecla apaga. A cauda levada tem mais algarismos do que 1 − p guarda, e o teste de 1e−11 vem antes da procura do k, embora a volta pedisse o mesmo 16. Nada fica errado, e a tecla `≤` traz de volta o valor anterior. Com os parâmetros iniciais e a de 0 a 59, foram 25 de 352. No sorteio, 1,6% das acumuladas acima de 1e−5.

### Observações

- A tecla também apaga quando nem 1 − p nem a cauda direta guardam o k. Com p digitado, não aconteceu nenhuma vez. Com acumuladas, foram 21 em 177 mil; com contas a menos de 1e−9 de uma acumulada, 283 em 181 mil; com vizinhas a até 200 ulp, 4%. Apagar é melhor que mudar o k, mas a pessoa não fica sabendo o motivo: é o defeito 2.
- Em 80 colunas, em Probabilidade, saem `Enter guarda` (em inglês, só na aba Passo a passo) e `↓ funções`. O `=` da tela, clicável, e o README cobrem o Enter; o ↓ só está no README. A escolha está comentada no código e me parece razoável. Em 60 colunas pode sair `Ctrl+Q sai`; em 40, saem também F9 e F10.

### Não conferido

- Windows: a soma de 1 + 1,1e−15 que motivou `0c0d12f` não aparece aqui. Se lá o quantil cair a poucos ulp de 1, e não em 1, o atalho não pega; perto do centro vi somas a até 1,3e−15 de 1.
- A janela, ao vivo ou em retrato: nela só mudou um comentário.
- O tempo de um desenho inteiro e o custo em versão de depuração.
- `1−P` apagada por p pequeno demais, no rodapé: vi só com a…b. O código é o mesmo.
