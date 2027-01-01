//! Intervalos de confiança, testes de hipótese, tamanho de amostra, poder e d de
//! Cohen, a partir do resumo dos dados.

use super::dados::{ALGARISMOS_PARCELA, dado, escolha_uma_conta, fator, p, passo, resultado};
use super::probabilidade::curva;
use super::regressao::{MENOR_EXATO, resultado_de_p, texto_de_p};
use crate::dados::Medida;
use crate::distribuicoes::Distribuicao;
use crate::expressao::racional::Racional;
use crate::formato::{ALGARISMOS_VISOR, ler_numero, numero};
use crate::idioma::{frase, marca_decimal};
use crate::inferencia::{
    self, Desvio, DoisDesvios, DuasMedias, DuasProporcoes, Media, Minimo, Proporcao, Simetrico,
    Teste,
};
use crate::modo::{
    Acao, Campo, Entrada, Erro, Grafico, Modo, Passo, Resultado, Saida, Tecla, TipoCampo,
};

/// Nível com que a decisão é anunciada.
const ALFA: f64 = 0.05;
/// O fim da linha de um teste, que a cópia usa para juntar o p.
const P_BILATERAL: [&str; 2] = ["p bilateral", "two-sided p"];

pub struct Inferencia;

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
        t(
            "im",
            ["IC μ", "CI μ"][i],
            ["Intervalo para a média", "Interval for the mean"][i],
        ),
        t(
            "ip",
            ["IC p", "CI p"][i],
            ["Intervalo para a proporção", "Interval for the proportion"][i],
        ),
        t(
            "iv",
            ["IC σ²", "CI σ²"][i],
            ["Intervalo para a variância", "Interval for the variance"][i],
        ),
        t(
            "idm",
            ["IC Δμ", "CI Δμ"][i],
            [
                "Intervalo para a diferença de médias (Welch)",
                "Interval for the difference in means (Welch)",
            ][i],
        ),
        t(
            "idp",
            ["IC Δp", "CI Δp"][i],
            [
                "Intervalo para a diferença de proporções",
                "Interval for the difference in proportions",
            ][i],
        ),
        t("tm", "H₀ μ", ["Teste para a média", "Test for the mean"][i]),
        t(
            "tp",
            "H₀ p",
            ["Teste para a proporção", "Test for the proportion"][i],
        ),
        t(
            "tv",
            "H₀ σ²",
            ["Teste para a variância", "Test for the variance"][i],
        ),
        t(
            "t2",
            "H₀ Δμ",
            [
                "Teste para duas médias (Welch)",
                "Test for two means (Welch)",
            ][i],
        ),
        t(
            "tp2",
            "H₀ Δp",
            ["Teste para duas proporções", "Test for two proportions"][i],
        ),
        t(
            "tf",
            "H₀ F",
            ["Teste para duas variâncias", "Test for two variances"][i],
        ),
        t(
            "nm",
            "n μ",
            [
                "Amostra para estimar uma média",
                "Sample size to estimate a mean",
            ][i],
        ),
        t(
            "np",
            "n p",
            [
                "Amostra para estimar uma proporção",
                "Sample size to estimate a proportion",
            ][i],
        ),
        t(
            "pw",
            ["Poder", "Power"][i],
            [
                "Poder do teste z para a média",
                "Power of the z test for the mean",
            ][i],
        ),
        t(
            "dc",
            "d",
            ["Tamanho de efeito d de Cohen", "Effect size, Cohen's d"][i],
        ),
    ]
}

const TECLAS: [Tecla; 15] = teclas(0);
const TECLAS_INGLES: [Tecla; 15] = teclas(1);

/// Os campos de cada tecla, na ordem do `docs/ESPEC.md`. O mesmo id em duas
/// teclas é a mesma grandeza, e o valor digitado continua ao trocar de tecla.
fn ids(tecla: &str) -> &'static [&'static str] {
    match tecla {
        "im" => &["media", "s", "n", "conf"],
        "ip" => &["x", "n", "conf"],
        "iv" => &["s", "n", "conf"],
        "idm" => &["media", "s", "n", "media2", "s2", "n2", "conf"],
        "idp" => &["x", "n", "x2", "n2", "conf"],
        "tm" => &["media", "s", "n", "mu0"],
        "tp" => &["x", "n", "p0"],
        "tv" => &["s", "n", "sigma0"],
        "t2" | "dc" => &["media", "s", "n", "media2", "s2", "n2"],
        "tp2" => &["x", "n", "x2", "n2"],
        "tf" => &["s", "n", "s2", "n2"],
        "nm" => &["sigma", "erro_media", "conf"],
        "np" => &["p", "erro_p", "conf"],
        "pw" => &["diferenca", "sigma", "n", "alfa"],
        _ => &[],
    }
}

/// Rótulo e valor com que o campo abre, o da referência.
fn rotulo_e_padrao(id: &str, duas: bool) -> (&'static str, &'static str) {
    match id {
        "media" if duas => (frase("média 1", "mean 1"), "52"),
        "media" => (frase("média", "mean"), "52"),
        "media2" => (frase("média 2", "mean 2"), "47"),
        "s" => (if duas { "s₁" } else { "s" }, "8"),
        "s2" => ("s₂", "7"),
        "n" => (if duas { "n₁" } else { "n" }, "25"),
        "n2" => ("n₂", "30"),
        "x" if duas => (frase("suc. 1", "succ. 1"), "18"),
        "x" => (frase("sucessos", "successes"), "18"),
        "x2" => (frase("suc. 2", "succ. 2"), "12"),
        "conf" => ("conf. %", "95"),
        "mu0" => ("μ₀", "50"),
        "p0" => ("p₀", "0.5"),
        "sigma0" => ("σ₀", "6"),
        "sigma" => ("σ", "8"),
        "erro_media" => (frase("erro", "error"), "2"),
        "erro_p" => (frase("erro", "error"), "0.03"),
        "p" => (frase("p prév.", "expected p"), "0.5"),
        "diferenca" => (frase("difer.", "diff."), "3"),
        _ => ("α", "0.05"),
    }
}

