//! Eventos: união, condicional, probabilidade total, Bayes, independência.

use crate::eventos as contas;
use crate::expressao::racional::Racional;
use crate::formato::{ALGARISMOS_VISOR, ler_numero, numero};
use crate::idioma::{frase, marca_decimal};
use crate::modo::{Acao, Campo, Entrada, Erro, Modo, Passo, Resultado, Saida, Tecla, TipoCampo};

/// O que a pessoa digitou volta inteiro.
const ALGARISMOS_DIGITADOS: usize = 15;
/// Parcelas levam dois algarismos a mais que o resultado, para a conta refeita à
/// mão chegar nele.
const ALGARISMOS_PARCELA: usize = 12;
/// Abaixo disto um `f64` já perde algarismos, ou é zero sem ser.
const MENOR_EXATO: f64 = 1e-307;

pub struct Eventos;

const fn teclas(i: usize) -> [Tecla; 10] {
    const fn t(id: &'static str, rotulo: &'static str, nome: &'static str) -> Tecla {
        Tecla {
            id,
            rotulo,
            nome,
            acao: Acao::Escolhe,
        }
    }
    [
        t("un", "A∪B", ["União", "Union"][i]),
        t("cond", "P(A|B)", ["Condicional", "Conditional"][i]),
        t("inter", "A∩B", ["Interseção", "Intersection"][i]),
        t(
            "tot",
            "Total",
            ["Probabilidade total", "Total probability"][i],
        ),
        t("bay", "Bayes", ["Teorema de Bayes", "Bayes' theorem"][i]),
        t("comp", "Aᶜ", ["Complementar", "Complement"][i]),
        t("dif", "A−B", ["Diferença", "Difference"][i]),
        t(
            "ind",
            "Indep.",
            ["Teste de independência", "Independence check"][i],
        ),
        t("um", "≥ 1", ["Pelo menos um", "At least one"][i]),
        t("odds", ["Chance", "Odds"][i], ["Chance (odds)", "Odds"][i]),
    ]
}

const TECLAS: [Tecla; 10] = teclas(0);
const TECLAS_INGLES: [Tecla; 10] = teclas(1);

/// Id, que é o mesmo em todas as teclas para P(A) digitado valer na conta
/// seguinte, rótulo e valor inicial com ponto decimal.
type CampoFixo = (&'static str, &'static str, &'static str);

const A: CampoFixo = ("pA", "P(A)", "0.4");
const B: CampoFixo = ("pB", "P(B)", "0.5");
const A_E_B: CampoFixo = ("pAB", "P(A∩B)", "0.2");
const A_DADO_B: CampoFixo = ("pAdB", "P(A|B)", "0.3");
const B_DADO_A: CampoFixo = ("pBA", "P(B|A)", "0.9");
const B_DADO_NAO_A: CampoFixo = ("pBn", "P(B|Aᶜ)", "0.2");
const P: CampoFixo = ("p", "p", "0.4");
const N: CampoFixo = ("n", "n", "5");

fn descricao(tecla: &str) -> &'static [CampoFixo] {
    match tecla {
        "un" | "ind" => &[A, B, A_E_B],
        "cond" => &[A_E_B, B],
        "inter" => &[A_DADO_B, B],
        "tot" | "bay" => &[A, B_DADO_A, B_DADO_NAO_A],
        "comp" | "odds" => &[A],
        "dif" => &[A, A_E_B],
        "um" => &[P, N],
        _ => &[],
    }
}

