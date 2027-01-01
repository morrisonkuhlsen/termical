//! Sequências sorteadas de comandos sobre os modos de verdade, e o eixo com
//! faixas extremas.

#![allow(clippy::unwrap_used, clippy::panic)]

use nucleo::formato::ler_numero;
use nucleo::idioma::{Idioma, usar};
use nucleo::modo::{Acao, Entrada, Resultado, TipoCampo, modos};

use crate::eixo::{Eixo, finitos, menor_vao, topo};
use crate::estado::{Aba, Comando, Estado, em_texto};

/// Xorshift: o mesmo sorteio em toda execução.
struct Sorteio(u64);

impl Sorteio {
    fn ate(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % n as u64) as usize
    }
}

fn comando(s: &mut Sorteio) -> Comando {
    match s.ate(44) {
        0..=11 => {
            let c = b"0123456789,.-(+e"[s.ate(16)];
            Comando::Digita(char::from(c))
        }
        12 | 13 => Comando::Apaga,
        14 => Comando::Limpa,
        15 | 16 => Comando::TrocaSinal,
        17 => Comando::CampoAnterior,
        18 | 19 => Comando::ProximoCampo,
        20 => Comando::GuardaMemoria,
        21 | 22 => Comando::UsaMemoria,
        23..=25 => Comando::Iguala,
        26 => Comando::Campo(s.ate(6)),
        27..=30 => Comando::Funcao(s.ate(24)),
        31 | 32 => Comando::Extra(s.ate(4)),
        33 => Comando::EscolheModo(s.ate(6)),
        34 | 35 => {
            Comando::MostraAba([Aba::Grafico, Aba::Passos, Aba::Historico, Aba::Valores][s.ate(4)])
        }
        36 | 37 => Comando::Restaura(s.ate(14)),
        39 | 40 => Comando::Tira(s.ate(6)),
        41 => Comando::Edita(s.ate(6)),
        42 if s.ate(4) == 0 => Comando::LimpaTabela,
        38 => [
            Comando::AlternaMenu,
            Comando::AlternaTema,
            Comando::AlternaPainel,
        ][s.ate(3)],
        _ if s.ate(20) == 0 => Comando::LimpaHistorico,
        _ => Comando::ProximoCampo,
    }
}

/// Tudo o que a tela mostra.
fn retrato(e: &Estado) -> String {
    let valores: Vec<&str> = (0..e.campos().len()).map(|i| e.valor(i)).collect();
    let teclas = e.modo().teclas().iter().chain(e.modo().extras());
    let acesas: Vec<&str> = teclas.filter(|t| e.acesa(t)).map(|t| t.id).collect();
    format!(
        "{} {} {valores:?} {acesas:?} {:?} {:?} {:?} {:?} {} {} {:?} {:?} {:?}",
        e.atual(),
        e.ativo(),
        e.memoria(),
        e.historico(),
        e.resultado(),
        e.aba(),
        e.menu,
        e.painel,
        e.escuro,
        e.com_grafico(),
        e.tabela(),
    )
}

/// A conta refeita do zero com o que está nos campos. `None` nos modos em que o
/// Ans também conta.
fn refeita(e: &Estado) -> Option<Entrada> {
    if e.modo().id() != "prob" {
        return None;
    }
    let acesa = |id: &str| {
        let mut teclas = e.modo().teclas().iter().chain(e.modo().extras());
        teclas.any(|t| t.id == id && e.acesa(t))
    };
    let tecla = e
        .modo()
        .teclas()
        .iter()
        .find(|t| t.acao == Acao::Escolhe && e.acesa(t))
        .unwrap();
    let evento = ["<=", "<", ">=", ">", "in"]
        .into_iter()
        .find(|id| acesa(id))
        .unwrap();
    let quantil = if acesa("quantil") { "q" } else { "" };
    let campos = (0..e.campos().len()).map(|i| (e.campos()[i].id.clone(), e.valor(i).to_owned()));
    Some(Entrada {
        tecla: tecla.id.to_owned(),
        opcao: format!("{quantil}{evento}"),
        campos: campos.collect(),
        ..Entrada::default()
    })
}

