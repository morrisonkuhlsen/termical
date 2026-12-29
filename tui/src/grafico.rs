//! O gráfico da conta em colunas de blocos. Só há posição aqui; os pontos vêm
//! prontos do `nucleo`.

use nucleo::formato::{ALGARISMOS_VISOR, numero};
use nucleo::modo::Grafico;

use crate::tela::largura;
use comum::eixo::{Eixo, finitos, menor_vao, topo};

const BLOCOS: [&str; 9] = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
const OITAVOS: f64 = 8.0;
/// Uma barra mais larga que isto parece um painel, e não uma barra.
const BARRA_MAXIMA: usize = 6;
/// Espaços entre os números do eixo.
const VAO_MARCAS: usize = 2;

/// A que parte do desenho uma coluna pertence, para quem escolhe a cor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cor {
    Fora,
    Evento,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Coluna {
    /// Fração da altura, de 0 a 1.
    altura: f64,
    cor: Cor,
}

const VAZIA: Coluna = Coluna {
    altura: 0.0,
    cor: Cor::Fora,
};

pub struct Desenho {
    /// De cima para baixo, em trechos da mesma cor.
    pub linhas: Vec<Vec<(String, Cor)>>,
    pub eixo: String,
    pub numeros: String,
}

/// `None` quando não há nenhum ponto para desenhar.
pub fn desenha(grafico: &Grafico, colunas: usize, altura: usize) -> Option<Desenho> {
    let colunas = colunas.max(1);
    let (plano, marcas) = match grafico {
        Grafico::Curva { pontos, destaque } => {
            curva(&finitos(pontos), &finitos(destaque), colunas)?
        }
        Grafico::Barras { barras, destaque } => {
            desenha_barras(&finitos(barras), &finitos(destaque), colunas)?
        }
        // Nuvem de pontos não cabe em colunas; o desenho dela é o da fase 4.
        Grafico::Histograma { .. } | Grafico::Dispersao { .. } => return None,
    };
    let linhas = (0..altura)
        .rev()
        .map(|abaixo| linha(&plano, altura, abaixo))
        .collect();
    let mut eixo = vec!['─'; colunas];
    let mut numeros = String::new();
    for (coluna, texto) in marcas {
        eixo[coluna] = '┴';
        let vao = inicio(coluna, &texto, colunas).saturating_sub(largura(&numeros));
        numeros.push_str(&" ".repeat(vao));
        numeros.push_str(&texto);
    }
    Some(Desenho {
        linhas,
        eixo: eixo.into_iter().collect(),
        numeros,
    })
}

fn linha(plano: &[Coluna], altura: usize, abaixo: usize) -> Vec<(String, Cor)> {
    let mut trechos: Vec<(String, Cor)> = Vec::new();
    for c in plano {
        let mut nivel = (c.altura * altura as f64 * OITAVOS).round();
        // O evento aparece mesmo quando a cauda é fina demais para a escala.
        if c.cor == Cor::Evento && c.altura > 0.0 {
            nivel = nivel.max(1.0);
        }
        let aqui = (nivel - abaixo as f64 * OITAVOS).clamp(0.0, OITAVOS);
        let bloco = BLOCOS[aqui as usize];
        match trechos.last_mut() {
            Some((texto, cor)) if *cor == c.cor => texto.push_str(bloco),
            _ => trechos.push((bloco.to_owned(), c.cor)),
        }
    }
    trechos
}

/// Coluna em que começa o número de uma marca, sem sair do desenho.
fn inicio(coluna: usize, texto: &str, colunas: usize) -> usize {
    let ocupa = largura(texto);
    let ultimo = colunas.saturating_sub(ocupa);
    coluna.saturating_sub(ocupa / 2).min(ultimo)
}

type Plano = (Vec<Coluna>, Vec<(usize, String)>);

/// Marcas do eixo com a coluna de cada uma.
fn marcas(
    eixo: Eixo,
    inteiros: bool,
    colunas: usize,
    coluna: impl Fn(f64) -> usize,
) -> Vec<(usize, String)> {
    let cabem = |marcas: &[(f64, String)]| {
        marcas.windows(2).all(|p| {
            let fim = inicio(coluna(p[0].0), &p[0].1, colunas) + largura(&p[0].1);
            fim + VAO_MARCAS <= inicio(coluna(p[1].0), &p[1].1, colunas)
        })
    };
    let marcas = eixo.marcas(inteiros, cabem).into_iter();
    marcas
        .filter(|(_, texto)| largura(texto) <= colunas)
        .map(|(x, texto)| (coluna(x), texto))
        .collect()
}

