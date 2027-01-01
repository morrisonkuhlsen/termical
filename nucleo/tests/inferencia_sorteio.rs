//! Inferência com entradas sorteadas: o que nunca pode aparecer na tela, limites,
//! dualidade entre intervalo e teste, simetrias, escala, poder e n mínimo.

#![allow(clippy::unwrap_used, clippy::panic)]

use nucleo::formato::{ler_numero, para_campo};
use nucleo::idioma::{Idioma, usar};
use nucleo::modo::{Entrada, Erro, Grafico, Modo, Resultado, Saida, TipoCampo, modos};
use nucleo::referencia::numerico;

/// Xorshift: o mesmo sorteio em toda execução.
struct Sorteio(u64);

impl Sorteio {
    fn unidade(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn ate(&mut self, n: usize) -> usize {
        (self.unidade() * n as f64) as usize
    }

    fn um_de<T: Copy>(&mut self, lista: &[T]) -> T {
        lista[self.ate(lista.len())]
    }

    fn log(&mut self, de: f64, ate: f64) -> f64 {
        (de.ln() + (ate / de).ln() * self.unidade()).exp()
    }

    fn inteiro(&mut self, de: f64, ate: f64) -> f64 {
        self.log(de, ate).round().clamp(de, ate)
    }

    /// Como se digita: um inteiro de até 4 algarismos e uma potência de dez.
    fn digitado(&mut self) -> Decimal {
        Decimal(1 + self.ate(9999) as i64, -(self.ate(4) as i32))
    }

    fn com_sinal(&mut self) -> Decimal {
        let Decimal(m, e) = self.digitado();
        Decimal(if self.ate(2) == 0 { m } else { -m }, e)
    }

    fn confianca(&mut self) -> f64 {
        self.um_de(&[50.0, 80.0, 90.0, 95.0, 98.0, 99.0, 99.9, 99.999])
    }

    /// Sucessos e n, com as pontas 0 e n de vez em quando.
    fn contagem(&mut self, maior: f64) -> [f64; 2] {
        let n = self.inteiro(1.0, maior);
        let x = match self.ate(8) {
            0 => 0.0,
            1 => n,
            _ => (self.unidade() * (n + 1.0)).floor().min(n),
        };
        [x, n]
    }
}

/// m·10^e. Mudar a escala aqui dá outro decimal exato, sem arredondar em `f64`.
#[derive(Clone, Copy, Debug)]
struct Decimal(i64, i32);

impl Decimal {
    fn valor(self) -> f64 {
        format!("{}e{}", self.0, self.1).parse().unwrap()
    }

    fn vezes(self, fator: Decimal) -> Self {
        Self(self.0 * fator.0, self.1 + fator.1)
    }
}

fn inferencia() -> Box<dyn Modo> {
    modos().into_iter().find(|m| m.id() == "inf").unwrap()
}

fn teclas(modo: &dyn Modo) -> Vec<&'static str> {
    modo.teclas().iter().map(|t| t.id).collect()
}

fn calcula(modo: &dyn Modo, tecla: &str, textos: &[String]) -> Result<Saida, Erro> {
    let campos = modo.campos(tecla, "").into_iter();
    modo.calcular(&Entrada {
        tecla: tecla.to_owned(),
        campos: campos.map(|c| c.id).zip(textos.iter().cloned()).collect(),
        ..Entrada::default()
    })
}

fn saida(modo: &dyn Modo, tecla: &str, args: &[f64]) -> Saida {
    let textos: Vec<_> = args
        .iter()
        .map(|v| para_campo(*v, TipoCampo::Numero))
        .collect();
    let s = calcula(modo, tecla, &textos).unwrap_or_else(|e| panic!("{tecla} {args:?}: {e}"));
    confere(&s, &format!("{tecla} {args:?}"));
    s
}

