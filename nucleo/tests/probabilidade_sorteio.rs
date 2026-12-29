//! Probabilidade com parâmetros sorteados em toda a faixa aceita: propriedades,
//! identidades entre distribuições, momentos por integração, textos e gráfico.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::f64::consts::PI;

use nucleo::distribuicoes::{Chance, Distribuicao, Evento, Momento, diferenca};
use nucleo::formato::{ler_numero, numero, para_campo};
use nucleo::idioma::{Idioma, usar};
use nucleo::modo::{Entrada, Grafico, Modo, Resultado, Saida, TipoCampo};
use nucleo::modos::probabilidade::Probabilidade;

const IDS: [&str; 15] = [
    "N", "t", "Q", "F", "U", "E", "G", "B", "L", "W", "Bin", "P", "Geo", "BN", "H",
];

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

    /// Uniforme no logaritmo.
    fn log(&mut self, de: f64, ate: f64) -> f64 {
        (de.ln() + (ate / de).ln() * self.unidade()).exp()
    }

    fn entre(&mut self, de: f64, ate: f64) -> f64 {
        de + (ate - de) * self.unidade()
    }

    fn sucesso(&mut self, menor: f64) -> f64 {
        let p = if self.ate(2) == 0 {
            self.entre(menor, 1.0)
        } else {
            self.log(menor, 1.0)
        };
        curto(p, 6).clamp(menor, 1.0)
    }

    /// Parâmetros comuns em dois de cada três sorteios, e nos limites no resto.
    fn parametros(&mut self, id: &str) -> Vec<f64> {
        let extremo = self.ate(3) == 0;
        let casos = 1 + self.ate(6);
        let mut log = |comum: (f64, f64), limite: (f64, f64)| {
            let (de, ate) = if extremo { limite } else { comum };
            curto(self.log(de, ate), casos).clamp(limite.0, limite.1)
        };
        const GRAUS: ((f64, f64), (f64, f64)) = ((0.3, 300.0), (0.1, 1e6));
        const ESCALA: ((f64, f64), (f64, f64)) = ((0.01, 1000.0), (1e-90, 1e90));
        match id {
            "N" => {
                let sigma = log(ESCALA.0, ESCALA.1);
                vec![curto(self.entre(-50.0, 50.0) * sigma, 5), sigma]
            }
            "t" | "Q" => vec![log(GRAUS.0, GRAUS.1)],
            "F" | "B" => vec![log(GRAUS.0, GRAUS.1), log(GRAUS.0, GRAUS.1)],
            "U" => {
                let largura = log(ESCALA.0, ESCALA.1);
                let min = curto(self.entre(-3.0, 3.0) * largura, 4);
                vec![min, curto(min + largura, 6)]
            }
            "E" => vec![log(ESCALA.0, ESCALA.1)],
            "G" => vec![log(GRAUS.0, GRAUS.1), log(ESCALA.0, ESCALA.1)],
            "L" => {
                let sigma = log((0.1, 2.0), (0.001, 5.0));
                let mu = if extremo { 50.0 } else { 3.0 };
                vec![curto(self.entre(-mu, mu), 4), sigma]
            }
            "W" => vec![log((0.4, 10.0), (0.1, 1000.0)), log(ESCALA.0, ESCALA.1)],
            "Bin" => vec![log((1.0, 500.0), (1.0, 1e6)).floor(), self.sucesso(1e-6)],
            "P" => vec![log((0.1, 200.0), (1e-10, 1e6))],
            "Geo" => vec![self.sucesso(if extremo { 1e-6 } else { 0.01 })],
            "BN" => vec![
                log((1.0, 30.0), (1.0, 1000.0)).floor(),
                self.sucesso(if extremo { 1e-3 } else { 0.03 }),
            ],
            _ => {
                let total = log((1.0, 1000.0), (1.0, 1e6)).floor();
                let parte = |u: f64| (u * total).round();
                vec![total, parte(self.unidade()), parte(self.unidade()).max(1.0)]
            }
        }
    }

    fn probabilidade(&mut self) -> f64 {
        let p = match self.ate(4) {
            0 => self.log(1e-250, 0.5),
            1 => self.log(1e-12, 0.5),
            _ => self.entre(1e-6, 0.999_999),
        };
        curto(p, 1 + self.ate(10))
    }

    /// Um x onde a distribuição tem massa, escrito com poucos algarismos.
    fn ponto(&mut self, d: &Distribuicao) -> Option<f64> {
        let p = self.probabilidade();
        let x = if self.ate(2) == 0 {
            d.quantil(p)
        } else {
            d.quantil_superior(p)
        };
        let algarismos = if d.discreta() { 17 } else { 4 + self.ate(9) };
        x.ok().map(|x| curto(x, algarismos))
    }
}

/// `valor` com `n` algarismos, como quem digita.
fn curto(valor: f64, n: usize) -> f64 {
    let texto = format!("{valor:.*e}", n.max(1) - 1);
    texto.parse::<f64>().unwrap() + 0.0
}

/// `quantas` distribuições de cada tipo, com o texto que as identifica.
fn sorteadas(semente: u64, quantas: usize, mut faz: impl FnMut(&mut Sorteio, &Distribuicao, &str)) {
    let mut s = Sorteio(semente);
    let mut feitas = 0;
    for i in 0..quantas * IDS.len() {
        let id = IDS[i % IDS.len()];
        let parametros = s.parametros(id);
        if let Ok(d) = Distribuicao::nova(id, &parametros) {
            feitas += 1;
            faz(&mut s, &d, &format!("{id} {parametros:?}"));
        }
    }
    assert!(feitas > quantas * IDS.len() * 9 / 10, "só {feitas}");
}

