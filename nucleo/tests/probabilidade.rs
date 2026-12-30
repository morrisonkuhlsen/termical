//! Distribuições fora da referência: propriedades, faixas estreitas, quantis
//! extremos e o que o modo Probabilidade mostra.

#![allow(clippy::unwrap_used, clippy::panic)]

use nucleo::distribuicoes::{Distribuicao, Evento, Momento, diferenca};
use nucleo::modo::{Acao, Entrada, Erro, Grafico, Modo, Resultado, Saida};
use nucleo::modos::probabilidade::Probabilidade;

#[track_caller]
fn perto(obtido: f64, esperado: f64, tolerancia: f64, contexto: &str) {
    let erro = (obtido / esperado - 1.0).abs();
    assert!(
        obtido == esperado || erro <= tolerancia,
        "{contexto}: obtido {obtido:e}, esperado {esperado:e}, erro {erro:e}"
    );
}

const CONTINUAS: &[(&str, &[f64])] = &[
    ("N", &[0.0, 1.0]),
    ("N", &[-100.0, 15.0]),
    ("t", &[1.0]),
    ("t", &[2.5]),
    ("t", &[48.168]),
    ("t", &[1e6]),
    ("Q", &[1.0]),
    ("Q", &[5.0]),
    ("Q", &[1e6]),
    ("F", &[1.0, 1.0]),
    ("F", &[3.0, 20.0]),
    ("F", &[2e4, 7.0]),
    ("U", &[-2.0, 6.0]),
    ("E", &[0.2]),
    ("G", &[0.5, 2.0]),
    ("G", &[1.0, 1.0]),
    ("G", &[2e5, 3.0]),
    ("B", &[0.5, 0.5]),
    ("B", &[2.0, 5.0]),
    ("B", &[3e5, 200.0]),
    ("L", &[0.0, 0.5]),
    ("L", &[-3.0, 5.0]),
    ("W", &[0.8, 3.0]),
    ("W", &[1000.0, 2.0]),
];

const DISCRETAS: &[(&str, &[f64])] = &[
    ("Bin", &[10.0, 0.3]),
    ("Bin", &[10.0, 0.0]),
    ("Bin", &[10.0, 1.0]),
    ("Bin", &[1000.0, 0.999]),
    ("P", &[0.01]),
    ("P", &[4.0]),
    ("P", &[900.0]),
    ("Geo", &[0.2]),
    ("Geo", &[1.0]),
    ("Geo", &[0.01]),
    ("BN", &[3.0, 0.4]),
    ("BN", &[200.0, 0.5]),
    ("BN", &[2.0, 1.0]),
    ("H", &[50.0, 10.0, 5.0]),
    ("H", &[50.0, 45.0, 20.0]),
    ("H", &[50.0, 50.0, 5.0]),
    ("H", &[1000.0, 400.0, 100.0]),
];

fn nova(caso: &(&str, &[f64])) -> Distribuicao {
    Distribuicao::nova(caso.0, caso.1).unwrap()
}

// --------------------------------------------------------------- contínuas

#[test]
fn quantil_continuo_vai_e_volta() {
    for caso in CONTINUAS {
        let d = nova(caso);
        for p in [
            1e-100,
            1e-20,
            0.001,
            0.25,
            0.499_999_9,
            0.5,
            0.500_000_1,
            0.75,
            0.999_999,
        ] {
            // Fora dos números que cabem, a recusa também vale.
            if let Ok(x) = d.quantil(p) {
                volta(
                    &d,
                    x,
                    d.caudas(x).unwrap().ate,
                    p,
                    &format!("{caso:?} p {p}"),
                );
            }
            if let Ok(x) = d.quantil_superior(p) {
                let contexto = format!("{caso:?} q {p}");
                volta(&d, x, d.caudas(x).unwrap().acima, p, &contexto);
            }
        }
    }
}

/// O erro de x que explica a diferença em p não passa de 1e−12 de x, mais o que
/// a própria cauda arredonda.
fn volta(d: &Distribuicao, x: f64, obtida: f64, p: f64, contexto: &str) {
    let folga = d.densidade(x) * x.abs() * 1e-12 + p * 1e-12;
    assert!(
        (obtida - p).abs() <= folga,
        "{contexto}: x {x:e}, volta {obtida:e}"
    );
}