fn nucleo(id: &str, args: &[f64]) -> Vec<f64> {
    numerico(id, args)
        .unwrap()
        .unwrap_or_else(|e| panic!("{id} {args:?}: {e}"))
}

fn fato(s: &Saida, nome: &str) -> String {
    let achado = s.fatos.iter().find(|(n, _)| n == nome);
    achado
        .unwrap_or_else(|| panic!("sem {nome}: {:?}", s.fatos))
        .1
        .clone()
}

/// Um p na tela. O que só tem limite vale zero.
fn p_do_texto(texto: &str) -> f64 {
    if texto.starts_with('<') {
        0.0
    } else {
        ler_numero("p", texto).unwrap()
    }
}

#[track_caller]
fn perto(obtido: f64, esperado: f64, tolerancia: f64, contexto: &str) {
    assert!(
        obtido == esperado || (obtido - esperado).abs() <= tolerancia * esperado.abs(),
        "{contexto}: obtido {obtido:e}, esperado {esperado:e}"
    );
}

/// O que vale para qualquer saída: textos legíveis, números finitos e o contrato do
/// gráfico.
#[track_caller]
fn confere(s: &Saida, caso: &str) {
    let mut textos = vec![&s.linha];
    textos.extend(s.passos.iter().flat_map(|p| [&p.titulo, &p.conta]));
    textos.extend(s.fatos.iter().flat_map(|(nome, valor)| [nome, valor]));
    match &s.resultado {
        Resultado::Numero { texto, valor } => {
            textos.push(texto);
            if let Some(v) = valor {
                assert!(v.is_finite(), "{caso}: {v}");
                perto(ler_numero("visor", texto).unwrap(), *v, 1e-9, caso);
            }
        }
        Resultado::Intervalo { de, ate } => {
            assert!(
                de.is_finite() && ate.is_finite() && de <= ate,
                "{caso}: {de:e} {ate:e}"
            );
        }
        outro => panic!("{caso}: {outro:?}"),
    }
    for texto in textos {
        assert!(!texto.trim().is_empty(), "{caso}: texto vazio");
        let mut palavras = texto.split(|c: char| !c.is_alphabetic());
        let estranha = palavras.any(|p| {
            ["nan", "inf", "infinity"]
                .iter()
                .any(|e| p.eq_ignore_ascii_case(e))
        });
        assert!(!estranha && !texto.contains('∞'), "{caso}: {texto}");
    }
    match &s.grafico {
        None => {}
        Some(Grafico::Curva { pontos, destaque }) => {
            assert!(pontos.len() > 1, "{caso}");
            for lista in [pontos, destaque] {
                for (x, y) in lista {
                    assert!(
                        x.is_finite() && y.is_finite() && *y >= 0.0,
                        "{caso}: ({x:e}, {y:e})"
                    );
                }
                assert!(
                    lista.windows(2).all(|p| p[0].0 <= p[1].0),
                    "{caso}: x diminui"
                );
            }
            let (de, ate) = (pontos[0].0, pontos[pontos.len() - 1].0);
            assert!(de < ate, "{caso}: faixa vazia");
            assert!(
                destaque.iter().all(|(x, _)| (de..=ate).contains(x)),
                "{caso}: destaque fora da faixa"
            );
            assert!(pontos.iter().any(|p| p.1 > 0.0), "{caso}: curva no chão");
        }
        Some(outro) => panic!("{caso}: {outro:?}"),
    }
}

// --------------------------------------------------------- qualquer entrada

