//! O programa inteiro num terminal falso, com teclado e mouse simulados.

use comum::estado::{Aba, Comando, Estado, em_texto};
use comum::idioma::{self, Idioma};
use nucleo::modo::{
    Acao, Campo, Entrada, Erro, Grafico, Modo, Resultado, Saida, Tecla, TipoCampo, modos,
};
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::tela::{largura, quebra};
use crate::{Alvo, Foco, Terminal};

struct Tela {
    c: Terminal,
    t: ratatui::Terminal<TestBackend>,
}

impl Tela {
    fn nova(colunas: u16, linhas: u16) -> Self {
        let mut tela = Self::com(modos(), colunas, linhas);
        let modos = tela.c.estado.modos();
        let cont = modos.iter().position(|m| m.id() == "cont").unwrap();
        tela.c.executa(Comando::EscolheModo(cont));
        tela.desenha();
        tela
    }

    fn com(modos: Vec<Box<dyn Modo>>, colunas: u16, linhas: u16) -> Self {
        let c = Terminal::novo(Estado::novo(modos).unwrap(), true);
        let t = ratatui::Terminal::new(TestBackend::new(colunas, linhas)).unwrap();
        let mut tela = Self { c, t };
        tela.desenha();
        tela
    }

    fn desenha(&mut self) {
        self.t.draw(|q| self.c.desenha(q)).unwrap();
    }

    fn evento(&mut self, e: &Event) {
        self.c.evento(e);
        self.desenha();
    }

    fn tecla_com(&mut self, code: KeyCode, m: KeyModifiers) {
        self.evento(&Event::Key(KeyEvent::new(code, m)));
    }

    fn tecla(&mut self, code: KeyCode) {
        self.tecla_com(code, KeyModifiers::NONE);
    }

    fn digita(&mut self, texto: &str) {
        for c in texto.chars() {
            self.tecla(KeyCode::Char(c));
        }
    }

    fn linhas(&self) -> Vec<String> {
        let buf = self.t.backend().buffer();
        buf.content
            .chunks(buf.area.width.into())
            .map(|l| l.iter().map(ratatui::buffer::Cell::symbol).collect())
            .collect()
    }

    fn mostra(&self, texto: &str) -> bool {
        self.linhas().iter().any(|l| l.contains(texto))
    }

    fn exige(&self, texto: &str) {
        assert!(
            self.mostra(texto),
            "falta {texto:?}\n{}",
            self.linhas().join("\n")
        );
    }

    fn clica(&mut self, texto: &str) {
        let linhas = self.linhas();
        let achado = linhas.iter().enumerate().find_map(|(y, l)| {
            let antes = &l[..l.find(texto)?];
            Some((largura(antes) as u16, y as u16))
        });
        let (column, row) = achado.unwrap_or_else(|| panic!("{texto:?} não está na tela"));
        self.evento(&Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }));
    }

    fn modo(&mut self, id: &str) {
        let i = self.c.estado.modos().iter().position(|m| m.id() == id);
        self.tecla(KeyCode::F(2));
        for _ in 0..9 {
            self.tecla(KeyCode::Up);
        }
        for _ in 0..i.unwrap() {
            self.tecla(KeyCode::Down);
        }
        self.tecla(KeyCode::Enter);
        assert_eq!(self.c.estado.modo().id(), id);
    }

    fn resultado(&self) -> String {
        em_texto(&self.c.estado.resultado().as_ref().unwrap().resultado)
    }
}

/// Vai à função pelas setas, como a pessoa faria.
fn escolhe(t: &mut Tela, id: &str) {
    let teclas = t.c.estado.modo().teclas();
    let funcoes = t.c.funcoes();
    let alvo = funcoes.iter().position(|i| teclas[*i].id == id).unwrap();
    t.tecla(KeyCode::Down);
    for _ in 0..funcoes.len() {
        t.tecla(KeyCode::Left);
    }
    for _ in 0..alvo {
        t.tecla(KeyCode::Right);
    }
    assert_eq!(t.c.foco, Foco::Funcoes(alvo));
    t.tecla(KeyCode::Enter);
    assert_eq!(t.c.foco, Foco::Campos);
}

fn id_com_rotulo(t: &Tela, rotulo: &str) -> &'static str {
    let teclas = t.c.estado.modo().teclas();
    teclas.iter().find(|x| x.rotulo == rotulo).unwrap().id
}

#[test]
fn combinacao_so_com_o_teclado() {
    let mut t = Tela::nova(100, 30);
    let id = id_com_rotulo(&t, "C(n;k)");
    escolhe(&mut t, id);
    t.digita("60");
    t.tecla(KeyCode::Tab);
    t.digita("6");
    t.exige("50.063.860");
    t.exige("Passo a passo");
    t.tecla(KeyCode::Enter);
    assert_eq!(t.c.estado.aba(), Aba::Historico);
    assert_eq!(t.c.estado.historico().len(), 1);
}

