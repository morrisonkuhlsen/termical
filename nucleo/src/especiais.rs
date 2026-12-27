//! Funções especiais.

/// 1/√(2π).
const DENSIDADE_NO_ZERO: f64 = 0.398_942_280_401_432_7;

/// Até aqui vale a série; daqui em diante, a fração continuada. Em −1 a
/// subtração 0,5 − 0,34 ainda custa só uns 3 ulp, e a fração já converge.
const TROCA: f64 = 1.0;

/// Acumulada da normal padrão, Φ(x), com cada cauda calculada direto.
///
/// Φ(x) = erfc(−x/√2)/2 (DLMF 7.20.1). As fórmulas de erfc estão escritas já na
/// variável x: dividir por √2 antes arredondaria o argumento, e perto de
/// x = −38 isso custaria até x²·ε ≈ 3e-13.
///
/// ±∞ dão 1 e 0. NaN devolve NaN.
#[must_use]
pub fn phi(x: f64) -> f64 {
    if x.is_nan() {
        f64::NAN
    } else if x < -TROCA {
        cauda(-x)
    } else if x <= TROCA {
        0.5 + miolo(x)
    } else {
        1.0 - cauda(x)
    }
}

/// Cauda de cima da normal padrão, P(Z > x), calculada direto.
///
/// Use esta em vez de `1 − phi(x)`, que perde todos os dígitos para x grande.
#[must_use]
pub fn phi_superior(x: f64) -> f64 {
    phi(-x)
}

/// exp(−x²/2) como `(a, b)`, com valor a·b.
///
/// x² arredondado erraria o expoente em até x²·ε/2. Com h = x cortado em 1/256,
/// h² é exato e o resto (x−h)(x+h) é pequeno (rotina CALERF de
/// W. J. Cody, Netlib/SPECFUN). O produto fica aberto porque exp(−h²/2) sozinho já perderia dígitos em x = 38: quem chama
/// multiplica por `a` no fim e arredonda uma vez só.
fn exp_menos_meio_quadrado(x: f64) -> (f64, f64) {
    let h = (x * 256.0).trunc() / 256.0;
    let metade = (-h * h / 4.0).exp();
    let resto = (-(x - h) * (x + h) / 2.0).exp();
    (metade, metade * resto)
}

/// Φ(x) − 1/2 para |x| ≤ [`TROCA`], pela série DLMF 7.6.2:
/// φ(x)·(x + x³/3 + x⁵/(3·5) + ⋯). Os termos têm o mesmo sinal, sem cancelar.
fn miolo(x: f64) -> f64 {
    // Em |x| = 1 o primeiro termo que falta é 1/(3·5⋯41) < 1e-23.
    let soma = (1..=19)
        .rev()
        .fold(1.0, |s, k| 1.0 + s * x * x / f64::from(2 * k + 1));
    let (a, b) = exp_menos_meio_quadrado(x);
    x * soma * DENSIDADE_NO_ZERO * b * a
}

/// P(Z > x) para x > [`TROCA`], pela fração continuada DLMF 7.9.3 com z = ix/√2:
/// φ(x)/(x + 1/(x + 2/(x + 3/(x + ⋯)))).
fn cauda(x: f64) -> f64 {
    // Abaixo do menor subnormal; também evita ∞ − ∞ no quadrado partido.
    if x > 39.0 {
        return 0.0;
    }
    let (a, b) = exp_menos_meio_quadrado(x);
    DENSIDADE_NO_ZERO / denominador(x, niveis(x)) * b * a
}

/// Quantos níveis da fração bastam. Cortada no nível n, ela erra perto de
/// exp(−2x√n), então n cai com 1/x². A sobra constante cobre x grande.
/// Medido com 60 dígitos: o corte erra menos de 1e-17 em todo x > [`TROCA`].
fn niveis(x: f64) -> u32 {
    (300.0 / (x * x)) as u32 + 12
}

/// x + 1/(x + 2/(x + 3/(x + ⋯))), cortada no nível `n`.
///
/// De baixo para cima, com o número de níveis decidido antes: todos os termos são
/// positivos, então é estável, e não há laço que possa não convergir. O começo é
/// o ponto fixo t = x + n/t, bem mais perto do resto da fração do que t = x.
fn denominador(x: f64, n: u32) -> f64 {
    let inicio = f64::midpoint(x, (x * x + 4.0 * f64::from(n)).sqrt());
    (1..n).rev().fold(inicio, |t, k| x + f64::from(k) / t)
}

/// ln(2π)/2.
const MEIO_LN_2PI: f64 = 0.918_938_533_204_672_8;

/// 1 − γ, com γ a constante de Euler: a inclinação de ln Γ em 2.
const UM_MENOS_EULER: f64 = 0.422_784_335_098_467_1;