/// Número de qualquer tamanho, ou um texto que não é número.
fn texto_qualquer(s: &mut Sorteio, campo: &str) -> String {
    const LIXO: [&str; 22] = [
        "",
        " ",
        "\t",
        "abc",
        "NaN",
        "inf",
        "-inf",
        "1,2,3",
        "1.2",
        "--1",
        "+-2",
        "1e",
        "e5",
        ",",
        "5,",
        ",5",
        "−",
        "1e999",
        "−1e999",
        "1\t2",
        "½",
        "1e99999999999",
    ];
    const BORDAS: [f64; 26] = [
        0.0,
        1.0,
        2.0,
        3.0,
        -1.0,
        0.5,
        5e-324,
        f64::MIN_POSITIVE,
        1e-300,
        2e-300,
        1e-160,
        1e-17,
        0.001,
        0.05,
        0.99999,
        0.9999999999999999,
        99.99999999999999,
        100.0,
        999_999.0,
        1e6,
        1_000_001.0,
        1e12,
        1e15,
        1e16,
        1e160,
        f64::MAX,
    ];
    let valor = match s.ate(20) {
        0 => return s.um_de(&LIXO).to_owned(),
        1..=5 => s.um_de(&BORDAS),
        6 => s.log(5e-324, f64::MAX),
        7 => -s.log(5e-324, f64::MAX),
        8 => s.log(1e-3, 1e3),
        // O que o campo aceita, para a conta chegar ao fim.
        _ => match campo {
            "n" | "n2" => {
                let maior = s.um_de(&[40.0, 5e5, 1e6, 1e15]);
                s.inteiro(1.0, maior)
            }
            "x" | "x2" => s.inteiro(1.0, 1e6) - 1.0,
            "conf" => match s.ate(3) {
                0 => 100.0 - s.log(1e-14, 99.0),
                1 => s.log(1e-3, 99.0),
                _ => s.confianca(),
            },
            "p" | "p0" | "erro_p" | "alfa" => match s.ate(3) {
                0 => s.log(1e-300, 1.0),
                1 => 1.0 - s.log(1e-16, 1.0),
                _ => s.unidade(),
            },
            "media" | "media2" | "mu0" | "diferenca" => match s.ate(3) {
                0 => 1e6 + s.unidade(),
                _ => s.com_sinal().valor(),
            },
            _ => match s.ate(3) {
                0 => s.log(1e-300, 1e300),
                _ => s.digitado().valor(),
            },
        },
    };
    match s.ate(8) {
        // 17 algarismos.
        0 => format!("{valor:.16e}").replace('.', ",").replace('-', "−"),
        1 => format!("  +{}\t", para_campo(valor.abs(), TipoCampo::Numero)),
        _ => para_campo(valor, TipoCampo::Numero),
    }
}

/// Qualquer entrada dá uma saída legível ou uma mensagem.
fn qualquer_entrada(idioma: Idioma, semente: u64, lista: &[&str], quantas: usize) {
    usar(idioma);
    let modo = inferencia();
    let mut s = Sorteio(semente);
    let mut certas = 0;
    for i in 0..quantas {
        let tecla = lista[i % lista.len()];
        let textos: Vec<String> = modo
            .campos(tecla, "")
            .iter()
            .map(|c| {
                let texto = texto_qualquer(&mut s, &c.id);
                if idioma == Idioma::Ingles {
                    texto.replace(',', ".")
                } else {
                    texto
                }
            })
            .collect();
        let caso = format!("{tecla} {textos:?}");
        match calcula(&*modo, tecla, &textos) {
            Ok(saida) => {
                certas += 1;
                confere(&saida, &caso);
            }
            Err(Erro(mensagem)) => {
                let baixo = mensagem.to_lowercase();
                assert!(mensagem.trim().len() > 10, "{caso}: {mensagem}");
                assert!(
                    !baixo.contains("nan") && !baixo.contains(" inf "),
                    "{caso}: {mensagem}"
                );
            }
        }
    }
    assert!(certas > quantas / 12, "só {certas} de {quantas}");
}

const INTERVALOS: [&str; 5] = ["im", "ip", "iv", "idm", "idp"];
const TESTES: [&str; 6] = ["tm", "tp", "tv", "t2", "tp2", "tf"];
const OUTRAS: [&str; 4] = ["nm", "np", "pw", "dc"];

