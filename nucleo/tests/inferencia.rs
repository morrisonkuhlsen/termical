//! Modo Inferência: conferência por outra via, caudas pequenas, bordas e o que
//! aparece na tela.

#![allow(
    clippy::approx_constant,
    clippy::unwrap_used,
    clippy::panic,
    clippy::excessive_precision,
    clippy::unreadable_literal
)]

use nucleo::expressao::resolver;
use nucleo::modo::{Entrada, Erro, Grafico, Modo, Resultado, Saida};
use nucleo::modos::inferencia::Inferencia;
use nucleo::referencia::numerico;

/// Os mesmos casos feitos em Julia com a biblioteca Arb (gama e beta incompletas
/// com 300 bits ou mais, até o raio do erro ser desprezível), entradas em fração
/// exata e os quantis pela inversão da cauda.
const ARB: &[(&str, &[f64], &[f64])] = &[
    (
        "im",
        &[52.0, 8.0, 25.0, 95.0],
        &[4.8697762301395159e+01, 5.5302237698604841e+01],
    ),
    (
        "im",
        &[1000000.1, 0.000001, 2.0, 99.9999999],
        &[9.9954994184192145e+05, 1.0004502581580786e+06],
    ),
    (
        "im",
        &[-3.5, 0.2, 1000000.0, 50.0],
        &[-3.5001348979991063e+00, -3.4998651020008937e+00],
    ),
    (
        "im",
        &[0.1, 1e200, 7.0, 90.0],
        &[-7.3445311068688891e+199, 7.3445311068688891e+199],
    ),
    (
        "ip",
        &[18.0, 25.0, 95.0],
        &[5.2423394809638424e-01, 8.5716146149043442e-01],
    ),
    (
        "ip",
        &[1.0, 1000000000000.0, 99.9],
        &[7.8436728131732205e-14, 1.2749129442392109e-11],
    ),
    (
        "ip",
        &[999999999999.0, 1000000000000.0, 99.9],
        &[9.9999999998725087e-01, 9.9999999999992156e-01],
    ),
    ("ip", &[0.0, 10.0, 95.0], &[0.0, 2.7753279986288925e-01]),
    (
        "ip",
        &[10.0, 10.0, 95.0],
        &[7.2246720013711075e-01, 1.0000000000000000e+00],
    ),
    (
        "ip",
        &[1.0, 1.0, 99.99999999999],
        &[1.7740868943754915e-02, 1.0000000000000000e+00],
    ),
    (
        "ip",
        &[3.0, 7.0, 0.001],
        &[4.2856908432531555e-01, 4.2857377282074730e-01],
    ),
    (
        "iv",
        &[8.0, 25.0, 95.0],
        &[3.9020348399427886e+01, 1.2385947860218172e+02],
    ),
    (
        "iv",
        &[0.3, 2.0, 99.9999999],
        &[2.3269486007402109e-03, 2.2918311805232928e+17],
    ),
    (
        "iv",
        &[12.5, 1000000.0, 99.0],
        &[1.5568229965513732e+02, 1.5682067323420557e+02],
    ),
    (
        "iv",
        &[1e-100, 5.0, 80.0],
        &[5.1417580511149335e-201, 3.7607302444116156e-200],
    ),
    (
        "idm",
        &[52.0, 8.0, 25.0, 47.0, 7.0, 30.0, 95.0],
        &[8.8306676665091557e-01, 9.1169332333490844e+00],
    ),
    (
        "idm",
        &[1000000.1, 0.01, 2.0, 1000000.2, 30.0, 900000.0, 99.0],
        &[-1.8382930451682281e-01, -1.6170695483177192e-02],
    ),
    (
        "idm",
        &[1.0, 1e150, 3.0, 2.0, 1e-150, 9.0, 95.0],
        &[-2.4841377117503311e+150, 2.4841377117503311e+150],
    ),
    (
        "idp",
        &[18.0, 25.0, 12.0, 30.0, 95.0],
        &[7.1586645899157749e-02, 5.6841335410084225e-01],
    ),
    (
        "idp",
        &[1.0, 1000000.0, 1.0, 999999.0, 99.9999],
        &[-6.9178224745600000e-06, 6.9178204745580000e-06],
    ),
    (
        "tm",
        &[1000000.1, 0.1, 25.0, 1000000.2],
        &[-5.0000000000000000e+00, 4.1568563598105635e-05],
    ),
    (
        "tm",
        &[52.0, 8.0, 1000.0, 20.0],
        &[1.2649110640673517e+02, 3.9963117068434749e-617],
    ),
    (
        "tm",
        &[0.3, 1e-5, 2.0, 0.1],
        &[2.8284271247461901e+04, 2.2507907894549357e-05],
    ),
    (
        "tp",
        &[18.0, 25.0, 0.5],
        &[2.2000000000000000e+00, 2.7806895026997221e-02],
    ),
    (
        "tp",
        &[333333.0, 1000000.0, 0.3333],
        &[7.0005321667404780e-02, 9.4418942395364044e-01],
    ),
    (
        "tp",
        &[900.0, 1000.0, 0.3],
        &[4.1403933560541253e+01, 1.0770414773209112e-374],
    ),
    (
        "tp",
        &[0.0, 1.0, 0.000001],
        &[-1.0000005000003750e-03, 9.9920211517323549e-01],
    ),
    (
        "tv",
        &[8.0, 25.0, 6.0],
        &[4.2666666666666667e+01, 2.1709589275415388e-02],
    ),
    (
        "tv",
        &[1e200, 2.0, 1e201],
        &[1.0000000000000000e-02, 1.5931134910811593e-01],
    ),
    (
        "tv",
        &[3.0, 1000000.0, 3.005],
        &[9.9667398484500320e+05, 1.8608549055936231e-02],
    ),
    (
        "tv",
        &[1.0, 50.0, 12.0],
        &[3.4027777777777778e-01, 7.8565144237477194e-44],
    ),
    (
        "tf",
        &[8.0, 25.0, 7.0, 30.0],
        &[1.3061224489795918e+00, 4.8889635329172233e-01],
    ),
    (
        "tf",
        &[1.0, 2.0, 1e160, 3.0],
        &[1.0000000000000000e-320, 1.4142135623730950e-160],
    ),
    (
        "tf",
        &[3.0, 1000.0, 2.0, 800.0],
        &[2.2500000000000000e+00, 7.2416657002236000e-32],
    ),
    (
        "t2",
        &[1000000.1, 0.01, 12.0, 1000000.2, 0.05, 9.0],
        &[-5.9119756689857589e+00, 2.8464167893383273e-04],
    ),
    (
        "t2",
        &[52.0, 8.0, 25.0, 20.0, 7.0, 300.0],
        &[1.9390971917922645e+01, 1.9439315431946779e-17],
    ),
    (
        "tp2",
        &[18.0, 25.0, 12.0, 30.0],
        &[2.3731835158706121e+00, 1.7635499263692340e-02],
    ),
    (
        "tp2",
        &[900.0, 1000.0, 100.0, 1000.0],
        &[3.5777087639996635e+01, 2.5091580967634298e-280],
    ),
    (
        "tp2",
        &[0.0, 1.0, 1.0, 1.0],
        &[-1.4142135623730950e+00, 1.5729920705028513e-01],
    ),
    ("nm", &[8.0, 2.0, 95.0], &[6.2000000000000000e+01]),
    ("nm", &[1000.0, 0.01, 99.0], &[6.6348966011000000e+10]),
    ("nm", &[1.0, 100.0, 95.0], &[1.0000000000000000e+00]),
    ("np", &[0.5, 0.03, 95.0], &[1.0680000000000000e+03]),
    ("np", &[0.000001, 0.9, 50.0], &[1.0000000000000000e+00]),
    ("np", &[0.3, 0.00001, 99.9999999], &[7.8382275408000000e+10]),
    ("pw", &[3.0, 8.0, 25.0, 0.05], &[4.6620780300330971e-01]),
    ("pw", &[0.0, 8.0, 25.0, 0.05], &[5.0000000000000000e-02]),
    ("pw", &[-3.0, 8.0, 400.0, 0.05], &[9.9999998487952766e-01]),
    ("pw", &[3.0, 2.0, 400.0, 0.05], &[1.0000000000000000e+00]),
    ("pw", &[1e-9, 1.0, 1.0, 1e-250], &[1.0000000000000006e-250]),
    ("pw", &[1.0, 1.0, 9.0, 0.99999], &[9.9999988891003459e-01]),
    (
        "dc",
        &[52.0, 8.0, 25.0, 47.0, 7.0, 30.0],
        &[6.6939471141871642e-01],
    ),
    (
        "dc",
        &[1000000.1, 1e-3, 5.0, 1000000.2, 2e-3, 900.0],
        &[-5.0083264004389064e+01],
    ),
];

