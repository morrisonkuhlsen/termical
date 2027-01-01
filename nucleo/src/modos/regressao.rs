//! Regressão linear simples e correlação de uma tabela de x e y.

use super::dados::{
    ALGARISMOS_PARCELA, dado, escolha_uma_conta, fato, fator, ler_lista, linha_nova, p, passo,
    resultado,
};
use crate::dados::Medida;
use crate::expressao::racional::Racional;
use crate::formato::{ALGARISMOS_VISOR, ler_numero, numero};
use crate::idioma::{frase, marca_decimal};
use crate::modo::{
    Acao, Campo, Entrada, Erro, Grafico, Modo, Passo, Resultado, Saida, Tecla, TipoCampo,
};
use crate::regressao::Pares;

/// Abaixo disto um `f64` já perde algarismos.
pub(super) const MENOR_EXATO: f64 = 1e-307;
/// Com menos pares, t depende de os resíduos serem perto da normal.
const POUCOS_PARES: u64 = 30;

pub struct Regressao;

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
        t(
            "r",
            "r",
            ["Correlação de Pearson", "Pearson correlation"][i],
        ),
        t("b1", "b₁", ["Inclinação", "Slope"][i]),
        t("b0", "b₀", ["Intercepto", "Intercept"][i]),
        t(
            "r2",
            "R²",
            [
                "Coeficiente de determinação",
                "Coefficient of determination",
            ][i],
        ),
        t(
            "prever",
            ["Prever", "Predict"][i],
            ["Previsão", "Prediction"][i],
        ),
        t("cov", "Cov", ["Covariância", "Covariance"][i]),
        t(
            "rs",
            "ρ",
            ["Correlação de Spearman", "Spearman correlation"][i],
        ),
        t(
            "se",
            "sₑ",
            ["Erro padrão residual", "Residual standard error"][i],
        ),
        t(
            "tb",
            "t",
            ["Estatística t da inclinação", "t statistic of the slope"][i],
        ),
        t(
            "pb",
            ["p-valor", "p-value"][i],
            ["p-valor da inclinação", "p-value of the slope"][i],
        ),
    ]
}

const TECLAS: [Tecla; 10] = teclas(0);
const TECLAS_INGLES: [Tecla; 10] = teclas(1);