fn curva(pontos: &[(f64, f64)], destaque: &[(f64, f64)], colunas: usize) -> Option<Plano> {
    let todos = || pontos.iter().chain(destaque);
    let eixo = Eixo::novo(todos().map(|p| p.0))?;
    let maior = topo(todos());
    let da_fracao = |f: f64| ((f * colunas as f64) as usize).min(colunas - 1);
    let coluna = |x: f64| da_fracao(eixo.fracao(x));
    let pontas = destaque.iter().map(|p| eixo.fracao(p.0));
    let (de, ate) = pontas.fold((1.0, 0.0), |(a, b): (f64, f64), f| (a.min(f), b.max(f)));
    let mut plano: Vec<Coluna> = (0..colunas)
        .map(|i| {
            let centro = (i as f64 + 0.5) / colunas as f64;
            let dentro = de < ate && (de..=ate).contains(&centro);
            Coluna {
                altura: (altura_em(pontos, eixo, centro) / maior).clamp(0.0, 1.0),
                cor: if dentro { Cor::Evento } else { Cor::Fora },
            }
        })
        .collect();
    // Evento mais estreito que uma coluna: pinta a que o contém.
    if de < ate && plano.iter().all(|c| c.cor == Cor::Fora) {
        plano[da_fracao((de + ate) / 2.0)].cor = Cor::Evento;
    }
    Some((plano, marcas(eixo, false, colunas, coluna)))
}

/// Altura da linha que liga os pontos, na fração `f` do eixo.
fn altura_em(pontos: &[(f64, f64)], eixo: Eixo, f: f64) -> f64 {
    let i = pontos.partition_point(|p| eixo.fracao(p.0) < f);
    let (Some(a), Some(b)) = (i.checked_sub(1).and_then(|i| pontos.get(i)), pontos.get(i)) else {
        return 0.0;
    };
    let (de, ate) = (eixo.fracao(a.0), eixo.fracao(b.0));
    a.1 + (b.1 - a.1) * ((f - de) / (ate - de))
}

fn desenha_barras(fora: &[(f64, f64)], destaque: &[(f64, f64)], colunas: usize) -> Option<Plano> {
    let todas = || fora.iter().chain(destaque);
    let maior = topo(todas());
    let (de, ate) = todas().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| {
        (a.min(p.0), b.max(p.0))
    });
    let eixo = Eixo::novo(todas().map(|p| p.0))?;
    let vao = menor_vao(todas().map(|p| p.0));
    let lugares = ((ate - de) / vao).round() + 1.0;
    // Com lugar, cada barra tem a mesma largura e um vão; sem lugar, dividem
    // colunas e vale a mais alta.
    let folgado = lugares <= colunas as f64;
    let ocupa = if folgado {
        ((colunas as f64 / lugares) as usize).min(BARRA_MAXIMA + 1)
    } else {
        1
    };
    let cheia = if ocupa > 1 { ocupa - 1 } else { 1 };
    let margem = if folgado {
        (colunas + ocupa - cheia).saturating_sub(lugares as usize * ocupa) / 2
    } else {
        0
    };
    let primeira = |x: f64| {
        let i = if folgado {
            margem + ((x - de) / vao).round().max(0.0) as usize * ocupa
        } else {
            (eixo.fracao(x) * (colunas - 1) as f64).round() as usize
        };
        i.min(colunas - 1)
    };
    let mut plano = vec![VAZIA; colunas];
    for (barras, cor) in [(fora, Cor::Fora), (destaque, Cor::Evento)] {
        for (x, y) in barras {
            let i = primeira(*x);
            for c in plano.iter_mut().skip(i).take(cheia) {
                c.altura = c.altura.max((y / maior).clamp(0.0, 1.0));
                c.cor = cor;
            }
        }
    }
    let centro = |x: f64| (primeira(x) + cheia / 2).min(colunas - 1);
    let marcas = if de == ate {
        vec![(centro(de), numero(de, ALGARISMOS_VISOR))]
    } else {
        marcas(eixo, true, colunas, centro)
    };
    Some((plano, marcas))
}
