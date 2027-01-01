//! As 15 distribuições: densidade, caudas, quantil, média e desvio.
//!
//! Cada cauda sai de uma conta própria; só se faz `1 − cauda` com a cauda menor
//! que 1/2, quando a subtração não perde nada. As densidades seguem C. Loader,
//! *Fast and Accurate Computation of Binomial Probabilities* (2000), que evita
//! exp de uma diferença de ln Γ grandes.
//!
//! Limites dos parâmetros, em [`Distribuicao::nova`]:
//! - formas e graus de liberdade (ν, α, β da beta): de 0,1 a 1.000.000;
//! - escalas (σ, taxas, λ da Weibull): de 1e−100 a 1e100;
//! - o que se subtrai de x (μ, mín., máx.): até 1e100 em módulo, e a largura
//!   (σ ou máx. − mín.) não menor que 1e−10 vezes isso, senão x − μ não teria
//!   algarismos;
//! - k da Weibull: de 0,1 a 1000; log-normal: μ até 50 em módulo, σ de 0,001 a 5;
//! - n da binomial, λ da Poisson e N da hipergeométrica: até 1.000.000;
//! - binomial negativa: r até 1000 e p a partir de 0,001; geométrica: p a
//!   partir de 0,000001.
//!
//! Casos certos valem: p = 0 ou 1 na binomial e p = 1 na geométrica e na binomial
//! negativa concentram tudo num ponto. Com p = 0 a geométrica nunca acaba, e é
//! recusada.

use std::f64::consts::TAU;

use crate::especiais::{
    beta_i, desvio_poisson, gama_p, gama_q, ln_gama, phi, phi_superior, resto_stirling,
};
use crate::formato::numero;
use crate::idioma::frase;
use crate::modo::Erro;

/// Abaixo de e^−746 não há nem subnormal.
const EXPOENTE_NULO: f64 = 746.0;
/// Uma diferença que sobra menor que esta fração do que se subtraiu já perdeu
/// mais de um algarismo: a faixa passa a ser somada ou integrada.
const FAIXA_ESTREITA: f64 = 0.05;
/// Menor probabilidade aceita no quantil.
const MENOR_P: f64 = 1e-300;
/// Tolerância relativa do quantil. O passo de Newton que a atinge já erra o
/// quadrado disso, fora o arredondamento da própria cauda.
const TOLERANCIA: f64 = 1e-12;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Distribuicao {
    Normal {
        mu: f64,
        sigma: f64,
    },
    T {
        nu: f64,
    },
    QuiQuadrado {
        nu: f64,
    },
    F {
        nu1: f64,
        nu2: f64,
    },
    Uniforme {
        min: f64,
        max: f64,
    },
    Exponencial {
        taxa: f64,
    },
    Gama {
        forma: f64,
        taxa: f64,
    },
    Beta {
        a: f64,
        b: f64,
    },
    /// μ e σ são do logaritmo.
    LogNormal {
        mu: f64,
        sigma: f64,
    },
    Weibull {
        forma: f64,
        escala: f64,
    },
    /// `q` = 1 − p, guardado para não perder algarismos com p perto de 1.
    Binomial {
        n: f64,
        p: f64,
        q: f64,
    },
    Poisson {
        taxa: f64,
    },
    /// Tentativas até o 1º sucesso.
    Geometrica {
        p: f64,
        q: f64,
    },
    /// Tentativas até o r-ésimo sucesso.
    BinomialNegativa {
        r: f64,
        p: f64,
        q: f64,
    },
    Hipergeometrica {
        total: f64,
        sucessos: f64,
        amostra: f64,
    },
}
use Distribuicao as D;

/// P(X ≤ x) e P(X > x).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Caudas {
    pub ate: f64,
    pub acima: f64,
}

/// Uma probabilidade e a do evento contrário, cada uma com os seus algarismos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chance {
    pub p: f64,
    pub complemento: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Evento {
    /// X ≤ a
    Ate(f64),
    /// X < a
    Menor(f64),
    /// X ≥ a
    AoMenos(f64),
    /// X > a
    Maior(f64),
    /// a ≤ X ≤ b
    Entre(f64, f64),
}

/// Média ou desvio, que podem não ser um número.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Momento {
    Valor(f64),
    /// A integral cresce sem limite.
    Infinito,
    NaoExiste,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Momentos {
    pub media: Momento,
    pub desvio: Momento,
    pub variancia: Momento,
}

// ---------------------------------------------------------------- mensagens

fn sem_precisao() -> Erro {
    Erro(
        frase(
            "Não deu para calcular com precisão: use valores menos extremos",
            "Could not compute this accurately: use less extreme values",
        )
        .to_owned(),
    )
}

/// `sujeito` já vem com artigo: "A taxa λ".
pub(crate) fn na_faixa(sujeito: [&str; 2], valor: f64, menor: f64, maior: f64) -> Result<(), Erro> {
    if (menor..=maior).contains(&valor) {
        return Ok(());
    }
    let nome = frase(sujeito[0], sujeito[1]);
    Err(Erro(if valor <= 0.0 && menor > 0.0 {
        frase(
            format!("{nome} precisa ser maior que zero"),
            format!("{nome} must be greater than zero"),
        )
    } else {
        let (menor, maior) = (numero(menor, 10), numero(maior, 10));
        frase(
            format!("{nome} precisa estar entre {menor} e {maior}"),
            format!("{nome} must be between {menor} and {maior}"),
        )
    }))
}

pub(crate) fn inteiro(sujeito: [&str; 2], valor: f64, menor: f64, maior: f64) -> Result<(), Erro> {
    if valor.fract() == 0.0 && (menor..=maior).contains(&valor) {
        return Ok(());
    }
    let nome = frase(sujeito[0], sujeito[1]);
    let (menor, maior) = (numero(menor, 10), numero(maior, 10));
    Err(Erro(frase(
        format!("{nome} precisa ser um inteiro de {menor} a {maior}"),
        format!("{nome} must be an integer from {menor} to {maior}"),
    )))
}

/// A largura (σ ou máx. − mín.) precisa aparecer ao lado de um número deste tamanho.
fn largura_visivel(largura: f64, tamanho: f64, sujeito: [&str; 2]) -> Result<(), Erro> {
    if largura >= 1e-10 * tamanho {
        return Ok(());
    }
    let nome = frase(sujeito[0], sujeito[1]);
    let menor = numero(1e-10 * tamanho, 15);
    Err(Erro(frase(
        format!("{nome} precisa ser pelo menos {menor} com valores desse tamanho"),
        format!("{nome} must be at least {menor} for values of this size"),
    )))
}

// ------------------------------------------------------------ aritmética

/// Casas decimais da escrita mais curta que volta ao mesmo `f64`. Negativa quando
/// o número acaba antes da unidade: −2 em 1300.
pub(crate) fn casas(valor: f64) -> i32 {
    let texto = format!("{valor:e}");
    let (mantissa, expoente) = texto.split_once('e').unwrap_or((&texto, "0"));
    let digitos = mantissa.bytes().filter(u8::is_ascii_digit).count() as i32;
    digitos - 1 - expoente.parse().unwrap_or(0)
}

/// a − b como se faz no papel, com os decimais que a pessoa digitou.
///
/// 1,000000001 − 1 em `f64` dá 1,00000008e−9: a subtração é exata, mas 1,000000001
/// já entrou arredondado. O resultado certo tem no máximo as casas do operando
/// com mais casas, e arredondar ali o recupera.
#[must_use]
pub fn diferenca(a: f64, b: f64) -> f64 {
    let bruta = a - b;
    if bruta == 0.0 || !bruta.is_finite() {
        return bruta;
    }
    let casas = casas(a).max(casas(b));
    let texto = if let Ok(casas) = usize::try_from(casas) {
        format!("{bruta:.casas$}")
    } else {
        // Antes da unidade só a forma com expoente sabe arredondar.
        let expoente = bruta.abs().log10().floor() as i32;
        let algarismos = usize::try_from(expoente + casas).unwrap_or(0);
        format!("{bruta:.algarismos$e}")
    };
    texto.parse().unwrap_or(bruta)
}

