//! Medidas de uma lista de números.
//!
//! As contas são em inteiros: os valores vão ao mesmo denominador, e cada desvio
//! da média, multiplicado por n, é exato. Assim 1000000,1 e 1000000,2 não perdem
//! nada, e só a raiz, a média geométrica e a harmônica arredondam.
//!
//! Cada valor vale pelo decimal que está na tabela, tenha 3 ou 17 algarismos:
//! 0,3 e 0,30000000000000004 são valores diferentes.

use crate::expressao::racional::Racional;
use crate::formato::{Decimal, numero};
use crate::idioma::frase;
use crate::inteiro::Inteiro;
use crate::modo::Erro;
use crate::variavel::raiz_decimal;

/// Abaixo disto um `f64` já perde algarismos.
const MENOR_EXATO: f64 = 1e-307;
/// Algarismos guardados de um valor exato: os do passo a passo mais os que uma
/// subtração pode comer.
const GUARDADOS: usize = 52;
pub(crate) fn recusa<T>(portugues: &str, ingles: &str) -> Result<T, Erro> {
    Err(Erro(frase(portugues, ingles).to_owned()))
}

// ---------------------------------------------------------------- resultado

/// Resultado de uma conta, sem o limite de tamanho de um `f64`.
#[derive(Debug, Clone)]
pub(crate) struct Medida {
    decimal: Decimal,
    aproximado: f64,
}

impl Medida {
    pub fn exata(valor: &Racional) -> Self {
        Self {
            decimal: valor.decimal(GUARDADOS).0,
            aproximado: valor.para_f64().0,
        }
    }

    /// Um valor da lista, com os algarismos que a tabela mostra.
    pub fn dado(valor: f64) -> Self {
        Self::exata(&Racional::do_digitado(valor))
    }

    /// √`quadrado`, com o sinal pedido.
    pub fn raiz(quadrado: &Racional, negativa: bool) -> Self {
        let mut decimal = raiz_decimal(quadrado);
        decimal.negativo = negativa && !decimal.digitos.is_empty();
        Self {
            aproximado: decimal.valor(),
            decimal,
        }
    }

    pub fn de_f64(valor: f64) -> Self {
        Self {
            decimal: Decimal::de_f64(valor, 17),
            aproximado: valor,
        }
    }

    /// O mesmo valor em porcentagem.
    pub fn em_porcentagem(&self) -> Self {
        let mut decimal = self.decimal.clone();
        if !decimal.digitos.is_empty() {
            decimal.expoente += 2;
        }
        Self {
            aproximado: decimal.valor(),
            decimal,
        }
    }

    /// O `f64` mais próximo; infinito quando não cabe.
    pub fn aproximado(&self) -> f64 {
        self.aproximado
    }

    /// ln do valor, que é positivo e pode ser menor que o menor `f64`.
    pub fn logaritmo(&self) -> f64 {
        let mut mantissa = self.decimal.clone();
        if self.aproximado >= MENOR_EXATO {
            return self.aproximado.ln();
        }
        mantissa.expoente = 0;
        mantissa.valor().ln() + f64::from(self.decimal.expoente) * std::f64::consts::LN_10
    }

    pub fn racional(&self) -> Racional {
        Racional::de_decimal(&self.decimal)
    }

    pub fn negativa(&self) -> bool {
        self.decimal.negativo
    }

    pub fn texto(&self, algarismos: usize) -> String {
        self.decimal.arredondado(algarismos).escrever(algarismos)
    }

    /// O que vai para a memória. `None` quando não cabe em `f64` com todos os
    /// algarismos.
    pub fn valor(&self) -> Option<f64> {
        if self.decimal.digitos.is_empty() {
            return Some(0.0);
        }
        let cabe = (MENOR_EXATO..=f64::MAX).contains(&self.aproximado.abs());
        cabe.then_some(self.aproximado)
    }

    /// Algarismos a escrever nesta parcela para a subtração mostrada chegar em
    /// `resultado` com `algarismos`.
    pub fn para_subtrair(&self, resultado: &Self, algarismos: usize) -> usize {
        if self.decimal.digitos.is_empty() || resultado.decimal.digitos.is_empty() {
            return algarismos;
        }
        let comidos = self.decimal.expoente - resultado.decimal.expoente;
        algarismos + comidos.clamp(0, 40) as usize
    }
}

// ------------------------------------------------------------ dois `f64`

