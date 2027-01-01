//! O desenho. Lê o estado e anota onde cada coisa clicável ficou.

use comum::estado::{ALGARISMOS_MATRIZ, Aba, Comando, em_texto, valor_que_cabe};
use nucleo::formato::numero;
use nucleo::idioma::{frase, marca_decimal};
use nucleo::modo::{Resultado, Saida};
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::Style;
use ratatui::text::Span;
use ratatui::widgets::{Clear, Widget};

use crate::cores::{Cores, cores};
use crate::grafico::{self, Cor};
use crate::{Alvo, Foco, Terminal};

/// O nome, para quando a logo não cabe.
const MARCA: &str = "MorrisonKühlsen";
const LINHAS_LOGO: usize = 3;
const LARGURA_LOGO: usize = 18;
const LARGURA_MINIMA: u16 = 34;
const ALTURA_MINIMA: u16 = 14;
/// A partir daqui o painel cabe ao lado.
const LARGURA_COM_PAINEL: u16 = 80;
const COLUNA_MINIMA: u16 = 38;
const COLUNA_MAXIMA: u16 = 64;
const MARGEM: u16 = 2;
const VISOR_MINIMO: u16 = 3;
const VISOR_MAXIMO: u16 = 8;
/// Menos que isto não mostra um passo inteiro.
const PAINEL_MINIMO: u16 = 7;
const CAMPOS_POR_LINHA: usize = 5;
/// Rótulo, valor e traço.
const ALTURA_CAMPO: u16 = 3;
const LARGURA_CAMPO: usize = 10;
const FUNCOES_POR_LINHA: usize = 5;
const COLUNAS_TECLADO: u16 = 5;
const LINHAS_TECLADO: u16 = 4;
const LINHAS_RESULTADO: usize = 4;
const LINHAS_HISTORICO: usize = 3;
/// Linhas das colunas do gráfico, sem o eixo.
const GRAFICO_MINIMO: usize = 3;
const GRAFICO_MAXIMO: usize = 12;
const VAO_ABAS: usize = 3;

/// O mesmo teclado da janela, na mesma ordem. O `=` ocupa duas colunas.
const TECLADO: [(&str, Comando); 19] = [
    ("7", Comando::Digita('7')),
    ("8", Comando::Digita('8')),
    ("9", Comando::Digita('9')),
    ("⌫", Comando::Apaga),
    ("C", Comando::Limpa),
    ("4", Comando::Digita('4')),
    ("5", Comando::Digita('5')),
    ("6", Comando::Digita('6')),
    ("MS", Comando::GuardaMemoria),
    ("MR", Comando::UsaMemoria),
    ("1", Comando::Digita('1')),
    ("2", Comando::Digita('2')),
    ("3", Comando::Digita('3')),
    ("←", Comando::CampoAnterior),
    ("→", Comando::ProximoCampo),
    ("±", Comando::TrocaSinal),
    ("0", Comando::Digita('0')),
    (",", Comando::Digita(',')),
    ("=", Comando::Iguala),
];

/// Uma linha do painel, que pode ser clicável.
struct Trecho {
    /// Pedaços seguidos, cada um no seu estilo.
    partes: Vec<(String, Style)>,
    a_direita: bool,
    alvo: Option<Comando>,
}

pub fn largura(texto: &str) -> usize {
    Span::raw(texto).width()
}

/// Quebra em espaços; palavra maior que a linha, como 1000! exato, quebra onde der.
pub fn quebra(texto: &str, maximo: usize) -> Vec<String> {
    let maximo = maximo.max(1);
    let mut linhas = Vec::new();
    let mut atual = String::new();
    for palavra in texto.split(' ') {
        if !atual.is_empty() && largura(&atual) + 1 + largura(palavra) > maximo {
            linhas.push(std::mem::take(&mut atual));
        }
        if !atual.is_empty() {
            atual.push(' ');
        }
        let mut usado = largura(&atual);
        for c in palavra.chars() {
            let passo = largura(c.encode_utf8(&mut [0; 4]));
            if usado + passo > maximo && !atual.is_empty() {
                linhas.push(std::mem::take(&mut atual));
                usado = 0;
            }
            atual.push(c);
            usado += passo;
        }
    }
    linhas.push(atual);
    linhas
}

/// As primeiras linhas, com `…` quando sobrou texto.
fn corta(texto: &str, maximo: usize, linhas: usize) -> Vec<String> {
    let mut todas = quebra(texto, maximo);
    if todas.len() > linhas {
        todas.truncate(linhas);
        if let Some(ultima) = todas.last_mut() {
            while largura(ultima) >= maximo {
                ultima.pop();
            }
            ultima.push('…');
        }
    }
    todas
}

/// O fim do texto: num campo, é onde se escreve.
fn fim(texto: &str, maximo: usize) -> String {
    if largura(texto) <= maximo {
        return texto.to_owned();
    }
    let mut resto = texto.chars();
    while largura(resto.as_str()) >= maximo && resto.next().is_some() {}
    format!("…{}", resto.as_str())
}

