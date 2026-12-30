//! Estado puro e a interface inteira sem janela, com teclado e ponteiro falsos.

use std::cell::Cell;
use std::rc::Rc;

use eframe::egui::epaint::{ClippedShape, Shape, text::MissingGlyphPolicy};
use eframe::egui::{
    Context, Event, FullOutput, Key, Modifiers, MouseWheelSource, MouseWheelUnit, OutputCommand,
    PointerButton, Pos2, RawInput, Rect, Role, TouchPhase, Vec2, pos2, vec2,
};
use nucleo::modo::{
    Acao, Campo, Entrada, Erro, Grafico, Modo, Passo, Resultado, Saida, Tecla, TipoCampo, modos,
};

use crate::Calculadora;
use crate::botao::{Grupo, Registro};
use crate::tema;
use comum::estado::{Aba, Comando, Estado};

/// Modo com um caso difícil por tecla.
#[derive(Default)]
struct Falso {
    contas: Rc<Cell<usize>>,
}

const fn tecla(id: &'static str, acao: Acao) -> Tecla {
    Tecla {
        id,
        rotulo: id,
        nome: id,
        acao,
    }
}

const NUMEROS: &str = "campos";
const TECLAS: [Tecla; 12] = [
    tecla(NUMEROS, Acao::Escolhe),
    tecla("texto", Acao::Escolhe),
    tecla("enorme", Acao::Escolhe),
    tecla("intervalo", Acao::Escolhe),
    tecla("matriz", Acao::Escolhe),
    tecla("erro", Acao::Escolhe),
    tecla("ans", Acao::Escolhe),
    tecla("sete", Acao::Escolhe),
    tecla("nᵏ A⁻¹ xₙ", Acao::Insere("^")),
    tecla("C", Acao::Insere("C(")),
    tecla("CR", Acao::Insere("CR(")),
    tecla("Ans", Acao::Insere("Ans")),
];

fn erro_comprido() -> String {
    "A probabilidade da interseção não pode ser maior que a de cada evento; confira. ".repeat(12)
}

fn exato_comprido() -> String {
    let digitos = "1234567890".repeat(32);
    nucleo::formato::milhar(&digitos)
}

impl Modo for Falso {
    fn id(&self) -> &'static str {
        "falso"
    }
    fn titulo(&self) -> &'static str {
        "Falso"
    }
    fn resumo(&self) -> &'static str {
        "Só para teste"
    }
    fn teclas(&self) -> &'static [Tecla] {
        &TECLAS
    }
    fn campos(&self, tecla: &str, _opcao: &str) -> Vec<Campo> {
        let (n, tipo) = match tecla {
            "texto" => (1, TipoCampo::Texto),
            "sete" => (7, TipoCampo::Numero),
            _ => (3, TipoCampo::Numero),
        };
        (0..n)
            .map(|i| Campo {
                id: format!("{tecla}{i}"),
                rotulo: format!("campo {i}"),
                padrao: "12".to_owned(),
                tipo,
            })
            .collect()
    }
    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro> {
        self.contas.set(self.contas.get() + 1);
        let ans = entrada.ans.unwrap_or(0.0);
        let numero = |texto: &str, valor| Resultado::Numero {
            texto: texto.to_owned(),
            valor,
        };
        let resultado = match entrada.tecla.as_str() {
            "erro" => return Err(Erro(erro_comprido())),
            "enorme" => numero("4,023873e2567", None),
            "intervalo" => Resultado::Intervalo {
                de: -123.456_789_12,
                ate: -0.000_123_456_789,
            },
            "matriz" => Resultado::Matriz(vec![vec![-1_234.567_89, -0.012_345, 1e-9, -7.5]; 4]),
            "ans" => numero(&format!("{}", ans + 1.0), Some(ans + 1.0)),
            _ => numero("7", Some(7.0)),
        };
        Ok(Saida {
            linha: format!("{}: {}", entrada.tecla, entrada.campos[0].1),
            resultado,
            passos: vec![Passo {
                titulo: "Título de passo comprido o bastante para quebrar em duas linhas".into(),
                conta: exato_comprido(),
            }],
            fatos: vec![
                ("Curto".into(), "0,5".into()),
                ("Valor exato".into(), exato_comprido()),
            ],
            grafico: None,
        })
    }
}

/// Modo com gráfico, opção e extras, um caso difícil de desenho por tecla.
struct Grafica;

const FORMAS: [Tecla; 13] = [
    tecla("sino", Acao::Escolhe),
    tecla("barras", Acao::Escolhe),
    tecla("muitas", Acao::Escolhe),
    tecla("vazio", Acao::Escolhe),
    tecla("um", Acao::Escolhe),
    tecla("uma", Acao::Escolhe),
    tecla("zeros", Acao::Escolhe),
    tecla("enorme", Acao::Escolhe),
    tecla("infinito", Acao::Escolhe),
    tecla("nuvem", Acao::Escolhe),
    tecla("sem", Acao::Escolhe),
    tecla("≤", Acao::Opcao),
    tecla(">", Acao::Opcao),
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

fn forma(nome: &str, abaixo: bool) -> Option<Grafico> {
    let curva = |pontos, destaque| Some(Grafico::Curva { pontos, destaque });
    let barras = |barras, destaque| Some(Grafico::Barras { barras, destaque });
    match nome {
        "sino" if abaixo => curva(morro(-80, 80, 0.05), morro(-80, 20, 0.05)),
        "sino" => curva(morro(-80, 80, 0.05), morro(20, 80, 0.05)),
        "barras" => barras(morro(-6, 2, 1.0), morro(3, 6, 1.0)),
        "muitas" => barras(morro(-60, 9, 1.0), morro(10, 60, 1.0)),
        "vazio" => curva(vec![], vec![]),
        "um" => curva(vec![(3.0, 0.5)], vec![(3.0, 0.5)]),
        "uma" => barras(vec![], vec![(1_234_567.0, 1.0)]),
        "zeros" => curva(vec![(0.0, 0.0), (1.0, 0.0)], vec![(0.0, 0.0), (0.0, 0.0)]),
        "enorme" => curva(
            vec![(-1e308, 1e-300), (0.0, 1e300), (1e308, 0.0)],
            vec![(1e15, 1.0), (1e15 + 0.5, 1.0)],
        ),
        "infinito" => curva(
            vec![
                (f64::NAN, 1.0),
                (0.0, f64::INFINITY),
                (1.0, 2.0),
                (2.0, 1.0),
            ],
            vec![(f64::NEG_INFINITY, 0.0), (1.0, 2.0)],
        ),
        "nuvem" => Some(Grafico::Dispersao {
            pontos: vec![(1.0, -5.0), (2.0, 3.0), (3.5, 4.0)],
            reta: Some((1.0, 2.0)),
        }),
        _ => None,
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
            ("1−P", ">x") => None,
            ("≤", _) | ("1−P", ">") => Some("≤"),
            _ => Some(">"),
        }
    }
    fn acende(&self, tecla: &str, opcao: &str) -> bool {
        match tecla {
            "P→x" => opcao == ">x",
            "1−P" => false,
            _ => opcao.trim_end_matches('x') == tecla,
        }
    }
    fn campos(&self, _tecla: &str, _opcao: &str) -> Vec<Campo> {
        ["ν₁", "ν₂", "λ", "σ"]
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
            return Err(Erro(erro_comprido()));
        }
        Ok(Saida {
            linha: format!("P(X {} 1), X ~ χ²(1)", entrada.opcao),
            resultado: Resultado::Numero {
                texto: "0,0249979".to_owned(),
                valor: Some(0.024_997_9),
            },
            passos: vec![],
            fatos: vec![
                ("Complemento".into(), "0,9750021".into()),
                ("Média E(X)".into(), "0".into()),
                ("Desvio de X".into(), "1".into()),
                ("Variância de X".into(), "1".into()),
            ],
            grafico: forma(&entrada.tecla, entrada.opcao == "≤"),
        })
    }
}

