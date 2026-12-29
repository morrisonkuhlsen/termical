//! Dados: posição, dispersão e forma de uma lista de números.

use crate::dados::{Amostra, Medida, Quartil};
use crate::expressao::racional::Racional;
use crate::formato::{ALGARISMOS_VISOR, ler_numero, numero, numero_com_erro, para_campo};
use crate::idioma::{frase, separador};
use crate::modo::{
    Acao, Campo, Entrada, Erro, Grafico, Modo, Passo, Resultado, Saida, Tecla, TipoCampo,
};

pub(super) const MAIS_LINHAS: usize = 1000;
/// Dois a mais que o visor, para a conta refeita à mão chegar no resultado.
pub(super) const ALGARISMOS_PARCELA: usize = 12;
/// O decimal mais curto que volta ao mesmo `f64` nunca passa disto.
const ALGARISMOS_DADO: usize = 17;
/// Modas no visor e valores atípicos no painel.
const MAIS_MODAS: usize = 3;
const MAIS_ATIPICOS: usize = 4;

pub struct Dados;

const fn teclas(i: usize) -> [Tecla; 15] {
    const fn t(id: &'static str, rotulo: &'static str, nome: &'static str) -> Tecla {
        Tecla {
            id,
            rotulo,
            nome,
            acao: Acao::Escolhe,
        }
    }
    [
        t("m", ["Média", "Mean"][i], ["Média", "Mean"][i]),
        t("med", "Med", ["Mediana", "Median"][i]),
        t("mo", ["Moda", "Mode"][i], ["Moda", "Mode"][i]),
        t(
            "s",
            "s",
            ["Desvio amostral", "Sample standard deviation"][i],
        ),
        t("s2", "s²", ["Variância amostral", "Sample variance"][i]),
        t("q1", "Q₁", ["Primeiro quartil", "First quartile"][i]),
        t("q3", "Q₃", ["Terceiro quartil", "Third quartile"][i]),
        t(
            "iq",
            ["AIQ", "IQR"][i],
            ["Amplitude interquartil", "Interquartile range"][i],
        ),
        t(
            "cv",
            "CV",
            ["Coeficiente de variação", "Coefficient of variation"][i],
        ),
        t("ep", ["EP", "SE"][i], ["Erro padrão", "Standard error"][i]),
        t(
            "sp",
            "σ",
            ["Desvio populacional", "Population standard deviation"][i],
        ),
        t(
            "mg",
            ["MG", "GM"][i],
            ["Média geométrica", "Geometric mean"][i],
        ),
        t(
            "mh",
            ["MH", "HM"][i],
            ["Média harmônica", "Harmonic mean"][i],
        ),
        t("as", ["Assim.", "Skew"][i], ["Assimetria", "Skewness"][i]),
        t(
            "cu",
            ["Curt.", "Kurt"][i],
            ["Excesso de curtose", "Excess kurtosis"][i],
        ),
    ]
}

const TECLAS: [Tecla; 15] = teclas(0);
const TECLAS_INGLES: [Tecla; 15] = teclas(1);

impl Modo for Dados {
    fn id(&self) -> &'static str {
        "dad"
    }

    fn titulo(&self) -> &'static str {
        frase("Dados", "Data")
    }

    fn resumo(&self) -> &'static str {
        frase(
            "Média, desvio, quartis, forma",
            "Mean, deviation, quartiles, shape",
        )
    }

    fn teclas(&self) -> &'static [Tecla] {
        frase(&TECLAS, &TECLAS_INGLES)
    }

    /// A linha nova da lista.
    fn campos(&self, _tecla: &str, _opcao: &str) -> Vec<Campo> {
        vec![Campo {
            id: "nv".to_owned(),
            rotulo: novo_valor().to_owned(),
            padrao: String::new(),
            tipo: TipoCampo::Numero,
        }]
    }

    fn exemplo(&self) -> Option<String> {
        Some("12\n15\n11\n18\n15\n14\n21\n13\n15\n17\n12\n16".to_owned())
    }

    fn inclui(&self, entrada: &Entrada) -> Result<String, Erro> {
        linha_nova(entrada, &[("nv", novo_valor())])
    }

    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro> {
        let conhecida = TECLAS.iter().any(|t| t.id == entrada.tecla);
        if !conhecida {
            return Err(escolha_uma_conta());
        }
        let valores = ler_lista(&entrada.lista, [frase("valor", "value")])?;
        let valores: Vec<f64> = valores.into_iter().map(|[v]| v).collect();
        let amostra = Amostra::nova(&valores)?;
        let (resultado, passos) = match amostra.medida(&entrada.tecla) {
            Some(medida) => {
                let medida = medida?;
                let passos = passos(&amostra, &entrada.tecla, &medida)?;
                (resultado_de(&amostra, &entrada.tecla, &medida), passos)
            }
            None => moda(&amostra),
        };
        Ok(Saida {
            linha: linha(&entrada.tecla, amostra.n()),
            resultado,
            passos,
            fatos: fatos(&amostra),
            grafico: histograma(&amostra),
        })
    }
}