/// (ζ(k) − 1)/k para k = 2, 3, …, 28, os coeficientes de DLMF 5.7.3.
/// Calculados à parte com 60 dígitos. Com |z| ≤ 1/2 o próximo termo é < 1e-18.
const ZETA_MENOS_UM: [f64; 27] = [
    3.224_670_334_241_132e-1,
    6.735_230_105_319_81e-2,
    2.058_080_842_778_454_8e-2,
    7.385_551_028_673_985e-3,
    2.890_510_330_741_523_3e-3,
    1.192_753_911_703_261e-3,
    5.096_695_247_430_424e-4,
    2.231_547_584_535_793_8e-4,
    9.945_751_278_180_853e-5,
    4.492_623_673_813_314e-5,
    2.050_721_277_567_069e-5,
    9.439_488_275_268_396e-6,
    4.374_866_789_907_488e-6,
    2.039_215_753_801_366e-6,
    9.551_412_130_407_42e-7,
    4.492_469_198_764_566e-7,
    2.120_718_480_555_466_6e-7,
    1.004_322_482_396_81e-7,
    4.769_810_169_363_98e-8,
    2.271_109_460_894_316_5e-8,
    1.083_865_921_489_695_4e-8,
    5.183_475_041_970_047e-9,
    2.483_674_543_802_478_3e-9,
    1.192_140_140_586_091_2e-9,
    5.731_367_241_678_862e-10,
    2.759_522_885_124_233e-10,
    1.330_476_437_424_449e-10,
];

/// B₂ₖ/(2k(2k − 1)) para k = 1, …, 8, os coeficientes de DLMF 5.11.1.
const STIRLING: [f64; 8] = [
    1.0 / 12.0,
    -1.0 / 360.0,
    1.0 / 1260.0,
    -1.0 / 1680.0,
    1.0 / 1188.0,
    -691.0 / 360_360.0,
    1.0 / 156.0,
    -3617.0 / 122_400.0,
];

/// Daqui em diante os oito termos de [`STIRLING`] bastam: em 10 o nono vale
/// 2e-18, contra 8e-3 do primeiro.
const STIRLING_BASTA: f64 = 10.0;

/// Teto de passos da série e das frações. Perto da média elas pedem uns 9·√a
/// passos: 9 mil para a = 1e6. O teto segura o tempo em cerca de 1 ms.
const MAX_PASSOS: u32 = 200_000;

/// Desvio a partir do qual exp(−desvio) vezes qualquer soma daqui já é zero em
/// f64. O menor subnormal é exp(−744,4); a folga cobre a soma, que é O(√a).
const DESVIO_ZERO: f64 = 800.0;

/// ln Γ(x) para x > 0.
///
/// Fora do domínio, inclusive em 0, devolve NaN.
#[must_use]
pub fn ln_gama(x: f64) -> f64 {
    if x.is_nan() || x <= 0.0 {
        f64::NAN
    } else if x == f64::INFINITY {
        x
    } else if x < 0.5 {
        // Γ(x) = Γ(x + 1)/x (DLMF 5.5.1).
        ln_gama_um_mais(x) - x.ln()
    } else if x < 1.5 {
        ln_gama_um_mais(x - 1.0)
    } else if x <= 2.5 {
        ln_gama_dois_mais(x - 2.0)
    } else if x < STIRLING_BASTA {
        // A mesma recorrência, descendo até perto de 2. Cada subtração é exata.
        let mut resto = x;
        let mut produto = 1.0;
        while resto > 2.5 {
            resto -= 1.0;
            produto *= resto;
        }
        ln_gama_dois_mais(resto - 2.0) + produto.ln()
    } else {
        // Fatorar x evita ∞ − ∞ quando x·ln x estoura.
        x * (x.ln() - 1.0) - 0.5 * x.ln() + MEIO_LN_2PI + resto_stirling(x)
    }
}

/// ln Γ(2 + z) para |z| ≤ 1/2 (DLMF 5.7.3). O fator z na frente mantém o erro
/// relativo pequeno ao lado do zero de ln Γ em 2.
fn ln_gama_dois_mais(z: f64) -> f64 {
    let soma = ZETA_MENOS_UM.iter().rev().fold(0.0, |s, c| c - z * s);
    z * (UM_MENOS_EULER + z * soma)
}

/// ln Γ(1 + z) para −1/2 ≤ z ≤ 1. Recebe z, e não 1 + z, porque a soma
/// apagaria os dígitos de um z pequeno.
fn ln_gama_um_mais(z: f64) -> f64 {
    if z <= 0.5 {
        ln_gama_dois_mais(z) - z.ln_1p()
    } else {
        ln_gama_dois_mais(z - 1.0)
    }
}

/// ln Γ(x + 1) − [(x + 1/2)·ln x − x + ln(2π)/2], para x > 0.
///
/// É o que falta à fórmula de Stirling. Fora do domínio devolve NaN.
#[must_use]
pub fn resto_stirling(x: f64) -> f64 {
    if x.is_nan() || x <= 0.0 {
        return f64::NAN;
    }
    if x <= 0.5 {
        return ln_gama_um_mais(x) - (x + 0.5) * x.ln() + x - MEIO_LN_2PI;
    }
    // Subir até onde a série assintótica basta. De Γ(x + 2) = (x + 1)·Γ(x + 1)
    // sai resto(x) − resto(x + 1) = (x + 1/2)·ln(1 + 1/x) − 1, e a série de
    // ln((1 + t)/(1 − t)) (DLMF 4.6.4) com t = 1/(2x + 1) dá Σ t²ᵏ/(2k + 1),
    // k ≥ 1: só termos positivos, sem o cancelamento da forma com logaritmo.
    let mut z = x;
    let mut soma = 0.0;
    while z < STIRLING_BASTA {
        let t = 1.0 / (2.0 * z + 1.0);
        soma += soma_atanh(t * t);
        z += 1.0;
    }
    let inverso = 1.0 / z;
    let quadrado = inverso * inverso;
    soma + inverso * STIRLING.iter().rev().fold(0.0, |s, c| c + quadrado * s)
}