#[test]
fn combinacao_so_com_o_mouse_e_volta_pelo_historico() {
    let mut t = Tela::nova(100, 30);
    t.clica("C(n;k)");
    t.clica("n  ");
    t.digita("60");
    t.clica("k  ");
    t.digita("6");
    assert_eq!(t.resultado(), "50.063.860");
    t.tecla(KeyCode::Enter);
    t.digita("7");
    assert_ne!(t.resultado(), "50.063.860");
    t.clica("50.063.860");
    assert_eq!(t.resultado(), "50.063.860");
    // E pelo teclado.
    t.digita("7");
    t.tecla(KeyCode::F(4));
    assert_eq!(t.c.foco, Foco::Historico(0));
    t.tecla(KeyCode::Enter);
    assert_eq!(t.resultado(), "50.063.860");
    t.tecla(KeyCode::F(4));
    t.tecla(KeyCode::Delete);
    assert!(t.c.estado.historico().is_empty());
}

/// C(60;6) inteiro no teclado da tela, em terminal largo, estreito e baixo.
#[test]
fn combinacao_so_com_o_teclado_da_tela() {
    for (colunas, linhas) in [(100, 30), (80, 24), (40, 40), (38, 20)] {
        let mut t = Tela::nova(colunas, linhas);
        t.clica("C(n;k)");
        for comando in [
            Comando::Digita('6'),
            Comando::Digita('0'),
            Comando::ProximoCampo,
            Comando::Digita('9'),
            Comando::Apaga,
            Comando::Digita('6'),
            Comando::Iguala,
        ] {
            let alvos = &t.c.alvos;
            let achado = alvos.iter().find(|(_, a)| *a == Alvo::Comando(comando));
            let (onde, _) = achado.unwrap_or_else(|| panic!("{comando:?} em {colunas}×{linhas}"));
            // O canto de baixo da tecla também vale.
            let (column, row) = (onde.right() - 1, onde.bottom() - 1);
            t.evento(&Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column,
                row,
                modifiers: KeyModifiers::NONE,
            }));
        }
        assert_eq!(t.resultado(), "50.063.860");
        assert_eq!(t.c.estado.historico().len(), 1);
    }
}

#[test]
fn fatorial_de_mil_cabe_em_qualquer_terminal() {
    for (colunas, linhas) in [(100, 30), (80, 24), (40, 40), (34, 14), (220, 60)] {
        let mut t = Tela::nova(colunas, linhas);
        let id = id_com_rotulo(&t, "n!");
        escolhe(&mut t, id);
        t.digita("1000");
        t.exige("4,02387");
        for _ in 0..200 {
            t.tecla(KeyCode::PageDown);
        }
        t.tecla(KeyCode::PageUp);
    }
}

#[test]
fn expressao_com_funcoes_ans_e_memoria() {
    let mut t = Tela::nova(100, 30);
    t.modo("expr");
    t.tecla(KeyCode::Delete);
    t.digita("C(5;2)*C(4;1)/C(9;3)");
    t.exige("C(5;2)×C(4;1)÷C(9;3)");
    assert_eq!(t.resultado(), "0,4761904762");
    // O que se digita direto não ocupa lugar nas funções.
    assert!(
        !t.c.funcoes()
            .iter()
            .any(|i| t.c.estado.modo().teclas()[*i].id == "mais")
    );
    t.tecla(KeyCode::Delete);
    escolhe(&mut t, "phi");
    t.digita("0)");
    assert_eq!(t.resultado(), "0,5");
    t.tecla(KeyCode::Enter);
    t.tecla(KeyCode::F(6));
    t.exige("M 0,5");
    t.tecla(KeyCode::Delete);
    t.digita("Ans+");
    t.tecla(KeyCode::F(7));
    assert_eq!(t.resultado(), "1");
}

#[test]
fn erro_aparece_e_colar_funciona() {
    let mut t = Tela::nova(100, 30);
    t.modo("expr");
    t.tecla(KeyCode::Delete);
    t.evento(&Event::Paste("1/0\n".to_owned()));
    t.exige("dividir por zero");
    t.exige("—");
    t.tecla(KeyCode::Enter);
    assert!(t.c.estado.historico().is_empty());
}

#[test]
fn atalhos_de_sair_e_tema() {
    let mut t = Tela::nova(100, 30);
    let fundo = |t: &Tela| t.t.backend().buffer().content[0].bg;
    let antes = fundo(&t);
    t.tecla(KeyCode::F(3));
    assert_ne!(antes, fundo(&t));
    t.tecla_com(KeyCode::Char('x'), KeyModifiers::CONTROL);
    assert!(!t.c.sair);
    t.tecla_com(KeyCode::Char('q'), KeyModifiers::CONTROL);
    assert!(t.c.sair);
}

#[test]
fn terminal_pequeno_abre_o_painel_no_lugar() {
    let mut t = Tela::nova(40, 15);
    assert!(!t.c.painel_cabe && !t.mostra("Passo a passo"));
    t.tecla(KeyCode::F(4));
    t.exige("Passo a passo");
    t.tecla(KeyCode::Esc);
    assert!(!t.mostra("Passo a passo"));
    Tela::nova(20, 5).exige("Aumente o");
}