#[track_caller]
fn perto(obtido: f64, esperado: f64, tolerancia: f64, contexto: &str) {
    assert!(
        obtido == esperado || (obtido / esperado - 1.0).abs() <= tolerancia,
        "{contexto}: obtido {obtido:e}, esperado {esperado:e}"
    );
}

fn nucleo(id: &str, args: &[f64]) -> Vec<f64> {
    numerico(id, args)
        .unwrap()
        .unwrap_or_else(|e| panic!("{id} {args:?}: {e}"))
}

/// Campos no padrão, trocados por `mudancas`: `"n=3 conf=90"`.
fn calcula(tecla: &str, mudancas: &str) -> Result<Saida, Erro> {
    let mut campos: Vec<(String, String)> = Inferencia
        .campos(tecla, "")
        .into_iter()
        .map(|c| (c.id, c.padrao))
        .collect();
    for mudanca in mudancas.split_whitespace() {
        let (id, valor) = mudanca.split_once('=').unwrap();
        let campo = campos.iter_mut().find(|(campo, _)| campo == id);
        valor.clone_into(&mut campo.unwrap_or_else(|| panic!("{tecla} sem {id}")).1);
    }
    Inferencia.calcular(&Entrada {
        tecla: tecla.to_owned(),
        campos,
        ..Entrada::default()
    })
}

