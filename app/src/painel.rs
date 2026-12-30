//! Gráfico, passo a passo e histórico, ao lado da coluna.

use std::ops::Range;

use eframe::egui::{
    Align, Align2, Color32, Label, Layout, Rect, ScrollArea, Stroke, Ui, UiBuilder, pos2, vec2,
};
use nucleo::modo::Saida;

use nucleo::idioma::frase;

use crate::botao::{Botao, Grupo, Letra, Quadro, corta, escreve};
use crate::grafico;
use crate::tema::{self, Peso};
use comum::estado::{Aba, Comando, Estado, valor_que_cabe};

/// `rolagem` é quanto o Page Down pediu desde o último quadro.
pub fn mostra(ui: &mut Ui, q: &mut Quadro, estado: &Estado, rect: Rect, rolagem: f32) {
    let c = q.cores;
    ui.painter().vline(
        rect.left(),
        rect.y_range(),
        Stroke::new(tema::LINHA, c.linha),
    );
    let abas = [
        (Aba::Grafico, frase("Gráfico", "Graph")),
        (Aba::Passos, frase("Passo a passo", "Step by step")),
        if estado.tem_tabela() {
            (Aba::Valores, frase("Valores", "Values"))
        } else {
            (Aba::Historico, frase("Histórico", "History"))
        },
    ];
    let abas = &abas[usize::from(!estado.com_grafico())..];
    let mede = |nome: &str| {
        let job = tema::trabalho(ui.ctx(), nome, tema::T_FUNCAO, Peso::Medio, c.texto);
        ui.painter().layout_job(job).size().x
    };
    // Num painel estreito, as abas e o espaço entre elas encolhem juntos.
    let vaos = (abas.len() - 1) as f32 * tema::VAO_ABAS;
    let ocupam = abas.iter().map(|(_, nome)| mede(nome)).sum::<f32>() + vaos;
    let encolhe = ((rect.width() - 2.0 * tema::MARGEM_TEXTO) / ocupam).min(1.0);
    let mut x = rect.left() + tema::MARGEM_TEXTO;
    for &(aba, nome) in abas {
        let acesa = estado.aba() == aba;
        let cor = if acesa { c.texto } else { c.secundario };
        let largura = mede(nome) * encolhe;
        let area = Rect::from_min_size(
            pos2(x, rect.top() + tema::MARGEM),
            vec2(largura, tema::BOTAO_ICONE),
        );
        q.botao(
            ui,
            &Botao {
                grupo: Grupo::Abas,
                // Fixo por aba: o foco não pula quando a do gráfico aparece.
                indice: aba as usize,
                rect: area,
                nome,
                comando: Comando::MostraAba(aba),
                fundo: c.fundo,
                ligado: true,
                marcado: Some(acesa),
                dica: false,
            },
        );
        escreve(
            ui,
            area,
            Align2::CENTER_CENTER,
            Letra {
                texto: nome,
                tamanho: tema::T_FUNCAO,
                minimo: tema::T_FUNCAO_MINIMO,
                peso: Peso::Medio,
                cor,
            },
        );
        if acesa {
            let barra = area.with_min_y(area.bottom() - tema::BARRA_ATIVA);
            ui.painter().rect_filled(barra, 0.0, c.destaque);
        }
        x += largura + tema::VAO_ABAS * encolhe;
    }

    let dentro = Rect::from_min_max(
        pos2(
            rect.left() + tema::MARGEM_TEXTO,
            rect.top() + tema::MARGEM + tema::BOTAO_ICONE + tema::MARGEM_TEXTO,
        ),
        pos2(rect.right(), rect.bottom()),
    );
    // Cada aba guarda a própria posição de rolagem.
    let mut filho = ui.new_child(
        UiBuilder::new()
            .id_salt(("painel", estado.aba() as u8))
            .max_rect(dentro),
    );
    ScrollArea::vertical()
        .auto_shrink(false)
        .show(&mut filho, |ui| {
            if rolagem != 0.0 {
                ui.scroll_with_delta(vec2(0.0, -rolagem));
            }
            ui.set_max_width(dentro.width() - tema::MARGEM_TEXTO);
            match (estado.aba(), estado.resultado()) {
                (Aba::Historico, _) => historico(ui, q, estado),
                (Aba::Valores, _) => valores(ui, q, estado),
                (_, Err(e)) => texto(ui, &e.0, tema::T_FUNCAO, Peso::Normal, c.erro),
                (Aba::Grafico, Ok(saida)) => {
                    grafico::mostra(ui, q, saida, dentro.height());
                    ui.add_space(tema::VAO_GRAFICO);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    fatos(ui, q, saida);
                }
                (Aba::Passos, Ok(saida)) => passos(ui, q, saida),
            }
            ui.add_space(tema::MARGEM_TEXTO);
        });
}

