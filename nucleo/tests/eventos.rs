//! Modo Eventos: identidades, entradas impossíveis e independência.

#![allow(clippy::unwrap_used, clippy::panic)]

use nucleo::modo::{Entrada, Erro, Modo, Resultado, Saida};
use nucleo::modos::eventos::Eventos;
use nucleo::referencia::numerico;

fn calcula(tecla: &str, textos: &[&str]) -> Result<Saida, Erro> {
    let campos = Eventos.campos(tecla, "").into_iter();
    Eventos.calcular(&Entrada {
        tecla: tecla.to_owned(),
        campos: campos
            .zip(textos)
            .map(|(c, t)| (c.id, (*t).to_owned()))
            .collect(),
        ..Entrada::default()
    })
}

fn visor(tecla: &str, textos: &[&str]) -> String {
    match calcula(tecla, textos).unwrap().resultado {
        Resultado::Numero { texto, .. } | Resultado::Texto(texto) => texto,
        outro => panic!("{outro:?}"),
    }
}

fn erro(tecla: &str, textos: &[&str]) -> String {
    calcula(tecla, textos).unwrap_err().0
}

fn valor(funcao: &str, args: &[f64]) -> f64 {
    numerico(funcao, args).unwrap().unwrap()[0]
}

/// Em `f64`, 0,3 · 0,3 ≠ 0,09 e 0,1 + 0,2 ≠ 0,3.
#[test]
fn independencia_com_os_decimais_digitados() {
    for i in 0..=20_u32 {
        for j in 0..=20_u32 {
            let texto = |v: u32, casas: usize| {
                let escala = 10_u32.pow(casas as u32);
                format!("{},{:0casas$}", v / escala, v % escala)
            };
            let (a, b) = (texto(i * 5, 2), texto(j * 5, 2));
            let certo = texto(i * j * 25, 4);
            assert_eq!(visor("ind", &[&a, &b, &certo]), "Sim", "{a} {b} {certo}");
            // Um milésimo a mais já não é, quando ainda é possível.
            let quase = texto(i * j * 25 + 10, 4);
            if let Ok(s) = calcula("ind", &[&a, &b, &quase]) {
                assert_eq!(s.resultado, Resultado::Texto("Não".to_owned()));
            }
        }
    }
    assert_eq!(visor("ind", &["0,3", "0,3", "0,090000000001"]), "Não");
    assert_eq!(visor("ind", &["1e−8", "1e−8", "0"]), "Não");
}

/// Valores que vêm da memória chegam arredondados.
#[test]
fn independencia_com_valores_de_outra_conta() {
    let texto = |v: f64| format!("{v}").replace('.', ",");
    let (terco, nono) = (texto(1.0 / 3.0), texto(1.0 / 9.0));
    assert_eq!(visor("ind", &[&terco, &terco, &nono]), "Sim");
    assert_eq!(visor("ind", &[&terco, &terco, "0,1111"]), "Não");
    // P(A∩B) = P(B) a menos do arredondamento não é erro.
    let soma = texto(0.1 + 0.2);
    assert_eq!(visor("cond", &[&soma, "0,3"]), "1");
}

#[test]
fn entradas_impossiveis_dizem_a_regra() {
    let contem = |tecla: &str, textos: &[&str], trecho: &str| {
        let mensagem = erro(tecla, textos);
        assert!(mensagem.contains(trecho), "{tecla} {textos:?}: {mensagem}");
    };
    contem(
        "un",
        &["0,4", "0,5", "0,45"],
        "não pode passar de P(A), que é 0,4",
    );
    contem(
        "un",
        &["0,5", "0,4", "0,45"],
        "não pode passar de P(B), que é 0,4",
    );
    contem("un", &["0,8", "0,7", "0,4"], "P(A∩B) é pelo menos 0,5");
    contem("ind", &["0,8", "0,7", "0,4"], "P(A∩B) é pelo menos 0,5");
    contem(
        "cond",
        &["0,6", "0,5"],
        "não pode passar de P(B), que é 0,5",
    );
    contem("cond", &["0", "0"], "P(B) precisa ser maior que 0");
    contem("cond", &["0,2", "0"], "P(B) precisa ser maior que 0");
    contem(
        "dif",
        &["0,4", "0,41"],
        "não pode passar de P(A), que é 0,4",
    );
    contem("bay", &["0,4", "0", "0"], "P(B) dá 0");
    contem("odds", &["1"], "menor que 1");
    contem(
        "un",
        &["1,2", "0,5", "0,2"],
        "“P(A)” pede uma probabilidade",
    );
    contem(
        "tot",
        &["0,4", "0,9", "−0,1"],
        "“P(B|Aᶜ)” pede uma probabilidade",
    );
    contem("comp", &["40"], "de 0 a 1");
    for n in ["0", "2,5", "−1", "1000000001"] {
        contem("um", &["0,4", n], "pede um inteiro de 1");
    }
    // Nos limites a conta existe.
    assert_eq!(visor("un", &["0,8", "0,7", "0,5"]), "1");
    assert_eq!(visor("un", &["0,1", "0,2", "0"]), "0,3");
    assert_eq!(visor("cond", &["0,5", "0,5"]), "1");
}

