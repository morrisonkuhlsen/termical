//! Retrato da janela sem abrir janela: pinta num arquivo os triângulos que o
//! `egui` mandaria para a placa de vídeo. Para olhar a tela:
//! `RETRATO=/pasta cargo test -p app retrato` grava um `.ppm` por caso.

use std::path::Path;

use eframe::egui::epaint::{Mesh, Primitive};
use eframe::egui::{Color32, ColorImage, Pos2, Rect, TextureId};

use crate::testes::{Bancada, QUASE_PERFEITA};
use comum::estado::{Aba, Comando};

/// Pixels por ponto, como numa tela de alta densidade.
const DENSIDADE: f32 = 2.0;

struct Imagem {
    largura: usize,
    altura: usize,
    pixels: Vec<Color32>,
}

impl Imagem {
    /// Um triângulo com cor e textura interpoladas.
    fn triangulo(&mut self, malha: &Mesh, t: [u32; 3], recorte: Rect, letras: &ColorImage) {
        let v = t.map(|i| malha.vertices[i as usize]);
        let p = v.map(|v| v.pos * DENSIDADE);
        let cruz =
            |a: Pos2, b: Pos2, c: Pos2| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        let area = cruz(p[0], p[1], p[2]);
        if area == 0.0 {
            return;
        }
        let caixa = Rect::from_points(&p).intersect(recorte * DENSIDADE);
        let (x0, y0) = (
            caixa.left().max(0.0) as usize,
            caixa.top().max(0.0) as usize,
        );
        let x1 = (caixa.right().ceil().max(0.0) as usize).min(self.largura);
        let y1 = (caixa.bottom().ceil().max(0.0) as usize).min(self.altura);
        for y in y0..y1 {
            for x in x0..x1 {
                let c = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                if !caixa.contains(c) {
                    continue;
                }
                let w = [
                    cruz(p[1], p[2], c) / area,
                    cruz(p[2], p[0], c) / area,
                    cruz(p[0], p[1], c) / area,
                ];
                // A aresta comum a dois triângulos é de um só.
                let dentro = (0..3).all(|i| {
                    let (a, b) = (p[(i + 1) % 3], p[(i + 2) % 3]);
                    let d = if area > 0.0 { b - a } else { a - b };
                    w[i] > 0.0 || (w[i] == 0.0 && (d.y < 0.0 || (d.y == 0.0 && d.x > 0.0)))
                });
                if !dentro {
                    continue;
                }
                let soma = |f: &dyn Fn(usize) -> f32| (0..3).map(|i| w[i] * f(i)).sum::<f32>();
                let u = soma(&|i| v[i].uv.x) * letras.resolution()[0] as f32;
                let r = soma(&|i| v[i].uv.y) * letras.resolution()[1] as f32;
                let letra = amostra(letras, u - 0.5, r - 0.5);
                let fonte: [f32; 4] = std::array::from_fn(|k| {
                    soma(&|i| f32::from(v[i].color.to_array()[k])) * letra[k] / 255.0
                });
                let fundo = &mut self.pixels[y * self.largura + x];
                let velho = fundo.to_array();
                let novo: [u8; 4] = std::array::from_fn(|k| {
                    (fonte[k] + f32::from(velho[k]) * (1.0 - fonte[3] / 255.0)).round() as u8
                });
                *fundo = Color32::from_rgba_premultiplied(novo[0], novo[1], novo[2], novo[3]);
            }
        }
    }

    fn grava(&self, arquivo: &Path) {
        let mut bytes = format!("P6 {} {} 255\n", self.largura, self.altura).into_bytes();
        bytes.extend(self.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]));
        std::fs::write(arquivo, bytes).unwrap();
    }
}

/// Média dos quatro vizinhos, como a placa de vídeo faz.
fn amostra(imagem: &ColorImage, u: f32, v: f32) -> [f32; 4] {
    let [largura, altura] = imagem.resolution();
    let ponto = |x: f32, y: f32| {
        let x = (x.max(0.0) as usize).min(largura - 1);
        let y = (y.max(0.0) as usize).min(altura - 1);
        imagem.pixels()[y * largura + x].to_array().map(f32::from)
    };
    let (x, y) = (u.floor(), v.floor());
    let (fx, fy) = (u - x, v - y);
    let cantos = [
        (ponto(x, y), (1.0 - fx) * (1.0 - fy)),
        (ponto(x + 1.0, y), fx * (1.0 - fy)),
        (ponto(x, y + 1.0), (1.0 - fx) * fy),
        (ponto(x + 1.0, y + 1.0), fx * fy),
    ];
    std::array::from_fn(|k| cantos.iter().map(|(c, p)| c[k] * p).sum())
}