fn sequencia(semente: u64, comandos: usize) {
    let mut s = Sorteio(semente);
    let mut e = Estado::novo(modos()).unwrap();
    // O que cada item do histórico tem de devolver: (linha, valores, acesas).
    let telas = |e: &Estado| {
        let valores: Vec<String> = (0..e.campos().len())
            .map(|i| e.valor(i).to_owned())
            .collect();
        let teclas = e.modo().teclas().iter().chain(e.modo().extras());
        let acesas: Vec<&str> = teclas.filter(|t| e.acesa(t)).map(|t| t.id).collect();
        (e.atual(), valores, acesas)
    };
    // As linhas da tabela e a que está nos campos.
    let linhas_ao_todo = |e: &Estado| {
        let nos_campos = (0..e.colunas()).any(|i| !e.valor(i).is_empty());
        e.tabela().len() + usize::from(nos_campos)
    };
    let mut guardadas = Vec::new();
    for passo in 0..comandos {
        let c = comando(&mut s);
        let contexto = format!("semente {semente}, comando {passo}: {c:?}");
        let podia = e.disponivel(c);
        let antes = retrato(&e);
        let memoria = e.memoria();
        let historico = e.historico().clone();
        let linhas = e.tabela().len();
        let ao_todo = linhas_ao_todo(&e);
        let com_exemplo = e.com_exemplo();
        e.executa(c);
        if !podia {
            assert_eq!(retrato(&e), antes, "tecla apagada mudou algo, {contexto}");
        }
        assert!(
            e.campos().is_empty() || e.ativo() < e.campos().len(),
            "{contexto}"
        );
        match e.resultado() {
            Ok(saida) => {
                assert_eq!(e.com_grafico(), saida.grafico.is_some(), "{contexto}");
            }
            Err(erro) => assert!(!erro.0.is_empty(), "{contexto}"),
        }
        assert!(e.aba() != Aba::Grafico || e.com_grafico(), "{contexto}");
        assert_eq!(
            e.disponivel(Comando::MostraAba(Aba::Grafico)),
            e.com_grafico()
        );
        if let Some(entrada) = refeita(&e) {
            assert_eq!(e.modo().calcular(&entrada), *e.resultado(), "{contexto}");
        }
        match c {
            // Com tabela, `=` inclui uma linha ou nenhuma, e nada vai ao histórico.
            Comando::Iguala if e.tem_tabela() => {
                assert_eq!(*e.historico(), historico, "{contexto}");
                let agora = e.tabela().len();
                let incluiu = if com_exemplo { 1 } else { linhas + 1 };
                assert!(agora == linhas || agora == incluiu, "{contexto}");
            }
            Comando::Tira(_) if podia => {
                assert_eq!(e.tabela().len(), linhas - 1, "{contexto}");
            }
            // Corrigir passa linhas de um lugar a outro: nenhuma some.
            Comando::Edita(_) if podia => {
                assert_eq!(linhas_ao_todo(&e), ao_todo, "{contexto}");
            }
            Comando::Iguala if podia && e.resultado().is_ok() => {
                let saida = e.resultado().as_ref().unwrap();
                let novo = &e.historico()[0];
                assert_eq!(novo.linha, saida.linha, "{contexto}");
                assert_eq!(novo.resultado, em_texto(&saida.resultado), "{contexto}");
                let chave = (novo.linha.clone(), novo.resultado.clone());
                guardadas.retain(|(outra, _)| *outra != chave);
                guardadas.push((chave, telas(&e)));
            }
            Comando::Restaura(i) if podia => {
                let item = &e.historico()[i];
                let chave = (item.linha.clone(), item.resultado.clone());
                let (_, tela) = guardadas.iter().find(|(k, _)| *k == chave).unwrap();
                assert_eq!(telas(&e), *tela, "{contexto}");
                let saida = e.resultado().as_ref().unwrap();
                assert_eq!(chave.0, saida.linha, "{contexto}");
                assert_eq!(chave.1, em_texto(&saida.resultado), "{contexto}");
            }
            Comando::UsaMemoria if podia && e.campos()[e.ativo()].tipo == TipoCampo::Numero => {
                let lido = ler_numero("x", e.valor(e.ativo())).unwrap();
                assert_eq!(Some(lido), memoria, "{contexto}");
            }
            Comando::GuardaMemoria if podia => {
                let Ok(saida) = e.resultado() else {
                    panic!("guardou um erro, {contexto}");
                };
                let Resultado::Numero { valor, .. } = saida.resultado else {
                    panic!("guardou o que não é número, {contexto}");
                };
                assert_eq!(e.memoria(), valor, "{contexto}");
            }
            _ => {}
        }
    }
}