impl Modo for Inferencia {
    fn id(&self) -> &'static str {
        "inf"
    }

    fn titulo(&self) -> &'static str {
        frase("Inferência", "Inference")
    }

    fn resumo(&self) -> &'static str {
        frase(
            "Intervalos, testes, tamanho de amostra",
            "Intervals, tests, sample size",
        )
    }

    fn teclas(&self) -> &'static [Tecla] {
        frase(&TECLAS, &TECLAS_INGLES)
    }

    fn campos(&self, tecla: &str, _opcao: &str) -> Vec<Campo> {
        let ids = ids(tecla);
        let duas = ids.contains(&"n2");
        ids.iter()
            .map(|id| {
                let (rotulo, padrao) = rotulo_e_padrao(id, duas);
                Campo {
                    id: (*id).to_owned(),
                    rotulo: rotulo.to_owned(),
                    padrao: padrao.replace('.', &marca_decimal().to_string()),
                    tipo: TipoCampo::Numero,
                }
            })
            .collect()
    }

    /// Um p que só tem limite não leva `=`: `p bilateral < 1e−307`.
    fn conta_copiada(&self, linha: &str, resultado: &str) -> String {
        let de_teste = P_BILATERAL.iter().any(|fim| linha.ends_with(fim));
        if de_teste && resultado.starts_with('<') {
            format!("{linha} {resultado}")
        } else {
            format!("{linha} = {resultado}")
        }
    }

    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro> {
        let tecla = entrada.tecla.as_str();
        let valores: Vec<f64> = self
            .campos(tecla, "")
            .iter()
            .map(|campo| {
                let texto = entrada.campos.iter().find(|(id, _)| *id == campo.id);
                ler_numero(&campo.rotulo, texto.map_or("", |(_, texto)| texto))
            })
            .collect::<Result<_, Erro>>()?;
        match (tecla, valores.as_slice()) {
            ("im", &[m, s, n, conf]) => ic_da_media(&Media::nova(m, s, n)?, conf),
            ("ip", &[x, n, conf]) => ic_da_proporcao(&Proporcao::nova(x, n)?, conf),
            ("iv", &[s, n, conf]) => ic_da_variancia(&Desvio::novo(s, n)?, conf),
            ("idm", &[m1, s1, n1, m2, s2, n2, conf]) => {
                ic_das_medias(&DuasMedias::novas([m1, s1, n1, m2, s2, n2])?, conf)
            }
            ("idp", &[x1, n1, x2, n2, conf]) => {
                ic_das_proporcoes(&DuasProporcoes::novas([x1, n1, x2, n2])?, conf)
            }
            ("tm", &[m, s, n, mu]) => teste_da_media(&Media::nova(m, s, n)?, mu),
            ("tp", &[x, n, p0]) => teste_da_proporcao(&Proporcao::nova(x, n)?, p0),
            ("tv", &[s, n, sigma]) => teste_da_variancia(&Desvio::novo(s, n)?, sigma),
            ("t2", &[m1, s1, n1, m2, s2, n2]) => {
                teste_das_medias(&DuasMedias::novas([m1, s1, n1, m2, s2, n2])?)
            }
            ("tp2", &[x1, n1, x2, n2]) => {
                teste_das_proporcoes(&DuasProporcoes::novas([x1, n1, x2, n2])?)
            }
            ("tf", &[s1, n1, s2, n2]) => {
                teste_das_variancias(&DoisDesvios::novos([s1, n1, s2, n2])?)
            }
            ("nm", &[sigma, erro, conf]) => minimo_da_media(sigma, erro, conf),
            ("np", &[p, erro, conf]) => minimo_da_proporcao(p, erro, conf),
            ("pw", &[diferenca, sigma, n, alfa]) => poder(diferenca, sigma, n, alfa),
            ("dc", &[m1, s1, n1, m2, s2, n2]) => {
                Ok(efeito(&DuasMedias::novas([m1, s1, n1, m2, s2, n2])?))
            }
            _ => Err(escolha_uma_conta()),
        }
    }
}

// ------------------------------------------------------------------ números

/// Resultado de um passo. As parcelas levam dois algarismos a mais ([`p`]), para a
/// conta mostrada fechar.
fn r(medida: &Medida) -> String {
    medida.texto(ALGARISMOS_VISOR)
}

fn exata(valor: &Racional) -> Medida {
    Medida::exata(valor)
}

fn real(valor: f64) -> Medida {
    Medida::de_f64(valor)
}

/// Valor digitado, com todos os algarismos.
fn digitado(valor: &Racional) -> String {
    dado(valor.para_f64().0)
}

/// Entre parênteses se for negativo, para vir depois de um sinal.
fn apos_sinal(texto: String) -> String {
    if texto.starts_with('−') {
        format!("({texto})")
    } else {
        texto
    }
}

/// `8²`, ou `(1e200)²`: sem parênteses o quadrado pareceria só do expoente.
fn ao_quadrado(texto: &str) -> String {
    if texto.contains('e') {
        format!("({texto})²")
    } else {
        format!("{texto}²")
    }
}

/// ` = 0,05`, ou ` < 1e−307` quando não cabe em `f64` com todos os algarismos.
fn igual(probabilidade: f64, algarismos: usize) -> String {
    let texto = texto_de_p(&real(probabilidade), algarismos);
    if texto.starts_with('<') {
        format!(" {texto}")
    } else {
        format!(" = {texto}")
    }
}

fn graus_de_liberdade(graus: &Medida) -> String {
    let texto = r(graus);
    if texto == "1" {
        frase("1 grau de liberdade", "1 degree of freedom").to_owned()
    } else {
        frase(
            format!("{texto} graus de liberdade"),
            format!("{texto} degrees of freedom"),
        )
    }
}

// -------------------------------------------------------------------- fatos

type Fato = (String, String);

fn um_fato(nome: &str, valor: impl Into<String>) -> Fato {
    (nome.to_owned(), valor.into())
}

fn atencao(portugues: impl Into<String>, ingles: impl Into<String>) -> Fato {
    let texto = frase(portugues.into(), ingles.into());
    um_fato(frase("Atenção", "Caution"), texto)
}

fn metodo(portugues: &str, ingles: &str) -> Fato {
    um_fato(frase("Método", "Method"), frase(portugues, ingles))
}

