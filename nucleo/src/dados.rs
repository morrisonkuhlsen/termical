//! Medidas de uma lista de números.
//!
//! As contas são em inteiros: os valores vão ao mesmo denominador, e cada desvio
//! da média, multiplicado por n, é exato. Assim 1000000,1 e 1000000,2 não perdem
//! nada, e só a raiz, o logaritmo e a exponencial arredondam.

use crate::distribuicoes::casas;
use crate::expressao::racional::Racional;
use crate::formato::{Decimal, algarismos_certos, ler_numero, numero, numero_com_erro};
use crate::idioma::frase;
use crate::inteiro::Inteiro;
use crate::modo::Erro;
use crate::variavel::raiz_decimal;

/// Abaixo disto um `f64` já perde algarismos.
const MENOR_EXATO: f64 = 1e-307;
/// Algarismos guardados de um valor exato: os do passo a passo mais os que uma
/// subtração pode comer.
const GUARDADOS: usize = 52;
/// Uma planilha guarda 15 algarismos. Um valor com tantos e mais de 12 casas, ou
/// com 17, veio de uma conta, e o 15º já pode estar arredondado.
const DE_CONTA: usize = 15;
const DE_CONTA_CERTO: usize = 17;
const CASAS_DE_CONTA: i32 = 12;
/// Com o arredondamento da entrada acima desta fração do desvio padrão, não se
/// sabe se os valores variam.
const SO_RUIDO: f64 = 0.5;

pub(crate) fn recusa<T>(portugues: &str, ingles: &str) -> Result<T, Erro> {
    Err(Erro(frase(portugues, ingles).to_owned()))
}

// ------------------------------------------------------------------ leitura

/// Erro que o valor já trazia. Zero no que foi digitado; meia unidade do 15º
/// algarismo no que veio de outra conta, como 0,30000000000000004.
pub(crate) fn erro_de_entrada(valor: f64) -> f64 {
    if valor.fract() == 0.0 && valor.abs() < 9_007_199_254_740_992.0 {
        return 0.0;
    }
    let texto = format!("{:e}", valor.abs());
    let (mantissa, expoente) = texto.split_once('e').unwrap_or((&texto, "0"));
    let algarismos = mantissa.bytes().filter(u8::is_ascii_digit).count();
    let longo = algarismos >= DE_CONTA && casas(valor) > CASAS_DE_CONTA;
    if !longo && algarismos < DE_CONTA_CERTO {
        return 0.0;
    }
    let expoente: i32 = expoente.parse().unwrap_or(0);
    format!("5e{}", expoente - DE_CONTA as i32)
        .parse()
        .unwrap_or(0.0)
}

// ---------------------------------------------------------------- resultado

/// Resultado com o erro absoluto que herdou da entrada.
#[derive(Debug, Clone)]
pub(crate) struct Medida {
    decimal: Decimal,
    aproximado: f64,
    erro: f64,
}

impl Medida {
    pub fn exata(valor: &Racional, erro: f64) -> Self {
        Self {
            decimal: valor.decimal(GUARDADOS).0,
            aproximado: valor.para_f64().0,
            erro,
        }
    }

    /// √`quadrado`, com o sinal pedido.
    pub fn raiz(quadrado: &Racional, negativa: bool, erro: f64) -> Self {
        let mut decimal = raiz_decimal(quadrado);
        decimal.negativo = negativa && !decimal.digitos.is_empty();
        Self {
            aproximado: decimal.valor(),
            decimal,
            erro,
        }
    }

    pub fn de_f64(valor: f64, erro: f64) -> Self {
        Self {
            decimal: Decimal::de_f64(valor, 17),
            aproximado: valor,
            erro,
        }
    }

    /// O `f64` mais próximo; infinito quando não cabe.
    pub fn aproximado(&self) -> f64 {
        self.aproximado
    }

    pub fn erro(&self) -> f64 {
        self.erro
    }

    pub fn negativa(&self) -> bool {
        self.decimal.negativo
    }

    fn cabe(&self) -> bool {
        (MENOR_EXATO..=f64::MAX).contains(&self.aproximado.abs())
    }

    fn tem_erro(&self) -> bool {
        self.erro > 0.0 && self.erro.is_finite() && self.cabe()
    }

    /// Só os algarismos que o erro garante.
    pub fn texto(&self, algarismos: usize) -> String {
        if self.tem_erro() {
            numero_com_erro(self.aproximado, self.erro, algarismos.min(17))
        } else {
            self.decimal.arredondado(algarismos).escrever(algarismos)
        }
    }

