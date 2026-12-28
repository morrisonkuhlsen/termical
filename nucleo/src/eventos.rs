//! Contas com eventos: união, condicional, Bayes e parentes.
//!
//! As probabilidades digitadas são decimais, então as contas saem em fração
//! exata. Em `f64`, 0,3 · 0,3 não é igual a 0,09, e a pergunta "são
//! independentes?" teria a resposta errada.

use crate::distribuicoes::{casas, diferenca};
use crate::expressao::racional::Racional;
use crate::formato::numero;
use crate::idioma::frase;
use crate::modo::Erro;

/// Maior n de [`pelo_menos_um`].
const MAIOR_N: f64 = 1e9;

/// Erro relativo aceito quando alguma entrada veio de uma conta, pela memória:
/// P(A) = 1/3 e P(A∩B) = 1/9 chegam arredondados e só quase batem.
fn folga() -> Racional {
    Racional::de_digitos(false, "1", -12)
}

/// Com mais de 12 casas o número não foi digitado: o campo não deixa.
fn de_conta(valores: &[f64]) -> bool {
    valores.iter().any(|v| casas(*v) > 12)
}

fn maior(a: &Racional, b: &Racional) -> bool {
    b.menos(a).negativo()
}

/// `a`, se não passa de `teto`. Vindo de uma conta, pode passar por um fio, e aí
/// vale o próprio teto.
fn ate(a: &Racional, teto: &Racional, de_conta: bool) -> Option<Racional> {
    if !maior(a, teto) {
        return Some(a.clone());
    }
    let sobra = a.menos(teto);
    (de_conta && !maior(&sobra, &teto.vezes(&folga()))).then(|| teto.clone())
}

fn um() -> Racional {
    Racional::natural(1)
}

/// O decimal que a pessoa digitou, se for uma probabilidade.
fn probabilidade(campo: &str, valor: f64) -> Result<Racional, Erro> {
    if (0.0..=1.0).contains(&valor) {
        return Ok(Racional::do_digitado(valor));
    }
    Err(Erro(frase(
        format!("O campo “{campo}” pede uma probabilidade, de 0 a 1, como 0,4"),
        format!("The field “{campo}” takes a probability, from 0 to 1, like 0.4"),
    )))
}

/// P(A∩B) dentro de um evento de probabilidade `teto`.
fn dentro(ab: f64, evento: &str, teto: f64) -> Result<Racional, Erro> {
    let (r, limite) = (probabilidade("P(A∩B)", ab)?, probabilidade(evento, teto)?);
    ate(&r, &limite, de_conta(&[ab, teto])).ok_or_else(|| {
        let limite = numero(teto, 15);
        Erro(frase(
            format!("P(A∩B) não pode passar de {evento}, que é {limite}"),
            format!("P(A∩B) cannot be greater than {evento}, which is {limite}"),
        ))
    })
}

pub(crate) struct Uniao {
    pub valor: Racional,
    pub nenhum: Racional,
    pub exatamente_um: Racional,
}

/// P(A∪B) = P(A) + P(B) − P(A∩B).
pub(crate) fn uniao(a: f64, b: f64, ab: f64) -> Result<Uniao, Erro> {
    let (pa, pb) = (probabilidade("P(A)", a)?, probabilidade("P(B)", b)?);
    let menor = if a <= b { ("P(A)", a) } else { ("P(B)", b) };
    let pab = dentro(ab, menor.0, menor.1)?;
    let soma = pa.mais(&pb);
    let valor = ate(&soma.menos(&pab), &um(), de_conta(&[a, b, ab])).ok_or_else(|| {
        let minimo = soma.menos(&um()).decimal(15).0.escrever(15);
        Erro(frase(
            format!("A união passaria de 1: com esses P(A) e P(B), P(A∩B) é pelo menos {minimo}"),
            format!(
                "The union would exceed 1: with this P(A) and P(B), P(A∩B) is at least {minimo}"
            ),
        ))
    })?;
    Ok(Uniao {
        nenhum: um().menos(&valor),
        exatamente_um: valor.menos(&pab),
        valor,
    })
}

/// P(A|B) = P(A∩B) / P(B).
pub(crate) fn condicional(ab: f64, b: f64) -> Result<Racional, Erro> {
    let pb = probabilidade("P(B)", b)?;
    let Some(inverso) = pb.inverso() else {
        return Err(Erro(
            frase(
                "P(B) precisa ser maior que 0: não há condicional a algo impossível",
                "P(B) must be greater than 0: nothing is conditional on the impossible",
            )
            .to_owned(),
        ));
    };
    Ok(dentro(ab, "P(B)", b)?.vezes(&inverso))
}

/// P(A∩B) = P(A|B) · P(B).
pub(crate) fn intersecao(a_dado_b: f64, b: f64) -> Result<Racional, Erro> {
    Ok(probabilidade("P(A|B)", a_dado_b)?.vezes(&probabilidade("P(B)", b)?))
}

pub(crate) struct Total {
    /// P(A) · P(B|A), a parte de B que vem de A.
    pub por_a: Racional,
    pub total: Racional,
}

