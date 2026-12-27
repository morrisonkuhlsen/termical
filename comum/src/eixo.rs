//! Escala e marcas do eixo x, em números redondos.

use nucleo::formato::numero;

/// Marcas que se procura pôr no eixo.
const MARCAS: f64 = 5.0;
/// Algarismos de uma marca comum. Além disso, 1.000.000 vira `1e6`.
const ALGARISMOS: usize = 6;
/// Folga do arredondamento ao contar passos: 0,3 ÷ 0,1 dá 2,9999….
const FOLGA: f64 = 1e-9;

/// Faixa de x à vista, sempre com `de < ate`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eixo {
    de: f64,
    ate: f64,
}

impl Eixo {
    /// `None` sem nenhum ponto. Faixa nula ganha um respiro de cada lado.
    pub fn novo(xs: impl Iterator<Item = f64>) -> Option<Self> {
        let (de, ate) = xs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| {
            (a.min(x), b.max(x))
        });
        if de > ate {
            return None;
        }
        Some(Self { de, ate }.com_folga(0.0))
    }

    /// Aumenta a faixa de `folga` em cada ponta, como a meia barra das pontas.
    pub fn com_folga(self, folga: f64) -> Self {
        let (de, ate) = (self.de - folga, self.ate + folga);
        if de < ate {
            return Self { de, ate };
        }
        // Longe do zero, somar 1 a um número enorme não muda nada.
        let respiro = 1.0_f64.max(de.abs() * FOLGA);
        Self {
            de: de - respiro,
            ate: ate + respiro,
        }
    }

    /// Posição de `x` na faixa, de 0 a 1.
    pub fn fracao(self, x: f64) -> f64 {
        let faixa = self.ate - self.de;
        let f = if faixa.is_finite() {
            (x - self.de) / faixa
        } else {
            // As metades cabem num `f64` quando a faixa inteira não cabe.
            (x / 2.0 - self.de / 2.0) / (self.ate / 2.0 - self.de / 2.0)
        };
        f.clamp(0.0, 1.0)
    }

    /// Marcas em passos de 1, 2 ou 5 × 10ⁿ, as mais próximas de cinco que
    /// `cabem` lado a lado.
    pub fn marcas(
        self,
        so_inteiros: bool,
        cabem: impl Fn(&[(f64, String)]) -> bool,
    ) -> Vec<(f64, String)> {
        let faixa = self.ate - self.de;
        if !faixa.is_normal() {
            return Vec::new();
        }
        let primeiro =
            (faixa.log10().floor() as i32 - 1).max(if so_inteiros { 0 } else { i32::MIN });
        let passos: Vec<(f64, i32)> = (primeiro..=primeiro.saturating_add(2))
            .flat_map(|n| [1.0, 2.0, 5.0].map(|m| (m * 10_f64.powi(n), n)))
            .filter(|(p, _)| p.is_normal())
            .collect();
        // No empate, o passo maior: eixo com menos números se lê melhor.
        let longe = |p: f64| (self.quantas(p).1 - MARCAS).abs();
        let Some(melhor) = (0..passos.len())
            .rev()
            .min_by(|a, b| longe(passos[*a].0).total_cmp(&longe(passos[*b].0)))
        else {
            return Vec::new();
        };
        let mut ultima = Vec::new();
        for (passo, n) in &passos[melhor..] {
            let marcas = self.com_passo(*passo, *n);
            if marcas.is_empty() {
                break;
            }
            if cabem(&marcas) {
                return marcas;
            }
            ultima = marcas;
        }
        // Nem as mais espaçadas cabem: uma só já situa quem lê.
        ultima.truncate(1);
        ultima
    }

    /// Primeiro múltiplo do passo dentro da faixa, e quantos há.
    fn quantas(self, passo: f64) -> (f64, f64) {
        let (de, ate) = (self.de / passo, self.ate / passo);
        let folga = FOLGA.max(4.0 * f64::EPSILON * de.abs().max(ate.abs()));
        let primeiro = (de - folga).ceil();
        let ultimo = (ate + folga).floor();
        (primeiro, (ultimo - primeiro + 1.0).max(0.0))
    }

    fn com_passo(self, passo: f64, expoente: i32) -> Vec<(f64, String)> {
        let (primeiro, quantas) = self.quantas(passo);
        // Algarismos até a casa do passo: menos que isso repetiria marcas.
        let maior = self.de.abs().max(self.ate.abs());
        let casas = (maior.log10() + FOLGA).floor() as i32 - expoente + 1;
        let algarismos = ALGARISMOS.max(usize::try_from(casas).unwrap_or(0));
        let mut marcas: Vec<(f64, String)> = (0..quantas.min(4.0 * MARCAS) as u32)
            .map(|i| (primeiro + f64::from(i)) * passo)
            .map(|x| (x, numero(x, algarismos)))
            .collect();
        marcas.dedup_by(|a, b| a.1 == b.1);
        marcas
    }
}

/// Os pontos que dá para desenhar.
pub fn finitos(pontos: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let bons = pontos
        .iter()
        .filter(|(x, y)| x.is_finite() && y.is_finite());
    bons.copied().collect()
}

/// O maior y, ou 1 quando nada passa do zero.
pub fn topo<'a>(pontos: impl Iterator<Item = &'a (f64, f64)>) -> f64 {
    let maior = pontos.fold(0.0, |m: f64, (_, y)| m.max(*y));
    if maior > 0.0 { maior } else { 1.0 }
}

/// Menor distância entre duas barras. Uma barra sozinha ocupa uma unidade.
pub fn menor_vao(barras: impl Iterator<Item = f64>) -> f64 {
    let mut xs: Vec<f64> = barras.collect();
    xs.sort_by(f64::total_cmp);
    let vaos = xs.windows(2).map(|p| p[1] - p[0]).filter(|v| *v > 0.0);
    let menor = vaos.fold(f64::INFINITY, f64::min);
    if menor.is_finite() { menor } else { 1.0 }
}