/// Σ qᵏ/(2k + 1) para k ≥ 1 e 0 ≤ q ≤ 1/4, ou seja, atanh(√q)/√q − 1.
fn soma_atanh(q: f64) -> f64 {
    let mut potencia = q;
    let mut soma = 0.0;
    // Com q = 1/4 bastam 27 termos.
    for k in 1..=30 {
        let termo = potencia / f64::from(2 * k + 1);
        soma += termo;
        if termo <= soma * 1e-18 {
            break;
        }
        potencia *= q;
    }
    soma
}

/// x·ln(x/m) + m − x para x ≥ 0 e m > 0, sem cancelar perto de x = m.
///
/// É a função `bd0` de C. Loader, "Fast and Accurate Computation of Binomial
/// Probabilities" (2000). Fora do domínio devolve NaN.
#[must_use]
pub fn desvio_poisson(x: f64, m: f64) -> f64 {
    if x.is_nan() || m.is_nan() || x < 0.0 || m <= 0.0 || x == f64::INFINITY {
        f64::NAN
    } else if m == f64::INFINITY {
        m
    } else {
        desvio(x, m, m - x)
    }
}

/// [`desvio_poisson`] com d = m − x dado por quem chama, que às vezes conhece a
/// diferença com mais dígitos do que m.
fn desvio(x: f64, m: f64, d: f64) -> f64 {
    if x == 0.0 {
        return m;
    }
    let v = -d / (x + m);
    if v.abs() <= 1.0 / 3.0 {
        // Série de Loader, com ln(x/m) = 2·atanh(v). Ele a usa até |v| = 0,1; aqui
        // vai até x/m = 2 ou 1/2, onde m − x ainda é exato e a forma direta
        // já cancelaria um dígito.
        return -d * v + 2.0 * x * v * soma_atanh(v * v);
    }
    let razao = x / m;
    let logaritmo = if razao.is_normal() {
        razao.ln()
    } else {
        x.ln() - m.ln()
    };
    x * logaritmo + d
}

/// Gama incompleta regularizada de baixo, P(a, x), calculada direto.
///
/// Pede a > 0 finito e x ≥ 0. Fora disso, ou se a conta não convergir (só com
/// a acima de uns 4e8 e x perto de a), devolve NaN.
#[must_use]
pub fn gama_p(a: f64, x: f64) -> f64 {
    if let Some(pronto) = gama_extremos(a, x) {
        pronto
    } else if x < a + 1.0 {
        gama_serie(a, x)
    } else {
        // Aqui P ≥ 1/2: o complemento não perde dígito.
        1.0 - gama_fracao(a, x)
    }
}

/// Gama incompleta regularizada de cima, Q(a, x), calculada direto.
///
/// Mesmo domínio e mesmos NaN de [`gama_p`].
#[must_use]
pub fn gama_q(a: f64, x: f64) -> f64 {
    if let Some(pronto) = gama_extremos(a, x) {
        1.0 - pronto
    } else if x >= a + 1.0 {
        gama_fracao(a, x)
    } else if a < 1.0 {
        gama_q_a_pequeno(a, x)
    } else {
        // Aqui Q ≥ Q(1, 2) = 0,135: o complemento perde menos de um dígito.
        1.0 - gama_serie(a, x)
    }
}

/// P(a, x) quando não há conta a fazer: fora do domínio, x = 0 e x = ∞.
fn gama_extremos(a: f64, x: f64) -> Option<f64> {
    if a.is_nan() || x.is_nan() || a <= 0.0 || a == f64::INFINITY || x < 0.0 {
        Some(f64::NAN)
    } else if x == 0.0 {
        Some(0.0)
    } else if x == f64::INFINITY {
        Some(1.0)
    } else {
        None
    }
}

/// xᵃ·e⁻ˣ/Γ(a + 1), como `(r, r)` já partido em raiz e raiz·fator.
///
/// Pela forma de Loader (2000): exp(−resto(a) − desvio(a, x))/√(2πa). Somar
/// a·ln x − x − ln Γ(a + 1) perderia os dígitos de ln Γ, que passa de 1e7 em
/// a = 1e6. `None` quando o valor já é zero em f64.
fn gama_prefator(a: f64, x: f64) -> Option<(f64, f64)> {
    let desvio = desvio(a, x, x - a);
    (desvio < DESVIO_ZERO).then(|| {
        let raiz = (-desvio / 2.0).exp();
        let fator = DENSIDADE_NO_ZERO * (-resto_stirling(a)).exp() / a.sqrt();
        (raiz, raiz * fator)
    })
}