fn escreve(buf: &mut Buffer, area: Rect, texto: &str, estilo: Style) {
    if !area.is_empty() {
        buf.set_stringn(area.x, area.y, texto, usize::from(area.width), estilo);
    }
}

fn escreve_a_direita(buf: &mut Buffer, area: Rect, texto: &str, estilo: Style) {
    let sobra = usize::from(area.width).saturating_sub(largura(texto)) as u16;
    let area = Rect {
        x: area.x + sobra,
        width: area.width - sobra,
        ..area
    };
    escreve(buf, area, texto, estilo);
}

const fn linha_de(area: Rect, i: u16) -> Rect {
    let height = if i < area.height { 1 } else { 0 };
    Rect {
        y: area.y + i,
        height,
        ..area
    }
}

fn matriz(linhas: &[Vec<f64>]) -> Vec<String> {
    let textos: Vec<Vec<String>> = linhas
        .iter()
        .map(|l| l.iter().map(|v| numero(*v, ALGARISMOS_MATRIZ)).collect())
        .collect();
    let maior = textos.iter().flatten().map(|t| largura(t)).max();
    let maior = maior.unwrap_or(0);
    textos
        .iter()
        .map(|l| {
            let celulas: Vec<String> = l.iter().map(|t| format!("{t:>maior$}")).collect();
            format!("│ {} │", celulas.join("  "))
        })
        .collect()
}

impl Terminal {
    pub fn desenha(&mut self, quadro: &mut Frame) {
        let c = cores(self.todas_as_cores, self.estado.escuro.unwrap_or(true));
        let area = quadro.area();
        self.alvos.clear();
        let base = Style::new().fg(c.texto).bg(c.fundo);
        quadro.buffer_mut().set_style(area, base);
        if area.width < LARGURA_MINIMA || area.height < ALTURA_MINIMA {
            let aviso = frase(
                format!(
                    "Aumente o terminal para pelo menos {LARGURA_MINIMA} colunas por {ALTURA_MINIMA} linhas."
                ),
                format!(
                    "Enlarge the terminal to at least {LARGURA_MINIMA} columns by {ALTURA_MINIMA} rows."
                ),
            );
            for (i, l) in quebra(&aviso, area.width.into()).iter().enumerate() {
                escreve(quadro.buffer_mut(), linha_de(area, i as u16), l, base);
            }
            return;
        }
        let buf = quadro.buffer_mut();
        self.rodape(buf, c, linha_de(area, area.height - 1));
        let corpo = Rect {
            y: area.y + 1,
            height: area.height - 2,
            ..area
        };
        self.logo = None;
        let cursor = self.corpo(buf, c, corpo);
        self.titulo(buf, c, linha_de(area, 0));
        if let Foco::Menu(i) = self.foco {
            self.menu(buf, c, corpo, i);
            // A imagem ficaria por cima do menu.
            self.logo = None;
        } else if self.foco == Foco::Campos
            && let Some(cursor) = cursor
        {
            quadro.set_cursor_position(cursor);
        }
    }

    /// Divide o meio da tela. Devolve onde fica o cursor do campo ativo.
    fn corpo(&mut self, buf: &mut Buffer, c: &Cores, corpo: Rect) -> Option<Position> {
        let ao_lado = corpo.width >= LARGURA_COM_PAINEL;
        let coluna = if ao_lado {
            (corpo.width * 9 / 20).clamp(COLUNA_MINIMA, COLUNA_MAXIMA)
        } else {
            corpo.width
        };
        let dentro = Rect {
            x: corpo.x + MARGEM,
            width: coluna - 2 * MARGEM,
            ..corpo
        };
        let campos = self.filas_de_campos(dentro.width) as u16 * ALTURA_CAMPO;
        let grade = self.grade(dentro.width.into());
        self.colunas = grade.0;
        let linhas_funcoes = self.funcoes().len().div_ceil(grade.0) as u16;
        // Um respiro acima e um abaixo das funções.
        let sobra = corpo.height.saturating_sub(campos + 2);
        let funcoes = linhas_funcoes.min(sobra.saturating_sub(VISOR_MINIMO));
        let sobra = sobra - funcoes;
        // Teclas espaçadas, juntas ou, sem altura nem para isso, nenhuma: quem
        // está num terminal tão baixo digita. O 1 é o respiro depois delas.
        let passo = [2, 1]
            .into_iter()
            .find(|p| LINHAS_TECLADO * p + 1 + VISOR_MINIMO <= sobra);
        let teclado = passo.map_or(0, |p| LINHAS_TECLADO * p + 1);
        let sobra = sobra - teclado;
        let embaixo = !ao_lado && sobra >= VISOR_MINIMO + PAINEL_MINIMO;
        self.painel_cabe = ao_lado || embaixo;
        if self.painel_cabe {
            self.painel_cheio = false;
        }
        if self.painel_cheio {
            self.painel(buf, c, dentro);
            return None;
        }
        let visor = if embaixo {
            (sobra - PAINEL_MINIMO).min(VISOR_MAXIMO)
        } else {
            sobra.min(VISOR_MAXIMO)
        };
        let faixa = |y: u16, height: u16| Rect {
            y: corpo.y + y,
            height,
            ..dentro
        };
        self.visor(buf, c, faixa(0, visor));
        let cursor = self.campos(buf, c, faixa(visor, campos));
        let y = visor + campos + 1;
        self.teclas(buf, c, faixa(y, funcoes), grade);
        let y = y + funcoes + 1;
        if let Some(passo) = passo {
            self.teclado(buf, c, faixa(y, teclado - 1), passo);
        }
        if ao_lado {
            let x = corpo.x + coluna;
            for y in corpo.y..corpo.bottom() {
                buf.set_string(x, y, "│", Style::new().fg(c.linha));
            }
            let painel = Rect {
                x: x + 1 + MARGEM,
                width: corpo.width - coluna - 1 - 2 * MARGEM,
                ..corpo
            };
            self.painel(buf, c, painel);
        } else if embaixo {
            let y = y + teclado;
            self.painel(buf, c, faixa(y, corpo.height - y));
        }
        cursor
    }