impl Modo for Eventos {
    fn id(&self) -> &'static str {
        "ev"
    }

    fn titulo(&self) -> &'static str {
        frase("Eventos", "Events")
    }

    fn resumo(&self) -> &'static str {
        frase("União, condicional, Bayes", "Union, conditional, Bayes")
    }

    fn teclas(&self) -> &'static [Tecla] {
        frase(&TECLAS, &TECLAS_INGLES)
    }

    fn campos(&self, tecla: &str, _opcao: &str) -> Vec<Campo> {
        descricao(tecla)
            .iter()
            .map(|(id, rotulo, padrao)| Campo {
                id: (*id).to_owned(),
                rotulo: (*rotulo).to_owned(),
                padrao: padrao.replace('.', &marca_decimal().to_string()),
                tipo: TipoCampo::Numero,
            })
            .collect()
    }

    /// A pergunta da independência já termina em contas: `… = Sim` confundiria.
    fn conta_copiada(&self, linha: &str, resultado: &str) -> String {
        if linha.contains('?') {
            format!("{linha}: {resultado}")
        } else {
            format!("{linha} = {resultado}")
        }
    }

    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro> {
        let valores = descricao(&entrada.tecla)
            .iter()
            .map(|(id, rotulo, _)| {
                let texto = entrada.campos.iter().find(|(campo, _)| campo == id);
                ler_numero(rotulo, texto.map_or("", |(_, texto)| texto))
            })
            .collect::<Result<Vec<f64>, Erro>>()?;
        match (entrada.tecla.as_str(), &valores[..]) {
            ("un", &[a, b, ab]) => uniao(a, b, ab),
            ("cond", &[ab, b]) => condicional(ab, b),
            ("inter", &[c, b]) => intersecao(c, b),
            ("tot", &[a, c, d]) => total(a, c, d),
            ("bay", &[a, c, d]) => bayes(a, c, d),
            ("comp", &[a]) => complementar(a),
            ("dif", &[a, ab]) => sem_b(a, ab),
            ("ind", &[a, b, ab]) => independencia(a, b, ab),
            ("um", &[p, n]) => pelo_menos_um(p, n),
            ("odds", &[a]) => chance(a),
            _ => Err(Erro(
                frase(
                    "Escolha uma das contas do teclado",
                    "Choose one of the functions",
                )
                .to_owned(),
            )),
        }
    }
}

// ------------------------------------------------------------------- textos

/// Valor digitado.
fn n(valor: f64) -> String {
    numero(valor, ALGARISMOS_DIGITADOS)
}

/// Resultado de conta exata.
fn r(valor: &Racional) -> String {
    valor.decimal(ALGARISMOS_VISOR).0.escrever(ALGARISMOS_VISOR)
}

/// Parcela de uma conta mostrada.
fn parcela(valor: &Racional) -> String {
    let decimal = valor.decimal(ALGARISMOS_PARCELA).0;
    decimal.escrever(ALGARISMOS_PARCELA)
}

fn passo(titulo: &str, conta: impl Into<String>) -> Passo {
    Passo {
        titulo: titulo.to_owned(),
        conta: conta.into(),
    }
}

fn fato(nome: &str, valor: String) -> (String, String) {
    (nome.to_owned(), valor)
}

/// `linha` é o nome e a conta, como `P(A∪B) = 0,4 + 0,5 − 0,2`.
fn saida(linha: String, valor: &Racional, passos: Vec<Passo>) -> Saida {
    let aproximado = valor.para_f64().0;
    // Um valor que não cabe num `f64` aparece no visor, mas não vai para MS.
    let cabe = valor.e_zero() || (MENOR_EXATO..=f64::MAX).contains(&aproximado);
    Saida {
        linha,
        resultado: Resultado::Numero {
            texto: r(valor),
            valor: cabe.then_some(aproximado),
        },
        passos,
        fatos: Vec::new(),
        grafico: None,
    }
}

fn substitua() -> &'static str {
    frase("Substitua", "Substitute")
}

// ------------------------------------------------------------------- contas

fn uniao(a: f64, b: f64, ab: f64) -> Result<Saida, Erro> {
    let u = contas::uniao(a, b, ab)?;
    let conta = format!("{} + {} − {}", n(a), n(b), n(ab));
    let passos = vec![
        passo(
            frase(
                "Some e tire a parte contada duas vezes",
                "Add them and take away the part counted twice",
            ),
            "P(A) + P(B) − P(A∩B)",
        ),
        passo(substitua(), format!("{conta} = {}", r(&u.valor))),
    ];
    Ok(Saida {
        fatos: vec![
            fato(frase("Nenhum dos dois", "Neither"), r(&u.nenhum)),
            fato(frase("Exatamente um", "Exactly one"), r(&u.exatamente_um)),
        ],
        ..saida(format!("P(A∪B) = {conta}"), &u.valor, passos)
    })
}