/// Nenhum tamanho e nenhuma sequência de teclas quebram o programa.
#[test]
fn qualquer_tamanho_e_qualquer_tecla() {
    let teclas = [
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Down,
        KeyCode::Left,
        KeyCode::Right,
        KeyCode::Enter,
        KeyCode::Esc,
        KeyCode::Tab,
        KeyCode::BackTab,
        KeyCode::Backspace,
        KeyCode::Delete,
        KeyCode::PageDown,
        KeyCode::PageUp,
        KeyCode::F(2),
        KeyCode::F(3),
        KeyCode::F(4),
        KeyCode::F(5),
        KeyCode::F(6),
        KeyCode::F(7),
        KeyCode::F(8),
        KeyCode::F(9),
        KeyCode::F(10),
        KeyCode::Char('7'),
        KeyCode::Char('0'),
        KeyCode::Char('('),
        KeyCode::Char(','),
        KeyCode::Char('é'),
        KeyCode::Char('='),
    ];
    let mut semente = 20_261_222_u64;
    let mut sorteia = |n: usize| {
        semente ^= semente << 13;
        semente ^= semente >> 7;
        semente ^= semente << 17;
        (semente % n as u64) as usize
    };
    for _ in 0..150 {
        let (colunas, linhas) = (1 + sorteia(130) as u16, 1 + sorteia(45) as u16);
        let mut t = Tela::com(modos(), colunas, linhas);
        for _ in 0..60 {
            t.tecla(teclas[sorteia(teclas.len())]);
            let (column, row) = (
                sorteia(colunas.into()) as u16,
                sorteia(linhas.into()) as u16,
            );
            if sorteia(4) == 0 {
                t.evento(&Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    column,
                    row,
                    modifiers: KeyModifiers::NONE,
                }));
            }
        }
    }
}

#[test]
fn quebra_nao_perde_nem_estoura() {
    let texto = "uma palavra 402.387.260.077.093.773.543.702.433.923 e fim";
    for maximo in 1..70 {
        let linhas = quebra(texto, maximo);
        assert!(
            linhas.iter().all(|l| largura(l) <= maximo),
            "{maximo}: {linhas:?}"
        );
        let junta = |s: &str| s.replace(' ', "");
        assert_eq!(junta(&linhas.concat()), junta(texto), "{maximo}");
    }
}

/// A logo tem lugar onde cabe e sai quando a conta precisa dele, o menu abre ou
/// o terminal não mostra imagem; aí, e só aí, o nome aparece no título.
#[test]
fn logo_no_visor_ou_nome_no_titulo() {
    let confere = |t: &Tela, com_logo: bool| {
        assert_eq!(t.c.logo.is_some(), com_logo, "{}", t.linhas().join("\n"));
        assert_ne!(t.mostra("MorrisonKühlsen"), com_logo);
        if let Some(r) = t.c.logo {
            for l in &t.linhas()[r.y.into()..r.bottom().into()] {
                let baixo: String = l.chars().skip(r.x.into()).take(r.width.into()).collect();
                assert_eq!(baixo.trim(), "", "a logo cobriria texto");
            }
        }
    };
    for (colunas, linhas) in [(110, 32), (80, 24), (40, 40)] {
        let mut t = Tela::nova(colunas, linhas);
        confere(&t, false);
        t.c.imagens = true;
        t.desenha();
        confere(&t, true);
        t.tecla(KeyCode::F(2));
        assert!(t.c.logo.is_none());
        t.tecla(KeyCode::Esc);
        t.modo("expr");
        confere(&t, t.c.logo.is_some());
        t.tecla(KeyCode::Delete);
        t.digita(&"12345678+".repeat(6));
        t.digita("1");
        confere(&t, t.c.logo.is_some());
    }
    let mut t = Tela::nova(34, 14);
    t.c.imagens = true;
    t.digita("20");
    confere(&t, false);
}

#[test]
fn versao_em_ingles() {
    idioma::usar(Idioma::Ingles);
    let mut t = Tela::nova(120, 32);
    for texto in [
        "Counting",
        "Step by step",
        "Exact result",
        "functions",
        "history",
    ] {
        t.exige(texto);
    }
    escolhe(&mut t, "comb");
    t.digita("60");
    t.tecla(KeyCode::Tab);
    t.digita("6");
    t.exige("50,063,860");
    t.exige("C(60, 6)");
    t.modo("expr");
    t.tecla(KeyCode::Delete);
    t.digita("C(5,2)*1.5");
    assert_eq!(t.resultado(), "15");
    t.tecla(KeyCode::Delete);
    t.clica("9 ");
    let decimal = Alvo::Comando(Comando::Digita('.'));
    assert!(t.c.alvos.iter().any(|(_, a)| *a == decimal));
    t.digita(".5");
    assert_eq!(t.resultado(), "9.5");
    t.tecla(KeyCode::F(4));
    t.exige("Press Enter to save");
}

