//! Modo Dados: conferência por outra via, bordas e algarismos do visor.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::excessive_precision,
    clippy::unreadable_literal
)]

use nucleo::modo::{Entrada, Erro, Grafico, Modo, Resultado, Saida};
use nucleo::modos::dados::Dados;
use nucleo::referencia::numerico;

const TECLAS: [&str; 15] = [
    "m", "med", "mo", "s", "s2", "q1", "q3", "iq", "cv", "ep", "sp", "mg", "mh", "as", "cu",
];

/// Listas sorteadas em R 4.6.2 (`set.seed(4)`) e o que ele dá para elas, na ordem
/// m med s s2 q1 q3 iq cv ep sp as cu e, só com positivos, mg mh. Quartis por
/// `quantile(type = 7)`; `sd`, `var` e, para a forma, os momentos por `mean`.
const LISTAS: [(&[f64], &[f64]); 4] = [
    (
        &[
            -0.4, -9.51, 7.69, 4.15, 16.63, 5.27, -18.37, -5.56, 19.76, 18.32, 3.8, -2.81, 1.6,
            -3.54, -2.59, -0.97, 10.98, -3.53, -4.2, -6.4, 15.49, -1.02, 12.69,
        ],
        &[
            2.4991304347826087,
            -0.4,
            9.678475609236047,
            93.67289011857707,
            -3.535,
            9.335,
            12.870000000000001,
            3.8727372827492883,
            2.018101670625544,
            9.465735880828044,
            0.14209449276050498,
            -0.48715579452388136,
        ],
    ),
    (
        &[
            50.1, 13.0, 124.8, 49.2, 56.1, 137.8, 180.0, 177.7, 38.9, 221.9, 15.6, 25.7, 218.6,
            3.0, 61.1, 23.8, 107.6, 65.0,
        ],
        &[
            87.21666666666667,
            58.6,
            72.52611091673042,
            5260.036764705882,
            29.0,
            134.55,
            105.55000000000001,
            0.831562517677016,
            17.09456828076926,
            70.48271064594493,
            0.6826523296327012,
            -0.9168454023253938,
            55.224785022508684,
            25.15081537474959,
        ],
    ),
    (
        &[0.5, -0.1, -1.1, 0.6, 1.4, -1.6, 2.3, 1.5, -1.1, -0.6, -1.4],
        &[
            0.03636363636363632,
            -0.1,
            1.3192973336384237,
            1.7405454545454544,
            -1.1,
            1.0,
            2.1,
            36.2806766750567,
            0.39778311296317953,
            1.2579006517156976,
            0.32011454003904694,
            -1.2071809578300876,
        ],
    ),
    (
        &[
            5.993, 16.316, 12.138, 8.349, 9.79, 2.229, 27.479, 5.036, 7.197, 7.692, 24.888, 0.817,
            4.919, 2.871, 18.059, 2.098, 4.07, 1.959, 1.911, 43.589, 3.034, 0.26, 14.336, 84.119,
            5.901, 138.534, 5.961, 0.502, 104.952, 34.356,
        ],
        &[
            19.9785,
            6.595000000000001,
            32.796457394632284,
            1075.6076176379308,
            2.9117499999999996,
            17.623250000000002,
            14.711500000000003,
            1.6415875763762187,
            5.98778650709907,
            32.24521717066476,
            2.4647496386679535,
            5.2740288824415344,
            7.357499140398769,
            2.54935404703733,
        ],
    ),
];

fn calcula(tecla: &str, lista: &str) -> Result<Saida, Erro> {
    Dados.calcular(&Entrada {
        tecla: tecla.to_owned(),
        lista: lista.replace(' ', "\n"),
        ..Entrada::default()
    })
}

fn visor(tecla: &str, lista: &str) -> (String, Option<f64>) {
    match calcula(tecla, lista).unwrap().resultado {
        Resultado::Numero { texto, valor } => (texto, valor),
        Resultado::Texto(texto) => (texto, None),
        outro => panic!("{outro:?}"),
    }
}

fn texto(tecla: &str, lista: &str) -> String {
    visor(tecla, lista).0
}

fn erro(tecla: &str, lista: &str) -> String {
    calcula(tecla, lista).unwrap_err().0
}