/// O arredondamento não estraga valores pequenos nem próximos de 1.
#[test]
fn sem_perda_nas_pontas() {
    assert_eq!(visor("comp", &["0,999999999999"]), "1e−12");
    assert_eq!(visor("dif", &["0,3", "0,299999999999"]), "1e−12");
    assert_eq!(visor("um", &["0,00001", "10"]), "0,00009999550012");
    assert_eq!(visor("um", &["1e−200", "3"]), "3e−200");
    assert_eq!(visor("um", &["1", "5"]), "1");
    assert_eq!(visor("um", &["0", "5"]), "0");
    // 1 − p sai dos decimais digitados: 0,000000000001².
    let fatos = calcula("um", &["0,999999999999", "2"]).unwrap().fatos;
    assert_eq!(fatos[0].1, "1e−24");
    // Um sumiço não aparece como zero.
    let fatos = calcula("um", &["0,9", "1000"]).unwrap().fatos;
    assert_eq!(fatos[0].1, "< 1e−307");
}

#[test]
fn chance_e_o_logaritmo() {
    let log = |a: &str| calcula("odds", &[a]).unwrap().fatos[0].1.clone();
    assert_eq!(visor("odds", &["0,8"]), "4");
    assert_eq!(log("0,5"), "0");
    assert_eq!(log("0"), "−∞");
    // ln(0,8/0,2) = ln 4.
    assert_eq!(log("0,8"), "1,386294361");
    // Perto de 1/2, ln(p/(1−p)) = 2·artanh(2p − 1) ≈ 4(p − 1/2).
    assert_eq!(log("0,500000000001"), "4e−12");
}

/// As teclas contam a mesma história entre si.
#[test]
fn identidades() {
    for i in 1..20 {
        for j in 1..20 {
            let (a, b) = (f64::from(i) / 20.0, f64::from(j) / 20.0);
            let perto = |x: f64, y: f64| {
                assert!((x - y).abs() <= 1e-14, "{x} {y} com {a} {b}");
            };
            let c = 0.3;
            // P(A∩B) = P(B|A) · P(A), e P(A|B) = P(A∩B) / P(B).
            let (ab, pb) = (valor("inter", &[c, a]), valor("tot", &[a, c, b]));
            perto(valor("cond", &[ab, pb]), valor("bay", &[a, c, b]));
            // P(A∪B) = P(A−B) + P(B).
            let ab = valor("inter", &[a, b]);
            perto(valor("un", &[a, b, ab]), valor("dif", &[a, ab]) + b);
            // Com independência, a união é pelo menos um em dois.
            perto(
                valor("un", &[a, a, valor("inter", &[a, a])]),
                valor("um", &[a, 2.0]),
            );
            let o = valor("odds", &[a]);
            perto(o / (1.0 + o), a);
            perto(valor("comp", &[a]) + a, 1.0);
        }
    }
}

#[test]
fn passos_e_texto_copiado() {
    let s = calcula("bay", &["0,01", "0,95", "0,05"]).unwrap();
    assert_eq!(s.linha, "P(A|B) = 0,0095 / 0,059");
    let contas: Vec<&str> = s.passos.iter().map(|p| p.conta.as_str()).collect();
    assert_eq!(
        contas,
        [
            "P(A) · P(B|A) + P(Aᶜ) · P(B|Aᶜ)",
            "1 − 0,01 = 0,99",
            "0,01 · 0,95 + 0,99 · 0,05 = 0,059",
            "0,01 · 0,95 = 0,0095",
            "0,0095 / 0,059 = 0,1610169492",
        ]
    );
    assert_eq!(
        Eventos.conta_copiada(&s.linha, "0,1610169492"),
        "P(A|B) = 0,0095 / 0,059 = 0,1610169492"
    );
    let s = calcula("ind", &["0,4", "0,5", "0,2"]).unwrap();
    assert_eq!(
        Eventos.conta_copiada(&s.linha, "Sim"),
        "Independentes? 0,4 · 0,5 e P(A∩B) = 0,2: Sim"
    );
}