fn condicional(ab: f64, b: f64) -> Result<Saida, Erro> {
    let valor = contas::condicional(ab, b)?;
    let conta = format!("{} / {}", n(ab), n(b));
    let passos = vec![
        passo(
            frase("Restrinja o espaço a B", "Restrict the space to B"),
            "P(A∩B) / P(B)",
        ),
        passo(substitua(), format!("{conta} = {}", r(&valor))),
    ];
    Ok(saida(format!("P(A|B) = {conta}"), &valor, passos))
}

fn intersecao(a_dado_b: f64, b: f64) -> Result<Saida, Erro> {
    let valor = contas::intersecao(a_dado_b, b)?;
    let conta = format!("{} · {}", n(a_dado_b), n(b));
    let passos = vec![
        passo(
            frase("Use a regra do produto", "Use the product rule"),
            "P(A|B) · P(B)",
        ),
        passo(substitua(), format!("{conta} = {}", r(&valor))),
    ];
    Ok(saida(format!("P(A∩B) = {conta}"), &valor, passos))
}

/// Os passos até P(B), que aparece como `total`, e a conta.
fn passos_do_total(
    a: f64,
    b_dado_a: f64,
    b_dado_nao_a: f64,
    total: &str,
) -> Result<(Vec<Passo>, String), Erro> {
    let resto = parcela(&contas::complementar(a)?);
    let conta = format!("{} · {} + {resto} · {}", n(a), n(b_dado_a), n(b_dado_nao_a));
    let passos = vec![
        passo(
            frase("Separe B em dois casos", "Split B into two cases"),
            "P(A) · P(B|A) + P(Aᶜ) · P(B|Aᶜ)",
        ),
        passo(
            frase("Ache P(Aᶜ)", "Find P(Aᶜ)"),
            format!("1 − {} = {resto}", n(a)),
        ),
        passo(substitua(), format!("{conta} = {total}")),
    ];
    Ok((passos, conta))
}

fn total(a: f64, b_dado_a: f64, b_dado_nao_a: f64) -> Result<Saida, Erro> {
    let t = contas::total(a, b_dado_a, b_dado_nao_a)?;
    let (passos, conta) = passos_do_total(a, b_dado_a, b_dado_nao_a, &r(&t.total))?;
    Ok(saida(format!("P(B) = {conta}"), &t.total, passos))
}

fn bayes(a: f64, b_dado_a: f64, b_dado_nao_a: f64) -> Result<Saida, Erro> {
    let (valor, t) = contas::bayes(a, b_dado_a, b_dado_nao_a)?;
    let total = parcela(&t.total);
    let (mut passos, _) = passos_do_total(a, b_dado_a, b_dado_nao_a, &total)?;
    let por_a = parcela(&t.por_a);
    passos.push(passo(
        frase(
            "Ache a parte que vem de A",
            "Find the part that comes from A",
        ),
        format!("{} · {} = {por_a}", n(a), n(b_dado_a)),
    ));
    let conta = format!("{por_a} / {total}");
    passos.push(passo(
        frase(
            "Divida pela probabilidade de B",
            "Divide by the probability of B",
        ),
        format!("{conta} = {}", r(&valor)),
    ));
    let contrario = Racional::natural(1).menos(&valor);
    Ok(Saida {
        fatos: vec![
            fato("P(B)", r(&t.total)),
            fato("P(Aᶜ|B)", r(&contrario)),
            fato(
                frase("P(A) antes de saber B", "P(A) before knowing B"),
                n(a),
            ),
        ],
        ..saida(format!("P(A|B) = {conta}"), &valor, passos)
    })
}

fn complementar(a: f64) -> Result<Saida, Erro> {
    let valor = contas::complementar(a)?;
    let conta = format!("1 − {}", n(a));
    let passos = vec![passo(
        frase("Tire do total", "Take it from the total"),
        format!("{conta} = {}", r(&valor)),
    )];
    Ok(saida(format!("P(Aᶜ) = {conta}"), &valor, passos))
}