    fn titulo(&mut self, buf: &mut Buffer, c: &Cores, area: Rect) {
        let area = Rect {
            x: area.x + MARGEM,
            width: area.width - 2 * MARGEM,
            ..area
        };
        let titulo = format!("{} ▾", self.estado.modo().titulo());
        let onde = Rect {
            width: (largura(&titulo) as u16).min(area.width),
            ..area
        };
        escreve(buf, onde, &titulo, Style::new().fg(c.texto).bold());
        self.alvos.push((onde, Alvo::Menu));
        let secundario = Style::new().fg(c.secundario);
        let mut livre = usize::from(area.width - onde.width);
        if self.logo.is_none() && livre > largura(MARCA) {
            escreve_a_direita(buf, area, MARCA, secundario);
            livre -= largura(MARCA);
        }
        if let Some(valor) = self.estado.memoria() {
            let memoria = format!("M {}", numero(valor, 10));
            if largura(&memoria) + 4 <= livre {
                let onde = Rect {
                    x: onde.right() + 2,
                    width: largura(&memoria) as u16,
                    ..area
                };
                escreve(buf, onde, &memoria, Style::new().fg(c.destaque));
            }
        }
    }

    fn rodape(&self, buf: &mut Buffer, c: &Cores, area: Rect) {
        // Só as teclas do modo que fazem alguma coisa agora.
        let teclas = ["F9", "F10"].into_iter().zip(self.estado.modo().extras());
        let extras: Vec<_> = teclas
            .enumerate()
            .filter(|(i, _)| self.estado.disponivel(Comando::Extra(*i)))
            .map(|(_, (tecla, t))| (tecla, t.rotulo))
            .collect();
        let tabela = self.estado.tem_tabela();
        let guarda = [
            (
                "Enter",
                if tabela {
                    frase("inclui", "add")
                } else {
                    frase("guarda", "save")
                },
            ),
            ("↓", frase("funções", "functions")),
        ];
        let modos = [
            ("F2", frase("modos", "modes")),
            ("F4", ""),
            ("F8", frase("copia", "copy")),
        ];
        let sai = ("Ctrl+Q", frase("sai", "quit"));
        // O que não cabe some a partir do fim. Em 80 colunas as teclas próprias do
        // modo fazem mais falta que Enter e ↓, que valem em todos.
        let mut campos = Vec::new();
        if self.estado.modo().extras().is_empty() {
            campos.extend(guarda);
            if tabela && self.estado.disponivel(self.estado.tira_a_ultima()) {
                campos.push(("F9", frase("tira", "remove")));
            }
            campos.extend(modos);
            campos.push(sai);
        } else {
            campos.extend(modos);
            campos.extend(extras);
            campos.push(sai);
            campos.extend(guarda);
        }
        campos.extend([
            ("F3", frase("tema", "theme")),
            ("F6", "MS"),
            ("F7", "MR"),
            ("F5", "±"),
            ("Tab", frase("campo", "field")),
            ("Del", frase("limpa", "clear")),
        ]);
        let dicas: &[(&str, &str)] = match self.foco {
            Foco::Campos => &campos,
            Foco::Funcoes(_) => &[
                ("Enter", frase("usa", "use")),
                ("← ↑ ↓ →", frase("anda", "move")),
                ("Esc", frase("volta", "back")),
            ],
            Foco::Historico(_) => &[
                ("Enter", frase("volta à conta", "restore")),
                ("Esc", frase("sai", "quit")),
                ("Del", frase("apaga tudo", "clear all")),
            ],
            Foco::Valores(_) => &[
                ("Enter", frase("corrige", "correct")),
                ("Del", frase("tira", "remove")),
                ("Esc", frase("sai", "quit")),
            ],
            Foco::Menu(_) => &[
                ("Enter", frase("abre", "open")),
                ("↑ ↓", frase("anda", "move")),
                ("Esc", frase("volta", "back")),
            ],
        };
        let f4 = match self.proxima_aba() {
            _ if !self.painel_cabe && !self.painel_cheio => frase("painel", "panel"),
            _ if self.painel_cheio && self.estado.aba() == self.estado.ultima_aba() => {
                frase("calculadora", "calculator")
            }
            Aba::Grafico => frase("gráfico", "graph"),
            Aba::Passos => frase("passos", "steps"),
            Aba::Historico => frase("histórico", "history"),
            Aba::Valores => frase("valores", "values"),
        };
        if let Some(aviso) = self.estado.aviso_de_copia() {
            let onde = Rect {
                x: area.x + MARGEM,
                width: area.width - 2 * MARGEM,
                ..area
            };
            return escreve(buf, onde, aviso, Style::new().fg(c.destaque));
        }
        let mut x = area.x + MARGEM;
        for (tecla, faz) in dicas {
            let faz = if *tecla == "F4" { &f4 } else { faz };
            let ocupa = (largura(tecla) + 1 + largura(faz)) as u16;
            if x + ocupa + MARGEM > area.right() {
                break;
            }
            buf.set_string(x, area.y, tecla, Style::new().fg(c.texto));
            let depois = x + largura(tecla) as u16 + 1;
            buf.set_string(depois, area.y, faz, Style::new().fg(c.secundario));
            x += ocupa + 3;
        }
    }