/// ln p, com q = 1 − p já conhecido.
fn ln_par(p: f64, q: f64) -> f64 {
    if p <= 0.5 { p.ln() } else { (-q).ln_1p() }
}

/// `desvio_poisson(x, a·b)` com o arredondamento de a·b devolvido:
/// a derivada em m é 1 − x/m.
fn desvio_do_produto(x: f64, a: f64, b: f64) -> f64 {
    let m = a * b;
    let sobra = a.mul_add(b, -m);
    let desvio = desvio_poisson(x, m);
    if desvio > EXPOENTE_NULO {
        // exp(−desvio) já é zero, e (m − x)/m pode estourar.
        return desvio;
    }
    desvio + (m - x) / m * sobra
}

/// e^−m·mˣ/Γ(x+1), com m = a·b e x real. Loader (2000), equação 4.
fn poisson_bruta(x: f64, a: f64, b: f64) -> f64 {
    let m = a * b;
    if x == 0.0 {
        (-m).exp()
    } else if m < 1e-290 {
        // Aqui e^−m = 1, e m pode nem caber em `f64`.
        (x * (a.ln() + b.ln()) - ln_gama(x + 1.0)).exp()
    } else {
        (-resto_stirling(x) - desvio_do_produto(x, a, b)).exp() / (TAU * x).sqrt()
    }
}

/// Γ(x+y+1)/(Γ(x+1)Γ(y+1))·pˣ·qʸ, com x e y reais. Loader (2000), equação 5.
/// Recebe y, e não x + y: na beta um pode ser 0,4 e o outro 270 mil, e a
/// diferença perderia algarismos.
fn binomial_bruta(x: f64, y: f64, p: f64, q: f64) -> f64 {
    let n = x + y;
    if x == 0.0 {
        return (n * ln_par(q, p)).exp();
    }
    if y == 0.0 {
        return (n * ln_par(p, q)).exp();
    }
    let expoente = resto_stirling(n)
        - resto_stirling(x)
        - resto_stirling(y)
        - desvio_do_produto(x, n, p)
        - desvio_do_produto(y, n, q);
    expoente.exp() * (n / (TAU * x) / y).sqrt()
}

/// Densidade da normal padrão, com o erro de z² devolvido ao expoente.
fn densidade_normal(z: f64) -> f64 {
    if z.abs() > 40.0 {
        return 0.0;
    }
    let quadrado = z * z;
    let sobra = z.mul_add(z, -quadrado);
    (-quadrado / 2.0).exp() * (-sobra / 2.0).exp() / TAU.sqrt()
}

/// (ln x − μ)/σ. Com σ pequeno, o arredondamento de ln x pesaria: perto de e^μ
/// o logaritmo da razão erra menos.
pub(crate) fn z_do_log(mu: f64, sigma: f64, x: f64) -> f64 {
    let direto = x.ln() - mu;
    let log = if direto.abs() < 1.0 {
        (x / mu.exp()).ln()
    } else {
        direto
    };
    log / sigma
}

/// r/(1+r) e 1/(1+r) para r = a/b, sem cancelar nem estourar.
fn partes(a: f64, b: f64) -> (f64, f64) {
    if a <= b {
        let r = a / b;
        (r / (1.0 + r), 1.0 / (1.0 + r))
    } else {
        let r = b / a;
        (1.0 / (1.0 + r), r / (1.0 + r))
    }
}

// ------------------------------------------------- gama e beta incompletas

fn valida(cauda: f64) -> Result<f64, Erro> {
    if cauda.is_nan() {
        Err(sem_precisao())
    } else {
        Ok(cauda.clamp(0.0, 1.0))
    }
}

/// As duas caudas, a menor calculada direto. `primeira` diz qual tentar antes.
fn caudas_de(baixo_antes: bool, cauda: impl Fn(bool) -> Result<f64, Erro>) -> Result<Caudas, Erro> {
    let primeira = cauda(baixo_antes)?;
    let segunda = if primeira <= 0.5 {
        1.0 - primeira
    } else {
        cauda(!baixo_antes)?
    };
    Ok(if baixo_antes {
        Caudas {
            ate: primeira,
            acima: segunda,
        }
    } else {
        Caudas {
            ate: segunda,
            acima: primeira,
        }
    })
}

/// P(a, x) ou Q(a, x).
fn cauda_gama(a: f64, x: f64, baixo: bool) -> Result<f64, Erro> {
    if x <= 0.0 || x == f64::INFINITY {
        return Ok(if (x <= 0.0) == baixo { 0.0 } else { 1.0 });
    }
    // Limite de Chernoff: a cauda do lado de fora da média é no máximo
    // exp(−desvio). Assim nenhum x absurdo chega à série ou à fração.
    if x > a * 1e-290 && desvio_poisson(a, x) > EXPOENTE_NULO {
        return Ok(if (x < a) == baixo { 0.0 } else { 1.0 });
    }
    valida(if baixo { gama_p(a, x) } else { gama_q(a, x) })
}

/// P(a, x·taxa) e a outra. O produto pode ser pequeno demais para um `f64` e a
/// probabilidade não: aí vale o primeiro termo da série, DLMF 8.7.1.
fn gama(a: f64, x: f64, taxa: f64) -> Result<Caudas, Erro> {
    let m = x * taxa;
    if x > 0.0 && m < 1e-290 {
        let ate = valida((a * (x.ln() + taxa.ln()) - ln_gama(a + 1.0)).exp())?;
        return Ok(Caudas {
            ate,
            acima: 1.0 - ate,
        });
    }
    caudas_de(m < a, |baixo| cauda_gama(a, m, baixo))
}

/// I_x(a, b) ou 1 − I_x(a, b), com y = 1 − x.
fn cauda_beta(a: f64, b: f64, x: f64, y: f64, baixo: bool) -> Result<f64, Erro> {
    if x <= 0.0 || y <= 0.0 {
        return Ok(if (x <= 0.0) == baixo { 0.0 } else { 1.0 });
    }
    // Chernoff de novo, para a razão de duas gamas.
    let n = a + b;
    if x > 1e-290
        && y > 1e-290
        && desvio_poisson(a, n * x) + desvio_poisson(b, n * y) > EXPOENTE_NULO
    {
        return Ok(if (n * x < a) == baixo { 0.0 } else { 1.0 });
    }
    valida(if baixo {
        beta_i(a, b, x, y)
    } else {
        beta_i(b, a, y, x)
    })
}

fn beta(a: f64, b: f64, x: f64, y: f64) -> Result<Caudas, Erro> {
    // O centro da lei simétrica (DLMF 8.17.4). Pela fração, cada cauda erraria no
    // 16º algarismo para o mesmo lado, e a soma passaria de 1.
    if a == b && x == y {
        return Ok(Caudas {
            ate: 0.5,
            acima: 0.5,
        });
    }
    caudas_de((a + b) * x < a, |baixo| cauda_beta(a, b, x, y, baixo))
}

// ------------------------------------------------------------------ quantis

/// As duas probabilidades que definem um quantil: `ate` + `acima` = 1.
#[derive(Debug, Clone, Copy)]
struct Alvo {
    ate: f64,
    acima: f64,
}

impl Alvo {
    fn baixo(&self) -> bool {
        self.ate <= self.acima
    }

    fn menor(&self) -> f64 {
        self.ate.min(self.acima)
    }
}