/// R 4.6: `qnorm(1e-300)`, `qnorm(1e-20, lower = FALSE)`, `qt(1e-20, 3)`, e a
/// Cauchy, cuja cauda é 1/(πx).
#[test]
fn quantis_extremos() {
    let d = |id, p: &[f64]| Distribuicao::nova(id, p).unwrap();
    let normal = d("N", &[0.0, 1.0]);
    perto(
        normal.quantil(1e-300).unwrap(),
        -37.047_096_299_361_2,
        1e-13,
        "N",
    );
    perto(
        normal.quantil_superior(1e-20).unwrap(),
        9.262_340_089_798_408,
        1e-13,
        "N",
    );
    let cauchy = d("t", &[1.0]);
    let x = cauchy.quantil_superior(1e-290).unwrap();
    perto(x, 1e290 / std::f64::consts::PI, 1e-12, "Cauchy");
    // Perto de 1/2: P(0 < T ≤ x) = atan(x)/π.
    let x = cauchy.quantil(0.500_000_000_1).unwrap();
    perto(x, 1e-10 * std::f64::consts::PI, 1e-12, "Cauchy no meio");
    let expoente = d("E", &[1.0]).quantil(1e-250).unwrap();
    perto(expoente, 1e-250, 1e-13, "E");
    assert_eq!(normal.quantil(0.5), Ok(0.0));
    assert!(d("t", &[0.1]).quantil(1e-300).is_err());
    assert!(d("Q", &[0.1]).quantil(1e-300).is_err());
}

/// Valores calculados à parte com 60 algarismos, em pontos onde o R perde os
/// dele ou onde x − μ e 1 − x cancelam.
#[test]
fn valores_com_60_algarismos() {
    for (id, parametros, x, esperado) in [
        (
            "Q",
            &[754_544.0][..],
            778_821.475_549,
            2.912_239_829_899_766e-87,
        ),
        (
            "N",
            &[-122.02, 0.001_475],
            -121.967_414_742,
            2.747_732_759_417_154e-274,
        ),
        (
            "B",
            &[274_508.0, 0.431_798],
            0.999_999_999_997,
            383_294_042.809_773_25,
        ),
        (
            "F",
            &[173_851.0, 3.158_63],
            1.268_385_719_37e76,
            1.172_571_513_003_827_6e-196,
        ),
        ("P", &[8765.8], 11_718.0, 3.139_660_805_930_302e-198),
        (
            "H",
            &[269_640.0, 184_332.0, 228_432.0],
            153_441.0,
            1.740_852_673_680_006e-223,
        ),
        (
            "Bin",
            &[608_666.0, 0.562_29],
            335_711.0,
            1.584_020_461_618_739e-65,
        ),
    ] {
        let d = Distribuicao::nova(id, parametros).unwrap();
        perto(d.densidade(x), esperado, 1e-12, id);
    }
}

#[test]
fn caudas_somam_um_e_nao_descem() {
    for caso in CONTINUAS {
        let d = nova(caso);
        let mut antes = 0.0;
        for i in 1..200 {
            let x = d.quantil(f64::from(i) / 200.0).unwrap();
            for x in [x, x + x.abs() * 1e-13] {
                let c = d.caudas(x).unwrap();
                assert!((c.ate + c.acima - 1.0).abs() <= 1e-15, "{caso:?} {x}");
                assert!(c.ate >= antes * (1.0 - 1e-12), "{caso:?} {x}");
                antes = c.ate;
            }
        }
    }
}