fn pede_normal_se_pequena(pequena: bool) -> Option<Fato> {
    pequena.then(|| {
        atencao(
            "com menos de 30 valores numa amostra, só vale se os dados forem perto da normal",
            "with fewer than 30 values in a sample, it only holds if the data are close to normal",
        )
    })
}

fn pede_normal_sempre() -> Fato {
    atencao(
        "só vale se os dados forem perto da normal, mesmo com n grande",
        "it only holds if the data are close to normal, even with a large n",
    )
}

fn poucos_em_wald(poucos: bool) -> Option<Fato> {
    poucos.then(|| {
        atencao(
            "menos de 5 sucessos ou fracassos: o intervalo de Wald acerta menos que a confiança pedida",
            "fewer than 5 successes or failures: the Wald interval covers less than the stated confidence",
        )
    })
}

fn poucos_no_z(poucos: bool, portugues: &str, ingles: &str) -> Option<Fato> {
    poucos.then(|| {
        atencao(
            format!("menos de 5 sucessos ou fracassos esperados sob H₀: o z aproxima mal, e {portugues}"),
            format!("fewer than 5 successes or failures expected under H₀: z is a poor approximation, and {ingles}"),
        )
    })
}

// --------------------------------------------------------------- intervalos

fn confianca(conf: f64) -> String {
    format!("{}%", dado(conf))
}

fn linha_do_intervalo(conf: f64, de_que: &str, metodo: &str) -> String {
    let conf = confianca(conf);
    frase(
        format!("IC de {conf} para {de_que} ({metodo})"),
        format!("{conf} CI for {de_que} ({metodo})"),
    )
}

fn intervalo([de, ate]: [f64; 2]) -> Resultado {
    Resultado::Intervalo { de, ate }
}

/// O visor guarda os limites em `f64`, e mostra até este número de algarismos.
const MAIS_NO_VISOR: usize = 15;

/// Algarismos para os limites não parecerem iguais: os do visor ou, se o intervalo é
/// estreito e longe de zero, os que deixam 4 para a largura dele.
fn algarismos_dos_limites(de: &Medida, ate: &Medida) -> usize {
    const DA_LARGURA: usize = 4;
    let largura = exata(&ate.racional().menos(&de.racional()));
    let maior = if de.aproximado().abs() > ate.aproximado().abs() {
        de
    } else {
        ate
    };
    maior
        .para_subtrair(&largura, DA_LARGURA)
        .max(ALGARISMOS_VISOR)
}

fn estreito_demais(de: &Medida, ate: &Medida) -> Option<Fato> {
    (algarismos_dos_limites(de, ate) > MAIS_NO_VISOR).then(|| {
        atencao(
            "o intervalo é estreito demais para o visor: os limites inteiros estão no passo a passo",
            "the interval is too narrow for the display: the full limits are in the steps",
        )
    })
}

/// `[−0,1; 0,3]`.
fn entre_colchetes(de: &Medida, ate: &Medida) -> String {
    let separa = crate::idioma::separador();
    let n = algarismos_dos_limites(de, ate);
    format!("[{}{separa} {}]", de.texto(n), ate.texto(n))
}

/// A região central, entre −crítico e crítico.
fn centro(lei: &Distribuicao, critico: f64) -> Option<Grafico> {
    Some(curva(lei, &[(-critico, critico)]))
}

fn passo_do_critico(
    letra: &str,
    critico: f64,
    conf: f64,
    graus: Option<&Medida>,
) -> Result<Passo, Erro> {
    let cauda = p(&exata(&inferencia::meia_alfa(conf)?));
    let maiuscula = letra.to_uppercase();
    let graus = graus.map_or_else(String::new, |g| format!(", {}", graus_de_liberdade(g)));
    Ok(passo(
        &frase(
            format!("Ache o {letra} crítico"),
            format!("Find the critical {letra}"),
        ),
        format!(
            "P({maiuscula} > {letra}) = {cauda}{graus}: {letra} = {}",
            r(&real(critico))
        ),
    ))
}

/// Margem e limites, com o centro escrito em `centro`.
fn passos_da_margem(i: &Simetrico, centro: &dyn Fn(usize) -> String) -> [Passo; 2] {
    let n = algarismos_dos_limites(&i.de, &i.ate);
    let conta = |sinal: char, limite: &Medida| {
        let algarismos = i.margem.para_subtrair(limite, ALGARISMOS_PARCELA);
        format!(
            "{} {sinal} {} = {}",
            centro(algarismos),
            i.margem.texto(algarismos),
            limite.texto(n)
        )
    };
    [
        passo(
            frase("Ache a margem de erro", "Find the margin of error"),
            format!(
                "{} · {} = {}",
                p(&real(i.critico)),
                p(&i.erro),
                r(&i.margem)
            ),
        ),
        passo(
            frase("Subtraia e some a margem", "Subtract and add the margin"),
            format!("{}; {}", conta('−', &i.de), conta('+', &i.ate)),
        ),
    ]
}

fn fatos_da_margem(i: &Simetrico, letra: &str, graus: Option<&Medida>) -> Vec<Fato> {
    let mut fatos = vec![
        um_fato(frase("Margem de erro", "Margin of error"), r(&i.margem)),
        um_fato(frase("Erro padrão", "Standard error"), r(&i.erro)),
        um_fato(
            &frase(format!("{letra} crítico"), format!("Critical {letra}")),
            r(&real(i.critico)),
        ),
    ];
    fatos.extend(graus.map(fato_dos_graus));
    fatos.extend(estreito_demais(&i.de, &i.ate));
    fatos
}

fn fato_dos_graus(graus: &Medida) -> Fato {
    um_fato(frase("Graus de liberdade", "Degrees of freedom"), r(graus))
}

fn passo_do_erro_da_media(a: &Media) -> Passo {
    passo(
        frase("Ache o erro padrão", "Find the standard error"),
        format!(
            "{} / √{} = {}",
            digitado(&a.desvio.s),
            a.desvio.n,
            r(&a.erro())
        ),
    )
}