/// Resolve cauda(x) = `alvo` em (`lo`, `hi`), 0 < lo. `f` devolve a cauda e a
/// densidade; `cresce` diz se a cauda sobe com x.
///
/// Newton sobre o logaritmo da cauda, que é quase reta em ln x na cauda de baixo
/// e quase reta em x na de cima. Quando o passo sai do intervalo que já cerca a
/// raiz, ou não melhora, o intervalo é dividido ao meio: a raiz nunca escapa.
fn raiz(
    alvo: f64,
    cresce: bool,
    (mut lo, mut hi): (f64, f64),
    inicio: f64,
    tolerancia: f64,
    f: impl Fn(f64) -> Result<(f64, f64), Erro>,
) -> Result<f64, Erro> {
    let meio = |lo: f64, hi: f64| {
        if hi > 4.0 * lo {
            lo.sqrt() * hi.sqrt()
        } else {
            f64::midpoint(lo, hi)
        }
    };
    let mut x = if inicio > lo && inicio < hi {
        inicio
    } else {
        meio(lo, hi)
    };
    let mut anterior = f64::INFINITY;
    for _ in 0..400 {
        let (cauda, densidade) = f(x)?;
        let relativo = (cauda - alvo) / alvo;
        let falta = if relativo.abs() < 0.5 {
            relativo.ln_1p()
        } else {
            cauda.ln() - alvo.ln()
        };
        if falta.abs() <= 4.0 * f64::EPSILON {
            return Ok(x);
        }
        if (falta > 0.0) == cresce {
            hi = x;
        } else {
            lo = x;
        }
        let passo = falta * cauda / densidade;
        let mut novo = if cresce {
            x * (-passo / x).exp()
        } else {
            x + passo
        };
        // Antes de olhar o intervalo: já na raiz, o arredondamento da cauda pode
        // pôr o último passo um ulp fora dele.
        if (novo - x).abs() <= tolerancia * x {
            return Ok(novo);
        }
        // A negação também pega NaN, de cauda ou densidade nula.
        let dentro = novo > lo && novo < hi;
        if !dentro || falta.abs() > 0.5 * anterior {
            novo = meio(lo, hi);
            anterior = f64::INFINITY;
        } else {
            anterior = falta.abs();
        }
        // Sem Newton para refinar, a divisão ao meio vai até o fim.
        if hi - lo <= tolerancia * 1e-3 * lo {
            return Ok(novo);
        }
        x = novo;
    }
    Err(sem_precisao())
}

/// z com P(Z > z) = q, para q até 1/2, com erro de até 4,5e−4. Só dá a partida.
/// Abramowitz e Stegun, 26.2.23.
fn z_aproximado(q: f64) -> f64 {
    let t = (-2.0 * q.ln()).sqrt();
    let cima = (0.010_328 * t + 0.802_853) * t + 2.515_517;
    let baixo = ((0.001_308 * t + 0.189_269) * t + 1.432_788) * t + 1.0;
    t - cima / baixo
}

/// z do alvo, com sinal, aproximado.
fn z_de_partida(alvo: Alvo) -> f64 {
    let z = z_aproximado(alvo.menor());
    if alvo.baixo() { -z } else { z }
}

fn quantil_normal(alvo: Alvo, tolerancia: f64) -> Result<f64, Erro> {
    let q = alvo.menor();
    // No meio quem manda é a distância até 1/2, P(0 < Z ≤ z) = P(1/2, z²/2)/2
    // (DLMF 7.11.1); pela cauda, z perto de zero sairia sem algarismos.
    let miolo = diferenca(0.5, q);
    let z = if miolo <= 0.0 {
        0.0
    } else if miolo < 0.1 {
        let dobro = Alvo {
            ate: 2.0 * miolo,
            acima: 2.0 * q,
        };
        (2.0 * quantil_gama(0.5, dobro, tolerancia)?).sqrt()
    } else {
        raiz(q, false, (0.1, 39.0), z_aproximado(q), tolerancia, |z| {
            Ok((phi_superior(z), densidade_normal(z)))
        })?
    };
    Ok(if alvo.baixo() { -z } else { z })
}

/// x com P(a, x) = alvo.
fn quantil_gama(a: f64, alvo: Alvo, tolerancia: f64) -> Result<f64, Erro> {
    let baixo = alvo.baixo();
    // Partida: Wilson–Hilferty (Abramowitz e Stegun, 26.4.17) ou, com x pequeno,
    // o primeiro termo da série, DLMF 8.7.1.
    let z = z_de_partida(alvo);
    let cubo = 1.0 - 1.0 / (9.0 * a) + z / (3.0 * a.sqrt());
    let inicio = if a > 1.0 && cubo > 0.2 {
        a * cubo.powi(3)
    } else if baixo || a > 1.0 {
        ((alvo.ate.ln() + ln_gama(a + 1.0)) / a).exp()
    } else {
        (-alvo.acima.ln()).max(0.1)
    };
    raiz(
        alvo.menor(),
        baixo,
        (f64::MIN_POSITIVE, f64::MAX),
        inicio,
        tolerancia,
        |x| Ok((cauda_gama(a, x, baixo)?, densidade_gama(a, x, 1.0))),
    )
}

/// x e 1 − x com I_x(a, b) = alvo. Procura o menor dos dois, e por isso o par sai
/// com todos os algarismos.
fn quantil_beta(a: f64, b: f64, alvo: Alvo, tolerancia: f64) -> Result<(f64, f64), Erro> {
    let metade = beta(a, b, 0.5, 0.5)?;
    let x_menor = if alvo.baixo() {
        alvo.ate <= metade.ate
    } else {
        alvo.acima >= metade.acima
    };
    if !x_menor {
        let trocado = Alvo {
            ate: alvo.acima,
            acima: alvo.ate,
        };
        let y = quantil_beta_ate_meio(b, a, trocado, tolerancia)?;
        return Ok((1.0 - y, y));
    }
    let x = quantil_beta_ate_meio(a, b, alvo, tolerancia)?;
    Ok((x, 1.0 - x))
}

fn quantil_beta_ate_meio(a: f64, b: f64, alvo: Alvo, tolerancia: f64) -> Result<f64, Erro> {
    let baixo = alvo.baixo();
    let media = a / (a + b);
    let desvio = (media * (b / (a + b)) / (a + b + 1.0)).sqrt();
    let normal = media + z_de_partida(alvo) * desvio;
    let inicio = if a > 2.0 && normal > 0.2 * media {
        normal
    } else {
        ln_primeiro_termo(a, b, alvo.ate).exp().min(0.4)
    };
    // Um pouco acima de 1/2, para a raiz em 1/2 ficar dentro.
    raiz(
        alvo.menor(),
        baixo,
        (f64::MIN_POSITIVE, 0.500_001),
        inicio,
        tolerancia,
        |x| {
            Ok((
                cauda_beta(a, b, x, 1.0 - x, baixo)?,
                densidade_beta(a, b, x, 1.0 - x),
            ))
        },
    )
}

/// ln x no primeiro termo da série xᵃ/(a·B(a,b)) = p, DLMF 8.17.7. O erro
/// relativo de x é da ordem de b·x.
fn ln_primeiro_termo(a: f64, b: f64, p: f64) -> f64 {
    let ln_beta = ln_gama(a) + ln_gama(b) - ln_gama(a + b);
    (p.ln() + a.ln() + ln_beta) / a
}

fn quantil_t(nu: f64, alvo: Alvo, tolerancia: f64) -> Result<f64, Erro> {
    let q = alvo.menor();
    let miolo = diferenca(0.5, q);
    if miolo <= 0.0 {
        return Ok(0.0);
    }
    // T²/(ν+T²) tem distribuição Beta(1/2, ν/2); y é ν/(ν+T²).
    let ln_y = ln_primeiro_termo(nu / 2.0, 0.5, 2.0 * q);
    let modulo = if ln_y < -40.0 {
        // y pode não caber em `f64`, mas a raiz dele cabe.
        nu.sqrt() * (-ln_y / 2.0).exp()
    } else {
        let dobro = Alvo {
            ate: 2.0 * miolo,
            acima: 2.0 * q,
        };
        let (x, y) = quantil_beta(0.5, nu / 2.0, dobro, tolerancia)?;
        nu.sqrt() * (x.sqrt() / y.sqrt())
    };
    Ok(if alvo.baixo() { -modulo } else { modulo })
}

// ---------------------------------------------------------------- densidades