fn fato(lista: &str, nome: &str) -> String {
    let fatos = calcula("m", lista).unwrap().fatos;
    fatos.into_iter().find(|f| f.0.starts_with(nome)).unwrap().1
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
fn listas_conferidas_em_r() {
    let ids = [
        "m", "med", "s", "s2", "q1", "q3", "iq", "cv", "ep", "sp", "as", "cu", "mg", "mh",
    ];
    for (lista, esperados) in LISTAS {
        for (id, esperado) in ids.iter().zip(esperados) {
            perto(valor(&format!("dad.{id}"), lista), *esperado, 1e-12, id);
        }
    }
}

/// Somar uma constante não muda a dispersão nem a forma, nem no último algarismo.
#[test]
fn deslocar_nao_perde_nada() {
    let perto_de_zero = "0,1 0,2 0,3 0,7";
    let longe = "1000000000,1 1000000000,2 1000000000,3 1000000000,7";
    for tecla in ["s", "s2", "iq", "ep", "sp", "as", "cu"] {
        assert_eq!(visor(tecla, perto_de_zero), visor(tecla, longe), "{tecla}");
    }
}

/// Os quatro valores são simétricos, nos decimais e também nos binários.
#[test]
fn simetrico_tem_assimetria_zero() {
    let lista = "1000000,1 1000000,2 1000000,3 1000000,4";
    assert_eq!(visor("as", lista), ("0".to_owned(), Some(0.0)));
    assert_eq!(texto("iq", lista), "0,15");
    assert_eq!(texto("s", lista), "0,1290994449");
    assert_eq!(texto("cu", lista), "−1,36");
}

/// Muitos algarismos digitados valem todos: 16 com 9 casas não é ruído.
#[test]
fn digitado_comprido_e_exato() {
    let lista = "1000001,000000001 1000001,000000002 1000001,000000003";
    assert_eq!(texto("s", lista), "1e−9");
    assert_eq!(texto("as", lista), "0");
}

/// O que veio de outra conta chega arredondado, e o ruído não vira resultado.
#[test]
fn ruido_da_entrada_nao_aparece() {
    let lista = "0,3 0,30000000000000004 0,30000000000000004";
    for tecla in ["s", "s2", "iq", "ep", "sp", "cv"] {
        assert_eq!(visor(tecla, lista), ("0".to_owned(), Some(0.0)), "{tecla}");
    }
    assert!(erro("as", lista).contains("iguais"));
    assert_eq!(fato("0,30000000000000004 −0,1 −0,2", "Soma"), "0");
    // Terços de planilha: a média tem 15 algarismos e o visor mostra 10.
    assert_eq!(texto("m", "0,333333333333333 0,666666666666667"), "0,5");
    assert_eq!(
        texto("s", "1000000,3333333334 1000000,6666666666"),
        "0,2357023"
    );
}

#[test]
fn moda() {
    assert_eq!(texto("mo", "1 2 2 3"), "2");
    assert_eq!(texto("mo", "3 2 3 1 2"), "2; 3");
    assert_eq!(texto("mo", "1 1 2 2 3 3 4 4"), "1; 2; 3; …");
    assert_eq!(visor("mo", "3 1 2"), ("não há".to_owned(), None));
    assert_eq!(texto("mo", "7"), "não há");
    let modas = numerico("dad.mo", &[3.0, 1.0, 2.0]).unwrap().unwrap();
    assert_eq!(modas, [1.0, 2.0, 3.0]);
}

#[test]
fn um_valor_so() {
    for tecla in ["m", "med", "q1", "q3", "mg", "mh"] {
        assert_eq!(texto(tecla, "0,1"), "0,1", "{tecla}");
    }
    assert_eq!(texto("iq", "0,1"), "0");
    assert_eq!(texto("sp", "0,1"), "0");
    for tecla in ["s", "s2", "ep", "cv"] {
        assert!(erro(tecla, "0,1").contains("dois valores"), "{tecla}");
    }
    assert!(erro("as", "7").contains("iguais"));
    assert_eq!(fato("7", "Desvio"), "não existe");
}

#[test]
fn bordas() {
    for tecla in TECLAS {
        assert!(erro(tecla, "").contains("vazia"), "{tecla}");
    }
    let iguais = "5 5 5 5";
    assert_eq!(texto("s", iguais), "0");
    assert_eq!(texto("cv", iguais), "0");
    assert_eq!(texto("mg", iguais), "5");
    assert!(erro("cu", iguais).contains("iguais"));
    assert!(erro("cv", "−1 1").contains("média é zero"));
    assert_eq!(texto("cv", "−1 −3"), "0,7071067812");
    assert!(erro("mg", "1 0").contains("tem 0"));
    assert!(erro("mh", "1 −2").contains("tem −2"));
    assert_eq!(texto("mg", "2 8"), "4");
    assert_eq!(texto("mh", "40 60"), "48");
}

#[test]
fn enormes_e_minusculos() {
    let enormes = "1e300 2e300 3e300 4e300 6e300";
    let normais = "1 2 3 4 6";
    let minusculos = "1e−300 2e−300 3e−300 4e−300 6e−300";
    for tecla in ["cv", "as", "cu"] {
        assert_eq!(visor(tecla, enormes), visor(tecla, normais), "{tecla}");
        assert_eq!(visor(tecla, minusculos), visor(tecla, normais), "{tecla}");
    }
    assert_eq!(visor("s2", enormes), ("3,7e600".to_owned(), None));
    assert_eq!(visor("s2", minusculos), ("3,7e−600".to_owned(), None));
    assert_eq!(texto("s", enormes), "1,923538406e300");
    assert_eq!(texto("mg", "1e−300 1e300"), "1");
    assert_eq!(texto("mg", "1,7e308 1,7e308"), "1,7e308");
    assert_eq!(texto("mh", "1e300 1e300 1e300"), "1e300");
    for tecla in TECLAS {
        calcula(tecla, "1e−300 1e300 1,7e308").unwrap();
    }
}

#[test]
fn lista_malformada() {
    assert!(erro("m", "1 x").contains("número"));
    assert!(erro("m", "1 2.5").contains("vírgula"));
    let duas = Dados.calcular(&Entrada {
        tecla: "m".to_owned(),
        lista: "1\n2 3".to_owned(),
        ..Entrada::default()
    });
    assert!(duas.unwrap_err().0.contains("linha 2"));
    assert!(erro("m", &"1 ".repeat(1001)).contains("1000 linhas"));
    assert!(calcula("m", &"1 ".repeat(1000)).is_ok());
    let cheia = Entrada {
        campos: vec![("nv".to_owned(), "1".to_owned())],
        lista: "1\n".repeat(1000),
        ..Entrada::default()
    };
    assert!(Dados.inclui(&cheia).unwrap_err().0.contains("tire uma"));
}

#[test]
fn atipicos() {
    assert_eq!(fato("1 2 3 4 5", "Valores"), "nenhum");
    // Na cerca não é atípico: Q₃ + 1,5·AIQ = 4 + 1,5·2 = 7.
    assert_eq!(fato("1 2 3 4 7", "Valores"), "nenhum");
    assert_eq!(fato("1 2 3 4 7,1", "Valores"), "7,1");
    assert_eq!(fato("−50 1 2 3 4 5 6 90", "Valores"), "−50; 90");
}

#[test]
fn histograma() {
    let grafico = |lista: &str| match calcula("m", lista).unwrap().grafico {
        Some(Grafico::Histograma {
            de,
            largura,
            contagens,
            media,
        }) => (de, largura, contagens, media),
        outro => panic!("{outro:?}"),
    };
    // Classes de 0,2 a partir de 0: 0,2 e 0,6 abrem a sua, e 0,8 fica na última.
    let (de, largura, contagens, _) = grafico("0 0,1 0,2 0,3 0,4 0,5 0,6 0,8");
    assert_eq!((de, largura), (0.0, 0.2));
    assert_eq!(contagens, [2, 2, 2, 2]);
    for lista in [
        "7",
        "5 5 5",
        "0 0",
        "1e300 1e300",
        "1,7976931348623157e308 1,7976931348623157e308",
        "−1,7976931348623157e308",
        "10000000000000000 10000000000000002 10000000000000002",
        "1e−300 2e−300 3e−300",
        "0,3 0,30000000000000004",
        "1 2 3 4 5 6 7 8 1000",
    ] {
        let (de, largura, contagens, media) = grafico(lista);
        let ate = de + largura * contagens.len() as f64;
        assert!(
            largura > 0.0 && de + largura > de && ate.is_finite(),
            "{lista}"
        );
        assert!((de..=ate).contains(&media), "{lista}");
        let n = lista.split(' ').count() as u32;
        assert_eq!(contagens.iter().sum::<u32>(), n, "{lista}");
    }
    // Uma faixa que não cabe em `f64` fica sem gráfico.
    let larga = "−1,7e308 1,7e308";
    assert!(calcula("m", larga).unwrap().grafico.is_none());
}

#[test]
fn passos_refeitos_a_mao() {
    let contas = |tecla: &str, lista: &str| -> Vec<String> {
        let passos = calcula(tecla, lista).unwrap().passos;
        passos.into_iter().map(|p| p.conta).collect()
    };
    assert_eq!(
        contas("s", "2 4 4 4 5 5 7 9"),
        [
            "40 / 8 = 5",
            "Σ(xᵢ − x̄)² = 32",
            "32 / 7 = 4,57142857143",
            "√4,57142857143 = 2,138089935",
        ]
    );
    assert_eq!(
        contas("q1", "−4 −2 1 5"),
        [
            "(n − 1) · 0,25 + 1 = 1,75",
            "−4 + 0,75 · (−2 − (−4)) = −2,5"
        ]
    );
    assert_eq!(contas("med", "3 1 2"), ["(n − 1) · 0,5 + 1 = 2", "2"]);
    assert_eq!(contas("iq", "−4 −2 1 5")[0], "2 − (−2,5) = 4,5");
    assert_eq!(contas("cv", "−1 −3")[0], "1,41421356237 / 2 = 0,7071067812");
    assert_eq!(contas("cv", "−1 −3")[1], "70,71067812%");
}

/// Mil linhas com todos os algarismos que a memória traz.
#[test]
fn mil_linhas_sao_rapidas() {
    let lista: String = (1..=1000)
        .map(|k| format!("{} ", f64::from(k).sqrt()).replace('.', ","))
        .collect();
    for tecla in TECLAS {
        let antes = std::time::Instant::now();
        calcula(tecla, &lista).unwrap();
        assert!(antes.elapsed().as_millis() < 500, "{tecla}");
    }
}