fn saida(tecla: &str, mudancas: &str) -> Saida {
    calcula(tecla, mudancas).unwrap_or_else(|e| panic!("{tecla} {mudancas}: {e}"))
}

fn erro(tecla: &str, mudancas: &str) -> String {
    match calcula(tecla, mudancas) {
        Err(e) => e.0,
        Ok(s) => panic!("{tecla} {mudancas} deu {:?}", s.resultado),
    }
}

fn visor(s: &Saida) -> (String, Option<f64>) {
    match &s.resultado {
        Resultado::Numero { texto, valor } => (texto.clone(), *valor),
        outro => panic!("{outro:?}"),
    }
}

fn fato(s: &Saida, nome: &str) -> String {
    let achado = s.fatos.iter().find(|(n, _)| n == nome);
    achado
        .unwrap_or_else(|| panic!("sem {nome}: {:?}", s.fatos))
        .1
        .clone()
}

fn avisos(s: &Saida) -> Vec<&str> {
    let atencao = s.fatos.iter().filter(|(nome, _)| nome == "Atenção");
    atencao.map(|(_, texto)| texto.as_str()).collect()
}

#[test]
fn contra_arb() {
    for (id, args, esperado) in ARB {
        let obtido = nucleo(id, args);
        assert_eq!(obtido.len(), esperado.len());
        for (o, e) in obtido.iter().zip(*esperado) {
            perto(*o, *e, 2e-13, &format!("{id} {args:?}"));
        }
    }
}

/// A estatística não cabe em `f64`, mas a cauda sim. Também de Arb.
#[test]
fn estatistica_fora_de_f64() {
    for (tecla, mudancas, estatistica, p) in [
        (
            "tv",
            "s=1e−200 n=2 sigma0=1",
            "1e−400",
            1.5957691216057307e-200,
        ),
        (
            "tf",
            "s=1e200 n=1000000 s2=1 n2=2",
            "1e400",
            1.5957687226631012e-200,
        ),
        (
            "tf",
            "s=1e−200 n=2 s2=1 n2=1000000",
            "1e−400",
            1.5957687226631012e-200,
        ),
    ] {
        let s = saida(tecla, mudancas);
        let nome = if tecla == "tv" {
            "Estatística χ²"
        } else {
            "Estatística F"
        };
        assert_eq!(fato(&s, nome), estatistica);
        perto(visor(&s).1.unwrap(), p, 1e-12, mudancas);
    }
}

/// O limite do intervalo é o valor que o teste deixa de rejeitar: lá, p = α.
#[test]
fn intervalo_e_teste_concordam() {
    for conf in [50.0, 90.0, 95.0, 99.0, 99.99] {
        let alfa = 1.0 - conf / 100.0;
        for limite in nucleo("im", &[52.0, 8.0, 25.0, conf]) {
            perto(
                nucleo("tm", &[52.0, 8.0, 25.0, limite])[1],
                alfa,
                1e-11,
                "μ",
            );
        }
        for limite in nucleo("ip", &[18.0, 25.0, conf]) {
            perto(nucleo("tp", &[18.0, 25.0, limite])[1], alfa, 1e-11, "p");
        }
        for limite in nucleo("iv", &[8.0, 25.0, conf]) {
            let p = nucleo("tv", &[8.0, 25.0, limite.sqrt()])[1];
            perto(p, alfa, 1e-11, "σ²");
        }
        for limite in nucleo("idm", &[52.0, 8.0, 25.0, 47.0, 7.0, 30.0, conf]) {
            let p = nucleo("t2", &[52.0, 8.0, 25.0, 47.0 + limite, 7.0, 30.0])[1];
            perto(p, alfa, 1e-11, "Δμ");
        }
    }
}

