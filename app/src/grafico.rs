//! O gráfico da conta. Aqui só há posição na tela; os pontos vêm prontos.

use eframe::egui::epaint::Mesh;
use eframe::egui::{
    Color32, Id, Pos2, Rangef, Rect, Role, Sense, Shape, Stroke, Ui, WidgetInfo, pos2, vec2,
};
use nucleo::idioma::frase;
use nucleo::modo::{Grafico, Saida};

use crate::botao::Quadro;
use crate::tema::{self, Peso};
use comum::eixo::{Eixo, Plano, faixa_do_histograma, finitos, menor_vao, topo};

/// `visivel` é a altura do painel: num painel baixo o gráfico encolhe, para os
/// fatos aparecerem sem rolar.
pub fn mostra(ui: &mut Ui, q: &Quadro, saida: &Saida, visivel: f32) {
    let Some(grafico) = &saida.grafico else {
        return;
    };
    let altura = (visivel * tema::PARTE_GRAFICO).clamp(tema::GRAFICO_MINIMO, tema::GRAFICO);
    let tamanho = vec2(ui.available_width(), altura + tema::MARCAS);
    let (_, area) = ui.allocate_space(tamanho);
    let resposta = ui.interact(area, Id::unique("grafico"), Sense::hover());
    let nome = format!("{}: {}", frase("Gráfico", "Graph"), saida.linha);
    resposta.widget_info(|| WidgetInfo::labeled(Role::Image, true, &nome));

    let plano = area.with_max_y(area.top() + altura);
    let eixo = match grafico {
        Grafico::Curva { pontos, destaque } => {
            curva(ui, q, plano, &finitos(pontos), &finitos(destaque))
        }
        Grafico::Barras { barras, destaque } => {
            desenha_barras(ui, q, plano, &finitos(barras), &finitos(destaque))
        }
        Grafico::Histograma {
            de,
            largura,
            contagens,
            media,
        } => {
            let eixo = faixa_do_histograma(*de, *largura, contagens.len());
            if let Some(eixo) = eixo {
                histograma(ui, q, plano, eixo, contagens, *media);
            }
            eixo
        }
        Grafico::Dispersao { pontos, reta } => {
            dispersao(ui, q, nuvem(plano), &finitos(pontos), *reta)
        }
    };
    let base = Stroke::new(tema::LINHA, q.cores.secundario);
    ui.painter().hline(plano.x_range(), plano.bottom(), base);
    if let Some(eixo) = eixo {
        let inteiros = matches!(grafico, Grafico::Barras { .. });
        let faixa = match grafico {
            Grafico::Dispersao { .. } => nuvem(plano).x_range(),
            _ => plano.x_range(),
        };
        marcas(ui, q, plano, faixa, eixo, inteiros);
    }
}

/// Onde ficam os centros dos pontos: o círculo inteiro cabe no plano.
fn nuvem(plano: Rect) -> Rect {
    plano.shrink(tema::FOLGA_NUVEM)
}

/// Do plano dos dados para a tela, com y a partir do zero embaixo.
fn na_tela(plano: Rect, eixo: Eixo, topo: f64, (x, y): (f64, f64)) -> Pos2 {
    let livre = plano.height() - tema::CURVA;
    let altura = (y / topo).clamp(0.0, 1.0) as f32 * livre;
    pos2(
        plano.left() + eixo.fracao(x) as f32 * plano.width(),
        plano.bottom() - altura,
    )
}

fn curva(
    ui: &Ui,
    q: &Quadro,
    plano: Rect,
    pontos: &[(f64, f64)],
    destaque: &[(f64, f64)],
) -> Option<Eixo> {
    let todos = || pontos.iter().chain(destaque);
    let eixo = Eixo::novo(todos().map(|p| p.0))?;
    let maior = topo(todos());
    let leva = |p: &(f64, f64)| na_tela(plano, eixo, maior, *p);
    let regiao: Vec<Pos2> = destaque.iter().map(leva).collect();
    ui.painter().add(Shape::mesh(sob_a_curva(
        &regiao,
        plano.bottom(),
        q.cores.destaque,
    )));
    let linha: Vec<Pos2> = pontos.iter().map(leva).collect();
    if linha.len() > 1 {
        let traco = Stroke::new(tema::CURVA, q.cores.texto);
        ui.painter().add(Shape::line(linha, traco));
    }
    Some(eixo)
}

/// Um trapézio entre cada dois pontos. A região é côncava nas caudas, e o
/// `egui` só preenche direito polígono convexo.
pub fn sob_a_curva(pontos: &[Pos2], base: f32, cor: Color32) -> Mesh {
    let mut malha = Mesh::default();
    if pontos.len() < 2 {
        return malha;
    }
    for p in pontos {
        malha.colored_vertex(*p, cor);
        malha.colored_vertex(pos2(p.x, base), cor);
    }
    for i in 0..pontos.len() as u32 - 1 {
        let k = 2 * i;
        malha.add_triangle(k, k + 1, k + 2);
        malha.add_triangle(k + 1, k + 2, k + 3);
    }
    malha
}