#[test]
fn as_teclas_sao_estas() {
    let modo = inferencia();
    let mut todas = teclas(&*modo);
    let mut listadas = [&INTERVALOS[..], &TESTES, &OUTRAS].concat();
    todas.sort_unstable();
    listadas.sort_unstable();
    assert_eq!(todas, listadas);
}

#[test]
fn qualquer_entrada_nos_intervalos() {
    qualquer_entrada(Idioma::Portugues, 5_001, &INTERVALOS, 1500);
}

#[test]
fn qualquer_entrada_nos_testes() {
    qualquer_entrada(Idioma::Portugues, 5_002, &TESTES, 1500);
}

#[test]
fn qualquer_entrada_no_resto() {
    qualquer_entrada(Idioma::Portugues, 5_003, &OUTRAS, 1500);
}

#[test]
fn qualquer_entrada_em_ingles() {
    let todas = [&INTERVALOS[..], &TESTES, &OUTRAS].concat();
    qualquer_entrada(Idioma::Ingles, 5_004, &todas, 1500);
}

/// Campo que falta, tecla que não existe e milhares de caracteres.
#[test]
fn entrada_sem_forma() {
    let modo = inferencia();
    for idioma in [Idioma::Portugues, Idioma::Ingles] {
        usar(idioma);
        let mensagem = |r: Result<Saida, Erro>, caso: &str| match r {
            Err(Erro(m)) => assert!(m.trim().len() > 10, "{caso}: {m}"),
            Ok(s) => panic!("{caso}: {:?}", s.resultado),
        };
        mensagem(modo.calcular(&Entrada::default()), "sem tecla");
        mensagem(calcula(&*modo, "xyz", &["1".to_owned()]), "tecla xyz");
        for tecla in teclas(&*modo) {
            mensagem(calcula(&*modo, tecla, &[]), tecla);
            let padroes: Vec<String> = modo
                .campos(tecla, "")
                .into_iter()
                .map(|c| c.padrao)
                .collect();
            for i in 0..padroes.len() {
                for ruim in ["", "9 9", "1--1", &"9".repeat(5000), &"x".repeat(5000)] {
                    let mut textos = padroes.clone();
                    ruim.clone_into(&mut textos[i]);
                    mensagem(calcula(&*modo, tecla, &textos), &format!("{tecla} {i}"));
                }
                // Cinco mil casas decimais ainda são um número.
                let mut textos = padroes.clone();
                let marca = frase_da_marca(idioma);
                if !textos[i].contains(marca) {
                    textos[i].push(marca);
                }
                textos[i].push_str(&"0".repeat(5000));
                let (a, b) = (
                    calcula(&*modo, tecla, &textos),
                    calcula(&*modo, tecla, &padroes),
                );
                assert_eq!(a, b, "{tecla} {i}");
            }
        }
    }
}

fn frase_da_marca(idioma: Idioma) -> char {
    if idioma == Idioma::Ingles { '.' } else { ',' }
}

// --------------------------------------------------------------- intervalos