fn novo_valor() -> &'static str {
    frase("novo valor", "new value")
}

// ------------------------------------------------- partilhado com Regressão

pub(super) fn escolha_uma_conta() -> Erro {
    Erro(
        frase(
            "Escolha uma das contas do teclado",
            "Choose one of the functions",
        )
        .to_owned(),
    )
}

/// Os campos (id, rótulo) da linha nova, escritos para a lista.
pub(super) fn linha_nova(entrada: &Entrada, campos: &[(&str, &str)]) -> Result<String, Erro> {
    let valores: Vec<String> = campos
        .iter()
        .map(|(id, rotulo)| {
            let texto = entrada.campos.iter().find(|(campo, _)| campo == id);
            let valor = ler_numero(rotulo, texto.map_or("", |(_, texto)| texto))?;
            Ok(para_campo(valor, TipoCampo::Numero))
        })
        .collect::<Result<_, Erro>>()?;
    let linhas = entrada.lista.lines().filter(|l| !l.trim().is_empty());
    if linhas.count() >= MAIS_LINHAS {
        return Err(Erro(frase(
            format!("A tabela vai até {MAIS_LINHAS} linhas: tire uma antes de incluir"),
            format!("The table holds up to {MAIS_LINHAS} rows: remove one before adding"),
        )));
    }
    Ok(valores.join(" "))
}

/// A tabela, com uma coluna para cada nome.
pub(super) fn ler_lista<const N: usize>(
    lista: &str,
    nomes: [&str; N],
) -> Result<Vec<[f64; N]>, Erro> {
    let mut saida = Vec::new();
    for linha in lista.lines().filter(|l| !l.trim().is_empty()) {
        let i = saida.len() + 1;
        if i > MAIS_LINHAS {
            return Err(Erro(frase(
                format!("A tabela vai até {MAIS_LINHAS} linhas: tire as que sobram"),
                format!("The table holds up to {MAIS_LINHAS} rows: remove the extra ones"),
            )));
        }
        let celulas: Vec<&str> = linha.split_whitespace().collect();
        if celulas.len() != N {
            return Err(Erro(if N == 1 {
                frase(
                    format!("A linha {i} da lista pede um valor só"),
                    format!("Row {i} of the list takes a single value"),
                )
            } else {
                let nomes = nomes.join(frase(" e ", " and "));
                frase(
                    format!("A linha {i} da tabela pede {N} valores: {nomes}"),
                    format!("Row {i} of the table takes {N} values: {nomes}"),
                )
            }));
        }
        let mut valores = [0.0; N];
        for ((valor, celula), nome) in valores.iter_mut().zip(celulas).zip(nomes) {
            *valor = ler_numero(nome, celula)?;
        }
        saida.push(valores);
    }
    Ok(saida)
}

pub(super) fn passo(titulo: &str, conta: impl Into<String>) -> Passo {
    Passo {
        titulo: titulo.to_owned(),
        conta: conta.into(),
    }
}

pub(super) fn resultado(medida: &Medida) -> Resultado {
    Resultado::Numero {
        texto: medida.texto(ALGARISMOS_VISOR),
        valor: medida.valor(),
    }
}

/// Valor no meio de uma conta.
pub(super) fn p(medida: &Medida) -> String {
    medida.texto(ALGARISMOS_PARCELA)
}

/// Como [`p`], entre parênteses se for negativo.
pub(super) fn fator(medida: &Medida, texto: String) -> String {
    if medida.negativa() && texto != "0" {
        format!("({texto})")
    } else {
        texto
    }
}

/// Fato que pode não existir para estes dados. O motivo está na tecla dele.
pub(super) fn fato(medida: Result<Medida, Erro>) -> String {
    medida.map_or_else(
        |_| frase("não existe", "does not exist").to_owned(),
        |m| m.texto(ALGARISMOS_VISOR),
    )
}

fn exata(valor: &Racional) -> Medida {
    Medida::exata(valor)
}

/// Um valor digitado, com todos os algarismos.
pub(super) fn dado(valor: f64) -> String {
    Medida::dado(valor).texto(ALGARISMOS_DADO)
}