fn ic_da_media(a: &Media, conf: f64) -> Result<Saida, Erro> {
    let i = a.intervalo(conf)?;
    let graus = exata(&a.desvio.graus());
    let mut passos = vec![
        passo_do_erro_da_media(a),
        passo_do_critico("t", i.critico, conf, Some(&graus))?,
    ];
    passos.extend(passos_da_margem(&i, &|_| digitado(&a.media)));
    let mut fatos = fatos_da_margem(&i, "t", Some(&graus));
    fatos.extend(pede_normal_se_pequena(a.desvio.pequena()));
    Ok(Saida {
        linha: linha_do_intervalo(conf, "μ", "t"),
        resultado: intervalo(i.limites),
        passos,
        fatos,
        grafico: centro(&i.lei, i.critico),
    })
}

/// `18 / 25 = 0,72`.
fn divisao_da_proporcao(a: &Proporcao) -> String {
    format!("{} / {} = {}", a.sucessos, a.n, r(&exata(&a.p())))
}

fn ic_da_proporcao(a: &Proporcao, conf: f64) -> Result<Saida, Erro> {
    let i = a.intervalo(conf)?;
    let wald = &i.wald;
    let z = ao_quadrado(&p(&real(wald.critico)));
    let n = algarismos_dos_limites(&i.de, &i.ate);
    let conta = |sinal: char, limite: &Medida| {
        // Duas casas a mais que os limites, para a conta fechar neles.
        let algarismos = i
            .centro
            .para_subtrair(limite, ALGARISMOS_PARCELA)
            .max(n + 2);
        format!(
            "{} {sinal} {} = {}",
            i.centro.texto(algarismos),
            i.margem.texto(algarismos),
            limite.texto(n)
        )
    };
    let passos = vec![
        passo(
            frase("Ache a proporção", "Find the proportion"),
            divisao_da_proporcao(a),
        ),
        passo_do_critico("z", wald.critico, conf, None)?,
        passo(
            frase(
                "Ache o centro de Wilson, (x + z²/2) / (n + z²)",
                "Find the Wilson center, (x + z²/2) / (n + z²)",
            ),
            format!(
                "({} + {z} / 2) / ({} + {z}) = {}",
                a.sucessos,
                a.n,
                r(&i.centro)
            ),
        ),
        passo(
            frase(
                "Ache a margem de Wilson, z · √(x(n − x)/n + z²/4) / (n + z²)",
                "Find the Wilson margin, z · √(x(n − x)/n + z²/4) / (n + z²)",
            ),
            format!(
                "{} · √({} · {} / {} + {z} / 4) / ({} + {z}) = {}",
                p(&real(wald.critico)),
                a.sucessos,
                a.fracassos(),
                a.n,
                a.n,
                r(&i.margem)
            ),
        ),
        passo(
            frase("Subtraia e some a margem", "Subtract and add the margin"),
            format!("{}; {}", conta('−', &i.de), conta('+', &i.ate)),
        ),
    ];
    let mut fatos = vec![
        um_fato(
            frase("Proporção observada", "Observed proportion"),
            r(&wald.centro),
        ),
        um_fato(frase("z crítico", "Critical z"), r(&real(wald.critico))),
        um_fato(
            frase("Intervalo de Wald", "Wald interval"),
            entre_colchetes(&wald.de, &wald.ate),
        ),
    ];
    fatos.extend(estreito_demais(&i.de, &i.ate));
    fatos.extend(poucos_em_wald(a.poucos()));
    if wald.passa_de(0.0, 1.0) {
        fatos.push(atencao(
            "o intervalo de Wald sai de 0 a 1, onde uma proporção não existe",
            "the Wald interval goes outside 0 to 1, where no proportion exists",
        ));
    }
    Ok(Saida {
        linha: linha_do_intervalo(conf, "p", "Wilson"),
        resultado: intervalo(i.limites),
        passos,
        fatos,
        grafico: centro(&wald.lei, wald.critico),
    })
}

/// `(25 − 1) · 8²`.
fn soma_de_quadrados(a: &Desvio) -> String {
    format!("({} − 1) · {}", a.n, ao_quadrado(&digitado(&a.s)))
}

fn ic_da_variancia(a: &Desvio, conf: f64) -> Result<Saida, Erro> {
    let i = a.intervalo(conf)?;
    let graus = exata(&a.graus());
    let quadrados = exata(&a.quadrados());
    let [baixo, cima] = i.criticos.map(real);
    let cauda = p(&exata(&inferencia::meia_alfa(conf)?));
    let n = algarismos_dos_limites(&i.variancia[0], &i.variancia[1]);
    let divide = |critico: &Medida, limite: &Medida| {
        let parcelas = ALGARISMOS_PARCELA.max(n + 2);
        format!(
            "{} / {} = {}",
            quadrados.texto(parcelas),
            critico.texto(parcelas),
            limite.texto(n)
        )
    };
    let passos = vec![
        passo(
            frase("Ache (n − 1) · s²", "Find (n − 1) · s²"),
            format!("{} = {}", soma_de_quadrados(a), r(&quadrados)),
        ),
        passo(
            frase("Ache os χ² críticos", "Find the critical χ² values"),
            format!(
                "P(χ² > c₁) = P(χ² < c₂) = {cauda}, {}: c₁ = {}; c₂ = {}",
                graus_de_liberdade(&graus),
                r(&cima),
                r(&baixo)
            ),
        ),
        passo(
            frase("Divida por cada um", "Divide by each one"),
            format!(
                "{}; {}",
                divide(&cima, &i.variancia[0]),
                divide(&baixo, &i.variancia[1])
            ),
        ),
    ];
    Ok(Saida {
        linha: linha_do_intervalo(conf, "σ²", "χ²"),
        resultado: intervalo(i.limites),
        passos,
        fatos: vec![
            um_fato(
                frase("Intervalo para σ", "Interval for σ"),
                entre_colchetes(&i.desvio[0], &i.desvio[1]),
            ),
            um_fato(
                frase("χ² críticos", "Critical χ² values"),
                format!("{} {} {}", r(&baixo), frase("e", "and"), r(&cima)),
            ),
            fato_dos_graus(&graus),
            pede_normal_sempre(),
        ],
        grafico: Some(curva(&i.lei, &[(i.criticos[0], i.criticos[1])])),
    })
}

fn passo_da_diferenca(a: &DuasMedias) -> Passo {
    passo(
        frase("Ache a diferença", "Find the difference"),
        format!(
            "{} = {}",
            subtracao_das_medias(a),
            r(&exata(&a.diferenca()))
        ),
    )
}

