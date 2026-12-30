//! Contrato de todos os modos: qualquer texto, em qualquer campo de qualquer
//! tecla, dá uma saída limpa ou um erro que o usuário entende.

#![allow(clippy::unwrap_used, clippy::panic)]

use nucleo::modo::{Acao, Entrada, Erro, Grafico, Modo, Resultado, Saida, Tecla, TipoCampo, modos};

const TEXTOS: [&str; 34] = [
    "",
    " ",
    "\t",
    "0",
    "−0",
    "1",
    "2",
    "199",
    "200",
    "201",
    "999",
    "1000",
    "1001",
    "−1",
    "-1",
    "2,5",
    "2.5",
    "5,",
    ",5",
    ",",
    "+−1",
    "1e3",
    "1e999",
    "−1e999",
    "1e−999",
    "4294967296",
    "18446744073709551616",
    "NaN",
    "inf",
    "abc",
    "1\t2",
    "٣",
    "1\n",
    "👩‍🔬",
];

/// Nada de valor não finito nem de nome do Rust. O que o usuário digitou volta
/// entre aspas curvas e não conta.
fn conferir_texto(texto: &str, contexto: &str) {
    let mut fora_das_aspas = String::new();
    let mut dentro = false;
    for c in texto.chars() {
        match c {
            '“' => dentro = true,
            '”' => dentro = false,
            _ if !dentro => fora_das_aspas.push(c),
            _ => {}
        }
    }
    for palavra in fora_das_aspas.split(|c: char| !c.is_alphanumeric() && c != '_') {
        let proibida = [
            "nan",
            "inf",
            "infinity",
            "indefinido",
            "none",
            "err",
            "ok",
            "panic",
            "unwrap",
            "overflow",
            "parse",
            "invalid",
            "float",
            "f64",
            "u32",
            "u64",
            "i32",
            "usize",
            "string",
            "null",
            "error",
        ]
        .contains(&palavra.to_lowercase().as_str());
        assert!(!proibida, "“{palavra}” em {texto:?} ({contexto})");
    }
}

fn conferir_saida(saida: &Saida, contexto: &str) {
    assert!(!saida.linha.trim().is_empty(), "linha vazia ({contexto})");
    conferir_texto(&saida.linha, contexto);
    for passo in &saida.passos {
        assert!(
            !passo.titulo.is_empty() && !passo.conta.is_empty(),
            "{contexto}"
        );
        conferir_texto(&passo.titulo, contexto);
        conferir_texto(&passo.conta, contexto);
    }
    for (nome, valor) in &saida.fatos {
        assert!(!nome.is_empty() && !valor.is_empty(), "{contexto}");
        conferir_texto(nome, contexto);
        conferir_texto(valor, contexto);
    }
    if let Some(grafico) = &saida.grafico {
        conferir_grafico(grafico, contexto);
    }
    match &saida.resultado {
        Resultado::Numero { texto, valor } => {
            assert!(!texto.is_empty(), "{contexto}");
            assert!(
                !texto.contains('-'),
                "sinal do teclado em {texto} ({contexto})"
            );
            conferir_texto(texto, contexto);
            assert!(valor.is_none_or(f64::is_finite), "{valor:?} ({contexto})");
            assert!(
                valor.is_none_or(|v| v != 0.0 || v.is_sign_positive()),
                "−0 ({contexto})"
            );
        }
        Resultado::Intervalo { de, ate } => {
            assert!(de.is_finite() && ate.is_finite() && de <= ate, "{contexto}");
        }
        Resultado::Matriz(linhas) => {
            assert!(
                linhas.iter().all(|l| l.len() == linhas[0].len()),
                "{contexto}"
            );
            assert!(linhas.iter().flatten().all(|v| v.is_finite()), "{contexto}");
        }
        Resultado::Texto(texto) => conferir_texto(texto, contexto),
    }
}