#[test]
fn comandos_sorteados_mantem_o_estado_coerente() {
    for semente in 1..=60 {
        usar(if semente % 4 == 0 {
            Idioma::Ingles
        } else {
            Idioma::Portugues
        });
        sequencia(semente, 250);
    }
}

/// Com erro na tela a aba do gráfico fica; numa conta sem gráfico, some.
#[test]
fn aba_do_grafico_some_e_volta() {
    let mut e = Estado::novo(modos()).unwrap();
    let modo = |id| modos().iter().position(|m| m.id() == id).unwrap();
    assert_eq!((e.aba(), e.com_grafico()), (Aba::Grafico, true));
    e.executa(Comando::Limpa);
    assert!(e.resultado().is_err());
    assert_eq!((e.aba(), e.com_grafico()), (Aba::Grafico, true));
    e.executa(Comando::EscolheModo(modo("cont")));
    assert_eq!((e.aba(), e.com_grafico()), (Aba::Passos, false));
    // De volta a um modo com erro: ainda não há o que mostrar.
    e.executa(Comando::EscolheModo(modo("prob")));
    assert!(e.resultado().is_err());
    assert_eq!((e.aba(), e.com_grafico()), (Aba::Passos, false));
    e.executa(Comando::Digita('2'));
    assert!(e.resultado().is_ok());
    assert_eq!((e.aba(), e.com_grafico()), (Aba::Grafico, true));
}

/// A lei não pode parecer igual ao resultado, nem sair `= <`.
#[test]
fn copia_de_probabilidade() {
    let copia = |valor: &str, extras: &[usize]| {
        let mut e = Estado::novo(modos()).unwrap();
        assert_eq!(e.modo().id(), "prob");
        for i in extras {
            e.executa(Comando::Extra(*i));
        }
        e.executa(Comando::Limpa);
        for c in valor.chars() {
            e.digita(c);
        }
        (e.copia().unwrap(), e.copia().unwrap())
    };
    usar(Idioma::Portugues);
    for (valor, extras, esperado) in [
        ("1,96", &[][..], "X ~ N(0; 1): P(X > 1,96) = {}"),
        ("1,96", &[0], "X ~ N(0; 1): P(X ≤ 1,96) = {}"),
        ("0,05", &[1], "X ~ N(0; 1): P(X > x) = 0,05; x = {}"),
        ("40", &[], "X ~ N(0; 1): P(X > 40) {}"),
    ] {
        let (resultado, conta) = copia(valor, extras);
        assert_eq!(conta, esperado.replace("{}", &resultado));
        assert_eq!(resultado.starts_with('<'), valor == "40", "{resultado}");
    }
    usar(Idioma::Ingles);
    let (resultado, conta) = copia("0.05", &[1]);
    assert_eq!(
        conta,
        format!("X ~ N(0, 1): P(X > x) = 0.05, x = {resultado}")
    );
}