/// `52 − 47`.
fn subtracao_das_medias(a: &DuasMedias) -> String {
    format!(
        "{} − {}",
        digitado(&a.a.media),
        apos_sinal(digitado(&a.b.media))
    )
}

fn passo_do_erro_de_welch(a: &DuasMedias) -> Passo {
    let parcela = |m: &Media| {
        let s = ao_quadrado(&digitado(&m.desvio.s));
        format!("{s} / {}", m.desvio.n)
    };
    passo(
        frase(
            "Ache o erro padrão, √(s₁²/n₁ + s₂²/n₂)",
            "Find the standard error, √(s₁²/n₁ + s₂²/n₂)",
        ),
        format!(
            "√({} + {}) = {}",
            parcela(&a.a),
            parcela(&a.b),
            r(&a.erro())
        ),
    )
}

fn passo_dos_graus_de_welch(a: &DuasMedias) -> Passo {
    let [v1, v2] = [&a.a, &a.b].map(|m| p(&exata(&m.desvio.da_media())));
    let parcela = |v: &str, m: &Media| format!("{} / {}", ao_quadrado(v), m.desvio.n - 1);
    passo(
        frase(
            "Ajuste os graus de liberdade (Welch), com v = s²/n",
            "Adjust the degrees of freedom (Welch), with v = s²/n",
        ),
        format!(
            "({v1} + {v2})² / ({} + {}) = {}",
            parcela(&v1, &a.a),
            parcela(&v2, &a.b),
            r(&exata(&a.graus()))
        ),
    )
}

fn ic_das_medias(a: &DuasMedias, conf: f64) -> Result<Saida, Erro> {
    let i = a.intervalo(conf)?;
    let graus = exata(&a.graus());
    let mut passos = vec![
        passo_da_diferenca(a),
        passo_do_erro_de_welch(a),
        passo_dos_graus_de_welch(a),
        passo_do_critico("t", i.critico, conf, Some(&graus))?,
    ];
    passos.extend(passos_da_margem(&i, &|algarismos| {
        i.centro.texto(algarismos)
    }));
    let mut fatos = vec![um_fato(frase("Diferença", "Difference"), r(&i.centro))];
    fatos.extend(fatos_da_margem(&i, "t", Some(&graus)));
    fatos.extend(pede_normal_se_pequena(a.pequena()));
    Ok(Saida {
        linha: linha_do_intervalo(conf, "μ₁ − μ₂", "Welch"),
        resultado: intervalo(i.limites),
        passos,
        fatos,
        grafico: centro(&i.lei, i.critico),
    })
}

fn passos_das_proporcoes(a: &DuasProporcoes) -> [Passo; 2] {
    let [p1, p2] = [&a.a, &a.b].map(|v| exata(&v.p()));
    let d = exata(&a.diferenca());
    let algarismos = p1
        .para_subtrair(&d, ALGARISMOS_PARCELA)
        .max(p2.para_subtrair(&d, ALGARISMOS_PARCELA));
    [
        passo(
            frase("Ache as proporções", "Find the proportions"),
            format!(
                "{}; {}",
                divisao_da_proporcao(&a.a),
                divisao_da_proporcao(&a.b)
            ),
        ),
        passo(
            frase("Ache a diferença", "Find the difference"),
            format!(
                "{} − {} = {}",
                p1.texto(algarismos),
                p2.texto(algarismos),
                r(&d)
            ),
        ),
    ]
}

fn ic_das_proporcoes(a: &DuasProporcoes, conf: f64) -> Result<Saida, Erro> {
    let i = a.intervalo(conf)?;
    // Com x e n − x inteiros a conta não depende do arredondamento de p̂.
    let parcela = |v: &Proporcao| format!("{} · {} / {}³", v.sucessos, v.fracassos(), v.n);
    let mut passos = passos_das_proporcoes(a).to_vec();
    passos.push(passo(
        frase(
            "Ache o erro padrão, com x(n − x)/n³ de cada amostra",
            "Find the standard error, with x(n − x)/n³ from each sample",
        ),
        format!("√({} + {}) = {}", parcela(&a.a), parcela(&a.b), r(&i.erro)),
    ));
    passos.push(passo_do_critico("z", i.critico, conf, None)?);
    passos.extend(passos_da_margem(&i, &|algarismos| {
        i.centro.texto(algarismos)
    }));
    let mut fatos = vec![um_fato(frase("Diferença", "Difference"), r(&i.centro))];
    fatos.extend(fatos_da_margem(&i, "z", None));
    fatos.extend(poucos_em_wald(a.poucos()));
    if i.passa_de(-1.0, 1.0) {
        fatos.push(atencao(
            "o intervalo sai de −1 a 1, onde uma diferença de proporções não existe",
            "the interval goes outside −1 to 1, where no difference in proportions exists",
        ));
    }
    Ok(Saida {
        linha: linha_do_intervalo(conf, "p₁ − p₂", "Wald"),
        resultado: intervalo(i.limites),
        passos,
        fatos,
        grafico: centro(&i.lei, i.critico),
    })
}

// ------------------------------------------------------------------- testes

/// O que muda de um teste para o outro.
struct Textos {
    h0: String,
    letra: &'static str,
    metodo: Fato,
}

/// Rejeita com p ≤ α. Quando o p do visor se confunde com α, mostra todos os
/// algarismos que decidiram.
fn decisao(p: f64) -> String {
    let decide = if p <= ALFA {
        frase("rejeita H₀", "reject H₀")
    } else {
        frase("não rejeita H₀", "do not reject H₀")
    };
    if p != ALFA && numero(p, ALGARISMOS_VISOR) == dado(ALFA) {
        format!("{decide} (p = {})", numero(p, 17))
    } else {
        decide.to_owned()
    }
}