#[test]
fn argumentos_da_linha_de_comando() {
    let le = |lista: &[&str]| crate::argumentos(lista.iter().map(|s| (*s).to_owned()));
    let idioma = |lista: &[&str]| le(lista).unwrap().idioma;
    assert_eq!(idioma(&["--lang", "pt"]), Idioma::Portugues);
    assert_eq!(idioma(&["--lang=en"]), Idioma::Ingles);
    assert!(!le(&["--version"]).unwrap_err().1);
    assert!(!le(&["--help"]).unwrap_err().1);
    for errado in [
        &["--lang"][..],
        &["--lang", "xx"],
        &["--lang=xx"],
        &["--step"],
    ] {
        assert!(le(errado).unwrap_err().1);
    }
    assert_eq!(le(&[]).unwrap().texto, None);
    for (lista, texto) in [
        (&["C(52,5)"][..], "C(52,5)"),
        (&["-1+2"], "-1+2"),
        (&["-ln(2)"], "-ln(2)"),
        (&["--5"], "--5"),
        (&["5", "-", "3"], "5 - 3"),
        (&["--", "--steps"], "--steps"),
        (&["1+1", "--lang", "pt"], "1+1"),
    ] {
        assert_eq!(le(lista).unwrap().texto.as_deref(), Some(texto));
    }
    let formato = le(&["--json", "--steps", "1"]).unwrap().formato;
    assert!(formato.json && formato.passos);
}

#[test]
fn f8_copia_o_resultado_e_depois_a_conta() {
    let mut t = Tela::nova(120, 32);
    escolhe(&mut t, "comb");
    t.digita("60");
    t.tecla(KeyCode::Tab);
    t.digita("6");
    t.exige("F8 copia");
    let copia = |t: &mut Tela| {
        t.tecla(KeyCode::F(8));
        t.c.copiar.take()
    };
    let resultado = t.resultado();
    let conta = format!("C(60; 6) = {resultado}");
    assert_eq!(copia(&mut t), Some(resultado.clone()));
    t.exige("Resultado copiado");
    assert_eq!(copia(&mut t), Some(conta));
    t.exige("Conta e resultado copiados");
    assert_eq!(copia(&mut t), Some(resultado));
    // Qualquer mudança tira o aviso e recomeça pelo resultado.
    t.digita("7");
    t.exige("F8 copia");
    assert_eq!(copia(&mut t), Some(t.resultado()));
    // O menos do visor não é o do teclado; no texto copiado, é.
    t.modo("expr");
    t.tecla(KeyCode::Delete);
    t.digita("1-3");
    assert_eq!(copia(&mut t).as_deref(), Some("-2"));
    assert_eq!(copia(&mut t).as_deref(), Some("1-3 = -2"));
    // Sem resultado, não há o que copiar.
    t.digita("+");
    assert_eq!(copia(&mut t), None);
    assert!(!t.mostra("copiado"));

    let mut saida = Vec::new();
    crate::copia(&mut saida, "foobar").unwrap();
    assert_eq!(saida, b"\x1b]52;c;Zm9vYmFy\x1b\\");
}

#[test]
fn nomes_digitados_viram_simbolos() {
    let mut t = Tela::nova(120, 32);
    t.modo("expr");
    t.tecla(KeyCode::Delete);
    t.digita("sqrt(4)+phi(0)+0*pi");
    t.exige("√(4)+Φ(0)+0×π");
    assert_eq!(t.resultado(), "2,5");
    t.tecla(KeyCode::Delete);
    t.digita("P(5;2)");
    assert_eq!(t.resultado(), "20");
}

// --- Gráfico, opções e extras ---

/// Modo com gráfico, opção e extras, um desenho por tecla.
struct Grafica;

const fn tecla(id: &'static str, acao: Acao) -> Tecla {
    Tecla {
        id,
        rotulo: id,
        nome: id,
        acao,
    }
}

/// Vinte teclas, como as de Probabilidade.
const FORMAS: [Tecla; 20] = [
    tecla("sino", Acao::Escolhe),
    tecla("barras", Acao::Escolhe),
    tecla("muitas", Acao::Escolhe),
    tecla("vazio", Acao::Escolhe),
    tecla("um", Acao::Escolhe),
    tecla("uma", Acao::Escolhe),
    tecla("zeros", Acao::Escolhe),
    tecla("enorme", Acao::Escolhe),
    tecla("nuvem", Acao::Escolhe),
    tecla("sem", Acao::Escolhe),
    tecla("d1", Acao::Escolhe),
    tecla("d2", Acao::Escolhe),
    tecla("d3", Acao::Escolhe),
    tecla("d4", Acao::Escolhe),
    tecla("d5", Acao::Escolhe),
    tecla("≤", Acao::Opcao),
    tecla("<", Acao::Opcao),
    tecla("≥", Acao::Opcao),
    tecla(">", Acao::Opcao),
    tecla("a…b", Acao::Opcao),
];
const EXTRAS: [Tecla; 2] = [tecla("1−P", Acao::Opcao), tecla("P→x", Acao::Opcao)];