fn nova(id: &str, parametros: &[f64]) -> Distribuicao {
    Distribuicao::nova(id, parametros).unwrap()
}

#[track_caller]
fn perto(obtido: f64, esperado: f64, tolerancia: f64, contexto: &str) {
    let erro = (obtido - esperado).abs() / esperado.abs();
    assert!(
        obtido == esperado || erro <= tolerancia,
        "{contexto}: obtido {obtido:e}, esperado {esperado:e}, erro {erro:e}"
    );
}

// ------------------------------------------------------------ propriedades

#[test]
fn caudas_e_eventos_coerentes() {
    sorteadas(20_261_223, 250, |s, d, caso| {
        let (Some(a), Some(b)) = (s.ponto(d), s.ponto(d)) else {
            return;
        };
        let (a, b) = (a.min(b), a.max(b));
        let contexto = format!("{caso} a {a:e} b {b:e}");
        let (ca, cb) = (d.caudas(a).unwrap(), d.caudas(b).unwrap());
        for c in [ca, cb] {
            assert!((0.0..=1.0).contains(&c.ate) && (0.0..=1.0).contains(&c.acima));
            assert!((c.ate + c.acima - 1.0).abs() <= 1e-14, "{contexto}: {c:?}");
        }
        let folga = 1.0 + 1e-13;
        assert!(
            ca.ate <= cb.ate * folga && cb.acima <= ca.acima * folga,
            "{contexto}"
        );
        assert!(d.densidade(a) >= 0.0 && d.densidade(b) >= 0.0, "{contexto}");

        let p = |e| d.probabilidade(e).unwrap();
        let (menor, ate) = (p(Evento::Menor(a)), p(Evento::Ate(a)));
        let (maior, ao_menos) = (p(Evento::Maior(a)), p(Evento::AoMenos(a)));
        let troca = |c: Chance| Chance {
            p: c.complemento,
            complemento: c.p,
        };
        assert_eq!(ate, troca(maior), "{contexto}");
        assert_eq!(menor, troca(ao_menos), "{contexto}");
        if d.discreta() {
            assert!(menor.p <= ate.p && maior.p <= ao_menos.p, "{contexto}");
            // O salto se vê pelo lado em que não some no arredondamento.
            let salto = if ate.p < 0.5 {
                ate.p - menor.p
            } else {
                ao_menos.p - maior.p
            };
            let maior_lado = if ate.p < 0.5 { ate.p } else { ao_menos.p };
            let erro = (salto - d.densidade(a)).abs();
            assert!(erro <= 1e-11 * maior_lado, "{contexto}: {salto:e}");
        } else {
            assert_eq!((menor, ao_menos), (ate, maior), "{contexto}");
        }
    });
}

#[test]
fn quantil_sorteado_vai_e_volta() {
    sorteadas(4_242, 250, |s, d, caso| {
        let p = s.probabilidade();
        let min = d.suporte().0;
        for acima in [false, true] {
            let x = if acima {
                d.quantil_superior(p)
            } else {
                d.quantil(p)
            };
            let Ok(x) = x else { continue };
            let contexto = format!("{caso} p {p:e} acima {acima} x {x:e}");
            let cauda = |x: f64| {
                let c = d.caudas(x).unwrap();
                if acima { c.acima } else { c.ate }
            };
            let v = cauda(x);
            if d.discreta() {
                // Atende, e o anterior não. A folga é a do código, 64 ulp.
                let atende = |v: f64| {
                    if acima {
                        v <= p * (1.0 + 2e-14)
                    } else {
                        v >= p * (1.0 - 2e-14)
                    }
                };
                assert!(atende(v), "{contexto}: {v:e}");
                assert!(
                    x == min || !atende(cauda(x - 1.0)),
                    "{contexto}: há um menor"
                );
            } else if d.densidade(x) > 1e-290 {
                let folga = (d.densidade(x) * x.abs() + p) * 1e-12;
                assert!((v - p).abs() <= folga, "{contexto}: volta {v:e}");
            }
        }
    });
}

/// Gauss–Legendre de 5 pontos, DLMF 3.5(v).
fn gauss(f: &dyn Fn(f64) -> f64, de: f64, ate: f64) -> f64 {
    const NOS: [(f64, f64); 3] = [
        (0.0, 0.568_888_888_888_888_9),
        (0.538_469_310_105_683_1, 0.478_628_670_499_366_47),
        (0.906_179_845_938_664, 0.236_926_885_056_189_08),
    ];
    let (centro, meio) = (f64::midpoint(de, ate), (ate - de) / 2.0);
    let par = |x: f64| f(centro - meio * x) + f(centro + meio * x);
    meio * (NOS[0].1 * f(centro) + NOS[1].1 * par(NOS[1].0) + NOS[2].1 * par(NOS[2].0))
}

/// Divide ao meio até as metades concordarem com o todo.
fn refina(f: &dyn Fn(f64) -> f64, de: f64, ate: f64, inteiro: f64, total: f64, fundo: u32) -> f64 {
    let centro = f64::midpoint(de, ate);
    let (a, b) = (gauss(f, de, centro), gauss(f, centro, ate));
    let total = total.max(a + b);
    if fundo == 0 || (a + b - inteiro).abs() <= 1e-12 * total {
        return a + b;
    }
    refina(f, de, centro, a, total, fundo - 1) + refina(f, centro, ate, b, total, fundo - 1)
}

