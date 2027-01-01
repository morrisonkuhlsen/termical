//! O gráfico da conta em colunas de blocos, e a dispersão em pontos de braille.
//! Só há posição aqui; os pontos vêm prontos do `nucleo`.

use nucleo::formato::{ALGARISMOS_VISOR, numero};
use nucleo::modo::Grafico;

use crate::tela::largura;
use comum::eixo::{Eixo, Plano as Nuvem, faixa_do_histograma, finitos, menor_vao, topo};

const BLOCOS: [&str; 9] = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
const OITAVOS: f64 = 8.0;
/// Uma barra mais larga que isto parece um painel, e não uma barra.
const BARRA_MAXIMA: usize = 6;
/// Espaços entre os números do eixo.
const VAO_MARCAS: usize = 2;
/// Pontos de um caractere braille.
const PONTOS_POR_COLUNA: usize = 2;
const PONTOS_POR_LINHA: usize = 4;
/// Bit de cada ponto a partir de U+2800, por linha e coluna. Padrão Unicode,
/// seção 21.1, Braille.
const BRAILLE: [[u32; PONTOS_POR_COLUNA]; PONTOS_POR_LINHA] =
    [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
/// Até aqui cada dado é um quadrado de 2×2 pontos, que se vê melhor. Mais que
/// isso, a nuvem viraria mancha.
const POUCOS_PONTOS: usize = 60;

/// A que parte do desenho uma coluna pertence, para quem escolhe a cor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cor {
    Fora,
    Evento,
    /// Linha da média no vazio e por cima de uma coluna do histograma.
    Media,
    MediaNaColuna,
    Ponto,
    Reta,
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
    let mut media_em = None;
    let (plano, marcas) = match grafico {
        Grafico::Curva { pontos, destaque } => {
            curva(&finitos(pontos), &finitos(destaque), colunas)?
        }
        Grafico::Barras { barras, destaque } => {
            desenha_barras(&finitos(barras), &finitos(destaque), colunas)?
        }
        Grafico::Histograma {
            de,
            largura,
            contagens,
            media,
        } => {
            let eixo = faixa_do_histograma(*de, *largura, contagens.len())?;
            media_em = media
                .is_finite()
                .then(|| da_fracao(eixo.fracao(*media), colunas));
            histograma(eixo, contagens, colunas, altura)
        }
        Grafico::Dispersao { pontos, reta } => {
            let (linhas, marcas) = dispersao(&finitos(pontos), *reta, colunas, altura)?;
            return Some(com_eixo(linhas, marcas, colunas));
        }
    };
    let linhas = (0..altura)
        .rev()
        .map(|abaixo| linha(&plano, altura, abaixo, media_em))
        .collect();
    Some(com_eixo(linhas, marcas, colunas))
}

fn com_eixo(
    linhas: Vec<Vec<(String, Cor)>>,
    marcas: Vec<(usize, String)>,
    colunas: usize,
) -> Desenho {
    let mut eixo = vec!['─'; colunas];
    let mut numeros = String::new();
    for (coluna, texto) in marcas {
        eixo[coluna] = '┴';
        let vao = inicio(coluna, &texto, colunas).saturating_sub(largura(&numeros));
        numeros.push_str(&" ".repeat(vao));
        numeros.push_str(&texto);
    }
    Desenho {
        linhas,
        eixo: eixo.into_iter().collect(),
        numeros,
    }
}

/// Acrescenta à linha, juntando ao trecho anterior o que tem a mesma cor.
fn junta(trechos: &mut Vec<(String, Cor)>, texto: &str, cor: Cor) {
    match trechos.last_mut() {
        Some((antes, a_cor)) if *a_cor == cor => antes.push_str(texto),
        _ => trechos.push((texto.to_owned(), cor)),
    }
}

/// Coluna em que cai a fração `f` da largura.
fn da_fracao(f: f64, colunas: usize) -> usize {
    ((f * colunas as f64) as usize).min(colunas - 1)
}

