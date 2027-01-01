Veredito: aprovado

Parecer da fase 5, Inferência, sobre a árvore de trabalho da branch `fase-5-inferencia`, ainda sem commit, a partir de `d1f31f6`. Não achei conta errada, regra do CLAUDE.md violada nem item do ESPEC faltando. Fica um defeito baixo, na correção dos intervalos estreitos.

A janela não foi aberta ao vivo. Veja "Não conferido".

## Provas

- `./scripts/verificar.sh 5`: seis etapas `ok`, "tudo certo".
- **Protegidos**: nada mudou em `referencia/`, `FASE` (continua 4), `nucleo/tests/referencia.rs`, `scripts/`, `.claude/`, ESPEC, PLANO e CLAUDE.md. O último commit a tocar os protegidos é o da fase 4. `sha256sum -c` passa.
- **`nucleo/src/referencia.rs`**: só chamadas às funções que as teclas usam. Não há `#[allow]` no código novo, nem caso especial com valor de teste.
- **ESPEC e PLANO**: as 15 teclas estão lá, com os campos na ordem do ESPEC e as convenções pedidas: Welch, Wilson, Wald, erro sob H₀, proporção combinada, F = s₁²/s₂², desvio combinado. Os 6 testes mostram H₀, estatística, graus (ou "normal padrão, sem graus"), p bilateral e os dois unilaterais.

**Varredura contra o R**: 22.374 contas sorteadas, nas 15 teclas, com n até 10 mil. Todas batem a menos de 1e−9, salvo 16:
- 15 são de `tm`, `t2` e `dc` com médias quase iguais, e chegam a 9,3e−9. Refiz quatro de `tm` com 40 algarismos, e quem perde é o R, na subtração em `f64`: para −8431,055 contra −8431,0453 (s 0,012, n 146), t = −9,7671288286556, e o programa dá −9,767128828655613. As outras 11 são do mesmo tipo, e não as refiz.
- 1 é de `tp2`, com p perto de 1e−323, que no R dá 0. A tela mostra `< 1e−307`.

Contas fora da referência, por série em Julia com 300 bits, escrita para este parecer:

| Entrada | Obtido | Esperado | |
|---|---|---|---|
| tm 52 8 25, μ₀ = −50 (cauda) | 2,70904617707738e−28 | 2,70904617707738e−28 | certo |
| t2 10 1 50; 0 2 60 (cauda) | 4,26957455994101e−53 | 4,26957455994102e−53 | certo |
| tv 0,001 30, σ₀ = 1 (cauda) | 4,13070905659752e−82 | 4,13070905659746e−82 | certo |
| tf 0,01 40; 1 20 (cauda) | 1,15682600492189e−65 | 1,15682600492184e−65 | certo |
| tv 1e−200 2, σ₀ = 1 (χ² fora do `f64`) | 1,59576912160574e−200 | 1,59576912160573e−200 | certo |
| tf 1e−180 2; 1 8 (F fora do `f64`) | 1,53996580332901e−180 | 1,53996580332907e−180 | certo |
| tf 1e180 5; 1 2 (F fora do `f64`) | 1,49999999999997e−180 | 1,5e−180 | certo |
| ip 1 de 1e15, 95% (borda) | 1,76524554935153e−16 e 5,66493426575895e−15 | os mesmos | certo |

**n mínimo**: 18 mil erros escolhidos para a fórmula cair ao lado de um inteiro, conferidos com 200 bits. Nunca sai menor que o certo. Em 8966 sai um a mais, como o DECISOES registra. Nos 3000 casos comuns da varredura não houve diferença.

**As três correções sem revisão**, com 15 mil pedidos de `im`, `ip`, `iv`, `idm` e `idp`, em português e inglês, com s a partir de 1e−14:
- A conta do último passo fecha em todos.
- Os limites nunca ficam iguais nos passos. No visor, só ficam iguais quando há o aviso.
- O visor não se afasta do passo em mais de 1% da largura do intervalo, salvo com aviso.
- Nenhum pânico, NaN ou inf. Desvio subnormal dá "é pequeno demais: troque a unidade dos dados" em `im`, `iv` e `idm`, e a versão em inglês em `idm`.

**Passo a passo à mão**, graus de Welch do exemplo: 2,56 + 1,633333 = 4,193333, ao quadrado 17,584044; 2,56²/24 = 0,273067 e 1,633333²/29 = 0,091992, soma 0,365059; a razão é 48,1677. E t = 5/2,047763 = 2,44169. Conferem com a tela.

**Fontes**: li as citações e não achei nenhuma errada, mas de memória, sem abrir os textos. Isso inclui as duas pendentes: a seção 5.6 do Numerical Recipes é a de equações quadráticas e cúbicas, e a tabela 1 de Cohen (1992) traz d com 0,20, 0,50 e 0,80. As fórmulas da DLMF 8.7.1 e 8.17.7 foram testadas pelos números acima.

**Textos**: por script, toda frase nova do TRANSLATING existe no código. As do código que não estão nele são fórmulas, citações e `conf. %`, igual nos dois idiomas.

**Desenho**: vi retratos fora da tela das 15 teclas na janela mínima, e de 7 na de 800×800. Nada cortado, e o traço da tecla não cobre o rótulo. Em uma cópia do projeto, retratei dois intervalos estreitos, um deles em inglês: o visor quebra em duas linhas e o aviso cabe. Também nela desenhei `idp` e `t2` no terminal, em 100×45, 80×24 e 50×30: os rótulos ficam inteiros.

## Defeitos (gravidade, arquivo e linha, como reproduzir)

Nenhum reprova.

**1. Baixa: intervalo estreito além de uns 44 algarismos promete limites que os passos não mostram.** `nucleo/src/modos/inferencia.rs`, em `algarismos_dos_limites` e `estreito_demais`.
- IC μ com média 1, s = 1e−48, n = 10: o aviso diz que "os limites inteiros estão no passo a passo", mas lá se lê `1 − 7,15…e−49 = 1; 1 + 7,15…e−49 = 1`.
- Com s = 1e−53 ou menos, o aviso some, e o visor mostra `[1; 1]` sem explicação.
- A causa: `Medida` guarda 52 algarismos, e `para_subtrair` acrescenta no máximo 40. A margem de erro continua certa nos fatos. Dado real não chega aí.

Observações, sem defeito:
- IC p com 999999999999999 de 1e15 mostra "Proporção observada: 1": é o arredondamento a 10 algarismos.
- O aviso de estreito também aparece quando o visor ainda distingue os limites, com menos algarismos na largura: −1000000,2 com s = 1e−7 e n = 25.

## Não conferido

- **A janela ao vivo**: mouse, teclado, foco, copiar e colar. Só retratos fora da tela.
- O terminal ao vivo: só desenhado em teste. As cores das duas caudas, só pelo teste automático.
- O tema escuro na Inferência, e em inglês na janela só IC μ.
- As citações contra os textos originais.
- n acima de 10 mil na comparação com o R; acima disso, só casos isolados e os testes do projeto.
- Leitor de tela, Windows e macOS.