/// No centro de uma lei simétrica as duas caudas são 0,5 exato. O quantil só cai
/// bem ali em alguns sistemas, então o teste de cima pode não passar por aqui.
#[test]
fn centro_da_beta_simetrica_e_meio() {
    for forma in [0.1, 0.5, 1.0, 1.5, 7.0, 200.0, 5e5] {
        let f = Distribuicao::nova("F", &[2.0 * forma, 2.0 * forma])
            .unwrap()
            .caudas(1.0)
            .unwrap();
        assert_eq!((f.ate, f.acima), (0.5, 0.5), "F, {forma}");
        let beta = Distribuicao::nova("B", &[forma, forma])
            .unwrap()
            .caudas(0.5)
            .unwrap();
        assert_eq!((beta.ate, beta.acima), (0.5, 0.5), "beta, {forma}");
    }
}

/// A acumulada é a integral da densidade: Simpson entre quantis do miolo.
#[test]
fn densidade_integra_na_acumulada() {
    for caso in CONTINUAS {
        let d = nova(caso);
        let (a, b) = (d.quantil(0.3).unwrap(), d.quantil(0.7).unwrap());
        let n = 20_000;
        let h = (b - a) / f64::from(n);
        let soma: f64 = (0..=n)
            .map(|i| {
                let peso = match i {
                    0 => 1.0,
                    i if i == n => 1.0,
                    i if i % 2 == 1 => 4.0,
                    _ => 2.0,
                };
                peso * d.densidade(a + h * f64::from(i))
            })
            .sum();
        perto(soma * h / 3.0, 0.4, 1e-8, &format!("{caso:?}"));
    }
}

#[test]
fn faixa_estreita_nao_perde_algarismos() {
    let faixa = |id, p: &[f64], a, b| {
        let d = Distribuicao::nova(id, p).unwrap();
        d.probabilidade(Evento::Entre(a, b)).unwrap().p
    };
    let e = std::f64::consts::E;
    let h = 1e-9;
    // φ(1)·h·(1 − h/2), e⁻¹·(1 − e⁻ʰ), h/3.
    let normal = 0.241_970_724_519_143_37 * h * (1.0 - h / 2.0);
    perto(faixa("N", &[0.0, 1.0], 1.0, 1.0 + h), normal, 1e-13, "N");
    let exponencial = h * (1.0 - h / 2.0) / e;
    perto(
        faixa("E", &[1.0], 1.0, 1.000_000_001),
        exponencial,
        1e-13,
        "E",
    );
    perto(
        faixa("U", &[0.0, 3.0], 1.0, 1.000_000_001),
        h / 3.0,
        1e-15,
        "U",
    );
    // Um valor só, na cauda e no meio.
    for (id, p, k) in [
        ("Bin", &[1000.0, 0.5][..], 620.0),
        ("P", &[1e6], 1e6),
        ("BN", &[200.0, 0.5], 420.0),
        ("Geo", &[1e-6], 70_000.0),
        ("H", &[1000.0, 400.0, 100.0], 40.0),
    ] {
        let d = Distribuicao::nova(id, p).unwrap();
        perto(faixa(id, p, k, k), d.densidade(k), 1e-12, id);
    }
}

#[test]
fn a_ate_b_e_o_contrario_somam_um() {
    for caso in CONTINUAS.iter().chain(DISCRETAS) {
        let d = nova(caso);
        for (p, q) in [(0.01, 0.02), (0.2, 0.7), (0.5, 0.500_1), (0.9, 0.99)] {
            let evento = Evento::Entre(d.quantil(p).unwrap(), d.quantil(q).unwrap());
            let c = d.probabilidade(evento).unwrap();
            let soma = c.p + c.complemento;
            assert!((soma - 1.0).abs() <= 1e-12, "{caso:?} {evento:?}: {soma}");
        }
    }
    let d = Distribuicao::nova("N", &[0.0, 1.0]).unwrap();
    assert!(d.probabilidade(Evento::Entre(2.0, 1.0)).is_err());
    assert_eq!(d.probabilidade(Evento::Entre(1.0, 1.0)).unwrap().p, 0.0);
}

#[test]
fn diferenca_decimal() {
    for (a, b, esperado) in [
        (1.000_000_001, 1.0, 1e-9),
        (1.0, 0.999_999_9, 1e-7),
        (0.3, 0.1, 0.2),
        (1e300, 1e-300, 1e300),
        (-122.02, -121.967_414_742, -0.052_585_258),
        (5.0, 5.0, 0.0),
    ] {
        assert_eq!(diferenca(a, b), esperado, "{a} − {b}");
    }
}