    /// O que vai para a memória: com erro, o que o visor garante. `None` quando
    /// não cabe em `f64` com todos os algarismos.
    pub fn valor(&self) -> Option<f64> {
        if self.decimal.digitos.is_empty() {
            return Some(0.0);
        }
        if self.tem_erro() && algarismos_certos(self.aproximado, self.erro).is_none_or(|c| c < 15) {
            return ler_numero("", &self.texto(15)).ok();
        }
        self.cabe().then_some(self.aproximado)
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
    /// Maior erro que um dos valores já trazia.
    pub erro: f64,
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
            erro: valores
                .iter()
                .fold(0.0, |maior, v| erro_de_entrada(*v).max(maior)),
        })
    }

    pub fn n(&self) -> u64 {
        self.ordenados.len() as u64
    }

    pub fn extremos(&self) -> (f64, f64) {
        (self.ordenados[0], self.ordenados[self.ordenados.len() - 1])
    }

    /// Erro da entrada em unidades do desvio padrão populacional.
    pub fn ruido(&self) -> f64 {
        if self.erro == 0.0 {
            return 0.0;
        }
        self.erro / raiz_decimal(&self.variancia_populacional()).valor()
    }

    /// Os valores são diferentes, e não só pelo arredondamento.
    pub fn varia(&self) -> bool {
        !self.quadrados.e_zero() && self.ruido() < SO_RUIDO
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
        Medida::exata(&self.soma, self.erro * self.n() as f64)
    }

    pub fn media(&self) -> Medida {
        Medida::exata(&self.media, self.erro)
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
        Medida::exata(&self.quartil_exato(quartil), self.erro)
    }

    fn amplitude_exata(&self) -> Racional {
        self.quartil_exato(Quartil::Terceiro)
            .menos(&self.quartil_exato(Quartil::Primeiro))
    }

    fn amplitude(&self) -> Medida {
        Medida::exata(&self.amplitude_exata(), 2.0 * self.erro)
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

    /// Mudar cada valor em até `erro` muda ‖x − x̄‖ em até √n·`erro`: tirar a
    /// média é uma projeção, que não aumenta distâncias.
    fn erro_do_desvio(&self) -> f64 {
        let n = self.n() as f64;
        self.erro * (n / (n - 1.0)).sqrt()
    }

    pub fn variancia(&self) -> Result<Medida, Erro> {
        let valor = self.variancia_exata()?;
        let (s, erro) = (raiz_decimal(&valor).valor(), self.erro_do_desvio());
        Ok(Medida::exata(&valor, erro * (2.0 * s + erro)))
    }

    pub fn desvio(&self) -> Result<Medida, Erro> {
        let variancia = self.variancia_exata()?;
        Ok(Medida::raiz(&variancia, false, self.erro_do_desvio()))
    }

    pub fn desvio_populacional(&self) -> Medida {
        Medida::raiz(&self.variancia_populacional(), false, self.erro)
    }

    fn erro_padrao(&self) -> Result<Medida, Erro> {
        let n = Racional::natural(self.n());
        let quadrado = dividido(&self.variancia_exata()?, &n);
        let erro = self.erro_do_desvio() / (self.n() as f64).sqrt();
        Ok(Medida::raiz(&quadrado, false, erro))
    }

    /// s/|x̄|, em fração.
    fn variacao(&self) -> Result<Medida, Erro> {
        let variancia = self.variancia_exata()?;
        let media = self.media.para_f64().0.abs();
        if self.media.e_zero() || media <= self.erro {
            return recusa(
                "O CV divide pela média, e a média é zero: use o desvio padrão",
                "The CV divides by the mean, and the mean is zero: use the standard deviation",
            );
        }
        let quadrado = dividido(&variancia, &self.media.vezes(&self.media));
        let cv = raiz_decimal(&quadrado).valor();
        let erro = self.erro_do_desvio() / media + cv * self.erro / media;
        Ok(Medida::raiz(&quadrado, false, erro))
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

    /// Média dos logaritmos, para mostrar no passo a passo.
    pub fn media_dos_logaritmos(&self) -> f64 {
        self.ordenados.iter().map(|x| x.ln()).sum::<f64>() / self.n() as f64
    }

    /// x̄·exp(média de ln(xᵢ/x̄)). Tirar x̄ antes do logaritmo deixa `ln_1p`
    /// cuidar dos valores próximos e evita estouro na exponencial.
    fn geometrica(&self) -> Result<Medida, Erro> {
        self.so_positivos("média geométrica", "geometric mean")?;
        let media = self.media.para_f64().0;
        let escala = dividido(&self.unidade, &self.media);
        let soma: f64 = self
            .desvios
            .iter()
            .zip(&self.valores)
            .map(|(desvio, x)| {
                let r = desvio.clone().racional().vezes(&escala).para_f64().0;
                if r < -0.5 {
                    x.ln() - media.ln()
                } else {
                    r.ln_1p()
                }
            })
            .sum();
        Ok(Medida::de_f64(media * (soma / self.n() as f64).exp(), 0.0))
    }

    /// n/Σ(1/xᵢ), com tudo dividido pelo menor valor: nenhuma razão passa de 1.
    fn harmonica(&self) -> Result<Medida, Erro> {
        self.so_positivos("média harmônica", "harmonic mean")?;
        let menor = self.ordenados[0];
        let soma: f64 = self.ordenados.iter().rev().map(|x| menor / x).sum();
        Ok(Medida::de_f64(menor / (soma / self.n() as f64), 0.0))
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
            Medida::exata(&variancia.potencia(2), 0.0)
        } else {
            Medida::raiz(&variancia.potencia(3), false, 0.0)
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
        let g1 = quadrado.para_f64().0;
        let k = self.curtose_bruta().para_f64().0;
        // ∂g₁/∂xᵢ = 3(z² − 1 − g₁z)/(nσ); a norma do parêntese é √(n(K − 1 − g₁²)).
        let ruido = self.ruido();
        let erro = 3.0 * ruido * ((k - 1.0 - g1).max(0.0).sqrt() + ruido);
        Ok(Medida::raiz(&quadrado, terceiro.negativo(), erro))
    }

    fn curtose_bruta(&self) -> Racional {
        dividido(
            &self.momento(true),
            &self.variancia_populacional().potencia(2),
        )
    }

    /// g₂ = m₄/m₂² − 3, na mesma fonte de g₁.
    fn curtose(&self) -> Result<Medida, Erro> {
        self.precisa_variar()?;
        let bruta = self.curtose_bruta();
        let k = bruta.para_f64().0;
        // ∂g₂/∂xᵢ = 4(z³ − g₁ − Kz)/(nσ), com |g₁| e a média de |z|³ até √K.
        let erro = 4.0 * self.ruido() * (k + 2.0 * k.sqrt());
        Ok(Medida::exata(&bruta.menos(&Racional::natural(3)), erro))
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