/// Densidade da gama. Loader (2000), pela Poisson.
fn densidade_gama(forma: f64, x: f64, taxa: f64) -> f64 {
    if x < 0.0 || x == f64::INFINITY {
        0.0
    } else if x == 0.0 {
        no_zero(forma, taxa)
    } else if forma < 1.0 {
        poisson_bruta(forma, x, taxa) / x * forma
    } else {
        poisson_bruta(forma - 1.0, x, taxa) * taxa
    }
}

/// Densidade em x = 0 de quem se comporta como x^(forma−1) ali.
fn no_zero(forma: f64, com_forma_1: f64) -> f64 {
    if forma < 1.0 {
        f64::INFINITY
    } else if forma == 1.0 {
        com_forma_1
    } else {
        0.0
    }
}

/// Densidade da beta, com y = 1 − x. Loader (2000), pela binomial.
fn densidade_beta(a: f64, b: f64, x: f64, y: f64) -> f64 {
    if x < 0.0 || y < 0.0 {
        return 0.0;
    }
    if x == 0.0 {
        return no_zero(a, b);
    }
    if y == 0.0 {
        return no_zero(b, a);
    }
    let n = a + b;
    match (a < 1.0, b < 1.0) {
        (true, true) => binomial_bruta(a, b, x, y) / x * a / y * (b / n),
        (true, false) => binomial_bruta(a, b - 1.0, x, y) / x * a,
        (false, true) => binomial_bruta(a - 1.0, b, x, y) / y * b,
        (false, false) => (n - 1.0) * binomial_bruta(a - 1.0, b - 1.0, x, y),
    }
}

/// Densidade da t vezes √(1 + x²/ν), na forma de Loader usada pelo R (`dt`).
fn nucleo_t(nu: f64, x: f64) -> f64 {
    let r = x.abs() / nu.sqrt();
    // ln √(1 + r²), sem elevar ao quadrado o que estouraria.
    let l = if r > 1e8 {
        r.ln()
    } else {
        (r * r).ln_1p() / 2.0
    };
    let (meio, depois) = (nu / 2.0, (nu + 1.0) / 2.0);
    let constante = resto_stirling(depois) - resto_stirling(meio) - desvio_poisson(meio, depois);
    (constante - nu * l).exp() / TAU.sqrt()
}

fn densidade_t(nu: f64, x: f64) -> f64 {
    nucleo_t(nu, x) / 1_f64.hypot(x / nu.sqrt())
}

fn densidade_f(nu1: f64, nu2: f64, x: f64) -> f64 {
    if x < 0.0 {
        return 0.0;
    }
    if x == 0.0 {
        return no_zero(nu1 / 2.0, 1.0);
    }
    let (p, q) = partes(x * (nu1 / nu2), 1.0);
    // dp/dx = p·q/x.
    let beta = densidade_beta(nu1 / 2.0, nu2 / 2.0, p, q);
    // A ordem evita que um fator estoure ou suma antes de o outro compensar.
    if x < 1.0 {
        beta * (p / x) * q
    } else {
        beta * q / x * p
    }
}

/// (x/λ)ᵏ, com o arredondamento da divisão devolvido.
fn potencia_weibull(forma: f64, escala: f64, x: f64) -> f64 {
    let r = x / escala;
    if !(1e-290..1e290).contains(&r) {
        return (forma * (x.ln() - escala.ln())).exp();
    }
    let sobra = (-r).mul_add(escala, x) / x;
    r.powf(forma) * (forma * sobra).exp()
}

// ----------------------------------------------------------- a distribuição

impl Distribuicao {
    /// `id` e ordem dos parâmetros: tabela do `docs/ESPEC.md`.
    ///
    /// # Errors
    /// Id desconhecido, quantidade errada de parâmetros ou parâmetro fora do
    /// limite, com a regra violada na mensagem.
    pub fn nova(id: &str, parametros: &[f64]) -> Result<Self, Erro> {
        const GRAUS: (f64, f64) = (0.1, 1e6);
        const ESCALA: (f64, f64) = (1e-100, 1e100);
        let graus = |nome, v| na_faixa(nome, v, GRAUS.0, GRAUS.1);
        let escala = |nome, v| na_faixa(nome, v, ESCALA.0, ESCALA.1);
        let lugar = |nome, v| na_faixa(nome, v, -1e100, 1e100);
        let taxa_lambda = ["A taxa λ", "The rate λ"];
        let prob = ["A probabilidade p", "The probability p"];
        Ok(match (id, parametros) {
            ("N", &[mu, sigma]) => {
                lugar(["A média μ", "The mean μ"], mu)?;
                let desvio = ["O desvio σ", "The standard deviation σ"];
                escala(desvio, sigma)?;
                largura_visivel(sigma, mu.abs(), desvio)?;
                D::Normal { mu, sigma }
            }
            ("t", &[nu]) => {
                graus(["O número de graus ν", "The degrees of freedom ν"], nu)?;
                D::T { nu }
            }
            ("Q", &[nu]) => {
                graus(["O número de graus ν", "The degrees of freedom ν"], nu)?;
                D::QuiQuadrado { nu }
            }
            ("F", &[nu1, nu2]) => {
                graus(["O número de graus ν₁", "The degrees of freedom ν₁"], nu1)?;
                graus(["O número de graus ν₂", "The degrees of freedom ν₂"], nu2)?;
                D::F { nu1, nu2 }
            }
            ("U", &[min, max]) => {
                lugar(["O mínimo", "The minimum"], min)?;
                lugar(["O máximo", "The maximum"], max)?;
                if max <= min {
                    return Err(Erro(
                        frase(
                            "O máximo precisa ser maior que o mínimo",
                            "The maximum must be greater than the minimum",
                        )
                        .to_owned(),
                    ));
                }
                let largura = diferenca(max, min);
                let nome = [
                    "A distância do mínimo ao máximo",
                    "The range from minimum to maximum",
                ];
                na_faixa(nome, largura, ESCALA.0, f64::MAX)?;
                largura_visivel(largura, min.abs().max(max.abs()), nome)?;
                D::Uniforme { min, max }
            }
            ("E", &[taxa]) => {
                escala(taxa_lambda, taxa)?;
                D::Exponencial { taxa }
            }
            ("G", &[forma, taxa]) => {
                graus(["A forma α", "The shape α"], forma)?;
                escala(["A taxa β", "The rate β"], taxa)?;
                D::Gama { forma, taxa }
            }
            ("B", &[a, b]) => {
                graus(["O parâmetro α", "The parameter α"], a)?;
                graus(["O parâmetro β", "The parameter β"], b)?;
                D::Beta { a, b }
            }
            ("L", &[mu, sigma]) => {
                na_faixa(["O μ do logaritmo", "The log mean μ"], mu, -50.0, 50.0)?;
                na_faixa(["O σ do logaritmo", "The log sd σ"], sigma, 0.001, 5.0)?;
                D::LogNormal { mu, sigma }
            }
            ("W", &[forma, lambda]) => {
                na_faixa(["A forma k", "The shape k"], forma, 0.1, 1000.0)?;
                escala(["A escala λ", "The scale λ"], lambda)?;
                D::Weibull {
                    forma,
                    escala: lambda,
                }
            }
            ("Bin", &[n, p]) => {
                inteiro(
                    ["O número de tentativas n", "The number of trials n"],
                    n,
                    1.0,
                    1e6,
                )?;
                na_faixa(prob, p, 0.0, 1.0)?;
                D::Binomial {
                    n,
                    p,
                    q: diferenca(1.0, p),
                }
            }
            ("P", &[taxa]) => {
                na_faixa(taxa_lambda, taxa, 1e-100, 1e6)?;
                D::Poisson { taxa }
            }
            ("Geo", &[p]) => {
                na_faixa(prob, p, 1e-6, 1.0)?;
                D::Geometrica {
                    p,
                    q: diferenca(1.0, p),
                }
            }
            ("BN", &[r, p]) => {
                inteiro(
                    ["O número de sucessos r", "The number of successes r"],
                    r,
                    1.0,
                    1000.0,
                )?;
                na_faixa(prob, p, 1e-3, 1.0)?;
                D::BinomialNegativa {
                    r,
                    p,
                    q: diferenca(1.0, p),
                }
            }
            ("H", &[total, sucessos, amostra]) => {
                inteiro(["O total N", "The total N"], total, 1.0, 1e6)?;
                let nomes = ["O número de sucessos K", "The number of successes K"];
                inteiro(nomes, sucessos, 0.0, total)?;
                inteiro(["A amostra n", "The sample n"], amostra, 1.0, total)?;
                D::Hipergeometrica {
                    total,
                    sucessos,
                    amostra,
                }
            }
            _ => {
                return Err(Erro(
                    frase(
                        "Escolha uma das distribuições do teclado",
                        "Choose one of the distributions",
                    )
                    .to_owned(),
                ));
            }
        })
    }

