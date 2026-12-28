//! Variável aleatória: esperança, variância e entropia de uma tabela.

use crate::expressao::racional::Racional;
use crate::formato::{ALGARISMOS_VISOR, ler_numero, numero, para_campo};
use crate::idioma::{frase, marca_decimal};
use crate::modo::{
    Acao, Campo, Entrada, Erro, Grafico, Modo, Passo, Resultado, Saida, Tecla, TipoCampo,
};
use crate::variavel::{Tabela, confere};

const MAIS_LINHAS: usize = 100;
/// Parcelas de uma soma que aparecem no passo a passo.
const MAIS_PARCELAS: usize = 6;
/// Dois a mais que o visor, para a conta refeita à mão chegar no resultado.
const ALGARISMOS_PARCELA: usize = 12;
const MAIS_ALGARISMOS: usize = 40;
/// Largura do gráfico, em valores inteiros.
const MAIS_BARRAS: f64 = 120.0;
/// Abaixo disto um `f64` já perde algarismos.
const MENOR_EXATO: f64 = 1e-307;

pub struct Variavel;

const fn teclas(i: usize) -> [Tecla; 5] {
    const fn t(id: &'static str, rotulo: &'static str, nome: &'static str) -> Tecla {
        Tecla {
            id,
            rotulo,
            nome,
            acao: Acao::Escolhe,
        }
    }
    [
        t("E", "E(X)", ["Esperança", "Expected value"][i]),
        t("E2", "E(X²)", ["Segundo momento", "Second moment"][i]),
        t("V", "Var(X)", ["Variância", "Variance"][i]),
        t(
            "DP",
            ["DP(X)", "SD(X)"][i],
            ["Desvio padrão", "Standard deviation"][i],
        ),
        t("H", "H(X)", ["Entropia em bits", "Entropy in bits"][i]),
    ]
}

const TECLAS: [Tecla; 5] = teclas(0);
const TECLAS_INGLES: [Tecla; 5] = teclas(1);

impl Modo for Variavel {
    fn id(&self) -> &'static str {
        "va"
    }

    fn titulo(&self) -> &'static str {
        frase("Variável aleatória", "Random variable")
    }

    fn resumo(&self) -> &'static str {
        frase("Tabela de x e P(x)", "Table of x and P(x)")
    }

    fn teclas(&self) -> &'static [Tecla] {
        frase(&TECLAS, &TECLAS_INGLES)
    }

    /// A linha nova da tabela.
    fn campos(&self, _tecla: &str, _opcao: &str) -> Vec<Campo> {
        let campo = |id: &str, rotulo: &str| Campo {
            id: id.to_owned(),
            rotulo: rotulo.to_owned(),
            padrao: String::new(),
            tipo: TipoCampo::Numero,
        };
        vec![campo("x", "x"), campo("p", "P(x)")]
    }

    fn exemplo(&self) -> Option<String> {
        Some("0 0.1\n1 0.3\n2 0.4\n3 0.2".replace('.', &marca_decimal().to_string()))
    }

    fn inclui(&self, entrada: &Entrada) -> Result<String, Erro> {
        let le = |id: &str, rotulo: &str| {
            let texto = entrada.campos.iter().find(|(campo, _)| campo == id);
            ler_numero(rotulo, texto.map_or("", |(_, texto)| texto))
        };
        let (x, p) = (le("x", "x")?, le("p", "P(x)")?);
        confere(x, p)?;
        if entrada.lista.lines().count() >= MAIS_LINHAS {
            return Err(Erro(frase(
                format!("A tabela vai até {MAIS_LINHAS} linhas: tire uma antes de incluir"),
                format!("The table holds up to {MAIS_LINHAS} rows: remove one before adding"),
            )));
        }
        let texto = |valor| para_campo(valor, TipoCampo::Numero);
        Ok(format!("{} {}", texto(x), texto(p)))
    }

    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro> {
        let conta = match entrada.tecla.as_str() {
            "E" => esperanca,
            "E2" => segundo_momento,
            "V" => variancia,
            "DP" => desvio,
            "H" => entropia,
            _ => {
                return Err(Erro(
                    frase(
                        "Escolha uma das contas do teclado",
                        "Choose one of the functions",
                    )
                    .to_owned(),
                ));
            }
        };
        let tabela = Tabela::nova(&ler_tabela(&entrada.lista)?)?;
        let mut saida = conta(&tabela);
        if !tabela.repetidos.is_empty() {
            let juntos = tabela.repetidos.iter().take(MAIS_PARCELAS);
            let juntos: Vec<String> = juntos
                .map(|(x, p)| format!("P({}) = {}", d(x), d(p)))
                .collect();
            let titulo = frase("Junte os x repetidos", "Merge the repeated x");
            saida.passos.insert(0, passo(titulo, juntos.join(", ")));
        }
        saida.fatos = vec![
            ("E(X)".to_owned(), r(&tabela.media())),
            ("Var(X)".to_owned(), r(&tabela.variancia())),
            (
                frase("DP(X)", "SD(X)").to_owned(),
                numero(tabela.desvio(), ALGARISMOS_VISOR),
            ),
        ];
        saida.grafico = barras(&tabela);
        Ok(saida)
    }
}