#[test]
fn simetrias() {
    // Trocar as amostras troca o sinal, e não o p.
    let (a, b) = (
        nucleo("t2", &[52.0, 8.0, 25.0, 47.0, 7.0, 30.0]),
        nucleo("t2", &[47.0, 7.0, 30.0, 52.0, 8.0, 25.0]),
    );
    assert_eq!((a[0], a[1]), (-b[0], b[1]));
    let (a, b) = (
        nucleo("tp2", &[18.0, 25.0, 12.0, 30.0]),
        nucleo("tp2", &[12.0, 30.0, 18.0, 25.0]),
    );
    assert_eq!((a[0], a[1]), (-b[0], b[1]));
    let (a, b) = (
        nucleo("tf", &[8.0, 25.0, 7.0, 30.0]),
        nucleo("tf", &[7.0, 30.0, 8.0, 25.0]),
    );
    perto(a[0] * b[0], 1.0, 1e-15, "F");
    perto(a[1], b[1], 1e-13, "p de F");
    // Sucessos e fracassos trocados espelham o intervalo.
    let (a, b) = (
        nucleo("ip", &[3.0, 40.0, 95.0]),
        nucleo("ip", &[37.0, 40.0, 95.0]),
    );
    perto(a[0], 1.0 - b[1], 1e-13, "Wilson");
    perto(a[1], 1.0 - b[0], 1e-13, "Wilson");
}

/// Médias perto de um milhão não perdem nada.
#[test]
fn longe_de_zero() {
    for (longe, perto_de_zero) in [
        (
            ("t2", &[1000000.1, 0.1, 25.0, 1000000.2, 0.2, 30.0][..]),
            ("t2", &[0.1, 0.1, 25.0, 0.2, 0.2, 30.0][..]),
        ),
        (
            ("tm", &[1000000.1, 0.1, 25.0, 1000000.2]),
            ("tm", &[0.1, 0.1, 25.0, 0.2]),
        ),
        (
            ("dc", &[1000000.1, 0.1, 25.0, 1000000.2, 0.2, 30.0]),
            ("dc", &[0.1, 0.1, 25.0, 0.2, 0.2, 30.0]),
        ),
        (
            ("idm", &[1000000.1, 0.1, 25.0, 1000000.2, 0.2, 30.0, 95.0]),
            ("idm", &[0.1, 0.1, 25.0, 0.2, 0.2, 30.0, 95.0]),
        ),
    ] {
        assert_eq!(
            nucleo(longe.0, longe.1),
            nucleo(perto_de_zero.0, perto_de_zero.1)
        );
    }
}

#[test]
fn wilson_nas_pontas() {
    for n in [1.0, 2.0, 10.0, 1e6, 1e15] {
        for conf in [0.001, 50.0, 95.0, 99.999999] {
            let zero = nucleo("ip", &[0.0, n, conf]);
            assert!(
                zero[0] == 0.0 && zero[1] > 0.0 && zero[1] < 1.0,
                "{n} {conf}"
            );
            let todos = nucleo("ip", &[n, n, conf]);
            assert!(
                todos[1] == 1.0 && todos[0] > 0.0 && (todos[0] < 1.0 || n > 1e6),
                "{n} {conf}"
            );
        }
    }
    let s = saida("ip", "x=0");
    assert_eq!(fato(&s, "Intervalo de Wald"), "[0; 0]");
    assert!(avisos(&s)[0].contains("Wald"));
    // Wald sai de 0 a 1 e aparece inteiro, com aviso.
    let s = saida("ip", "x=1 n=10");
    assert!(fato(&s, "Intervalo de Wald").starts_with("[−0,08"));
    assert!(avisos(&s).iter().any(|a| a.contains("sai de 0 a 1")));
    assert!(avisos(&saida("ip", "")).is_empty());
    let s = saida("idp", "x=1 n=1 x2=1 n2=2");
    assert!(avisos(&s).iter().any(|a| a.contains("sai de −1 a 1")));
}

/// Sem diferença, o poder é o próprio α; com muita, β fica minúsculo e certo.
#[test]
fn poder_e_beta() {
    for alfa in [1e-200, 1e-20, 0.01, 0.05, 0.5, 0.99999] {
        perto(nucleo("pw", &[0.0, 8.0, 25.0, alfa])[0], alfa, 1e-12, "α");
    }
    let s = saida("pw", "diferenca=3 sigma=2 n=400");
    assert_eq!(visor(&s).0, "1");
    // δ = 30: β = Φ(1,959963985 − 30), de Arb.
    assert_eq!(fato(&s, "Erro tipo II (β)"), "2,642093202e−173");
    let s = saida("pw", "diferenca=1e200");
    assert_eq!(fato(&s, "Erro tipo II (β)"), "< 1e−307");
    assert!(s.grafico.is_none());
    // O sinal da diferença não muda o poder.
    assert_eq!(
        visor(&saida("pw", "diferenca=−3")),
        visor(&saida("pw", "diferenca=3"))
    );
}