fn texto(ui: &mut Ui, texto: &str, tamanho: f32, peso: Peso, cor: Color32) {
    let job = tema::espaca(tema::trabalho(ui.ctx(), texto, tamanho, peso, cor));
    ui.add(Label::new(job).wrap());
}

fn passos(ui: &mut Ui, q: &Quadro, saida: &Saida) {
    let c = q.cores;
    ui.spacing_mut().item_spacing.y = 0.0;
    for (i, passo) in saida.passos.iter().enumerate() {
        let topo = ui.cursor().min;
        let numero = format!("{}.", i + 1);
        let numero = tema::trabalho(ui.ctx(), &numero, tema::T_PASSO, Peso::Normal, c.texto);
        let numero = ui.painter().layout_job(tema::espaca(numero));
        ui.painter().galley(topo, numero, c.texto);
        let largura = ui.available_width() - tema::RECUO_PASSO;
        let area = Rect::from_min_size(
            topo + vec2(tema::RECUO_PASSO, 0.0),
            vec2(largura, ui.available_height()),
        );
        ui.scope_builder(
            UiBuilder::new().id_salt(("passo", i)).max_rect(area),
            |ui| {
                texto(ui, &passo.titulo, tema::T_PASSO, Peso::Normal, c.secundario);
                texto(ui, &passo.conta, tema::T_PASSO, Peso::Medio, c.texto);
            },
        );
        ui.add_space(tema::VAO_PASSOS);
    }
    if !saida.passos.is_empty() && !saida.fatos.is_empty() {
        ui.add_space(tema::VAO_FATOS);
    }
    fatos(ui, q, saida);
}

fn fatos(ui: &mut Ui, q: &Quadro, saida: &Saida) {
    for (nome, valor) in &saida.fatos {
        fato(ui, q, nome, valor);
        ui.add_space(tema::VAO_FATOS);
    }
}

/// Nome à esquerda e valor à direita; valor comprido desce para a linha de baixo.
fn fato(ui: &mut Ui, q: &Quadro, nome: &str, valor: &str) {
    let c = q.cores;
    let largura = ui.available_width();
    let monta = |t, peso, cor| tema::espaca(tema::trabalho(ui.ctx(), t, tema::T_FUNCAO, peso, cor));
    let job_nome = monta(nome, Peso::Normal, c.secundario);
    let job_valor = monta(valor, Peso::Medio, c.texto);
    let mede = |job: &eframe::egui::text::LayoutJob| ui.painter().layout_job(job.clone()).size().x;
    if mede(&job_nome) + 2.0 * tema::MARGEM + mede(&job_valor) <= largura {
        ui.horizontal(|ui| {
            ui.add(Label::new(job_nome).extend());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(Label::new(job_valor).extend());
            });
        });
    } else {
        ui.add(Label::new(job_nome).wrap());
        ui.add(Label::new(job_valor).wrap());
    }
}