/// Um valor da lista com os algarismos do visor, ou os que faltarem para não
/// parecer igual a outro valor dela.
fn da_lista(a: &Amostra, valor: f64) -> String {
    let antes = a.ordenados.partition_point(|v| *v < valor);
    let depois = a.ordenados.partition_point(|v| *v <= valor);
    let vizinhos = [
        antes.checked_sub(1).map(|i| a.ordenados[i]),
        a.ordenados.get(depois).copied(),
    ]
    .map(|v| v.map(Medida::dado));
    let medida = Medida::dado(valor);
    let confunde = |algarismos: usize| {
        let texto = medida.texto(algarismos);
        vizinhos
            .iter()
            .flatten()
            .any(|v| v.texto(algarismos) == texto)
    };
    let mut algarismos = ALGARISMOS_VISOR;
    while algarismos < ALGARISMOS_DADO && confunde(algarismos) {
        algarismos += 1;
    }
    medida.texto(algarismos)
}

/// Quando a posição é inteira, o quartil é um valor da lista.
fn texto_do_quartil(a: &Amostra, quartil: Quartil, medida: &Medida) -> String {
    let posicao = a.posicao(quartil);
    if posicao.is_multiple_of(4) {
        da_lista(a, a.ordenados[(posicao / 4) as usize])
    } else {
        medida.texto(ALGARISMOS_VISOR)
    }
}

fn resultado_de(a: &Amostra, tecla: &str, medida: &Medida) -> Resultado {
    let quartil = match tecla {
        "q1" => Quartil::Primeiro,
        "med" => Quartil::Mediana,
        "q3" => Quartil::Terceiro,
        _ => return resultado(medida),
    };
    Resultado::Numero {
        texto: texto_do_quartil(a, quartil, medida),
        valor: medida.valor(),
    }
}

// ------------------------------------------------------------------- textos

fn linha(tecla: &str, n: u64) -> String {
    let [portugues, ingles] = match tecla {
        "m" => ["Média", "Mean"],
        "med" => ["Mediana", "Median"],
        "mo" => ["Moda", "Mode"],
        "s" => ["Desvio padrão amostral", "Sample standard deviation"],
        "s2" => ["Variância amostral", "Sample variance"],
        "q1" => ["1º quartil (tipo 7)", "1st quartile (type 7)"],
        "q3" => ["3º quartil (tipo 7)", "3rd quartile (type 7)"],
        "iq" => [
            "Amplitude interquartil (tipo 7)",
            "Interquartile range (type 7)",
        ],
        "cv" => ["Coeficiente de variação", "Coefficient of variation"],
        "ep" => ["Erro padrão da média", "Standard error of the mean"],
        "sp" => [
            "Desvio padrão populacional",
            "Population standard deviation",
        ],
        "mg" => ["Média geométrica", "Geometric mean"],
        "mh" => ["Média harmônica", "Harmonic mean"],
        "as" => ["Assimetria (g₁ populacional)", "Skewness (population g₁)"],
        _ => [
            "Excesso de curtose (g₂ populacional)",
            "Excess kurtosis (population g₂)",
        ],
    };
    match n {
        1 => frase(
            format!("{portugues} de 1 valor"),
            format!("{ingles} of 1 value"),
        ),
        _ => frase(
            format!("{portugues} de {n} valores"),
            format!("{ingles} of {n} values"),
        ),
    }
}

fn fatos(a: &Amostra) -> Vec<(String, String)> {
    let v = |valor: f64| da_lista(a, valor);
    let mediana = a.quartil(Quartil::Mediana);
    let (menor, maior) = a.extremos();
    let atipicos = a.atipicos();
    let quais = if atipicos.is_empty() {
        frase("nenhum", "none").to_owned()
    } else {
        enumera(a, &atipicos, MAIS_ATIPICOS)
    };
    [
        (frase("Soma", "Sum"), a.total().texto(ALGARISMOS_VISOR)),
        (frase("Média", "Mean"), a.media().texto(ALGARISMOS_VISOR)),
        (
            frase("Mediana", "Median"),
            texto_do_quartil(a, Quartil::Mediana, &mediana),
        ),
        (frase("Desvio amostral", "Sample SD"), fato(a.desvio())),
        (
            frase("Mínimo e máximo", "Minimum and maximum"),
            format!("{} {} {}", v(menor), frase("e", "and"), v(maior)),
        ),
        (
            frase("Valores atípicos (1,5·AIQ)", "Outliers (1.5·IQR)"),
            quais,
        ),
    ]
    .map(|(nome, valor)| (nome.to_owned(), valor))
    .to_vec()
}

