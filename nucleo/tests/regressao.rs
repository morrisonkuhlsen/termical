//! Modo Regressão: conferência por outra via, bordas e algarismos do visor.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::excessive_precision,
    clippy::unreadable_literal
)]

use nucleo::modo::{Entrada, Erro, Grafico, Modo, Resultado, Saida};
use nucleo::modos::regressao::Regressao;
use nucleo::referencia::numerico;

const TECLAS: [&str; 10] = [
    "r", "b1", "b0", "r2", "prever", "cov", "rs", "se", "tb", "pb",
];

/// Pares x₁ y₁ x₂ y₂ … sorteados em R 4.6.2 (`set.seed(4)`), o x da previsão e o
/// que `lm`, `cor`, `cov` e `pt` dão, na ordem r b1 b0 r2 cov rs se tb pb prever.
/// O primeiro tem empates em x e em y. O último, com x perto de 1e6, foi refeito
/// em Julia com `Rational{BigInt}`: o `lm` perde algarismos ali. Dele, só ρ e a
/// cauda de t vieram do R.
const PARES: [(&[f64], f64, [f64; 10]); 4] = [
    (
        &[
            4.0, 3.0, 9.0, 4.0, 5.0, 1.0, 7.0, 4.0, 9.0, 4.0, 2.0, -1.0, 9.0, 4.0, 1.0, -1.0, 2.0,
            2.0, 3.0, 2.0, 5.0, 3.0, 8.0, 3.0, 7.0, 4.0, 7.0, 4.0, 2.0, 0.0, 8.0, 4.0, 3.0, 1.0,
            5.0, 4.0, 8.0, 5.0, 3.0, 1.0,
        ],
        12.0,
        [
            0.8520993509406294,
            0.5702596940590539,
            -0.5008893632159385,
            0.7260733038734417,
            4.218421052631579,
            0.8476857440074868,
            0.9787658192610291,
            6.907315721774797,
            1.8561886766406831e-06,
            6.342226965492708,
        ],
    ),
    (
        &[
            0.81, 2.17, 4.57, -6.89, -2.48, 8.24, -2.63, 7.78, -2.28, 5.65, -0.53, 4.92, -1.37,
            6.27, -3.41, 9.05, 1.2, -0.98, 4.7, -6.87, -4.47, 12.72, -1.32, 6.08, 2.16, -1.39,
            3.35, -5.04, -2.3, 8.57,
        ],
        -7.5,
        [
            -0.9894481927789542,
            -2.1024731556412384,
            2.7913404918290032,
            0.9790077261935386,
            -17.864614285714286,
            -0.9714285714285712,
            0.9313031563604571,
            -24.622661495973386,
            2.716435497572256e-12,
            18.55988915913829,
        ],
    ),
    (
        &[
            1.0, 10.05, 2.0, 13.04, 3.0, 15.96, 4.0, 19.03, 5.0, 21.96, 6.0, 24.98, 7.0, 27.94,
            8.0, 31.02, 9.0, 33.97, 10.0, 37.05, 11.0, 40.04, 12.0, 42.96, 13.0, 46.08, 14.0,
            49.07, 15.0, 51.98, 16.0, 55.03, 17.0, 57.96, 18.0, 60.96, 19.0, 63.9, 20.0, 67.05,
            21.0, 70.02, 22.0, 73.02, 23.0, 75.95, 24.0, 78.93, 25.0, 82.05, 26.0, 84.92, 27.0,
            88.0, 28.0, 90.96, 29.0, 93.99, 30.0, 96.99, 31.0, 100.09, 32.0, 102.98, 33.0, 105.97,
            34.0, 108.89, 35.0, 112.08, 36.0, 115.0, 37.0, 117.98, 38.0, 121.03, 39.0, 123.96,
            40.0, 126.94,
        ],
        100.0,
        [
            0.9999989882604909,
            2.9993058161350836,
            7.008730769230777,
            0.9999979765220055,
            409.9051282051282,
            0.9999999999999998,
            0.05052917856879512,
            4333.533079438486,
            8.415172808674272e-110,
            306.93931238273916,
        ],
    ),
    (
        &[
            1000000.153,
            0.402,
            1000000.303,
            0.78,
            1000000.528,
            1.333,
            1000000.416,
            1.031,
            1000000.649,
            1.588,
            1000000.375,
            0.937,
            1000000.052,
            0.158,
            1000000.053,
            0.072,
            1000000.971,
            2.41,
            1000000.311,
            0.745,
            1000000.237,
            0.548,
            1000000.163,
            0.481,
        ],
        1000000.25,
        [
            0.9984552665817207,
            2.471553384026668,
            -2.471553377585943e6,
            0.9969129193647748,
            0.1750279772727273,
            0.9860139860139862,
            0.038386671117368265,
            56.8269863787246,
            6.9087555779101097e-14,
            0.6243290709953088,
        ],
    ),
];