impl Modo for Regressao {
    fn id(&self) -> &'static str {
        "reg"
    }

    fn titulo(&self) -> &'static str {
        frase("Regressão", "Regression")
    }

    fn resumo(&self) -> &'static str {
        frase("Pares x e y", "Pairs of x and y")
    }

    fn teclas(&self) -> &'static [Tecla] {
        frase(&TECLAS, &TECLAS_INGLES)
    }

    /// A linha nova da tabela e, em Prever, o x da previsão.
    fn campos(&self, tecla: &str, _opcao: &str) -> Vec<Campo> {
        let campo = |id: &str, rotulo: &str, padrao: &str| Campo {
            id: id.to_owned(),
            rotulo: rotulo.to_owned(),
            padrao: padrao.to_owned(),
            tipo: TipoCampo::Numero,
        };
        let mut campos = vec![
            campo("x", frase("novo x", "new x"), ""),
            campo("y", frase("novo y", "new y"), ""),
        ];
        if tecla == "prever" {
            campos.push(campo("x0", rotulo_do_x(), "6"));
        }
        campos
    }

    fn campo_inicial(&self, tecla: &str, _opcao: &str) -> usize {
        if tecla == "prever" { 2 } else { 0 }
    }

    fn colunas(&self, _tecla: &str, _opcao: &str) -> usize {
        2
    }

    fn exemplo(&self) -> Option<String> {
        let marca = marca_decimal().to_string();
        Some("1 2.1\n2 3.9\n3 6.2\n4 7.8\n5 10.1".replace('.', &marca))
    }

    fn inclui(&self, entrada: &Entrada) -> Result<String, Erro> {
        let (x, y) = (frase("novo x", "new x"), frase("novo y", "new y"));
        linha_nova(entrada, &[("x", x), ("y", y)])
    }

    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro> {
        let tecla = entrada.tecla.as_str();
        if !TECLAS.iter().any(|t| t.id == tecla) {
            return Err(escolha_uma_conta());
        }
        let lista = ler_lista(&entrada.lista, ["x", "y"])?;
        let lista: Vec<(f64, f64)> = lista.into_iter().map(|[x, y]| (x, y)).collect();
        let pares = Pares::novos(&lista)?;
        let mut fatos = fatos(&pares);
        let (linha, medida, passos) = if let Some(medida) = pares.medida(tecla) {
            let medida = medida?;
            let passos = passos(&pares, tecla, &medida)?;
            (linha(tecla, pares.n()), medida, passos)
        } else {
            let x = entrada.campos.iter().find(|(campo, _)| campo == "x0");
            let x = ler_numero(rotulo_do_x(), x.map_or("", |(_, texto)| texto))?;
            let medida = pares.previsao(x)?;
            let (menor, maior) = pares.x.extremos();
            if x < menor || x > maior {
                fatos.push(fora_dos_dados(menor, maior));
            }
            let onde = frase("ŷ em x", "ŷ at x");
            let linha = format!("{onde} = {}", dado(x));
            (
                linha,
                medida.clone(),
                passos_da_previsao(&pares, x, &medida)?,
            )
        };
        if matches!(tecla, "tb" | "pb") && pares.n() < POUCOS_PARES {
            fatos.push(poucos_pares());
        }
        if pares.quase_perfeito() {
            fatos.push(quase_perfeito());
        }
        let resultado = match tecla {
            "pb" => resultado_de_p(&medida),
            _ => resultado(&medida),
        };
        Ok(Saida {
            linha,
            resultado,
            passos,
            fatos,
            grafico: Some(dispersao(&pares, lista)),
        })
    }
}

fn rotulo_do_x() -> &'static str {
    frase("prever em x", "predict at x")
}

// ------------------------------------------------------------------- textos

fn linha(tecla: &str, n: u64) -> String {
    let [portugues, ingles] = match tecla {
        "r" => ["Correlação r de Pearson", "Pearson correlation r"],
        "b1" => ["Inclinação b₁", "Slope b₁"],
        "b0" => ["Intercepto b₀", "Intercept b₀"],
        "r2" => ["R²", "R²"],
        "cov" => ["Covariância amostral", "Sample covariance"],
        "rs" => ["ρ de Spearman", "Spearman ρ"],
        "se" => ["Erro padrão residual", "Residual standard error"],
        "tb" => ["t da inclinação", "t of the slope"],
        _ => [
            "p-valor bilateral da inclinação",
            "Two-sided p-value of the slope",
        ],
    };
    frase(
        format!("{portugues}, {n} pares"),
        format!("{ingles}, {n} pairs"),
    )
}

/// p tão pequeno que perde algarismos em `f64` aparece como limite.
pub(super) fn texto_de_p(p: &Medida, algarismos: usize) -> String {
    if p.aproximado() < MENOR_EXATO {
        format!("< {}", numero(MENOR_EXATO, 1))
    } else {
        p.texto(algarismos)
    }
}

pub(super) fn resultado_de_p(p: &Medida) -> Resultado {
    Resultado::Numero {
        texto: texto_de_p(p, ALGARISMOS_VISOR),
        valor: if p.aproximado() < MENOR_EXATO {
            None
        } else {
            p.valor()
        },
    }
}

/// `ŷ = 0,05 + 1,99x`
fn reta(pares: &Pares) -> Result<String, Erro> {
    let (b0, b1) = (pares.intercepto()?, pares.inclinacao()?);
    let texto = b1.texto(ALGARISMOS_VISOR);
    let (sinal, modulo) = match texto.strip_prefix('−') {
        Some(modulo) => ('−', modulo),
        None => ('+', texto.as_str()),
    };
    let b0 = b0.texto(ALGARISMOS_VISOR);
    Ok(format!("ŷ = {b0} {sinal} {modulo}x"))
}