    #[must_use]
    pub fn discreta(&self) -> bool {
        matches!(
            self,
            D::Binomial { .. }
                | D::Poisson { .. }
                | D::Geometrica { .. }
                | D::BinomialNegativa { .. }
                | D::Hipergeometrica { .. }
        )
    }

    /// Menor e maior valor possíveis; podem ser infinitos.
    #[must_use]
    pub fn suporte(&self) -> (f64, f64) {
        const INF: f64 = f64::INFINITY;
        match *self {
            D::Normal { .. } | D::T { .. } => (-INF, INF),
            D::Uniforme { min, max } => (min, max),
            D::Beta { .. } => (0.0, 1.0),
            D::Binomial { n, p, q } => (
                if q == 0.0 { n } else { 0.0 },
                if p == 0.0 { 0.0 } else { n },
            ),
            D::Geometrica { q, .. } => (1.0, if q == 0.0 { 1.0 } else { INF }),
            D::BinomialNegativa { r, q, .. } => (r, if q == 0.0 { r } else { INF }),
            D::Hipergeometrica {
                total,
                sucessos,
                amostra,
            } => ((amostra + sucessos - total).max(0.0), sucessos.min(amostra)),
            _ => (0.0, INF),
        }
    }

    /// O que se conhece de x com mais algarismos que o próprio x: a distância até
    /// μ na normal e até 1 na beta.
    fn par(&self, x: f64) -> f64 {
        match *self {
            D::Normal { mu, .. } => diferenca(x, mu),
            D::Beta { .. } => diferenca(1.0, x),
            _ => x,
        }
    }

    /// Densidade, ou P(X = x) nas discretas. É infinita em x = 0 quando a forma
    /// é menor que 1, e na outra ponta da beta com β < 1.
    #[must_use]
    pub fn densidade(&self, x: f64) -> f64 {
        self.densidade_em(x, self.par(x))
    }

    fn densidade_em(&self, x: f64, par: f64) -> f64 {
        let (min, max) = self.suporte();
        if x < min || x > max || (self.discreta() && x.fract() != 0.0) {
            return 0.0;
        }
        if self.discreta() && min == max {
            return 1.0;
        }
        match *self {
            D::Normal { sigma, .. } => densidade_normal(par / sigma) / sigma,
            D::T { nu } => densidade_t(nu, x),
            D::QuiQuadrado { nu } => densidade_gama(nu / 2.0, x, 0.5),
            D::F { nu1, nu2 } => densidade_f(nu1, nu2, x),
            D::Uniforme { min, max } => diferenca(max, min).recip(),
            D::Exponencial { taxa } => taxa * (-taxa * x).exp(),
            D::Gama { forma, taxa } => densidade_gama(forma, x, taxa),
            D::Beta { a, b } => densidade_beta(a, b, x, par),
            D::LogNormal { mu, sigma } if x > 0.0 => {
                densidade_normal(z_do_log(mu, sigma, x)) / sigma / x
            }
            D::LogNormal { .. } => 0.0,
            D::Weibull { forma, escala } if x > 0.0 => {
                let h = potencia_weibull(forma, escala, x);
                if h > EXPOENTE_NULO {
                    0.0
                } else {
                    forma * (h / x) * (-h).exp()
                }
            }
            D::Weibull { forma, escala } => no_zero(forma, escala.recip()),
            D::Binomial { n, p, q } => binomial_bruta(x, n - x, p, q),
            D::Poisson { taxa } => poisson_bruta(x, taxa, 1.0),
            D::Geometrica { p, q } => p * ((x - 1.0) * ln_par(q, p)).exp(),
            // C(k−1; r−1) = (r/k)·C(k; r).
            D::BinomialNegativa { r, p, q } => r / x * binomial_bruta(r, x - r, p, q),
            // Três binomiais com o mesmo p = n/N, que se cancela. Loader (2000), seção 5.
            D::Hipergeometrica {
                total,
                sucessos,
                amostra,
            } => {
                let (p, q) = (amostra / total, (total - amostra) / total);
                binomial_bruta(x, sucessos - x, p, q)
                    / binomial_bruta(amostra, total - amostra, p, q)
                    * binomial_bruta(amostra - x, total - sucessos - (amostra - x), p, q)
            }
        }
    }

    /// P(X ≤ x) e P(X > x). Nas discretas, x não inteiro vale o inteiro de baixo.
    ///
    /// # Errors
    /// Quando a gama ou a beta incompleta não converge.
    pub fn caudas(&self, x: f64) -> Result<Caudas, Erro> {
        let x = if self.discreta() { x.floor() } else { x };
        let (min, max) = self.suporte();
        let fora_embaixo = if self.discreta() { x < min } else { x <= min };
        if fora_embaixo {
            return Ok(Caudas {
                ate: 0.0,
                acima: 1.0,
            });
        }
        if x >= max {
            return Ok(Caudas {
                ate: 1.0,
                acima: 0.0,
            });
        }
        let normal = |z: f64| Caudas {
            ate: phi(z),
            acima: phi_superior(z),
        };
        // Taxa de falha acumulada h: P(X > x) = e^−h.
        let falha = |h: f64| Caudas {
            ate: -(-h).exp_m1(),
            acima: (-h).exp(),
        };
        match *self {
            D::Normal { sigma, .. } => Ok(normal(self.par(x) / sigma)),
            D::T { nu } => caudas_t(nu, x),
            D::QuiQuadrado { nu } => gama(nu / 2.0, x, 0.5),
            D::F { nu1, nu2 } => {
                let (p, q) = if x > 1.0 {
                    partes(nu1 / nu2, x.recip())
                } else {
                    partes(x * (nu1 / nu2), 1.0)
                };
                beta(nu1 / 2.0, nu2 / 2.0, p, q)
            }
            D::Uniforme { min, max } => {
                let largura = diferenca(max, min);
                Ok(Caudas {
                    ate: diferenca(x, min) / largura,
                    acima: diferenca(max, x) / largura,
                })
            }
            D::Exponencial { taxa } => Ok(falha(taxa * x)),
            D::Gama { forma, taxa } => gama(forma, x, taxa),
            D::Beta { a, b } => beta(a, b, x, self.par(x)),
            D::LogNormal { mu, sigma } => Ok(normal(z_do_log(mu, sigma, x))),
            D::Weibull { forma, escala } => Ok(falha(potencia_weibull(forma, escala, x))),
            // DLMF 8.17.5, e a gama incompleta de DLMF 8.4.10 na Poisson.
            D::Binomial { n, p, q } => {
                let c = beta(x + 1.0, n - x, p, q)?;
                Ok(Caudas {
                    ate: c.acima,
                    acima: c.ate,
                })
            }
            D::Poisson { taxa } => {
                let c = gama(x + 1.0, taxa, 1.0)?;
                Ok(Caudas {
                    ate: c.acima,
                    acima: c.ate,
                })
            }
            D::Geometrica { p, q } => Ok(falha(-x * ln_par(q, p))),
            // X ≤ k quer dizer pelo menos r sucessos em k tentativas.
            D::BinomialNegativa { r, p, q } => beta(r, x - r + 1.0, p, q),
            D::Hipergeometrica { .. } => {
                // Antes da moda a cauda de baixo é a menor; depois, a de cima.
                if x < self.moda() {
                    let ate = self.soma(x, false, min)?.min(1.0);
                    Ok(Caudas {
                        ate,
                        acima: 1.0 - ate,
                    })
                } else {
                    let acima = self.soma(x + 1.0, true, max)?.min(1.0);
                    Ok(Caudas {
                        ate: 1.0 - acima,
                        acima,
                    })
                }
            }
        }
    }