    fn visor(&mut self, buf: &mut Buffer, c: &Cores, area: Rect) {
        let maximo = usize::from(area.width);
        let altura = usize::from(area.height);
        let (linha, cor, resultado) = match self.estado.resultado() {
            Ok(saida) => {
                let resultado = match &saida.resultado {
                    Resultado::Matriz(linhas) => {
                        let mut linhas = matriz(linhas);
                        linhas.truncate(altura.saturating_sub(1));
                        linhas
                    }
                    outro => {
                        let linhas = altura.saturating_sub(1).clamp(1, LINHAS_RESULTADO);
                        corta(&em_texto(outro), maximo, linhas)
                    }
                };
                (saida.linha.as_str(), c.secundario, resultado)
            }
            Err(e) => (e.0.as_str(), c.erro, vec!["—".to_owned()]),
        };
        let pequena = corta(linha, maximo, altura.saturating_sub(resultado.len()).max(1));
        let topo = altura.saturating_sub(pequena.len() + resultado.len()) / 2;
        let estilos = pequena.iter().map(|l| (l, Style::new().fg(cor))).chain(
            resultado
                .iter()
                .map(|l| (l, Style::new().fg(c.texto).bold())),
        );
        for (i, (texto, estilo)) in estilos.enumerate() {
            escreve_a_direita(buf, linha_de(area, (topo + i) as u16), texto, estilo);
        }
        // Só entra se nenhuma linha da conta chegar até ela.
        let nas_linhas_da_logo = LINHAS_LOGO.saturating_sub(topo);
        let conta = pequena.iter().chain(&resultado).take(nas_linhas_da_logo);
        let maior = conta.map(|l| largura(l)).max().unwrap_or(0);
        let cabe = altura >= LINHAS_LOGO && maior + LARGURA_LOGO + 2 <= maximo;
        self.logo = (self.imagens && cabe).then_some(Rect {
            width: LARGURA_LOGO as u16,
            height: LINHAS_LOGO as u16,
            ..area
        });
    }

    /// Filas em que os campos se dividem por igual. Ganham uma segunda quando um
    /// rótulo seria cortado: “média 1” e “média 2” virariam os dois “média”.
    fn filas_de_campos(&self, livre: u16) -> usize {
        let campos = self.estado.campos();
        let filas = campos.len().div_ceil(CAMPOS_POR_LINHA);
        let maior = campos.iter().map(|c| largura(&c.rotulo)).max().unwrap_or(0);
        let na_fila = campos.len().div_ceil(filas.max(1)).max(1);
        let cabe = usize::from(livre + MARGEM) / na_fila >= maior + usize::from(MARGEM);
        if filas == 1 && na_fila > 2 && !cabe {
            2
        } else {
            filas
        }
    }

    fn campos(&mut self, buf: &mut Buffer, c: &Cores, area: Rect) -> Option<Position> {
        let mut cursor = None;
        let n = self.estado.campos().len();
        let na_fila = n.div_ceil(self.filas_de_campos(area.width).max(1)).max(1);
        let ocupa = (area.width + MARGEM) / na_fila as u16;
        for i in 0..n {
            let fila = i / na_fila;
            let coluna = (i % na_fila) as u16;
            let celula = Rect {
                x: area.x + coluna * ocupa,
                y: area.y + fila as u16 * ALTURA_CAMPO,
                width: ocupa - MARGEM,
                height: ALTURA_CAMPO,
            };
            let ativo = i == self.estado.ativo();
            let rotulo = &self.estado.campos()[i].rotulo;
            escreve(
                buf,
                linha_de(celula, 0),
                rotulo,
                Style::new().fg(c.secundario),
            );
            // Uma coluna fica para o cursor.
            let valor = fim(self.estado.valor(i), usize::from(celula.width) - 1);
            escreve(buf, linha_de(celula, 1), &valor, Style::new().fg(c.texto));
            let (traco, cor) = if ativo {
                ("━", c.destaque)
            } else {
                ("─", c.linha)
            };
            let traco = traco.repeat(celula.width.into());
            escreve(buf, linha_de(celula, 2), &traco, Style::new().fg(cor));
            if ativo {
                cursor = Some(Position::new(
                    celula.x + largura(&valor) as u16,
                    celula.y + 1,
                ));
            }
            self.alvos.push((celula, Alvo::Comando(Comando::Campo(i))));
        }
        cursor
    }

