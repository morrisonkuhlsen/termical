//! Modo Variável aleatória: identidades, bordas e recusas.

#![allow(clippy::unwrap_used, clippy::panic)]

use nucleo::modo::{Entrada, Erro, Grafico, Modo, Resultado, Saida};
use nucleo::modos::variavel::Variavel;
use nucleo::referencia::numerico;

fn calcula(tecla: &str, lista: &str) -> Result<Saida, Erro> {
    Variavel.calcular(&Entrada {
        tecla: tecla.to_owned(),
        lista: lista.to_owned(),
        ..Entrada::default()
    })
}

fn visor(tecla: &str, lista: &str) -> String {
    match calcula(tecla, lista).unwrap().resultado {
        Resultado::Numero { texto, .. } => texto,
        outro => panic!("{outro:?}"),
    }
}

fn erro(lista: &str) -> String {
    calcula("E", lista).unwrap_err().0
}

fn valor(funcao: &str, args: &[f64]) -> f64 {
    numerico(funcao, args).unwrap().unwrap()[0]
}

fn perto(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-13 * b.abs().max(1.0), "{a} {b}");
}

/// Uniforme em 1..n com n que divide uma potência de dez: momentos fechados.
#[test]
fn uniforme_discreta() {
    for n in [1_u32, 2, 4, 5, 8, 10, 20, 25, 50, 100] {
        let v = f64::from(n);
        let args: Vec<f64> = (1..=n).flat_map(|k| [f64::from(k), 1.0 / v]).collect();
        perto(valor("va.E", &args), (v + 1.0) / 2.0);
        perto(valor("va.E2", &args), (v + 1.0) * (2.0 * v + 1.0) / 6.0);
        perto(valor("va.V", &args), (v * v - 1.0) / 12.0);
        perto(valor("va.DP", &args), ((v * v - 1.0) / 12.0).sqrt());
        perto(valor("va.H", &args), v.log2());
    }
}

/// Var(aX + b) = a² Var(X), H não muda com o x, e a ordem não importa.
#[test]
fn identidades() {
    let base = [(0.0, 0.1), (1.0, 0.3), (2.0, 0.4), (3.0, 0.2)];
    let leva = |a: f64, b: f64| -> Vec<f64> {
        base.iter()
            .rev()
            .flat_map(|(x, p)| [a * x + b, *p])
            .collect()
    };
    for (a, b) in [(1.0, 0.0), (-2.0, 7.0), (0.5, -3.0), (10.0, 1e6)] {
        let args = leva(a, b);
        perto(valor("va.E", &args), a * 1.7 + b);
        perto(valor("va.V", &args), a * a * 0.81);
        perto(valor("va.DP", &args), a.abs() * 0.9);
        perto(valor("va.H", &args), 1.846_439_344_671_015_4);
    }
}

/// Média um bilhão de vezes maior que o desvio: em `f64` a variância daria 0.
#[test]
fn variancia_sem_cancelamento() {
    let lista = "1000000000 0,5\n1000000002 0,5";
    assert_eq!(visor("V", lista), "1");
    assert_eq!(visor("DP", lista), "1");
    let passos = calcula("V", lista).unwrap().passos;
    // A conta mostrada, refeita à mão, chega em 1.
    assert_eq!(passos[2].conta, "1000000002000000002 − 1000000001² = 1");
}

#[test]
fn x_repetido_junta_antes_da_entropia() {
    let (junta, separada) = ("1 0,5\n2 0,5", "1 0,5\n2 0,2\n2 0,3");
    for tecla in ["E", "E2", "V", "DP", "H"] {
        assert_eq!(visor(tecla, junta), visor(tecla, separada), "{tecla}");
    }
    let saida = calcula("H", separada).unwrap();
    assert_eq!(saida.passos[0].conta, "P(2) = 0,5");
}

#[test]
fn recusas_dizem_o_que_falta() {
    assert_eq!(
        erro("1 0,333\n2 0,333\n3 0,333"),
        "As P(x) somam 0,999: falta 0,001 para dar 1"
    );
    assert_eq!(
        erro("1 0,6\n2 0,6"),
        "As P(x) somam 1,2: sobra 0,2 para dar 1"
    );
    // Em `f64`, 0,1 dez vezes não soma 1; nos decimais digitados, soma.
    let dez = (0..10).map(|k| format!("{k} 0,1\n")).collect::<String>();
    assert_eq!(visor("E", &dez), "4,5");
    // Faltar 1e−12 em números digitados é erro de digitação, e não ruído.
    assert!(erro("1 0,5\n2 0,499999999999").contains("falta 1e−12"));
    assert!(erro("").contains("vazia"));
    assert!(erro("1 −0,5\n2 1,5").contains("de x = 1 é −0,5"));
    assert!(erro("1 0,5\n2").contains("linha 2"));
    assert!(erro("1 0,5 3").contains("linha 1"));
}