/// P(a, x) por DLMF 8.11.4: prefator·Σ xᵏ/((a + 1)⋯(a + k)), termos positivos.
fn gama_serie(a: f64, x: f64) -> f64 {
    let Some((raiz, resto)) = gama_prefator(a, x) else {
        return 0.0;
    };
    let mut termo = 1.0;
    let mut soma = 1.0;
    for k in 1..=MAX_PASSOS {
        termo *= x / (a + f64::from(k));
        soma += termo;
        if termo <= soma * 1e-18 {
            // A raiz entra por último para só arredondar um subnormal uma vez.
            return prende(resto * soma * raiz);
        }
    }
    f64::NAN
}

/// Q(a, x) para x ≥ a + 1, pela contração par da fração DLMF 8.9.2 (Numerical
/// Recipes, 6.2.7): xᵃe⁻ˣ/Γ(a) · 1/(x+1−a − 1(1−a)/(x+3−a − 2(2−a)/(x+5−a − ⋯))).
fn gama_fracao(a: f64, x: f64) -> f64 {
    let Some((raiz, resto)) = gama_prefator(a, x) else {
        return 0.0;
    };
    let base = x - a + 1.0;
    let fracao = lentz(base, |k| (k * (a - k), base + 2.0 * k));
    prende(a * resto / fracao * raiz)
}

/// Q(a, x) para a < 1 e x < a + 1, de DLMF 8.7.1:
/// Q = 1 − xᵃ/Γ(1 + a)·(1 + a·Σ (−x)ᵏ/(k!(a + k))), k ≥ 1.
///
/// Com a pequeno P fica colado em 1 e Q é da ordem de a. Por isso o 1 sai por
/// `exp_m1`, em vez de aparecer na conta 1 − P.
fn gama_q_a_pequeno(a: f64, x: f64) -> f64 {
    let expoente = a * x.ln() - ln_gama_um_mais(a);
    let mut termo = 1.0;
    let mut soma = 0.0;
    // x < 2: em k = 30 o termo é menor que 1e-24.
    for k in (1..=30).map(f64::from) {
        termo *= -x / k;
        soma += termo / (a + k);
    }
    prende(-expoente.exp_m1() - expoente.exp() * a * soma)
}

/// Corta em [0, 1] o arredondamento de uma probabilidade colada em 1. NaN passa
/// intacto, o que `min` e `max` não garantem.
fn prende(p: f64) -> f64 {
    p.clamp(0.0, 1.0)
}

/// b₀ + a₁/(b₁ + a₂/(b₂ + ⋯)) pelo método de Lentz modificado (Numerical
/// Recipes, 5.2; DLMF 3.10(iii)). `nivel(k)` devolve (aₖ, bₖ). NaN se
/// não convergir em [`MAX_PASSOS`].
fn lentz(b0: f64, nivel: impl Fn(f64) -> (f64, f64)) -> f64 {
    /// No lugar de um denominador zero.
    const QUASE_ZERO: f64 = 1e-300;
    let sem_zero = |v: f64| if v == 0.0 { QUASE_ZERO } else { v };
    let mut valor = sem_zero(b0);
    let mut c = valor;
    let mut d = 0.0;
    for k in 1..=MAX_PASSOS {
        let (numerador, denominador) = nivel(f64::from(k));
        d = 1.0 / sem_zero(denominador + numerador * d);
        c = sem_zero(denominador + numerador / c);
        let passo = c * d;
        valor *= passo;
        // Numerador zero encerra a fração de verdade (a ou b inteiro).
        if numerador == 0.0 || (passo - 1.0).abs() <= f64::EPSILON {
            return valor;
        }
    }
    f64::NAN
}

/// Beta incompleta regularizada I_x(a, b), com y = 1 − x dado por quem chama,
/// para não perder dígitos perto de 1. A outra cauda é `beta_i(b, a, y, x)`.
///
/// Pede a e b > 0 finitos, x e y em [0, 1] e x + y = 1 a menos de
/// arredondamento; o menor dos dois é o que manda. Fora disso, ou se a conta
/// não convergir (só com a e b acima de uns 1e13), devolve NaN.
#[must_use]
pub fn beta_i(a: f64, b: f64, x: f64, y: f64) -> f64 {
    let forma = |v: f64| v > 0.0 && v < f64::INFINITY;
    // A folga só pega erro de quem chama; NaN em x ou y também cai aqui.
    let soma_um = (x + y - 1.0).abs() <= 1e-9;
    if !(forma(a) && forma(b) && x >= 0.0 && y >= 0.0 && soma_um) {
        return f64::NAN;
    }
    if x == 0.0 {
        0.0
    } else if y == 0.0 {
        1.0
    } else if x <= (a + 1.0) / (a + b + 2.0) {
        beta_fracao(a, b, x, y)
    } else if b < 1.0 {
        beta_b_pequeno(a, b, y)
    } else {
        // x passou da média e b ≥ 1: I_x não é pequena (o mínimo é perto de
        // e⁻², com b = 1), e o complemento perde menos de um dígito.
        1.0 - beta_fracao(b, a, y, x)
    }
}

