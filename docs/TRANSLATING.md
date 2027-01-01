# Translating Termical

You do not need to know Rust. Copy the table below into the issue of your language, or into a pull
request, and fill in the last column. If you do know Rust, see [Wiring it in](#wiring-it-in).

- Keep whatever is between `{}` exactly as it is: the program puts a number or a name there.
- Keep function names (`C`, `A`, `CR`, `S`, `Φ`, `ln`, `exp`, `Ans`) and symbols.
- Use the terms a statistics teacher in your country would use, not a literal translation.
- Steps are instructions ("Multiply", "Take the square root"): short, addressed to the reader.
- Error messages say what to fix. Keep that part.
- Tell us the **decimal mark** (`1.5` or `1,5`), the **thousands separator** and what separates
  function arguments (`C(5,2)` or `C(5;2)`) in your country.
- Partial translations help too.

## Wiring it in

Each text sits next to its translation, in `frase("português", "english")`, defined in
[`nucleo/src/idioma.rs`](../nucleo/src/idioma.rs). That function takes two languages today, so the first new
language also has to extend it: a new variant in `Idioma`, its code in `comum/src/idioma.rs`, and a third
text. Please comment on the issue before starting, so two people do not do the same work.
`nucleo/tests/idioma.rs` shows how the English version is checked.

## Texts

| English | Portuguese (original) | Your language |
|---|---|---|
| Switch mode | Trocar de modo | |
| Switch between light and dark | Alternar tema claro e escuro | |
| Show or hide the panel | Mostrar ou esconder o painel | |
| Step by step | Passo a passo | |
| History | Histórico | |
| Press = to save a calculation here. | Aperte = para guardar um cálculo aqui. | |
| Back to | Voltar a | |
| Clear history | Limpar histórico | |
| empty | vazio | |
| Delete | Apagar | |
| Clear the field | Limpar o campo | |
| Store the result in memory | Guardar o resultado na memória | |
| Use the value in memory | Usar o valor da memória | |
| Previous field | Campo anterior | |
| Next field | Próximo campo | |
| Change sign | Trocar sinal | |
| Decimal point | Vírgula | |
| Save to the history | Guardar no histórico | |
| {nome} must be between 0 and {maximo} | {nome} precisa estar entre 0 e {maximo} | |
| This count could not be completed | Não foi possível concluir esta contagem | |
| n must be between 1 and {MAXIMO} | n precisa estar entre 1 e {MAXIMO} | |
| The sum a + b + c cannot exceed {MAXIMO} | A soma a + b + c não pode passar de {MAXIMO} | |
| There are two decimal points in the same number: remove one | Há duas vírgulas no mesmo número: para separar valores, use ; | |
| There is a decimal point with no number: write it as 0.5 | Há uma vírgula sem número: escreva como 0,5 | |
| There is an invisible character in the expression: delete it and type again | Há um caractere invisível na expressão: apague e digite de novo | |
| “{palavra}” does not exist here: use √ (sqrt), ln, exp, Φ (phi), C, A or P, CR, π (pi), e or Ans | “{palavra}” não existe aqui: use √ (sqrt), ln, exp, Φ (phi), C, A, CR, π (pi), e ou Ans | |
| The symbol “{c}” is not used here: replace or delete it | O símbolo “{c}” não é usado aqui: troque ou apague | |
| The expression is longer than {MAIOR_TEXTO} characters: split it into parts | A expressão passou de {MAIOR_TEXTO} caracteres: divida a conta em partes | |
| Type an expression | Digite uma expressão | |
| For a power of ten, write ×10^; to multiply by e, write × | Para potência de dez, escreva ×10^; para multiplicar por e, escreva × | |
| The expression is incomplete: a number is missing at the end | A expressão está incompleta: falta um número no fim | |
| The , only separates the values of C, A and CR | O ; só separa os valores de C, A e CR | |
| {} takes a single value | {} pede um valor só | |
| {nome} takes two values separated by a comma, like {nome}(5,2) | {nome} pede dois valores separados por ;, como {nome}(5;2) | |
| Open a parenthesis after {funcao} | Abra um parêntese depois de {funcao} | |
| A number is missing before {simbolo} | Falta um número antes de {simbolo} | |
| There is a ) without its (: delete it or open the parenthesis | Há um ) sem o ( correspondente: apague ou abra o parêntese | |
| , | ; | |
| An operation is missing between two numbers | Falta uma operação entre dois números | |
| There is a number too large in the expression | Há um número grande demais na expressão | |
| This calculation has no result: check the values | Esta conta não tem resultado: confira os valores | |
| Result too large | Resultado grande demais | |
| Ans is empty: first compute, with =, a number that fits in it | Ans está vazio: calcule antes, com =, um número que caiba nele | |
| The factorial | O fatorial | |
| a value only close to  | um valor só perto de  | |
| {quem} takes integers from 0 to 1000, and got {perto}{texto} | {quem} pede inteiros de 0 a 1000, e recebeu {perto}{texto} | |
| Add | Some | |
| Subtract | Subtraia | |
| {titulo}: the difference is in digits that do not fit here | {titulo}: a diferença está em algarismos que não cabem aqui | |
| {titulo}: the smaller term does not reach the digits shown | {titulo}: a parcela menor não chega aos algarismos mostrados | |
| Apply the power of ten | Aplique a potência de dez | |
| Change the sign | Troque o sinal | |
| Compute the factorial | Calcule o fatorial | |
| Multiply | Multiplique | |
| Divide | Divida | |
| Compute the power | Calcule a potência | |
| Take the natural logarithm: the part beyond 1 does not fit here | Calcule o logaritmo natural: o que passa de 1 não cabe aqui | |
| Take the square root | Tire a raiz quadrada | |
| Take the natural logarithm | Calcule o logaritmo natural | |
| Raise e to the value | Eleve e ao valor | |
| Find the area to the left under the standard normal: 1 minus the area to the right, computed directly | Ache a área à esquerda na normal padrão: 1 menos a área à direita, calculada direto | |
| Find the area to the left under the standard normal | Ache a área à esquerda na normal padrão | |
| Count the combinations | Conte as combinações | |
| Count the arrangements | Conte os arranjos | |
| Count the combinations with repetition | Conte as combinações com repetição | |
| {conta} is too small to write: almost 0 | {conta} é pequeno demais para escrever: quase 0 | |
| {conta}: the digits cancelled out, and whether anything is left is unknown | {conta}: os algarismos se cancelaram, e não se sabe se sobra algo | |
| : the result is too small to show | : o resultado é pequeno demais para mostrar | |
| Cannot divide by zero | Não dá para dividir por zero | |
| Zero with a negative exponent is a division by zero: change the base or the exponent | Zero com expoente negativo é divisão por zero: mude a base ou o expoente | |
| A negative base needs an integer exponent | Base negativa pede expoente inteiro | |
| A negative number has no real square root: use a value from 0 up | Não há raiz quadrada real de número negativo: use um valor a partir de 0 | |
| ln takes a number greater than zero | ln pede um número maior que zero | |
| undefined | indefinido | |
| Fill in the field “{campo}” | Preencha o campo “{campo}” | |
| In the field “{campo}”, use a point for decimals and do not separate thousands | No campo “{campo}”, use vírgula nas casas decimais e não separe os milhares | |
| The field “{campo}” takes a number, like 2.5 | O campo “{campo}” pede um número, como 2,5 | |
| The number in the field “{campo}” is too large | O número no campo “{campo}” é grande demais | |
| Factorial | Fatorial | |
| Factorial down to a number | Fatorial até um número | |
| down to | até | |
| “down to” is greater than n: swap the two values | “até” é maior que n: troque os dois valores | |
| Multiply from n down to the chosen number | Multiplique de n até o número escolhido | |
| It is the factorial without the smaller factors | É o fatorial sem os fatores menores | |
| The last factor must be between 1 and n | O último fator precisa estar entre 1 e n | |
| Arrangement (k-permutation) | Arranjo | |
| Combination | Combinação | |
| Combination with repetition | Combinação com repetição | |
| Arrangement with repetition | Arranjo com repetição | |
| Circular permutation | Permutação circular | |
| Permutation with repetition | Permutação com repetição | |
| Derangement | Desarranjo | |
| Stirling, second kind | Stirling de 2ª espécie | |
| Catalan number | Número de Catalan | |
| Counting | Contagem | |
| Factorial, combination, arrangement | Fatorial, combinação, arranjo | |
| Choose one of the functions | Escolha uma das contas do teclado | |
| The field “{rotulo}” takes an integer from {menor} to {maior} | O campo “{rotulo}” pede um inteiro de {menor} a {maior} | |
| Multiply from n down to 1 | Multiplique de n até 1 | |
| 0! = 1 by definition | 0! = 1 por definição | |
| Fix one element and permute the rest | Fixe um elemento e permute o resto | |
| Count the orderings with no one in their own place | Conte as trocas sem ninguém no próprio lugar | |
| !0 = 1 by definition | !0 = 1 por definição | |
| !1 = 0: a single element has nowhere to go | !1 = 0: um elemento só não tem para onde ir | |
| Use the formula | Use a fórmula | |
| C(2n, n) / (n + 1) = C({}, {n}) / {} | C(2n; n) / (n + 1) = C({}; {n}) / {} | |
| A({n}, {k}) | A({n}; {k}) | |
| Order matters, no repetition | A ordem importa e não repete | |
| C({n}, {k}) | C({n}; {k}) | |
| Order does not matter, no repetition | A ordem não importa e não repete | |
| Choose nothing out of nothing | Escolha nada entre nada | |
| CR(0, 0) = 1: there is only one way | CR(0; 0) = 1: há um jeito só | |
| CR(0, 0) | CR(0; 0) | |
| CR({n}, {k}) | CR({n}; {k}) | |
| Order does not matter, repetition allowed | A ordem não importa e pode repetir | |
| C(n + k − 1, k) = C({total}, {k}) | C(n + k − 1; k) = C({total}; {k}) | |
| Order matters, repetition allowed | A ordem importa e pode repetir | |
| nᵏ = 0^0, which is 1 by convention | nᵏ = 0^0, que vale 1 por convenção | |
| S({n}, {k}) | S({n}; {k}) | |
| Count the partitions into k non-empty groups | Conte as partições em k grupos não vazios | |
| S(n, k) = k · S(n−1, k) + S(n−1, k−1) | S(n; k) = k · S(n−1; k) + S(n−1; k−1) | |
| Add up the repetitions | Some as repetições | |
| Divide by the swaps between equals | Divida pelas trocas entre iguais | |
| Cancel the repeated factors | Cancele os fatores repetidos | |
| Compare k with n | Compare k com n | |
| k is greater than n: there is no way to choose | k é maior que n: não há como escolher | |
| Exact result | Resultado exato | |
| A number with {digitos} digits | Número com {digitos} dígitos | |
| Add | Somar | |
| Subtract or change sign | Subtrair ou trocar o sinal | |
| Times | Vezes | |
| Divide | Dividir | |
| Power | Potência | |
| Open parenthesis | Abrir parêntese | |
| Close parenthesis | Fechar parêntese | |
| Separator | Separador | |
| Square root | Raiz quadrada | |
| Standard normal CDF | Acumulada da normal padrão | |
| Natural logarithm | Logaritmo natural | |
| Exponential | Exponencial | |
| The number pi | Número pi | |
| The number e | Número e | |
| Last saved result | Último resultado guardado | |
| Expression | Expressão | |
| Free calculation with + − × ÷ and functions | Conta livre com + − × ÷ e funções | |
| expression | expressão | |
| As a fraction | Como fração | |
| As a percentage | Em porcentagem | |
| Continue in the same order | Continue na mesma ordem | |
| … {omitidos} more operations, which do not fit here | … mais {omitidos} contas, que não cabem aqui | |
| save | guarda | |
| functions | funções | |
| modes | modos | |
| history | histórico | |
| quit | sai | |
| copy | copia | |
| Result copied. F8 again copies it with the expression | Resultado copiado. F8 de novo copia com a conta | |
| Expression and result copied | Conta e resultado copiados | |
| Result | Resultado | |
| theme | tema | |
| field | campo | |
| clear | limpa | |
| use | usa | |
| move | anda | |
| back | volta | |
| restore | volta à conta | |
| clear all | apaga tudo | |
| open | abre | |
| panel | painel | |
| steps | passos | |
| Press Enter to save a calculation here. | Aperte Enter para guardar um cálculo aqui. | |
| Probability | Probabilidade | |
| 15 distributions, with quantiles | 15 distribuições, com quantil | |
| Normal | Normal | |
| mean μ | média μ | |
| sd σ | desvio σ | |
| Student's t | t de Student | |
| df ν | graus ν | |
| Chi-squared | Qui-quadrado | |
| Snedecor's F | F de Snedecor | |
| df ν₁ | graus ν₁ | |
| df ν₂ | graus ν₂ | |
| Uniform | Uniforme | |
| min | mín. | |
| max | máx. | |
| rate λ | taxa λ | |
| Gamma | Gama | |
| shape α | forma α | |
| rate β | taxa β | |
| Log-normal | Log-normal | |
| log mean μ | μ do log | |
| log sd σ | σ do log | |
| Weibull | Weibull | |
| shape k | forma k | |
| scale λ | escala λ | |
| Binomial | Binomial | |
| Poisson | Poisson | |
| Geometric (trials until the 1st success) | Geométrica (tentativas até o 1º sucesso) | |
| NBin | BinN | |
| Negative binomial (trials until the r-th success) | Binomial negativa (tentativas até o r-ésimo sucesso) | |
| Hyper | Hiper | |
| Hypergeometric | Hipergeométrica | |
| total N | total N | |
| succ. K | suc. K | |
| sample n | amos. n | |
| At most a | Até a | |
| Less than a | Menos que a | |
| At least a | Pelo menos a | |
| More than a | Mais que a | |
| From a to b | De a até b | |
| Complement | Complemento | |
| Quantile | Quantil | |
| The rate λ | A taxa λ | |
| The probability p | A probabilidade p | |
| The mean μ | A média μ | |
| The standard deviation σ | O desvio σ | |
| The degrees of freedom ν | O número de graus ν | |
| The degrees of freedom ν₁ | O número de graus ν₁ | |
| The degrees of freedom ν₂ | O número de graus ν₂ | |
| The minimum | O mínimo | |
| The maximum | O máximo | |
| The range from minimum to maximum | A distância do mínimo ao máximo | |
| The shape α | A forma α | |
| The rate β | A taxa β | |
| The parameter α | O parâmetro α | |
| The parameter β | O parâmetro β | |
| The log mean μ | O μ do logaritmo | |
| The log sd σ | O σ do logaritmo | |
| The shape k | A forma k | |
| The scale λ | A escala λ | |
| The number of trials n | O número de tentativas n | |
| The number of successes r | O número de sucessos r | |
| The total N | O total N | |
| The number of successes K | O número de sucessos K | |
| The sample n | A amostra n | |
| Could not compute this accurately: use less extreme values | Não deu para calcular com precisão: use valores menos extremos | |
| {nome} must be greater than zero | {nome} precisa ser maior que zero | |
| {nome} must be between {menor} and {maior} | {nome} precisa estar entre {menor} e {maior} | |
| {nome} must be an integer from {menor} to {maior} | {nome} precisa ser um inteiro de {menor} a {maior} | |
| {nome} must be at least {menor} for values of this size | {nome} precisa ser pelo menos {menor} com valores desse tamanho | |
| The maximum must be greater than the minimum | O máximo precisa ser maior que o mínimo | |
| Choose one of the distributions | Escolha uma das distribuições do teclado | |
| The value of a must be less than or equal to b | O valor de a precisa ser menor ou igual ao de b | |
| The answer is beyond the numbers that fit here: use a less extreme probability | A resposta passa dos números que cabem aqui: use uma probabilidade menos extrema | |
| The answer cannot be told apart from {ponta}: use a less extreme probability | A resposta não se distingue de {ponta}: use uma probabilidade menos extrema | |
| The probability is too small: use at least {menor} | A probabilidade é pequena demais: use a partir de {menor} | |
| The probability must be greater than 0 and less than 1 | A probabilidade precisa ser maior que 0 e menor que 1 | |
| does not exist | não existe | |
| Probability obtained | Probabilidade obtida | |
| Mean E(X) | Média E(X) | |
| SD of X | Desvio de X | |
| Variance of X | Variância de X | |
| A single point has no area | Um ponto só não tem área | |
| Find the values that count | Veja quais valores contam | |
| No possible value of X fits: {evento} = 0 | Nenhum valor possível de X atende: {evento} = 0 | |
| Every possible value of X fits | Todo valor possível de X atende | |
| Read the tail | Leia a cauda | |
| Read the cumulative | Leia a acumulada | |
| Use the complement | Use o complemento | |
| Use the symmetry of the normal | Use a simetria da normal | |
| Add up the upper tail directly: 1 − F would lose digits | Some a cauda de cima direto: 1 − F perderia algarismos | |
| Subtract the cumulatives | Subtraia as acumuladas | |
| Subtract the upper tails | Subtraia as caudas de cima | |
| Add up the area directly: the range is narrow, and subtracting would lose digits | Some a área direto: a faixa é estreita, e subtrair perderia algarismos | |
| Area under the curve from {de} to {ate}{igual} | Área sob a curva de {de} a {ate}{igual} | |
| and | e | |
| Use the cumulative formula | Use a fórmula da acumulada | |
| Standardize | Padronize | |
| Take the logarithm and standardize | Tire o logaritmo e padronize | |
| Use the cumulative | Use a acumulada | |
| F(x) = P(X ≤ x), with X ~ {} | F(x) = P(X ≤ x), com X ~ {} | |
| X can take only one value | X só pode ter um valor | |
| Compute each one | Calcule cada um | |
| Add them up | Some | |
| Add the ones left out and use the complement | Some os que ficam de fora e use o complemento | |
| Sum the series: it is the chance of only failing before | Some a série: é a chance de só falhar antes | |
| It is a single value | É um valor só | |
| Switch to the lower tail | Passe para a cauda de baixo | |
| Invert the cumulative | Inverta a acumulada | |
| Solve the cumulative for x | Isole x na acumulada | |
| Invert the cumulative by symmetry | Inverta a acumulada pela simetria | |
| Undo the standardization | Desfaça a padronização | |
| Undo the standardization and the logarithm | Desfaça a padronização e o logaritmo | |
| Invert the upper tail | Inverta a cauda de cima | |
| Check | Confira | |
| Find the smallest k that fits | Procure o menor k que atende | |
| The one before does not fit yet | O anterior ainda não atende | |
| This is the first that fits | Este é o primeiro que atende | |
| infinite | infinito / infinita | |
| Graph | Gráfico | |
| graph | gráfico | |
| Steps | Passos | |
| calculator | calculadora | |
| Events | Eventos | |
| Union, conditional, Bayes | União, condicional, Bayes | |
| Union | União | |
| Conditional | Condicional | |
| Intersection | Interseção | |
| Total | Total | |
| Total probability | Probabilidade total | |
| Bayes | Bayes | |
| Bayes' theorem | Teorema de Bayes | |
| Difference | Diferença | |
| Indep. | Indep. | |
| Independence check | Teste de independência | |
| At least one | Pelo menos um | |
| Odds | Chance | |
| Odds | Chance (odds) | |
| Substitute | Substitua | |
| Add them and take away the part counted twice | Some e tire a parte contada duas vezes | |
| Neither | Nenhum dos dois | |
| Exactly one | Exatamente um | |
| Restrict the space to B | Restrinja o espaço a B | |
| Use the product rule | Use a regra do produto | |
| Split B into two cases | Separe B em dois casos | |
| Find P(Aᶜ) | Ache P(Aᶜ) | |
| Find the part that comes from A | Ache a parte que vem de A | |
| Divide by the probability of B | Divida pela probabilidade de B | |
| P(A) before knowing B | P(A) antes de saber B | |
| Take it from the total | Tire do total | |
| Take away from A what is also in B | Tire de A o que também está em B | |
| Yes | Sim | |
| No | Não | |
| Independent? {conta} and P(A∩B) = {} | Independentes? {conta} e P(A∩B) = {} | |
| Multiply P(A) by P(B) | Multiplique P(A) por P(B) | |
| Compare with P(A∩B) | Compare com P(A∩B) | |
| Find the chance of none | Ache a chance de nenhum | |
| None | Nenhum | |
| Divide happening by not happening | Divida ocorrer por não ocorrer | |
| Log odds | Log da chance | |
| Odds of A = {conta} | Chance de A = {conta} | |
| The field “{campo}” takes a probability, from 0 to 1, like 0.4 | O campo “{campo}” pede uma probabilidade, de 0 a 1, como 0,4 | |
| P(A∩B) cannot be greater than {evento}, which is {limite} | P(A∩B) não pode passar de {evento}, que é {limite} | |
| The union would exceed 1: with this P(A) and P(B), P(A∩B) is at least {minimo} | A união passaria de 1: com esses P(A) e P(B), P(A∩B) é pelo menos {minimo} | |
| P(B) must be greater than 0: nothing is conditional on the impossible | P(B) precisa ser maior que 0: não há condicional a algo impossível | |
| P(B) is 0 with these values: B never happens, so there is no P(A\|B) | P(B) dá 0 com esses valores: B nunca acontece, e não há P(A\|B) | |
| The field “n” takes an integer from 1 to 1000000000 | O campo “n” pede um inteiro de 1 a 1000000000 | |
| P(A) must be less than 1: a certain event has no odds against it | P(A) precisa ser menor que 1: o certo não tem chance contra | |
| Random variable | Variável aleatória | |
| Table of x and P(x) | Tabela de x e P(x) | |
| Expected value | Esperança | |
| Second moment | Segundo momento | |
| Variance | Variância | |
| SD(X) | DP(X) | |
| Standard deviation | Desvio padrão | |
| Entropy in bits | Entropia em bits | |
| This function has no table | Esta conta não tem tabela | |
| P(x) goes from 0 to 1, and for x = {x} it is {p} | P(x) vai de 0 a 1, e a de x = {x} é {p} | |
| The table is empty: fill in x and P(x) and add them | A tabela está vazia: preencha x e P(x) e inclua | |
| The P(x) add up to {soma}: {diferenca} over 1 | As P(x) somam {soma}: sobra {diferenca} para dar 1 | |
| The P(x) add up to {soma}: {diferenca} short of 1 | As P(x) somam {soma}: falta {diferenca} para dar 1 | |
| The table holds up to {MAIS_LINHAS} rows: remove one before adding | A tabela vai até {MAIS_LINHAS} linhas: tire uma antes de incluir | |
| The table holds up to {MAIS_LINHAS} rows | A tabela vai até {MAIS_LINHAS} linhas | |
| Row {} of the table takes two values: x and P(x) | A linha {} da tabela pede dois valores: x e P(x) | |
| Merge the repeated x | Junte os x repetidos | |
| Add up x · P(x) | Some x · P(x) | |
| Add up x² · P(x) | Some x² · P(x) | |
| Subtract E(X)² | Subtraia E(X)² | |
| Add up P(x) · log₂(1/P(x)) | Some P(x) · log₂(1/P(x)) | |
| Values | Valores | |
| values | valores | |
| Add (a row to the table) | Incluir | |
| Add to the table | Incluir na tabela | |
| Remove | Tirar | |
| Remove the last row | Tirar a última linha | |
| Example. The first row you add, or a list you paste, replaces it. | Exemplo. A primeira linha incluída ou uma lista colada toma o lugar dele. | |
| Fill in the fields and press Add, or paste a list. | Preencha os campos e aperte Incluir, ou cole uma lista. | |
| Fill in the fields and press Enter, or paste a list. | Preencha os campos e aperte Enter, ou cole uma lista. | |
| Press a row to correct it. A pasted list goes at the end. | Aperte uma linha para corrigir. Uma lista colada entra no fim. | |
| Click a row to correct it. A pasted list goes at the end. | Clique numa linha para corrigir. Uma lista colada entra no fim. | |
| Correct | Corrigir | |
| correct | corrige | |
| remove | tira | |
| add | inclui | |
| Clear table | Limpar tabela | |
| The standard deviation s | O desvio s | |
| The standard deviation s₁ | O desvio s₁ | |
| The standard deviation s₂ | O desvio s₂ | |
| The number of successes | O número de sucessos | |
| The number of successes in sample 1 | O número de sucessos da amostra 1 | |
| The number of successes in sample 2 | O número de sucessos da amostra 2 | |
| {nome} must be greater than 0 and less than 1 | {nome} precisa ser maior que 0 e menor que 1 | |
| The confidence must be greater than 0% and less than 100% | A confiança precisa ser maior que 0% e menor que 100% | |
| The confidence must be at least {menor}% | A confiança precisa ser pelo menos {menor}% | |
| The interval is beyond the numbers that fit here: change the unit of the data | O intervalo passa dos números que cabem aqui: troque a unidade dos dados | |
| The standard deviation σ₀ | O desvio σ₀ | |
| The sum n₁ + n₂ cannot exceed {maior} | A soma n₁ + n₂ não pode passar de {maior} | |
| The proportion p₀ | A proporção p₀ | |
| Each sample has only successes or only failures: the Wald standard error is zero, so there is no interval | As duas amostras só têm sucessos ou só fracassos: o erro padrão de Wald é zero, e não há intervalo | |
| Both samples have only successes, or only failures: with no variation there is nothing to test | As duas amostras só têm sucessos, ou só fracassos: sem variação não há o que testar | |
| The sample would exceed {maior}: accept a larger error | A amostra passaria de {maior}: aceite um erro maior | |
| The error | O erro | |
| The expected proportion must be greater than 0 and less than 1: with no guess, use {meio} | A proporção prevista precisa ser maior que 0 e menor que 1: sem palpite, use {meio} | |
| The level α | O nível α | |
| two-sided p | p bilateral | |
| CI μ | IC μ | |
| Interval for the mean | Intervalo para a média | |
| CI p | IC p | |
| Interval for the proportion | Intervalo para a proporção | |
| CI σ² | IC σ² | |
| Interval for the variance | Intervalo para a variância | |
| CI Δμ | IC Δμ | |
| Interval for the difference in means (Welch) | Intervalo para a diferença de médias (Welch) | |
| CI Δp | IC Δp | |
| Interval for the difference in proportions | Intervalo para a diferença de proporções | |
| Test for the mean | Teste para a média | |
| Test for the proportion | Teste para a proporção | |
| Test for the variance | Teste para a variância | |
| Test for two means (Welch) | Teste para duas médias (Welch) | |
| Test for two proportions | Teste para duas proporções | |
| Test for two variances | Teste para duas variâncias | |
| Sample size to estimate a mean | Amostra para estimar uma média | |
| Sample size to estimate a proportion | Amostra para estimar uma proporção | |
| Power of the z test for the mean | Poder do teste z para a média | |
| Effect size, Cohen's d | Tamanho de efeito d de Cohen | |
| mean 1 | média 1 | |
| mean | média | |
| mean 2 | média 2 | |
| succ. 1 | suc. 1 | |
| successes | sucessos | |
| succ. 2 | suc. 2 | |
| error | erro | |
| expected p | p prév. | |
| diff. | difer. | |
| Inference | Inferência | |
| Intervals, tests, sample size | Intervalos, testes, tamanho de amostra | |
| 1 degree of freedom | 1 grau de liberdade | |
| {texto} degrees of freedom | {texto} graus de liberdade | |
| Caution | Atenção | |
| Method | Método | |
| with fewer than 30 values in a sample, it only holds if the data are close to normal | com menos de 30 valores numa amostra, só vale se os dados forem perto da normal | |
| it only holds if the data are close to normal, even with a large n | só vale se os dados forem perto da normal, mesmo com n grande | |
| fewer than 5 successes or failures: the Wald interval covers less than the stated confidence | menos de 5 sucessos ou fracassos: o intervalo de Wald acerta menos que a confiança pedida | |
| fewer than 5 successes or failures expected under H₀: z is a poor approximation, and {ingles} | menos de 5 sucessos ou fracassos esperados sob H₀: o z aproxima mal, e {portugues} | |
| {conf} CI for {de_que} ({metodo}) | IC de {conf} para {de_que} ({metodo}) | |
| Find the critical {letra} | Ache o {letra} crítico | |
| Find the margin of error | Ache a margem de erro | |
| Subtract and add the margin | Subtraia e some a margem | |
| Margin of error | Margem de erro | |
| Standard error | Erro padrão | |
| Critical {letra} | {letra} crítico | |
| Degrees of freedom | Graus de liberdade | |
| Find the standard error | Ache o erro padrão | |
| Find the proportion | Ache a proporção | |
| Find the Wilson center, (x + z²/2) / (n + z²) | Ache o centro de Wilson, (x + z²/2) / (n + z²) | |
| Find the Wilson margin, z · √(x(n − x)/n + z²/4) / (n + z²) | Ache a margem de Wilson, z · √(x(n − x)/n + z²/4) / (n + z²) | |
| Observed proportion | Proporção observada | |
| Critical z | z crítico | |
| Wald interval | Intervalo de Wald | |
| the Wald interval goes outside 0 to 1, where no proportion exists | o intervalo de Wald sai de 0 a 1, onde uma proporção não existe | |
| Find (n − 1) · s² | Ache (n − 1) · s² | |
| Find the critical χ² values | Ache os χ² críticos | |
| Divide by each one | Divida por cada um | |
| Interval for σ | Intervalo para σ | |
| Critical χ² values | χ² críticos | |
| Find the difference | Ache a diferença | |
| Find the standard error, √(s₁²/n₁ + s₂²/n₂) | Ache o erro padrão, √(s₁²/n₁ + s₂²/n₂) | |
| Adjust the degrees of freedom (Welch), with v = s²/n | Ajuste os graus de liberdade (Welch), com v = s²/n | |
| Find the proportions | Ache as proporções | |
| Find the standard error, with x(n − x)/n³ from each sample | Ache o erro padrão, com x(n − x)/n³ de cada amostra | |
| the interval goes outside −1 to 1, where no difference in proportions exists | o intervalo sai de −1 a 1, onde uma diferença de proporções não existe | |
| reject H₀ | rejeita H₀ | |
| do not reject H₀ | não rejeita H₀ | |
| Add the two tails of the standard normal | Some as duas caudas da normal padrão | |
| Add the two tails of Student's t | Some as duas caudas da t de Student | |
| Find the smaller tail | Ache a menor cauda | |
| degrees of freedom: | graus de liberdade: | |
| Double it, because the test is two-sided | Dobre, porque o teste é bilateral | |
| {letra} statistic | Estatística {letra} | |
| Distribution | Distribuição | |
| standard normal, no degrees of freedom | normal padrão, sem graus de liberdade | |
| Left one-sided p | p unilateral à esquerda | |
| Right one-sided p | p unilateral à direita | |
| At α = {} | Com α = {} | |
| Calculate {letra} | Calcule {letra} | |
| Student's t, one sample | t de Student, uma amostra | |
| Find the standard error under H₀, √(p₀(1 − p₀)/n) | Ache o erro padrão sob H₀, √(p₀(1 − p₀)/n) | |
| z, with the standard error under H₀ | z, com o erro padrão sob H₀ | |
| the exact binomial is better | a binomial exata é melhor | |
| Calculate χ², (n − 1) · s² / σ₀² | Calcule χ², (n − 1) · s² / σ₀² | |
| χ² for one variance; p is twice the smaller tail | χ² de uma variância; p é o dobro da menor cauda | |
| Welch's t, without assuming equal variances | t de Welch, sem supor variâncias iguais | |
| Combine the samples into one proportion | Junte as amostras numa proporção só | |
| Find the standard error, √(p(1 − p)(1/n₁ + 1/n₂)) with the combined p | Ache o erro padrão, √(p(1 − p)(1/n₁ + 1/n₂)) com o p das duas juntas | |
| z, with the combined proportion | z, com a proporção combinada | |
| Fisher's exact test is better | o teste exato de Fisher é melhor | |
| Divide the variances, s₁² / s₂² | Divida as variâncias, s₁² / s₂² | |
| F = s₁²/s₂²; p is twice the smaller tail | F = s₁²/s₂²; p é o dobro da menor cauda | |
| Minimum n at {conf_texto} confidence | n mínimo com {conf_texto} de confiança | |
| Round up | Arredonde para cima | |
| Apply (z · σ / error)² | Aplique (z · σ / erro)² | |
| Apply z² · p · (1 − p) / error² | Aplique z² · p · (1 − p) / erro² | |
| this n gives fewer than 5 expected successes or failures, and the normal formula is a poor approximation | com este n esperam-se menos de 5 sucessos ou fracassos, e a fórmula pela normal aproxima mal | |
| Find the critical z | Ache o z crítico | |
| Find the shift, difference · √n / σ | Ache o deslocamento, diferença · √n / σ | |
| Find the area beyond each critical value, with the shifted normal | Ache a área além de cada crítico, com a normal deslocada | |
| Add them | Some as duas | |
| Type II error (β) | Erro tipo II (β) | |
| two-sided z, with known σ | z bilateral, com σ conhecido | |
| Power to detect {} at α = {} | Poder para detectar {} com α = {} | |
| negligible | desprezível | |
| small | pequeno | |
| medium | médio | |
| large | grande | |
| Pool the standard deviations, weighted by n − 1 | Junte os desvios, com pesos n − 1 | |
| Divide the difference | Divida a diferença | |
| Cohen's d, with the pooled standard deviation | d de Cohen, com o desvio combinado | |
| Usual reading (Cohen) | Leitura usual (Cohen) | |
| Pooled standard deviation | Desvio combinado | |
| {nome} is too small: change the unit of the data | {nome} é pequeno demais: troque a unidade dos dados | |
| the interval is too narrow for the display: the full limits are in the steps | o intervalo é estreito demais para o visor: os limites inteiros estão no passo a passo | |