// --------------------------------------------------------------- discretas

/// Os valores com alguma probabilidade visível, a partir do menor.
fn valores(d: &Distribuicao) -> Vec<f64> {
    let (min, max) = d.suporte();
    let ate = d.quantil_superior(1e-18).unwrap().min(max);
    (0..=(ate - min) as u32)
        .map(|i| min + f64::from(i))
        .collect()
}

/// Cada acumulada contra a soma das probabilidades, dos dois lados.
#[test]
fn acumulada_discreta_e_a_soma() {
    for caso in DISCRETAS {
        let d = nova(caso);
        let valores = valores(&d);
        let mut soma = 0.0;
        for k in &valores {
            soma += d.densidade(*k);
            if soma < 1e-300 {
                continue;
            }
            perto(
                d.caudas(*k).unwrap().ate,
                soma,
                1e-12,
                &format!("{caso:?} {k}"),
            );
        }
        let mut soma = 0.0;
        for k in valores.iter().rev() {
            soma += d.densidade(*k);
            // O que ficou além do último valor conta só no começo da soma.
            if soma > 1e-5 {
                let acima = d.caudas(k - 1.0).unwrap().acima;
                perto(acima, soma, 1e-11, &format!("{caso:?} {k}"));
            }
        }
    }
}

#[test]
fn menor_e_menor_ou_igual_sao_diferentes() {
    for caso in DISCRETAS {
        let d = nova(caso);
        let p = |e| d.probabilidade(e).unwrap().p;
        for k in valores(&d).into_iter().step_by(3).take(60) {
            let contexto = format!("{caso:?} {k}");
            let junto = p(Evento::Menor(k)) + d.densidade(k);
            perto(p(Evento::Ate(k)), junto, 1e-12, &contexto);
            assert_eq!(p(Evento::Menor(k + 1.0)), p(Evento::Ate(k)), "{contexto}");
            assert_eq!(
                p(Evento::AoMenos(k + 1.0)),
                p(Evento::Maior(k)),
                "{contexto}"
            );
            // Entre dois inteiros, os quatro eventos param no mesmo lugar.
            let meio = k + 0.5;
            assert_eq!(p(Evento::Ate(meio)), p(Evento::Ate(k)), "{contexto}");
            assert_eq!(p(Evento::Menor(meio)), p(Evento::Ate(k)), "{contexto}");
            assert_eq!(p(Evento::AoMenos(meio)), p(Evento::Maior(k)), "{contexto}");
            assert_eq!(p(Evento::Entre(k + 0.2, k + 0.8)), 0.0, "{contexto}");
            assert_eq!(d.densidade(meio), 0.0, "{contexto}");
        }
        let (min, _) = d.suporte();
        assert_eq!(p(Evento::Ate(min - 0.5)), 0.0);
        assert_eq!(p(Evento::AoMenos(min)), 1.0);
        assert_eq!(p(Evento::Maior(min - 1.0)), 1.0);
        assert_eq!(p(Evento::Maior(1e15)), 0.0);
    }
}

/// O menor k com P(X ≤ k) ≥ p, também quando p é exatamente uma acumulada.
#[test]
fn quantil_discreto_e_o_menor() {
    for caso in DISCRETAS {
        let d = nova(caso);
        let (min, max) = d.suporte();
        for p in [1e-200, 0.01, 0.3, 0.5, 0.77, 0.999] {
            let k = d.quantil(p).unwrap();
            assert!(d.caudas(k).unwrap().ate >= p, "{caso:?} {p}");
            assert!(
                k == min || d.caudas(k - 1.0).unwrap().ate < p,
                "{caso:?} {p}"
            );
            let k = d.quantil_superior(p).unwrap();
            assert!(d.caudas(k).unwrap().acima <= p, "{caso:?} q {p}");
            assert!(
                k == min || d.caudas(k - 1.0).unwrap().acima > p,
                "{caso:?} q {p}"
            );
        }
        for k in valores(&d).into_iter().step_by(2).take(60) {
            let c = d.caudas(k).unwrap();
            if k < max && d.densidade(k) > 1e-9 && c.acima > 1e-9 {
                assert_eq!(d.quantil(c.ate), Ok(k), "{caso:?}");
                assert_eq!(d.quantil_superior(c.acima), Ok(k), "{caso:?}");
            }
        }
    }
    let d = Distribuicao::nova("Bin", &[10.0, 0.3]).unwrap();
    assert_eq!(d.quantil(0.649_610_718_4), Ok(3.0));
    assert_eq!(d.quantil(0.649_610_718_5), Ok(4.0));
    assert_eq!(d.quantil_superior(0.350_389_281_6), Ok(3.0));
}