fn ler_tabela(lista: &str) -> Result<Vec<(f64, f64)>, Erro> {
    let linhas = lista.lines().filter(|l| !l.trim().is_empty());
    linhas
        .enumerate()
        .map(|(i, linha)| {
            if i >= MAIS_LINHAS {
                return Err(Erro(frase(
                    format!("A tabela vai até {MAIS_LINHAS} linhas"),
                    format!("The table holds up to {MAIS_LINHAS} rows"),
                )));
            }
            let mut celulas = linha.split_whitespace();
            match (celulas.next(), celulas.next(), celulas.next()) {
                (Some(x), Some(p), None) => Ok((ler_numero("x", x)?, ler_numero("P(x)", p)?)),
                _ => Err(Erro(frase(
                    format!("A linha {} da tabela pede dois valores: x e P(x)", i + 1),
                    format!("Row {} of the table takes two values: x and P(x)", i + 1),
                ))),
            }
        })
        .collect()
}

/// Uma barra por inteiro, com as vazias no meio. Com x fracionário ou espalhado
/// demais não há gráfico: as barras têm todas a mesma distância.
fn barras(tabela: &Tabela) -> Option<Grafico> {
    let pontos: Vec<(f64, f64)> = tabela
        .linhas
        .iter()
        .map(|(x, p)| (x.para_f64().0, p.para_f64().0))
        .collect();
    let (de, ate) = (pontos.first()?.0, pontos.last()?.0);
    // Acima de 2^53 o vizinho de um inteiro já não existe.
    let inteiros = pontos
        .iter()
        .all(|(x, _)| x.fract() == 0.0 && x.abs() < 1e15);
    if !inteiros || ate - de >= MAIS_BARRAS {
        return None;
    }
    let altura = |k: f64| pontos.iter().find(|p| p.0 == k).map_or(0.0, |p| p.1);
    let quantas = (ate - de) as u32;
    let barras = (0..=quantas).map(|i| de + f64::from(i));
    Some(Grafico::Barras {
        barras: barras.map(|k| (k, altura(k))).collect(),
        destaque: Vec::new(),
    })
}

// ------------------------------------------------------------------- textos

fn escrito(valor: &Racional, algarismos: usize) -> String {
    valor.decimal(algarismos).0.escrever(algarismos)
}

/// Valor da tabela.
fn d(valor: &Racional) -> String {
    escrito(valor, 15)
}

/// Resultado.
fn r(valor: &Racional) -> String {
    escrito(valor, ALGARISMOS_VISOR)
}

fn entre_parenteses(valor: &Racional, texto: String) -> String {
    if valor.negativo() {
        format!("({texto})")
    } else {
        texto
    }
}

fn passo(titulo: &str, conta: impl Into<String>) -> Passo {
    Passo {
        titulo: titulo.to_owned(),
        conta: conta.into(),
    }
}

/// `0 · 0,1 + 1 · 0,3 + …`
fn soma(tabela: &Tabela, termo: impl Fn(&Racional, &Racional) -> String) -> String {
    let linhas = tabela.linhas.iter().take(MAIS_PARCELAS);
    let mut termos: Vec<String> = linhas.map(|(x, p)| termo(x, p)).collect();
    if tabela.linhas.len() > MAIS_PARCELAS {
        termos.push("…".to_owned());
    }
    termos.join(" + ")
}

fn passo_da_media(tabela: &Tabela, total: &str) -> Passo {
    let conta = soma(tabela, |x, p| {
        format!("{} · {}", entre_parenteses(x, d(x)), d(p))
    });
    passo(
        frase("Some x · P(x)", "Add up x · P(x)"),
        format!("{conta} = {total}"),
    )
}