/// O fim comum a todos os testes: p bilateral no visor, e nos fatos a estatística,
/// os graus e os dois unilaterais.
fn saida_do_teste(
    t: &Teste,
    textos: Textos,
    mut passos: Vec<Passo>,
    avisos: impl IntoIterator<Item = Fato>,
) -> Saida {
    let letra = textos.letra;
    let simetrico = matches!(t.lei, Distribuicao::Normal { .. } | Distribuicao::T { .. });
    let bilateral = real(t.p);
    let menor = t.menor_cauda();
    // O dobro de uma cauda que não cabe também é só um limite.
    let dobro = if menor < MENOR_EXATO {
        igual(t.p, ALGARISMOS_VISOR)
    } else {
        format!(" = 2 · {} = {}", p(&real(menor)), r(&bilateral))
    };
    let graus: Vec<String> = t.graus.iter().map(r).collect();
    let graus = graus.join(frase(" e ", " and "));
    let x = t.estatistica.aproximado().abs().min(f64::MAX);
    let regioes = if simetrico {
        let maiuscula = letra.to_uppercase();
        let titulo = if t.graus.is_empty() {
            frase(
                "Some as duas caudas da normal padrão",
                "Add the two tails of the standard normal",
            )
        } else {
            frase(
                "Some as duas caudas da t de Student",
                "Add the two tails of Student's t",
            )
        };
        let graus = t.graus.first().map(graus_de_liberdade);
        let graus = graus.map_or_else(String::new, |g| format!("{g}: "));
        passos.push(passo(
            titulo,
            format!("{graus}2 · P({maiuscula} > |{letra}|){dobro}"),
        ));
        vec![(f64::NEG_INFINITY, -x), (x, f64::INFINITY)]
    } else {
        let embaixo = t.esquerda < t.direita;
        let sinal = if embaixo { '<' } else { '>' };
        passos.push(passo(
            frase("Ache a menor cauda", "Find the smaller tail"),
            format!(
                "P({letra} {sinal} {}){}, {} {graus}",
                r(&t.estatistica),
                igual(menor, ALGARISMOS_VISOR),
                frase("graus de liberdade:", "degrees of freedom:"),
            ),
        ));
        passos.push(passo(
            frase(
                "Dobre, porque o teste é bilateral",
                "Double it, because the test is two-sided",
            ),
            format!("p{dobro}"),
        ));
        vec![if embaixo {
            (0.0, x)
        } else {
            (x, f64::INFINITY)
        }]
    };
    let mut fatos = vec![
        um_fato(
            &frase(format!("Estatística {letra}"), format!("{letra} statistic")),
            r(&t.estatistica),
        ),
        if t.graus.is_empty() {
            um_fato(
                frase("Distribuição", "Distribution"),
                frase(
                    "normal padrão, sem graus de liberdade",
                    "standard normal, no degrees of freedom",
                ),
            )
        } else {
            um_fato(frase("Graus de liberdade", "Degrees of freedom"), graus)
        },
        um_fato(
            frase("p unilateral à esquerda", "Left one-sided p"),
            texto_de_p(&real(t.esquerda), ALGARISMOS_VISOR),
        ),
        um_fato(
            frase("p unilateral à direita", "Right one-sided p"),
            texto_de_p(&real(t.direita), ALGARISMOS_VISOR),
        ),
        um_fato(
            &frase(
                format!("Com α = {}", dado(ALFA)),
                format!("At α = {}", dado(ALFA)),
            ),
            decisao(t.p),
        ),
        textos.metodo,
    ];
    fatos.extend(avisos);
    Saida {
        linha: format!(
            "H₀: {}, {}",
            textos.h0,
            frase(P_BILATERAL[0], P_BILATERAL[1])
        ),
        resultado: resultado_de_p(&bilateral),
        passos,
        fatos,
        grafico: Some(curva(&t.lei, &regioes)),
    }
}

/// Estatística = diferença / erro padrão, com a subtração escrita por quem chama.
fn passo_da_estatistica(letra: &str, subtracao: &str, erro: &Medida, t: &Teste) -> Passo {
    passo(
        &frase(format!("Calcule {letra}"), format!("Calculate {letra}")),
        format!("({subtracao}) / {} = {}", p(erro), r(&t.estatistica)),
    )
}

fn teste_da_media(a: &Media, mu: f64) -> Result<Saida, Erro> {
    let t = a.teste(mu)?;
    let subtracao = format!("{} − {}", digitado(&a.media), apos_sinal(dado(mu)));
    let passos = vec![
        passo_do_erro_da_media(a),
        passo_da_estatistica("t", &subtracao, &a.erro(), &t),
    ];
    let textos = Textos {
        h0: format!("μ = {}", dado(mu)),
        letra: "t",
        metodo: metodo("t de Student, uma amostra", "Student's t, one sample"),
    };
    let avisos = pede_normal_se_pequena(a.desvio.pequena());
    Ok(saida_do_teste(&t, textos, passos, avisos))
}

fn teste_da_proporcao(a: &Proporcao, p0: f64) -> Result<Saida, Erro> {
    let t = a.teste(p0)?;
    let erro = a.erro_sob(p0);
    let (observada, suposta) = (exata(&a.p()), Racional::do_digitado(p0));
    let d = exata(&a.p().menos(&suposta));
    let algarismos = observada.para_subtrair(&d, ALGARISMOS_PARCELA);
    let subtracao = format!("{} − {}", observada.texto(algarismos), dado(p0));
    let p0_texto = dado(p0);
    let passos = vec![
        passo(
            frase("Ache a proporção", "Find the proportion"),
            divisao_da_proporcao(a),
        ),
        passo(
            frase(
                "Ache o erro padrão sob H₀, √(p₀(1 − p₀)/n)",
                "Find the standard error under H₀, √(p₀(1 − p₀)/n)",
            ),
            format!("√({p0_texto} · (1 − {p0_texto}) / {}) = {}", a.n, r(&erro)),
        ),
        passo_da_estatistica("z", &subtracao, &erro, &t),
    ];
    let textos = Textos {
        h0: format!("p = {p0_texto}"),
        letra: "z",
        metodo: metodo(
            "z, com o erro padrão sob H₀",
            "z, with the standard error under H₀",
        ),
    };
    let avisos = poucos_no_z(
        a.poucos_esperados(&suposta),
        "a binomial exata é melhor",
        "the exact binomial is better",
    );
    Ok(saida_do_teste(&t, textos, passos, avisos))
}