/// O teto e o valor da fórmula: n cumpre a margem e n − 1 não.
#[test]
fn n_minimo() {
    for sigma in 1..60 {
        for conf in [80.0, 95.0, 99.0] {
            let sigma = f64::from(sigma);
            let n = nucleo("nm", &[sigma, 2.0, conf])[0];
            // Meia largura do intervalo z, pelo quantil do modo Probabilidade.
            let z = nucleo("N.quantil", &[0.0, 1.0, 1.0 - (1.0 - conf / 100.0) / 2.0])[0];
            assert!(z * sigma / n.sqrt() <= 2.0, "{sigma} {conf}");
            assert!(
                n == 1.0 || z * sigma / (n - 1.0).sqrt() > 2.0,
                "{sigma} {conf}"
            );
        }
    }
    assert_eq!(visor(&saida("nm", "")), ("62".to_owned(), Some(62.0)));
    assert_eq!(visor(&saida("np", "")).0, "1068");
    assert_eq!(visor(&saida("nm", "erro_media=1e300")).0, "1");
    assert_eq!(saida("np", "").passos[2].conta, "1067,071895 → 1068");
    // Mais de 10 algarismos: o inteiro sai completo.
    let grande = visor(&saida("nm", "sigma=3e5"));
    assert_eq!(grande.0, format!("{}", grande.1.unwrap()));
    assert!(erro("nm", "sigma=1e9").contains("erro maior"));
    assert!(erro("nm", "sigma=1e300 erro_media=1e−300").contains("erro maior"));
    assert!(erro("np", "p=0").contains("use 0,5"));
    assert!(erro("np", "p=1").contains("use 0,5"));
    assert!(!avisos(&saida("np", "p=0,001")).is_empty());
}

#[test]
fn enormes_e_minusculos() {
    // A escala comum não muda um teste.
    for (tecla, comum, longe) in [
        ("tv", "s=8 sigma0=6", "s=8e200 sigma0=6e200"),
        ("tf", "s=8 s2=7", "s=8e−200 s2=7e−200"),
        (
            "t2",
            "media=3 media2=1 s=2 s2=3",
            "media=3e200 media2=1e200 s=2e200 s2=3e200",
        ),
        (
            "dc",
            "media=3 media2=1 s=2 s2=3",
            "media=3e−200 media2=1e−200 s=2e−200 s2=3e−200",
        ),
    ] {
        assert_eq!(
            visor(&saida(tecla, comum)),
            visor(&saida(tecla, longe)),
            "{tecla}"
        );
    }
    // A variância não cabe num `f64`; a mensagem diz o que fazer.
    assert!(erro("iv", "s=1e200").contains("unidade"));
    assert!(erro("iv", "s=1e−200").contains("unidade"));
    assert!(erro("im", "media=1e308 s=1e308 n=2").contains("unidade"));
    // Cauda que some vira limite, e não zero nem memória.
    for (tecla, mudancas) in [
        ("tm", "media=1e300 n=300"),
        ("tp", "x=1000000 n=1000000 p0=0,1"),
        ("tp2", "x=0 n=1000000 x2=1000000 n2=1000000"),
        ("tv", "s=1e200"),
        ("t2", "media=1e9 n=500 n2=500"),
        ("tf", "s=1e200 n=900 n2=900"),
    ] {
        let s = saida(tecla, mudancas);
        assert_eq!(visor(&s), ("< 1e−307".to_owned(), None), "{tecla}");
        assert_eq!(fato(&s, "Com α = 0,05"), "rejeita H₀");
        assert!(s.linha.ends_with(", p bilateral"));
        assert!(
            Inferencia
                .conta_copiada(&s.linha, "< 1e−307")
                .ends_with("p bilateral < 1e−307")
        );
        assert!(matches!(s.grafico, Some(Grafico::Curva { destaque, .. }) if destaque.is_empty()));
    }
}