    /// Funções por linha e a largura de cada uma.
    fn grade(&self, livre: usize) -> (usize, usize) {
        let teclas = self.estado.modo().teclas();
        let funcoes = self.funcoes();
        let maior = funcoes.iter().map(|i| largura(teclas[*i].rotulo)).max();
        // Um espaço de cada lado, para o fundo da escolhida, e um entre elas.
        let ocupa = (maior.unwrap_or(0) + 3).max(LARGURA_CAMPO.min(livre / FUNCOES_POR_LINHA));
        (
            (livre / ocupa).clamp(1, FUNCOES_POR_LINHA),
            ocupa.min(livre),
        )
    }

    fn teclas(
        &mut self,
        buf: &mut Buffer,
        c: &Cores,
        area: Rect,
        (colunas, ocupa): (usize, usize),
    ) {
        let teclas = self.estado.modo().teclas();
        let funcoes = self.funcoes();
        let no_cursor = match self.foco {
            Foco::Funcoes(i) => Some(i),
            _ => None,
        };
        // Se nem todas cabem, a do cursor aparece; sem cursor, todas as acesas
        // ou, quando ficam longe demais, a conta escolhida.
        let altura = usize::from(area.height);
        let acesa = |i: &usize| self.estado.acesa(&teclas[funcoes[*i]]);
        let escolhida = self.escolhida().unwrap_or(0) / colunas;
        let ultima = (0..funcoes.len()).rfind(acesa).unwrap_or(0) / colunas;
        let linha = match no_cursor {
            Some(i) => i / colunas,
            None if ultima < escolhida + altura => ultima.max(escolhida),
            None => escolhida,
        };
        let primeira = (linha + 1).saturating_sub(altura);
        for (i, funcao) in funcoes.iter().enumerate() {
            let Some(fila) = (i / colunas).checked_sub(primeira) else {
                continue;
            };
            if fila >= usize::from(area.height) {
                break;
            }
            let texto = format!(" {} ", teclas[*funcao].rotulo);
            let onde = Rect {
                x: area.x + (i % colunas * ocupa) as u16,
                width: (largura(&texto).min(ocupa)) as u16,
                ..linha_de(area, fila as u16)
            };
            let comando = Comando::Funcao(*funcao);
            let estilo = if no_cursor == Some(i) {
                Style::new().fg(c.sobre_destaque).bg(c.destaque)
            } else if acesa(&i) {
                Style::new().fg(c.destaque).bold()
            } else if self.estado.disponivel(comando) {
                Style::new().fg(c.texto)
            } else {
                c.apagada
            };
            escreve(buf, onde, &texto, estilo);
            self.alvos.push((onde, Alvo::Comando(comando)));
        }
        // O nome por extenso faz as vezes da dica do mouse.
        if let Some(funcao) = no_cursor.and_then(|i| funcoes.get(i)) {
            let onde = Rect {
                y: area.bottom(),
                height: 1,
                ..area
            };
            let nome = format!(" {}", teclas[*funcao].nome);
            escreve(buf, onde, &nome, Style::new().fg(c.secundario));
        }
    }

    fn teclado(&mut self, buf: &mut Buffer, c: &Cores, area: Rect, passo: u16) {
        let ocupa = area.width / COLUNAS_TECLADO;
        for (i, (rotulo, comando)) in TECLADO.into_iter().enumerate() {
            // A tecla decimal mostra e digita a marca do idioma.
            let marca = marca_decimal();
            let (rotulo, comando) = match comando {
                Comando::Digita(',') => (marca.to_string(), Comando::Digita(marca)),
                _ => (rotulo.to_owned(), comando),
            };
            let extra = match comando {
                Comando::GuardaMemoria => Some(0),
                Comando::UsaMemoria => Some(1),
                _ => None,
            };
            let extra = extra.and_then(|n| Some((n, self.estado.modo().extras().get(n)?)));
            let (rotulo, comando) = extra.map_or((rotulo, comando), |(n, tecla)| {
                (tecla.rotulo.to_owned(), Comando::Extra(n))
            });
            let acesa = extra.is_some_and(|(_, tecla)| self.estado.acesa(tecla));
            // Com tabela, `=` inclui, e tirar a última linha toma o lugar de MR.
            let (rotulo, comando) = match comando {
                Comando::UsaMemoria if self.estado.tem_tabela() => (
                    frase("Tirar", "Remove").to_owned(),
                    self.estado.tira_a_ultima(),
                ),
                Comando::Iguala if self.estado.tem_tabela() => {
                    (frase("Incluir", "Add").to_owned(), comando)
                }
                _ => (rotulo, comando),
            };
            let i = i as u16;
            let igual = comando == Comando::Iguala;
            // A tecla inteira responde ao clique, e não só o caractere.
            let onde = Rect {
                x: area.x + i % COLUNAS_TECLADO * ocupa,
                y: area.y + i / COLUNAS_TECLADO * passo,
                width: if igual { 2 * ocupa } else { ocupa },
                height: passo,
            };
            let ligado = self.estado.disponivel(comando);
            let estilo = match (comando, ligado) {
                (_, false) => c.apagada,
                (Comando::Iguala, _) => Style::new().fg(c.sobre_destaque).bg(c.destaque).bold(),
                _ if acesa => Style::new().fg(c.destaque).bold(),
                (Comando::Digita(_) | Comando::TrocaSinal, _) => Style::new().fg(c.texto).bold(),
                _ => Style::new().fg(c.secundario),
            };
            let largura = usize::from(onde.width);
            escreve(
                buf,
                linha_de(onde, 0),
                &format!("{rotulo:^largura$}"),
                estilo,
            );
            self.alvos.push((onde, Alvo::Comando(comando)));
        }
    }