/// Massa de a até b pela densidade: soma nas discretas e, nas contínuas, integral
/// de Gauss em ln x, sem passar pelas acumuladas.
fn massa(d: &Distribuicao, a: f64, b: f64) -> f64 {
    if d.discreta() {
        let (min, max) = d.suporte();
        let (de, ate) = (a.ceil().max(min), b.floor().min(max));
        let quantos = (ate - de + 1.0).max(0.0) as u32;
        // Das pontas mais leves para dentro, para somar os pequenos primeiro.
        let mut termos: Vec<f64> = (0..quantos)
            .map(|i| d.densidade(de + f64::from(i)))
            .collect();
        termos.sort_by(f64::total_cmp);
        return termos.iter().sum();
    }
    // Com x = a·(b/a)^u quando a faixa é larga.
    let razao = b / a;
    let integra = |f: &dyn Fn(f64) -> f64| {
        let pedacos: Vec<f64> = (0..20)
            .map(|i| gauss(f, f64::from(i) / 20.0, f64::from(i + 1) / 20.0))
            .collect();
        let total = pedacos.iter().sum();
        (0..20)
            .zip(pedacos)
            .map(|(i, p)| {
                refina(
                    f,
                    f64::from(i) / 20.0,
                    f64::from(i + 1) / 20.0,
                    p,
                    total,
                    20,
                )
            })
            .sum::<f64>()
    };
    if razao > 1.2 {
        let ln = razao.ln();
        integra(&|u| {
            let x = a * (u * ln).exp();
            d.densidade(x.min(b)) * x * ln
        })
    } else {
        let largura = diferenca(b, a);
        integra(&|u| d.densidade((a + largura * u).min(b))) * largura
    }
}

/// a = b, faixa estreita, faixa na cauda e pontas que não são inteiras.
#[test]
fn a_ate_b_e_a_massa_entre_eles() {
    let mut conferidas = 0;
    sorteadas(777, 120, |s, d, caso| {
        let Some(a) = s.ponto(d) else { return };
        let (min, max) = d.suporte();
        let b = if d.discreta() {
            match s.ate(4) {
                0 => a,
                1 => a + 0.5,
                2 => a + s.log(1.0, 30.0).floor(),
                _ => a + s.log(1.0, 500.0).floor() + 0.25,
            }
        } else if a <= min.max(0.0) {
            return;
        } else {
            let mais = match s.ate(3) {
                0 => s.log(1e-10, 1e-6),
                1 => s.log(1e-5, 1e-2),
                _ => s.log(0.01, 1.0),
            };
            curto(a * (1.0 + mais), 15)
        };
        let a = if d.discreta() && s.ate(3) == 0 {
            a - 0.3
        } else {
            a
        };
        if !d.discreta() && b >= max {
            return;
        }
        let esperado = massa(d, a, b);
        // Densidade subnormal não serve de medida.
        let medida = if d.discreta() {
            esperado
        } else {
            d.densidade(a)
        };
        if medida < 1e-250 && (medida > 0.0 || !d.discreta()) {
            return;
        }
        let c = d.probabilidade(Evento::Entre(a, b)).unwrap();
        // x arredondado muda a massa em x·f(x)·ε.
        let sensivel = if d.discreta() {
            0.0
        } else {
            (d.densidade(a) * a + d.densidade(b) * b) * 1e-15
        };
        let erro = (c.p - esperado).abs();
        assert!(
            erro <= 1e-9 * esperado + sensivel,
            "{caso} [{a:e}; {b:e}]: obtido {:e}, esperado {esperado:e}",
            c.p
        );
        assert!(
            (c.p + c.complemento - 1.0).abs() <= 2e-12,
            "{caso} [{a:e}; {b:e}]"
        );
        conferidas += 1;
    });
    assert!(conferidas > 1000, "só {conferidas}");
}

#[test]
fn a_ate_b_fora_do_suporte() {
    let p = |id, parametros: &[f64], a, b| {
        nova(id, parametros)
            .probabilidade(Evento::Entre(a, b))
            .unwrap()
    };
    let nada = Chance {
        p: 0.0,
        complemento: 1.0,
    };
    let tudo = Chance {
        p: 1.0,
        complemento: 0.0,
    };
    for (id, parametros, min, max) in [
        ("U", &[2.0, 5.0][..], 2.0, 5.0),
        ("B", &[2.0, 3.0], 0.0, 1.0),
        ("Bin", &[10.0, 0.3], 0.0, 10.0),
        ("H", &[50.0, 45.0, 20.0], 15.0, 20.0),
        ("BN", &[3.0, 1.0], 3.0, 3.0),
    ] {
        assert_eq!(p(id, parametros, min - 9.0, min - 0.5), nada, "{id}");
        assert_eq!(p(id, parametros, max + 0.5, max + 9.0), nada, "{id}");
        assert_eq!(p(id, parametros, min - 9.0, max + 9.0), tudo, "{id}");
        assert_eq!(p(id, parametros, min, max), tudo, "{id}");
    }
    // Só um lado de fora: é a cauda.
    let d = nova("E", &[2.0]);
    let c = d.probabilidade(Evento::Entre(-3.0, 0.5)).unwrap();
    assert_eq!(c, d.probabilidade(Evento::Ate(0.5)).unwrap());
    assert_eq!(p("Bin", &[10.0, 0.3], 3.2, 3.9), nada);
}

// ------------------------------------------------------------- identidades

/// As duas caudas e, quando `densidade`, também f, iguais ponto a ponto.
fn iguais(d: &Distribuicao, outra: &Distribuicao, x: f64, contexto: &str) {
    let (c, o) = (d.caudas(x).unwrap(), outra.caudas(x).unwrap());
    let contexto = format!("{contexto} em {x:e}");
    if o.ate.min(o.acima) > 1e-290 {
        perto(c.ate, o.ate, 2e-12, &contexto);
        perto(c.acima, o.acima, 2e-12, &contexto);
        perto(d.densidade(x), outra.densidade(x), 2e-12, &contexto);
    }
}