fn historico(ui: &mut Ui, q: &mut Quadro, estado: &Estado) {
    let c = q.cores;
    ui.spacing_mut().item_spacing.y = tema::VAO;
    if estado.historico().is_empty() {
        let aviso = frase(
            "Aperte = para guardar um cálculo aqui.",
            "Press = to save a calculation here.",
        );
        return texto(ui, aviso, tema::T_FUNCAO, Peso::Normal, c.secundario);
    }
    for (indice, h) in estado.historico().iter().enumerate() {
        let (_, rect) = ui.allocate_space(vec2(ui.available_width(), tema::ITEM_HISTORICO));
        q.botao(
            ui,
            &Botao {
                grupo: Grupo::Painel,
                indice,
                rect,
                nome: &format!(
                    "{} {} {}",
                    frase("Voltar a", "Back to"),
                    h.linha,
                    h.resultado
                ),
                comando: Comando::Restaura(indice),
                fundo: c.fundo,
                ligado: true,
                marcado: None,
                dica: false,
            },
        );
        let area = rect.shrink2(vec2(tema::VAO, tema::MARGEM));
        let linha = tema::trabalho(
            ui.ctx(),
            &h.linha,
            tema::T_APOIO,
            Peso::Normal,
            c.secundario,
        );
        let linha = ui.painter().layout_job(corta(linha, area.width(), 1));
        let onde = pos2(area.right() - linha.size().x, area.top());
        ui.painter().galley(onde, linha, c.secundario);
        escreve(
            ui,
            area,
            Align2::RIGHT_BOTTOM,
            Letra {
                texto: &h.resultado,
                tamanho: tema::T_HISTORICO,
                minimo: tema::T_APOIO,
                peso: Peso::Normal,
                cor: c.texto,
            },
        );
    }
    limpar(
        ui,
        q,
        estado.historico().len(),
        frase("Limpar histórico", "Clear history"),
        Comando::LimpaHistorico,
    );
}

/// A tabela, com uma coluna por campo. Apertar uma linha a devolve aos campos.
fn valores(ui: &mut Ui, q: &mut Quadro, estado: &Estado) {
    let c = q.cores;
    ui.spacing_mut().item_spacing.y = 0.0;
    let tabela = estado.tabela();
    let aviso = if estado.com_exemplo() {
        frase(
            "Exemplo. A primeira linha incluída ou uma lista colada toma o lugar dele.",
            "Example. The first row you add, or a list you paste, replaces it.",
        )
    } else if tabela.is_empty() {
        frase(
            "Preencha os campos e aperte Incluir, ou cole uma lista.",
            "Fill in the fields and press Add, or paste a list.",
        )
    } else {
        frase(
            "Aperte uma linha para corrigir. Uma lista colada entra no fim.",
            "Press a row to correct it. A pasted list goes at the end.",
        )
    };
    texto(ui, aviso, tema::T_FUNCAO, Peso::Normal, c.secundario);
    ui.add_space(tema::MARGEM);
    if tabela.is_empty() {
        return;
    }
    let rotulos: Vec<&str> = estado.campos()[..estado.colunas()]
        .iter()
        .map(|c| c.rotulo.as_str())
        .collect();
    let (_, cabecalho) = ui.allocate_space(vec2(ui.available_width(), tema::BOTAO_ICONE));
    celulas(ui, cabecalho, &rotulos, c.secundario);

    // O lugar de todas as linhas fica reservado, para a barra de rolagem valer,
    // mas só se desenham as que aparecem e as que as setas alcançam.
    let n = tabela.len();
    let altura = tema::BOTAO_ICONE;
    let (_, todas) = ui.allocate_space(vec2(ui.available_width(), n as f32 * altura));
    let vista = ui.clip_rect();
    let indice = |y: f32| ((y - todas.top()) / altura).max(0.0);
    let a_vista = (indice(vista.top()).floor() as usize).min(n)
        ..(indice(vista.bottom()).ceil() as usize).min(n);
    let com_sobra = |r: &Range<usize>| {
        r.start.saturating_sub(tema::LINHAS_DE_SOBRA)..(r.end + tema::LINHAS_DE_SOBRA).min(n)
    };
    let do_foco = match q.foco {
        Some(Comando::Edita(i)) if i < n => i..i + 1,
        Some(Comando::LimpaTabela) => n..n,
        _ => 0..0,
    };
    let perto = com_sobra(&a_vista);
    let do_foco = if do_foco.end == 0 {
        do_foco
    } else {
        com_sobra(&do_foco)
    };
    // As que aparecem vêm primeiro: é nelas que o Tab entra.
    let ordem = a_vista
        .clone()
        .chain(perto.clone().filter(|i| !a_vista.contains(i)))
        .chain(do_foco.clone().filter(|i| !perto.contains(i)));
    for i in ordem {
        let valores = &tabela[i];
        let rect = Rect::from_min_size(
            pos2(todas.left(), todas.top() + i as f32 * altura),
            vec2(todas.width(), altura),
        );
        let resposta = q.botao(
            ui,
            &Botao {
                grupo: Grupo::Painel,
                indice: i,
                rect,
                nome: &format!("{} {}", frase("Corrigir", "Correct"), valores.join(", ")),
                comando: Comando::Edita(i),
                fundo: c.fundo,
                ligado: true,
                marcado: None,
                dica: false,
            },
        );
        // O leitor de tela não vê as linhas que faltam: diz a ele quantas são.
        ui.ctx().accesskit_node_builder(resposta.id, |no| {
            no.set_position_in_set(i + 1);
            no.set_size_of_set(n);
        });
        if ui.is_rect_visible(rect) {
            let livre = todas.width() / valores.len().max(1) as f32 - 2.0 * tema::VAO;
            let cabe = |t: &str| {
                let menor =
                    tema::trabalho(ui.ctx(), t, tema::T_NUMERO_MINIMO, Peso::Normal, c.texto);
                ui.painter().layout_job(menor).size().x <= livre
            };
            let cabem: Vec<String> = valores.iter().map(|v| valor_que_cabe(v, cabe)).collect();
            let cabem: Vec<&str> = cabem.iter().map(String::as_str).collect();
            celulas(ui, rect, &cabem, c.texto);
        }
    }
    // Sem a última linha pronta, a seta pularia as do meio e cairia em Limpar.
    if perto.end == n || do_foco.end == n {
        limpar(
            ui,
            q,
            n,
            frase("Limpar tabela", "Clear table"),
            Comando::LimpaTabela,
        );
    } else {
        ui.add_space(tema::BOTAO_ICONE);
    }
}