    /// As caudas da χ² e da F em x = e^`ln_x`, para um x que não cabe em `f64`. A
    /// cauda pode caber: com 1 grau, P(χ² ≤ 1e−400) é perto de 1e−200.
    ///
    /// Tão longe, a menor cauda é o primeiro termo da série (DLMF 8.7.1 e 8.17.7).
    /// Ele é calculado num ponto que cabe e levado até x pela potência.
    pub(crate) fn caudas_do_log(&self, ln_x: f64) -> Result<Caudas, Erro> {
        const PONTO: f64 = 1e-200;
        let termo = |no_ponto: f64, potencia: f64, ln_y: f64| {
            valida(no_ponto * (potencia * (ln_y - PONTO.ln())).exp())
        };
        match *self {
            D::QuiQuadrado { nu } if ln_x < PONTO.ln() => {
                let a = nu / 2.0;
                let ate = termo(
                    poisson_bruta(a, PONTO, 1.0),
                    a,
                    ln_x - std::f64::consts::LN_2,
                )?;
                Ok(Caudas {
                    ate,
                    acima: 1.0 - ate,
                })
            }
            D::F { nu1, nu2 } if ln_x.abs() > -PONTO.ln() => {
                // 1/F tem os graus trocados: a cauda de cima vira a de baixo.
                let baixo = ln_x < 0.0;
                let (nu1, nu2) = if baixo { (nu1, nu2) } else { (nu2, nu1) };
                let (a, b) = (nu1 / 2.0, nu2 / 2.0);
                let no_ponto = binomial_bruta(a, b, PONTO, 1.0) * (b / (a + b));
                let menor = termo(no_ponto, a, (nu1 / nu2).ln() - ln_x.abs())?;
                let (ate, acima) = if baixo {
                    (menor, 1.0 - menor)
                } else {
                    (1.0 - menor, menor)
                };
                Ok(Caudas { ate, acima })
            }
            _ => self.caudas(ln_x.exp().min(f64::MAX)),
        }
    }

    /// Valor mais provável das discretas.
    fn moda(&self) -> f64 {
        let (min, max) = self.suporte();
        match *self {
            D::Binomial { n, p, .. } => ((n + 1.0) * p).floor(),
            D::Poisson { taxa } => taxa.floor(),
            D::BinomialNegativa { r, p, .. } => ((r - 1.0) / p + 1.0).floor(),
            D::Hipergeometrica {
                total,
                sucessos,
                amostra,
            } => ((amostra + 1.0) * (sucessos + 1.0) / (total + 2.0)).floor(),
            _ => min,
        }
        .clamp(min, max)
    }

    /// P(X = k+1) / P(X = k).
    fn razao(&self, k: f64) -> f64 {
        match *self {
            D::Binomial { n, p, q } => (n - k) * p / ((k + 1.0) * q),
            D::Poisson { taxa } => taxa / (k + 1.0),
            D::Geometrica { q, .. } => q,
            D::BinomialNegativa { r, q, .. } => k / (k - r + 1.0) * q,
            D::Hipergeometrica {
                total,
                sucessos,
                amostra,
            } => {
                (sucessos - k) * (amostra - k)
                    / ((k + 1.0) * (total - sucessos - amostra + k + 1.0))
            }
            _ => 0.0,
        }
    }

    /// Soma P(X = k) de `de` até `ate`, afastando-se da moda: o primeiro termo é o
    /// maior e as razões só caem.
    fn soma(&self, de: f64, sobe: bool, ate: f64) -> Result<f64, Erro> {
        let (mut k, mut total, mut termo) = (de, 0.0, 0.0);
        let mut desde_o_exato = 0;
        loop {
            if if sobe { k > ate } else { k < ate } {
                return Ok(total);
            }
            // O produto das razões acumula arredondamento: recomeça de tempos em tempos.
            if desde_o_exato == 0 {
                termo = valida(self.densidade(k))?;
            }
            desde_o_exato = (desde_o_exato + 1) % 256;
            total += termo;
            let razao = if sobe {
                self.razao(k)
            } else {
                self.razao(k - 1.0).recip()
            };
            // O que falta é no máximo a série geométrica com esta razão.
            if termo == 0.0 || (razao < 1.0 && termo * razao <= 1e-17 * total * (1.0 - razao)) {
                return Ok(total);
            }
            termo *= razao;
            k += if sobe { 1.0 } else { -1.0 };
        }
    }

    /// O evento, com os limites que contam. Nas discretas, os inteiros de `de` a
    /// `ate`. `None` se nenhum valor possível atende.
    #[must_use]
    pub fn faixa(&self, evento: Evento) -> Option<(f64, f64)> {
        let (min, max) = self.suporte();
        let discreta = self.discreta();
        let (de, ate) = match evento {
            Evento::Ate(a) => (min, a),
            Evento::Menor(a) if discreta => (min, a.ceil() - 1.0),
            Evento::Menor(a) => (min, a),
            Evento::AoMenos(a) => (a, max),
            Evento::Maior(a) if discreta => (a.floor() + 1.0, max),
            Evento::Maior(a) => (a, max),
            Evento::Entre(a, b) => (a, b),
        };
        if discreta {
            let (de, ate) = (de.ceil().max(min), ate.floor().min(max));
            (de <= ate).then_some((de, ate))
        } else {
            let (de, ate) = (de.max(min), ate.min(max));
            (de < ate).then_some((de, ate))
        }
    }

    /// A probabilidade do evento e a do contrário.
    ///
    /// # Errors
    /// Em `Entre`, a maior que b; ou cauda que não converge.
    pub fn probabilidade(&self, evento: Evento) -> Result<Chance, Erro> {
        if let Evento::Entre(a, b) = evento
            && a > b
        {
            return Err(Erro(
                frase(
                    "O valor de a precisa ser menor ou igual ao de b",
                    "The value of a must be less than or equal to b",
                )
                .to_owned(),
            ));
        }
        let Some((de, ate)) = self.faixa(evento) else {
            return Ok(Chance {
                p: 0.0,
                complemento: 1.0,
            });
        };
        let (min, max) = self.suporte();
        let antes = if self.discreta() { de - 1.0 } else { de };
        if de <= min {
            let c = self.caudas(ate)?;
            return Ok(Chance {
                p: c.ate,
                complemento: c.acima,
            });
        }
        if ate >= max {
            let c = self.caudas(antes)?;
            return Ok(Chance {
                p: c.acima,
                complemento: c.ate,
            });
        }
        let (a, b) = (self.caudas(antes)?, self.caudas(ate)?);
        let complemento = a.ate + b.acima;
        let (diferenca, de_onde) = if b.ate <= 0.5 {
            (b.ate - a.ate, b.ate)
        } else if a.acima <= 0.5 {
            (a.acima - b.acima, a.acima)
        } else {
            (1.0 - complemento, 1.0)
        };
        let p = if diferenca >= FAIXA_ESTREITA * de_onde {
            diferenca
        } else {
            self.faixa_estreita(de, ate)?
        };
        Ok(Chance { p, complemento })
    }