#[test]
fn identidades_das_continuas() {
    let mut s = Sorteio(99);
    let (cauchy, qui2) = (nova("t", &[1.0]), nova("Q", &[2.0]));
    for _ in 0..400 {
        // t(1) é a Cauchy: 1/2 + atan(x)/π, e na cauda atan(1/x)/π.
        let x = s.log(1e-6, 1e30);
        let cauda = (1.0 / x).atan() / PI;
        perto(cauchy.caudas(x).unwrap().acima, cauda, 1e-14, "Cauchy");
        perto(cauchy.caudas(-x).unwrap().ate, cauda, 1e-14, "Cauchy");
        perto(
            cauchy.densidade(x),
            1.0 / (PI * (1.0 + x * x)),
            1e-13,
            "Cauchy",
        );

        let x = s.log(1e-20, 1000.0);
        iguais(&qui2, &nova("E", &[0.5]), x, "χ²(2) = Exp(1/2)");

        let nu = s.log(0.1, 1e6);
        // T² tem distribuição F(1; ν).
        let x = s.log(1e-3, 30.0);
        let duas = 2.0 * nova("t", &[nu]).caudas(x).unwrap().acima;
        let f = nova("F", &[1.0, nu]).caudas(x * x).unwrap().acima;
        if duas > 1e-290 {
            perto(f, duas, 1e-12, &format!("t² = F, ν {nu} x {x}"));
        }
        // 1/F troca os graus de liberdade.
        let mi = s.log(0.1, 1e6);
        let x = s.log(0.01, 100.0);
        let direto = nova("F", &[nu, mi]).caudas(x).unwrap();
        let trocado = nova("F", &[mi, nu]).caudas(1.0 / x).unwrap();
        let sensivel = 1e-12 + 1e-15 * nu.max(mi);
        if direto.ate.min(direto.acima) > 1e-290 {
            perto(
                direto.ate,
                trocado.acima,
                sensivel,
                &format!("1/F {nu} {mi} {x}"),
            );
            perto(
                direto.acima,
                trocado.ate,
                sensivel,
                &format!("1/F {nu} {mi} {x}"),
            );
        }

        let taxa = s.log(1e-50, 1e50);
        let exponencial = nova("E", &[taxa]);
        let x = s.log(1e-10, 500.0) / taxa;
        iguais(
            &nova("G", &[1.0, taxa]),
            &exponencial,
            x,
            "Gama(1; β) = Exp",
        );
        // A escala é 1/λ, arredondada: em x·λ = 500 isso pesa 500 ulp.
        let c = nova("W", &[1.0, 1.0 / taxa]).caudas(x).unwrap();
        let e = exponencial.caudas(x).unwrap();
        perto(c.ate, e.ate, 1e-12, "Weibull(1; 1/λ) = Exp");
        perto(c.acima, e.acima, 1e-12, "Weibull(1; 1/λ) = Exp");

        let x = curto(s.entre(0.0, 1.0), 9);
        iguais(
            &nova("B", &[1.0, 1.0]),
            &nova("U", &[0.0, 1.0]),
            x,
            "Beta(1; 1) = U",
        );
        // Reflexão da beta.
        let (a, b) = (s.log(0.1, 1e3), s.log(0.1, 1e3));
        let c = nova("B", &[a, b]).caudas(x).unwrap();
        let r = nova("B", &[b, a]).caudas(diferenca(1.0, x)).unwrap();
        perto(c.ate, r.acima, 1e-12, "reflexão da beta");
        perto(c.acima, r.ate, 1e-12, "reflexão da beta");
    }
}

/// Mudar a unidade dos dados não muda a probabilidade.
#[test]
fn unidade_nao_muda_a_probabilidade() {
    let mut s = Sorteio(31_337);
    for _ in 0..300 {
        let fator = 2_f64.powi(s.ate(200) as i32 - 100);
        let x = s.log(0.01, 20.0);
        let forma = s.log(0.1, 1000.0);
        for (id, antes, depois) in [
            ("G", [forma, 1.0], [forma, 1.0 / fator]),
            ("W", [forma, 1.0], [forma, fator]),
            ("N", [0.0, 1.0], [0.0, fator]),
        ] {
            let (c, e) = (
                nova(id, &depois).caudas(x * fator).unwrap(),
                nova(id, &antes).caudas(x).unwrap(),
            );
            assert_eq!(c, e, "{id} {forma} {x} × {fator:e}");
        }
    }
}