#[test]
fn bordas() {
    // Constante, P(x) = 0 e valores que não cabem em `f64` ao quadrado.
    assert_eq!(visor("V", "7 1"), "0");
    assert_eq!(visor("H", "7 1"), "0");
    assert_eq!(visor("H", "7 1\n8 0"), "0");
    let enorme = "1e200 0,5\n−1e200 0,5";
    assert_eq!(visor("E", enorme), "0");
    assert_eq!(visor("V", enorme), "1e400");
    assert_eq!(visor("DP", enorme), "1e200");
    let minusculo = "1e−200 0,5\n−1e−200 0,5";
    assert_eq!(visor("V", minusculo), "1e−400");
    assert_eq!(visor("DP", minusculo), "1e−200");
    // H perto de 0: p·log₂(1/p) dos dois lados, sem perder 1 − p.
    let p = 1e-9_f64;
    let certo = (p * (1.0 / p).ln() + p - p * p / 2.0) / std::f64::consts::LN_2;
    let h = valor("va.H", &[0.0, 0.999_999_999, 1.0, p]);
    assert!((h / certo - 1.0).abs() < 1e-14, "{h} {certo}");
}

#[test]
fn grafico_so_com_inteiros_proximos() {
    let grafico = |lista: &str| calcula("E", lista).unwrap().grafico;
    let Some(Grafico::Barras { barras, .. }) = grafico("3 0,25\n0 0,75") else {
        panic!();
    };
    assert_eq!(barras, [(0.0, 0.75), (1.0, 0.0), (2.0, 0.0), (3.0, 0.25)]);
    assert!(grafico("0,5 0,5\n1 0,5").is_none());
    assert!(grafico("0 0,5\n500 0,5").is_none());
    assert!(grafico("1e15 0,5\n1e200 0,5").is_none());
}

#[test]
fn passos_com_negativos_e_muitas_linhas() {
    let s = calcula("DP", "−2 0,5\n1 0,5").unwrap();
    let contas: Vec<&str> = s.passos.iter().map(|p| p.conta.as_str()).collect();
    assert_eq!(
        contas,
        [
            "(−2) · 0,5 + 1 · 0,5 = −0,5",
            "(−2)² · 0,5 + 1² · 0,5 = 2,5",
            "2,5 − (−0,5)² = 2,25",
            "√2,25 = 1,5",
        ]
    );
    let dez = (0..10).map(|k| format!("{k} 0,1\n")).collect::<String>();
    assert!(
        calcula("E", &dez).unwrap().passos[0]
            .conta
            .ends_with("+ … = 4,5")
    );
}

#[test]
fn inclusao_escreve_a_linha_e_tem_limite() {
    let inclui = |x: &str, p: &str, lista: String| {
        Variavel.inclui(&Entrada {
            campos: vec![
                ("x".to_owned(), x.to_owned()),
                ("p".to_owned(), p.to_owned()),
            ],
            lista,
            ..Entrada::default()
        })
    };
    assert_eq!(inclui("−0", "0,", String::new()).unwrap(), "0 0");
    assert_eq!(inclui("-2,50", ",5", String::new()).unwrap(), "−2,5 0,5");
    let cheia = "1 0\n".repeat(100);
    assert!(
        inclui("1", "1", cheia)
            .unwrap_err()
            .0
            .contains("100 linhas")
    );
    let demais = "1 0\n".repeat(101);
    assert!(erro(&demais).contains("100 linhas"));
}

/// Cem linhas com todos os algarismos que a memória traz: a conta exata tem de
/// acompanhar a digitação.
#[test]
fn cem_linhas_sao_rapidas() {
    let lista: String = (0..100)
        .map(|k| {
            format!(
                "{} 0,01\n",
                format!("{}", f64::from(k).sqrt()).replace('.', ",")
            )
        })
        .collect();
    let antes = std::time::Instant::now();
    calcula("DP", &lista).unwrap();
    assert!(antes.elapsed().as_millis() < 500, "{:?}", antes.elapsed());
}