/// I_x(a, b) para x até (a + 1)/(a + b + 2), pela fração de A. DiDonato e
/// A. Morris, "Algorithm 708" (ACM TOMS 18, 1992), eq. 9, que é a contração
/// par de DLMF 8.17.22.
///
/// Preferida à forma 8.17.22 porque nesta região os termos são positivos até o
/// nível b e a diferença a·y − b·x entra pronta. Na outra, com a e b
/// perto de 1e6, 1 + d₁ quase se anula e leva três dígitos.
fn beta_fracao(a: f64, b: f64, x: f64, y: f64) -> f64 {
    let n = a + b;
    let diferenca = beta_diferenca(a, b, x, y);
    // xᵃyᵇ/B(a, b) na forma de Loader (2000): n·x = a − diferença e
    // n·y = b + diferença. Cada desvio é ≥ 0, então a soma não cancela.
    let desvio = desvio(a, n * x, -diferenca) + desvio(b, n * y, diferenca);
    if desvio >= DESVIO_ZERO {
        return 0.0;
    }
    let raiz = (-desvio / 2.0).exp();
    let restos = resto_stirling(n) - resto_stirling(a) - resto_stirling(b);
    let resto = raiz * DENSIDADE_NO_ZERO * (a / n * b).sqrt() * restos.exp();

    let fracao = lentz(a * (diferenca + 1.0) / (a + 1.0), |m| {
        let antes = a + (2.0 * m - 1.0);
        let numerador = (a + (m - 1.0)) / antes * ((n + (m - 1.0)) / antes) * m * (b - m) * x * x;
        let denominador = m
            + m * (b - m) * x / antes
            + (a + m) * (diferenca + 1.0 + m * (1.0 + y)) / (a + (2.0 * m + 1.0));
        (numerador, denominador)
    });
    prende(resto / fracao * raiz)
}

/// a·y − b·x, com o erro de uma conta só.
///
/// Com a = b = 1e6 e cauda de 1e-300 a densidade amplifica o erro relativo de y
/// umas 1e5 vezes. Por isso o maior de x e y é refeito como 1 − menor em
/// duas partes, e os produtos se subtraem com `mul_add` (Kahan; N. Higham,
/// "Accuracy and Stability of Numerical Algorithms", 2002, seção 2.6).
fn beta_diferenca(a: f64, b: f64, x: f64, y: f64) -> f64 {
    if x > y {
        return -beta_diferenca(b, a, y, x);
    }
    let maior = 1.0 - x;
    let sobra = (1.0 - maior) - x;
    let produto = b * x;
    let erro = b.mul_add(-x, produto);
    a.mul_add(maior, -produto) + (erro + a * sobra)
}

/// I_x(a, b) para b < 1 e x além de (a + 1)/(a + b + 2), só a partir de y. De
/// DLMF 8.17.7 aplicada à outra cauda:
/// I = 1 − yᵇ/(b·B(a, b))·(1 + b·Σ (1 − a)ₖ yᵏ/(k!(b + k))), k ≥ 1.
///
/// É o par de [`gama_q_a_pequeno`]: com b pequeno I é da ordem de b, e o 1 tem de
/// sair por `exp_m1`.
fn beta_b_pequeno(a: f64, b: f64, y: f64) -> f64 {
    let expoente = b * y.ln() - ln_b_beta(a, b);
    let mut termo = 1.0;
    let mut soma = 0.0;
    // Nesta região y < 2/3 e a·y < 2: a série acaba em menos de 100 termos.
    for k in (1..=200).map(f64::from) {
        termo *= (k - a) * y / k;
        soma += termo / (b + k);
        if termo.abs() <= 1e-18 {
            return prende(-expoente.exp_m1() - expoente.exp() * b * soma);
        }
    }
    f64::NAN
}