fn fatos(pares: &Pares) -> Vec<(String, String)> {
    let nao_existe = |_| frase("não existe", "does not exist").to_owned();
    let p_valor = pares.p_valor();
    [
        (
            frase("Reta", "Line"),
            reta(pares).unwrap_or_else(nao_existe),
        ),
        ("r", fato(pares.correlacao())),
        ("R²", fato(pares.determinacao())),
        (
            frase("p-valor da inclinação", "p-value of the slope"),
            p_valor.map_or_else(nao_existe, |p| texto_de_p(&p, ALGARISMOS_VISOR)),
        ),
    ]
    .map(|(nome, valor)| (nome.to_owned(), valor))
    .to_vec()
}

fn fora_dos_dados(menor: f64, maior: f64) -> (String, String) {
    let (menor, maior) = (dado(menor), dado(maior));
    (
        frase("Atenção", "Caution").to_owned(),
        frase(
            format!("x fora dos dados, que vão de {menor} a {maior}"),
            format!("x outside the data, which go from {menor} to {maior}"),
        ),
    )
}

fn poucos_pares() -> (String, String) {
    (
        frase("Atenção", "Caution").to_owned(),
        frase(
            format!(
                "com menos de {POUCOS_PARES} pares, só vale se os resíduos forem perto da normal"
            ),
            format!(
                "with fewer than {POUCOS_PARES} pairs, it only holds if the residuals are close to normal"
            ),
        ),
    )
}

fn quase_perfeito() -> (String, String) {
    (
        frase("Atenção", "Caution").to_owned(),
        frase(
            "ajuste quase perfeito: sₑ, t e o p-valor podem vir só do arredondamento dos dados",
            "essentially perfect fit: sₑ, t and the p-value may come only from rounding in the data",
        )
        .to_owned(),
    )
}

fn dispersao(pares: &Pares, pontos: Vec<(f64, f64)>) -> Grafico {
    let reta = match (pares.inclinacao(), pares.intercepto()) {
        (Ok(b1), Ok(b0)) => Some((b1.aproximado(), b0.aproximado())),
        _ => None,
    };
    Grafico::Dispersao {
        pontos,
        reta: reta.filter(|(b1, b0)| b1.is_finite() && b0.is_finite()),
    }
}

// ------------------------------------------------------------------- passos

fn exato(valor: &Racional) -> String {
    p(&Medida::exata(valor))
}

fn passo_da_inclinacao(pares: &Pares) -> Result<Passo, Erro> {
    let (xy, xx) = (exato(&pares.sxy), exato(&pares.x.quadrados));
    Ok(passo(
        frase("Ache a inclinação", "Find the slope"),
        format!("Sxy / Sxx = {xy} / {xx} = {}", p(&pares.inclinacao()?)),
    ))
}

fn passo_do_intercepto(pares: &Pares) -> Result<Passo, Erro> {
    let (b0, b1) = (pares.intercepto()?, pares.inclinacao()?);
    let (x, y) = (pares.x.media(), pares.y.media());
    // Longe de x = 0 as parcelas são quase iguais e levam mais algarismos.
    let algarismos = y.para_subtrair(&b0, ALGARISMOS_PARCELA + 2);
    let t = |m: &Medida| fator(m, m.texto(algarismos));
    Ok(passo(
        frase("Ache o intercepto", "Find the intercept"),
        format!(
            "ȳ − b₁ · x̄ = {} − {} · {} = {}",
            y.texto(algarismos),
            t(&b1),
            t(&x),
            p(&b0)
        ),
    ))
}