pub struct Bancada {
    pub ctx: Context,
    pub app: Calculadora,
    pub tamanho: Vec2,
}

impl Bancada {
    fn nova(modos: Vec<Box<dyn Modo>>) -> Self {
        let ctx = Context::default();
        ctx.enable_accesskit();
        // Quadradinho na tela derruba o teste.
        ctx.set_missing_glyph_policy(MissingGlyphPolicy::Panic);
        let app = Calculadora::nova(&ctx, Estado::novo(modos).unwrap());
        let mut b = Self {
            ctx,
            app,
            tamanho: vec2(800.0, 800.0),
        };
        b.assenta();
        b
    }

    fn falsa() -> Self {
        Self::nova(vec![Box::new(Falso::default())])
    }

    pub fn grafica(tecla: &str) -> Self {
        let mut b = Self::nova(vec![Box::new(Grafica)]);
        b.clica(tecla);
        b
    }

    /// Abre com os modos de verdade, no de id `id`.
    pub fn no_modo(id: &str) -> Self {
        let mut b = Self::nova(modos());
        let i = modos().iter().position(|m| m.id() == id).unwrap();
        b.app.estado.executa(Comando::EscolheModo(i));
        b.assenta();
        b
    }

    pub fn quadro(&mut self, events: Vec<Event>) -> FullOutput {
        let mut entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.tamanho)),
            events,
            ..Default::default()
        };
        self.app.separa_teclado(&mut entrada);
        let app = &mut self.app;
        self.ctx.run_ui(entrada, |ui| app.quadro(ui))
    }

    fn manda(&mut self, events: Vec<Event>) {
        self.quadro(events).drop_without_applying_deltas();
    }

    pub fn assenta(&mut self) {
        for _ in 0..3 {
            self.manda(vec![]);
        }
    }

    fn escreve(&mut self, texto: &str) {
        for c in texto.chars() {
            self.manda(vec![Event::Text(c.to_string())]);
        }
    }

    fn aperta_com(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.manda(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }

    fn aperta(&mut self, key: Key) {
        self.aperta_com(key, Modifiers::NONE);
    }

    fn botao(&self, nome: &str) -> Registro {
        self.app
            .botoes
            .iter()
            .find(|b| b.nome == nome)
            .unwrap_or_else(|| panic!("sem botão {nome}"))
            .clone()
    }

    pub fn clica(&mut self, nome: &str) {
        let pos = self.botao(nome).rect.center();
        self.manda(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.manda(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.assenta();
    }

    fn com_foco(&self) -> Registro {
        self.app.com_foco(&self.ctx).unwrap().clone()
    }

    /// Anda com Tab até o grupo e com as setas até o botão.
    fn vai_ate(&mut self, grupo: Grupo, nome: &str, seta: Key) {
        for _ in 0..20 {
            if self.com_foco().grupo == grupo {
                break;
            }
            self.aperta(Key::Tab);
        }
        for _ in 0..20 {
            if self.com_foco().nome == nome {
                return;
            }
            self.aperta(seta);
        }
        panic!("o teclado não chega em {nome}");
    }

    fn valor(&self) -> &str {
        self.app.estado.valor(self.app.estado.ativo())
    }

    fn visor(&self) -> String {
        match self.app.estado.resultado() {
            Ok(s) => comum::estado::em_texto(&s.resultado),
            Err(e) => e.0.clone(),
        }
    }
}

fn estado(tecla: &str) -> Estado {
    let mut e = Estado::novo(vec![Box::new(Falso::default())]).unwrap();
    let i = TECLAS.iter().position(|t| t.id == tecla).unwrap();
    e.executa(Comando::Funcao(i));
    e
}

fn digita(e: &mut Estado, texto: &str) {
    for c in texto.chars() {
        e.digita(c);
    }
}

fn funcao(e: &mut Estado, id: &str) {
    let i = TECLAS.iter().position(|t| t.id == id).unwrap();
    e.executa(Comando::Funcao(i));
}

// --- Estado puro ---

#[test]
fn numero_substitui_ao_entrar_e_edita_depois() {
    let mut e = estado(NUMEROS);
    digita(&mut e, "60");
    assert_eq!(e.valor(0), "60");
    e.executa(Comando::ProximoCampo);
    e.executa(Comando::Apaga);
    assert_eq!(e.valor(1), "1", "apagar edita o que estava lá");
    digita(&mut e, "5");
    assert_eq!(e.valor(1), "15");
    e.executa(Comando::ProximoCampo);
    e.executa(Comando::TrocaSinal);
    assert_eq!(e.valor(2), "−12");
    e.executa(Comando::TrocaSinal);
    assert_eq!(e.valor(2), "12");
    e.executa(Comando::ProximoCampo);
    assert_eq!(e.ativo(), 0, "a volta é circular");
    e.executa(Comando::CampoAnterior);
    assert_eq!(e.ativo(), 2);
}

#[test]
fn numero_aceita_so_o_que_e_numero() {
    for (digitado, fica) in [
        ("0", "0"),
        ("05", "5"),
        (".5", "0,5"),
        ("1,2.3", "1,23"),
        ("-,5", "−0,5"),
        ("-07", "−7"),
        ("5-3", "53"),
        ("x7(", "7"),
        ("1234567890123", "123456789012"),
    ] {
        let mut e = estado(NUMEROS);
        digita(&mut e, digitado);
        assert_eq!(e.valor(0), fica, "{digitado}");
    }
}

#[test]
fn texto_troca_operadores_e_respeita_o_limite() {
    let mut e = estado("texto");
    digita(&mut e, "C(5;2)*3/4-1.5^2! ");
    assert_eq!(e.valor(0), "C(5;2)×3÷4−1,5^2!");
    e.executa(Comando::Campo(0));
    digita(&mut e, "+");
    assert_eq!(e.valor(0), "C(5;2)×3÷4−1,5^2!+", "operador continua");
    e.executa(Comando::Campo(0));
    digita(&mut e, "9");
    assert_eq!(e.valor(0), "9", "o resto substitui");
    e.executa(Comando::Campo(0));
    e.executa(Comando::TrocaSinal);
    assert_eq!(e.valor(0), "9−");
    digita(&mut e, &"1".repeat(80));
    assert_eq!(e.valor(0).chars().count(), 60);
    funcao(&mut e, "CR");
    assert_eq!(e.valor(0).chars().count(), 60, "não entra pela metade");
}

#[test]
fn apagar_tira_o_texto_inserido_inteiro() {
    let mut e = estado("texto");
    for id in ["C", "CR", "Ans"] {
        funcao(&mut e, id);
    }
    assert_eq!(e.valor(0), "C(CR(Ans");
    for fica in ["C(CR(", "C(", "", ""] {
        e.executa(Comando::Apaga);
        assert_eq!(e.valor(0), fica);
    }
}

#[test]
fn inserir_so_vale_em_campo_de_texto() {
    let mut e = estado(NUMEROS);
    let i = TECLAS.iter().position(|t| t.id == "CR").unwrap();
    assert!(!e.disponivel(Comando::Funcao(i)));
    e.executa(Comando::Funcao(i));
    assert_eq!(e.valor(0), "12");
    funcao(&mut e, "texto");
    assert!(e.disponivel(Comando::Funcao(i)));
    assert!(!e.disponivel(Comando::ProximoCampo), "um campo só");
}

#[test]
fn memoria_e_ans_ignoram_resultado_sem_valor() {
    let mut e = estado(NUMEROS);
    assert!(!e.disponivel(Comando::UsaMemoria));
    e.executa(Comando::GuardaMemoria);
    assert_eq!(e.memoria(), Some(7.0));
    e.executa(Comando::Iguala);
    funcao(&mut e, "enorme");
    assert!(!e.disponivel(Comando::GuardaMemoria));
    e.executa(Comando::Iguala);
    funcao(&mut e, "ans");
    assert_eq!(
        comum::estado::em_texto(&e.resultado().as_ref().unwrap().resultado),
        "1",
        "Ans ficou vazio, e não com o 7 de antes"
    );
    e.executa(Comando::UsaMemoria);
    assert_eq!(e.valor(0), "7");
    digita(&mut e, "3");
    assert_eq!(e.valor(0), "3", "depois do MR o dígito substitui");
    funcao(&mut e, "texto");
    digita(&mut e, "2+");
    e.executa(Comando::UsaMemoria);
    assert_eq!(e.valor(0), "2+7");
}

#[test]
fn ans_so_anda_no_igual() {
    let texto = |e: &Estado| comum::estado::em_texto(&e.resultado().as_ref().unwrap().resultado);
    let mut e = estado("ans");
    assert_eq!(texto(&e), "1");
    e.executa(Comando::Iguala);
    assert_eq!(texto(&e), "1", "o visor não muda sozinho");
    e.executa(Comando::Iguala);
    assert_eq!(texto(&e), "2");
    assert_eq!(e.historico().len(), 2);
    assert_eq!(e.historico()[0].resultado, "2");
    e.executa(Comando::Restaura(1));
    assert_eq!(texto(&e), "1", "volta com o Ans daquela conta");
}

#[test]
fn historico_guarda_doze_sem_repetir_e_restaura() {
    let mut e = estado(NUMEROS);
    for n in 10..25 {
        e.executa(Comando::Campo(0));
        digita(&mut e, &n.to_string());
        e.executa(Comando::Iguala);
        e.executa(Comando::Iguala);
    }
    assert_eq!(e.historico().len(), 12);
    assert_eq!(e.historico()[0].linha, "campos: 24");
    assert_eq!(e.historico()[11].linha, "campos: 13");
    funcao(&mut e, "matriz");
    e.executa(Comando::Restaura(11));
    assert_eq!((e.valor(0), e.aba()), ("13", Aba::Passos));
    assert!(e.acesa(&TECLAS[0]));
    assert!(e.disponivel(Comando::Iguala));
    funcao(&mut e, "erro");
    assert!(!e.disponivel(Comando::Iguala), "nada para guardar");
    e.executa(Comando::Iguala);
    assert_eq!(e.historico().len(), 12, "erro não vai para o histórico");
}

#[test]
fn so_recalcula_quando_a_entrada_muda() {
    let contas = Rc::new(Cell::new(0));
    let falso = Falso {
        contas: Rc::clone(&contas),
    };
    let mut b = Bancada::nova(vec![Box::new(falso)]);
    b.assenta();
    assert_eq!(contas.get(), 1);
    b.aperta(Key::Tab);
    b.escreve("12");
    assert_eq!(contas.get(), 3, "uma por dígito que mudou o valor");
    b.clica("Alternar tema claro e escuro");
    assert_eq!(contas.get(), 3);
}

// --- Interface ---

#[test]
fn mega_sena_pelo_teclado() {
    let mut b = Bancada::no_modo("cont");
    b.vai_ate(Grupo::Funcoes, "Combinação", Key::ArrowRight);
    b.aperta(Key::Enter);
    assert!(b.app.estado.historico().is_empty(), "Enter só escolheu");
    b.escreve("60");
    b.aperta(Key::Tab);
    b.escreve("6");
    assert_eq!(b.visor(), "50.063.860");
    b.aperta(Key::Enter);
    let h = &b.app.estado.historico()[0];
    assert_eq!(
        (h.linha.as_str(), h.resultado.as_str()),
        ("C(60; 6)", "50.063.860")
    );
}

#[test]
fn mega_sena_pelo_mouse() {
    let mut b = Bancada::no_modo("cont");
    for nome in [
        "Combinação",
        "6",
        "0",
        "Próximo campo",
        "6",
        "Guardar no histórico",
    ] {
        b.clica(nome);
    }
    assert_eq!(b.visor(), "50.063.860");
    assert_eq!(b.app.estado.historico()[0].resultado, "50.063.860");
    b.clica("Limpar histórico");
    assert!(b.app.estado.historico().is_empty());
}

#[test]
fn expressao_e_memoria_entre_modos() {
    let mut b = Bancada::no_modo("cont");
    b.clica("Guardar o resultado na memória");
    let guardado = b.app.estado.memoria().unwrap();
    b.clica("Trocar de modo");
    let expressao = modos()
        .iter()
        .position(|m| m.titulo() == "Expressão")
        .unwrap();
    let nome = format!(
        "{}. {}",
        modos()[expressao].titulo(),
        modos()[expressao].resumo()
    );
    b.clica(&nome);
    assert_eq!(b.app.estado.atual(), expressao);
    b.clica("Limpar o campo");
    b.clica("Usar o valor da memória");
    b.escreve("*2");
    assert_eq!(b.visor(), format!("{}", guardado * 2.0));
    b.aperta(Key::Enter);
    assert_eq!(b.app.estado.historico().len(), 1);
}

#[test]
fn mil_fatorial_nao_trava() {
    let mut b = Bancada::no_modo("cont");
    b.clica("Fatorial");
    let antes = std::time::Instant::now();
    b.escreve("1000");
    assert_eq!(b.visor(), "4,023873e2567");
    // Quatro contas e quatro quadros, sem otimização. A folga é para máquina
    // ocupada; o que se procura é travar, não medir.
    assert!(antes.elapsed().as_secs_f32() < 2.0);
    assert!(!b.app.estado.disponivel(Comando::GuardaMemoria));
}

#[test]
fn enter_e_espaco_nao_acionam_duas_vezes() {
    let mut b = Bancada::falsa();
    b.vai_ate(
        Grupo::Barra,
        "Alternar tema claro e escuro",
        Key::ArrowRight,
    );
    b.aperta(Key::Enter);
    assert_eq!(b.app.estado.escuro, Some(true), "uma troca só");
    assert!(b.app.estado.historico().is_empty(), "não valeu =");
    b.manda(vec![
        Event::Key {
            key: Key::Space,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        },
        Event::Text(" ".into()),
    ]);
    assert_eq!(b.app.estado.escuro, Some(false));
    b.escreve("4");
    assert_eq!(b.valor(), "4");
    assert_eq!(b.com_foco().grupo, Grupo::Campos, "digitar volta ao campo");
    b.aperta(Key::Enter);
    assert_eq!(b.app.estado.historico().len(), 1);
}

#[test]
fn tab_passa_por_tudo_e_volta() {
    let mut b = Bancada::falsa();
    b.aperta(Key::Enter); // um item no histórico, para o painel ter botão
    let mut ida = vec![b.com_foco().comando];
    for _ in 0..7 {
        b.aperta(Key::Tab);
        ida.push(b.com_foco().comando);
    }
    assert_eq!(
        ida,
        [
            Comando::Campo(0),
            Comando::Campo(1),
            Comando::Campo(2),
            Comando::Funcao(0),
            Comando::Digita('7'),
            Comando::MostraAba(Aba::Historico),
            Comando::Restaura(0),
            Comando::AlternaMenu,
        ]
    );
    b.aperta(Key::Tab);
    assert_eq!(b.com_foco().comando, Comando::Campo(0));
    let mut volta = vec![];
    for _ in 0..8 {
        b.aperta_com(Key::Tab, Modifiers::SHIFT);
        volta.push(b.com_foco().comando);
    }
    ida.reverse();
    assert_eq!(volta, ida);
}

#[test]
fn setas_alcancam_todo_botao_do_grupo() {
    let mut b = Bancada::falsa();
    b.aperta(Key::Enter);
    let todos = b.app.botoes.clone();
    for grupo in [
        Grupo::Funcoes,
        Grupo::Teclado,
        Grupo::Abas,
        Grupo::Painel,
        Grupo::Barra,
    ] {
        let do_grupo: Vec<_> = todos.iter().filter(|x| x.grupo == grupo).collect();
        let mut vistos = vec![do_grupo[0].id];
        let mut i = 0;
        while i < vistos.len() {
            let de = todos.iter().find(|x| x.id == vistos[i]).unwrap();
            for d in [Vec2::LEFT, Vec2::RIGHT, Vec2::UP, Vec2::DOWN] {
                if let Some(id) = crate::vizinho(&todos, de, d)
                    && !vistos.contains(&id)
                {
                    vistos.push(id);
                }
            }
            i += 1;
        }
        assert_eq!(vistos.len(), do_grupo.len(), "{grupo:?}");
    }
}

#[test]
fn setas_e_apagar_no_campo() {
    let mut b = Bancada::falsa();
    b.aperta(Key::ArrowRight);
    b.aperta(Key::ArrowDown);
    assert_eq!(b.app.estado.ativo(), 2);
    b.aperta(Key::ArrowLeft);
    b.aperta(Key::Backspace);
    assert_eq!((b.app.estado.ativo(), b.valor()), (1, "1"));
    b.aperta(Key::Delete);
    assert_eq!(b.valor(), "");
    b.clica("campo 2: 12");
    assert_eq!(b.app.estado.ativo(), 2);
}

#[test]
fn f8_copia_e_avisa() {
    let mut b = Bancada::nova(nucleo::modo::modos());
    let todos = nucleo::modo::modos();
    let contagem = todos.iter().position(|m| m.id() == "cont").unwrap();
    b.app.estado.executa(Comando::EscolheModo(contagem));
    b.assenta();
    let copia = |b: &mut Bancada| {
        let saida = b.quadro(vec![Event::Key {
            key: Key::F8,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        let copiados = saida.platform_output.commands.iter();
        let texto = copiados.clone().find_map(|c| match c {
            OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        });
        let avisou = textos(&saida.shapes)
            .iter()
            .any(|(t, ..)| t.contains("copiado"));
        saida.drop_without_applying_deltas();
        (texto, avisou)
    };
    b.escreve("6");
    assert_eq!(copia(&mut b), (Some("720".to_owned()), true));
    assert_eq!(copia(&mut b), (Some("6! = 720".to_owned()), true));
    b.escreve("0");
    let (texto, _) = copia(&mut b);
    assert_eq!(texto, Some(b.visor()));
}

/// Em Probabilidade e na tabela outras teclas ocupam o lugar de MS e MR.
#[test]
fn memoria_em_todos_os_modos() {
    const GUARDA: &str = "Guardar o resultado na memória";
    const USA: &str = "Usar o valor da memória";
    for modo in modos() {
        for tamanho in [vec2(800.0, 800.0), vec2(400.0, 800.0), vec2(340.0, 560.0)] {
            let id = modo.id();
            let mut b = Bancada::no_modo(id);
            b.tamanho = tamanho;
            b.assenta();
            let quantos =
                |b: &Bancada, nome| b.app.botoes.iter().filter(|x| x.nome == nome).count();
            // A tabela abre vazia: aí não há resultado para guardar.
            if b.app.estado.disponivel(Comando::GuardaMemoria) {
                assert_eq!(quantos(&b, GUARDA), 1, "{id}");
                b.clica(GUARDA);
                assert!(b.app.estado.memoria().is_some(), "{id}");
            } else {
                let outro = modos().iter().position(|m| m.id() == "cont").unwrap();
                let aqui = b.app.estado.atual();
                b.app.estado.executa(Comando::EscolheModo(outro));
                b.app.estado.executa(Comando::GuardaMemoria);
                b.app.estado.executa(Comando::EscolheModo(aqui));
                b.assenta();
            }
            assert_eq!(quantos(&b, USA), 1, "{id}");
            confere_vazamento(&mut b, &format!("memória em {id}, {tamanho:?}"));
            let barra = |x: &&Registro| x.grupo == Grupo::Barra;
            let da_barra: Vec<_> = b.app.botoes.iter().filter(barra).collect();
            for (i, x) in da_barra.iter().enumerate() {
                assert!(x.rect.width() >= 24.0, "{id}: {} espremido", x.nome);
                for y in &da_barra[i + 1..] {
                    let comum = x.rect.intersect(y.rect);
                    assert!(!comum.is_positive(), "{id}: {} e {}", x.nome, y.nome);
                }
            }
            b.app.estado.executa(Comando::Limpa);
            b.clica(USA);
            assert!(!b.valor().is_empty(), "{id}");
        }
    }
}

#[test]
fn f6_guarda_e_f7_usa() {
    let mut b = Bancada::no_modo("prob");
    b.aperta(Key::F6);
    let guardado = b.app.estado.memoria().unwrap();
    let va = modos().iter().position(|m| m.id() == "va").unwrap();
    b.app.estado.executa(Comando::EscolheModo(va));
    b.assenta();
    b.app.estado.executa(Comando::ProximoCampo);
    b.aperta(Key::F7);
    let lido = nucleo::formato::ler_numero("P(x)", b.valor()).unwrap();
    assert_eq!(lido, guardado);
    b.app.estado.menu = true;
    b.assenta();
    b.app.estado.executa(Comando::Limpa);
    b.aperta(Key::F7);
    assert_eq!(b.valor(), "", "com o menu aberto o campo não se vê");
}

#[test]
fn menu_pelo_teclado() {
    let mut b = Bancada::nova(modos());
    let inicial = b.com_foco().comando;
    b.vai_ate(Grupo::Barra, "Trocar de modo", Key::ArrowLeft);
    b.aperta(Key::Enter);
    b.assenta();
    assert!(b.app.estado.menu);
    assert_eq!(b.com_foco().comando, Comando::EscolheModo(0));
    b.escreve("9");
    b.aperta(Key::Escape);
    assert!(!b.app.estado.menu);
    b.assenta();
    assert_eq!(b.com_foco().comando, inicial);
    assert_ne!(b.valor(), "9", "com o menu aberto não se digita");
    b.clica("Trocar de modo");
    b.aperta(Key::ArrowDown);
    b.aperta(Key::Enter);
    b.assenta();
    assert_eq!((b.app.estado.atual(), b.app.estado.menu), (1, false));
    assert_eq!(b.com_foco().comando, Comando::Campo(0));
}

#[test]
fn painel_fecha_e_pede_a_janela_estreita() {
    use eframe::egui::{ViewportCommand, ViewportId};
    let mut b = Bancada::falsa();
    let pos = b.botao("Mostrar ou esconder o painel").rect.center();
    let clique = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    b.manda(vec![Event::PointerMoved(pos)]);
    b.manda(vec![clique(true)]);
    let saida = b.quadro(vec![clique(false)]);
    let pedidos = saida.viewport_output[&ViewportId::ROOT].commands.clone();
    saida.drop_without_applying_deltas();
    assert!(pedidos.contains(&ViewportCommand::InnerSize(vec2(400.0, 800.0))));
    b.tamanho.x = 400.0;
    b.assenta();
    assert!(b.app.botoes.iter().all(|x| x.grupo != Grupo::Abas));
    assert!(b.app.botoes.iter().all(|x| x.rect.right() <= 400.0));
}

#[test]
fn todo_botao_tem_nome_para_leitor_de_tela() {
    let mut b = Bancada::no_modo("cont");
    let saida = b.quadro(vec![]);
    let arvore = saida.platform_output.accesskit_update.clone().unwrap();
    saida.drop_without_applying_deltas();
    let botoes: Vec<_> = arvore
        .nodes
        .iter()
        .filter(|(_, no)| no.role() == Role::Button)
        .collect();
    assert!(botoes.len() >= b.app.botoes.len());
    for (_, no) in &botoes {
        assert!(no.label().is_some_and(|l| !l.is_empty()), "{no:?}");
    }
    for nome in [
        "Trocar de modo",
        "Alternar tema claro e escuro",
        "Mostrar ou esconder o painel",
        "Apagar",
        "Usar o valor da memória",
    ] {
        assert!(botoes.iter().any(|(_, no)| no.label() == Some(nome)));
    }
    let foco = b.com_foco().id.accesskit_id();
    assert_eq!(arvore.focus, foco, "o leitor sabe qual campo está ativo");
}

/// Junta os textos desenhados, com o retângulo e o recorte de cada um.
fn textos(formas: &[ClippedShape]) -> Vec<(String, Rect, Rect)> {
    fn junta(forma: &Shape, recorte: Rect, saida: &mut Vec<(String, Rect, Rect)>) {
        match forma {
            Shape::Text(t) => {
                saida.push((
                    t.galley.text().to_owned(),
                    t.visual_bounding_rect(),
                    recorte,
                ));
            }
            Shape::Vec(v) => v.iter().for_each(|f| junta(f, recorte, saida)),
            _ => {}
        }
    }
    let mut saida = vec![];
    for f in formas {
        junta(&f.shape, f.clip_rect, &mut saida);
    }
    saida
}

/// Nenhum texto passa da própria coluna, nem é cortado de lado.
fn confere_vazamento(b: &mut Bancada, caso: &str) {
    b.assenta();
    let saida = b.quadro(vec![]);
    let meio = if b.tamanho.x > 700.0 {
        400.0
    } else {
        b.tamanho.x
    };
    for (texto, r, recorte) in textos(&saida.shapes) {
        if !r.is_positive() {
            continue;
        }
        let (de, ate) = if r.center().x < meio {
            (0.0, meio)
        } else {
            (meio, b.tamanho.x)
        };
        let folga = 0.5;
        assert!(
            r.left() >= de - folga
                && r.right() <= ate + folga
                && r.left() >= recorte.left() - folga
                && r.right() <= recorte.right() + folga,
            "{caso}: {texto:?} vaza em {r:?}, recorte {recorte:?}"
        );
        // O painel rola; na coluna nada pode passar de cima ou de baixo.
        if r.center().x < meio {
            assert!(
                r.top() >= recorte.top() - folga && r.bottom() <= recorte.bottom() + folga,
                "{caso}: {texto:?} cortado em {r:?}, recorte {recorte:?}"
            );
        }
    }
    saida.drop_without_applying_deltas();
}

#[test]
fn resultados_longos_nao_vazam() {
    for tamanho in [vec2(800.0, 800.0), vec2(400.0, 800.0), vec2(340.0, 560.0)] {
        for t in TECLAS.iter().filter(|t| t.acao == Acao::Escolhe) {
            let mut b = Bancada::falsa();
            b.tamanho = tamanho;
            b.assenta();
            b.clica(t.nome);
            b.escreve("123456789012");
            confere_vazamento(&mut b, &format!("{} em {tamanho:?}", t.id));
            b.aperta(Key::Enter);
            confere_vazamento(&mut b, &format!("histórico de {} em {tamanho:?}", t.id));
        }
        let mut b = Bancada::falsa();
        b.tamanho = tamanho;
        b.assenta();
        b.clica("texto");
        b.escreve(&"C(60;6)+".repeat(8));
        confere_vazamento(&mut b, "conta de 60 letras");
        b.app.estado.menu = true;
        confere_vazamento(&mut b, "menu");
    }
}

#[test]
fn todas_as_teclas_reais_cabem() {
    for (m, modo) in modos().iter().enumerate() {
        for (i, t) in modo.teclas().iter().enumerate() {
            let mut b = Bancada::nova(modos());
            b.app.estado.executa(Comando::EscolheModo(m));
            b.app.estado.executa(Comando::Funcao(i));
            confere_vazamento(&mut b, t.id);
        }
    }
}

#[test]
fn painel_rola_pelo_teclado_e_pela_roda() {
    let onde = |b: &mut Bancada, procurado: &str| {
        for _ in 0..30 {
            b.manda(vec![]);
        }
        let saida = b.quadro(vec![]);
        // O último: o valor exato aparece no passo e no fato, nesta ordem.
        let achado = textos(&saida.shapes)
            .into_iter()
            .rfind(|(t, ..)| t == procurado)
            .map(|(_, r, _)| r);
        saida.drop_without_applying_deltas();
        achado
    };
    let mut b = Bancada::falsa();
    b.tamanho.y = 340.0;
    let topo = onde(&mut b, "1.").unwrap().top();
    assert!(
        onde(&mut b, "Curto").is_none_or(|r| r.top() > 340.0),
        "o conteúdo passa da janela"
    );
    for _ in 0..4 {
        b.aperta(Key::PageDown);
        onde(&mut b, "1.");
    }
    let fim = onde(&mut b, &exato_comprido()).unwrap();
    assert!(fim.bottom() <= 340.0, "os 320 dígitos aparecem até o fim");
    for _ in 0..4 {
        b.aperta(Key::PageUp);
        onde(&mut b, "1.");
    }
    assert_eq!(onde(&mut b, "1.").unwrap().top(), topo);
    b.manda(vec![Event::PointerMoved(pos2(600.0, 200.0))]);
    b.manda(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        source: MouseWheelSource::Unknown,
        delta: vec2(0.0, -100.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    }]);
    assert!(onde(&mut b, "1.").unwrap().top() < topo - 50.0, "a roda");
}

#[test]
fn sobrescrito_que_falta_vira_letra_menor() {
    let b = Bancada::falsa();
    let cor = tema::CLARO.texto;
    let monta = |t: &str| tema::trabalho(&b.ctx, t, 14.0, tema::Peso::Medio, cor);
    let job = monta("nᵏ");
    assert_eq!((job.text.as_str(), job.sections.len()), ("nk", 2));
    assert!(job.sections[1].format.font_id.size < job.sections[0].format.font_id.size);
    assert_eq!(monta("A⁻¹").text, "A−1", "o expoente muda inteiro");
    assert_eq!(monta("A⁻¹").sections.len(), 2);
    for peso in [tema::Peso::Normal, tema::Peso::Medio, tema::Peso::Forte] {
        let texto = "χ² ₁ ₂ ŷ ⌫ → Φ ≤ ≥ ν σ λ μ α β … −";
        let job = tema::trabalho(&b.ctx, texto, 14.0, peso, cor);
        assert_eq!(
            (job.text.as_str(), job.sections.len()),
            (texto, 1),
            "a fonte tem"
        );
    }
    assert_eq!(monta("Aᵀ").text, "AT");
}

/// Resultado que não cabe em Ans não deixa o anterior no lugar.
#[test]
fn ans_nunca_e_de_uma_conta_antiga() {
    let mut e = Estado::novo(modos()).unwrap();
    let modo = |e: &mut Estado, id: &str| {
        let i = e.modos().iter().position(|m| m.id() == id).unwrap();
        e.executa(Comando::EscolheModo(i));
    };
    let calcula = |e: &mut Estado, texto: &str| {
        e.executa(Comando::Limpa);
        digita(e, texto);
        e.executa(Comando::Iguala);
    };
    modo(&mut e, "cont");
    calcula(&mut e, "5");
    calcula(&mut e, "1000");
    modo(&mut e, "expr");
    calcula(&mut e, "Ans÷2");
    let erro = e.resultado().as_ref().unwrap_err();
    assert!(erro.0.contains("Ans está vazio"), "{erro}");
    calcula(&mut e, "7");
    calcula(&mut e, "0,3^615");
    calcula(&mut e, "Ans×10^300");
    assert!(e.resultado().is_err());
    calcula(&mut e, "7");
    calcula(&mut e, "Ans+1");
    assert_eq!(
        comum::estado::em_texto(&e.resultado().as_ref().unwrap().resultado),
        "8"
    );
}

/// A conta restaurada leva o próprio Ans; a que não usa Ans deixa o atual.
#[test]
fn restaurar_devolve_o_ans_da_conta() {
    let mut e = Estado::novo(modos()).unwrap();
    let expr = e.modos().iter().position(|m| m.id() == "expr").unwrap();
    e.executa(Comando::EscolheModo(expr));
    let visor = |e: &Estado| comum::estado::em_texto(&e.resultado().as_ref().unwrap().resultado);
    for texto in ["5", "Ans×2", "100"] {
        e.executa(Comando::Limpa);
        digita(&mut e, texto);
        e.executa(Comando::Iguala);
    }
    e.executa(Comando::Restaura(1));
    assert_eq!(visor(&e), "10");
    digita(&mut e, "+1");
    assert_eq!(visor(&e), "11");
    e.executa(Comando::Restaura(0));
    assert_eq!(visor(&e), "100");
    e.executa(Comando::Limpa);
    digita(&mut e, "Ans");
    assert_eq!(visor(&e), "5");
}

// --- Gráfico, opções e extras ---

/// Malhas e retângulos cheios pintados nesta cor, dentro do painel.
fn pintados(b: &mut Bancada, cor: eframe::egui::Color32) -> Vec<Rect> {
    b.assenta();
    let saida = b.quadro(vec![]);
    let achados = saida.shapes.iter().filter_map(|f| match &f.shape {
        Shape::Mesh(m) if m.vertices.first().is_some_and(|v| v.color == cor) => {
            Some(m.calc_bounds())
        }
        Shape::Rect(r) if r.fill == cor => Some(r.rect),
        _ => None,
    });
    let achados = achados.filter(|r| r.left() >= 400.0).collect();
    saida.drop_without_applying_deltas();
    achados
}

#[test]
fn todo_grafico_desenha_e_cabe() {
    for tamanho in [vec2(800.0, 800.0), vec2(680.0, 560.0), vec2(400.0, 800.0)] {
        for t in FORMAS.iter().filter(|t| t.acao == Acao::Escolhe) {
            let mut b = Bancada::nova(vec![Box::new(Grafica)]);
            b.tamanho = tamanho;
            b.assenta();
            b.clica(t.nome);
            let caso = format!("{} em {tamanho:?}", t.id);
            confere_vazamento(&mut b, &caso);
            let saida = b.quadro(vec![]);
            for f in &saida.shapes {
                let r = f.shape.visual_bounding_rect();
                let finito = r.min.x.is_finite() && r.max.x.is_finite() && r.max.y.is_finite();
                assert!(finito || !r.is_positive(), "{caso}: {:?}", f.shape);
            }
            saida.drop_without_applying_deltas();
        }
    }
}

#[test]
fn regiao_do_evento_tem_o_lugar_e_a_area_certos() {
    let mut b = Bancada::grafica("sino");
    let cor = tema::CLARO.destaque;
    let maior = |b: &mut Bancada| {
        let todos = pintados(b, cor);
        todos
            .into_iter()
            .max_by(|a, b| a.area().total_cmp(&b.area()))
            .unwrap()
    };
    // x de −4 a 4 em 360 pontos: o evento x > 1 começa em 5/8 da largura.
    let r = maior(&mut b);
    assert!(
        (r.left() - (420.0 + 360.0 * 5.0 / 8.0)).abs() < 1.0,
        "{r:?}"
    );
    assert!((r.right() - 780.0).abs() < 1.0, "{r:?}");
    b.clica("≤");
    let r = maior(&mut b);
    assert!((r.left() - 420.0).abs() < 1.0, "{r:?}");

    // Côncava: a malha cobre a soma dos trapézios, e não o casco convexo.
    let pontos = [(0.0, 0.0), (10.0, 9.0), (20.0, 10.0)].map(|(x, y)| pos2(x, y));
    let malha = crate::grafico::sob_a_curva(&pontos, 10.0, cor);
    let area: f32 = malha
        .triangles()
        .map(|t| {
            let [a, b, c] = t.map(|i| malha.vertices[i as usize].pos);
            ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)).abs() / 2.0
        })
        .sum();
    assert!((area - 60.0).abs() < 1e-3, "{area}");
}

#[test]
fn barras_separam_o_evento_e_nao_se_encostam() {
    for (tecla, fora, dentro) in [("barras", 9, 4), ("muitas", 70, 51)] {
        let mut b = Bancada::grafica(tecla);
        let cinzas = pintados(&mut b, tema::CLARO.barra);
        assert_eq!(cinzas.len(), fora, "{tecla}");
        let mut acesas = pintados(&mut b, tema::CLARO.destaque);
        // O traço da aba acesa tem a mesma cor.
        acesas.retain(|r| r.top() > 60.0);
        assert_eq!(acesas.len(), dentro, "{tecla}");
        let mut todas = [cinzas, acesas].concat();
        todas.sort_by(|a, b| a.left().total_cmp(&b.left()));
        assert!(todas.iter().all(|r| r.width() >= 1.0));
        assert!(todas.windows(2).all(|p| p[0].right() < p[1].left()));
        assert!(todas[0].left() >= 420.0 && todas[todas.len() - 1].right() <= 780.0);
    }
}

#[test]
fn marcas_do_eixo_sao_redondas() {
    use comum::eixo::Eixo;
    let marcas = |de: f64, ate: f64, inteiros| {
        let eixo = Eixo::novo([de, ate].into_iter()).unwrap();
        let textos = eixo.marcas(inteiros, |_| true).into_iter().map(|m| m.1);
        textos.collect::<Vec<_>>().join(" ")
    };
    assert_eq!(marcas(-4.0, 4.0, false), "−4 −2 0 2 4");
    assert_eq!(marcas(0.0, 1.0, false), "0 0,2 0,4 0,6 0,8 1");
    assert_eq!(marcas(-0.5, 3.5, true), "0 1 2 3");
    assert_eq!(marcas(4.5, 5.5, true), "5");
    assert_eq!(marcas(-0.5, 120.5, true), "0 50 100");
    assert_eq!(
        marcas(1e6, 1e6 + 0.004, false),
        "1000000 1000000,001 1000000,002 1000000,003 1000000,004"
    );
    assert_eq!(marcas(0.0, 4e9, false), "0 1e9 2e9 3e9 4e9");
    for (de, ate) in [
        (1e300, 1.1e300),
        (-1e308, 1e308),
        (1e16, 1e16 + 2.0),
        (0.0, 5e-324),
        (0.0, 1e-307),
    ] {
        let eixo = Eixo::novo([de, ate].into_iter()).unwrap();
        for inteiros in [false, true] {
            assert!(eixo.marcas(inteiros, |_| true).len() <= 20);
            assert!(eixo.marcas(inteiros, |_| false).len() <= 1);
        }
        assert!((0.0..=1.0).contains(&eixo.fracao(de)));
    }
    assert!(Eixo::novo([].into_iter()).is_none());
}

#[test]
fn aba_grafico_vem_primeiro_e_some_sem_grafico() {
    let abas = |b: &Bancada| -> Vec<Comando> {
        let botoes = b.app.botoes.iter().filter(|x| x.grupo == Grupo::Abas);
        botoes.map(|x| x.comando).collect()
    };
    let mut b = Bancada::grafica("sino");
    let todas = [Aba::Grafico, Aba::Passos, Aba::Historico].map(Comando::MostraAba);
    assert_eq!(abas(&b), todas);
    assert_eq!(b.app.estado.aba(), Aba::Grafico);
    b.clica("sem");
    assert_eq!(abas(&b), todas[1..]);
    b.clica("sino");
    // Com erro, a aba fica e mostra a mensagem no lugar do gráfico.
    b.aperta(Key::Delete);
    b.assenta();
    assert_eq!(abas(&b), todas);
    let saida = b.quadro(vec![]);
    let no_painel = textos(&saida.shapes)
        .into_iter()
        .any(|(t, r, _)| r.left() > 400.0 && t.starts_with("A probabilidade da interseção"));
    saida.drop_without_applying_deltas();
    assert!(no_painel);
}

#[test]
fn grafico_tem_nome_para_leitor_de_tela() {
    let mut b = Bancada::grafica("sino");
    let saida = b.quadro(vec![]);
    let arvore = saida.platform_output.accesskit_update.clone().unwrap();
    saida.drop_without_applying_deltas();
    let imagens = arvore
        .nodes
        .iter()
        .filter(|(_, no)| no.role() == Role::Image);
    let nomes: Vec<_> = imagens.filter_map(|(_, no)| no.label()).collect();
    assert!(nomes.contains(&"Gráfico: P(X > 1), X ~ χ²(1)"), "{nomes:?}");
}

#[test]
fn opcao_e_extras_no_teclado_da_tela() {
    let acesos = |b: &Bancada| -> Vec<String> {
        let botoes = b.app.botoes.iter().filter(|x| x.marcado);
        let teclas = botoes.filter(|x| matches!(x.grupo, Grupo::Funcoes | Grupo::Teclado));
        teclas.map(|x| x.nome.clone()).collect()
    };
    let mut b = Bancada::grafica("sino");
    assert_eq!(acesos(&b), ["sino", ">"], "a conta e a opção");
    assert!(
        b.app
            .botoes
            .iter()
            .all(|x| x.comando != Comando::UsaMemoria)
    );
    b.clica("1−P");
    assert_eq!(acesos(&b), ["sino", "≤"]);
    b.vai_ate(Grupo::Teclado, "4", Key::ArrowDown);
    b.vai_ate(Grupo::Teclado, "P→x", Key::ArrowRight);
    b.aperta(Key::Enter);
    b.assenta();
    assert_eq!(acesos(&b), ["sino", ">", "P→x"]);
    assert_eq!(b.com_foco().grupo, Grupo::Campos, "volta ao campo");
    assert!(b.app.botoes.iter().all(|x| x.nome != "1−P"), "apagada");
}

/// Quatro linhas de função e quatro campos: o visor fica com o que precisa.
#[test]
fn vinte_teclas_nao_espremem_o_visor() {
    let b = Bancada::grafica("sino");
    let area = Rect::from_min_size(pos2(0.0, tema::BARRA), vec2(400.0, 800.0 - tema::BARRA));
    let partes = crate::teclado::divide(&b.app.estado, area);
    // O modo falso tem 13 teclas, três linhas; a quarta tira mais uma.
    let visor = partes.visor.height() - tema::FUNCAO;
    assert!(visor >= tema::VISOR_MINIMO, "{visor}");
}

/// Posição da tecla com este rótulo entre as extras ou as funções do modo.
fn rotulada(teclas: &[Tecla], rotulo: &str) -> usize {
    let achada = teclas.iter().position(|t| t.rotulo == rotulo);
    achada.unwrap_or_else(|| panic!("sem tecla {rotulo}"))
}

#[test]
fn probabilidade_do_visor_ao_historico() {
    let mut b = Bancada::nova(modos());
    let e = &mut b.app.estado;
    let linha = |e: &Estado| e.resultado().as_ref().unwrap().linha.clone();
    let abertura = "P(X > 1,96), X ~ N(0; 1)";
    assert_eq!(e.modo().id(), "prob", "é o primeiro do menu");
    assert_eq!(linha(e), abertura);
    let visor = comum::estado::em_texto(&e.resultado().as_ref().unwrap().resultado);
    // Q(1,96) = 0,0249978951482…, com os dez algarismos do visor.
    assert_eq!(visor, "0,02499789515");
    assert_eq!(e.aba(), Aba::Grafico);
    e.executa(Comando::Iguala);

    let (funcoes, extras) = (e.modo().teclas(), e.modo().extras());
    let complemento = Comando::Extra(rotulada(extras, "1−P"));
    let inverso = rotulada(extras, "P→x");
    e.executa(complemento);
    assert!(linha(e).starts_with("P(X ≤ 1,96)"), "{}", linha(e));
    assert!(e.acesa(&funcoes[rotulada(funcoes, "≤")]));
    e.executa(Comando::Extra(inverso));
    assert!(e.acesa(&extras[inverso]));
    e.executa(Comando::Extra(inverso));
    assert!(!e.acesa(&extras[inverso]));
    e.executa(Comando::Funcao(rotulada(funcoes, "a…b")));
    assert!(!e.disponivel(complemento));
    e.executa(Comando::Restaura(0));
    assert_eq!(linha(e), abertura, "volta com a opção");
}

/// Parâmetros e a (ou p) no limite do que cabe digitar.
const EXTREMOS: [(&str, &str); 16] = [
    ("N", "-99999999999;1234567,8901;-99990000000"),
    ("t", "0,1;99999999999"),
    ("t", "1000000;-0,000000001"),
    ("Q", "1000000;999999,99999"),
    ("F", "0,1;0,1;0,0000000001"),
    ("U", "-99999999999;999999999999;-12345678901"),
    ("E", "0,0000000001;123456789012"),
    ("G", "0,1;999999999999;0,0000000001"),
    ("B", "0,1;0,1;0,9999999999"),
    ("L", "-50;5;0,0000000001"),
    ("W", "1000;999999999999;999000000000"),
    ("Bin", "1000000;0,0000000001;0"),
    ("P", "1000000;1000123"),
    ("Geo", "0,000001;1234567"),
    ("BN", "1000;0,9999999999;1000"),
    ("H", "1000000;500000;500000;250000"),
];

/// Os campos do modo, na ordem, um a um pelo teclado.
fn preenche(e: &mut Estado, tecla: &str, evento: &str, valores: &str) {
    for id in [tecla, evento] {
        let i = e.modo().teclas().iter().position(|t| t.id == id).unwrap();
        e.executa(Comando::Funcao(i));
    }
    for (i, valor) in valores.split(';').enumerate() {
        e.executa(Comando::Campo(i));
        e.executa(Comando::Limpa);
        digita(e, valor);
    }
}

/// Todas as distribuições com números compridos: nada vaza, o gráfico fica no
/// plano e o evento aparece quando há o que mostrar.
#[test]
fn probabilidade_com_numeros_extremos_cabe() {
    let mut b = Bancada::nova(modos());
    for (i, (tecla, valores)) in EXTREMOS.into_iter().enumerate() {
        let evento = [">", "<="][i % 2];
        preenche(&mut b.app.estado, tecla, evento, valores);
        let caso = format!("{tecla} {evento} {valores}");
        let resultado = b.app.estado.resultado();
        assert!(resultado.is_ok(), "{caso}: {resultado:?}");
        let ha_evento = match &resultado.as_ref().unwrap().grafico {
            Some(Grafico::Curva { destaque, .. }) => destaque.len() > 1,
            Some(Grafico::Barras { destaque, .. }) => destaque.iter().any(|p| p.1 > 0.0),
            outro => panic!("{caso}: {outro:?}"),
        };
        confere_vazamento(&mut b, &caso);
        let mut regiao = pintados(&mut b, tema::CLARO.destaque);
        // O traço da aba acesa tem a mesma cor.
        regiao.retain(|r| r.top() > 60.0);
        assert_eq!(!regiao.is_empty(), ha_evento, "{caso}");
        assert!(
            regiao
                .iter()
                .all(|r| r.left() >= 419.0 && r.right() <= 781.0),
            "{caso}: {regiao:?}"
        );
    }
}

#[test]
fn tabela_na_janela() {
    let mut b = Bancada::no_modo("va");
    b.escreve("2");
    b.aperta(Key::Enter);
    b.escreve("0,5");
    b.aperta(Key::Enter);
    b.assenta();
    assert_eq!(b.app.estado.tabela(), [["2", "0,5"]]);
    assert_eq!(b.com_foco().comando, Comando::Campo(0));
    b.escreve("4");
    b.clica("Próximo campo");
    b.escreve("0,5");
    b.clica("Incluir na tabela");
    assert_eq!(b.visor(), "3");
    // Apertar a linha a devolve aos campos, e o foco vai junto.
    b.clica("Corrigir 2, 0,5");
    b.assenta();
    assert_eq!((b.valor(), b.app.estado.tabela().len()), ("2", 1));
    assert_eq!(b.com_foco().comando, Comando::Campo(0));
    // Outra linha em seguida: a primeira volta à tabela.
    b.clica("Corrigir 4, 0,5");
    b.assenta();
    assert_eq!(b.valor(), "4");
    assert_eq!(b.app.estado.tabela(), [["2", "0,5"]]);
    b.clica("Tirar a última linha");
    assert!(b.app.estado.tabela().is_empty());
    assert!(b.app.botoes.iter().all(|r| r.nome != "Limpar tabela"));
}
