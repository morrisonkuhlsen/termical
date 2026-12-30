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

const IDS: [&str; 14] = [
    "m", "med", "s", "s2", "q1", "q3", "iq", "cv", "ep", "sp", "as", "cu", "mg", "mh",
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
    for (lista, esperados) in LISTAS {
        for (id, esperado) in IDS.iter().zip(esperados) {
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

/// Entradas de 15 a 17 algarismos, com os esperados em `Fraction` e `Decimal` de
/// 80 algarismos do Python, na mesma ordem de [`LISTAS`]. Cada valor vale pelo
/// decimal escrito. A 1ª, a 2ª e a 3ª são os defeitos 4, 2 e 8 do parecer da fase 4.
const LONGAS: [(&[f64], &[f64]); 7] = [
    (
        &[0.123456789012341, 0.123456789012342, 0.123456789012344],
        &[
            0.12345678901234233,
            0.123456789012342,
            1.5275252316519466e-15,
            2.3333333333333334e-30,
            0.1234567890123415,
            0.123456789012343,
            1.5e-15,
            1.2372954487737694e-14,
            8.819171036881969e-16,
            1.247219128924647e-15,
            0.3818017741606063,
            -1.5,
            0.12345678901234233,
            0.12345678901234233,
        ],
    ),
    (
        &[0.0001, 0.0002, 0.0003, 0.0004, 142857142857.14285],
        &[
            28571428571.42877,
            0.0003,
            63887656499.99387,
            4.08163265306121e+21,
            0.0002,
            0.0004,
            0.0002,
            2.2360679774997703,
            28571428571.42852,
            57142857142.85704,
            1.5,
            0.25,
            0.20277884280293287,
            0.00023999999999999992,
        ],
    ),
    (
        &[
            0.3,
            0.30000000000000004,
            0.30000000000000004,
            0.29999999999999993,
            0.1,
        ],
        &[
            0.26,
            0.3,
            0.08944271909999159,
            0.008,
            0.29999999999999993,
            0.30000000000000004,
            1.1e-16,
            0.34401045807689073,
            0.04,
            0.08,
            -1.5,
            0.25,
            0.2408224685280692,
            0.21428571428571427,
        ],
    ),
    (
        &[
            86.58723979019295,
            0.00804144125101057,
            11.003715147896656,
            -85.56733920118528,
            19.31075993743605,
            -0.114583960127432,
            -0.003650131354367916,
            -0.0031857319860203125,
            -8.669651291120475,
        ],
        &[
            2.5057051112225657,
            -0.0031857319860203125,
            43.777528306574446,
            1916.471984632927,
            -0.114583960127432,
            11.003715147896656,
            11.118299108024088,
            17.47114140067936,
            14.592509435524816,
            41.2738495055531,
            -0.13407050594421696,
            1.2212158320001794,
        ],
    ),
    (
        &[
            1000000.347657852,
            1000000.8051359011,
            1000000.51358755,
            1000000.72311197,
            1000000.557450537,
            1000000.28760194,
            1000000.87647481,
            1000000.71641535,
            1000000.0247393015,
            1000000.368844601,
        ],
        &[
            1000000.5221019812,
            1000000.5355190434,
            0.2669688915944536,
            0.07127238907917112,
            1000000.3529545392,
            1000000.721437815,
            0.36848327575,
            2.6696875220953916e-07,
            0.08442297618490545,
            0.25326892855471633,
            -0.38260615309433893,
            -0.7898014702954159,
            1000000.5221019492,
            1000000.5221019171,
        ],
    ),
    (
        &[
            0.01359001430771326,
            2416848940.9861736,
            0.918167704541003,
            0.016242004516651056,
            1024242862.10561,
            10048732615.4979,
            185124974.1453045,
            16966602421.34719,
            2.04543669008588,
            64.9216832696473,
            43169079.980504274,
            3.607423031764505,
            2.8962305379894486e-10,
            0.0202222146057681,
        ],
        &[
            2191765783.257532,
            34.2645531507059,
            5026967815.923168,
            2.5270405422327345e+19,
            0.24470858708957682,
            814463390.1155336,
            814463389.870825,
            2.293569803088992,
            1343513661.5374136,
            4844107395.959516,
            2.266296162658843,
            3.705106657147942,
            1047.6130703604547,
            4.054722534201856e-09,
        ],
    ),
    (
        &[
            0.3333333333333643,
            0.3333333333333483,
            0.3333333333333413,
            0.3333333333333633,
            0.3333333333333643,
            0.3333333333333683,
            0.3333333333333503,
            0.3333333333333693,
        ],
        &[
            0.3333333333333587,
            0.3333333333333638,
            1.0487237141265704e-14,
            1.0998214285714285e-28,
            0.3333333333333498,
            0.3333333333333653,
            1.55e-14,
            3.146171142379472e-14,
            3.7077982492502015e-15,
            9.809912079116714e-15,
            -0.5830633593986551,
            -1.2260315157025305,
            0.3333333333333587,
            0.3333333333333587,
        ],
    ),
];

#[test]
fn listas_longas_conferidas_em_python() {
    for (lista, esperados) in LONGAS {
        for (id, esperado) in IDS.iter().zip(esperados) {
            perto(valor(&format!("dad.{id}"), lista), *esperado, 1e-15, id);
        }
    }
}

/// Um valor comprido na ponta não mexe na mediana nem nos quartis dos outros.
#[test]
fn valor_comprido_nao_estraga_os_quartis() {
    let lista = "0,0001 0,0002 0,0003 0,0004 142857142857,14285";
    for (tecla, esperado) in [
        ("med", "0,0003"),
        ("q1", "0,0002"),
        ("q3", "0,0004"),
        ("iq", "0,0002"),
    ] {
        assert_eq!(texto(tecla, lista), esperado, "{tecla}");
    }
    assert_eq!(fato(lista, "Mediana"), "0,0003");
    let lista = "1,23456789 2,3456789 1234567890,1234567";
    assert_eq!(
        visor("med", lista),
        ("2,3456789".to_owned(), Some(2.3456789))
    );
}

/// Valores que só diferem no 15º algarismo têm desvio, e os passos fecham.
#[test]
fn diferenca_no_fim_da_desvio() {
    let lista = "0,123456789012341 0,123456789012342 0,123456789012344";
    assert_eq!(texto("s", lista), "1,527525232e−15");
    assert_eq!(texto("s2", lista), "2,333333333e−30");
    let passos = calcula("s", lista).unwrap().passos;
    assert_eq!(passos[2].conta, "4,66666666667e−30 / 2 = 2,33333333333e−30");
    // Os vizinhos da interpolação não parecem iguais.
    let passos = calcula("q1", lista).unwrap().passos;
    assert_eq!(
        passos[1].conta,
        "0,123456789012341 + 0,5 · (0,123456789012342 − 0,123456789012341) = 0,123456789012"
    );
}

/// 0,3 e 0,30000000000000004 são valores diferentes, e não aparecem iguais.
#[test]
fn valores_quase_iguais_sao_diferentes() {
    let lista = "0,3 0,30000000000000004 0,30000000000000004";
    let longo = "0,30000000000000004";
    assert_eq!(
        visor("mo", lista),
        (longo.to_owned(), Some(0.30000000000000004))
    );
    assert_eq!(texto("mo", "0,3 0,30000000000000004"), "não há");
    assert_eq!(
        texto("mo", "0,3 0,3 0,30000000000000004 0,30000000000000004"),
        "0,3; 0,30000000000000004"
    );
    assert_eq!(texto("med", lista), longo);
    assert_eq!(fato(lista, "Mediana"), longo);
    assert_eq!(fato(lista, "Mínimo"), format!("0,3 e {longo}"));
    assert_eq!(calcula("med", lista).unwrap().passos[1].conta, longo);
    // Sozinho na região, basta o visor de sempre.
    assert_eq!(
        texto("mo", "1 0,30000000000000004 0,30000000000000004"),
        "0,3"
    );
    assert_eq!(
        texto("mo", "1 1,00000000001 1,00000000001"),
        "1,00000000001"
    );
}

/// Produto de escalas muito diferentes. Esperados em `Decimal` do Python.
#[test]
fn geometrica_erra_poucos_ulp() {
    for (lista, esperado) in [
        (vec![2.0, 8.0], 4.0),
        (vec![0.1; 1000], 0.1),
        (vec![1e-300, 1e300, 1.7e308], 5.539_658_256_754_465e102),
        (vec![1e-300; 1000], 1e-300),
        (vec![1.7e308; 1000], 1.7e308),
    ] {
        perto(valor("dad.mg", &lista), esperado, 3e-16, "mg");
    }
}

/// O menor `f64` tem um algarismo só; o resultado, tirado dos decimais, tem todos:
/// √50·10⁻³²⁴ e 2/(1/5 + 1/10)·10⁻³²⁴.
#[test]
fn medias_perto_do_menor_f64() {
    let lista = "5e−324 1e−323";
    assert_eq!(visor("mg", lista), ("7,071067812e−324".to_owned(), None));
    assert_eq!(visor("mh", lista), ("6,666666667e−324".to_owned(), None));
    let passos = calcula("mh", lista).unwrap().passos;
    assert_eq!(passos[0].conta, "2 / 3e323 = 6,666666667e−324");
    let passos = calcula("mg", lista).unwrap().passos;
    assert!(passos[1].conta.ends_with("= 7,071067812e−324"));
}

/// Com a curtose perto de 3, o "− 3" come algarismos, e as parcelas levam os que
/// faltam. O esperado vem de `Fraction` do Python: −1,054373525089e−3.
#[test]
fn conta_da_curtose_fecha() {
    let perto_de_3 = "13,6 −2,4 −3,9 −4,2 14,7 3,5 −37,8 −20,4 −6,2";
    assert_eq!(texto("cu", perto_de_3), "−0,001054373525");
    for lista in [perto_de_3, "1 2 3 4 5 6 11"] {
        let saida = calcula("cu", lista).unwrap();
        let conta = saida.passos[1].conta.replace('−', "-").replace(',', ".");
        let numeros: Vec<f64> = conta
            .split([' ', '/', '='])
            .filter_map(|t| t.parse().ok())
            .collect();
        let [quarto, sigma, tres, total] = numeros[..] else {
            panic!("{conta}");
        };
        let refeito = quarto / sigma - tres;
        assert!(
            (refeito - total).abs() <= 6e-10 * total.abs().min(1.0),
            "{conta}"
        );
    }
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