fn passo_do_segundo(tabela: &Tabela, total: &str) -> Passo {
    let conta = soma(tabela, |x, p| {
        format!("{}² · {}", entre_parenteses(x, d(x)), d(p))
    });
    passo(
        frase("Some x² · P(x)", "Add up x² · P(x)"),
        format!("{conta} = {total}"),
    )
}

fn saida(linha: &str, valor: &Racional, passos: Vec<Passo>) -> Saida {
    let aproximado = valor.para_f64().0;
    // O que não cabe num `f64` aparece no visor, mas não vai para MS.
    let cabe = valor.e_zero() || (MENOR_EXATO..=f64::MAX).contains(&aproximado.abs());
    Saida {
        linha: linha.to_owned(),
        resultado: Resultado::Numero {
            texto: r(valor),
            valor: cabe.then_some(aproximado),
        },
        passos,
        fatos: Vec::new(),
        grafico: None,
    }
}

// ------------------------------------------------------------------- contas

fn esperanca(tabela: &Tabela) -> Saida {
    let valor = tabela.media();
    let passos = vec![passo_da_media(tabela, &r(&valor))];
    saida("E(X)", &valor, passos)
}

fn segundo_momento(tabela: &Tabela) -> Saida {
    let valor = tabela.segundo_momento();
    let passos = vec![passo_do_segundo(tabela, &r(&valor))];
    saida("E(X²)", &valor, passos)
}

fn passos_da_variancia(tabela: &Tabela, variancia: &Racional, total: &str) -> Vec<Passo> {
    let (media, segundo) = (tabela.media(), tabela.segundo_momento());
    // A subtração come os algarismos iguais: as parcelas levam os que faltam.
    // Com variância 0 as duas são iguais, e com muitos algarismos a perder não
    // adianta escrever todos.
    let razao = variancia
        .inverso()
        .map_or(1.0, |i| segundo.vezes(&i).para_f64().0);
    let comidos = razao.log10().clamp(0.0, MAIS_ALGARISMOS as f64);
    let algarismos = ALGARISMOS_PARCELA + comidos.ceil() as usize;
    let algarismos = algarismos.min(MAIS_ALGARISMOS);
    let (m, s) = (escrito(&media, algarismos), escrito(&segundo, algarismos));
    let ao_quadrado = entre_parenteses(&media, m.clone());
    vec![
        passo_da_media(tabela, &m),
        passo_do_segundo(tabela, &s),
        passo(
            frase("Subtraia E(X)²", "Subtract E(X)²"),
            format!("{s} − {ao_quadrado}² = {total}"),
        ),
    ]
}

fn variancia(tabela: &Tabela) -> Saida {
    let valor = tabela.variancia();
    let passos = passos_da_variancia(tabela, &valor, &r(&valor));
    saida("Var(X)", &valor, passos)
}

fn desvio(tabela: &Tabela) -> Saida {
    let variancia = tabela.variancia();
    let valor = tabela.desvio();
    let texto = numero(valor, ALGARISMOS_VISOR);
    let parcela = escrito(&variancia, ALGARISMOS_PARCELA);
    let mut passos = passos_da_variancia(tabela, &variancia, &parcela);
    passos.push(passo(
        frase("Tire a raiz", "Take the square root"),
        format!("√{parcela} = {texto}"),
    ));
    Saida {
        linha: frase("DP(X)", "SD(X)").to_owned(),
        resultado: Resultado::Numero {
            texto,
            valor: Some(valor),
        },
        passos,
        fatos: Vec::new(),
        grafico: None,
    }
}

fn entropia(tabela: &Tabela) -> Saida {
    let valor = tabela.entropia();
    let texto = numero(valor, ALGARISMOS_VISOR);
    let conta = soma(tabela, |_, p| format!("{} · log₂(1/{})", d(p), d(p)));
    Saida {
        linha: "H(X)".to_owned(),
        resultado: Resultado::Numero {
            texto: texto.clone(),
            valor: Some(valor),
        },
        passos: vec![passo(
            frase("Some P(x) · log₂(1/P(x))", "Add up P(x) · log₂(1/P(x))"),
            format!("{conta} = {texto} bits"),
        )],
        fatos: Vec::new(),
        grafico: None,
    }
}