/// Um morro qualquer: aqui só importa a forma.
fn morro(de: i32, ate: i32, passo: f64) -> Vec<(f64, f64)> {
    let ponto = |i: i32| {
        let x = f64::from(i) * passo;
        (x, 1.0 / (1.0 + x * x * x * x))
    };
    (de..=ate).map(ponto).collect()
}

fn forma(nome: &str) -> Option<Grafico> {
    let curva = |pontos, destaque| Some(Grafico::Curva { pontos, destaque });
    let barras = |barras, destaque| Some(Grafico::Barras { barras, destaque });
    match nome {
        "barras" => barras(morro(-6, 0, 1.0), morro(1, 6, 1.0)),
        "muitas" => barras(morro(-60, 0, 1.0), morro(1, 60, 1.0)),
        "vazio" => curva(vec![], vec![]),
        "um" => curva(vec![(3.0, 0.5)], vec![(3.0, 0.5)]),
        "uma" => barras(vec![], vec![(1_234_567.0, 1.0)]),
        "zeros" => curva(vec![(0.0, 0.0), (1.0, 0.0)], vec![(0.0, 0.0), (0.0, 0.0)]),
        "enorme" => curva(
            vec![(-1e308, f64::NAN), (-1e308, 0.0), (1e308, 1e300)],
            vec![(1e15, 1.0), (1e15 + 0.5, 1.0)],
        ),
        "nuvem" => Some(Grafico::Dispersao {
            pontos: vec![(1.0, -5.0), (2.0, 3.0)],
            reta: None,
        }),
        "sem" => None,
        _ => curva(morro(-80, 80, 0.05), morro(20, 80, 0.05)),
    }
}

impl Modo for Grafica {
    fn id(&self) -> &'static str {
        "grafica"
    }
    fn titulo(&self) -> &'static str {
        "Gráfica"
    }
    fn resumo(&self) -> &'static str {
        "Só para teste"
    }
    fn teclas(&self) -> &'static [Tecla] {
        &FORMAS
    }
    fn extras(&self) -> &'static [Tecla] {
        &EXTRAS
    }
    fn opcao_inicial(&self) -> &'static str {
        ">"
    }
    fn troca(&self, tecla: &str, opcao: &str) -> Option<&'static str> {
        match (tecla, opcao) {
            ("P→x", ">x") => Some(">"),
            ("P→x", _) => Some(">x"),
            ("1−P", "≤") => Some(">"),
            ("1−P", ">") => Some("≤"),
            ("1−P", _) => None,
            _ => FORMAS.iter().find(|t| t.id == tecla).map(|t| t.id),
        }
    }
    fn acende(&self, tecla: &str, opcao: &str) -> bool {
        match tecla {
            "P→x" => opcao == ">x",
            _ => opcao.trim_end_matches('x') == tecla,
        }
    }
    fn campos(&self, _tecla: &str, _opcao: &str) -> Vec<Campo> {
        ["α", "β", "a", "b"]
            .map(|rotulo| Campo {
                id: rotulo.to_owned(),
                rotulo: rotulo.to_owned(),
                padrao: "1".to_owned(),
                tipo: TipoCampo::Numero,
            })
            .to_vec()
    }
    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro> {
        if entrada.campos[0].1.is_empty() {
            return Err(Erro("Preencha α.".to_owned()));
        }
        Ok(Saida {
            linha: format!("P(X {} 1)", entrada.opcao),
            resultado: Resultado::Numero {
                texto: "0,0249979".to_owned(),
                valor: Some(0.024_997_9),
            },
            passos: vec![],
            fatos: vec![
                ("Complemento".into(), "0,9750021".into()),
                ("Média E(X)".into(), "0".into()),
            ],
            grafico: forma(&entrada.tecla),
        })
    }
}

const TAMANHOS: [(u16, u16); 7] = [
    (100, 30),
    (80, 24),
    (40, 40),
    (34, 40),
    (34, 14),
    (220, 60),
    (36, 24),
];

impl Tela {
    fn grafica(tecla: &str, colunas: u16, linhas: u16) -> Self {
        let mut t = Self::com(vec![Box::new(Grafica)], colunas, linhas);
        let i = FORMAS.iter().position(|f| f.id == tecla).unwrap();
        t.c.executa(Comando::Funcao(i));
        t.desenha();
        if !t.c.painel_cabe {
            t.tecla(KeyCode::F(4));
        }
        t
    }

    /// Cores dos blocos do gráfico, sem repetir.
    fn cores_dos_blocos(&self) -> Vec<ratatui::style::Color> {
        let celulas = &self.t.backend().buffer().content;
        let blocos = celulas.iter().filter(|c| "▁▂▃▄▅▆▇█".contains(c.symbol()));
        let mut cores: Vec<_> = blocos.map(|c| c.fg).collect();
        cores.sort_by_key(|c| format!("{c:?}"));
        cores.dedup();
        cores
    }
}