fn teste_da_variancia(a: &Desvio, sigma: f64) -> Result<Saida, Erro> {
    let t = a.teste(sigma)?;
    let passos = vec![passo(
        frase(
            "Calcule χ², (n − 1) · s² / σ₀²",
            "Calculate χ², (n − 1) · s² / σ₀²",
        ),
        format!(
            "{} / {} = {}",
            soma_de_quadrados(a),
            ao_quadrado(&dado(sigma)),
            r(&t.estatistica)
        ),
    )];
    let textos = Textos {
        h0: format!("σ = {}", dado(sigma)),
        letra: "χ²",
        metodo: metodo(
            "χ² de uma variância; p é o dobro da menor cauda",
            "χ² for one variance; p is twice the smaller tail",
        ),
    };
    Ok(saida_do_teste(&t, textos, passos, [pede_normal_sempre()]))
}

fn teste_das_medias(a: &DuasMedias) -> Result<Saida, Erro> {
    let t = a.teste()?;
    let passos = vec![
        passo_do_erro_de_welch(a),
        passo_da_estatistica("t", &subtracao_das_medias(a), &a.erro(), &t),
        passo_dos_graus_de_welch(a),
    ];
    let textos = Textos {
        h0: "μ₁ = μ₂".to_owned(),
        letra: "t",
        metodo: metodo(
            "t de Welch, sem supor variâncias iguais",
            "Welch's t, without assuming equal variances",
        ),
    };
    let avisos = pede_normal_se_pequena(a.pequena());
    Ok(saida_do_teste(&t, textos, passos, avisos))
}

fn teste_das_proporcoes(a: &DuasProporcoes) -> Result<Saida, Erro> {
    let t = a.teste()?;
    let (x, n) = (a.a.sucessos + a.b.sucessos, a.a.n + a.b.n);
    let erro = a.erro_combinado();
    let [p1, p2] = [&a.a, &a.b].map(|v| exata(&v.p()));
    let d = exata(&a.diferenca());
    let algarismos = p1
        .para_subtrair(&d, ALGARISMOS_PARCELA)
        .max(p2.para_subtrair(&d, ALGARISMOS_PARCELA));
    let subtracao = format!("{} − {}", p1.texto(algarismos), p2.texto(algarismos));
    let [proporcoes, _] = passos_das_proporcoes(a);
    let passos = vec![
        proporcoes,
        passo(
            frase(
                "Junte as amostras numa proporção só",
                "Combine the samples into one proportion",
            ),
            format!(
                "({} + {}) / ({} + {}) = {}",
                a.a.sucessos,
                a.b.sucessos,
                a.a.n,
                a.b.n,
                r(&exata(&a.combinada()))
            ),
        ),
        passo(
            frase(
                "Ache o erro padrão, √(p(1 − p)(1/n₁ + 1/n₂)) com o p das duas juntas",
                "Find the standard error, √(p(1 − p)(1/n₁ + 1/n₂)) with the combined p",
            ),
            // x/n e (n − x)/n no lugar de p e 1 − p: sem arredondamento no meio.
            format!(
                "√({x} / {n} · {} / {n} · (1 / {} + 1 / {})) = {}",
                n - x,
                a.a.n,
                a.b.n,
                r(&erro)
            ),
        ),
        passo_da_estatistica("z", &subtracao, &erro, &t),
    ];
    let textos = Textos {
        h0: "p₁ = p₂".to_owned(),
        letra: "z",
        metodo: metodo(
            "z, com a proporção combinada",
            "z, with the combined proportion",
        ),
    };
    let avisos = poucos_no_z(
        a.poucos_esperados(),
        "o teste exato de Fisher é melhor",
        "Fisher's exact test is better",
    );
    Ok(saida_do_teste(&t, textos, passos, avisos))
}

fn teste_das_variancias(a: &DoisDesvios) -> Result<Saida, Erro> {
    let t = a.teste()?;
    let [s1, s2] = [&a.a, &a.b].map(|v| ao_quadrado(&digitado(&v.s)));
    let passos = vec![passo(
        frase(
            "Divida as variâncias, s₁² / s₂²",
            "Divide the variances, s₁² / s₂²",
        ),
        format!("{s1} / {s2} = {}", r(&t.estatistica)),
    )];
    let textos = Textos {
        h0: "σ₁ = σ₂".to_owned(),
        letra: "F",
        metodo: metodo(
            "F = s₁²/s₂²; p é o dobro da menor cauda",
            "F = s₁²/s₂²; p is twice the smaller tail",
        ),
    };
    Ok(saida_do_teste(&t, textos, passos, [pede_normal_sempre()]))
}

// ------------------------------------------------- amostra, poder e efeito

/// O valor da fórmula, com os algarismos que mostram de que lado do inteiro está.
fn antes_de_arredondar(m: &Minimo) -> String {
    let curto = m.valor.texto(ALGARISMOS_VISOR);
    let valor = m.valor.aproximado();
    let engana = valor.fract() != 0.0 && numero(valor.round(), ALGARISMOS_VISOR) == curto;
    if engana { m.valor.texto(17) } else { curto }
}

fn saida_do_minimo(
    m: &Minimo,
    conf: f64,
    (titulo, conta): (&str, String),
    avisos: impl IntoIterator<Item = Fato>,
) -> Result<Saida, Erro> {
    let valor = antes_de_arredondar(m);
    // Até 1e12 o inteiro sai com todos os algarismos.
    let n = numero(m.n, 15);
    let conf_texto = confianca(conf);
    let mut fatos = vec![um_fato(
        frase("z crítico", "Critical z"),
        r(&real(m.critico)),
    )];
    fatos.extend(avisos);
    Ok(Saida {
        linha: frase(
            format!("n mínimo com {conf_texto} de confiança"),
            format!("Minimum n at {conf_texto} confidence"),
        ),
        resultado: Resultado::Numero {
            texto: n.clone(),
            valor: Some(m.n),
        },
        passos: vec![
            passo_do_critico("z", m.critico, conf, None)?,
            passo(titulo, format!("{conta} = {valor}")),
            passo(
                frase("Arredonde para cima", "Round up"),
                format!("{valor} → {n}"),
            ),
        ],
        fatos,
        grafico: None,
    })
}