#[test]
fn identidades_das_discretas() {
    let mut s = Sorteio(2_718);
    for _ in 0..300 {
        let p = s.sucesso(1e-3);
        let k = s.log(1.0, 3.0 / p + 2.0).floor();
        iguais(
            &nova("BN", &[1.0, p]),
            &nova("Geo", &[p]),
            k,
            "BN(1; p) = Geo",
        );

        // X ≥ k+1 sucessos em n é Beta(k+1; n−k) até p, DLMF 8.17.5.
        let n = s.log(1.0, 1e5).floor();
        let k = (s.unidade() * n).floor();
        let bin = nova("Bin", &[n, p]).caudas(k).unwrap();
        if n > k {
            let q = nova("Bin", &[n, diferenca(1.0, p)]);
            // Trocar sucesso por fracasso.
            let trocada = q.caudas(n - k - 1.0).unwrap();
            if bin.ate.min(bin.acima) > 1e-290 {
                perto(
                    bin.ate,
                    trocada.acima,
                    1e-11,
                    &format!("Bin trocada {n} {p} {k}"),
                );
                perto(
                    bin.acima,
                    trocada.ate,
                    1e-11,
                    &format!("Bin trocada {n} {p} {k}"),
                );
            }
            // Pelo menos r sucessos em n é o r-ésimo sucesso até a tentativa n.
            if k < 1000.0 {
                let bn = nova("BN", &[k + 1.0, p]).caudas(n).unwrap();
                if bn.ate > 1e-290 {
                    perto(bin.acima, bn.ate, 1e-11, &format!("Bin e BN {n} {p} {k}"));
                }
            }
        }
        // Poisson(λ) até k é a Gama(k+1; 1) acima de λ, DLMF 8.4.10.
        let taxa = curto(s.log(0.01, 1e5), 5);
        let k = nova("P", &[taxa]).quantil(s.entre(0.001, 0.999)).unwrap();
        let soma = massa(&nova("P", &[taxa]), 0.0, k);
        let gama = nova("G", &[k + 1.0, 1.0]).caudas(taxa).unwrap().acima;
        perto(gama, soma, 1e-10, &format!("Poisson e gama {taxa} {k}"));

        // K e n trocam de papel, e sucesso troca com fracasso.
        let total = s.log(2.0, 1e5).floor();
        let (sucessos, amostra) = (
            1.0 + (s.unidade() * (total - 1.0)).floor(),
            1.0 + (s.unidade() * (total - 1.0)).floor(),
        );
        let d = nova("H", &[total, sucessos, amostra]);
        let k = d.quantil(s.entre(0.001, 0.999)).unwrap();
        let contexto = format!("H {total} {sucessos} {amostra}");
        iguais(&nova("H", &[total, amostra, sucessos]), &d, k, &contexto);
        let fracassos = nova("H", &[total, total - sucessos, amostra]);
        let c = fracassos.caudas(amostra - k).unwrap().acima;
        let antes = d.probabilidade(Evento::Menor(k)).unwrap().p;
        perto(c, antes, 1e-10, &contexto);
    }
}

// ----------------------------------------------------------------- momentos

/// ∫ xⁿ f(x) dx por trapézios com x = eᵘ (ou senh u, ou logística na beta), que
/// converge depressa porque o integrando some nas duas pontas.
fn momento(d: &Distribuicao, f: &dyn Fn(f64) -> f64, x_de: &dyn Fn(f64) -> (f64, f64)) -> f64 {
    const PASSO: f64 = 1.0 / 128.0;
    (-60 * 128..=60 * 128)
        .map(|i| {
            let (x, dx) = x_de(f64::from(i) * PASSO);
            let densidade = d.densidade(x);
            if densidade == 0.0 || !densidade.is_finite() {
                0.0
            } else {
                f(x) * densidade * dx * PASSO
            }
        })
        .sum()
}

#[test]
fn momentos_das_continuas_por_integracao() {
    let exponencial = |u: f64| (u.exp(), u.exp());
    let seno = |u: f64| (u.sinh(), u.cosh());
    let logistica = |u: f64| {
        let (x, y) = (1.0 / (1.0 + (-u).exp()), 1.0 / (1.0 + u.exp()));
        (x, x * y)
    };
    type Troca<'a> = &'a dyn Fn(f64) -> (f64, f64);
    let casos: [(&str, &[f64], Troca); 16] = [
        ("N", &[0.7, 1.3], &seno),
        ("t", &[3.0], &seno),
        ("t", &[7.5], &seno),
        ("Q", &[1.0], &exponencial),
        ("Q", &[5.0], &exponencial),
        ("F", &[3.0, 20.0], &exponencial),
        ("F", &[8.0, 6.0], &exponencial),
        ("E", &[0.2], &exponencial),
        ("G", &[0.5, 2.0], &exponencial),
        ("G", &[12.0, 3.0], &exponencial),
        ("B", &[2.0, 5.0], &logistica),
        ("B", &[0.7, 1.5], &logistica),
        ("L", &[0.3, 0.5], &exponencial),
        ("L", &[-1.0, 1.2], &exponencial),
        ("W", &[0.8, 3.0], &exponencial),
        ("W", &[5.0, 2.0], &exponencial),
    ];
    for (id, parametros, troca) in casos {
        let d = nova(id, parametros);
        let contexto = format!("{id} {parametros:?}");
        perto(momento(&d, &|_| 1.0, troca), 1.0, 1e-9, &contexto);
        let media = momento(&d, &|x| x, troca);
        let variancia = momento(&d, &|x| (x - media) * (x - media), troca);
        let m = d.momentos();
        let (Momento::Valor(e), Momento::Valor(v), Momento::Valor(s)) =
            (m.media, m.variancia, m.desvio)
        else {
            panic!("{contexto}: {m:?}");
        };
        assert!(
            (e - media).abs() <= 1e-8 * (1.0 + e.abs()),
            "{contexto}: {e} {media}"
        );
        perto(v, variancia, 1e-6, &contexto);
        perto(s * s, v, 1e-14, &contexto);
    }
    let u = nova("U", &[-2.0, 6.0]).momentos();
    assert_eq!(u.media, Momento::Valor(2.0));
    assert_eq!(u.variancia, Momento::Valor(64.0 / 12.0));
}

// ------------------------------------------------------------------- textos

/// Uma conta sorteada do modo, com os textos dos campos no idioma atual.
fn conta(s: &mut Sorteio, id: &str, opcao: &str) -> Option<Saida> {
    let parametros = s.parametros(id);
    let d = Distribuicao::nova(id, &parametros).ok()?;
    let mut valores = parametros;
    if opcao.starts_with('q') {
        valores.push(s.probabilidade());
    } else {
        let mut pontos = vec![s.ponto(&d)?];
        if opcao == "in" {
            pontos.push(s.ponto(&d)?);
            pontos.sort_by(f64::total_cmp);
        }
        valores.extend(pontos);
    }
    calcular(id, opcao, &valores).ok()
}