#[test]
fn o_que_um_teste_mostra() {
    let s = saida("tm", "");
    assert_eq!(s.linha, "H₀: μ = 50, p bilateral");
    assert_eq!(visor(&s).0, "0,2233514782");
    assert_eq!(fato(&s, "Estatística t"), "1,25");
    assert_eq!(fato(&s, "Graus de liberdade"), "24");
    assert_eq!(fato(&s, "p unilateral à esquerda"), "0,8883242609");
    assert_eq!(fato(&s, "p unilateral à direita"), "0,1116757391");
    assert_eq!(fato(&s, "Com α = 0,05"), "não rejeita H₀");
    assert_eq!(avisos(&s).len(), 1);
    assert!(avisos(&saida("tm", "n=30")).is_empty());
    assert_eq!(
        Inferencia.conta_copiada(&s.linha, "0,2233514782"),
        "H₀: μ = 50, p bilateral = 0,2233514782"
    );
    for tecla in ["tp", "tp2"] {
        assert!(fato(&saida(tecla, ""), "Distribuição").contains("sem graus"));
    }
    assert_eq!(fato(&saida("tf", ""), "Graus de liberdade"), "24 e 29");
    assert!(fato(&saida("t2", ""), "Método").contains("Welch"));
    assert!(fato(&saida("tp2", ""), "Método").contains("combinada"));
    for tecla in ["tv", "tf"] {
        assert!(avisos(&saida(tecla, "n=1000"))[0].contains("normal"));
    }
    assert!(avisos(&saida("tp", "p0=0,1"))[0].contains("binomial"));
    assert!(avisos(&saida("tp", "p0=0,2")).is_empty());
    assert!(avisos(&saida("tp2", "x=1 x2=1"))[0].contains("Fisher"));
    // Médias iguais: t = 0, e os lados dividem a área.
    let s = saida("tm", "media=50");
    assert_eq!(visor(&s), ("1".to_owned(), Some(1.0)));
    assert_eq!(fato(&s, "p unilateral à esquerda"), "0,5");
}

/// Perto de 0,05 o visor arredonda, e a decisão mostra de que lado o p está.
#[test]
fn decisao_perto_de_alfa() {
    let limites = nucleo("im", &[52.0, 8.0, 25.0, 95.0]);
    for (desvio, decide) in [
        (-1e-12, "rejeita H₀ (p = 0,0499"),
        (1e-12, "não rejeita H₀ (p = 0,0500"),
    ] {
        let mu0 = format!("mu0={}", limites[0] + desvio).replace('.', ",");
        let s = saida("tm", &mu0);
        assert_eq!(visor(&s).0, "0,05");
        let texto = fato(&s, "Com α = 0,05");
        assert!(texto.starts_with(decide), "{texto}");
    }
}

/// Avalia, na própria Expressão, cada conta que os passos mostram.
#[test]
fn passos_fecham() {
    let potencia = |texto: &str| {
        // `1e−7` na tela é `(1×10^−7)` na Expressão.
        let mut saida = String::new();
        let mut numero = String::new();
        let fecha = |numero: &mut String, saida: &mut String| {
            if numero.contains('e') {
                saida.push_str(&format!("({})", numero.replace('e', "×10^")));
            } else {
                saida.push_str(numero);
            }
            numero.clear();
        };
        for c in texto.chars() {
            let segue =
                c.is_ascii_digit() || c == ',' || c == 'e' || (c == '−' && numero.ends_with('e'));
            if segue {
                numero.push(c);
            } else {
                fecha(&mut numero, &mut saida);
                saida.push(c);
            }
        }
        fecha(&mut numero, &mut saida);
        saida
    };
    let mut conferidas = 0;
    for (tecla, mudancas) in [
        ("im", ""),
        ("im", "media=1000000,1 s=0,1"),
        ("im", "media=−3,3 conf=99,9999999"),
        ("im", "media=3,302237 s=8"),
        ("ip", ""),
        ("ip", "x=1 n=3000000"),
        ("ip", "x=25"),
        ("iv", ""),
        ("iv", "s=1e−20 n=2"),
        ("idm", ""),
        ("idm", "media=−3 media2=−5"),
        ("idp", ""),
        ("idp", "x=1 n=3 x2=333 n2=1000"),
        ("tm", ""),
        ("tm", "media=−2 mu0=−5"),
        ("tp", ""),
        ("tp", "x=1 n=3 p0=0,3333"),
        ("tv", ""),
        ("tv", "s=1e100 sigma0=2e100"),
        ("tv", "s=3"),
        ("t2", ""),
        ("t2", "media=1000000,1 media2=1000000,2"),
        ("tp2", ""),
        ("tp2", "x=1 n=3 x2=333 n2=1000"),
        ("tf", ""),
        ("tf", "s=3"),
        ("nm", ""),
        ("np", ""),
        ("pw", ""),
        ("pw", "diferenca=−3 n=30"),
        ("dc", ""),
        ("dc", "media=−3 media2=−5"),
    ] {
        // A Expressão pede parênteses depois de √.
        let n = mudancas.split(' ').find_map(|m| m.strip_prefix("n="));
        let n = n.unwrap_or("25");
        for passo in saida(tecla, mudancas).passos {
            for trecho in passo.conta.split("; ") {
                let partes: Vec<&str> = trecho.split(" = ").collect();
                let [.., conta, resultado] = partes.as_slice() else {
                    continue;
                };
                if conta.contains("P(") || conta.chars().any(|c| "zctp".contains(c)) {
                    continue;
                }
                let conta = conta.rsplit(": ").next().unwrap();
                let conta = conta
                    .replace('·', "×")
                    .replace('/', "÷")
                    .replace('²', "^2")
                    .replace('³', "^3")
                    .replace(&format!("√{n}"), &format!("√({n})"));
                let valor = |texto: &str| {
                    let texto = potencia(texto);
                    resolver(&texto, None)
                        .unwrap_or_else(|e| panic!("{tecla} {mudancas}: {texto}: {e}"))
                        .valor
                };
                let contexto = format!("{tecla} {mudancas}: {trecho}");
                // Meia unidade do 10º algarismo, e o que os de 12 podem mover.
                perto(valor(&conta), valor(resultado), 5.5e-10, &contexto);
                conferidas += 1;
            }
        }
    }
    assert!(conferidas > 90, "{conferidas}");
}