fn desenha_barras(
    ui: &Ui,
    q: &Quadro,
    plano: Rect,
    fora: &[(f64, f64)],
    destaque: &[(f64, f64)],
) -> Option<Eixo> {
    let todas = || fora.iter().chain(destaque);
    let vao = menor_vao(todas().map(|p| p.0));
    let eixo = Eixo::novo(todas().map(|p| p.0))?;
    let maior = topo(todas());
    // Meia barra de cada lado, para as das pontas não saírem do plano.
    let eixo = if fora.len() + destaque.len() > 1 {
        eixo.com_folga(vao / 2.0)
    } else {
        eixo
    };
    let primeira = todas().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let passo = (eixo.fracao(primeira + vao) - eixo.fracao(primeira)) as f32 * plano.width();
    let largura = (passo * tema::PARTE_BARRA).clamp(tema::LINHA, tema::BARRA_MAXIMA);
    for (barras, cor) in [(fora, q.cores.barra), (destaque, q.cores.destaque)] {
        for p in barras.iter().filter(|p| p.1 > 0.0) {
            let alto = na_tela(plano, eixo, maior, *p);
            let barra = Rect::from_x_y_ranges(
                alto.x - largura / 2.0..=alto.x + largura / 2.0,
                alto.y..=plano.bottom(),
            );
            ui.painter().rect_filled(barra, 0.0, cor);
        }
    }
    Some(eixo)
}

/// A altura sai da contagem e o lugar, da ordem da classe.
fn histograma(ui: &Ui, q: &Quadro, plano: Rect, eixo: Eixo, contagens: &[u32], media: f64) {
    let maior = contagens.iter().copied().max().unwrap_or(0).max(1);
    let livre = plano.height() - tema::CURVA;
    let passo = plano.width() / contagens.len() as f32;
    let vao = tema::VAO_COLUNAS.min(passo * tema::PARTE_VAO);
    for (i, contagem) in contagens.iter().enumerate().filter(|(_, c)| **c > 0) {
        let altura = (f64::from(*contagem) / f64::from(maior)) as f32 * livre;
        let esquerda = plano.left() + i as f32 * passo;
        let coluna = Rect::from_x_y_ranges(
            esquerda + vao / 2.0..=esquerda + passo - vao / 2.0,
            plano.bottom() - altura.max(tema::COLUNA_MINIMA)..=plano.bottom(),
        );
        ui.painter().rect_filled(coluna, 0.0, q.cores.barra);
    }
    if media.is_finite() {
        // O traço inteiro fica no plano, mesmo com a média na borda.
        let dentro = plano.shrink(tema::CURVA / 2.0);
        let x = plano.left() + eixo.fracao(media) as f32 * plano.width();
        let x = x.clamp(dentro.left(), dentro.right());
        let traco = Stroke::new(tema::CURVA, q.cores.destaque);
        ui.painter().vline(x, plano.y_range(), traco);
    }
}

fn dispersao(
    ui: &Ui,
    q: &Quadro,
    dentro: Rect,
    pontos: &[(f64, f64)],
    reta: Option<(f64, f64)>,
) -> Option<Eixo> {
    // Aqui y não é probabilidade: pode ser negativo e não começa em zero.
    let plano = Plano::novo(pontos, reta)?;
    let onde = |(x, y): (f64, f64)| {
        pos2(
            dentro.left() + x as f32 * dentro.width(),
            dentro.bottom() - y as f32 * dentro.height(),
        )
    };
    let desenha_reta = || {
        if let Some((esquerda, direita)) = plano.reta() {
            let pontas = [onde((0.0, esquerda)), onde((1.0, direita))];
            let traco = Stroke::new(tema::CURVA, q.cores.destaque);
            ui.painter().line_segment(pontas, traco);
        }
    };
    let muitos = pontos.len() > tema::POUCOS_PONTOS;
    let raio = if muitos {
        tema::PONTO_MIUDO
    } else {
        tema::PONTO
    };
    if !muitos {
        desenha_reta();
    }
    for p in pontos {
        let centro = onde(plano.lugar(*p));
        ui.painter().circle_filled(centro, raio, q.cores.texto);
    }
    if muitos {
        desenha_reta();
    }
    Some(plano.x)
}

/// `faixa` é o trecho da largura do plano que o eixo ocupa.
fn marcas(ui: &Ui, q: &Quadro, plano: Rect, faixa: Rangef, eixo: Eixo, inteiros: bool) {
    let cor = q.cores.secundario;
    let monta = |(x, texto): &(f64, String)| {
        let job = tema::trabalho(ui.ctx(), texto, tema::T_APOIO, Peso::Normal, cor);
        let galera = ui.painter().layout_job(job);
        let centro = faixa.min + eixo.fracao(*x) as f32 * faixa.span();
        // As das pontas ficam dentro do painel.
        let ultimo = (plano.right() - galera.size().x).max(plano.left());
        let esquerda = (centro - galera.size().x / 2.0).clamp(plano.left(), ultimo);
        (centro, esquerda, galera)
    };
    let cabem = |marcas: &[(f64, String)]| {
        let postas: Vec<_> = marcas.iter().map(monta).collect();
        postas
            .windows(2)
            .all(|p| p[0].1 + p[0].2.size().x + tema::VAO_MARCAS <= p[1].1)
    };
    for marca in &eixo.marcas(inteiros, cabem) {
        let (centro, esquerda, galera) = monta(marca);
        let risco = plano.bottom()..=plano.bottom() + tema::RISCO;
        ui.painter()
            .vline(centro, risco, Stroke::new(tema::LINHA, cor));
        let onde = pos2(esquerda, plano.bottom() + tema::MARGEM);
        ui.painter().galley(onde, galera, cor);
    }
}