// ----------------------------------------------------------------- momentos

#[test]
fn momentos_que_nao_existem() {
    let m = |id, p: &[f64]| Distribuicao::nova(id, p).unwrap().momentos();
    assert_eq!(m("t", &[1.0]).media, Momento::NaoExiste);
    assert_eq!(m("t", &[1.0]).desvio, Momento::NaoExiste);
    assert_eq!(m("t", &[1.5]).media, Momento::Valor(0.0));
    assert_eq!(m("t", &[2.0]).desvio, Momento::Infinito);
    assert_eq!(m("t", &[4.0]).variancia, Momento::Valor(2.0));
    assert_eq!(m("F", &[3.0, 2.0]).media, Momento::Infinito);
    assert_eq!(m("F", &[3.0, 2.0]).desvio, Momento::NaoExiste);
    assert_eq!(m("F", &[3.0, 4.0]).media, Momento::Valor(2.0));
    assert_eq!(m("F", &[3.0, 4.0]).desvio, Momento::Infinito);
}

/// Média e variância contra a soma sobre todos os valores.
#[test]
fn momentos_das_discretas_pela_soma() {
    for caso in DISCRETAS {
        let d = nova(caso);
        let valores = valores(&d);
        let soma = |f: &dyn Fn(f64) -> f64| -> f64 {
            valores.iter().map(|k| f(*k) * d.densidade(*k)).sum()
        };
        let media = soma(&|k| k);
        let variancia = soma(&|k| (k - media) * (k - media));
        let m = d.momentos();
        for (momento, esperado) in [(m.media, media), (m.variancia, variancia)] {
            let Momento::Valor(v) = momento else {
                panic!("{caso:?} {m:?}");
            };
            assert!(
                (v - esperado).abs() <= 1e-9 * (1.0 + v),
                "{caso:?} {v} {esperado}"
            );
        }
    }
}

/// Variância da Weibull com k grande: (π²/6)/k² no limite, com a correção
/// seguinte, −2·(γπ²/6 + ζ(3))/k³ (série de ln Γ, DLMF 5.7.3).
#[test]
fn variancia_da_weibull_nao_cancela() {
    let d = Distribuicao::nova("W", &[1000.0, 1.0]).unwrap();
    let Momento::Valor(v) = d.momentos().variancia else {
        panic!("sem variância");
    };
    let (seis, zeta3, gama) = (
        std::f64::consts::PI.powi(2) / 6.0,
        1.202_056_903_159_594_2,
        std::f64::consts::EULER_GAMMA,
    );
    let z: f64 = 1e-3;
    let esperado = z * z * (seis - 2.0 * z * (zeta3 + gama * seis));
    perto(v, esperado, 1e-4, "Weibull");
}

// ------------------------------------------------------------------ limites