    fn painel(&mut self, buf: &mut Buffer, c: &Cores, area: Rect) {
        let mut x = area.x;
        let mut abas = vec![
            (Aba::Grafico, frase("Gráfico", "Graph")),
            (Aba::Passos, frase("Passo a passo", "Step by step")),
            if self.estado.tem_tabela() {
                (Aba::Valores, frase("Valores", "Values"))
            } else {
                (Aba::Historico, frase("Histórico", "History"))
            },
        ];
        abas.retain(|(aba, _)| *aba != Aba::Grafico || self.estado.com_grafico());
        let nomes: usize = abas.iter().map(|(_, nome)| largura(nome)).sum();
        if nomes + (abas.len() - 1) * VAO_ABAS > area.width.into() {
            for (aba, nome) in &mut abas {
                if *aba == Aba::Passos {
                    *nome = frase("Passos", "Steps");
                }
            }
        }
        for (aba, nome) in abas {
            let onde = Rect {
                x,
                width: (largura(nome) as u16).min(area.right().saturating_sub(x)),
                ..linha_de(area, 0)
            };
            let estilo = if self.estado.aba() == aba {
                Style::new().fg(c.destaque).bold()
            } else {
                Style::new().fg(c.secundario)
            };
            escreve(buf, onde, nome, estilo);
            self.alvos
                .push((onde, Alvo::Comando(Comando::MostraAba(aba))));
            x += (largura(nome) + VAO_ABAS) as u16;
        }
        let dentro = Rect {
            y: area.y + 2,
            height: area.height.saturating_sub(2),
            ..area
        };
        let altura = usize::from(dentro.height);
        let maximo = usize::from(dentro.width);
        let linhas = match (self.estado.aba(), self.estado.resultado()) {
            (Aba::Historico, _) => self.historico(c, maximo),
            (Aba::Valores, _) => self.valores(c, maximo),
            (_, Err(e)) => {
                let linhas = quebra(&e.0, maximo).into_iter();
                let trecho = |l| Trecho {
                    partes: vec![(l, Style::new().fg(c.erro))],
                    a_direita: false,
                    alvo: None,
                };
                linhas.map(trecho).collect()
            }
            (Aba::Grafico, Ok(saida)) => Self::grafico(c, saida, maximo, altura),
            (Aba::Passos, Ok(saida)) => Self::passos(c, saida, maximo),
        };
        if let Foco::Historico(i) = self.foco {
            let (de, ate) = (i * LINHAS_HISTORICO, (i + 1) * LINHAS_HISTORICO - 1);
            self.rolagem = self.rolagem.min(de).max(ate.saturating_sub(altura));
        }
        if let Foco::Valores(i) = self.foco {
            // As linhas da tabela vêm antes da última, que é a de limpar.
            let n = self.estado.tabela().len();
            let onde = (linhas.len() + i).saturating_sub(n + 2);
            self.rolagem = self
                .rolagem
                .min(onde)
                .max((onde + 1).saturating_sub(altura));
        }
        self.rolagem = self.rolagem.min(linhas.len().saturating_sub(altura));
        let resto = linhas.len() - self.rolagem;
        for (i, l) in linhas.iter().skip(self.rolagem).take(altura).enumerate() {
            let onde = linha_de(dentro, i as u16);
            let ocupa: usize = l.partes.iter().map(|(t, _)| largura(t)).sum();
            let sobra = usize::from(onde.width).saturating_sub(ocupa);
            let mut x = if l.a_direita { sobra as u16 } else { 0 };
            for (texto, estilo) in &l.partes {
                let x_da_parte = x.min(onde.width);
                let parte = Rect {
                    x: onde.x + x_da_parte,
                    width: onde.width - x_da_parte,
                    ..onde
                };
                escreve(buf, parte, texto, *estilo);
                x = x_da_parte + largura(texto) as u16;
            }
            if let Some(comando) = l.alvo {
                self.alvos.push((onde, Alvo::Comando(comando)));
            }
        }
        // Diz que há mais, e com que tecla se chega lá.
        let acima = self.rolagem > 0;
        let aviso = match (acima, resto > altura) {
            (false, true) => "PgDn ↓",
            (true, false) => "PgUp ↑",
            (true, true) => "PgUp ↑  PgDn ↓",
            (false, false) => return,
        };
        if largura(aviso) + usize::from(x - area.x) <= usize::from(area.width) {
            let estilo = Style::new().fg(c.secundario);
            escreve_a_direita(buf, linha_de(area, 0), aviso, estilo);
        }
    }