/// `2; 3; 5; …`
fn enumera(a: &Amostra, valores: &[f64], ate: usize) -> String {
    let mut textos: Vec<String> = valores.iter().take(ate).map(|v| da_lista(a, *v)).collect();
    if valores.len() > ate {
        textos.push("…".to_owned());
    }
    textos.join(&format!("{} ", separador()))
}

fn histograma(a: &Amostra) -> Option<Grafico> {
    let (de, largura, contagens) = a.histograma()?;
    let ate = de + largura * contagens.len() as f64;
    Some(Grafico::Histograma {
        de,
        largura,
        contagens,
        media: a.media().aproximado().clamp(de, ate),
    })
}

fn moda(a: &Amostra) -> (Resultado, Vec<Passo>) {
    let titulo = frase("Conte as repetições", "Count the repetitions");
    let (modas, vezes) = a.modas();
    if vezes == 1 {
        let conta = frase("nenhum valor se repete", "no value repeats");
        let texto = frase("não há", "no mode").to_owned();
        return (Resultado::Texto(texto), vec![passo(titulo, conta)]);
    }
    if let [moda] = modas[..] {
        let texto = da_lista(a, moda);
        let conta = frase(
            format!("{texto} aparece {vezes} vezes, mais que qualquer outro"),
            format!("{texto} appears {vezes} times, more than any other"),
        );
        let valor = Some(moda);
        return (
            Resultado::Numero { texto, valor },
            vec![passo(titulo, conta)],
        );
    }
    let (quantas, todas) = (modas.len(), enumera(a, &modas, 20));
    let conta = frase(
        format!("{quantas} valores aparecem {vezes} vezes cada um: {todas}"),
        format!("{quantas} values appear {vezes} times each: {todas}"),
    );
    (
        Resultado::Texto(enumera(a, &modas, MAIS_MODAS)),
        vec![passo(titulo, conta)],
    )
}

// ------------------------------------------------------------------- passos

fn passo_da_media(a: &Amostra) -> Passo {
    passo(
        frase("Ache a média", "Find the mean"),
        format!("{} / {} = {}", p(&a.total()), a.n(), p(&a.media())),
    )
}

fn passo_dos_quadrados(a: &Amostra) -> Passo {
    passo(
        frase(
            "Some os quadrados dos desvios",
            "Add up the squared deviations",
        ),
        format!("Σ(xᵢ − x̄)² = {}", p(&exata(&a.quadrados))),
    )
}

fn passos_da_variancia(a: &Amostra) -> Result<Vec<Passo>, Erro> {
    let conta = format!(
        "{} / {} = {}",
        p(&exata(&a.quadrados)),
        a.n() - 1,
        p(&a.variancia()?)
    );
    let divisao = passo(frase("Divida por n − 1", "Divide by n − 1"), conta);
    Ok(vec![passo_da_media(a), passo_dos_quadrados(a), divisao])
}

/// Posição (n − 1)·p + 1, contada de 1, e os dois valores em volta dela.
fn passo_do_quartil(a: &Amostra, quartil: Quartil, total: &Medida) -> Vec<Passo> {
    let quartos = a.posicao(quartil);
    let (i, resto) = ((quartos / 4) as usize, quartos % 4);
    let quarto = |v: u64| numero(v as f64 / 4.0, ALGARISMOS_VISOR);
    let v = |i: usize| dado(a.ordenados[i]);
    let fracao = quarto(quartil as u64);
    let mut passos = vec![passo(
        frase(
            "Ordene e ache a posição",
            "Sort the values and find the position",
        ),
        format!("(n − 1) · {fracao} + 1 = {}", quarto(quartos + 4)),
    )];
    let total = p(total);
    passos.push(if resto == 0 {
        passo(
            frase(
                "Pegue o valor dessa posição",
                "Take the value at that position",
            ),
            v(i),
        )
    } else {
        let menos = if a.ordenados[i] < 0.0 {
            format!("({})", v(i))
        } else {
            v(i)
        };
        passo(
            frase(
                "Interpole entre os vizinhos",
                "Interpolate between neighbors",
            ),
            format!(
                "{} + {} · ({} − {menos}) = {total}",
                v(i),
                quarto(resto),
                v(i + 1)
            ),
        )
    });
    passos
}