fn passos_da_previsao(pares: &Pares, x: f64, total: &Medida) -> Result<Vec<Passo>, Erro> {
    let (b0, b1) = (pares.intercepto()?, pares.inclinacao()?);
    let algarismos = b0.para_subtrair(total, ALGARISMOS_PARCELA);
    let novo = dado(x);
    let novo = if x < 0.0 { format!("({novo})") } else { novo };
    let conta = format!(
        "{} + {} · {novo} = {}",
        b0.texto(algarismos),
        fator(&b1, b1.texto(algarismos)),
        total.texto(ALGARISMOS_VISOR)
    );
    Ok(vec![
        passo_da_inclinacao(pares)?,
        passo_do_intercepto(pares)?,
        passo(frase("Substitua x", "Substitute x"), conta),
    ])
}

fn passos(pares: &Pares, tecla: &str, medida: &Medida) -> Result<Vec<Passo>, Erro> {
    let total = medida.texto(ALGARISMOS_VISOR);
    let (xx, yy) = (exato(&pares.x.quadrados), exato(&pares.y.quadrados));
    let xy = exato(&pares.sxy);
    let n = pares.n();
    let passo_do_t = |t: &Medida| -> Result<Passo, Erro> {
        Ok(passo(
            frase(
                "Divida a inclinação pelo erro padrão dela, sₑ/√Sxx",
                "Divide the slope by its standard error, sₑ/√Sxx",
            ),
            format!(
                "{} / {} = {}",
                p(&pares.inclinacao()?),
                p(&pares.erro_padrao_da_inclinacao()?),
                p(t)
            ),
        ))
    };
    Ok(match tecla {
        "r" => vec![passo(
            frase(
                "Divida Sxy pela raiz de Sxx · Syy",
                "Divide Sxy by the square root of Sxx · Syy",
            ),
            format!("{xy} / √({xx} · {yy}) = {total}"),
        )],
        "b1" => vec![passo_da_inclinacao(pares)?],
        "b0" => vec![passo_da_inclinacao(pares)?, passo_do_intercepto(pares)?],
        "r2" => vec![passo(
            frase("Divida Sxy² por Sxx · Syy", "Divide Sxy² by Sxx · Syy"),
            format!(
                "{}² / ({xx} · {yy}) = {total}",
                fator(&Medida::exata(&pares.sxy), xy)
            ),
        )],
        "cov" => vec![passo(
            frase("Divida Sxy por n − 1", "Divide Sxy by n − 1"),
            format!("{xy} / {} = {total}", n - 1),
        )],
        "rs" => vec![
            passo(
                frase(
                    "Troque os valores por postos",
                    "Replace the values with ranks",
                ),
                frase("empates recebem o posto médio", "ties get the average rank"),
            ),
            passo(
                frase("Correlacione os postos", "Correlate the ranks"),
                total,
            ),
        ],
        "se" => vec![
            passo(
                frase(
                    "Some os quadrados dos resíduos",
                    "Add up the squared residuals",
                ),
                format!("Σ(yᵢ − ŷᵢ)² = {}", exato(&pares.residuos())),
            ),
            passo(
                frase(
                    "Divida por n − 2 e tire a raiz",
                    "Divide by n − 2 and take the square root",
                ),
                format!("√({} / {}) = {total}", exato(&pares.residuos()), n - 2),
            ),
        ],
        "tb" => vec![passo_da_inclinacao(pares)?, passo_do_t(medida)?],
        _ => vec![
            passo_do_t(&pares.t()?)?,
            passo(
                frase(
                    "Some as duas caudas da t de Student, com H₀: β₁ = 0",
                    "Add the two tails of Student's t, with H₀: β₁ = 0",
                ),
                format!(
                    "2 · P(T > |t|), {} {} = {}",
                    n - 2,
                    if n == 3 {
                        frase("grau de liberdade", "degree of freedom")
                    } else {
                        frase("graus de liberdade", "degrees of freedom")
                    },
                    texto_de_p(medida, ALGARISMOS_VISOR)
                ),
            ),
        ],
    })
}