#[test]
fn parametro_fora_do_limite_diz_a_regra() {
    for (id, parametros, trecho) in [
        ("N", &[0.0, 0.0][..], "σ precisa ser maior que zero"),
        ("N", &[1e20, 1.0], "pelo menos 10000000000"),
        ("t", &[-1.0], "ν precisa ser maior que zero"),
        ("t", &[1e7], "entre 0,1 e 1000000"),
        ("U", &[1.0, 1.0], "máximo precisa ser maior que o mínimo"),
        ("Bin", &[2.5, 0.5], "inteiro de 1 a 1000000"),
        ("Bin", &[10.0, 1.5], "p precisa estar entre 0 e 1"),
        ("Geo", &[0.0], "p precisa ser maior que zero"),
        ("BN", &[0.0, 0.5], "r precisa ser um inteiro"),
        (
            "H",
            &[50.0, 51.0, 5.0],
            "K precisa ser um inteiro de 0 a 50",
        ),
        (
            "H",
            &[50.0, 10.0, 51.0],
            "n precisa ser um inteiro de 1 a 50",
        ),
        ("X", &[1.0], "Escolha"),
        ("N", &[1.0], "Escolha"),
        ("N", &[f64::NAN, 1.0], "entre"),
    ] {
        let Err(Erro(mensagem)) = Distribuicao::nova(id, parametros) else {
            panic!("{id} {parametros:?} foi aceito");
        };
        assert!(mensagem.contains(trecho), "{id} {parametros:?}: {mensagem}");
    }
    let d = Distribuicao::nova("N", &[0.0, 1.0]).unwrap();
    for p in [0.0, 1.0, -0.1, 1.5, f64::NAN, 1e-301] {
        assert!(d.quantil(p).is_err(), "{p}");
        assert!(d.quantil_superior(p).is_err(), "{p}");
    }
}

// ------------------------------------------------------------------ o modo

fn calcular(tecla: &str, opcao: &str, valores: &[&str]) -> Result<Saida, Erro> {
    let campos = Probabilidade.campos(tecla, opcao);
    assert_eq!(campos.len(), valores.len(), "{tecla} {opcao}");
    Probabilidade.calcular(&Entrada {
        tecla: tecla.to_owned(),
        opcao: opcao.to_owned(),
        campos: campos
            .into_iter()
            .zip(valores)
            .map(|(campo, valor)| (campo.id, (*valor).to_owned()))
            .collect(),
        ..Entrada::default()
    })
}

fn visor(saida: &Saida) -> (&str, Option<f64>) {
    match &saida.resultado {
        Resultado::Numero { texto, valor } => (texto, *valor),
        outro => panic!("{outro:?}"),
    }
}

#[test]
fn linha_e_visor() {
    for (tecla, opcao, valores, linha, texto) in [
        (
            "N",
            "",
            &["0", "1", "1,96"][..],
            "P(X > 1,96), X ~ N(0; 1)",
            "0,02499789515",
        ),
        (
            "N",
            ">",
            &["0", "1", "8"],
            "P(X > 8), X ~ N(0; 1)",
            "6,220960574e−16",
        ),
        (
            "N",
            "<",
            &["100", "15", "130"],
            "P(X < 130), X ~ N(100; 15²)",
            "0,9772498681",
        ),
        (
            "Bin",
            ">=",
            &["10", "0,3", "3"],
            "P(X ≥ 3), X ~ Bin(10; 0,3)",
            "0,6172172136",
        ),
        (
            "Bin",
            ">",
            &["10", "0,3", "3"],
            "P(X > 3), X ~ Bin(10; 0,3)",
            "0,3503892816",
        ),
        (
            "P",
            "in",
            &["4", "2", "3"],
            "P(2 ≤ X ≤ 3), X ~ Poi(4)",
            "0,3418919259",
        ),
        (
            "Q",
            "q<=",
            &["5", "0,95"],
            "P(X ≤ x) = 0,95, X ~ χ²(5)",
            "11,07049769",
        ),
        (
            "N",
            "q>",
            &["0", "1", "0,025"],
            "P(X > x) = 0,025, X ~ N(0; 1)",
            "1,959963985",
        ),
        (
            "N",
            ">",
            &["0", "1", "50"],
            "P(X > 50), X ~ N(0; 1)",
            "< 1e−307",
        ),
        ("E", "<=", &["1", "−2"], "P(X ≤ −2), X ~ Exp(1)", "0"),
    ] {
        let saida = calcular(tecla, opcao, valores).unwrap();
        assert_eq!(saida.linha, linha);
        assert_eq!(visor(&saida).0, texto, "{linha}");
        assert_eq!(saida.fatos.len(), 4, "{linha}");
    }
    // Pequeno demais para um `f64` não vira zero na memória; zero de verdade, sim.
    assert_eq!(
        visor(&calcular("N", ">", &["0", "1", "50"]).unwrap()).1,
        None
    );
    assert_eq!(
        visor(&calcular("E", "<=", &["1", "−2"]).unwrap()).1,
        Some(0.0)
    );
}