fn retrata(b: &mut Bancada) -> Imagem {
    b.assenta();
    b.ctx.set_pixels_per_point(DENSIDADE);
    b.assenta();
    let saida = b.quadro(vec![]);
    let malhas = b.ctx.tessellate(saida.shapes.clone(), DENSIDADE);
    saida.drop_without_applying_deltas();
    let letras = b.ctx.fonts(|f| f.image());
    let (largura, altura) = (b.tamanho.x * DENSIDADE, b.tamanho.y * DENSIDADE);
    let (largura, altura) = (largura as usize, altura as usize);
    let mut imagem = Imagem {
        largura,
        altura,
        pixels: vec![Color32::BLACK; largura * altura],
    };
    for m in &malhas {
        // Só há a textura das letras aqui; a da logo fica de fora.
        if let Primitive::Mesh(malha) = &m.primitive
            && malha.texture_id == TextureId::default()
        {
            for t in malha.triangles() {
                imagem.triangulo(malha, t, m.clip_rect, &letras);
            }
        }
    }
    imagem
}

/// Grava um retrato, se `RETRATO` diz onde. Cada teste roda na sua thread: pintar
/// tudo num só levava minutos.
fn grava(nome: &str, b: &mut Bancada) {
    if let Some(pasta) = std::env::var_os("RETRATO") {
        retrata(b).grava(&Path::new(&pasta).join(format!("{nome}.ppm")));
    }
}

fn sem_pasta() -> bool {
    std::env::var_os("RETRATO").is_none()
}

#[test]
fn retrato_formas() {
    if sem_pasta() {
        return;
    }
    for tecla in ["sino", "barras", "muitas"] {
        for escuro in [false, true] {
            let mut b = Bancada::grafica(tecla);
            b.app.estado.escuro = Some(escuro);
            let tema = if escuro { "escuro" } else { "claro" };
            grava(&format!("{tecla}-{tema}"), &mut b);
        }
    }
}

#[test]
fn retrato_listas() {
    if sem_pasta() {
        return;
    }
    for tecla in [
        "reta", "hist", "raro", "milhão", "nuvem", "negativa", "plana",
    ] {
        for escuro in [false, true] {
            let mut b = Bancada::lista(tecla);
            b.app.estado.escuro = Some(escuro);
            let tema = if escuro { "escuro" } else { "claro" };
            grava(&format!("lista-{tecla}-{tema}"), &mut b);
        }
    }
}

#[test]
fn retrato_tamanhos() {
    if sem_pasta() {
        return;
    }
    let mut b = Bancada::com_linhas(1000);
    grava("tabela-mil", &mut b);
    b.tamanho = eframe::egui::vec2(680.0, 560.0);
    grava("tabela-mil-baixa", &mut b);
    let mut b = Bancada::lista("hist");
    b.tamanho = eframe::egui::Vec2::from(crate::tema::JANELA_MINIMA);
    grava("lista-minima", &mut b);
    let mut b = Bancada::grafica("sino");
    b.tamanho = eframe::egui::vec2(680.0, 560.0);
    grava("baixa", &mut b);
    let mut b = Bancada::no_modo("reg");
    b.app.estado.cola(QUASE_PERFEITA);
    b.app.estado.executa(Comando::MostraAba(Aba::Grafico));
    grava("reg-quase", &mut b);
}

/// Os modos de verdade, como abrem, com o painel e sem ele.
fn retrata_modos(resto: usize) {
    if sem_pasta() {
        return;
    }
    for modo in nucleo::modo::modos().iter().skip(resto).step_by(3) {
        let mut b = Bancada::no_modo(modo.id());
        grava(modo.id(), &mut b);
        b.tamanho.x = 400.0;
        grava(&format!("{}-estreita", modo.id()), &mut b);
        b.app.estado.executa(Comando::GuardaMemoria);
        if b.app.estado.memoria().is_some() {
            grava(&format!("{}-memoria", modo.id()), &mut b);
            b.tamanho = eframe::egui::Vec2::from(crate::tema::JANELA_MINIMA);
            grava(&format!("{}-minima", modo.id()), &mut b);
        }
    }
}

#[test]
fn retrato_modos_1() {
    retrata_modos(0);
}

#[test]
fn retrato_modos_2() {
    retrata_modos(1);
}

#[test]
fn retrato_modos_3() {
    retrata_modos(2);
}

/// Inferência muda de campos, de gráfico e de avisos a cada tecla.
fn retrata_inferencia(resto: usize) {
    if sem_pasta() {
        return;
    }
    let teclas = Bancada::no_modo("inf").app.estado.modo().teclas();
    for (i, tecla) in teclas.iter().enumerate().skip(resto).step_by(5) {
        let mut b = Bancada::no_modo("inf");
        b.app.estado.executa(Comando::Funcao(i));
        grava(&format!("inf-{}", tecla.id), &mut b);
        b.app.estado.executa(Comando::MostraAba(Aba::Passos));
        grava(&format!("inf-{}-passos", tecla.id), &mut b);
        b.tamanho = eframe::egui::Vec2::from(crate::tema::JANELA_MINIMA);
        grava(&format!("inf-{}-minima", tecla.id), &mut b);
    }
}

#[test]
fn retrato_inferencia_1() {
    retrata_inferencia(0);
}

#[test]
fn retrato_inferencia_2() {
    retrata_inferencia(1);
}

#[test]
fn retrato_inferencia_3() {
    retrata_inferencia(2);
}

#[test]
fn retrato_inferencia_4() {
    retrata_inferencia(3);
}

#[test]
fn retrato_inferencia_5() {
    retrata_inferencia(4);
}