/// Mais confiança, intervalo que contém o outro; e todos contêm a estimativa.
#[test]
fn mais_confianca_mais_largo() {
    let modo = inferencia();
    let mut s = Sorteio(61);
    for i in 0..400 {
        let tecla = INTERVALOS[i % INTERVALOS.len()];
        let (m1, m2) = (s.com_sinal().valor(), s.com_sinal().valor());
        let (s1, s2) = (s.digitado().valor(), s.digitado().valor());
        let (n1, n2) = (s.inteiro(2.0, 4e5), s.inteiro(2.0, 4e5));
        let ([x1, k1], [x2, k2]) = (s.contagem(1e9), s.contagem(1e9));
        let (args, centro) = match tecla {
            "im" => (vec![m1, s1, n1], m1),
            "ip" => (vec![x1, k1], x1 / k1),
            "iv" => (vec![s1, n1], s1 * s1),
            "idm" => (vec![m1, s1, n1, m2, s2, n2], m1 - m2),
            _ => (vec![x1, k1, x2, k2], x1 / k1 - x2 / k2),
        };
        if tecla == "idp" && (x1 == 0.0 || x1 == k1) && (x2 == 0.0 || x2 == k2) {
            continue;
        }
        let mut anterior: Option<(f64, f64)> = None;
        for conf in [1.0, 50.0, 90.0, 95.0, 99.0, 99.9999] {
            let mut args = args.clone();
            args.push(conf);
            let contexto = format!("{tecla} {args:?}");
            let Resultado::Intervalo { de, ate } = saida(&*modo, tecla, &args).resultado else {
                panic!("{contexto}");
            };
            assert_eq!(nucleo(tecla, &args), [de, ate], "{contexto}");
            // Na ponta 0 ou n o limite de Wilson é a própria estimativa.
            if let Some((a, b)) = anterior {
                let ponta = |limite: f64| tecla == "ip" && (limite == 0.0 || limite == 1.0);
                assert!(de < a || ponta(a), "{contexto}: {de:e} {a:e}");
                assert!(ate > b || ponta(b), "{contexto}: {ate:e} {b:e}");
            }
            anterior = Some((de, ate));
            // s² só fica dentro com confiança comum: a χ² é assimétrica.
            if tecla != "iv" || conf >= 90.0 {
                let folga = 4.0 * f64::EPSILON * (m1.abs() + m2.abs() + 1.0);
                let folga = if tecla == "ip" { 0.0 } else { folga };
                assert!(
                    de <= centro + folga && centro - folga <= ate,
                    "{contexto}: [{de:e}; {ate:e}] sem {centro:e}"
                );
            }
            if tecla == "ip" {
                assert!(de >= 0.0 && ate <= 1.0, "{contexto}: [{de:e}; {ate:e}]");
            }
        }
    }
}

/// No limite do intervalo o p do teste é α; fora dele rejeita, e dentro não.
#[test]
fn intervalo_sorteado_concorda_com_o_teste() {
    let mut s = Sorteio(62);
    for i in 0..1200 {
        let conf = s.confianca();
        let alfa = (100.0 - conf) / 100.0;
        let (m, d, n) = (
            s.com_sinal().valor(),
            s.digitado().valor(),
            s.inteiro(2.0, 1e6),
        );
        let (m2, d2, n2) = (
            s.com_sinal().valor(),
            s.digitado().valor(),
            s.inteiro(2.0, 4e5),
        );
        let n1 = n.min(5e5);
        let [x, k] = s.contagem(1e7);
        let (tecla, limites, erro) = match i % 4 {
            0 => ("im", nucleo("im", &[m, d, n, conf]), d / n.sqrt()),
            1 => ("ip", nucleo("ip", &[x, k, conf]), 0.0),
            2 => ("iv", nucleo("iv", &[d, n, conf]), 0.0),
            _ => (
                "idm",
                nucleo("idm", &[m, d, n1, m2, d2, n2, conf]),
                (d * d / n1 + d2 * d2 / n2).sqrt(),
            ),
        };
        let p = |limite: f64| match tecla {
            "im" => nucleo("tm", &[m, d, n, limite])[1],
            "ip" => nucleo("tp", &[x, k, limite])[1],
            "iv" => nucleo("tv", &[d, n, limite.sqrt()])[1],
            // H₀: μ₁ − μ₂ = limite é testar médias m₁ − limite e m₂.
            _ => nucleo("t2", &[m - limite, d, n1, m2, d2, n2])[1],
        };
        let caso = format!("{tecla} {:?} conf {conf}", [m, d, n, m2, d2, n1, n2, x, k]);
        for limite in limites.iter().copied() {
            if tecla == "ip" && (limite == 0.0 || limite == 1.0) {
                continue;
            }
            // O limite arredondado move a estatística, e ela move o p em até
            // f(t)·Δt, que é menor que α·(|t| + 1)·Δt com folga.
            let move_t = match tecla {
                "im" | "idm" => (limite.abs() + m.abs() + m2.abs()) / erro * f64::EPSILON,
                "ip" => k.sqrt() / limite.min(1.0 - limite).sqrt() * limite * f64::EPSILON,
                _ => n.sqrt() * f64::EPSILON,
            };
            perto(p(limite), alfa, 1e-11 + 30.0 * move_t, &caso);
        }
        let largura = limites[1] - limites[0];
        let (fora, dentro) = (
            [limites[0] - 0.01 * largura, limites[1] + 0.01 * largura],
            [limites[0] + 0.01 * largura, limites[1] - 0.01 * largura],
        );
        let existe = |v: f64| match tecla {
            "ip" => v > 0.0 && v < 1.0,
            "iv" => v > 0.0,
            _ => true,
        };
        for v in fora.into_iter().filter(|v| existe(*v)) {
            assert!(p(v) < alfa, "{caso}: {v:e} fora e não rejeita");
        }
        for v in dentro.into_iter().filter(|v| existe(*v)) {
            assert!(p(v) > alfa, "{caso}: {v:e} dentro e rejeita");
        }
    }
}