#[test]
fn grafico_em_colunas_em_qualquer_tamanho() {
    for (colunas, linhas) in TAMANHOS {
        for f in FORMAS.iter().filter(|f| f.acao == Acao::Escolhe) {
            let mut t = Tela::grafica(f.id, colunas, linhas);
            for _ in 0..10 {
                t.tecla(KeyCode::PageDown);
            }
            t.exige("Complemento");
        }
        for f in ["sino", "barras", "muitas"] {
            let t = Tela::grafica(f, colunas, linhas);
            t.exige("Gráfico");
            t.exige("Histórico");
            t.exige("┴");
            let cores = t.cores_dos_blocos();
            assert_eq!(cores.len(), 2, "{f} em {colunas}×{linhas}: {cores:?}");
        }
    }
    let t = Tela::grafica("sino", 100, 30);
    let marcas = t.linhas().into_iter().find(|l| l.contains("−4 "));
    let marcas = marcas.unwrap();
    let marcas = marcas.rsplit('│').next().unwrap();
    let marcas: Vec<_> = marcas.split_whitespace().collect();
    assert_eq!(marcas, ["−4", "−2", "0", "2", "4"]);
    assert!(Tela::grafica("uma", 100, 30).mostra("1234567"));
    assert_eq!(Tela::grafica("zeros", 100, 30).cores_dos_blocos(), []);
}

/// A primeira metade fora do evento, a segunda dentro: as cores não se misturam.
#[test]
fn evento_fica_no_lado_certo() {
    for f in ["sino", "barras", "muitas"] {
        let t = Tela::grafica(f, 100, 30);
        let c = crate::cores::cores(true, true);
        let buf = t.t.backend().buffer();
        let blocos = |cor| {
            let celulas = buf.content.iter().enumerate();
            let xs = celulas
                .filter(|(_, x)| "▁▂▃▄▅▆▇█".contains(x.symbol()) && x.fg == cor)
                .map(|(i, _)| i % usize::from(buf.area.width));
            xs.collect::<Vec<_>>()
        };
        let (fora, dentro) = (blocos(c.barra), blocos(c.destaque));
        assert!(fora.len() > 5 && dentro.len() > 5, "{f}");
        let primeira = dentro.iter().min().unwrap();
        // No sino, o que fica à esquerda de x = 1.
        assert!(fora.iter().any(|x| x < primeira), "{f}");
        assert!(
            dentro
                .iter()
                .all(|x| fora.iter().filter(|y| *y == x).count() == 0)
        );
    }
}

#[test]
fn f4_passa_pelo_grafico() {
    let mut t = Tela::grafica("sino", 110, 30);
    for (aba, dica) in [
        (Aba::Grafico, "F4 passos"),
        (Aba::Passos, "F4 histórico"),
        (Aba::Historico, "F4 gráfico"),
        (Aba::Grafico, "F4 passos"),
    ] {
        assert_eq!(t.c.estado.aba(), aba);
        t.exige(dica);
        t.tecla(KeyCode::F(4));
    }
    let mut t = Tela::grafica("sem", 110, 30);
    assert!(!t.mostra("Gráfico"));
    t.exige("F4 histórico");
    t.tecla(KeyCode::F(4));
    t.exige("F4 passos");

    // Sem lugar para o painel, a volta passa pela calculadora.
    let mut t = Tela::grafica("sino", 60, 15);
    assert!(t.c.painel_cheio);
    t.exige("F4 passos");
    t.tecla(KeyCode::F(4));
    t.tecla(KeyCode::F(4));
    t.exige("F4 calculadora");
    t.tecla(KeyCode::F(4));
    assert!(!t.c.painel_cheio);
    t.exige("F4 painel");
}

#[test]
fn erro_toma_o_lugar_do_grafico() {
    let mut t = Tela::grafica("sino", 100, 30);
    t.tecla(KeyCode::Delete);
    assert_eq!(t.c.estado.aba(), Aba::Grafico);
    t.exige("Gráfico");
    assert!(t.cores_dos_blocos().is_empty());
    let avisos = t.linhas().concat().matches("Preencha α.").count();
    assert_eq!(avisos, 2, "no visor e no painel");
}

#[test]
fn opcao_e_extras_pelo_teclado_e_pelo_mouse() {
    let destaque = crate::cores::cores(true, true).destaque;
    let acesa = |t: &Tela, rotulo: &str| {
        let i = FORMAS.iter().position(|f| f.id == rotulo);
        let comando = i.map_or(Comando::Extra(1), Comando::Funcao);
        let alvo = Alvo::Comando(comando);
        let (onde, _) = t.c.alvos.iter().find(|(_, a)| *a == alvo).unwrap();
        let buf = t.t.backend().buffer();
        (onde.x..onde.right()).any(|x| buf[(x, onde.y)].fg == destaque)
    };
    let mut t = Tela::grafica("sino", 110, 32);
    assert!(acesa(&t, "sino") && acesa(&t, ">") && !acesa(&t, "≤"));
    for memoria in [Comando::GuardaMemoria, Comando::UsaMemoria] {
        let alvo = Alvo::Comando(memoria);
        assert!(t.c.alvos.iter().all(|(_, a)| *a != alvo));
    }
    t.exige("F9 1−P");
    t.tecla(KeyCode::F(9));
    assert!(acesa(&t, "sino") && acesa(&t, "≤") && !acesa(&t, ">"));
    assert!(!acesa(&t, "P→x"));
    t.clica("P→x");
    assert!(acesa(&t, "P→x"));
    t.tecla(KeyCode::F(10));
    assert!(!acesa(&t, "P→x"));
    // F6 e F7 seguem com a memória.
    t.tecla(KeyCode::F(6));
    assert_eq!(t.c.estado.memoria(), Some(0.024_997_9));
    escolhe(&mut t, "a…b");
    t.exige("P(X a…b 1)");
    t.tecla(KeyCode::Down);
    assert_eq!(t.c.foco, Foco::Funcoes(0), "começa pela conta");
}