fn passos(a: &Amostra, tecla: &str, medida: &Medida) -> Result<Vec<Passo>, Erro> {
    let total = medida.texto(ALGARISMOS_VISOR);
    let raiz = |de: String| passo(frase("Tire a raiz", "Take the square root"), de);
    Ok(match tecla {
        "m" => vec![passo_da_media(a)],
        "med" => passo_do_quartil(a, Quartil::Mediana, medida),
        "q1" => passo_do_quartil(a, Quartil::Primeiro, medida),
        "q3" => passo_do_quartil(a, Quartil::Terceiro, medida),
        "iq" => {
            let (q1, q3) = (a.quartil(Quartil::Primeiro), a.quartil(Quartil::Terceiro));
            let algarismos = q3.para_subtrair(medida, ALGARISMOS_PARCELA);
            let menor = fator(&q1, q1.texto(algarismos));
            vec![passo(
                frase("Subtraia os quartis", "Subtract the quartiles"),
                format!("{} − {menor} = {total}", q3.texto(algarismos)),
            )]
        }
        "s2" => passos_da_variancia(a)?,
        "s" => {
            let mut passos = passos_da_variancia(a)?;
            passos.push(raiz(format!("√{} = {total}", p(&a.variancia()?))));
            passos
        }
        "sp" => vec![
            passo_da_media(a),
            passo_dos_quadrados(a),
            passo(
                frase(
                    "Divida por n e tire a raiz",
                    "Divide by n and take the square root",
                ),
                format!("√({} / {}) = {total}", p(&exata(&a.quadrados)), a.n()),
            ),
        ],
        "cv" => {
            let modulo = p(&a.media()).trim_start_matches('−').to_owned();
            let cem = medida.em_porcentagem();
            vec![
                passo(
                    frase(
                        "Divida o desvio pelo módulo da média",
                        "Divide the standard deviation by the absolute mean",
                    ),
                    format!("{} / {modulo} = {total}", p(&a.desvio()?)),
                ),
                passo(
                    frase("Em porcentagem", "As a percentage"),
                    format!("{}%", cem.texto(ALGARISMOS_VISOR)),
                ),
            ]
        }
        "ep" => vec![passo(
            frase(
                "Divida o desvio por √n",
                "Divide the standard deviation by √n",
            ),
            format!("{} / √{} = {total}", p(&a.desvio()?), a.n()),
        )],
        "mg" => {
            let media = medida.logaritmo();
            // Um erro no expoente vira erro relativo na exponencial: contam as
            // casas, e não os algarismos. `ln` garante até meia unidade da 15ª.
            let inteiros = media.abs().max(1.0).log10() as usize + 1;
            let erro = f64::EPSILON * media.abs().max(1.0);
            let media = numero_com_erro(media, erro, ALGARISMOS_PARCELA + inteiros);
            vec![
                passo(
                    frase("Tire a média dos logaritmos", "Average the logarithms"),
                    format!("Σ ln xᵢ / {} = {media}", a.n()),
                ),
                passo(
                    frase("Volte com a exponencial", "Undo with the exponential"),
                    format!("exp({media}) = {total}"),
                ),
            ]
        }
        "mh" => {
            let n = a.n();
            let inversos = a.soma_dos_inversos(medida);
            vec![passo(
                frase(
                    "Divida n pela soma dos inversos",
                    "Divide n by the sum of the reciprocals",
                ),
                format!("{n} / {} = {total}", p(&inversos)),
            )]
        }
        "as" => vec![
            passo_da_media(a),
            passo(
                frase("Divida o 3º momento por σ³", "Divide the 3rd moment by σ³"),
                format!(
                    "{} / {} = {total}",
                    p(&exata(&a.momento(false))),
                    p(&a.potencia_do_desvio(false))
                ),
            ),
        ],
        _ => {
            let algarismos = a.curtose_com_3().para_subtrair(medida, ALGARISMOS_PARCELA);
            vec![
                passo_da_media(a),
                passo(
                    frase(
                        "Divida o 4º momento por σ⁴ e tire 3",
                        "Divide the 4th moment by σ⁴ and subtract 3",
                    ),
                    format!(
                        "{} / {} − 3 = {total}",
                        exata(&a.momento(true)).texto(algarismos),
                        a.potencia_do_desvio(true).texto(algarismos)
                    ),
                ),
                passo(frase("Leia", "Read it"), leitura_da_curtose(&total, medida)),
            ]
        }
    })
}

fn leitura_da_curtose(total: &str, medida: &Medida) -> &'static str {
    if total == "0" {
        frase("Caudas como as da normal", "Tails like those of the normal")
    } else if medida.negativa() {
        frase(
            "Caudas mais leves que as da normal",
            "Lighter tails than the normal",
        )
    } else {
        frase(
            "Caudas mais pesadas que as da normal",
            "Heavier tails than the normal",
        )
    }
}