    /// P(de ≤ X ≤ ate) sem subtrair acumuladas.
    fn faixa_estreita(&self, de: f64, ate: f64) -> Result<f64, Erro> {
        if let D::Uniforme { min, max } = *self {
            return Ok(diferenca(ate, de) / diferenca(max, min));
        }
        if let D::Geometrica { p, q } = *self {
            // q^(de−1)·(1 − q^quantos).
            let ln_q = ln_par(q, p);
            return Ok(-((de - 1.0) * ln_q).exp() * ((ate - de + 1.0) * ln_q).exp_m1());
        }
        if self.discreta() {
            let moda = self.moda();
            return if de >= moda {
                self.soma(de, true, ate)
            } else if ate <= moda {
                self.soma(ate, false, de)
            } else {
                Ok(self.soma(moda, false, de)? + self.soma(moda + 1.0, true, ate)?)
            };
        }
        let largura = diferenca(ate, de);
        // Forma fechada: S(de)·(1 − S(ate)/S(de)).
        if let D::Exponencial { taxa } = *self {
            return Ok(-(-taxa * de).exp() * (-taxa * largura).exp_m1());
        }
        if let D::Weibull { forma, escala } = *self {
            let h = potencia_weibull(forma, escala, de);
            let aumento = h * (forma * (largura / de).ln_1p()).exp_m1();
            return Ok(-(-h).exp() * (-aumento).exp_m1());
        }
        let par = self.par(de);
        let sentido: f64 = if matches!(self, D::Beta { .. }) {
            -1.0
        } else {
            1.0
        };
        valida(gauss_legendre(|t| {
            let anda = largura * t;
            // Nas outras o par é o próprio x.
            self.massa_em(de + anda, sentido.mul_add(anda, par), largura)
        }))
    }

    /// Densidade vezes `largura`. Numa escala enorme a densidade fica subnormal e
    /// perde algarismos, mas o produto não: a largura entra antes da escala.
    fn massa_em(&self, x: f64, par: f64, largura: f64) -> f64 {
        match *self {
            D::Normal { sigma, .. } => densidade_normal(par / sigma) * (largura / sigma),
            D::T { nu } => nucleo_t(nu, x) * (largura / 1_f64.hypot(x / nu.sqrt())),
            D::LogNormal { mu, sigma } => {
                densidade_normal(z_do_log(mu, sigma, x)) / sigma * (largura / x)
            }
            D::Gama { forma, taxa } if forma < 1.0 => {
                poisson_bruta(forma, x, taxa) * forma * (largura / x)
            }
            D::Gama { forma, taxa } => poisson_bruta(forma - 1.0, x, taxa) * (taxa * largura),
            _ => self.densidade_em(x, par) * largura,
        }
    }

    /// Nas contínuas, x com P(X ≤ x) = p; nas discretas, o menor k com
    /// P(X ≤ k) ≥ p.
    ///
    /// # Errors
    /// p fora de (0; 1), ou resposta que não cabe na tela.
    pub fn quantil(&self, p: f64) -> Result<f64, Erro> {
        probabilidade_valida(p)?;
        let alvo = Alvo {
            ate: p,
            acima: diferenca(1.0, p),
        };
        if self.discreta() {
            return self.quantil_discreto(alvo, 0.0, erro_herdado(p));
        }
        self.resolver(alvo, TOLERANCIA)
    }

    /// O mesmo a partir da cauda de cima: P(X > x) = q, ou o menor k com
    /// P(X > k) ≤ q. Aceita q = 1e−20 sem passar por 1 − q.
    ///
    /// # Errors
    /// Como [`Distribuicao::quantil`].
    pub fn quantil_superior(&self, q: f64) -> Result<f64, Erro> {
        probabilidade_valida(q)?;
        let alvo = Alvo {
            ate: diferenca(1.0, q),
            acima: q,
        };
        if self.discreta() {
            return self.quantil_discreto(alvo, erro_herdado(q), 0.0);
        }
        self.resolver(alvo, TOLERANCIA)
    }

    fn resolver(&self, alvo: Alvo, tolerancia: f64) -> Result<f64, Erro> {
        // Taxa de falha acumulada: −ln P(X > x).
        let falha = || {
            if alvo.baixo() {
                -(-alvo.ate).ln_1p()
            } else {
                -alvo.acima.ln()
            }
        };
        let x = match *self {
            D::Normal { mu, sigma } => mu + sigma * quantil_normal(alvo, tolerancia)?,
            D::T { nu } => quantil_t(nu, alvo, tolerancia)?,
            D::QuiQuadrado { nu } => 2.0 * quantil_gama(nu / 2.0, alvo, tolerancia)?,
            D::F { nu1, nu2 } => {
                let (x, y) = quantil_beta(nu1 / 2.0, nu2 / 2.0, alvo, tolerancia)?;
                nu2 / nu1 * (x / y)
            }
            D::Uniforme { min, max } => {
                let largura = diferenca(max, min);
                if alvo.baixo() {
                    min + alvo.ate * largura
                } else {
                    max - alvo.acima * largura
                }
            }
            D::Exponencial { taxa } => falha() / taxa,
            D::Gama { forma, taxa } => {
                // Abaixo de e^−40 o primeiro termo da série (DLMF 8.7.1) basta, e
                // x·β pode não caber em `f64` mesmo com x cabendo.
                let ln_y = (alvo.ate.ln() + ln_gama(forma + 1.0)) / forma;
                if ln_y < -40.0 {
                    (ln_y - taxa.ln()).exp()
                } else {
                    quantil_gama(forma, alvo, tolerancia)? / taxa
                }
            }
            D::Beta { a, b } => quantil_beta(a, b, alvo, tolerancia)?.0,
            D::LogNormal { mu, sigma } => (mu + sigma * quantil_normal(alvo, tolerancia)?).exp(),
            D::Weibull { forma, escala } => {
                let potencia = falha().powf(forma.recip());
                if potencia < 1e-290 {
                    // Subnormal: λ traria de volta um número já sem algarismos.
                    (falha().ln() / forma + escala.ln()).exp()
                } else {
                    escala * potencia
                }
            }
            _ => return self.quantil_discreto(alvo, 0.0, 0.0),
        };
        let (min, max) = self.suporte();
        if !x.is_finite() || x.abs() > 1e300 || (min == 0.0 && x < 1e-300) {
            return Err(Erro(
                frase(
                    "A resposta passa dos números que cabem aqui: use uma probabilidade menos extrema",
                    "The answer is beyond the numbers that fit here: use a less extreme probability",
                )
                .to_owned(),
            ));
        }
        // Beta e uniforme: a sobra até a ponta sumiu no arredondamento.
        if x <= min || x >= max {
            let ponta = numero(if x <= min { min } else { max }, 15);
            return Err(Erro(frase(
                format!(
                    "A resposta não se distingue de {ponta}: use uma probabilidade menos extrema"
                ),
                format!(
                    "The answer cannot be told apart from {ponta}: use a less extreme probability"
                ),
            )));
        }
        Ok(x + 0.0)
    }

    /// Busca binária em k. A folga de 64 ulp é a do R (`qbinom` e parentes): sem
    /// ela, p digitado igual a uma acumulada, como 0,6496107184 na Bin(10; 0,3),
    /// cairia no k seguinte por um arredondamento da última casa. As sobras são
    /// o erro absoluto de cada lado do alvo.
    fn quantil_discreto(&self, alvo: Alvo, sobra_ate: f64, sobra_acima: f64) -> Result<f64, Erro> {
        const FOLGA: f64 = 64.0 * f64::EPSILON;
        let atende = |k: f64| -> Result<bool, Erro> {
            let c = self.caudas(k)?;
            Ok(if alvo.baixo() {
                c.ate >= alvo.ate * (1.0 - FOLGA) - sobra_ate
            } else {
                c.acima <= alvo.acima * (1.0 + FOLGA) + sobra_acima
            })
        };
        let (min, max) = self.suporte();
        // Cerca a resposta a partir da moda, com passos que dobram.
        let centro = self.moda();
        let mut passo = match self.momentos().desvio {
            Momento::Valor(s) => s.ceil().max(1.0),
            _ => 1.0,
        };
        let (mut nao, mut sim);
        if atende(centro)? {
            sim = centro;
            loop {
                if sim <= min {
                    return Ok(min);
                }
                nao = (sim - passo).max(min - 1.0);
                if nao < min || !atende(nao)? {
                    break;
                }
                sim = nao;
                passo *= 2.0;
            }
        } else {
            nao = centro;
            loop {
                sim = (nao + passo).min(max);
                if sim >= max || atende(sim)? {
                    break;
                }
                nao = sim;
                passo *= 2.0;
            }
        }
        while sim - nao > 1.0 {
            let meio = f64::midpoint(nao, sim).floor();
            if atende(meio)? {
                sim = meio;
            } else {
                nao = meio;
            }
        }
        Ok(sim)
    }