/// Sem altura para as quatro linhas, a da conta escolhida não some.
#[test]
fn conta_escolhida_fica_a_vista() {
    for linhas in 14..30 {
        for f in ["sino", "zeros", "d5"] {
            let mut t = Tela::grafica(f, 60, linhas);
            t.c.painel_cheio = false;
            t.desenha();
            let i = FORMAS.iter().position(|x| x.id == f).unwrap();
            let alvo = Alvo::Comando(Comando::Funcao(i));
            assert!(t.c.alvos.iter().any(|(_, a)| *a == alvo), "{f} em {linhas}");
        }
    }
}

/// Todas as distribuições, em cada evento e no quantil, com os números mais
/// extremos que cabem num campo: nada quebra, e o evento à vista tem cor.
#[test]
fn probabilidade_com_numeros_extremos() {
    let casos = [
        ("N", "-99999999999;1234567.8901", "-99990000000"),
        ("t", "0.1", "99999999999"),
        ("Q", "1000000", "999999.99999"),
        ("F", "0.1;0.1", "0.0000000001"),
        ("U", "-99999999999;999999999999", "-12345678901"),
        ("E", "0.0000000001", "123456789012"),
        ("G", "0.1;999999999999", "0.0000000001"),
        ("B", "0.1;0.1", "0.9999999999"),
        ("L", "-50;5", "0.0000000001"),
        ("W", "1000;999999999999", "999000000000"),
        ("Bin", "1000000;0.0000000001", "0"),
        ("P", "1000000", "1000123"),
        ("Geo", "0.000001", "1234567"),
        ("BN", "1000;0.9999999999", "1000"),
        ("H", "1000000;500000;500000", "250000"),
    ];
    for (i, (id, parametros, a)) in casos.into_iter().enumerate() {
        for (j, opcao) in ["<=", "<", ">=", ">", "in", "quantil"]
            .into_iter()
            .enumerate()
        {
            idioma::usar([Idioma::Portugues, Idioma::Ingles][(i + j) % 2]);
            let (colunas, linhas) = [(110, 34), (60, 24), (34, 14)][(i + j) % 3];
            let mut t = Tela::com(modos(), colunas, linhas);
            let e = &mut t.c.estado;
            let tecla = |e: &Estado, id| e.modo().teclas().iter().position(|t| t.id == id);
            let funcao = tecla(e, id).unwrap();
            e.executa(Comando::Funcao(funcao));
            let ultimos = match opcao {
                "quantil" => {
                    e.executa(Comando::Extra(1));
                    "0.0000000001".to_owned()
                }
                _ => {
                    let evento = tecla(e, opcao).unwrap();
                    e.executa(Comando::Funcao(evento));
                    if opcao == "in" {
                        format!("{a};{a}")
                    } else {
                        a.to_owned()
                    }
                }
            };
            for (i, valor) in parametros.split(';').chain(ultimos.split(';')).enumerate() {
                e.executa(Comando::Campo(i));
                e.executa(Comando::Limpa);
                for c in valor.chars() {
                    e.digita(c);
                }
            }
            let caso = format!("{id} {opcao}");
            if let Err(erro) = e.resultado() {
                // Beta(0,1; 0,1): x fica a 1e−97 de 1.
                assert!(id == "B" && opcao == "quantil", "{caso}: {erro}");
                continue;
            }
            t.desenha();
            if !t.c.painel_cabe {
                t.tecla(KeyCode::F(4));
            }
            for texto in ["NaN", "inf ", "indefinido", "undefined"] {
                assert!(!t.mostra(texto), "{caso}: {texto}");
            }
            let grafico = t.c.estado.resultado().as_ref().unwrap().grafico.clone();
            let ha_evento = match grafico.unwrap() {
                Grafico::Curva { destaque, .. } => destaque.iter().any(|p| p.1 > 0.0),
                Grafico::Barras { destaque, .. } => destaque.iter().any(|p| p.1 > 0.0),
                Grafico::Histograma { .. } | Grafico::Dispersao { .. } => false,
            };
            let destaque = crate::cores::cores(true, true).destaque;
            let pintou = t.cores_dos_blocos().contains(&destaque);
            assert_eq!(pintou, ha_evento, "{caso} em {colunas}×{linhas}");
            for _ in 0..4 {
                t.tecla(KeyCode::F(4));
                t.tecla(KeyCode::PageDown);
            }
        }
    }
    idioma::usar(Idioma::Portugues);
}