fn minimo_da_media(sigma: f64, erro: f64, conf: f64) -> Result<Saida, Erro> {
    let m = inferencia::minimo_da_media(sigma, erro, conf)?;
    let conta = format!(
        "({} · {} / {})²",
        p(&real(m.critico)),
        dado(sigma),
        dado(erro)
    );
    let titulo = frase("Aplique (z · σ / erro)²", "Apply (z · σ / error)²");
    let avisos = pede_normal_se_pequena(inferencia::amostra_pequena(m.n));
    saida_do_minimo(&m, conf, (titulo, conta), avisos)
}

fn minimo_da_proporcao(prevista: f64, erro: f64, conf: f64) -> Result<Saida, Erro> {
    let m = inferencia::minimo_da_proporcao(prevista, erro, conf)?;
    let q = dado(prevista);
    let conta = format!(
        "{} · {q} · (1 − {q}) / {}",
        ao_quadrado(&p(&real(m.critico))),
        ao_quadrado(&dado(erro))
    );
    let titulo = frase(
        "Aplique z² · p · (1 − p) / erro²",
        "Apply z² · p · (1 − p) / error²",
    );
    let poucos = inferencia::poucos_com(m.n, prevista).then(|| {
        atencao(
            "com este n esperam-se menos de 5 sucessos ou fracassos, e a fórmula pela normal aproxima mal",
            "this n gives fewer than 5 expected successes or failures, and the normal formula is a poor approximation",
        )
    });
    saida_do_minimo(&m, conf, (titulo, conta), poucos)
}

fn poder(diferenca: f64, sigma: f64, n: f64, alfa: f64) -> Result<Saida, Erro> {
    let c = inferencia::poder(diferenca, sigma, n, alfa)?;
    let z = p(&real(c.critico));
    let desloca = fator(&c.deslocamento, p(&c.deslocamento));
    let soma = if c.acima.min(c.abaixo) < MENOR_EXATO {
        // A outra parcela não muda nenhum algarismo.
        r(&real(c.poder))
    } else {
        format!(
            "{} + {} = {}",
            p(&real(c.acima)),
            p(&real(c.abaixo)),
            r(&real(c.poder))
        )
    };
    let passos = vec![
        passo(
            frase("Ache o z crítico", "Find the critical z"),
            format!(
                "P(Z > z) = {}: z = {}",
                p(&exata(&c.meia_alfa)),
                r(&real(c.critico))
            ),
        ),
        passo(
            frase(
                "Ache o deslocamento, diferença · √n / σ",
                "Find the shift, difference · √n / σ",
            ),
            format!(
                "{} · √{} / {} = {}",
                dado(diferenca),
                dado(n),
                dado(sigma),
                r(&c.deslocamento)
            ),
        ),
        passo(
            frase(
                "Ache a área além de cada crítico, com a normal deslocada",
                "Find the area beyond each critical value, with the shifted normal",
            ),
            format!(
                "P(Z > {z} − {desloca}){}; P(Z < −{z} − {desloca}){}",
                igual(c.acima, ALGARISMOS_VISOR),
                igual(c.abaixo, ALGARISMOS_VISOR)
            ),
        ),
        passo(frase("Some as duas", "Add them"), soma),
    ];
    let mut fatos = vec![
        um_fato(
            frase("Erro tipo II (β)", "Type II error (β)"),
            texto_de_p(&real(c.beta), ALGARISMOS_VISOR),
        ),
        um_fato(frase("z crítico", "Critical z"), r(&real(c.critico))),
        metodo("z bilateral, com σ conhecido", "two-sided z, with known σ"),
    ];
    fatos.extend(pede_normal_se_pequena(inferencia::amostra_pequena(n)));
    // Um deslocamento enorme não deixa a largura da normal aparecer no eixo.
    let lei = Distribuicao::nova("N", &[c.deslocamento.aproximado(), 1.0]).ok();
    let rejeicao = [(f64::NEG_INFINITY, -c.critico), (c.critico, f64::INFINITY)];
    Ok(Saida {
        linha: frase(
            format!(
                "Poder para detectar {} com α = {}",
                dado(diferenca),
                dado(alfa)
            ),
            format!("Power to detect {} at α = {}", dado(diferenca), dado(alfa)),
        ),
        resultado: resultado(&real(c.poder)),
        passos,
        fatos,
        grafico: lei.map(|lei| curva(&lei, &rejeicao)),
    })
}

/// Faixas de J. Cohen, "A power primer", Psychological Bulletin 112 (1992).
/// Abaixo de 0,2 o nome é do uso corrente, não dele.
fn leitura(modulo: f64) -> &'static str {
    if modulo < 0.2 {
        frase("desprezível", "negligible")
    } else if modulo < 0.5 {
        frase("pequeno", "small")
    } else if modulo < 0.8 {
        frase("médio", "medium")
    } else {
        frase("grande", "large")
    }
}

fn efeito(a: &DuasMedias) -> Saida {
    let (d, combinado) = (a.efeito(), a.desvio_combinado());
    let parcela = |m: &Media| {
        let s = ao_quadrado(&digitado(&m.desvio.s));
        format!("{} · {s}", m.desvio.n - 1)
    };
    let graus = a.a.desvio.n + a.b.desvio.n - 2;
    let passos = vec![
        passo(
            frase(
                "Junte os desvios, com pesos n − 1",
                "Pool the standard deviations, weighted by n − 1",
            ),
            format!(
                "√(({} + {}) / {graus}) = {}",
                parcela(&a.a),
                parcela(&a.b),
                r(&combinado)
            ),
        ),
        passo(
            frase("Divida a diferença", "Divide the difference"),
            format!(
                "({}) / {} = {}",
                subtracao_das_medias(a),
                p(&combinado),
                r(&d)
            ),
        ),
    ];
    Saida {
        linha: frase(
            "d de Cohen, com o desvio combinado",
            "Cohen's d, with the pooled standard deviation",
        )
        .to_owned(),
        resultado: resultado(&d),
        passos,
        fatos: vec![
            um_fato(
                frase("Leitura usual (Cohen)", "Usual reading (Cohen)"),
                leitura(d.aproximado().abs()),
            ),
            um_fato(
                frase("Desvio combinado", "Pooled standard deviation"),
                r(&combinado),
            ),
            um_fato(frase("Diferença", "Difference"), r(&exata(&a.diferenca()))),
        ],
        grafico: None,
    }
}
