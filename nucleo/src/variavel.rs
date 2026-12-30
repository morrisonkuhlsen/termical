//! Variável aleatória discreta dada por uma tabela de x e P(x).
//!
//! As contas são em fração exata dos decimais digitados, como em
//! [`crate::eventos`]: a variância é E(X²) − E(X)², e em `f64` essa subtração
//! perderia os algarismos quando a média é muito maior que o desvio.

use crate::distribuicoes::casas;
use crate::expressao::racional::Racional;
use crate::formato::{Decimal, numero};
use crate::idioma::frase;
use crate::modo::Erro;

pub(crate) struct Tabela {
    /// (x, P(x)), com x crescente, sem repetição e sem P(x) = 0. Soma 1.
    pub linhas: Vec<(Racional, Racional)>,
    /// Os x que vieram em mais de uma linha.
    pub repetidos: Vec<(Racional, Racional)>,
}

/// Uma linha da tabela: P(x) é uma probabilidade.
pub(crate) fn confere(x: f64, p: f64) -> Result<(), Erro> {
    if (0.0..=1.0).contains(&p) {
        return Ok(());
    }
    let (x, p) = (numero(x, 15), numero(p, 15));
    Err(Erro(frase(
        format!("P(x) vai de 0 a 1, e a de x = {x} é {p}"),
        format!("P(x) goes from 0 to 1, and for x = {x} it is {p}"),
    )))
}

impl Tabela {
    pub fn nova(pares: &[(f64, f64)]) -> Result<Self, Erro> {
        if pares.is_empty() {
            return Err(Erro(
                frase(
                    "A tabela está vazia: preencha x e P(x) e inclua",
                    "The table is empty: fill in x and P(x) and add them",
                )
                .to_owned(),
            ));
        }
        let um = Racional::natural(1);
        let mut soma = Racional::natural(0);
        for &(x, p) in pares {
            confere(x, p)?;
            soma = soma.mais(&Racional::do_digitado(p));
        }
        let falta = um.menos(&soma);
        let modulo = if falta.negativo() {
            falta.oposto()
        } else {
            falta.clone()
        };
        // Com mais de 12 casas o valor veio de uma conta, pela memória, e chega
        // arredondado: três vezes 1/3 não soma 1. Dividir pela soma desfaz isso.
        let de_conta = pares.iter().any(|(_, p)| casas(*p) > 12);
        let folga = Racional::de_digitos(false, "1", -12);
        if !falta.e_zero() && !(de_conta && modulo.menos(&folga).negativo()) {
            return Err(nao_soma_um(&soma, &modulo, falta.negativo()));
        }
        let escala = soma.inverso().unwrap_or(um);

        let mut em_ordem = pares.to_vec();
        em_ordem.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut linhas: Vec<(Racional, Racional)> = Vec::new();
        let mut repetidos = Vec::new();
        for iguais in em_ordem.chunk_by(|a, b| a.0 == b.0) {
            let p = iguais.iter().fold(Racional::natural(0), |s, (_, p)| {
                s.mais(&Racional::do_digitado(*p))
            });
            let linha = (Racional::do_digitado(iguais[0].0), p.vezes(&escala));
            if iguais.len() > 1 {
                repetidos.push(linha.clone());
            }
            if !linha.1.e_zero() {
                linhas.push(linha);
            }
        }
        Ok(Self { linhas, repetidos })
    }

    fn soma(&self, termo: impl Fn(&Racional) -> Racional) -> Racional {
        let zero = Racional::natural(0);
        self.linhas
            .iter()
            .fold(zero, |s, (x, p)| s.mais(&termo(x).vezes(p)))
    }

    /// E(X).
    pub fn media(&self) -> Racional {
        self.soma(Clone::clone)
    }

    /// E(X²).
    pub fn segundo_momento(&self) -> Racional {
        self.soma(|x| x.vezes(x))
    }

    /// Var(X) = E(X²) − E(X)².
    pub fn variancia(&self) -> Racional {
        let media = self.media();
        self.segundo_momento().menos(&media.vezes(&media))
    }

    pub fn desvio(&self) -> f64 {
        raiz(&self.variancia())
    }

    /// H(X) = −Σ P(x) · log₂ P(x), em bits (T. Cover e J. Thomas, "Elements of
    /// Information Theory", 2ª ed., seção 2.1).
    pub fn entropia(&self) -> f64 {
        let parcelas = self.linhas.iter().map(|(_, p)| {
            let ln = if p.vezes(&Racional::natural(2)).para_f64().0 > 1.0 {
                // Perto de 1 o logaritmo sai de 1 − p, que é exato.
                (-Racional::natural(1).menos(p).para_f64().0).ln_1p()
            } else {
                p.para_f64().0.ln()
            };
            -p.para_f64().0 * ln
        });
        // Somar zero tira o sinal de −0.
        parcelas.sum::<f64>() / std::f64::consts::LN_2 + 0.0
    }
}

fn nao_soma_um(soma: &Racional, diferenca: &Racional, sobra: bool) -> Erro {
    let escreve = |v: &Racional| v.decimal(15).0.escrever(15);
    let (soma, diferenca) = (escreve(soma), escreve(diferenca));
    Erro(if sobra {
        frase(
            format!("As P(x) somam {soma}: sobra {diferenca} para dar 1"),
            format!("The P(x) add up to {soma}: {diferenca} over 1"),
        )
    } else {
        frase(
            format!("As P(x) somam {soma}: falta {diferenca} para dar 1"),
            format!("The P(x) add up to {soma}: {diferenca} short of 1"),
        )
    })
}

/// Raiz de um valor que pode não caber num `f64`, como 1e400: a raiz cabe.
fn raiz(valor: &Racional) -> f64 {
    raiz_decimal(valor).valor()
}

/// Raiz com o erro de um `f64`, mas sem o limite de tamanho dele. `valor` não é
/// negativo.
pub(crate) fn raiz_decimal(valor: &Racional) -> Decimal {
    let (decimal, _) = valor.decimal(17);
    // Expoente par, para sair inteiro da raiz.
    let par = decimal.expoente.div_euclid(2);
    let resto = decimal.expoente.rem_euclid(2);
    let mantissa = Racional::de_digitos(
        false,
        &decimal.digitos,
        resto - decimal.digitos.len() as i32 + 1,
    );
    // Em decimal, a potência de dez entra sem outro arredondamento.
    let raiz = Racional::do_digitado(mantissa.para_f64().0.sqrt());
    let mut decimal = raiz.decimal(17).0;
    if !decimal.digitos.is_empty() {
        decimal.expoente += par;
    }
    decimal
}