/// Soma dos trapézios.
fn area(pontos: &[(f64, f64)]) -> f64 {
    let pares = pontos.windows(2);
    pares
        .map(|p| (p[1].0 - p[0].0) * (p[0].1 + p[1].1) / 2.0)
        .sum()
}

#[test]
fn graficos() {
    let destaque = |tecla: &str, mudancas: &str| match saida(tecla, mudancas).grafico {
        Some(Grafico::Curva { destaque, .. }) => destaque,
        outro => panic!("{outro:?}"),
    };
    // A área pintada é o p (as pontas da curva cortam até 0,1%).
    for (tecla, mudancas, esperada) in [
        ("im", "", 0.95),
        ("ip", "conf=80", 0.8),
        ("iv", "", 0.95),
        ("idm", "", 0.95),
        ("idp", "", 0.95),
        ("tm", "", 0.2233514782),
        ("tm", "media=48", 0.2233514782),
        ("tm", "media=50", 1.0),
        ("tp", "", 0.0278068950),
        ("tv", "", 0.0108547946),
        ("tv", "s=5", 0.0),
        ("tf", "", 0.2444481766),
        ("pw", "", 0.4662078030),
    ] {
        let esperada = if tecla == "tv" && mudancas == "s=5" {
            let args = [5.0, 25.0, 6.0];
            nucleo("tv", &args)[1] / 2.0
        } else {
            esperada
        };
        let obtida = area(&destaque(tecla, mudancas));
        assert!(
            (obtida - esperada).abs() < 2e-3,
            "{tecla} {mudancas}: {obtida} {esperada}"
        );
    }
    // As duas caudas: um trecho em y = 0 de −|t| a |t|.
    let pontos = destaque("tm", "");
    let i = pontos.iter().position(|p| p.1 == 0.0).unwrap();
    assert_eq!(&pontos[i..i + 2], &[(-1.25, 0.0), (1.25, 0.0)]);
    assert!(pontos[i - 1].0 == -1.25 && pontos[i - 1].1 > 0.0);
    assert!(pontos[i + 2].0 == 1.25 && pontos[i + 2].1 > 0.0);
    for tecla in ["nm", "np", "dc"] {
        assert!(saida(tecla, "").grafico.is_none());
    }
}

#[test]
fn leitura_do_d() {
    for (media, leitura) in [
        ("47,19", "desprezível"),
        ("47,2", "pequeno"),
        ("47,5", "médio"),
        ("46,2", "grande"),
    ] {
        let s = saida("dc", &format!("media={media} s=1 s2=1"));
        assert_eq!(fato(&s, "Leitura usual (Cohen)"), leitura, "{media}");
    }
}