/// Trocar sucesso por fracasso espelha Wilson.
#[test]
fn wilson_espelhado() {
    let mut s = Sorteio(63);
    for _ in 0..1500 {
        let [x, n] = s.contagem(1e15);
        let conf = s.confianca();
        let (a, b) = (nucleo("ip", &[x, n, conf]), nucleo("ip", &[n - x, n, conf]));
        for (a, b) in [(a[0], b[1]), (a[1], b[0])] {
            assert!(
                (a + b - 1.0).abs() <= 4.0 * f64::EPSILON,
                "{x} {n} {conf}: {a:e} {b:e}"
            );
        }
    }
}

// ------------------------------------------------------------------ testes

/// Argumentos comuns de um teste de duas amostras, na ordem 1, 2.
fn duas_amostras(s: &mut Sorteio, tecla: &str) -> Option<[Vec<f64>; 2]> {
    Some(match tecla {
        "tf" => [(); 2].map(|()| vec![s.digitado().valor(), s.inteiro(2.0, 1e6)]),
        "tp2" | "idp" => {
            let pares = [(); 2].map(|()| s.contagem(1e9).to_vec());
            if pares.iter().all(|p| p[0] == 0.0 || p[0] == p[1]) {
                return None;
            }
            pares
        }
        _ => [(); 2].map(|()| {
            vec![
                s.com_sinal().valor(),
                s.digitado().valor(),
                s.inteiro(2.0, 5e5),
            ]
        }),
    })
}

#[test]
fn trocar_as_amostras() {
    let mut s = Sorteio(71);
    let mut feitas = 0;
    for i in 0..1500 {
        let tecla = ["t2", "tp2", "tf", "dc", "idm", "idp"][i % 6];
        let Some([a, b]) = duas_amostras(&mut s, tecla) else {
            continue;
        };
        let conf = s.confianca();
        let junta = |a: &[f64], b: &[f64]| {
            let mut args = [a, b].concat();
            if tecla.starts_with('i') {
                args.push(conf);
            }
            nucleo(tecla, &args)
        };
        let (ida, volta) = (junta(&a, &b), junta(&b, &a));
        let caso = format!("{tecla} {a:?} {b:?} {conf}");
        match tecla {
            "idm" | "idp" => assert_eq!(ida, [-volta[1], -volta[0]], "{caso}"),
            "dc" => assert_eq!(ida[0], -volta[0], "{caso}"),
            "tf" => {
                perto(ida[0] * volta[0], 1.0, 4e-16, &caso);
                if ida[1] > 1e-290 {
                    // F arredondado muda o p em até F·f(F)·ε, que cresce com √ν.
                    perto(ida[1], volta[1], 1e-11, &caso);
                }
            }
            _ => assert_eq!((ida[0], ida[1]), (-volta[0], volta[1]), "{caso}"),
        }
        feitas += 1;
    }
    assert!(feitas > 1300, "{feitas}");
}