fn calcular(id: &str, opcao: &str, valores: &[f64]) -> Result<Saida, nucleo::modo::Erro> {
    let campos = Probabilidade.campos(id, opcao);
    assert_eq!(campos.len(), valores.len());
    let textos = valores.iter().map(|v| para_campo(*v, TipoCampo::Numero));
    Probabilidade.calcular(&Entrada {
        tecla: id.to_owned(),
        opcao: opcao.to_owned(),
        campos: campos.into_iter().map(|c| c.id).zip(textos).collect(),
        ..Entrada::default()
    })
}

fn visor(saida: &Saida) -> (&str, Option<f64>) {
    match &saida.resultado {
        Resultado::Numero { texto, valor } => (texto, *valor),
        outro => panic!("{outro:?}"),
    }
}

const OPCOES: [&str; 7] = ["<=", "<", ">=", ">", "in", "q<=", "q>"];

fn lido(texto: &str) -> Option<f64> {
    ler_numero("x", texto).ok()
}

/// Metade da última casa de um número com dez algarismos.
fn meia_casa(valor: f64) -> f64 {
    0.5 * 10_f64.powf(valor.abs().log10().floor() - 9.0)
}

/// A conta do último passo, refeita com os números que estão escritos nele, dá o
/// que está no visor. Em português e em inglês.
#[test]
fn passos_dao_o_numero_do_visor() {
    let mut s = Sorteio(8_128);
    let (mut somas, mut restos) = (0, 0);
    for i in 0..4200 {
        usar(if i % 2 == 0 {
            Idioma::Portugues
        } else {
            Idioma::Ingles
        });
        let opcao = OPCOES[(i / 30) % 7];
        let Some(saida) = conta(&mut s, IDS[(i / 2) % 15], opcao) else {
            continue;
        };
        let contexto = format!("{}: {:?}", saida.linha, saida.passos);
        for texto in saida.passos.iter().map(|p| &p.conta).chain([&saida.linha]) {
            assert!(
                !texto.contains("−0 ") && !texto.contains("(−0)"),
                "{contexto}"
            );
        }
        if opcao.starts_with('q') {
            continue;
        }
        let ultimo = &saida.passos[saida.passos.len() - 1].conta;
        let texto = visor(&saida).0;
        assert!(
            texto == "1" || ultimo.ends_with(texto),
            "{contexto} {texto}"
        );
        let partes: Vec<&str> = ultimo.split(" = ").collect();
        let (Some(resultado), Some(expressao)) = (
            partes.last().and_then(|t| lido(t)),
            partes.len().checked_sub(2).map(|i| partes[i]),
        ) else {
            continue;
        };
        // As parcelas vão com 12 algarismos: a folga é a delas mais a do visor.
        let confere = |refeita: f64, maior: f64, quais: &mut i32| {
            let folga = 1.01 * meia_casa(resultado) + 6e-12 * maior;
            assert!(
                (refeita - resultado).abs() <= folga,
                "{contexto}: {refeita}"
            );
            *quais += 1;
        };
        let (fora, dentro) = match expressao.strip_prefix("1 − ") {
            Some(resto) => (true, resto.trim_matches(['(', ')'])),
            None => (false, expressao),
        };
        let parcelas: Option<Vec<f64>> = dentro.split(" + ").map(lido).collect();
        if let Some(parcelas) = parcelas
            && (fora || parcelas.len() > 1)
        {
            let soma: f64 = parcelas.iter().sum();
            confere(
                if fora { 1.0 - soma } else { soma },
                1.0_f64.min(soma),
                &mut somas,
            );
        } else if let Some((a, b)) = dentro.split_once(" − ")
            && let (Some(a), Some(b)) = (lido(a), lido(b))
        {
            confere(a - b, a, &mut restos);
        }
    }
    usar(Idioma::Portugues);
    assert!(
        somas > 300 && restos > 100,
        "{somas} somas e {restos} restos"
    );
}