/// O complemento de P(X ≤ x) = 0,9 é P(X > x) = 0,1, com o mesmo x.
#[test]
fn complemento_do_quantil_guarda_o_x() {
    usar(Idioma::Portugues);
    let (compl, quantil) = (Comando::Extra(0), Comando::Extra(1));
    let x = |e: &Estado| em_texto(&e.resultado().as_ref().unwrap().resultado);
    let contas = modos()[0].teclas().iter();
    let contas = contas.filter(|t| t.acao == Acao::Escolhe).count();
    for conta in 0..contas {
        for (p, outra) in [
            ("0,1", "0,9"),
            ("0,025", "0,975"),
            ("0,5", "0,5"),
            ("0,3333333333", "0,6666666667"),
            ("0,0000001", "0,9999999"),
            ("0,9999999999", "1e−10"),
        ] {
            let mut e = Estado::novo(modos()).unwrap();
            e.executa(Comando::Funcao(conta));
            e.executa(quantil);
            for c in p.chars() {
                e.digita(c);
            }
            let (antes, campo) = (x(&e), e.campos()[e.ativo()].id.clone());
            e.executa(compl);
            assert_ne!(e.campos()[e.ativo()].id, campo);
            assert_eq!(e.valor(e.ativo()), outra, "conta {conta}, {p}");
            assert_eq!(x(&e), antes, "conta {conta}, {p}");
            e.executa(compl);
            let volta = ler_numero("p", e.valor(e.ativo()));
            assert_eq!(volta, ler_numero("p", p));
            assert_eq!(x(&e), antes, "conta {conta}, {p}, ida e volta");
        }
    }
    // 1 − 1e−20 não cabe num f64: a tecla apaga em vez de mudar o x.
    let mut e = Estado::novo(modos()).unwrap();
    let modo = |id| modos().iter().position(|m| m.id() == id).unwrap();
    e.executa(Comando::EscolheModo(modo("expr")));
    e.executa(Comando::Limpa);
    for c in "10^(-20)".chars() {
        e.digita(c);
    }
    e.executa(Comando::GuardaMemoria);
    e.executa(Comando::EscolheModo(modo("prob")));
    e.executa(quantil);
    e.executa(Comando::UsaMemoria);
    let antes = x(&e);
    assert!(!e.disponivel(compl), "{}", e.valor(e.ativo()));
    e.executa(compl);
    assert_eq!(x(&e), antes);
    // Campo sem probabilidade: a tecla ainda troca de cauda.
    e.executa(Comando::Limpa);
    e.digita('0');
    assert!(e.resultado().is_err() && e.disponivel(compl));
}

/// Uma acumulada vai à memória, volta como quantil e troca de cauda: mesmo k.
#[test]
fn complemento_de_acumulada_da_memoria_guarda_o_k() {
    usar(Idioma::Portugues);
    let (compl, quantil) = (Comando::Extra(0), Comando::Extra(1));
    let x = |e: &Estado| em_texto(&e.resultado().as_ref().unwrap().resultado);
    let mut trocas = 0;
    for id in ["Bin", "P", "Geo", "BN", "H"] {
        let teclas = modos()[0].teclas().iter();
        let conta = teclas.clone().position(|t| t.id == id).unwrap();
        for (a, abaixo) in (0..40).flat_map(|a| [(a, false), (a, true)]) {
            let mut e = Estado::novo(modos()).unwrap();
            e.executa(Comando::Funcao(conta));
            if abaixo {
                e.executa(compl);
            }
            for c in a.to_string().chars() {
                e.digita(c);
            }
            e.executa(Comando::GuardaMemoria);
            e.executa(quantil);
            e.executa(Comando::UsaMemoria);
            // P = 0 ou 1 não é pergunta para o quantil.
            if e.resultado().is_err() || !e.disponivel(compl) {
                continue;
            }
            let antes = x(&e);
            for _ in 0..4 {
                e.executa(compl);
                assert_eq!(x(&e), antes, "{id}, {a}, abaixo: {abaixo}");
            }
            trocas += 1;
        }
    }
    assert!(trocas > 150, "{trocas}");
}