#[test]
fn passos_da_normal() {
    let saida = calcular("N", ">", &["100", "15", "130"]).unwrap();
    let contas: Vec<&str> = saida.passos.iter().map(|p| p.conta.as_str()).collect();
    assert_eq!(
        contas,
        [
            "z = (130 − 100) / 15 = 2",
            "1 − Φ(2) = 1 − 0,977249868052 = 0,02275013195"
        ]
    );
    let saida = calcular("N", "q<=", &["1000000", "0,001", "0,95"]).unwrap();
    assert_eq!(saida.passos[0].conta, "z = Φ⁻¹(0,95) = 1,644853627");
}

/// Com x muito maior que o desvio, dez algarismos mudariam a probabilidade.
#[test]
fn quantil_mostra_x_na_escala_do_desvio() {
    let x = |tecla: &str, opcao: &str, campos: &[&str]| {
        let saida = calcular(tecla, opcao, campos).unwrap();
        let Resultado::Numero { texto, .. } = saida.resultado else {
            panic!("{tecla} sem número");
        };
        let confira = &saida.passos.last().unwrap().conta;
        assert!(
            confira.contains(&format!(" {texto})")),
            "{confira}: {texto}"
        );
        texto
    };
    // z de 0,975 é 1,959963984540054.
    assert_eq!(
        x("N", "q<=", &["1000000", "0,001", "0,975"]),
        "1000000,00195996"
    );
    assert_eq!(
        x("N", "q>", &["-1000000", "0,001", "0,975"]),
        "-1000000,00195996".replace('-', "−")
    );
    assert_eq!(x("N", "q<=", &["100", "15", "0,975"]), "129,3994598");
    // e^y multiplica por 50 o erro relativo de y = 50: o 15º algarismo não é certo
    // e não aparece. Com 90 dígitos, x = 5,19487732961917655…e21.
    assert_eq!(
        x("L", "q<=", &["50", "0,001", "0,975"]),
        "5,194877329619e21"
    );
}

#[test]
fn as_teclas_de_opcao() {
    for (tecla, de, para) in [
        ("<=", ">", Some("<=")),
        ("<=", "q>", Some("q<=")),
        (">", "q<=", Some("q>")),
        ("<", "q<=", Some("<")),
        (">=", "q>", Some(">=")),
        ("in", "q>", Some("in")),
        ("compl", "", Some("<=")),
        ("compl", "<=", Some(">")),
        ("compl", "<", Some(">=")),
        ("compl", ">=", Some("<")),
        ("compl", "q<=", Some("q>")),
        ("compl", "q>", Some("q<=")),
        ("compl", "in", None),
        ("quantil", ">", Some("q>")),
        ("quantil", ">=", Some("q>")),
        ("quantil", "<=", Some("q<=")),
        ("quantil", "<", Some("q<=")),
        ("quantil", "in", Some("q<=")),
        ("quantil", "q<=", Some("<=")),
        ("quantil", "q>", Some(">")),
        ("nada", ">", None),
    ] {
        assert_eq!(Probabilidade.troca(tecla, de), para, "{tecla} em {de}");
    }
    assert!(Probabilidade.acende("quantil", "q>") && Probabilidade.acende(">", "q>"));
    assert!(Probabilidade.acende(">", "") && !Probabilidade.acende("quantil", ">"));
    assert!(!Probabilidade.acende("compl", ">"));
}