/// a + b e o que o arredondamento da soma perdeu: Knuth, *The Art of Computer
/// Programming*, vol. 2, seção 4.2.2, teorema B.
fn soma_exata(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let da_b = s - a;
    (s, (a - (s - da_b)) + (b - da_b))
}

/// `alto` + `baixo`, com cerca de 32 algarismos: T. Dekker, "A floating-point
/// technique for extending the available precision", Numer. Math. 18 (1971).
#[derive(Clone, Copy)]
struct Duplo {
    alto: f64,
    baixo: f64,
}

impl Duplo {
    fn de(alto: f64) -> Self {
        Self { alto, baixo: 0.0 }
    }

    fn um() -> Self {
        Self::de(1.0)
    }

    /// 1/x.
    fn inverso(x: f64) -> Self {
        let alto = x.recip();
        Self {
            alto,
            baixo: -alto.mul_add(x, -1.0) / x,
        }
    }

    fn vezes(self, outro: Self) -> Self {
        let p = self.alto * outro.alto;
        let e =
            self.alto.mul_add(outro.alto, -p) + (self.alto * outro.baixo + self.baixo * outro.alto);
        let (alto, baixo) = soma_exata(p, e);
        Self { alto, baixo }
    }

    fn elevado_a(self, n: u32) -> Self {
        let mut resultado = Self::um();
        for i in (0..u32::BITS - n.leading_zeros()).rev() {
            resultado = resultado.vezes(resultado);
            if n >> i & 1 == 1 {
                resultado = resultado.vezes(self);
            }
        }
        resultado
    }

    /// O mesmo valor como m·2ᵉ, com m de 1 a 2. `alto` é positivo e normal.
    fn normal(self) -> (Self, i64) {
        let e = (self.alto.to_bits() >> 52) as i32 - 1023;
        // Em duas vezes, porque 2^−1023 já não é normal.
        let (a, b) = (2_f64.powi(-(e / 2)), 2_f64.powi(-(e - e / 2)));
        let mantissa = Self {
            alto: self.alto * a * b,
            baixo: self.baixo * a * b,
        };
        (mantissa, i64::from(e))
    }
}

/// Expoente do primeiro algarismo.
fn expoente_decimal(valor: f64) -> i32 {
    let texto = format!("{valor:e}");
    texto
        .split_once('e')
        .and_then(|(_, e)| e.parse().ok())
        .unwrap_or(0)
}

/// `valor`·10^`mais`, a partir do decimal digitado e com um arredondamento só.
fn com_expoente(valor: f64, mais: i32) -> f64 {
    let texto = format!("{valor:e}");
    let (mantissa, _) = texto.split_once('e').unwrap_or((&texto, "0"));
    let expoente = expoente_decimal(valor) + mais;
    format!("{mantissa}e{expoente}").parse().unwrap_or(valor)
}

// -------------------------------------------------------------------- lista

/// Inteiro com sinal, só com o que as somas daqui pedem.
#[derive(Debug, Clone)]
pub(crate) struct ComSinal {
    negativo: bool,
    modulo: Inteiro,
}

impl ComSinal {
    pub fn zero() -> Self {
        Self {
            negativo: false,
            modulo: Inteiro::novo(0),
        }
    }

    pub fn mais(&self, outro: &Self) -> Self {
        if self.negativo == outro.negativo {
            return Self {
                negativo: self.negativo,
                modulo: self.modulo.soma(&outro.modulo),
            };
        }
        let (maior, menor) = if self.modulo >= outro.modulo {
            (self, outro)
        } else {
            (outro, self)
        };
        Self {
            negativo: maior.negativo,
            modulo: maior
                .modulo
                .subtrair(&menor.modulo)
                .unwrap_or_else(|| Inteiro::novo(0)),
        }
    }

    pub fn vezes(&self, outro: &Self) -> Self {
        Self {
            negativo: self.negativo != outro.negativo,
            modulo: self.modulo.produto(&outro.modulo),
        }
    }

    fn oposto(&self) -> Self {
        Self {
            negativo: !self.negativo,
            modulo: self.modulo.clone(),
        }
    }

    pub fn racional(self) -> Racional {
        let modulo = Racional::inteiro(self.modulo);
        if self.negativo {
            modulo.oposto()
        } else {
            modulo
        }
    }
}

pub(crate) fn soma(parcelas: impl Iterator<Item = ComSinal>) -> ComSinal {
    parcelas.fold(ComSinal::zero(), |s, p| s.mais(&p))
}