#[test]
fn mensagens() {
    for (tecla, mudancas, trecho) in [
        ("im", "n=1", "n precisa ser um inteiro de 2 a 1000000"),
        ("im", "n=2,5", "n precisa ser um inteiro"),
        ("im", "n=1000001", "n precisa ser um inteiro de 2 a 1000000"),
        ("im", "s=0", "O desvio s precisa ser maior que zero"),
        ("im", "s=−1", "O desvio s precisa ser maior que zero"),
        ("im", "conf=0", "maior que 0% e menor que 100%"),
        ("im", "conf=100", "maior que 0% e menor que 100%"),
        ("im", "conf=1e−9", "pelo menos 0,001%"),
        (
            "ip",
            "x=26",
            "O número de sucessos precisa ser um inteiro de 0 a 25",
        ),
        ("ip", "x=−1", "O número de sucessos"),
        ("ip", "x=1,5", "O número de sucessos"),
        ("ip", "n=0", "n precisa ser um inteiro de 1"),
        ("idm", "s2=0", "O desvio s₂ precisa ser maior que zero"),
        ("idm", "n2=1", "n₂ precisa"),
        ("idm", "n=600000 n2=600000", "A soma n₁ + n₂"),
        ("idp", "x=0 x2=30", "erro padrão de Wald é zero"),
        ("idp", "x2=31", "sucessos da amostra 2"),
        (
            "tp",
            "p0=0",
            "A proporção p₀ precisa ser maior que 0 e menor que 1",
        ),
        ("tp", "p0=1", "A proporção p₀"),
        ("tv", "sigma0=0", "O desvio σ₀ precisa ser maior que zero"),
        ("tp2", "x=0 x2=0", "sem variação"),
        ("tp2", "x=25 x2=30", "sem variação"),
        ("nm", "erro_media=0", "O erro precisa ser maior que zero"),
        (
            "np",
            "erro_p=1",
            "O erro precisa ser maior que 0 e menor que 1",
        ),
        ("pw", "alfa=0", "O nível α"),
        ("pw", "alfa=1", "O nível α"),
        ("pw", "alfa=1e−301", "O nível α"),
        ("pw", "sigma=0", "O desvio σ precisa ser maior que zero"),
        ("pw", "n=0", "n precisa"),
        ("dc", "s=0", "O desvio s₁"),
        ("tf", "n=1", "n₁ precisa"),
        ("tm", "mu0=", "“μ₀”"),
    ] {
        let obtida = erro(tecla, mudancas);
        assert!(obtida.contains(trecho), "{tecla} {mudancas}: {obtida}");
    }
}

/// O valor digitado continua ao trocar de tecla só quando a grandeza é a mesma.
#[test]
fn campos_partilhados() {
    let ids = |tecla: &str| -> Vec<String> {
        let campos = Inferencia.campos(tecla, "").into_iter();
        campos.map(|c| c.id).collect()
    };
    assert_eq!(ids("im")[..3], ids("tm")[..3]);
    assert_eq!(ids("idm")[..6], ids("t2")[..]);
    assert_eq!(ids("t2"), ids("dc"));
    assert_eq!(ids("idp")[..4], ids("tp2")[..]);
    // Erro de média e de proporção, e σ e s, são grandezas diferentes.
    assert_ne!(ids("nm")[1], ids("np")[1]);
    assert_ne!(ids("nm")[0], ids("iv")[0]);
}

/// Nunca "aceita H₀", nem probabilidade de H₀ ser verdadeira.
#[test]
fn nunca_aceita() {
    for tecla in Inferencia.teclas() {
        let s = saida(tecla.id, "");
        let passos = s.passos.iter().flat_map(|p| [&p.titulo, &p.conta]);
        let fatos = s.fatos.iter().flat_map(|(nome, valor)| [nome, valor]);
        for texto in passos.chain(fatos) {
            let baixo = texto.to_lowercase();
            assert!(
                !baixo.contains("aceita") && !baixo.contains("verdadeira"),
                "{texto}"
            );
        }
    }
}

/// Média grande e intervalo estreito: nos passos os limites continuam diferentes, e
/// um aviso diz quando o visor não consegue mostrá-los.
#[test]
fn limites_estreitos_nos_passos() {
    let passo = |tecla, mudancas: &str| {
        let s = saida(tecla, mudancas);
        let conta = s.passos.last().unwrap().conta.clone();
        let estreito = avisos(&s).iter().any(|a| a.contains("estreito demais"));
        (conta, estreito)
    };
    let (conta, estreito) = passo("im", "media=1000000000,1 s=0,1 n=25 conf=95");
    assert_eq!(
        conta,
        "1000000000,1 − 0,0412779712326 = 1000000000,05872; \
         1000000000,1 + 0,0412779712326 = 1000000000,14128"
    );
    assert!(!estreito);
    let (conta, estreito) = passo("im", "media=1e15 s=0,1 n=25 conf=95");
    assert!(conta.contains("= 999999999999999,958722;"), "{conta}");
    assert!(conta.ends_with("= 1000000000000000,04128"), "{conta}");
    assert!(estreito);
    let (conta, estreito) = passo("ip", "x=999999999999999 n=1000000000000000 conf=95");
    assert!(conta.contains("= 0,999999999999994335;"), "{conta}");
    assert!(conta.ends_with("= 0,999999999999999823"), "{conta}");
    assert!(estreito);
    assert!(erro("im", "s=5e-324").contains("troque a unidade"));
}