/// Tabela com um par por linha: `"1 2; 3 4"`.
fn calcula_em(tecla: &str, x0: &str, lista: &str) -> Result<Saida, Erro> {
    Regressao.calcular(&Entrada {
        tecla: tecla.to_owned(),
        campos: vec![("x0".to_owned(), x0.to_owned())],
        lista: lista.replace("; ", "\n"),
        ..Entrada::default()
    })
}

fn calcula(tecla: &str, lista: &str) -> Result<Saida, Erro> {
    calcula_em(tecla, "1", lista)
}

fn visor(tecla: &str, lista: &str) -> (String, Option<f64>) {
    match calcula(tecla, lista).unwrap().resultado {
        Resultado::Numero { texto, valor } => (texto, valor),
        outro => panic!("{outro:?}"),
    }
}

fn texto(tecla: &str, lista: &str) -> String {
    visor(tecla, lista).0
}

fn erro(tecla: &str, lista: &str) -> String {
    calcula(tecla, lista).unwrap_err().0
}

fn valor(funcao: &str, args: &[f64]) -> f64 {
    numerico(funcao, args).unwrap().unwrap()[0]
}

fn perto(obtido: f64, esperado: f64, tolerancia: f64, contexto: &str) {
    let folga = tolerancia * esperado.abs().max(f64::MIN_POSITIVE);
    assert!(
        (obtido - esperado).abs() <= folga,
        "{contexto}: {obtido:e}, esperado {esperado:e}"
    );
}

#[test]
fn pares_conferidos_em_r_e_julia() {
    let ids = ["r", "b1", "b0", "r2", "cov", "rs", "se", "tb", "pb"];
    for (pares, novo, esperados) in PARES {
        for (id, esperado) in ids.iter().zip(esperados) {
            perto(valor(&format!("reg.{id}"), pares), esperado, 1e-10, id);
        }
        let mut args = vec![novo];
        args.extend(pares);
        perto(valor("reg.prever", &args), esperados[9], 1e-10, "prever");
    }
}

/// y = 3x − 1 exato: sem o cuidado, a soma dos resíduos sairia ruído ou negativa.
#[test]
fn ajuste_perfeito() {
    let retas = [
        "0,1 −0,7; 0,2 −0,4; 0,3 −0,1; 0,7 1,1",
        // y com a sobra de uma conta em `f64`.
        "0,1 0,30000000000000004; 0,2 0,6000000000000001; 0,3 0,8999999999999999; 0,7 2,0999999999999996",
    ];
    for lista in retas {
        assert_eq!(visor("se", lista), ("0".to_owned(), Some(0.0)), "{lista}");
        assert_eq!(visor("r", lista), ("1".to_owned(), Some(1.0)));
        assert_eq!(texto("r2", lista), "1");
        assert_eq!(texto("b1", lista), "3");
        for tecla in ["tb", "pb"] {
            assert!(erro(tecla, lista).contains("na reta"), "{tecla}");
        }
        let fatos = calcula("r", lista).unwrap().fatos;
        assert_eq!(fatos[3].1, "não existe");
    }
    assert_eq!(texto("r", "1 3; 2 2; 3 1"), "−1");
}

/// Resíduos 1, −2 e 1 (vezes 1e−9) ao lado de y perto de 1e6: a conta em `f64`
/// não acharia nenhum. À mão: SQE = 6e−18, sₑ = √6·1e−9, Sxx = 2.
#[test]
fn quase_perfeito_tem_residuo_certo() {
    let lista = "1 1000001,000000001; 2 1000001,999999998; 3 1000003,000000001";
    assert_eq!(texto("se", lista), "2,449489743e−9");
    assert_eq!(texto("tb", lista), "577350269,2");
    // t de Cauchy: p = (2/π)·atan(1/t).
    let p = 2.0 / std::f64::consts::PI / (1e9 / 3.0_f64.sqrt());
    perto(visor("pb", lista).1.unwrap(), p, 1e-9, "p");
}