/// `a ÷ b`, com b que já se sabe diferente de zero.
pub(crate) fn dividido(a: &Racional, b: &Racional) -> Racional {
    b.inverso()
        .map_or_else(|| Racional::natural(0), |i| a.vezes(&i))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Quartil {
    Primeiro = 1,
    Mediana = 2,
    Terceiro = 3,
}

/// A lista com o que toda medida usa já calculado.
pub(crate) struct Amostra {
    /// Na ordem de entrada.
    pub valores: Vec<f64>,
    /// Em ordem crescente.
    pub ordenados: Vec<f64>,
    /// n·d·(xᵢ − x̄), na ordem de `valores`, com d o denominador comum.
    pub desvios: Vec<ComSinal>,
    /// 1/(n·d): o que falta para um desvio voltar à escala dos dados.
    pub unidade: Racional,
    pub soma: Racional,
    pub media: Racional,
    /// Σ(xᵢ − x̄)².
    pub quadrados: Racional,
}

impl Amostra {
    pub fn nova(valores: &[f64]) -> Result<Self, Erro> {
        if valores.is_empty() {
            return recusa(
                "A lista está vazia: digite um valor e inclua",
                "The list is empty: type a value and add it",
            );
        }
        let n = valores.len() as u64;
        let lidos: Vec<Racional> = valores.iter().map(|v| Racional::do_digitado(*v)).collect();
        let mut comum = Inteiro::novo(1);
        for lido in &lidos {
            let d = lido.partes().1;
            if comum != *d && !d.e_um() {
                let falta = d.dividir(&comum.mdc(d)).map(|(q, _)| q);
                comum = comum.produto(&falta.unwrap_or_else(|| Inteiro::novo(1)));
            }
        }
        let inteiros: Vec<ComSinal> = lidos
            .iter()
            .map(|lido| {
                let (p, q) = lido.partes();
                let fator = if *q == comum {
                    Inteiro::novo(1)
                } else {
                    comum
                        .dividir(q)
                        .map_or_else(|| Inteiro::novo(1), |(f, _)| f)
                };
                ComSinal {
                    negativo: lido.negativo(),
                    modulo: p.produto(&fator),
                }
            })
            .collect();
        let total = soma(inteiros.iter().cloned());
        let menos_total = total.oposto();
        let vezes_n = Inteiro::novo(n);
        let desvios: Vec<ComSinal> = inteiros
            .iter()
            .map(|v| {
                let v = ComSinal {
                    negativo: v.negativo,
                    modulo: v.modulo.produto(&vezes_n),
                };
                v.mais(&menos_total)
            })
            .collect();
        let um = Racional::natural(1);
        let unidade = dividido(&um, &Racional::inteiro(comum.produto(&vezes_n)));
        let soma_exata = dividido(&total.racional(), &Racional::inteiro(comum));
        let quadrados = soma(desvios.iter().map(|d| d.vezes(d))).racional();
        let mut ordenados = valores.to_vec();
        ordenados.sort_by(f64::total_cmp);
        Ok(Self {
            valores: valores.to_vec(),
            ordenados,
            desvios,
            media: dividido(&soma_exata, &Racional::natural(n)),
            soma: soma_exata,
            quadrados: quadrados.vezes(&unidade).vezes(&unidade),
            unidade,
        })
    }

    pub fn n(&self) -> u64 {
        self.ordenados.len() as u64
    }

    pub fn extremos(&self) -> (f64, f64) {
        (self.ordenados[0], self.ordenados[self.ordenados.len() - 1])
    }

    pub fn varia(&self) -> bool {
        !self.quadrados.e_zero()
    }

    fn variancia_populacional(&self) -> Racional {
        dividido(&self.quadrados, &Racional::natural(self.n()))
    }

    /// A medida da tecla `id`. `None` se ela não existe ou não é um número só.
    pub fn medida(&self, id: &str) -> Option<Result<Medida, Erro>> {
        Some(match id {
            "m" => Ok(self.media()),
            "med" => Ok(self.quartil(Quartil::Mediana)),
            "s" => self.desvio(),
            "s2" => self.variancia(),
            "q1" => Ok(self.quartil(Quartil::Primeiro)),
            "q3" => Ok(self.quartil(Quartil::Terceiro)),
            "iq" => Ok(self.amplitude()),
            "cv" => self.variacao(),
            "ep" => self.erro_padrao(),
            "sp" => Ok(self.desvio_populacional()),
            "mg" => self.geometrica(),
            "mh" => self.harmonica(),
            "as" => self.assimetria(),
            "cu" => self.curtose(),
            _ => return None,
        })
    }

    pub fn total(&self) -> Medida {
        Medida::exata(&self.soma)
    }

    pub fn media(&self) -> Medida {
        Medida::exata(&self.media)
    }

    /// Posição (n − 1)·p, contada de 0, em quartos.
    pub fn posicao(&self, quartil: Quartil) -> u64 {
        (self.n() - 1) * quartil as u64
    }

    /// Interpolação linear na posição (n − 1)·p, o tipo 7 de R. Hyndman e Y. Fan,
    /// "Sample Quantiles in Statistical Packages", The American Statistician 50
    /// (1996).
    fn quartil_exato(&self, quartil: Quartil) -> Racional {
        let posicao = self.posicao(quartil);
        let i = (posicao / 4) as usize;
        let baixo = Racional::do_digitado(self.ordenados[i]);
        let resto = posicao % 4;
        if resto == 0 {
            return baixo;
        }
        let distancia = Racional::do_digitado(self.ordenados[i + 1]).menos(&baixo);
        let fracao = dividido(&Racional::natural(resto), &Racional::natural(4));
        baixo.mais(&distancia.vezes(&fracao))
    }

    pub fn quartil(&self, quartil: Quartil) -> Medida {
        Medida::exata(&self.quartil_exato(quartil))
    }

    fn amplitude_exata(&self) -> Racional {
        self.quartil_exato(Quartil::Terceiro)
            .menos(&self.quartil_exato(Quartil::Primeiro))
    }

    fn amplitude(&self) -> Medida {
        Medida::exata(&self.amplitude_exata())
    }

    /// Valores a mais de 1,5·AIQ dos quartis, em ordem crescente: J. Tukey,
    /// "Exploratory Data Analysis", seção 2D.
    pub fn atipicos(&self) -> Vec<f64> {
        let meio = dividido(&Racional::natural(3), &Racional::natural(2));
        let cerca = self.amplitude_exata().vezes(&meio);
        let baixo = self.quartil_exato(Quartil::Primeiro).menos(&cerca);
        let alto = self.quartil_exato(Quartil::Terceiro).mais(&cerca);
        let antes = |v: &&f64| Racional::do_digitado(**v).menos(&baixo).negativo();
        let depois = |v: &&f64| alto.menos(&Racional::do_digitado(**v)).negativo();
        let mut fora: Vec<f64> = self.ordenados.iter().take_while(antes).copied().collect();
        let acima = self.ordenados.iter().rev().take_while(depois).count();
        fora.extend(&self.ordenados[self.ordenados.len() - acima..]);
        fora
    }

    /// Os valores mais frequentes, em ordem crescente, e quantas vezes aparecem.
    pub fn modas(&self) -> (Vec<f64>, usize) {
        let iguais = || self.ordenados.chunk_by(|a, b| a == b);
        let vezes = iguais().map(<[f64]>::len).max().unwrap_or(0);
        let modas = iguais().filter(|g| g.len() == vezes).map(|g| g[0]);
        (modas.collect(), vezes)
    }

    /// n − 1, se houver pelo menos dois valores.
    pub fn graus(&self) -> Result<Racional, Erro> {
        if self.n() < 2 {
            return recusa(
                "O desvio amostral pede pelo menos dois valores: inclua mais um",
                "The sample standard deviation takes at least two values: add one more",
            );
        }
        Ok(Racional::natural(self.n() - 1))
    }

    fn variancia_exata(&self) -> Result<Racional, Erro> {
        Ok(dividido(&self.quadrados, &self.graus()?))
    }

    pub fn variancia(&self) -> Result<Medida, Erro> {
        Ok(Medida::exata(&self.variancia_exata()?))
    }

    pub fn desvio(&self) -> Result<Medida, Erro> {
        Ok(Medida::raiz(&self.variancia_exata()?, false))
    }

    pub fn desvio_populacional(&self) -> Medida {
        Medida::raiz(&self.variancia_populacional(), false)
    }

    fn erro_padrao(&self) -> Result<Medida, Erro> {
        let n = Racional::natural(self.n());
        let quadrado = dividido(&self.variancia_exata()?, &n);
        Ok(Medida::raiz(&quadrado, false))
    }

    /// s/|x̄|, em fração.
    fn variacao(&self) -> Result<Medida, Erro> {
        let variancia = self.variancia_exata()?;
        if self.media.e_zero() {
            return recusa(
                "O CV divide pela média, e a média é zero: use o desvio padrão",
                "The CV divides by the mean, and the mean is zero: use the standard deviation",
            );
        }
        let quadrado = dividido(&variancia, &self.media.vezes(&self.media));
        Ok(Medida::raiz(&quadrado, false))
    }

    fn so_positivos(&self, portugues: &str, ingles: &str) -> Result<(), Erro> {
        let menor = self.ordenados[0];
        if menor > 0.0 {
            return Ok(());
        }
        let menor = numero(menor, 15);
        Err(Erro(frase(
            format!("A {portugues} só vale para valores maiores que zero, e a lista tem {menor}"),
            format!("The {ingles} only takes values greater than zero, and the list has {menor}"),
        )))
    }

    /// (∏xᵢ)^(1/n). O produto é acumulado em dois `f64`, com o expoente de 2 à
    /// parte: não estoura, e a raiz n-ésima não amplia o erro.
    fn geometrica(&self) -> Result<Medida, Erro> {
        self.so_positivos("média geométrica", "geometric mean")?;
        let n = self.n() as i64;
        let mut produto = Duplo::um();
        let mut expoente = 0;
        let menos_dez_a_20 = Duplo::inverso(1e20);
        for x in &self.ordenados {
            // Perto do menor `f64` faltam bits: o decimal entra vezes 10²⁰.
            let (x, fator) = if *x < 1e-290 {
                (com_expoente(*x, 20), Some(menos_dez_a_20))
            } else {
                (*x, None)
            };
            for fator in [Some(Duplo::de(x)), fator].into_iter().flatten() {
                // O fator antes, para o produto não passar do maior `f64`.
                let (fator, e) = fator.normal();
                let (mantissa, mais) = produto.vezes(fator).normal();
                produto = mantissa;
                expoente += e + mais;
            }
        }
        // ∏xᵢ = y·2^(n·q), com y de 1 a 2ⁿ: cabe até n = 1000.
        let (q, r) = (expoente.div_euclid(n), expoente.rem_euclid(n));
        let y = produto.vezes(Duplo::de(2_f64.powi(r as i32)));
        let z = (y.alto.ln() / n as f64).exp();
        // Um passo de Newton em zⁿ = y tira o erro do logaritmo e da exponencial.
        let potencia = Duplo::de(z).elevado_a(n as u32);
        let falta = (y.alto - potencia.alto) + (y.baixo - potencia.baixo);
        let z = z + z * (falta / potencia.alto) / n as f64;
        let dois = Racional::inteiro(Inteiro::novo(2).potencia(q.unsigned_abs() as u32));
        let z = Racional::de_f64(z);
        Ok(Medida::exata(&if q < 0 {
            dividido(&z, &dois)
        } else {
            z.vezes(&dois)
        }))
    }

    /// n/Σ(1/xᵢ), com tudo dividido pelo menor valor: nenhuma razão passa de 1.
    /// A potência de dez dele fica de fora, porque o resultado pode não caber.
    fn harmonica(&self) -> Result<Medida, Erro> {
        self.so_positivos("média harmônica", "harmonic mean")?;
        let ordem = expoente_decimal(self.ordenados[0]);
        let escalado = |x: f64| com_expoente(x, -ordem);
        let menor = escalado(self.ordenados[0]);
        // Do menor termo para o maior, com a parte que cada soma arredonda à parte:
        // Knuth, vol. 2, seção 4.2.2, teorema B.
        let (mut soma, mut resto) = (0.0, 0.0);
        for x in self.ordenados.iter().rev() {
            let (s, e) = soma_exata(soma, menor / escalado(*x));
            soma = s;
            resto += e;
        }
        let media = menor / ((soma + resto) / self.n() as f64);
        let dez = Racional::de_digitos(false, "1", ordem);
        Ok(Medida::exata(&Racional::do_digitado(media).vezes(&dez)))
    }

    /// Σ(1/xᵢ), tirado da média harmônica, para mostrar no passo a passo.
    pub fn soma_dos_inversos(&self, harmonica: &Medida) -> Medida {
        let n = Racional::natural(self.n());
        Medida::exata(&dividido(&n, &harmonica.racional()))
    }

    fn precisa_variar(&self) -> Result<(), Erro> {
        if self.varia() {
            return Ok(());
        }
        recusa(
            "Todos os valores são iguais: assimetria e curtose dividem pelo desvio, que é zero",
            "All values are equal: skewness and kurtosis divide by the standard deviation, which is zero",
        )
    }

    fn soma_das_potencias(&self, quarta: bool) -> Racional {
        let termo = |d: &ComSinal| {
            let quadrado = d.vezes(d);
            quadrado.vezes(if quarta { &quadrado } else { d })
        };
        soma(self.desvios.iter().map(termo)).racional()
    }

    /// Σ(xᵢ − x̄)³/n ou Σ(xᵢ − x̄)⁴/n.
    pub fn momento(&self, quarto: bool) -> Racional {
        let potencia = self.unidade.potencia(if quarto { 4 } else { 3 });
        let soma = self.soma_das_potencias(quarto).vezes(&potencia);
        dividido(&soma, &Racional::natural(self.n()))
    }

    /// σ elevado a 3 ou a 4.
    pub fn potencia_do_desvio(&self, quarta: bool) -> Medida {
        let variancia = self.variancia_populacional();
        if quarta {
            Medida::exata(&variancia.potencia(2))
        } else {
            Medida::raiz(&variancia.potencia(3), false)
        }
    }

    /// g₁ = m₃/m₂^(3/2), com momentos populacionais: D. Joanes e C. Gill,
    /// "Comparing measures of sample skewness and kurtosis", The Statistician 47
    /// (1998). O quadrado é racional, e a raiz fica para o fim.
    fn assimetria(&self) -> Result<Medida, Erro> {
        self.precisa_variar()?;
        let terceiro = self.momento(false);
        let quadrado = dividido(
            &terceiro.vezes(&terceiro),
            &self.variancia_populacional().potencia(3),
        );
        Ok(Medida::raiz(&quadrado, terceiro.negativo()))
    }

    /// m₄/m₂², que é 3 na normal.
    fn curtose_bruta(&self) -> Racional {
        dividido(
            &self.momento(true),
            &self.variancia_populacional().potencia(2),
        )
    }

    /// A curtose antes de tirar 3, para o passo a passo.
    pub fn curtose_com_3(&self) -> Medida {
        Medida::exata(&self.curtose_bruta())
    }

    /// g₂ = m₄/m₂² − 3, na mesma fonte de g₁.
    fn curtose(&self) -> Result<Medida, Erro> {
        self.precisa_variar()?;
        let excesso = self.curtose_bruta().menos(&Racional::natural(3));
        Ok(Medida::exata(&excesso))
    }

    /// Classes de mesma largura, em número dado por Sturges, ⌈log₂ n⌉ + 1: H.
    /// Sturges, "The Choice of a Class Interval", JASA 21 (1926). Cada classe
    /// inclui o seu começo, e a última também o fim. `None` se a largura não cabe
    /// em `f64`.
    pub fn histograma(&self) -> Option<(f64, f64, Vec<u32>)> {
        let (menor, maior) = self.extremos();
        let classes = (u64::BITS - (self.n() - 1).leading_zeros()) as usize + 1;
        let k = classes as f64;
        let largura = maior / k - menor / k;
        if menor + largura == menor || maior - largura == maior {
            // Valores iguais, ou tão próximos que o desenho não separa as classes.
            let largura = (maior.abs() * 1e-6).max(1.0).max(4.0 * (maior - menor));
            let de = [menor - largura / 2.0, menor, maior - largura];
            let de = de
                .into_iter()
                .find(|de| de.is_finite() && (de + largura).is_finite())?;
            return Some((de, largura, vec![self.ordenados.len() as u32]));
        }
        if !(maior - menor).is_finite() || !(menor + largura * k).is_finite() {
            return None;
        }
        let zero = || Inteiro::novo(0);
        let extremo = |valor: f64| {
            let i = self.valores.iter().position(|v| *v == valor);
            i.map_or_else(ComSinal::zero, |i| self.desvios[i].clone())
        };
        // Em inteiros: 0,6 ÷ 0,2 em `f64` dá 2,9999999999999996.
        let base = extremo(menor).oposto();
        let faixa = extremo(maior).mais(&base).modulo;
        let vezes_k = Inteiro::novo(classes as u64);
        let mut contagens = vec![0; classes];
        for desvio in &self.desvios {
            let distancia = desvio.mais(&base).modulo.produto(&vezes_k);
            let classe = distancia.dividir(&faixa).map_or_else(zero, |(q, _)| q);
            let classe = classe.para_u64().unwrap_or(0) as usize;
            contagens[classe.min(classes - 1)] += 1;
        }
        Some((menor, largura, contagens))
    }
}