/// Trocar de unidade, ou somar o mesmo às médias, não muda nem um bit: a conta é
/// em fração exata.
#[test]
fn unidade_e_origem() {
    let mut s = Sorteio(72);
    for i in 0..1200 {
        let tecla = ["tm", "tv", "t2", "tf", "dc", "pw", "nm"][i % 7];
        let (m1, m2, s1, s2) = (s.com_sinal(), s.com_sinal(), s.digitado(), s.digitado());
        let (n1, n2) = (s.inteiro(2.0, 5e5), s.inteiro(2.0, 5e5));
        let fator = Decimal(1 + s.ate(999) as i64, s.ate(40) as i32 - 20);
        let origem = s.com_sinal();
        // Soma exata de dois decimais com até 3 casas.
        let mais = |a: Decimal| {
            let milesimos = |d: Decimal| d.0 * 10_i64.pow((d.1 + 3) as u32);
            Decimal(milesimos(a) + milesimos(origem), -3)
        };
        let conta = |m1: Decimal, m2: Decimal, s1: Decimal, s2: Decimal| {
            let (m1, m2, s1, s2) = (m1.valor(), m2.valor(), s1.valor(), s2.valor());
            let args = match tecla {
                "tm" => vec![m1, s1, n1, m2],
                "tv" => vec![s1, n1, s2],
                "t2" | "dc" => vec![m1, s1, n1, m2, s2, n2],
                "tf" => vec![s1, n1, s2, n2],
                "pw" => vec![m1, s1, n1, 0.05],
                _ => vec![s1, s2, 95.0],
            };
            numerico(tecla, &args).unwrap()
        };
        let base = conta(m1, m2, s1, s2);
        let caso = format!("{tecla} {m1:?} {m2:?} {s1:?} {s2:?} {n1} {n2}");
        let escala = [m1, m2, s1, s2].map(|d| d.vezes(fator));
        let mudada = conta(escala[0], escala[1], escala[2], escala[3]);
        assert_eq!(base, mudada, "{caso} × {fator:?}");
        if matches!(tecla, "tm" | "t2" | "dc") {
            assert_eq!(
                base,
                conta(mais(m1), mais(m2), s1, s2),
                "{caso} + {origem:?}"
            );
        }
    }
}

/// Esquerda + direita = 1, e o bilateral é o dobro da menor.
#[test]
fn os_dois_lados_somam_um() {
    let modo = inferencia();
    let mut s = Sorteio(73);
    for i in 0..900 {
        let tecla = TESTES[i % TESTES.len()];
        let args = match tecla {
            "tm" => {
                let m = s.com_sinal();
                // μ₀ perto da média, para o p não ser sempre minúsculo.
                let d = s.digitado().valor();
                let n = s.inteiro(2.0, 1e6);
                let passo = d / n.sqrt() * 6.0 * (s.unidade() - 0.5);
                vec![m.valor(), d, n, m.valor() + passo]
            }
            "tp" => {
                let [x, n] = s.contagem(1e4);
                vec![x, n, 0.001 + 0.998 * s.unidade()]
            }
            "tv" => {
                let (d, n) = (s.digitado().valor(), s.inteiro(2.0, 1e4));
                vec![d, n, d * s.log(0.8, 1.25)]
            }
            _ => {
                let Some([a, mut b]) = duas_amostras(&mut s, tecla) else {
                    continue;
                };
                if tecla == "tf" {
                    b[0] = a[0] * s.log(0.9, 1.1);
                }
                [a, b].concat()
            }
        };
        let saida = saida(&*modo, tecla, &args);
        let caso = format!("{tecla} {args:?}");
        let [esquerda, direita] = ["p unilateral à esquerda", "p unilateral à direita"]
            .map(|nome| p_do_texto(&fato(&saida, nome)));
        assert!((esquerda + direita - 1.0).abs() < 2e-10, "{caso}");
        let Resultado::Numero { texto, .. } = &saida.resultado else {
            panic!("{caso}");
        };
        let p = nucleo(tecla, &args)[1];
        let (menor, mostrado) = (esquerda.min(direita), p_do_texto(texto));
        if mostrado > 0.0 {
            perto(mostrado, p, 1e-9, &caso);
        }
        // O dobro pode caber quando a cauda sozinha já é só um limite.
        if menor > 0.0 {
            perto((2.0 * menor).min(1.0), p, 1e-9, &caso);
        }
        assert!((0.0..=1.0).contains(&p), "{caso}: {p:e}");
        let decide = fato(&saida, "Com α = 0,05");
        assert_eq!(decide.starts_with("rejeita"), p <= 0.05, "{caso}: {p:e}");
    }
}