/// As convenções escritas em [`Grafico`].
fn conferir_grafico(grafico: &Grafico, contexto: &str) {
    let em_ordem = |pontos: &[(f64, f64)], salto: f64| {
        assert!(
            pontos
                .iter()
                .all(|(x, y)| x.is_finite() && y.is_finite() && *y >= 0.0),
            "ponto não finito ou negativo ({contexto})"
        );
        assert!(
            pontos.windows(2).all(|p| p[1].0 - p[0].0 >= salto),
            "x fora de ordem ({contexto})"
        );
    };
    match grafico {
        Grafico::Curva { pontos, destaque } => {
            em_ordem(pontos, 0.0);
            em_ordem(destaque, 0.0);
            assert!(pontos.len() >= 2, "{contexto}");
            assert!(pontos.iter().any(|p| p.1 > 0.0), "curva nula ({contexto})");
            let (de, ate) = (pontos[0].0, pontos[pontos.len() - 1].0);
            assert!(de < ate, "{contexto}");
            assert!(
                destaque.iter().all(|p| (de..=ate).contains(&p.0)),
                "destaque fora da faixa ({contexto})"
            );
        }
        Grafico::Barras { barras, destaque } => {
            em_ordem(barras, 1.0);
            em_ordem(destaque, 1.0);
            let quantas = barras.len() + destaque.len();
            assert!((1..=121).contains(&quantas), "{quantas} ({contexto})");
            assert!(
                destaque.iter().all(|d| barras.iter().all(|b| b.0 != d.0)),
                "barra repetida ({contexto})"
            );
        }
        Grafico::Histograma {
            de,
            largura,
            contagens,
            media,
        } => {
            let ate = de + largura * contagens.len() as f64;
            assert!(de.is_finite() && ate.is_finite(), "{contexto}");
            assert!(*largura > 0.0 && de + largura > *de, "{contexto}");
            assert!(contagens.iter().any(|c| *c > 0), "{contexto}");
            assert!((*de..=ate).contains(media), "média fora ({contexto})");
        }
        Grafico::Dispersao { pontos, .. } => {
            assert!(pontos.iter().all(|p| p.0.is_finite() && p.1.is_finite()));
        }
    }
}

fn conferir(resultado: Result<Saida, Erro>, contexto: &str) {
    match resultado {
        Ok(saida) => conferir_saida(&saida, contexto),
        Err(Erro(mensagem)) => {
            assert!(
                mensagem.chars().count() > 10
                    && mensagem.starts_with(|c: char| c.is_uppercase() || "“√ΦnkaCAl".contains(c)),
                "mensagem {mensagem:?} ({contexto})"
            );
            assert!(!mensagem.ends_with('.'), "{mensagem:?}");
            conferir_texto(&mensagem, contexto);
        }
    }
}

/// Teclas que são uma conta; as de opção não têm campos próprios.
fn contas(modo: &dyn Modo) -> impl Iterator<Item = &'static Tecla> {
    modo.teclas().iter().filter(|t| t.acao != Acao::Opcao)
}

fn teclas_de_opcao(modo: &dyn Modo) -> impl Iterator<Item = &'static Tecla> {
    let todas = modo.teclas().iter().chain(modo.extras());
    todas.filter(|t| t.acao == Acao::Opcao)
}

/// Toda opção a que se chega apertando teclas, a partir da inicial.
fn opcoes(modo: &dyn Modo) -> Vec<&'static str> {
    let mut achadas = vec![modo.opcao_inicial()];
    let mut i = 0;
    while i < achadas.len() {
        for tecla in teclas_de_opcao(modo) {
            if let Some(nova) = modo.troca(tecla.id, achadas[i])
                && !achadas.contains(&nova)
            {
                achadas.push(nova);
            }
        }
        i += 1;
    }
    achadas
}

fn entrada(modo: &dyn Modo, tecla: &str, textos: &[&str]) -> Entrada {
    entrada_com_opcao(modo, tecla, "", textos)
}

fn entrada_com_opcao(modo: &dyn Modo, tecla: &str, opcao: &str, textos: &[&str]) -> Entrada {
    Entrada {
        tecla: tecla.to_owned(),
        opcao: opcao.to_owned(),
        campos: modo
            .campos(tecla, opcao)
            .into_iter()
            .zip(textos)
            .map(|(campo, texto)| (campo.id, (*texto).to_owned()))
            .collect(),
        lista: modo.exemplo().unwrap_or_default(),
        ..Entrada::default()
    }
}