/// Contas refeitas à parte com 50 algarismos (`decimal` do Python), uma de cada
/// distribuição: visor, complemento e o passo que leva a ele.
#[test]
fn uma_conta_de_cada_distribuicao() {
    for (id, opcao, valores, linha, texto, complemento, passo) in [
        (
            "N",
            "in",
            &[47.0, 45.0, 20.0, 60.0][..],
            "P(20 ≤ X ≤ 60), X ~ N(47; 45²)",
            "",
            "",
            "z = (20 − 47) / 45 = −0,6 e z = (60 − 47) / 45 = 0,2888888889",
        ),
        (
            "t",
            "<=",
            &[13.32, -0.695_323_791],
            "P(X ≤ −0,695323791), X ~ t(13,32)",
            "0,2494020377",
            "0,7505979623",
            "F(−0,695323791) = 0,2494020377",
        ),
        (
            "E",
            ">=",
            &[1.0, 1.0],
            "P(X ≥ 1), X ~ Exp(1)",
            "0,3678794412",
            "0,6321205588",
            "1 − F(1) = 1 − 0,632120558829 = 0,3678794412",
        ),
        (
            "U",
            ">=",
            &[-48.3, -21.6, -29.936_68],
            "P(X ≥ −29,93668), X ~ U(−48,3; −21,6)",
            "0,312235206",
            "0,687764794",
            "F(−29,93668) = (−29,93668 − (−48,3)) / (−21,6 − (−48,3))",
        ),
        (
            "W",
            ">=",
            &[0.52, 200.0, 1.743_644],
            "P(X ≥ 1,743644), X ~ Weib(0,52; 200)",
            "0,9185835261",
            "0,08141647385",
            "F(1,743644) = 1 − e^(−(1,743644 / 200)^0,52)",
        ),
        (
            "L",
            ">",
            &[8.36, 0.866, 11_440.428_3],
            "P(X > 11440,4283), X ~ LogN(8,36; 0,866)",
            "0,1277047818",
            "0,8722952182",
            "z = (ln(11440,4283) − 8,36) / 0,866 = 1,137307971",
        ),
        (
            "Bin",
            "<",
            &[119.0, 0.9, 108.0],
            "P(X < 108), X ~ Bin(119; 0,9)",
            "0,5324194885",
            "0,4675805115",
            "X = 0, 1, 2, …, 107",
        ),
        (
            "P",
            ">=",
            &[0.1114, 9.0],
            "P(X ≥ 9), X ~ Poi(0,1114)",
            "6,586936516e−15",
            "1",
            "X = 9, 10, 11, …",
        ),
        (
            "Geo",
            ">",
            &[0.99, 1.0],
            "P(X > 1), X ~ Geo(0,99)",
            "0,01",
            "0,99",
            "1 − 0,99 = 0,01",
        ),
        (
            "BN",
            "in",
            &[3.0, 0.5, 4.0, 5.0],
            "P(4 ≤ X ≤ 5), X ~ BinN(3; 0,5)",
            "0,375",
            "0,625",
            "0,1875 + 0,1875 = 0,375",
        ),
        (
            "H",
            "<=",
            &[58.0, 46.0, 36.0, 25.0],
            "P(X ≤ 25), X ~ Hiper(58; 46; 36)",
            "0,01622502664",
            "0,9837749734",
            "0,00140354901706 + 0,0148214776202 = 0,01622502664",
        ),
        (
            "Bin",
            "q<=",
            &[197.0, 0.540_924_8, 0.754_9],
            "P(X ≤ x) = 0,7549, X ~ Bin(197; 0,5409248)",
            "111",
            "0,7595463195",
            "P(X ≤ 110) = 0,7127724707 < 0,7549",
        ),
        (
            "P",
            "q>",
            &[200.0, 0.324_8],
            "P(X > x) = 0,3248, X ~ Poi(200)",
            "206",
            "0,3195734902",
            "P(X > 205) = 0,344989032 > 0,3248",
        ),
        (
            "W",
            "q>",
            &[0.5, 500.0, 0.052_23],
            "P(X > x) = 0,05223, X ~ Weib(0,5; 500)",
            "4357,441999",
            "0,05223",
            "x = 500 · (−ln(0,05223))^(1 / 0,5) = 4357,441999",
        ),
    ] {
        let saida = calcular(id, opcao, valores).unwrap();
        assert_eq!(saida.linha, linha);
        if !texto.is_empty() {
            assert_eq!(visor(&saida).0, texto, "{linha}");
            assert_eq!(saida.fatos[0].1, complemento, "{linha}");
        }
        assert!(
            saida.passos.iter().any(|p| p.conta == passo),
            "{linha}: {:?}",
            saida.passos
        );
    }
}

// ------------------------------------------------------------------ gráfico

#[test]
fn grafico_sorteado_respeita_o_contrato() {
    let mut s = Sorteio(1_618);
    for i in 0..2100 {
        let (id, opcao) = (IDS[i % 15], OPCOES[(i / 15) % 5]);
        let parametros = s.parametros(id);
        let Ok(d) = Distribuicao::nova(id, &parametros) else {
            continue;
        };
        let ponto = |s: &mut Sorteio| match s.ate(8) {
            0 => Some(-1e200),
            1 => Some(1e200),
            2 => Some(0.0),
            _ => s.ponto(&d),
        };
        let (Some(a), Some(b)) = (ponto(&mut s), ponto(&mut s)) else {
            continue;
        };
        let (a, b) = if opcao == "in" {
            (a.min(b), a.max(b))
        } else {
            (a, a)
        };
        let evento = match opcao {
            "<=" => Evento::Ate(a),
            "<" => Evento::Menor(a),
            ">=" => Evento::AoMenos(a),
            ">" => Evento::Maior(a),
            _ => Evento::Entre(a, b),
        };
        let mut valores = parametros.clone();
        valores.push(a);
        if opcao == "in" {
            valores.push(b);
        }
        // Só a ou b acima de 1e200 é recusado, na cauda da t e da F.
        let Ok(saida) = calcular(id, opcao, &valores) else {
            assert!(a.abs().max(b.abs()) > 1e200, "{id} {valores:?}");
            continue;
        };
        let contexto = format!("{} {evento:?}", saida.linha);
        let faixa = d.faixa(evento);
        match saida.grafico.unwrap() {
            Grafico::Curva { pontos, destaque } => {
                let bons = |p: &[(f64, f64)]| {
                    p.iter()
                        .all(|(x, y)| x.is_finite() && y.is_finite() && *y >= 0.0)
                        && p.windows(2).all(|p| p[0].0 <= p[1].0)
                };
                assert!(bons(&pontos) && bons(&destaque), "{contexto}");
                let (x0, x1) = (pontos[0].0, pontos[pontos.len() - 1].0);
                assert!(x0 < x1, "{contexto}");
                // As pontas do destaque são as do evento, ou as da faixa à vista.
                let pontas = faixa
                    .map(|(a, b)| (a.max(x0), b.min(x1)))
                    .filter(|(a, b)| a < b);
                let obtidas = destaque
                    .first()
                    .zip(destaque.last())
                    .map(|(a, b)| (a.0, b.0));
                assert_eq!(obtidas, pontas, "{contexto}");
                let topo = pontos.iter().fold(0.0, |m: f64, p| m.max(p.1));
                assert!(topo > 0.0, "{contexto}");
                assert!(destaque.iter().all(|p| p.1 <= topo * 1.0001), "{contexto}");
            }
            Grafico::Barras { barras, destaque } => {
                let dentro = |k: f64| faixa.is_some_and(|(a, b)| (a..=b).contains(&k));
                assert!(barras.iter().all(|p| !dentro(p.0)), "{contexto}");
                assert!(destaque.iter().all(|p| dentro(p.0)), "{contexto}");
                let mut todas = [barras, destaque].concat();
                todas.sort_by(|a, b| a.0.total_cmp(&b.0));
                assert!((1..=121).contains(&todas.len()), "{contexto}");
                let vaos: Vec<f64> = todas.windows(2).map(|p| p[1].0 - p[0].0).collect();
                assert!(
                    vaos.iter().all(|v| *v >= 1.0 && *v == vaos[0]),
                    "{contexto}"
                );
                let (min, max) = d.suporte();
                for (k, altura) in &todas {
                    assert!((min..=max).contains(k), "{contexto}: {k}");
                    assert_eq!(*altura, d.densidade(*k), "{contexto}: {k}");
                }
                assert!(todas.iter().any(|p| p.1 > 0.0), "{contexto}");
            }
            outro @ (Grafico::Histograma { .. } | Grafico::Dispersao { .. }) => panic!("{outro:?}"),
        }
    }
}