fn sem_b(a: f64, ab: f64) -> Result<Saida, Erro> {
    let valor = contas::sem_b(a, ab)?;
    let conta = format!("{} − {}", n(a), n(ab));
    let passos = vec![passo(
        frase(
            "Tire de A o que também está em B",
            "Take away from A what is also in B",
        ),
        format!("{conta} = {}", r(&valor)),
    )];
    Ok(saida(format!("P(A−B) = {conta}"), &valor, passos))
}

fn independencia(a: f64, b: f64, ab: f64) -> Result<Saida, Erro> {
    let i = contas::independencia(a, b, ab)?;
    let produto = i.produto.decimal(ALGARISMOS_DIGITADOS).0;
    let produto = produto.escrever(ALGARISMOS_DIGITADOS);
    let conta = format!("{} · {}", n(a), n(b));
    let sinal = if i.sim { '=' } else { '≠' };
    let resposta = if i.sim {
        frase("Sim", "Yes")
    } else {
        frase("Não", "No")
    };
    Ok(Saida {
        linha: frase(
            format!("Independentes? {conta} e P(A∩B) = {}", n(ab)),
            format!("Independent? {conta} and P(A∩B) = {}", n(ab)),
        ),
        resultado: Resultado::Texto(resposta.to_owned()),
        passos: vec![
            passo(
                frase("Multiplique P(A) por P(B)", "Multiply P(A) by P(B)"),
                format!("{conta} = {produto}"),
            ),
            passo(
                frase("Compare com P(A∩B)", "Compare with P(A∩B)"),
                format!("{produto} {sinal} {}", n(ab)),
            ),
        ],
        fatos: Vec::new(),
        grafico: None,
    })
}

fn pelo_menos_um(p: f64, vezes: f64) -> Result<Saida, Erro> {
    let u = contas::pelo_menos_um(p, vezes)?;
    let certo = p == 1.0;
    // Zero só aparece quando é zero mesmo.
    let sumiu = u.nenhum < MENOR_EXATO && !certo;
    let nenhum = |algarismos| {
        if sumiu {
            format!("< {}", numero(MENOR_EXATO, 1))
        } else {
            numero(u.nenhum, algarismos)
        }
    };
    let conta = format!("(1 − {})^{}", n(p), n(vezes));
    let valor = numero(u.valor, ALGARISMOS_VISOR);
    let igual = if sumiu {
        format!(" {}", nenhum(1))
    } else {
        format!(" = {}", nenhum(ALGARISMOS_PARCELA))
    };
    Ok(Saida {
        linha: format!("P(≥ 1) = 1 − {conta}"),
        resultado: Resultado::Numero {
            texto: valor.clone(),
            valor: Some(u.valor),
        },
        passos: vec![
            passo(
                frase("Ache a chance de nenhum", "Find the chance of none"),
                format!("{conta}{igual}"),
            ),
            passo(
                frase("Use o complemento", "Use the complement"),
                format!("1 − {conta} = {valor}"),
            ),
        ],
        fatos: vec![fato(frase("Nenhum", "None"), nenhum(ALGARISMOS_VISOR))],
        grafico: None,
    })
}

fn chance(a: f64) -> Result<Saida, Erro> {
    let c = contas::chance(a)?;
    let falha = parcela(&contas::complementar(a)?);
    let conta = format!("{} / {falha}", n(a));
    let passos = vec![
        passo(
            frase("Ache P(Aᶜ)", "Find P(Aᶜ)"),
            format!("1 − {} = {falha}", n(a)),
        ),
        passo(
            frase(
                "Divida ocorrer por não ocorrer",
                "Divide happening by not happening",
            ),
            format!("{conta} = {}", r(&c.valor)),
        ),
    ];
    let logaritmo = c
        .logaritmo
        .map_or_else(|| "−∞".to_owned(), |l| numero(l, ALGARISMOS_VISOR));
    Ok(Saida {
        fatos: vec![fato(frase("Log da chance", "Log odds"), logaritmo)],
        ..saida(
            frase(
                format!("Chance de A = {conta}"),
                format!("Odds of A = {conta}"),
            ),
            &c.valor,
            passos,
        )
    })
}