fn linha(
    plano: &[Coluna],
    altura: usize,
    abaixo: usize,
    media_em: Option<usize>,
) -> Vec<(String, Cor)> {
    let mut trechos: Vec<(String, Cor)> = Vec::new();
    for (i, c) in plano.iter().enumerate() {
        let mut nivel = (c.altura * altura as f64 * OITAVOS).round();
        // O evento aparece mesmo quando a cauda é fina demais para a escala.
        if c.cor == Cor::Evento && c.altura > 0.0 {
            nivel = nivel.max(1.0);
        }
        let aqui = (nivel - abaixo as f64 * OITAVOS).clamp(0.0, OITAVOS);
        if media_em == Some(i) {
            // O traço toma a célula: o fundo dela mostra a coluna que está atrás.
            let coberta = aqui >= OITAVOS / 2.0;
            let cor = if coberta {
                Cor::MediaNaColuna
            } else {
                Cor::Media
            };
            junta(&mut trechos, "│", cor);
        } else {
            junta(&mut trechos, BLOCOS[aqui as usize], c.cor);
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
    let coluna = |x: f64| da_fracao(eixo.fracao(x), colunas);
    let regioes = regioes(destaque, eixo);
    let mut plano: Vec<Coluna> = (0..colunas)
        .map(|i| {
            let centro = (i as f64 + 0.5) / colunas as f64;
            let dentro = regioes
                .iter()
                .any(|(de, ate)| (*de..=*ate).contains(&centro));
            Coluna {
                altura: (altura_em(pontos, eixo, centro) / maior).clamp(0.0, 1.0),
                cor: if dentro { Cor::Evento } else { Cor::Fora },
            }
        })
        .collect();
    // Região mais estreita que uma coluna: pinta a que a contém.
    for (de, ate) in regioes {
        let (i, j) = (da_fracao(de, colunas), da_fracao(ate, colunas));
        if plano[i..=j].iter().all(|c| c.cor == Cor::Fora) {
            plano[da_fracao((de + ate) / 2.0, colunas)].cor = Cor::Evento;
        }
    }
    Some((plano, marcas(eixo, false, colunas, coluna)))
}

/// Trechos do destaque, em frações do eixo. Um pedaço de altura zero separa dois
/// deles: é assim que as duas caudas de um teste vêm numa lista só.
fn regioes(destaque: &[(f64, f64)], eixo: Eixo) -> Vec<(f64, f64)> {
    let mut regioes: Vec<(f64, f64)> = Vec::new();
    let mut aberta = false;
    for par in destaque.windows(2) {
        let (de, ate) = (eixo.fracao(par[0].0), eixo.fracao(par[1].0));
        if de >= ate {
            continue;
        }
        let pinta = par[0].1 > 0.0 || par[1].1 > 0.0;
        match regioes.last_mut() {
            Some(ultima) if pinta && aberta => ultima.1 = ate,
            _ if pinta => regioes.push((de, ate)),
            _ => {}
        }
        aberta = pinta;
    }
    regioes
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

/// Colunas encostadas: um vão de um caractere pareceria uma classe vazia.
fn histograma(eixo: Eixo, contagens: &[u32], colunas: usize, altura: usize) -> Plano {
    let maior = contagens.iter().copied().max().unwrap_or(0).max(1);
    // Uma entre centenas ainda ocupa o menor bloco.
    let minimo = 1.0 / (altura.max(1) as f64 * OITAVOS);
    let n = contagens.len();
    let mut plano = vec![VAZIA; colunas];
    for (i, contagem) in contagens.iter().enumerate().filter(|(_, c)| **c > 0) {
        let fracao = (f64::from(*contagem) / f64::from(maior)).max(minimo);
        // Com mais classes que colunas, dividem uma, e vale a mais alta.
        let de = i * colunas / n;
        let ate = ((i + 1) * colunas / n).max(de + 1);
        for c in &mut plano[de..ate] {
            c.altura = c.altura.max(fracao);
        }
    }
    let coluna = |x: f64| da_fracao(eixo.fracao(x), colunas);
    (plano, marcas(eixo, false, colunas, coluna))
}

type Nuvens = (Vec<Vec<(String, Cor)>>, Vec<(usize, String)>);

fn dispersao(
    pontos: &[(f64, f64)],
    reta: Option<(f64, f64)>,
    colunas: usize,
    altura: usize,
) -> Option<Nuvens> {
    let plano = Nuvem::novo(pontos, reta)?;
    if altura == 0 {
        return None;
    }
    let (largos, altos) = (colunas * PONTOS_POR_COLUNA, altura * PONTOS_POR_LINHA);
    // Bits de cada célula, de cima para baixo: os da reta e os dos dados.
    let mut da_reta = vec![0_u32; colunas * altura];
    let mut dos_dados = da_reta.clone();
    let acende = |celulas: &mut [u32], x: usize, y: usize| {
        let celula = y / PONTOS_POR_LINHA * colunas + x / PONTOS_POR_COLUNA;
        celulas[celula] |= BRAILLE[y % PONTOS_POR_LINHA][x % PONTOS_POR_COLUNA];
    };
    // Lugar na grade de pontos; `lado` é o do quadrado, que fica inteiro nela.
    let na_grade = |(x, y): (f64, f64), lado: usize| {
        let lugar = |f: f64, n: usize| (f * n.saturating_sub(lado) as f64).round() as usize;
        (lugar(x, largos), lugar(1.0 - y, altos))
    };
    if let Some((esquerda, direita)) = plano.reta() {
        // Um passo por ponto da grade no lado maior: a reta não tem buracos.
        let passos = largos.max(altos);
        for i in 0..=passos {
            let f = i as f64 / passos as f64;
            let y = esquerda + (direita - esquerda) * f;
            let (x, y) = na_grade((f, y), 1);
            acende(&mut da_reta, x, y);
        }
    }
    let lado = if pontos.len() > POUCOS_PONTOS { 1 } else { 2 };
    for p in pontos {
        let (x, y) = na_grade(plano.lugar(*p), lado);
        for (dx, dy) in (0..lado).flat_map(|dx| (0..lado).map(move |dy| (dx, dy))) {
            acende(&mut dos_dados, x + dx, y + dy);
        }
    }
    // Uma célula tem uma cor só. Vale a do dado, a não ser que a nuvem cubra mais
    // da metade da reta: aí a reta passa por cima, ou não se veria.
    let na_reta = || da_reta.iter().zip(&dos_dados).filter(|(r, _)| **r != 0);
    let cobertas = na_reta().filter(|(_, d)| **d != 0).count();
    let reta_na_frente = 2 * cobertas > na_reta().count();
    let linhas = da_reta
        .chunks(colunas)
        .zip(dos_dados.chunks(colunas))
        .map(|(retas, dados)| {
            let mut trechos = Vec::new();
            for (r, d) in retas.iter().zip(dados) {
                let (bits, cor) = if *d == 0 || (reta_na_frente && *r != 0) {
                    (*r, Cor::Reta)
                } else {
                    (*d, Cor::Ponto)
                };
                // Vazio é espaço, e não o braille sem pontos, que há fonte que
                // desenha com círculos.
                let sinal = match bits {
                    0 => ' ',
                    bits => char::from_u32(0x2800 + bits).unwrap_or(' '),
                };
                junta(&mut trechos, sinal.encode_utf8(&mut [0; 4]), cor);
            }
            trechos
        })
        .collect();
    let coluna = |x: f64| na_grade((plano.x.fracao(x), 0.0), lado).0 / PONTOS_POR_COLUNA;
    let marcas = marcas(plano.x, false, colunas, coluna);
    Some((linhas, marcas))
}