#[test]
fn bordas() {
    for tecla in TECLAS {
        assert!(erro(tecla, "").contains("vazia"), "{tecla}");
        assert!(
            erro(tecla, "1 2").contains("mais um") || tecla == "cov",
            "{tecla}"
        );
    }
    assert!(erro("cov", "1 2").contains("dois pares"));

    let dois = "1 2; 3 8";
    for (tecla, esperado) in [
        ("r", "1"),
        ("r2", "1"),
        ("rs", "1"),
        ("b1", "3"),
        ("b0", "−1"),
        ("cov", "6"),
        ("prever", "2"),
    ] {
        assert_eq!(texto(tecla, dois), esperado, "{tecla}");
    }
    for tecla in ["se", "tb", "pb"] {
        assert!(erro(tecla, dois).contains("três pares"), "{tecla}");
    }

    let x_fixo = "2 1; 2 5; 2 9";
    assert_eq!(texto("cov", x_fixo), "0");
    for tecla in TECLAS.iter().filter(|t| **t != "cov") {
        assert!(erro(tecla, x_fixo).contains("os x são iguais"), "{tecla}");
    }
    let Some(Grafico::Dispersao { pontos, reta }) = calcula("cov", x_fixo).unwrap().grafico else {
        panic!();
    };
    assert_eq!((pontos.len(), reta), (3, None));

    let y_fixo = "1 5; 2 5; 3 5";
    for (tecla, esperado) in [
        ("b1", "0"),
        ("b0", "5"),
        ("se", "0"),
        ("cov", "0"),
        ("prever", "5"),
    ] {
        assert_eq!(texto(tecla, y_fixo), esperado, "{tecla}");
    }
    for tecla in ["r", "r2", "rs", "tb", "pb"] {
        assert!(erro(tecla, y_fixo).contains("os y são iguais"), "{tecla}");
    }

    // Sem relação nenhuma: t = 0 e p = 1.
    let nada = "1 1; 2 2; 3 1";
    assert_eq!(texto("tb", nada), "0");
    assert_eq!(texto("pb", nada), "1");
}

#[test]
fn enormes_e_minusculos() {
    let enorme = "1e300 1e−300; 2e300 3e−300; 3e300 2e−300; 4e300 5e−300";
    let normal = "1 1; 2 3; 3 2; 4 5";
    for tecla in ["r", "r2", "rs", "tb", "pb"] {
        assert_eq!(visor(tecla, enorme), visor(tecla, normal), "{tecla}");
    }
    assert_eq!(visor("b1", enorme), ("1,1e−600".to_owned(), None));
    for tecla in TECLAS {
        for lista in [
            "−1e300 −1e300; 0 1e−300; 1e300 1e300",
            "1e−300 1e300; 2e−300 −1e300; 3e−300 1",
            "1 1; 2 2; 1,7e308 −1,7e308",
        ] {
            let saida = calcula(tecla, lista).unwrap();
            if let Resultado::Numero { valor, .. } = saida.resultado {
                assert!(valor.is_none_or(f64::is_finite), "{tecla} {lista}");
            }
        }
    }
}

/// p menor que o menor `f64` com todos os algarismos vira um limite, e não zero.
#[test]
fn p_minusculo() {
    let lista: Vec<String> = (0..200)
        .map(|k| format!("{k} {k},{}", if k % 2 == 0 { "0001" } else { "0002" }))
        .collect();
    assert_eq!(
        visor("pb", &lista.join("; ")),
        ("< 1e−307".to_owned(), None)
    );
}

#[test]
fn previsao() {
    let lista = "1 2,1; 2 3,9; 3 6,2; 4 7,8; 5 10,1";
    let em = |x0: &str| calcula_em("prever", x0, lista);
    let fora = em("6").unwrap();
    assert_eq!(fora.linha, "ŷ em x = 6");
    assert_eq!(fora.passos[2].conta, "0,05 + 1,99 · 6 = 11,99");
    assert!(fora.fatos.last().unwrap().1.contains("de 1 a 5"));
    assert_eq!(fora.fatos[0].1, "ŷ = 0,05 + 1,99x");
    assert_eq!(em("5").unwrap().fatos.len(), 4);
    assert!(em("").unwrap_err().0.contains("prever em x"));
    assert_eq!(Regressao.colunas("prever", ""), 2);
    assert_eq!(Regressao.campo_inicial("prever", ""), 2);
}

#[test]
fn lista_malformada() {
    assert!(erro("r", "1 2; 3").contains("linha 2"));
    assert!(erro("r", "1 2 3").contains("linha 1"));
    assert!(erro("r", "1 2; 3 b").contains("“y”"));
    let demais = vec!["1 2"; 1001].join("; ");
    assert!(erro("cov", &demais).contains("1000 linhas"));
}

/// Mil linhas com todos os algarismos que a memória traz.
#[test]
fn mil_linhas_sao_rapidas() {
    let lista: Vec<String> = (1..=1000)
        .map(|k| {
            let k = f64::from(k);
            format!("{} {}", k.sqrt(), k.ln() + (k * 7.0).sin()).replace('.', ",")
        })
        .collect();
    let lista = lista.join("; ");
    for tecla in TECLAS {
        let antes = std::time::Instant::now();
        calcula(tecla, &lista).unwrap();
        assert!(antes.elapsed().as_millis() < 500, "{tecla}");
    }
}