/// P(B) = P(A) · P(B|A) + P(Aᶜ) · P(B|Aᶜ).
pub(crate) fn total(a: f64, b_dado_a: f64, b_dado_nao_a: f64) -> Result<Total, Erro> {
    let pa = probabilidade("P(A)", a)?;
    let por_a = pa.vezes(&probabilidade("P(B|A)", b_dado_a)?);
    let resto = um().menos(&pa);
    let por_nao_a = resto.vezes(&probabilidade("P(B|Aᶜ)", b_dado_nao_a)?);
    Ok(Total {
        total: por_a.mais(&por_nao_a),
        por_a,
    })
}

/// P(A|B) pela regra de Bayes, com a mesma entrada de [`total`].
pub(crate) fn bayes(a: f64, b_dado_a: f64, b_dado_nao_a: f64) -> Result<(Racional, Total), Erro> {
    let t = total(a, b_dado_a, b_dado_nao_a)?;
    let Some(inverso) = t.total.inverso() else {
        return Err(Erro(
            frase(
                "P(B) dá 0 com esses valores: B nunca acontece, e não há P(A|B)",
                "P(B) is 0 with these values: B never happens, so there is no P(A|B)",
            )
            .to_owned(),
        ));
    };
    Ok((t.por_a.vezes(&inverso), t))
}

/// P(Aᶜ) = 1 − P(A).
pub(crate) fn complementar(a: f64) -> Result<Racional, Erro> {
    Ok(um().menos(&probabilidade("P(A)", a)?))
}

/// P(A−B) = P(A) − P(A∩B).
pub(crate) fn sem_b(a: f64, ab: f64) -> Result<Racional, Erro> {
    let pa = probabilidade("P(A)", a)?;
    Ok(pa.menos(&dentro(ab, "P(A)", a)?))
}

pub(crate) struct Independencia {
    pub sim: bool,
    /// P(A) · P(B).
    pub produto: Racional,
}

/// A e B são independentes quando P(A∩B) = P(A) · P(B).
pub(crate) fn independencia(a: f64, b: f64, ab: f64) -> Result<Independencia, Erro> {
    // Os três valores precisam ser possíveis juntos.
    uniao(a, b, ab)?;
    let produto = probabilidade("P(A)", a)?.vezes(&probabilidade("P(B)", b)?);
    let pab = probabilidade("P(A∩B)", ab)?;
    let conta = de_conta(&[a, b, ab]);
    let sim = ate(&pab, &produto, conta).is_some() && ate(&produto, &pab, conta).is_some();
    Ok(Independencia { sim, produto })
}

pub(crate) struct PeloMenosUm {
    pub valor: f64,
    pub nenhum: f64,
}

/// P(pelo menos um em n) = 1 − (1 − p)ⁿ, com tentativas independentes.
///
/// Por logaritmo e `exp_m1`: com p = 1e−12, 1 − p já perde quatro algarismos em
/// `f64` (N. Higham, "Accuracy and Stability of Numerical Algorithms", 2002,
/// seção 1.14).
pub(crate) fn pelo_menos_um(p: f64, n: f64) -> Result<PeloMenosUm, Erro> {
    probabilidade("p", p)?;
    if n.fract() != 0.0 || !(1.0..=MAIOR_N).contains(&n) {
        return Err(Erro(
            frase(
                "O campo “n” pede um inteiro de 1 a 1000000000",
                "The field “n” takes an integer from 1 to 1000000000",
            )
            .to_owned(),
        ));
    }
    // Perto de 1 quem importa é 1 − p, com os decimais digitados.
    let ln_falha = if p > 0.5 {
        diferenca(1.0, p).ln()
    } else {
        (-p).ln_1p()
    };
    let expoente = n * ln_falha;
    Ok(PeloMenosUm {
        // Somar zero tira o sinal de −0.
        valor: -expoente.exp_m1() + 0.0,
        nenhum: expoente.exp(),
    })
}

pub(crate) struct Chance {
    pub valor: Racional,
    /// `None` com P(A) = 0, em que o logaritmo não existe.
    pub logaritmo: Option<f64>,
}

/// Chance (odds) = P(A) / (1 − P(A)).
pub(crate) fn chance(a: f64) -> Result<Chance, Erro> {
    let pa = probabilidade("P(A)", a)?;
    let falha = um().menos(&pa);
    let Some(inverso) = falha.inverso() else {
        return Err(Erro(
            frase(
                "P(A) precisa ser menor que 1: o certo não tem chance contra",
                "P(A) must be less than 1: a certain event has no odds against it",
            )
            .to_owned(),
        ));
    };
    let valor = pa.vezes(&inverso);
    let aproximada = valor.para_f64().0;
    let logaritmo = if pa.e_zero() {
        None
    } else if (0.5..=2.0).contains(&aproximada) {
        // Perto de 1 o logaritmo some no arredondamento: sai de valor − 1.
        Some(valor.menos(&um()).para_f64().0.ln_1p())
    } else {
        Some(aproximada.ln())
    };
    Ok(Chance { valor, logaritmo })
}