/// Uma linha da tabela, com os valores alinhados à direita.
fn celulas(ui: &Ui, rect: Rect, textos: &[&str], cor: Color32) {
    let largura = rect.width() / textos.len().max(1) as f32;
    for (i, texto) in textos.iter().enumerate() {
        let area = Rect::from_min_size(
            pos2(rect.left() + i as f32 * largura, rect.top()),
            vec2(largura, rect.height()),
        );
        escreve(
            ui,
            area.shrink2(vec2(tema::VAO, 0.0)),
            Align2::RIGHT_CENTER,
            Letra {
                texto,
                tamanho: tema::T_PASSO,
                minimo: tema::T_NUMERO_MINIMO,
                peso: Peso::Normal,
                cor,
            },
        );
    }
}

/// Botão no fim da lista, à direita.
fn limpar(ui: &mut Ui, q: &mut Quadro, indice: usize, nome: &str, comando: Comando) {
    let c = q.cores;
    let (_, faixa) = ui.allocate_space(vec2(ui.available_width(), tema::BOTAO_ICONE));
    let rect = faixa.with_min_x(faixa.right() - tema::BOTAO_LIMPAR);
    q.botao(
        ui,
        &Botao {
            grupo: Grupo::Painel,
            indice,
            rect,
            nome,
            comando,
            fundo: c.fundo,
            ligado: true,
            marcado: None,
            dica: false,
        },
    );
    escreve(
        ui,
        rect,
        Align2::CENTER_CENTER,
        Letra {
            texto: nome,
            tamanho: tema::T_FUNCAO,
            minimo: tema::T_FUNCAO_MINIMO,
            peso: Peso::Normal,
            cor: c.secundario,
        },
    );
}