/// Os campos guardam o valor por distribuição, e a e b abrem na cauda de cima.
#[test]
fn valores_iniciais() {
    let mut ids = std::collections::HashSet::new();
    for tecla in Probabilidade.teclas() {
        if tecla.acao == Acao::Opcao {
            continue;
        }
        let campos = Probabilidade.campos(tecla.id, "in");
        assert!(
            campos.iter().all(|c| ids.insert(c.id.clone())),
            "{}",
            tecla.id
        );
        let numeros: Vec<f64> = campos
            .iter()
            .map(|c| nucleo::formato::ler_numero("x", &c.padrao).unwrap())
            .collect();
        let (parametros, ab) = numeros.split_at(numeros.len() - 2);
        assert!(ab[0] < ab[1]);
        if tecla.id != "N" {
            let d = Distribuicao::nova(tecla.id, parametros).unwrap();
            let acumuladas = [ab[0], ab[1]].map(|x| d.caudas(x).unwrap().ate);
            assert!(
                (0.7..0.96).contains(&acumuladas[0]),
                "{} {acumuladas:?}",
                tecla.id
            );
            assert!(
                (0.94..0.999).contains(&acumuladas[1]),
                "{} {acumuladas:?}",
                tecla.id
            );
        }
    }
}

#[test]
fn grafico_da_curva() {
    let curva =
        |tecla, opcao, valores: &[&str]| match calcular(tecla, opcao, valores).unwrap().grafico {
            Some(Grafico::Curva { pontos, destaque }) => (pontos, destaque),
            outro => panic!("{outro:?}"),
        };
    let (pontos, destaque) = curva("N", "in", &["0", "1", "−1", "1,96"]);
    assert!((200..=300).contains(&pontos.len()));
    assert_eq!(destaque[0], (-1.0, 0.241_970_724_519_143_37));
    assert_eq!(destaque[destaque.len() - 1].0, 1.96);
    // O pico está na curva.
    assert!(
        pontos
            .iter()
            .any(|p| (p.1 - 0.398_942_280_401_432_7).abs() < 1e-9)
    );
    assert!(curva("N", ">", &["0", "1", "9"]).1.is_empty());
    let (pontos, destaque) = curva("N", "<=", &["0", "1", "9"]);
    assert_eq!((pontos[0], pontos.len()), (destaque[0], destaque.len()));
    // Densidade infinita em zero: cortada, e o resto continua legível.
    for (tecla, valores) in [
        ("G", &["0,5", "1", "1"][..]),
        ("Q", &["1", "1"]),
        ("B", &["0,5", "0,5", "0,3"]),
        ("W", &["0,5", "1", "1"]),
    ] {
        let (pontos, _) = curva(tecla, ">", valores);
        let topo = pontos.iter().fold(0.0, |m: f64, p| m.max(p.1));
        let meio = pontos[pontos.len() / 4].1;
        assert!(topo < 100.0 * meio, "{tecla}: {topo} e {meio}");
        assert_eq!(pontos[0].1, topo, "{tecla}");
    }
}

#[test]
fn grafico_das_barras() {
    let barras =
        |tecla, opcao, valores: &[&str]| match calcular(tecla, opcao, valores).unwrap().grafico {
            Some(Grafico::Barras { barras, destaque }) => (barras, destaque),
            outro => panic!("{outro:?}"),
        };
    for (id, valores) in [
        ("Bin", &["10", "0,3", "4"][..]),
        ("Bin", &["1000000", "0,5", "500100"]),
        ("P", &["1000000", "1000100"]),
        ("Geo", &["0,000001", "8"]),
        ("H", &["1000", "400", "100", "41"]),
    ] {
        let numeros: Vec<f64> = valores
            .iter()
            .map(|v| v.replace(',', ".").parse().unwrap())
            .collect();
        let (a, parametros) = numeros.split_last().unwrap();
        let d = Distribuicao::nova(id, parametros).unwrap();
        let (fora, dentro) = barras(id, ">", valores);
        assert!(fora.len() + dentro.len() <= 120, "{id}");
        assert!(fora.iter().all(|b| b.0 <= *a) && dentro.iter().all(|b| b.0 > *a));
        assert!(fora.iter().chain(&dentro).all(|b| b.1 == d.densidade(b.0)));
    }
    // Um valor só, no meio de mil: a barra dele aparece.
    let (_, dentro) = barras("P", "in", &["1000000", "1000100", "1000100"]);
    assert_eq!(dentro.len(), 1);
}