#[test]
fn rodape_mostra_as_teclas_do_modo_em_80_colunas() {
    let mut t = Tela::nova(80, 24);
    t.modo("prob");
    for _ in 0..3 {
        for dica in ["F9 1−P", "F10 P→x", "F8 copia", "Ctrl+Q sai"] {
            t.exige(dica);
        }
        t.tecla(KeyCode::F(4));
        t.tecla(KeyCode::Esc);
    }
    // O contrário de a…b são dois pedaços: 1−P apaga e sai do rodapé.
    escolhe(&mut t, "in");
    assert!(!t.mostra("F9 1−P"));
    t.exige("F10 P→x");
    t.modo("cont");
    t.exige("Enter guarda");
    assert!(!t.mostra("F9") && !t.mostra("F10"));
}

fn no_modo(id: &str, colunas: u16, linhas: u16) -> Tela {
    let mut tela = Tela::com(modos(), colunas, linhas);
    let i = tela.c.estado.modos().iter().position(|m| m.id() == id);
    tela.c.executa(Comando::EscolheModo(i.unwrap()));
    tela.desenha();
    tela
}

/// Só com o teclado: monta, corrige e tira linhas da tabela.
#[test]
fn tabela_pelo_teclado() {
    let mut t = no_modo("va", 110, 34);
    t.exige("Enter inclui");
    t.exige("F9 tira");
    t.exige("Incluir");
    t.digita("2");
    t.tecla(KeyCode::Enter);
    t.digita("0,5");
    t.tecla(KeyCode::Enter);
    t.exige("falta 0,5 para dar 1");
    t.digita("4");
    t.tecla(KeyCode::Enter);
    t.digita("0,5");
    t.tecla(KeyCode::Enter);
    t.exige("Clique numa linha para corrigir.");
    assert_eq!(
        em_texto(&t.c.estado.resultado().as_ref().unwrap().resultado),
        "3"
    );
    // F4 dá a volta: gráfico, passos e valores, já com uma linha escolhida.
    t.tecla(KeyCode::F(4));
    t.tecla(KeyCode::F(4));
    t.tecla(KeyCode::F(4));
    assert_eq!(
        (t.c.estado.aba(), t.c.foco),
        (Aba::Valores, Foco::Valores(0))
    );
    t.exige("Enter corrige");
    t.tecla(KeyCode::Down);
    t.tecla(KeyCode::Down);
    assert_eq!(t.c.foco, Foco::Valores(1));
    t.tecla(KeyCode::Enter);
    assert_eq!((t.c.foco, t.c.estado.valor(0)), (Foco::Campos, "4"));
    assert_eq!(t.c.estado.tabela(), [["2", "0,5"]]);
    t.tecla(KeyCode::F(9));
    assert!(t.c.estado.tabela().is_empty());
    assert!(!t.mostra("F9 tira"));
    t.exige("Preencha os campos e aperte Enter.");
}

#[test]
fn tabela_com_del_e_com_o_mouse() {
    let mut t = no_modo("va", 110, 34);
    t.tecla(KeyCode::F(4));
    t.tecla(KeyCode::F(4));
    assert_eq!(t.c.foco, Foco::Valores(0));
    for restam in (0..4).rev() {
        t.tecla(KeyCode::Delete);
        assert_eq!(t.c.estado.tabela().len(), restam);
    }
    assert_eq!(t.c.foco, Foco::Campos);
    let mut t = no_modo("va", 110, 34);
    t.clica("Valores");
    t.clica("Tirar");
    assert_eq!(t.c.estado.tabela().len(), 3);
    t.clica("0,3");
    assert_eq!((t.c.estado.valor(0), t.c.estado.tabela().len()), ("1", 2));
    // Outra linha em seguida: a primeira volta à tabela.
    t.clica("0,4");
    assert_eq!((t.c.estado.valor(0), t.c.estado.tabela().len()), ("2", 2));
    t.clica("Limpar tabela");
    assert!(t.c.estado.tabela().is_empty());
}

/// Numa tabela maior que o painel, a linha escolhida está sempre à vista.
#[test]
fn tabela_comprida_rola_com_a_escolhida() {
    let mut t = no_modo("va", 60, 24);
    for x in 10..60 {
        t.digita(&x.to_string());
        t.tecla(KeyCode::Enter);
        t.digita("0,02");
        t.tecla(KeyCode::Enter);
    }
    while t.c.foco != Foco::Valores(0) {
        t.tecla(KeyCode::F(4));
    }
    for x in 10..60 {
        assert!(
            t.linhas()
                .iter()
                .any(|l| l.contains('┃') && l.contains(&format!(" {x} "))),
            "{x}\n{}",
            t.linhas().join("\n")
        );
        t.tecla(KeyCode::Down);
    }
}