    fn passos(c: &Cores, saida: &Saida, maximo: usize) -> Vec<Trecho> {
        let mut linhas = Vec::new();
        let mut poe = |texto: String, cor, a_direita| {
            linhas.push(Trecho {
                partes: vec![(texto, Style::new().fg(cor))],
                a_direita,
                alvo: None,
            });
        };
        for (i, passo) in saida.passos.iter().enumerate() {
            let marca = format!("{}. ", i + 1);
            let recuo = largura(&marca);
            let dentro = maximo.saturating_sub(recuo);
            for (j, l) in quebra(&passo.titulo, dentro).iter().enumerate() {
                let antes = if j == 0 {
                    marca.clone()
                } else {
                    " ".repeat(recuo)
                };
                poe(format!("{antes}{l}"), c.secundario, false);
            }
            for l in quebra(&passo.conta, dentro) {
                poe(format!("{}{l}", " ".repeat(recuo)), c.texto, false);
            }
            poe(String::new(), c.texto, false);
        }
        linhas.extend(Self::fatos(c, saida, maximo));
        linhas
    }

    fn grafico(c: &Cores, saida: &Saida, maximo: usize, altura: usize) -> Vec<Trecho> {
        // Metade do painel fica para o eixo e os fatos.
        let altura = (altura / 2).clamp(GRAFICO_MINIMO, GRAFICO_MAXIMO);
        let desenho = saida.grafico.as_ref();
        let mut linhas = Vec::new();
        if let Some(d) = desenho.and_then(|g| grafico::desenha(g, maximo, altura)) {
            let estilo = |cor| match cor {
                Cor::Fora => Style::new().fg(c.barra),
                Cor::Evento | Cor::Media | Cor::Reta => Style::new().fg(c.destaque),
                Cor::MediaNaColuna => Style::new().fg(c.destaque).bg(c.barra),
                Cor::Ponto => Style::new().fg(c.texto),
            };
            let colunas = d.linhas.into_iter().map(|l| {
                let partes = l.into_iter().map(|(texto, cor)| (texto, estilo(cor)));
                partes.collect()
            });
            let secundario = Style::new().fg(c.secundario);
            let embaixo = [d.eixo, d.numeros, String::new()].map(|t| vec![(t, secundario)]);
            linhas.extend(colunas.chain(embaixo).map(|partes| Trecho {
                partes,
                a_direita: false,
                alvo: None,
            }));
        }
        linhas.extend(Self::fatos(c, saida, maximo));
        linhas
    }

    fn fatos(c: &Cores, saida: &Saida, maximo: usize) -> Vec<Trecho> {
        let mut linhas = Vec::new();
        let mut poe = |texto: String, cor, a_direita| {
            linhas.push(Trecho {
                partes: vec![(texto, Style::new().fg(cor))],
                a_direita,
                alvo: None,
            });
        };
        for (nome, valor) in &saida.fatos {
            let vao = maximo.saturating_sub(largura(nome) + largura(valor));
            if vao >= 2 {
                poe(format!("{nome}{}{valor}", " ".repeat(vao)), c.texto, false);
            } else {
                for l in quebra(nome, maximo) {
                    poe(l, c.secundario, false);
                }
                for l in quebra(valor, maximo) {
                    poe(l, c.texto, true);
                }
            }
        }
        linhas
    }

    fn historico(&self, c: &Cores, maximo: usize) -> Vec<Trecho> {
        let simples = |texto: String, cor, alvo| Trecho {
            partes: vec![(texto, Style::new().fg(cor))],
            a_direita: false,
            alvo,
        };
        if self.estado.historico().is_empty() {
            let aviso = frase(
                "Aperte Enter para guardar um cálculo aqui.",
                "Press Enter to save a calculation here.",
            );
            return quebra(aviso, maximo)
                .into_iter()
                .map(|l| simples(l, c.secundario, None))
                .collect();
        }
        let mut linhas = Vec::new();
        for (i, h) in self.estado.historico().iter().enumerate() {
            let alvo = Some(Comando::Restaura(i));
            let escolhida = self.foco == Foco::Historico(i);
            let partes = [(&h.linha, c.secundario), (&h.resultado, c.texto)];
            for (texto, cor) in partes {
                let texto = corta(texto, maximo.saturating_sub(2), 1).concat();
                let vao = maximo.saturating_sub(largura(&texto) + 2);
                let marca = if escolhida { "┃ " } else { "  " };
                let cor = if escolhida { c.destaque } else { cor };
                let texto = format!("{marca}{}{texto}", " ".repeat(vao));
                linhas.push(simples(texto, cor, alvo));
            }
            linhas.push(simples(String::new(), c.texto, None));
        }
        linhas.push(Trecho {
            a_direita: true,
            ..simples(
                frase("Limpar histórico", "Clear history").to_owned(),
                c.secundario,
                Some(Comando::LimpaHistorico),
            )
        });
        linhas
    }