/// Um inteiro enorme e um número com expoente, vindos de outros modos.
#[test]
fn memoria_de_outro_modo_num_campo_de_probabilidade() {
    let mut e = Estado::novo(modos()).unwrap();
    let modo = |id| modos().iter().position(|m| m.id() == id).unwrap();
    for (conta, trecho) in [
        ("2^70", "1,18059162071741e21"),
        ("exp(−40)", "4,24835425529159e−18"),
    ] {
        e.executa(Comando::EscolheModo(modo("expr")));
        e.executa(Comando::Limpa);
        for c in conta.chars() {
            e.digita(c);
        }
        e.executa(Comando::GuardaMemoria);
        e.executa(Comando::EscolheModo(modo("prob")));
        e.executa(Comando::UsaMemoria);
        let linha = &e.resultado().as_ref().unwrap().linha;
        assert!(linha.contains(trecho), "{conta}: {linha}");
        assert_eq!(ler_numero("a", e.valor(e.ativo())).ok(), e.memoria());
    }
}

/// Fim com vírgula, sinais repetidos e milhares de caracteres.
#[test]
fn digitacao_estranha_nao_quebra() {
    for (texto, esperado) in [
        ("5,", "5,"),
        ("--5", "−5"),
        ("5-3", "53"),
        ("..5", "0,5"),
        ("1,,2", "1,2"),
        ("1\t2 3", "123"),
        ("007", "7"),
        ("-007", "−7"),
        (" ", "1,96"),
    ] {
        let mut e = Estado::novo(modos()).unwrap();
        for c in texto.chars() {
            e.digita(c);
        }
        assert_eq!(e.valor(e.ativo()), esperado, "{texto:?}");
        assert!(e.resultado().is_ok(), "{texto:?}");
    }
    let mut e = Estado::novo(modos()).unwrap();
    for c in "9".repeat(5000).chars() {
        e.digita(c);
    }
    assert_eq!(e.valor(e.ativo()), "9".repeat(12));
    assert!(e.resultado().is_ok());
}

// -------------------------------------------------------------------- eixo

#[test]
fn eixo_com_faixas_extremas() {
    for (de, ate) in [
        (0.0, 0.0),
        (1e300, 1e300),
        (-1e300, 1e300),
        (-f64::MAX, f64::MAX),
        (0.0, 5e-324),
        (0.0, 1e-300),
        (1e100, 1.000_000_000_1e100),
        (-1e-100, 1e-100),
        (999_999.0, 1_000_001.0),
        (1e15, 1e15 + 1.0),
        (-0.0, 1.0),
    ] {
        for so_inteiros in [false, true] {
            let contexto = format!("{de:e} a {ate:e}, inteiros {so_inteiros}");
            let eixo = Eixo::novo([de, ate].into_iter()).unwrap();
            for x in [de, f64::midpoint(de, ate), ate, f64::MAX, -f64::MAX] {
                let f = eixo.fracao(x);
                assert!((0.0..=1.0).contains(&f), "{contexto}: {x:e} em {f}");
            }
            assert!(eixo.fracao(de) <= eixo.fracao(ate), "{contexto}");
            for cabem in [2, 5, 1000] {
                let marcas = eixo.marcas(so_inteiros, |m| m.len() <= cabem);
                assert!(marcas.len() <= cabem, "{contexto}: {marcas:?}");
                for (x, texto) in &marcas {
                    let lido = ler_numero("x", texto).unwrap();
                    assert!((lido - x).abs() <= 1e-9 * x.abs(), "{contexto}: {marcas:?}");
                    assert!(
                        !so_inteiros || lido.fract() == 0.0,
                        "{contexto}: {marcas:?}"
                    );
                }
                assert!(
                    marcas
                        .windows(2)
                        .all(|p| p[0].0 < p[1].0 && p[0].1 != p[1].1),
                    "{contexto}: {marcas:?}"
                );
            }
        }
    }
    assert_eq!(Eixo::novo(std::iter::empty()), None);
}