// ------------------------------------- defeitos da fase 2, já corrigidos

/// O número do visor, digitado de volta, pode ficar um nada acima da acumulada.
/// O k seguinte está certo, mas o passo não pode dizer `0,411901474 < 0,411901474`.
#[test]
fn quantil_discreto_nao_escreve_que_um_numero_e_menor_que_ele_mesmo() {
    for (id, parametros, k) in [
        ("Bin", &[20.0, 0.5][..], 9.0),
        ("P", &[4.0], 2.0),
        ("P", &[4.0], 3.0),
    ] {
        let c = nova(id, parametros).caudas(k).unwrap();
        let p = lido(&numero(c.ate, 10)).unwrap();
        let mut valores = parametros.to_vec();
        valores.push(p);
        let saida = calcular(id, "q<=", &valores).unwrap();
        for passo in &saida.passos {
            for sinal in [" < ", " > "] {
                if let Some((antes, alvo)) = passo.conta.split_once(sinal) {
                    let antes = antes.rsplit(" = ").next().unwrap();
                    assert_ne!(antes, alvo, "{}: {}", saida.linha, passo.conta);
                }
            }
        }
    }
}

/// x = (p·Γ(1+α))^(1/α)/β, DLMF 8.7.1. O produto x·β não cabe em `f64`, e x sim.
#[test]
fn quantil_da_gama_com_produto_menor_que_o_f64() {
    let d = nova("G", &[0.2, 1e-50]);
    // Recusar também serve; outro número, não.
    if let Ok(x) = d.quantil(1e-65) {
        perto(x, 6.525_480_843_457_232e-276, 1e-9, "Gama(0,2; 1e−50)");
    }
    // Aqui a resposta é da ordem de 1e−300 ao quadrado: só cabe recusar.
    let x = nova("G", &[0.1, 1e-10]).quantil(1e-35);
    assert!(x.is_err(), "{x:?}");
}

/// x = λ·(−ln(1 − p))^(1/k): a potência fica subnormal antes de λ a trazer de volta.
#[test]
fn quantil_da_weibull_com_potencia_subnormal() {
    // A volta mostra o tamanho do erro: 1,2249e−72 no lugar de 1,2108e−72.
    let d = nova("W", &[0.223_085, 8.346_15e39]);
    let p = 1.210_774_139e-72;
    let x = d.quantil(p).unwrap();
    perto(d.caudas(x).unwrap().ate, p, 1e-10, "Weibull, ida e volta");
    let x = nova("W", &[0.492, 2.47e56]).quantil(8.992_241_393e-157);
    perto(x.unwrap(), 1.681_751_819_341_85e-261, 1e-10, "Weibull");
}

/// (8,000000009e99 − 8e99)/2e91 = 0,45 exato, e Φ(0,45) = 0,6736447797120799.
#[test]
fn diferenca_de_numeros_acima_de_1e18() {
    assert_eq!(diferenca(1.000_000_1e23, 1e23), 1e16);
    let c = nova("N", &[8e99, 2e91]).caudas(8.000_000_009e99).unwrap();
    perto(c.ate, 0.673_644_779_712_079_9, 1e-12, "N(8e99; 2e91²)");
}

/// e^(−λa) − e^(−λb) com 50 algarismos. A densidade é subnormal, e a massa não.
#[test]
fn faixa_estreita_com_densidade_subnormal() {
    let p = |id, parametros: &[f64], a, b| {
        let evento = Evento::Entre(a, b);
        nova(id, parametros).probabilidade(evento).unwrap().p
    };
    let e = p("E", &[2.83e-73], 2.028_442e75, 2.028_580_5e75);
    perto(e, 1.898_464_246_399_007e-251, 1e-9, "Exp");
    let g = p("G", &[5000.0, 6e-66], 1.305_760_699e69, 1.305_760_748_32e69);
    perto(g, 1.644_868_651_7e-262, 1e-6, "Gama");
}

/// `N(0; 1e−6²)` se lê como 1e−12 ou como 10 elevado a −36, e σ é 0,000001.
#[test]
fn sigma_com_expoente_vai_entre_parenteses() {
    let saida = calcular("N", ">", &[0.0, 1e-6, 0.0]).unwrap();
    assert!(saida.linha.ends_with("N(0; (1e−6)²)"), "{}", saida.linha);
}

/// Φ((ln x − μ)/σ) com 50 algarismos. ln x arredondado erraria o 10º algarismo.
#[test]
fn log_normal_com_sigma_pequeno() {
    let c = nova("L", &[-10.0, 0.004]).caudas(0.000_043_879_4).unwrap();
    perto(c.ate, 8.229_548_006_495_147e-18, 2e-12, "LogN(−10; 0,004)");
}