/// Todas as combinações de textos de borda em até dois campos; com três, os
/// dois primeiros variam e o terceiro percorre alguns. Os modos com opções têm
/// contas demais para isso e ficam em [`bordas_em_toda_opcao`].
#[test]
fn bordas_em_toda_tecla() {
    for modo in modos() {
        if opcoes(&*modo).len() > 1 {
            continue;
        }
        for tecla in contas(&*modo) {
            let campos = modo.campos(tecla.id, "").len();
            let segundos: &[&str] = if campos > 1 { &TEXTOS } else { &["0"] };
            let terceiros: &[&str] = if campos > 2 {
                &["", "0", "1", "1000", "−1"]
            } else {
                &["0"]
            };
            for a in TEXTOS {
                for b in segundos {
                    for c in terceiros {
                        let textos = &[a, *b, *c][..campos.min(3)];
                        let contexto = format!("{} {} {textos:?}", modo.id(), tecla.id);
                        let entrada = entrada(&*modo, tecla.id, textos);
                        conferir(modo.calcular(&entrada), &contexto);
                        // Com tabela, os campos são a linha nova: a que entra
                        // tem de servir sozinha, com P(x) que some 1 ou não.
                        if modo.exemplo().is_some() {
                            match modo.inclui(&entrada) {
                                Ok(lista) => {
                                    let colunas = modo.colunas(tecla.id, "");
                                    assert_eq!(lista.split(' ').count(), colunas, "{contexto}");
                                    let nova = Entrada { lista, ..entrada };
                                    conferir(modo.calcular(&nova), &contexto);
                                }
                                Err(e) => conferir(Err(e), &contexto),
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Em cada conta e opção: cada texto em cada campo com os outros no padrão, o
/// mesmo texto em todos, e pares de textos escolhidos nos dois últimos campos.
fn bordas_das_opcoes(resto: usize, partes: usize) {
    const PARES: [&str; 5] = ["0", "1", "2,5", "−1", "1000"];
    for modo in modos() {
        let opcoes = opcoes(&*modo);
        if opcoes.len() == 1 {
            continue;
        }
        for (i, tecla) in contas(&*modo).enumerate() {
            if i % partes != resto {
                continue;
            }
            for opcao in &opcoes {
                let padroes: Vec<String> = modo
                    .campos(tecla.id, opcao)
                    .into_iter()
                    .map(|c| c.padrao)
                    .collect();
                let padroes: Vec<&str> = padroes.iter().map(String::as_str).collect();
                let mut casos = vec![padroes.clone()];
                for texto in TEXTOS {
                    casos.push(vec![texto; padroes.len()]);
                    for i in 0..padroes.len() {
                        let mut textos = padroes.clone();
                        textos[i] = texto;
                        casos.push(textos);
                    }
                }
                for a in PARES {
                    for b in PARES {
                        let mut textos = padroes.clone();
                        let n = textos.len();
                        textos[n - 2] = a;
                        textos[n - 1] = b;
                        casos.push(textos);
                    }
                }
                for textos in casos {
                    let contexto = format!("{} {} {opcao} {textos:?}", modo.id(), tecla.id);
                    let entrada = entrada_com_opcao(&*modo, tecla.id, opcao, &textos);
                    conferir(modo.calcular(&entrada), &contexto);
                }
            }
        }
    }
}

#[test]
fn bordas_em_toda_opcao_1() {
    bordas_das_opcoes(0, 4);
}

#[test]
fn bordas_em_toda_opcao_2() {
    bordas_das_opcoes(1, 4);
}

#[test]
fn bordas_em_toda_opcao_3() {
    bordas_das_opcoes(2, 4);
}

#[test]
fn bordas_em_toda_opcao_4() {
    bordas_das_opcoes(3, 4);
}

/// Toda opção abre com um resultado, tem os seus campos e acende uma tecla de
/// evento; a vazia e a desconhecida valem a inicial.
#[test]
fn contrato_das_opcoes() {
    for modo in modos() {
        let opcoes = opcoes(&*modo);
        assert!(modo.extras().len() <= 2);
        for tecla in contas(&*modo) {
            for opcao in &opcoes {
                let campos = modo.campos(tecla.id, opcao);
                let contexto = format!("{} {} {opcao}", modo.id(), tecla.id);
                assert!(
                    modo.campo_inicial(tecla.id, opcao) < campos.len(),
                    "{contexto}"
                );
                let padroes: Vec<&str> = campos.iter().map(|c| c.padrao.as_str()).collect();
                let entrada = entrada_com_opcao(&*modo, tecla.id, opcao, &padroes);
                let saida = modo.calcular(&entrada);
                assert!(saida.is_ok(), "{contexto}: {saida:?}");
            }
            let inicial = modo.opcao_inicial();
            for estranha in ["", "nada", "Q>"] {
                assert_eq!(
                    modo.campos(tecla.id, estranha),
                    modo.campos(tecla.id, inicial)
                );
            }
        }
        for opcao in opcoes.iter().filter(|o| !o.is_empty()) {
            let acesas = modo.teclas().iter().filter(|t| modo.acende(t.id, opcao));
            assert_eq!(acesas.count(), 1, "{opcao}");
        }
        assert_eq!(modo.troca("nada", modo.opcao_inicial()), None);
    }
}

#[test]
fn campo_faltando_repetido_ou_desconhecido() {
    for modo in modos() {
        for tecla in contas(&*modo) {
            let campos = modo.campos(tecla.id, "");
            // Com tabela, só a linha nova passa pela inclusão.
            let com_tabela = modo.exemplo().is_some();
            let lidos = if com_tabela {
                modo.colunas(tecla.id, "")
            } else {
                campos.len()
            };
            for falta in 0..lidos {
                let mut e = Entrada {
                    tecla: tecla.id.to_owned(),
                    campos: campos
                        .iter()
                        .map(|c| (c.id.clone(), c.padrao.clone()))
                        .collect(),
                    ..Entrada::default()
                };
                if com_tabela {
                    e.campos.iter_mut().for_each(|c| "1".clone_into(&mut c.1));
                    assert!(modo.inclui(&e).is_ok());
                }
                let calcular = |e: &Entrada| {
                    if com_tabela {
                        modo.inclui(e).map(|_| ())
                    } else {
                        modo.calcular(e).map(|_| ())
                    }
                };
                e.campos.remove(falta);
                let contexto = format!("{} {} sem o campo {falta}", modo.id(), tecla.id);
                let erro = calcular(&e).expect_err(&contexto);
                conferir(Err(erro), &contexto);
                // Um campo de outra tecla não atrapalha nem substitui.
                e.campos
                    .push(("campo que não existe".to_owned(), "x".to_owned()));
                assert!(calcular(&e).is_err(), "{contexto}");
            }
        }
    }
}

#[test]
fn tecla_que_nao_existe() {
    for modo in modos() {
        for tecla in ["", " ", "nada", "FAT", "fat ", "inf", "\u{0}"] {
            for campo in modo.campos(tecla, "") {
                assert!(!campo.id.is_empty());
            }
            let textos = ["5", "2", "1"];
            conferir(modo.calcular(&entrada(&*modo, tecla, &textos)), tecla);
            conferir(modo.calcular(&entrada(&*modo, tecla, &[])), tecla);
        }
    }
}

/// Lista e Ans que o modo não usa não mudam o resultado nem quebram.
#[test]
fn ans_e_lista_estranhos() {
    for modo in modos() {
        for tecla in contas(&*modo) {
            let padroes: Vec<String> = modo
                .campos(tecla.id, "")
                .into_iter()
                .map(|c| c.padrao)
                .collect();
            let padroes: Vec<&str> = padroes.iter().map(String::as_str).collect();
            let limpa = entrada(&*modo, tecla.id, &padroes);
            let esperado = modo.calcular(&limpa).unwrap();
            for ans in [f64::NAN, f64::INFINITY, -0.0, f64::MAX, 5e-324] {
                let suja = Entrada {
                    ans: Some(ans),
                    lista: modo.exemplo().unwrap_or("NaN; inf\t\u{0}".to_owned()),
                    ..limpa.clone()
                };
                assert_eq!(modo.calcular(&suja).as_ref(), Ok(&esperado), "{}", tecla.id);
            }
        }
    }
}

#[test]
fn descricao_dos_modos_e_das_teclas() {
    for modo in modos() {
        for texto in [modo.titulo(), modo.resumo()] {
            assert!(!texto.trim().is_empty());
            conferir_texto(texto, modo.id());
        }
        assert!(!modo.teclas().is_empty());
        for tecla in modo.teclas().iter().chain(modo.extras()) {
            assert!(!tecla.id.is_empty() && !tecla.rotulo.is_empty() && !tecla.nome.is_empty());
            conferir_texto(tecla.nome, tecla.id);
        }
        for tecla in contas(&*modo) {
            let campos = modo.campos(tecla.id, "");
            assert!(!campos.is_empty(), "{} {}", modo.id(), tecla.id);
            for (i, campo) in campos.iter().enumerate() {
                assert!(!campo.rotulo.is_empty());
                // A linha nova de uma tabela começa em branco.
                let linha_nova = modo.exemplo().is_some() && i < modo.colunas(tecla.id, "");
                assert_eq!(campo.padrao.is_empty(), linha_nova);
                assert!(campos[..i].iter().all(|c| c.id != campo.id), "id repetido");
                if campo.tipo == TipoCampo::Numero && !campo.padrao.is_empty() {
                    assert!(nucleo::formato::ler_numero("x", &campo.padrao).is_ok());
                }
            }
        }
    }
}