#[test]
fn apoio_do_grafico_com_nada_ou_um_ponto() {
    let ruins = [(f64::NAN, 1.0), (1.0, f64::INFINITY), (2.0, 3.0)];
    assert_eq!(finitos(&ruins), [(2.0, 3.0)]);
    assert_eq!(topo([].iter()), 1.0);
    assert_eq!(topo([(0.0, 0.0)].iter()), 1.0);
    assert_eq!(menor_vao([].into_iter()), 1.0);
    assert_eq!(menor_vao([7.0, 7.0].into_iter()), 1.0);
    assert_eq!(menor_vao([9.0, 1.0, 5.0].into_iter()), 4.0);
}

/// Restaurar traz de volta os campos daquela conta, e só eles.
#[test]
fn restaurar_nao_apaga_os_campos_de_outra_tecla() {
    let mut e = Estado::novo(modos()).unwrap();
    let tecla = |e: &Estado, id: &str| {
        let i = e.modo().teclas().iter().position(|t| t.id == id);
        Comando::Funcao(i.unwrap())
    };
    let (normal, t) = (tecla(&e, "N"), tecla(&e, "t"));
    e.executa(t);
    e.executa(Comando::Iguala);
    let antes = e.valor(e.ativo()).to_owned();
    e.executa(Comando::Digita('7'));
    e.executa(normal);
    e.executa(Comando::Campo(0));
    e.executa(Comando::Digita('8'));
    e.executa(Comando::Restaura(0));
    assert_eq!(e.valor(e.ativo()), antes);
    e.executa(normal);
    assert_eq!(e.valor(0), "8");
}

/// Aperta os caracteres e, em `=`, o `=`; em `>`, a seta para o campo seguinte.
fn digita_na_tabela(e: &mut Estado, texto: &str) {
    for c in texto.chars() {
        match c {
            '=' => e.executa(Comando::Iguala),
            '>' => e.executa(Comando::ProximoCampo),
            c => e.executa(Comando::Digita(c)),
        }
    }
}

fn visor(e: &Estado) -> String {
    match e.resultado() {
        Ok(saida) => em_texto(&saida.resultado),
        Err(erro) => erro.0.clone(),
    }
}

#[test]
fn tabela_se_monta_linha_a_linha() {
    let mut e = Estado::novo(modos()).unwrap();
    e.executa(Comando::EscolheModo(modo("va")));
    assert!(e.com_exemplo() && e.tabela().len() == 4);
    assert_eq!(visor(&e), "1,7");
    // Enter depois de x leva a P(x); depois de P(x), inclui e volta a x.
    digita_na_tabela(&mut e, "5=");
    assert_eq!((e.ativo(), e.tabela().len()), (1, 4));
    digita_na_tabela(&mut e, "0,4=");
    assert_eq!(
        e.tabela(),
        [["5", "0,4"]],
        "a primeira toma o lugar do exemplo"
    );
    assert_eq!((e.ativo(), e.valor(0), e.valor(1)), (0, "", ""));
    assert_eq!((e.aba(), e.com_exemplo()), (Aba::Valores, false));
    assert_eq!(visor(&e), "As P(x) somam 0,4: falta 0,6 para dar 1");
    digita_na_tabela(&mut e, "−10=0,6=");
    assert_eq!(visor(&e), "−4");
    assert!(e.historico().is_empty(), "o = inclui, e não guarda");
    // Linha recusada: diz por quê, não entra, e a próxima ação traz a conta.
    digita_na_tabela(&mut e, "1=1,5=");
    assert_eq!(visor(&e), "P(x) vai de 0 a 1, e a de x = 1 é 1,5");
    assert_eq!((e.tabela().len(), e.valor(1)), (2, "1,5"));
    e.executa(Comando::CampoAnterior);
    assert_eq!(visor(&e), "−4");
    // Tudo vazio também é recusa.
    e.executa(Comando::Limpa);
    e.executa(Comando::ProximoCampo);
    e.executa(Comando::Limpa);
    e.executa(Comando::Iguala);
    assert_eq!(visor(&e), "Preencha o campo “x”");
}