    /// Quantil com três algarismos, para escolher a faixa do gráfico. `None`
    /// quando não cabe em `f64`.
    pub(crate) fn quantil_aproximado(&self, p: f64) -> Option<f64> {
        self.resolver(
            Alvo {
                ate: p,
                acima: 1.0 - p,
            },
            1e-3,
        )
        .ok()
    }

    /// Densidade para o gráfico: sem cuidar dos últimos algarismos de x − μ.
    pub(crate) fn densidade_no_grafico(&self, x: f64) -> f64 {
        let par = match *self {
            D::Normal { mu, .. } => x - mu,
            D::Beta { .. } => 1.0 - x,
            _ => x,
        };
        self.densidade_em(x, par)
    }

    #[must_use]
    pub fn momentos(&self) -> Momentos {
        use Momento::{Infinito, NaoExiste, Valor};
        let com_desvio = |media: f64, desvio: f64| Momentos {
            media: Valor(media),
            desvio: Valor(desvio),
            variancia: Valor(desvio * desvio),
        };
        let com_variancia = |media: f64, variancia: f64| Momentos {
            media: Valor(media),
            desvio: Valor(variancia.sqrt()),
            variancia: Valor(variancia),
        };
        let sem_numero = |media, dispersao| Momentos {
            media,
            desvio: dispersao,
            variancia: dispersao,
        };
        match *self {
            D::Normal { mu, sigma } => com_desvio(mu, sigma),
            // Com ν ≤ 1 a integral de x diverge para os dois lados.
            D::T { nu } if nu <= 1.0 => sem_numero(NaoExiste, NaoExiste),
            D::T { nu } if nu <= 2.0 => sem_numero(Valor(0.0), Infinito),
            D::T { nu } => com_variancia(0.0, nu / (nu - 2.0)),
            D::QuiQuadrado { nu } => com_variancia(nu, 2.0 * nu),
            // F só tem valores positivos: a média diverge para +∞, e o desvio em
            // torno dela não faz sentido.
            D::F { nu2, .. } if nu2 <= 2.0 => sem_numero(Infinito, NaoExiste),
            D::F { nu2, .. } if nu2 <= 4.0 => sem_numero(Valor(nu2 / (nu2 - 2.0)), Infinito),
            D::F { nu1, nu2 } => {
                let media = nu2 / (nu2 - 2.0);
                let relativa = 2.0 * (nu1 + nu2 - 2.0) / (nu1 * (nu2 - 4.0));
                com_variancia(media, media * media * relativa)
            }
            D::Uniforme { min, max } => {
                let largura = diferenca(max, min);
                com_variancia(f64::midpoint(min, max), largura * largura / 12.0)
            }
            D::Exponencial { taxa } => com_desvio(taxa.recip(), taxa.recip()),
            D::Gama { forma, taxa } => com_desvio(forma / taxa, forma.sqrt() / taxa),
            D::Beta { a, b } => {
                let n = a + b;
                com_variancia(a / n, a / n * (b / n) / (n + 1.0))
            }
            D::LogNormal { mu, sigma } => {
                let s2 = sigma * sigma;
                let media = (mu + s2 / 2.0).exp();
                com_desvio(media, media * s2.exp_m1().sqrt())
            }
            D::Weibull { forma, escala } => {
                // Γ(1+2z) − Γ(1+z)² cancela com k grande. Em logaritmo a conta se
                // salva, desde que 1+z e 1+2z saiam do mesmo z: daí o z refeito.
                let z = (1.0 + forma.recip()) - 1.0;
                let ln_g1 = ln_gama(1.0 + z);
                let media = escala * ln_g1.exp();
                let excesso = (ln_gama(1.0 + 2.0 * z) - 2.0 * ln_g1).exp_m1();
                com_desvio(media, media * excesso.max(0.0).sqrt())
            }
            D::Binomial { n, p, q } => com_variancia(n * p, n * p * q),
            D::Poisson { taxa } => com_variancia(taxa, taxa),
            D::Geometrica { p, q } => com_desvio(p.recip(), q.sqrt() / p),
            D::BinomialNegativa { r, p, q } => com_desvio(r / p, (r * q).sqrt() / p),
            D::Hipergeometrica {
                total,
                sucessos,
                amostra,
            } => {
                let media = amostra * sucessos / total;
                let correcao = (total - amostra) / (total - 1.0).max(1.0);
                com_variancia(media, media * ((total - sucessos) / total) * correcao)
            }
        }
    }
}

/// Erro de 1 − p. Com mais de 12 casas, p não foi digitado: veio de uma conta e já
/// entrou arredondado, o que perto de 1 pesa muito em 1 − p.
fn erro_herdado(p: f64) -> f64 {
    if casas(p) > 12 { f64::EPSILON } else { 0.0 }
}

fn probabilidade_valida(p: f64) -> Result<(), Erro> {
    if p > 0.0 && p < MENOR_P {
        let menor = numero(MENOR_P, 1);
        return Err(Erro(frase(
            format!("A probabilidade é pequena demais: use a partir de {menor}"),
            format!("The probability is too small: use at least {menor}"),
        )));
    }
    if p > 0.0 && p < 1.0 {
        return Ok(());
    }
    Err(Erro(
        frase(
            "A probabilidade precisa ser maior que 0 e menor que 1",
            "The probability must be greater than 0 and less than 1",
        )
        .to_owned(),
    ))
}

/// P(T > |x|) = I_y(ν/2, 1/2)/2 com y = ν/(ν+x²), DLMF 8.17 e Johnson, Kotz e
/// Balakrishnan, vol. 2, cap. 28.
fn caudas_t(nu: f64, x: f64) -> Result<Caudas, Erro> {
    let r = x.abs() / nu.sqrt();
    let menor = if r > 1e8 {
        // y não passa de 1e−16: fica o primeiro termo da série, que é a
        // densidade vezes |x|/ν. Assim x² não estoura nem y some.
        valida(nucleo_t(nu, x) / nu.sqrt())?
    } else {
        let (p, q) = partes(r * r, 1.0);
        cauda_beta(0.5, nu / 2.0, p, q, false)? / 2.0
    };
    Ok(if x < 0.0 {
        Caudas {
            ate: menor,
            acima: 1.0 - menor,
        }
    } else {
        Caudas {
            ate: 1.0 - menor,
            acima: menor,
        }
    })
}

/// ∫₀¹ f por Gauss–Legendre com 20 pontos, DLMF 3.5(v). Nas faixas em que é usada
/// a densidade é analítica numa elipse folgada, e o erro fica abaixo de 1e−16.
fn gauss_legendre(f: impl Fn(f64) -> f64) -> f64 {
    const N: i32 = 20;
    let n = f64::from(N);
    (0..N / 2)
        .map(|i| {
            // Raiz de P₂₀ por Newton, a partir de DLMF 18.16.
            let mut x = (std::f64::consts::PI * (f64::from(i) + 0.75) / (n + 0.5)).cos();
            let mut derivada = 1.0;
            for _ in 0..6 {
                let (mut antes, mut p) = (1.0, x);
                for k in 2..=N {
                    let k = f64::from(k);
                    (antes, p) = (p, ((2.0 * k - 1.0) * x * p - (k - 1.0) * antes) / k);
                }
                derivada = n * (x * p - antes) / (x * x - 1.0);
                x -= p / derivada;
            }
            let peso = 1.0 / ((1.0 - x * x) * derivada * derivada);
            peso * (f(f64::midpoint(1.0, x)) + f(f64::midpoint(1.0, -x)))
        })
        .sum()
}