// ---------------------------------------------------------- poder e n mínimo

#[test]
fn poder_cresce_com_n_e_completa_beta() {
    let modo = inferencia();
    let mut s = Sorteio(81);
    for _ in 0..150 {
        let (diferenca, sigma) = (s.com_sinal().valor(), s.digitado().valor());
        let alfa = s.um_de(&[1e-250, 1e-9, 0.001, 0.01, 0.05, 0.1, 0.5, 0.9]);
        let mut anterior = alfa;
        for n in [1.0, 2.0, 5.0, 30.0, 31.0, 1000.0, 1e7, 1e15] {
            let args = [diferenca, sigma, n, alfa];
            let caso = format!("pw {args:?}");
            let poder = nucleo("pw", &args)[0];
            let folga = 1.0 - 1e-12;
            assert!(
                poder >= anterior * folga && poder <= 1.0,
                "{caso}: {poder:e} depois de {anterior:e}"
            );
            anterior = poder;
            let saida = saida(&*modo, "pw", &args);
            let beta = p_do_texto(&fato(&saida, "Erro tipo II (β)"));
            assert!((beta + poder - 1.0).abs() < 1e-9, "{caso}: β {beta:e}");
        }
    }
}

/// n cumpre a margem e n − 1 não, visto pela cauda além de E·√n/σ.
#[test]
fn n_minimo_sorteado() {
    let mut s = Sorteio(82);
    let mut feitas = 0;
    for i in 0..1500 {
        let conf = s.confianca();
        let (tecla, a, erro, sigma) = if i % 2 == 0 {
            let sigma = s.digitado().valor();
            let erro = Decimal(1 + s.ate(999) as i64, -3).valor() * sigma.min(50.0);
            ("nm", sigma, erro, sigma)
        } else {
            let p = Decimal(1 + s.ate(998) as i64, -3).valor();
            let erro = Decimal(1 + s.ate(999) as i64, -4).valor();
            ("np", p, erro, (p * (1.0 - p)).sqrt())
        };
        let n = nucleo(tecla, &[a, erro, conf])[0];
        let meia = (100.0 - conf) / 200.0;
        let alem = |n: f64| nucleo("N.sf", &[0.0, 1.0, erro * n.sqrt() / sigma])[0];
        let caso = format!("{tecla} {a} {erro} {conf}: n {n}");
        assert!(n.fract() == 0.0 && n >= 1.0, "{caso}");
        assert!(alem(n) <= meia * (1.0 + 1e-12), "{caso} não cumpre");
        assert!(
            n == 1.0 || alem(n - 1.0) > meia * (1.0 - 1e-12),
            "{caso}: um a menos cumpre"
        );
        feitas += 1;
    }
    assert!(feitas == 1500);
}