#[test]
fn tabela_se_corrige() {
    let mut e = Estado::novo(modos()).unwrap();
    e.executa(Comando::EscolheModo(modo("va")));
    e.executa(Comando::Edita(1));
    assert_eq!((e.valor(0), e.valor(1), e.ativo()), ("1", "0,3", 0));
    assert_eq!(e.tabela(), [["0", "0,1"], ["2", "0,4"], ["3", "0,2"]]);
    assert_eq!(visor(&e), "As P(x) somam 0,7: falta 0,3 para dar 1");
    e.executa(Comando::Iguala);
    assert_eq!(
        e.tabela()[3],
        ["1", "0,3"],
        "o exemplo mexido já é da pessoa"
    );
    assert_eq!(visor(&e), "1,7");
    let ultima = e.tira_a_ultima();
    assert_eq!(ultima, Comando::Tira(3));
    e.executa(ultima);
    assert_eq!(e.tabela().len(), 3);
    // A tabela fica quando se muda de conta ou de modo.
    e.executa(Comando::Funcao(2));
    e.executa(Comando::EscolheModo(modo("cont")));
    assert!(!e.tem_tabela() && e.tabela().is_empty());
    assert!(!e.disponivel(Comando::LimpaTabela) && !e.disponivel(Comando::Tira(0)));
    e.executa(Comando::EscolheModo(modo("va")));
    assert_eq!(e.tabela().len(), 3);
    e.executa(Comando::LimpaTabela);
    assert!(e.tabela().is_empty() && !e.disponivel(e.tira_a_ultima()));
    assert!(visor(&e).starts_with("A tabela está vazia"));
    digita_na_tabela(&mut e, "7=1=");
    assert_eq!(visor(&e), "0", "a variância de uma constante");
}

/// A linha que está nos campos não some quando se escolhe outra.
#[test]
fn corrigir_outra_linha_guarda_a_dos_campos() {
    let mut e = Estado::novo(modos()).unwrap();
    e.executa(Comando::EscolheModo(modo("va")));
    // Em correção: volta à tabela.
    e.executa(Comando::Edita(0));
    e.executa(Comando::Edita(2));
    assert_eq!((e.valor(0), e.valor(1), e.ativo()), ("3", "0,2", 0));
    assert_eq!(e.tabela(), [["1", "0,3"], ["2", "0,4"], ["0", "0,1"]]);
    e.executa(Comando::Iguala);
    assert_eq!(visor(&e), "1,7");
    // Nova: entra.
    digita_na_tabela(&mut e, "9>0");
    e.executa(Comando::Edita(0));
    assert_eq!((e.valor(0), e.tabela().len()), ("1", 4));
    assert_eq!(e.tabela()[3], ["9", "0"]);
    // Que não pode entrar: a troca é recusada, e nada muda.
    digita_na_tabela(&mut e, ">1,5");
    let antes = e.tabela().concat().join(" ");
    e.executa(Comando::Edita(0));
    assert_eq!(visor(&e), "P(x) vai de 0 a 1, e a de x = 1 é 1,5");
    assert_eq!((e.valor(0), e.valor(1)), ("1", "1,5"));
    assert_eq!(e.tabela().concat().join(" "), antes);
    // Pela metade, também.
    e.executa(Comando::Limpa);
    e.executa(Comando::Edita(0));
    assert_eq!(visor(&e), "Preencha o campo “P(x)”");
    assert_eq!(e.tabela().concat().join(" "), antes);
    // Limpar os campos é desistir da linha.
    e.executa(Comando::CampoAnterior);
    e.executa(Comando::Limpa);
    e.executa(Comando::Edita(0));
    assert_eq!((e.valor(0), e.tabela().len()), ("2", 3));
}