/// ln(b·B(a, b)) = ln Γ(1 + b) + ln Γ(a) − ln Γ(a + b) para b < 1.
///
/// Vai a zero junto com b, e cada parcela abaixo também: subtrair os ln Γ
/// prontos deixaria um erro fixo, enorme perto de um b pequeno.
fn ln_b_beta(a: f64, b: f64) -> f64 {
    // Γ(a)/Γ(a + b) sobe até a ≥ 10 pela recorrência DLMF 5.5.1.
    let mut z = a;
    let mut soma = ln_gama_um_mais(b);
    while z < STIRLING_BASTA {
        soma += (b / z).ln_1p();
        z += 1.0;
    }
    // Diferença de duas fórmulas de Stirling (DLMF 5.11.1), termo a termo:
    // z^−j − (z + b)^−j = −z^−j·expm1(−j·ln(1 + b/z)).
    let passo = (b / z).ln_1p();
    let mut potencia = 1.0 / z;
    let mut j = 1.0;
    for c in STIRLING {
        soma -= c * potencia * (-j * passo).exp_m1();
        potencia /= z * z;
        j += 2.0;
    }
    soma + b - (z - 0.5) * passo - b * (z + b).ln()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[track_caller]
    fn perto(obtido: f64, esperado: f64, tolerancia: f64) {
        let erro = (obtido / esperado - 1.0).abs();
        assert!(
            erro <= tolerancia,
            "obtido {obtido:e}, esperado {esperado:e}, erro {erro:e}"
        );
    }

    /// Esperados calculados à parte com 60 dígitos (série e fração em decimal).
    #[test]
    fn valores_conhecidos() {
        for (x, esperado) in [
            (-37.0, 5.725_571_222_524_577e-300),
            (-20.0, 2.753_624_118_606_233_7e-89),
            (-8.0, 6.220_960_574_271_784e-16),
            (-3.0, 0.001_349_898_031_630_094_6),
            (-1.96, 0.024_997_895_148_220_435),
            (-1.0, 0.158_655_253_931_457_05),
            (-0.5, 0.308_537_538_725_986_9),
            (0.5, 0.691_462_461_274_013_1),
            (1.0, 0.841_344_746_068_542_9),
            (1.96, 0.975_002_104_851_779_5),
            (3.0, 0.998_650_101_968_369_9),
            (8.0, 0.999_999_999_999_999_3),
        ] {
            perto(phi(x), esperado, 2e-15);
        }
        assert_eq!(phi(0.0), 0.5);
        assert_eq!(phi(-0.0), 0.5);
    }

    /// Aqui o f64 é subnormal: vale o espaçamento, não o erro relativo.
    #[test]
    fn cauda_subnormal() {
        let erro = (phi(-38.0) - 2.885_428_35e-316).abs();
        assert!(erro <= f64::from_bits(1), "{erro:e}");
        assert_eq!(phi(-39.0), 0.0);
    }

    #[test]
    fn extremos() {
        assert_eq!(phi(f64::INFINITY), 1.0);
        assert_eq!(phi(f64::NEG_INFINITY), 0.0);
        assert_eq!(phi_superior(f64::INFINITY), 0.0);
        assert_eq!(phi_superior(f64::NEG_INFINITY), 1.0);
        assert_eq!(phi(f64::MAX), 1.0);
        assert_eq!(phi(f64::MIN), 0.0);
        assert!(phi(f64::NAN).is_nan());
        assert!(phi_superior(f64::NAN).is_nan());
    }

    /// Série e fração são contas independentes; na troca têm de coincidir.
    #[test]
    fn metodos_concordam_na_troca() {
        for i in -100..=100 {
            let x = TROCA + f64::from(i) / 1000.0;
            perto(cauda(x), 0.5 - miolo(x), 2e-15);
        }
    }

    #[test]
    fn niveis_bastam() {
        for i in 0..=3800 {
            let x = 1.0 + f64::from(i) / 100.0;
            let n = niveis(x);
            perto(denominador(x, n), denominador(x, 4 * n), 5e-16);
        }
    }

    #[test]
    fn cresce_e_as_caudas_somam_um() {
        let mut antes = 0.0;
        for i in -4000..=4000 {
            let x = f64::from(i) / 100.0;
            assert!(phi(x) >= antes, "Φ caiu em {x}");
            antes = phi(x);
            assert!((phi(x) + phi_superior(x) - 1.0).abs() <= 2.0 * f64::EPSILON);
        }
    }

    // Os esperados das funções abaixo vêm de fora do projeto: séries de termos
    // positivos em `decimal` do Python, com 70 a 420 dígitos.

    #[test]
    fn ln_gama_na_referencia() {
        for (x, esperado) in [
            (0.001, 6.907_178_885_383_853),
            (0.5, 0.572_364_942_924_700_1),
            (0.75, 0.203_280_951_431_295_38),
            (0.999_999_046_325_683_6, 5.504_765_026_737_053e-7),
            (1.000_000_953_674_316_4, -5.504_750_066_148_867e-7),
            (1.5, -0.120_782_237_635_245_22),
            (1.999_999_046_325_683_6, -4.031_982_684_801_847_5e-7),
            (2.000_000_953_674_316_4, 4.031_988_550_443_015_6e-7),
            (2.5, 0.284_682_870_472_919_2),
            (2.75, 0.475_214_666_914_937_13),
            (5.0, 3.178_053_830_347_945_8),
            (9.75, 12.242_204_940_050_764),
            (10.5, 13.940_625_219_403_763),
            (171.5, 709.143_163_030_928_2),
            (100_000.0, 1_051_287.708_973_656_9),
        ] {
            perto(ln_gama(x), esperado, 3e-15);
        }
        assert_eq!(ln_gama(1.0), 0.0);
        assert_eq!(ln_gama(2.0), 0.0);
    }

    #[test]
    fn resto_stirling_na_referencia() {
        for (x, esperado) in [
            (0.001, 2.542_270_467_967_094_7),
            (0.5, 0.153_426_409_720_027_36),
            (0.75, 0.106_262_936_339_567_86),
            (1.0, 0.081_061_466_795_327_26),
            (5.5, 0.015_134_973_221_917_38),
            (9.75, 0.008_544_020_505_848_588),
            (10.0, 0.008_330_563_433_362_87),
            (1_000.0, 8.333_333_055_555_635e-5),
            (1_000_000.0, 8.333_333_333_333_056e-8),
        ] {
            perto(resto_stirling(x), esperado, 5e-15);
        }
    }

    #[test]
    fn desvio_poisson_na_referencia() {
        for (x, m, esperado) in [
            (1_000.0, 1_000.000_976_562_5, 4.768_368_477_624_941e-10),
            (1_000.0, 990.0, 0.050_335_853_501_441_19),
            (3.0, 6.5, 1.180_430_335_299_554_9),
            (3.0, 5.5, 0.681_592_589_289_053_4),
            (1_000_000.0, 964_000.0, 663.984_371_591_437_7),
            (1.0, 1.0e-300, 689.775_527_898_213_7),
            (1.0e-300, 1.0e30, 1.0e30),
            (0.001, 700.0, 699.985_541_164_386),
        ] {
            perto(desvio_poisson(x, m), esperado, 3e-15);
        }
        assert_eq!(desvio_poisson(0.0, 7.5), 7.5);
        assert_eq!(desvio_poisson(7.5, 7.5), 0.0);
    }

    /// Inclui pontos dos dois lados da troca, em x = a + 1.
    #[test]
    fn gama_nas_duas_caudas() {
        for (a, x, p, q) in [
            (
                0.001,
                1.0e-9,
                0.980_054_719_903_931_1,
                0.019_945_280_096_068_913,
            ),
            (
                0.001,
                0.5,
                0.999_439_933_343_529_2,
                0.000_560_066_656_470_749_8,
            ),
            (
                0.001,
                1.000_5,
                0.999_780_575_596_248_7,
                0.000_219_424_403_751_318_04,
            ),
            (0.001, 30.0, 1.0, 3.033_689_506_589_931e-18),
            (0.5, 1.4, 0.905_735_693_158_789_7, 0.094_264_306_841_210_32),
            (0.5, 1.6, 0.926_361_729_879_697_3, 0.073_638_270_120_302_65),
            (0.5, 700.0, 1.0, 2.101_014_516_264_217_6e-306),
            (1.0, 2.0, 0.864_664_716_763_387_3, 0.135_335_283_236_612_7),
            (5.0, 5.9, 0.701_335_213_238_380_4, 0.298_664_786_761_619_6),
            (5.0, 6.1, 0.728_105_734_681_045_3, 0.271_894_265_318_954_66),
            (30.0, 1.0e-9, 3.769_987_625_167_538e-303, 1.0),
            (30.0, 400.0, 1.0, 6.729_817_427_512_383e-130),
            (1_000.0, 300.0, 2.414_920_148_296_785_6e-221, 1.0),
            (
                1_000.0,
                1_000.0,
                0.504_205_244_180_215_5,
                0.495_794_755_819_784_5,
            ),
            (
                1_000.0,
                1_001.5,
                0.523_105_903_893_082_9,
                0.476_894_096_106_917_1,
            ),
            (1_000.0, 2_500.0, 1.0, 2.645_982_074_544_255_6e-256),
            (500_000.0, 476_400.0, 2.000_426_501_740_26e-252, 1.0),
            (
                500_000.0,
                500_100.0,
                0.556_413_917_478_454_3,
                0.443_586_082_521_545_7,
            ),
            (500_000.0, 526_000.0, 1.0, 1.772_000_082_605_724_3e-286),
            (
                1_000_000.0,
                1_000_000.0,
                0.500_132_980_760_872_5,
                0.499_867_019_239_127_4,
            ),
            (
                1_000_000.0,
                1_000_001.5,
                0.500_731_393_458_392_9,
                0.499_268_606_541_607_15,
            ),
            (1_000_000.0, 964_000.0, 4.781_194_861_769_103e-291, 1.0),
        ] {
            perto(gama_p(a, x), p, 1e-12);
            perto(gama_q(a, x), q, 1e-12);
        }
    }

    /// Todo x aqui é fração de potência de 2, então 1 − x é exato.
    #[test]
    fn beta_nas_duas_caudas() {
        for (a, b, x, i, j) in [
            (
                0.001,
                0.001,
                0.25,
                0.499_451_507_519_294,
                0.500_548_492_480_706,
            ),
            (
                0.001,
                1_000_000.0,
                4.768_371_582_031_25e-7,
                0.999_410_829_226_439_8,
                0.000_589_170_773_560_212_2,
            ),
            (
                1_000_000.0,
                0.001,
                0.999_999_523_162_841_8,
                0.000_589_170_773_560_212_2,
                0.999_410_829_226_439_8,
            ),
            (
                1_000_000.0,
                0.001,
                0.999_998_092_651_367_2,
                5.571_384_716_483_187e-5,
                0.999_944_286_152_835_1,
            ),
            (
                0.5,
                0.5,
                0.125,
                0.230_053_456_162_615_88,
                0.769_946_543_837_384_1,
            ),
            (
                0.5,
                5.0,
                0.218_75,
                0.874_791_010_235_327_8,
                0.125_208_989_764_672_18,
            ),
            (
                0.5,
                5.0,
                0.203_125,
                0.858_553_285_623_565_6,
                0.141_446_714_376_434_44,
            ),
            (
                0.5,
                500_000.0,
                9.313_225_746_154_785e-10,
                0.024_345_719_327_570_896,
                0.975_654_280_672_429_1,
            ),
            (
                0.5,
                500_000.0,
                1.907_348_632_812_5e-6,
                0.832_742_021_853_594_9,
                0.167_257_978_146_405_06,
            ),
            (
                0.5,
                500_000.0,
                0.000_976_562_5,
                1.0,
                1.758_664_323_506_757_2e-214,
            ),
            (
                500_000.0,
                0.5,
                0.999_992_370_605_468_8,
                0.005_742_377_181_469_524,
                0.994_257_622_818_530_5,
            ),
            (2.0, 3.0, 0.375, 0.481_201_171_875, 0.518_798_828_125),
            (300.0, 701.0, 0.015_625, 1.286_478_063_238_912_2e-283, 1.0),
            (
                300.0,
                701.0,
                0.296_875,
                0.426_142_418_796_688_24,
                0.573_857_581_203_311_8,
            ),
            (1_000.0, 1.0, 0.5, 9.332_636_185_032_189e-302, 1.0),
            (1.0, 1_000.0, 0.5, 1.0, 9.332_636_185_032_189e-302),
            (1_000_000.0, 1_000_000.0, 0.5, 5.0e-1, 5.0e-1),
            (
                1_000_000.0,
                1_000_000.0,
                0.500_488_281_25,
                0.916_370_986_847_991_2,
                0.083_629_013_152_008_74,
            ),
            (
                1_000_000.0,
                1_000_000.0,
                0.488_281_25,
                2.814_865_318_240_368_2e-241,
                1.0,
            ),
            (
                10_000.0,
                1_000_000.0,
                0.007_812_5,
                3.258_093_710_543_847_7e-116,
                1.0,
            ),
            (
                1_000_000.0,
                10_000.0,
                0.992_187_5,
                1.0,
                3.258_093_710_543_847_7e-116,
            ),
        ] {
            perto(beta_i(a, b, x, 1.0 - x), i, 1e-12);
            perto(beta_i(b, a, 1.0 - x, x), j, 1e-12);
        }
    }

    /// A cauda pequena não pode depender do arredondamento do maior de x e y.
    #[test]
    fn beta_segue_o_menor_argumento() {
        let x = 0.488_281_25;
        let certo = beta_i(1e6, 1e6, x, 1.0 - x);
        perto(beta_i(1e6, 1e6, x, (1.0 - x).next_up()), certo, 1e-13);
    }

    #[test]
    fn extremos_da_gama_e_da_beta() {
        for a in [1e-3, 1.0, 1e6] {
            assert_eq!((gama_p(a, 0.0), gama_q(a, 0.0)), (0.0, 1.0));
            let inf = f64::INFINITY;
            assert_eq!((gama_p(a, inf), gama_q(a, inf)), (1.0, 0.0));
            assert_eq!(beta_i(a, 2.0, 0.0, 1.0), 0.0);
            assert_eq!(beta_i(a, 2.0, 1.0, 0.0), 1.0);
        }
        // Abaixo do menor f64.
        assert_eq!(gama_q(1.0, 800.0), 0.0);
        assert_eq!(gama_p(1e6, 1.0), 0.0);
        assert_eq!(beta_i(1e6, 1e6, 0.25, 0.75), 0.0);
    }

    #[test]
    fn fora_do_dominio_da_nan() {
        for ruim in [f64::NAN, -1.0, f64::NEG_INFINITY] {
            assert!(ln_gama(ruim).is_nan());
            assert!(resto_stirling(ruim).is_nan());
            assert!(desvio_poisson(ruim, 1.0).is_nan());
            assert!(desvio_poisson(1.0, ruim).is_nan());
            assert!(gama_p(ruim, 1.0).is_nan() && gama_p(1.0, ruim).is_nan());
            assert!(gama_q(ruim, 1.0).is_nan() && gama_q(1.0, ruim).is_nan());
            assert!(beta_i(ruim, 1.0, 0.5, 0.5).is_nan());
            assert!(beta_i(1.0, ruim, 0.5, 0.5).is_nan());
            assert!(beta_i(1.0, 1.0, ruim, 0.5).is_nan());
            assert!(beta_i(1.0, 1.0, 0.5, ruim).is_nan());
        }
        // y que não é 1 − x.
        assert!(beta_i(2.0, 2.0, 0.5, 0.4).is_nan());
    }

    /// Além do teto de passos o resultado é NaN, nunca um número pela metade.
    #[test]
    fn sem_convergir_da_nan() {
        assert!(gama_p(1e12, 1e12).is_nan());
        assert!(gama_q(1e12, 1e12).is_nan());
        assert!(beta_i(1e16, 1e16, 0.5, 0.5).is_nan());
    }

    #[test]
    fn probabilidade_fica_entre_zero_e_um() {
        let grade = || (-24..=24).map(|i| 10f64.powf(f64::from(i) / 4.0));
        for a in grade() {
            for b in grade() {
                let (p, q) = (gama_p(a, b), gama_q(a, b));
                assert!((0.0..=1.0).contains(&p) && (0.0..=1.0).contains(&q));
                assert!((p + q - 1.0).abs() <= 1e-13, "gama {a:e} {b:e}");
                for x in [1e-9, 0.1, 0.5, a / (a + b), 0.9] {
                    let y = 1.0 - x;
                    let (i, j) = (beta_i(a, b, x, y), beta_i(b, a, y, x));
                    assert!((0.0..=1.0).contains(&i) && (0.0..=1.0).contains(&j));
                    assert!((i + j - 1.0).abs() <= 1e-13, "beta {a:e} {b:e} {x:e}");
                }
            }
        }
    }
}