    /// A tabela, com uma coluna por campo. Apertar uma linha a devolve aos campos.
    fn valores(&self, c: &Cores, maximo: usize) -> Vec<Trecho> {
        let simples = |texto: String, cor, alvo| Trecho {
            partes: vec![(texto, Style::new().fg(cor))],
            a_direita: false,
            alvo,
        };
        let tabela = self.estado.tabela();
        let aviso = if self.estado.com_exemplo() {
            frase(
                "Exemplo. A primeira linha incluída ou uma lista colada toma o lugar dele.",
                "Example. The first row you add, or a list you paste, replaces it.",
            )
        } else if tabela.is_empty() {
            frase(
                "Preencha os campos e aperte Enter, ou cole uma lista.",
                "Fill in the fields and press Enter, or paste a list.",
            )
        } else {
            frase(
                "Clique numa linha para corrigir. Uma lista colada entra no fim.",
                "Click a row to correct it. A pasted list goes at the end.",
            )
        };
        let mut linhas: Vec<Trecho> = quebra(aviso, maximo)
            .into_iter()
            .map(|l| simples(l, c.secundario, None))
            .collect();
        linhas.push(simples(String::new(), c.texto, None));
        if tabela.is_empty() {
            return linhas;
        }
        let campos = &self.estado.campos()[..self.estado.colunas()];
        let rotulos: Vec<&str> = campos.iter().map(|c| &*c.rotulo).collect();
        let coluna = maximo.saturating_sub(2) / rotulos.len().max(1);
        let livre = coluna.saturating_sub(1);
        let monta = |celulas: &[&str], ajusta: &dyn Fn(&str) -> String| -> String {
            let celula = |t: &&str| format!("{:>coluna$}", ajusta(t));
            celulas.iter().map(celula).collect()
        };
        let nome = |t: &str| corta(t, livre, 1).concat();
        let valor = |t: &str| valor_que_cabe(t, |t| largura(t) <= livre);
        linhas.push(simples(
            format!("  {}", monta(&rotulos, &nome)),
            c.secundario,
            None,
        ));
        for (i, celulas) in tabela.iter().enumerate() {
            let escolhida = self.foco == Foco::Valores(i);
            let marca = if escolhida { "┃ " } else { "  " };
            let cor = if escolhida { c.destaque } else { c.texto };
            let texto = format!("{marca}{}", monta(celulas, &valor));
            linhas.push(simples(texto, cor, Some(Comando::Edita(i))));
        }
        linhas.push(simples(String::new(), c.texto, None));
        linhas.push(Trecho {
            a_direita: true,
            ..simples(
                frase("Limpar tabela", "Clear table").to_owned(),
                c.secundario,
                Some(Comando::LimpaTabela),
            )
        });
        linhas
    }

    fn menu(&mut self, buf: &mut Buffer, c: &Cores, corpo: Rect, escolhido: usize) {
        // Com o menu aberto só ele responde ao clique, além do título.
        self.alvos.retain(|(_, a)| *a == Alvo::Menu);
        let modos = self.estado.modos();
        let maior = modos
            .iter()
            .map(|m| largura(m.resumo()).max(largura(m.titulo())))
            .max()
            .unwrap_or(0);
        // Título, resumo e respiro; sem altura para isso, só os títulos.
        let por_item = if modos.len() * 3 < usize::from(corpo.height) {
            3
        } else {
            1
        };
        let caixa = Rect {
            width: ((maior + 5) as u16).min(corpo.width),
            height: ((modos.len() * por_item + 1) as u16).min(corpo.height),
            ..corpo
        };
        Clear.render(caixa, buf);
        buf.set_style(caixa, Style::new().fg(c.texto).bg(c.fundo));
        for y in caixa.y..caixa.bottom() {
            buf.set_string(caixa.right() - 1, y, "│", Style::new().fg(c.linha));
        }
        for (i, modo) in modos.iter().enumerate() {
            let y = (1 + i * por_item) as u16;
            let faixa = Rect {
                x: caixa.x + MARGEM,
                width: caixa.width - 2 * MARGEM,
                ..caixa
            };
            let marca = Rect {
                width: MARGEM,
                ..linha_de(caixa, y)
            };
            let aceso = i == escolhido;
            let cor = if aceso { c.destaque } else { c.texto };
            if aceso {
                escreve(buf, marca, "┃", Style::new().fg(c.destaque));
            }
            escreve(
                buf,
                linha_de(faixa, y),
                modo.titulo(),
                Style::new().fg(cor).bold(),
            );
            if por_item > 1 {
                let estilo = Style::new().fg(c.secundario);
                escreve(buf, linha_de(faixa, y + 1), modo.resumo(), estilo);
            }
            let clicavel = Rect {
                height: (por_item as u16).min(2),
                ..linha_de(caixa, y)
            };
            self.alvos
                .push((clicavel, Alvo::Comando(Comando::EscolheModo(i))));
        }
    }
}