/// Com o exemplo à vista, a linha nova não o apaga: a escolhida é dele.
#[test]
fn corrigir_o_exemplo_com_uma_linha_nova_nos_campos() {
    let mut e = Estado::novo(modos()).unwrap();
    e.executa(Comando::EscolheModo(modo("va")));
    digita_na_tabela(&mut e, "5>0");
    e.executa(Comando::Edita(3));
    assert_eq!((e.valor(0), e.valor(1)), ("3", "0,2"));
    assert_eq!(e.tabela().len(), 4);
    assert_eq!(e.tabela()[3], ["5", "0"]);
}

#[test]
fn colar_lista_na_tabela() {
    let mut e = Estado::novo(modos()).unwrap();
    e.executa(Comando::EscolheModo(modo("va")));
    e.cola("x\tP(x)\n1\t0,25\n2\t0,75\n");
    assert_eq!(e.tabela(), [["1", "0,25"], ["2", "0,75"]]);
    assert_eq!((visor(&e), e.aba()), ("1,75".to_owned(), Aba::Valores));
    // Uma linha recusada não deixa entrar as outras.
    for texto in ["3 0,1\n4 1,5", "3 0,1 4", "3 0,1\n4 0.1", "a b"] {
        e.cola(texto);
        assert!(e.resultado().is_err(), "{texto}");
        assert_eq!(e.tabela().len(), 2, "{texto}");
    }
    // A mensagem sai na ação seguinte. Um número só vai para o campo, inteiro.
    e.cola("0,12345678901234567");
    assert_eq!(visor(&e), "1,75");
    assert_eq!(ler_numero("x", e.valor(0)), Ok(0.123_456_789_012_345_67));
    // Fora da tabela, dois números não se juntam num só.
    e.executa(Comando::EscolheModo(modo("cont")));
    let antes = e.valor(0).to_owned();
    e.cola("12 15");
    assert!(visor(&e).contains("um número só"));
    assert_eq!(e.valor(0), antes);
}

/// 1/3 pela memória chega arredondado e ainda assim soma 1.
#[test]
fn tabela_com_valores_da_memoria() {
    let mut e = Estado::novo(modos()).unwrap();
    e.executa(Comando::EscolheModo(modo("expr")));
    for c in "1÷3".chars() {
        e.executa(Comando::Digita(c));
    }
    e.executa(Comando::GuardaMemoria);
    e.executa(Comando::EscolheModo(modo("va")));
    for x in ["1", "2", "3"] {
        digita_na_tabela(&mut e, x);
        e.executa(Comando::ProximoCampo);
        e.executa(Comando::UsaMemoria);
        e.executa(Comando::Iguala);
    }
    assert_eq!(visor(&e), "2");
}

fn modo(id: &str) -> usize {
    modos().iter().position(|m| m.id() == id).unwrap()
}

/// Os limites nunca parecem iguais quando são diferentes.
#[test]
fn intervalo_estreito_ganha_algarismos() {
    for (de, ate, esperado) in [
        (
            48.697_762_301_395,
            55.302_237_698_605,
            "[48,69776; 55,30224]",
        ),
        (1_000_000.1, 1_000_000.3, "[1000000,1; 1000000,3]"),
        (-1_000_000.3, -1_000_000.1, "[−1000000,3; −1000000,1]"),
        (0.0, 0.25, "[0; 0,25]"),
        (0.0, 0.0, "[0; 0]"),
        (2.5, 2.5, "[2,5; 2,5]"),
    ] {
        assert_eq!(em_texto(&Resultado::Intervalo { de, ate }), esperado);
    }
}
