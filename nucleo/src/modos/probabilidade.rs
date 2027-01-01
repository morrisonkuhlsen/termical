//! Probabilidade: as 15 distribuições, com os cinco eventos e o quantil.
//!
//! A conta está em [`crate::distribuicoes`]; aqui ficam as teclas, os campos, o
//! passo a passo e o gráfico.

use crate::distribuicoes::{Chance, Distribuicao, Evento, Momento, diferenca, na_faixa, z_do_log};
use crate::formato::{ALGARISMOS_VISOR, ler_numero, numero, numero_com_erro, para_campo};
use crate::idioma::{frase, marca_decimal, separador};
use crate::modo::{
    Acao, Campo, Entrada, Erro, Grafico, Modo, Passo, Resultado, Saida, Tecla, TipoCampo,
};

/// O que a pessoa digitou volta inteiro: 15 algarismos sempre cabem num `f64`.
const ALGARISMOS_DIGITADOS: usize = 15;
/// Parcelas do passo a passo levam dois algarismos a mais que o resultado, para
/// a conta refeita à mão chegar nele.
const ALGARISMOS_PARCELA: usize = 12;
/// Abaixo disto o `f64` começa a perder algarismos: o visor diz só que é menor.
const MENOR_EXATO: f64 = 1e-307;
/// Erro relativo que `1−P` pode deixar em p: não chega aos algarismos do visor.
const FOLGA_DA_TROCA: f64 = 1e-11;
/// Entre a conta e a lei de X, na linha acima do resultado.
const LEI: &str = ", X ~ ";
/// Até esta quantidade, os valores e as parcelas são escritos um a um.
const POUCOS: f64 = 5.0;

pub struct Probabilidade;

/// Id, rótulo (pt, en) e valor inicial, com ponto decimal.
type CampoFixo = (&'static str, [&'static str; 2], &'static str);

struct Ficha {
    id: &'static str,
    rotulo: [&'static str; 2],
    nome: [&'static str; 2],
    parametros: &'static [CampoFixo],
    /// Valores iniciais de a e b: perto dos quantis 0,8 e 0,95.
    a: &'static str,
    b: &'static str,
    /// Ids de a, b e das duas probabilidades do quantil.
    ids: [&'static str; 4],
}

macro_rules! ficha {
    ($id:literal, $rotulo:expr, $nome:expr, [$(($campo:literal, $r:expr, $p:literal)),*], $a:literal, $b:literal) => {
        Ficha {
            id: $id,
            rotulo: $rotulo,
            nome: $nome,
            parametros: &[$((concat!($id, ".", $campo), $r, $p)),*],
            a: $a,
            b: $b,
            ids: [
                concat!($id, ".a"),
                concat!($id, ".b"),
                concat!($id, ".q"),
                concat!($id, ".qs"),
            ],
        }
    };
}

const FICHAS: [Ficha; 15] = [
    ficha!(
        "N",
        ["N", "N"],
        ["Normal", "Normal"],
        [
            ("mu", ["média μ", "mean μ"], "0"),
            ("sigma", ["desvio σ", "sd σ"], "1")
        ],
        "1.96",
        "2.58"
    ),
    ficha!(
        "t",
        ["t", "t"],
        ["t de Student", "Student's t"],
        [("nu", ["graus ν", "df ν"], "10")],
        "0.88",
        "1.8"
    ),
    ficha!(
        "Q",
        ["χ²", "χ²"],
        ["Qui-quadrado", "Chi-squared"],
        [("nu", ["graus ν", "df ν"], "5")],
        "7.3",
        "11"
    ),
    ficha!(
        "F",
        ["F", "F"],
        ["F de Snedecor", "Snedecor's F"],
        [
            ("nu1", ["graus ν₁", "df ν₁"], "3"),
            ("nu2", ["graus ν₂", "df ν₂"], "20")
        ],
        "1.7",
        "3.1"
    ),
    ficha!(
        "U",
        ["U", "U"],
        ["Uniforme", "Uniform"],
        [("min", ["mín.", "min"], "0"), ("max", ["máx.", "max"], "1")],
        "0.8",
        "0.95"
    ),
    ficha!(
        "E",
        ["Exp", "Exp"],
        ["Exponencial", "Exponential"],
        [("taxa", ["taxa λ", "rate λ"], "1")],
        "1.6",
        "3"
    ),
    ficha!(
        "G",
        ["Gama", "Gamma"],
        ["Gama", "Gamma"],
        [
            ("alfa", ["forma α", "shape α"], "2"),
            ("beta", ["taxa β", "rate β"], "1")
        ],
        "3",
        "4.7"
    ),
    ficha!(
        "B",
        ["Beta", "Beta"],
        ["Beta", "Beta"],
        [("alfa", ["α", "α"], "2"), ("beta", ["β", "β"], "5")],
        "0.42",
        "0.58"
    ),
    ficha!(
        "L",
        ["LogN", "LogN"],
        ["Log-normal", "Log-normal"],
        [
            ("mu", ["μ do log", "log mean μ"], "0"),
            ("sigma", ["σ do log", "log sd σ"], "0.5")
        ],
        "1.5",
        "2.3"
    ),
    ficha!(
        "W",
        ["Weib", "Weib"],
        ["Weibull", "Weibull"],
        [
            ("k", ["forma k", "shape k"], "1.5"),
            ("lambda", ["escala λ", "scale λ"], "1")
        ],
        "1.4",
        "2.1"
    ),
    ficha!(
        "Bin",
        ["Bin", "Bin"],
        ["Binomial", "Binomial"],
        [("n", ["n", "n"], "10"), ("p", ["p", "p"], "0.3")],
        "4",
        "5"
    ),
    ficha!(
        "P",
        ["Poi", "Poi"],
        ["Poisson", "Poisson"],
        [("taxa", ["taxa λ", "rate λ"], "4")],
        "6",
        "8"
    ),
    ficha!(
        "Geo",
        ["Geo", "Geo"],
        [
            "Geométrica (tentativas até o 1º sucesso)",
            "Geometric (trials until the 1st success)"
        ],
        [("p", ["p", "p"], "0.2")],
        "8",
        "14"
    ),
    ficha!(
        "BN",
        ["BinN", "NBin"],
        [
            "Binomial negativa (tentativas até o r-ésimo sucesso)",
            "Negative binomial (trials until the r-th success)"
        ],
        [("r", ["r", "r"], "3"), ("p", ["p", "p"], "0.4")],
        "10",
        "14"
    ),
    ficha!(
        "H",
        ["Hiper", "Hyper"],
        ["Hipergeométrica", "Hypergeometric"],
        [
            ("N", ["total N", "total N"], "50"),
            ("K", ["suc. K", "succ. K"], "10"),
            ("n", ["amos. n", "sample n"], "5")
        ],
        "2",
        "3"
    ),
];

const EVENTOS: [(&str, &str, [&str; 2]); 5] = [
    ("<=", "≤", ["Até a", "At most a"]),
    ("<", "<", ["Menos que a", "Less than a"]),
    (">=", "≥", ["Pelo menos a", "At least a"]),
    (">", ">", ["Mais que a", "More than a"]),
    ("in", "a…b", ["De a até b", "From a to b"]),
];

const fn teclas(i: usize) -> [Tecla; 20] {
    let mut saida = [Tecla {
        id: "",
        rotulo: "",
        nome: "",
        acao: Acao::Escolhe,
    }; 20];
    let mut n = 0;
    while n < 20 {
        if n < 15 {
            let f = &FICHAS[n];
            saida[n].id = f.id;
            saida[n].rotulo = f.rotulo[i];
            saida[n].nome = f.nome[i];
        } else {
            let (id, rotulo, nome) = EVENTOS[n - 15];
            saida[n] = Tecla {
                id,
                rotulo,
                nome: nome[i],
                acao: Acao::Opcao,
            };
        }
        n += 1;
    }
    saida
}

const fn extras(i: usize) -> [Tecla; 2] {
    [
        Tecla {
            id: "compl",
            rotulo: "1−P",
            nome: ["Complemento", "Complement"][i],
            acao: Acao::Opcao,
        },
        Tecla {
            id: "quantil",
            rotulo: "P→x",
            nome: ["Quantil", "Quantile"][i],
            acao: Acao::Opcao,
        },
    ]
}

const TECLAS: [Tecla; 20] = teclas(0);
const TECLAS_INGLES: [Tecla; 20] = teclas(1);
const EXTRAS: [Tecla; 2] = extras(0);
const EXTRAS_INGLES: [Tecla; 2] = extras(1);

/// A conta pedida pela opção.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Opcao {
    Ate,
    Menor,
    AoMenos,
    Maior,
    Entre,
    /// x com P(X ≤ x) = p.
    QuantilAte,
    /// x com P(X > x) = p.
    QuantilAcima,
}

impl Opcao {
    /// Vazia ou desconhecida vale a inicial.
    fn ler(texto: &str) -> Self {
        match texto {
            "<=" => Self::Ate,
            "<" => Self::Menor,
            ">=" => Self::AoMenos,
            "in" => Self::Entre,
            "q<=" => Self::QuantilAte,
            "q>" => Self::QuantilAcima,
            _ => Self::Maior,
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Ate => "<=",
            Self::Menor => "<",
            Self::AoMenos => ">=",
            Self::Maior => ">",
            Self::Entre => "in",
            Self::QuantilAte => "q<=",
            Self::QuantilAcima => "q>",
        }
    }

    fn quantil(self) -> bool {
        matches!(self, Self::QuantilAte | Self::QuantilAcima)
    }

    /// Tecla de evento que fica acesa.
    fn tecla(self) -> &'static str {
        match self {
            Self::QuantilAte => "<=",
            Self::QuantilAcima => ">",
            outra => outra.id(),
        }
    }
}

fn ficha(tecla: &str) -> Option<&'static Ficha> {
    FICHAS.iter().find(|f| f.id == tecla)
}

/// A probabilidade da outra cauda que pede o mesmo k que `p`; `outra` é 1 − p.
///
/// Quando p é uma acumulada vinda da memória, 1 − p já perdeu os últimos
/// algarismos e pode cair do lado errado do degrau. Aí vale a outra cauda do
/// próprio k, calculada direto.
fn outra_com_o_mesmo_k(d: &Distribuicao, p: f64, outra: f64, acima: bool) -> Option<f64> {
    let pede = |valor: f64, acima: bool| {
        if acima {
            d.quantil_superior(valor)
        } else {
            d.quantil(valor)
        }
    };
    // Sem k não há o que guardar: o visor já diz por quê.
    let Ok(k) = pede(p, acima) else {
        return Some(outra);
    };
    let guarda = |valor: f64| pede(valor, !acima) == Ok(k);
    if guarda(outra) {
        return Some(outra);
    }
    let c = d.caudas(k).ok()?;
    let direta = if acima { c.ate } else { c.acima };
    // Mais longe que o erro de 1 − p já seria outra probabilidade.
    ((direta - outra).abs() <= 2.0 * f64::EPSILON && guarda(direta)).then_some(direta)
}

/// Id, rótulo e valor inicial dos campos depois dos parâmetros.
fn campos_do_evento(f: &Ficha, opcao: Opcao) -> Vec<(&'static str, &'static str, &'static str)> {
    let [a, b, q, qs] = f.ids;
    match opcao {
        Opcao::Entre => vec![(a, "a", f.a), (b, "b", f.b)],
        // Dois campos, porque ≤ e > pedem probabilidades diferentes; de saída os
        // dois dão o mesmo x, e 1−P leva 1 − p de um para o outro.
        Opcao::QuantilAte => vec![(q, "P(X ≤ x)", "0.95")],
        Opcao::QuantilAcima => vec![(qs, "P(X > x)", "0.05")],
        _ => vec![(a, "a", f.a)],
    }
}

impl Modo for Probabilidade {
    fn id(&self) -> &'static str {
        "prob"
    }

    fn titulo(&self) -> &'static str {
        frase("Probabilidade", "Probability")
    }

    fn resumo(&self) -> &'static str {
        frase(
            "15 distribuições, com quantil",
            "15 distributions, with quantiles",
        )
    }

    fn teclas(&self) -> &'static [Tecla] {
        frase(&TECLAS, &TECLAS_INGLES)
    }

    fn extras(&self) -> &'static [Tecla] {
        frase(&EXTRAS, &EXTRAS_INGLES)
    }

    fn campos(&self, tecla: &str, opcao: &str) -> Vec<Campo> {
        let Some(f) = ficha(tecla) else {
            return Vec::new();
        };
        let campo = |id: &str, rotulo: &str, padrao: &str| Campo {
            id: id.to_owned(),
            rotulo: rotulo.to_owned(),
            padrao: padrao.replace('.', &marca_decimal().to_string()),
            tipo: TipoCampo::Numero,
        };
        let parametros = f
            .parametros
            .iter()
            .map(|(id, r, padrao)| campo(id, frase(r[0], r[1]), padrao));
        let evento = campos_do_evento(f, Opcao::ler(opcao));
        parametros
            .chain(evento.iter().map(|(id, r, padrao)| campo(id, r, padrao)))
            .collect()
    }

    /// A lei vem antes: no fim, `X ~ N(0; 1) = 0,025` igualaria a lei ao número.
    fn conta_copiada(&self, linha: &str, resultado: &str) -> String {
        let (conta, lei) = linha.rsplit_once(LEI).unwrap_or((linha, ""));
        // Só o quantil já traz um `=`: ali o resultado é o x.
        let fim = if conta.contains(" = ") {
            format!("{} x = {resultado}", separador())
        } else if resultado.starts_with('<') {
            format!(" {resultado}")
        } else {
            format!(" = {resultado}")
        };
        format!("X ~ {lei}: {conta}{fim}")
    }

    fn campo_inicial(&self, tecla: &str, _opcao: &str) -> usize {
        ficha(tecla).map_or(0, |f| f.parametros.len())
    }

    fn opcao_inicial(&self) -> &'static str {
        Opcao::Maior.id()
    }

    fn troca(&self, tecla: &str, opcao: &str) -> Option<&'static str> {
        use Opcao::{AoMenos, Ate, Entre, Maior, Menor, QuantilAcima, QuantilAte};
        let nova = match (tecla, Opcao::ler(opcao)) {
            ("<=", o) if o.quantil() => QuantilAte,
            (">", o) if o.quantil() => QuantilAcima,
            ("<=", _) | ("compl", Maior) | ("quantil", QuantilAte) => Ate,
            (">", _) | ("compl", Ate) | ("quantil", QuantilAcima) => Maior,
            ("<", _) | ("compl", AoMenos) => Menor,
            (">=", _) | ("compl", Menor) => AoMenos,
            ("in", _) => Entre,
            ("compl", QuantilAte) | ("quantil", Maior | AoMenos) => QuantilAcima,
            ("compl", QuantilAcima) | ("quantil", _) => QuantilAte,
            // O contrário de a…b são dois pedaços.
            _ => return None,
        };
        Some(nova.id())
    }

    /// No quantil, `1−P` leva 1 − p para a outra cauda: o x fica o mesmo.
    fn leva(&self, tecla: &str, entrada: &Entrada) -> Option<Vec<(String, String)>> {
        let opcao = Opcao::ler(&entrada.opcao);
        if tecla != "compl" || !opcao.quantil() {
            return Some(Vec::new());
        }
        let f = ficha(&entrada.tecla)?;
        let ids = f.ids;
        let acima = opcao == Opcao::QuantilAcima;
        let (daqui, dali) = if !acima {
            (ids[2], ids[3])
        } else {
            (ids[3], ids[2])
        };
        let ler = |id: &str| {
            let texto = entrada.campos.iter().find(|(campo, _)| campo == id);
            texto.and_then(|(_, texto)| ler_numero("", texto).ok())
        };
        let p = ler(daqui);
        // Sem uma probabilidade não há o que levar, e o visor já diz o que falta.
        let Some(p) = p.filter(|p| *p > 0.0 && *p < 1.0) else {
            return Some(Vec::new());
        };
        let outra = diferenca(1.0, p);
        // 1 − 1e−20 não cabe num `f64`: iria virar 1, ou outro x.
        if (diferenca(1.0, outra) / p - 1.0).abs() > FOLGA_DA_TROCA {
            return None;
        }
        let parametros: Option<Vec<f64>> = f.parametros.iter().map(|(id, ..)| ler(id)).collect();
        let lei = parametros.and_then(|ps| Distribuicao::nova(f.id, &ps).ok());
        let outra = match lei {
            Some(d) if d.discreta() => outra_com_o_mesmo_k(&d, p, outra, acima)?,
            _ => outra,
        };
        Some(vec![(
            dali.to_owned(),
            para_campo(outra, TipoCampo::Numero),
        )])
    }

    fn acende(&self, tecla: &str, opcao: &str) -> bool {
        let agora = Opcao::ler(opcao);
        tecla == agora.tecla() || (tecla == "quantil" && agora.quantil())
    }

    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro> {
        let Some(f) = ficha(&entrada.tecla) else {
            return Err(Erro(
                frase(
                    "Escolha uma das distribuições do teclado",
                    "Choose one of the distributions",
                )
                .to_owned(),
            ));
        };
        let opcao = Opcao::ler(&entrada.opcao);
        let ler = |id: &str, rotulo: &str| {
            let texto = entrada.campos.iter().find(|(campo, _)| campo == id);
            ler_numero(rotulo, texto.map_or("", |(_, texto)| texto))
        };
        let parametros = f
            .parametros
            .iter()
            .map(|(id, r, _)| ler(id, frase(r[0], r[1])))
            .collect::<Result<Vec<f64>, Erro>>()?;
        let valores = campos_do_evento(f, opcao)
            .iter()
            .map(|(id, r, _)| ler(id, r))
            .collect::<Result<Vec<f64>, Erro>>()?;
        let lei = Lei {
            d: Distribuicao::nova(f.id, &parametros)?,
            nome: nome_da_lei(f, &parametros),
        };
        if !opcao.quantil() {
            // Acima disto (x − μ)/σ poderia não caber num `f64`.
            let nomes = [
                ["O valor de a", "The value of a"],
                ["O valor de b", "The value of b"],
            ];
            for (nome, valor) in nomes.into_iter().zip(&valores) {
                na_faixa(nome, *valor, -1e200, 1e200)?;
            }
        }
        let a = valores[0];
        match opcao {
            Opcao::Ate => lei.evento(Evento::Ate(a)),
            Opcao::Menor => lei.evento(Evento::Menor(a)),
            Opcao::AoMenos => lei.evento(Evento::AoMenos(a)),
            Opcao::Maior => lei.evento(Evento::Maior(a)),
            Opcao::Entre => lei.evento(Evento::Entre(a, valores[1])),
            Opcao::QuantilAte => lei.quantil(a, false),
            Opcao::QuantilAcima => lei.quantil(a, true),
        }
    }
}

// ------------------------------------------------------------------- textos

/// Valor digitado, ou exato.
fn n(valor: f64) -> String {
    numero(valor, ALGARISMOS_DIGITADOS)
}

/// Resultado de conta.
fn r(valor: f64) -> String {
    numero(valor, ALGARISMOS_VISOR)
}

/// Parcela de uma conta mostrada.
fn parcela(valor: f64) -> String {
    numero(valor, ALGARISMOS_PARCELA)
}

/// Entre parênteses se for negativo, para vir depois de um operador.
fn operando(valor: f64) -> String {
    if valor < 0.0 {
        format!("({})", n(valor))
    } else {
        n(valor)
    }
}

/// `possivel` separa o zero de verdade do que só é pequeno demais para um `f64`.
fn probabilidade(p: f64, possivel: bool) -> String {
    if possivel && p < MENOR_EXATO {
        format!("< {}", numero(MENOR_EXATO, 1))
    } else {
        r(p)
    }
}

/// ` = 0,05`, ou ` < 1e−307` quando não cabe.
fn igual(p: f64) -> String {
    if p < MENOR_EXATO {
        format!(" {}", probabilidade(p, true))
    } else {
        format!(" = {}", r(p))
    }
}

/// ` = 0,41 ≥ 0,4`, com os algarismos que deixam a comparação verdadeira para quem
/// lê: 0,4119014739 e 0,411901474 parecem iguais, ou trocados, se um deles vem
/// arredondado demais.
fn comparado(p: f64, sinal: char, alvo: f64) -> String {
    if p < MENOR_EXATO {
        return format!("{} {sinal} {}", igual(p), n(alvo));
    }
    let arredonda = |v: f64, algarismos: usize| -> f64 {
        format!("{v:.*e}", algarismos - 1).parse().unwrap_or(v)
    };
    for (a, b) in [
        (ALGARISMOS_VISOR, ALGARISMOS_DIGITADOS),
        (ALGARISMOS_DIGITADOS, ALGARISMOS_DIGITADOS),
        (17, 17),
    ] {
        let (x, y) = (arredonda(p, a), arredonda(alvo, b));
        let vale = match sinal {
            '<' => x < y,
            '>' => x > y,
            '≤' => x <= y,
            _ => x >= y,
        };
        if vale {
            return format!(" = {} {sinal} {}", numero(p, a), numero(alvo, b));
        }
    }
    // Diferem só pela folga do quantil, de poucas unidades na última casa.
    format!(" = {0} {sinal} {0}", n(alvo))
}

fn passo(titulo: &str, conta: impl Into<String>) -> Passo {
    Passo {
        titulo: titulo.to_owned(),
        conta: conta.into(),
    }
}

/// `N(100; 15²)`, `Gama(2; 1)`.
fn nome_da_lei(f: &Ficha, parametros: &[f64]) -> String {
    let mut textos: Vec<String> = parametros.iter().map(|v| n(*v)).collect();
    if f.id == "N" && parametros[1] != 1.0 {
        textos[1] = if textos[1].contains('e') {
            // Sem parênteses, 1e−6² parece dez elevado a −6².
            format!("({})²", textos[1])
        } else {
            format!("{}²", textos[1])
        };
    }
    let nome = frase(f.rotulo[0], f.rotulo[1]);
    format!("{nome}({})", textos.join(&format!("{} ", separador())))
}

fn momento(m: Momento, feminino: bool) -> String {
    match m {
        Momento::Valor(v) => r(v),
        Momento::Infinito => {
            let portugues = if feminino { "infinita" } else { "infinito" };
            frase(portugues, "infinite").to_owned()
        }
        Momento::NaoExiste => frase("não existe", "does not exist").to_owned(),
    }
}

/// `P(X > 1,96)`.
fn escrever(evento: Evento) -> String {
    match evento {
        Evento::Ate(a) => format!("P(X ≤ {})", n(a)),
        Evento::Menor(a) => format!("P(X < {})", n(a)),
        Evento::AoMenos(a) => format!("P(X ≥ {})", n(a)),
        Evento::Maior(a) => format!("P(X > {})", n(a)),
        Evento::Entre(a, b) => format!("P({} ≤ X ≤ {})", n(a), n(b)),
    }
}

// ------------------------------------------------------------------ a conta

struct Lei {
    d: Distribuicao,
    nome: String,
}

impl Lei {
    fn evento(&self, evento: Evento) -> Result<Saida, Erro> {
        let chance = self.d.probabilidade(evento)?;
        let faixa = self.d.faixa(evento);
        let certo = faixa == Some(self.d.suporte());
        let passos = match faixa {
            None => vec![self.passo_sem_valores(evento)],
            Some(f) if self.d.discreta() => self.passos_discretos(evento, f, chance),
            Some(f) => self.passos_continuos(evento, f, chance)?,
        };
        let sumiu = faixa.is_some() && chance.p < MENOR_EXATO;
        let mut fatos = vec![(
            frase("Complemento", "Complement").to_owned(),
            probabilidade(chance.complemento, !certo),
        )];
        fatos.extend(self.fatos());
        Ok(Saida {
            linha: format!("{}{LEI}{}", escrever(evento), self.nome),
            resultado: Resultado::Numero {
                texto: probabilidade(chance.p, faixa.is_some()),
                valor: (!sumiu).then_some(chance.p),
            },
            passos,
            fatos,
            grafico: Some(self.grafico(faixa)),
        })
    }

    fn quantil(&self, p: f64, acima: bool) -> Result<Saida, Erro> {
        let x = if acima {
            self.d.quantil_superior(p)?
        } else {
            self.d.quantil(p)?
        };
        let evento = if acima {
            Evento::Maior(x)
        } else {
            Evento::Ate(x)
        };
        let obtida = self.d.probabilidade(evento)?.p;
        let faixa = self.d.faixa(evento);
        let resposta = self.x_do_quantil(x);
        let texto = if self.d.discreta() {
            probabilidade(obtida, faixa.is_some())
        } else {
            // x já saiu arredondado: na N(1000000; 0,001²) isso muda o 9º algarismo.
            let erro = self.d.densidade(x) * x.abs() * f64::EPSILON;
            match numero_com_erro(obtida, erro, ALGARISMOS_VISOR) {
                // Nem um algarismo se salva: fica a do x guardado.
                texto if texto == "0" => probabilidade(obtida, true),
                texto => texto,
            }
        };
        let mut fatos = vec![(
            frase("Probabilidade obtida", "Probability obtained").to_owned(),
            texto.clone(),
        )];
        fatos.extend(self.fatos());
        let sinal = if acima { '>' } else { '≤' };
        Ok(Saida {
            linha: format!("P(X {sinal} x) = {}{LEI}{}", n(p), self.nome),
            resultado: Resultado::Numero {
                texto: resposta.clone(),
                valor: Some(x),
            },
            passos: if self.d.discreta() {
                self.passos_quantil_discreto(p, acima, x, obtida)?
            } else {
                self.passos_quantil(p, acima, &resposta, &texto)?
            },
            fatos,
            grafico: Some(self.grafico(faixa)),
        })
    }

    fn fatos(&self) -> [(String, String); 3] {
        let m = self.d.momentos();
        [
            (frase("Média E(X)", "Mean E(X)"), momento(m.media, true)),
            (frase("Desvio de X", "SD of X"), momento(m.desvio, false)),
            (
                frase("Variância de X", "Variance of X"),
                momento(m.variancia, true),
            ),
        ]
        .map(|(nome, valor)| (nome.to_owned(), valor))
    }

    /// Nenhum valor possível atende: o zero é exato.
    fn passo_sem_valores(&self, evento: Evento) -> Passo {
        if let (Evento::Entre(a, b), false) = (evento, self.d.discreta())
            && a == b
        {
            return passo(
                frase("Um ponto só não tem área", "A single point has no area"),
                format!("P(X = {}) = 0", n(a)),
            );
        }
        let evento = escrever(evento);
        passo(
            frase("Veja quais valores contam", "Find the values that count"),
            frase(
                format!("Nenhum valor possível de X atende: {evento} = 0"),
                format!("No possible value of X fits: {evento} = 0"),
            ),
        )
    }

    // ------------------------------------------------------------- contínuas

    fn passos_continuos(
        &self,
        evento: Evento,
        (de, ate): (f64, f64),
        chance: Chance,
    ) -> Result<Vec<Passo>, Erro> {
        let mut passos = Vec::new();
        let sem_a_ponta = match evento {
            Evento::Menor(a) => Some(Evento::Ate(a)),
            Evento::AoMenos(a) => Some(Evento::Maior(a)),
            _ => None,
        };
        if let Some(outro) = sem_a_ponta {
            passos.push(passo(
                frase("Um ponto só não tem área", "A single point has no area"),
                format!("{} = {}", escrever(evento), escrever(outro)),
            ));
        }
        let (min, max) = self.d.suporte();
        let (desde_o_menor, ate_o_maior) = (de <= min, ate >= max);
        if desde_o_menor && ate_o_maior {
            passos.push(passo(
                frase("Veja quais valores contam", "Find the values that count"),
                frase(
                    "Todo valor possível de X atende",
                    "Every possible value of X fits",
                ),
            ));
            return Ok(passos);
        }
        let mut pontos = Vec::new();
        if !desde_o_menor {
            pontos.push(de);
        }
        if !ate_o_maior {
            pontos.push(ate);
        }
        passos.push(self.passo_da_acumulada(&pontos));
        let igual = igual(chance.p);
        passos.push(if chance.p < MENOR_EXATO {
            passo(
                frase("Leia a cauda", "Read the tail"),
                format!("{}{igual}", escrever(evento)),
            )
        } else if desde_o_menor {
            passo(
                frase("Leia a acumulada", "Read the cumulative"),
                format!("{}{igual}", self.acumulada(ate)),
            )
        } else if !ate_o_maior {
            self.passo_da_faixa((de, ate), chance)?
        } else if chance.p >= 0.01 {
            let abaixo = parcela(chance.complemento);
            passo(
                frase("Use o complemento", "Use the complement"),
                format!("1 − {} = 1 − {abaixo}{igual}", self.acumulada(de)),
            )
        } else if let Some(z) = self.z(de) {
            // 1 − 0,99999… não deixaria algarismo nenhum.
            passo(
                frase("Use a simetria da normal", "Use the symmetry of the normal"),
                format!("P(Z > {}) = Φ({}){igual}", r(z), r(-z)),
            )
        } else {
            passo(
                frase(
                    "Some a cauda de cima direto: 1 − F perderia algarismos",
                    "Add up the upper tail directly: 1 − F would lose digits",
                ),
                format!("P(X > {}){igual}", n(de)),
            )
        });
        Ok(passos)
    }

    /// `Φ(z)` nas que se padronizam e `F(x)` nas outras.
    fn acumulada(&self, x: f64) -> String {
        self.z(x)
            .map_or_else(|| format!("F({})", n(x)), |z| format!("Φ({})", r(z)))
    }

    /// Diferença entre duas acumuladas ou entre duas caudas, a que perde menos.
    fn passo_da_faixa(&self, (de, ate): (f64, f64), chance: Chance) -> Result<Passo, Erro> {
        let (a, b) = (self.d.caudas(de)?, self.d.caudas(ate)?);
        let igual = igual(chance.p);
        let (maior, menor, titulo, conta) = if a.ate < 0.5 {
            (
                b.ate,
                a.ate,
                frase("Subtraia as acumuladas", "Subtract the cumulatives"),
                format!("{} − {}", self.acumulada(ate), self.acumulada(de)),
            )
        } else {
            let cauda = |x: f64| {
                self.z(x).map_or_else(
                    || format!("P(X > {})", n(x)),
                    |z| format!("P(Z > {})", r(z)),
                )
            };
            (
                a.acima,
                b.acima,
                frase("Subtraia as caudas de cima", "Subtract the upper tails"),
                format!("{} − {}", cauda(de), cauda(ate)),
            )
        };
        if chance.p >= 0.05 * maior {
            let (maior, menor) = (parcela(maior), parcela(menor));
            return Ok(passo(titulo, format!("{conta} = {maior} − {menor}{igual}")));
        }
        let (de, ate) = (n(de), n(ate));
        Ok(passo(
            frase(
                "Some a área direto: a faixa é estreita, e subtrair perderia algarismos",
                "Add up the area directly: the range is narrow, and subtracting would lose digits",
            ),
            frase(
                format!("Área sob a curva de {de} a {ate}{igual}"),
                format!("Area under the curve from {de} to {ate}{igual}"),
            ),
        ))
    }

    /// Valor padronizado, nas que usam a tabela da normal.
    fn z(&self, x: f64) -> Option<f64> {
        match self.d {
            Distribuicao::Normal { mu, sigma } => Some(diferenca(x, mu) / sigma),
            Distribuicao::LogNormal { mu, sigma } => Some(z_do_log(mu, sigma, x)),
            _ => None,
        }
    }

    /// Como se chega à acumulada em cada ponto: a padronização, a fórmula fechada
    /// ou só o nome de F.
    fn passo_da_acumulada(&self, pontos: &[f64]) -> Passo {
        use Distribuicao as D;
        let cada = |conta: &dyn Fn(f64) -> String| {
            let contas: Vec<String> = pontos.iter().map(|x| conta(*x)).collect();
            contas.join(frase(" e ", " and "))
        };
        let formula = frase("Use a fórmula da acumulada", "Use the cumulative formula");
        let z = |x: f64| self.z(x).map_or_else(String::new, r);
        match self.d {
            D::Normal { mu, sigma } => {
                let (mu, sigma) = (operando(mu), n(sigma));
                passo(
                    frase("Padronize", "Standardize"),
                    cada(&|x| format!("z = ({} − {mu}) / {sigma} = {}", n(x), z(x))),
                )
            }
            D::LogNormal { mu, sigma } => {
                let (mu, sigma) = (operando(mu), n(sigma));
                passo(
                    frase(
                        "Tire o logaritmo e padronize",
                        "Take the logarithm and standardize",
                    ),
                    cada(&|x| format!("z = (ln({}) − {mu}) / {sigma} = {}", n(x), z(x))),
                )
            }
            D::Exponencial { taxa } => passo(
                formula,
                cada(&|x| format!("F({0}) = 1 − e^(−{1} · {0})", n(x), n(taxa))),
            ),
            D::Weibull { forma, escala } => {
                let (k, lambda) = (n(forma), n(escala));
                passo(
                    formula,
                    cada(&|x| format!("F({0}) = 1 − e^(−({0} / {lambda})^{k})", n(x))),
                )
            }
            D::Uniforme { min, max } => {
                let (a, b) = (operando(min), n(max));
                passo(
                    formula,
                    cada(&|x| format!("F({0}) = ({0} − {a}) / ({b} − {a})", n(x))),
                )
            }
            _ => passo(
                frase("Use a acumulada", "Use the cumulative"),
                frase(
                    format!("F(x) = P(X ≤ x), com X ~ {}", self.nome),
                    format!("F(x) = P(X ≤ x), with X ~ {}", self.nome),
                ),
            ),
        }
    }

    // ------------------------------------------------------------- discretas

    fn passos_discretos(
        &self,
        evento: Evento,
        (de, ate): (f64, f64),
        chance: Chance,
    ) -> Vec<Passo> {
        let (min, max) = self.d.suporte();
        let igual = igual(chance.p);
        let mut passos = vec![passo(
            frase("Veja quais valores contam", "Find the values that count"),
            if de > 1e15 {
                // Daqui em diante os vizinhos se escrevem igual.
                format!("X ≥ {}", n(de))
            } else {
                format!("X = {}", lista(de, ate, &n, ", "))
            },
        )];
        if min == max {
            passos.push(passo(
                frase("X só pode ter um valor", "X can take only one value"),
                format!("P(X = {}) = 1", n(min)),
            ));
            return passos;
        }
        passos.push(passo(
            frase("Calcule cada um", "Compute each one"),
            format!("P(X = k) = {}", self.formula()),
        ));
        let some = frase("Some", "Add them up");
        let quantos = ate - de + 1.0;
        // Os de fora, quando são bem menos e a subtração não come algarismos.
        let fora = if ate >= max {
            (min, de - 1.0)
        } else {
            (ate + 1.0, max)
        };
        let poucos_fora = (0.0..POUCOS).contains(&(fora.1 - fora.0))
            && quantos > POUCOS
            && (ate >= max || de <= min)
            && chance.p >= 0.01;
        let densidade = |k: f64| self.d.densidade(k);
        passos.push(if chance.p < MENOR_EXATO {
            passo(some, format!("{}{igual}", escrever(evento)))
        } else if poucos_fora {
            let parcelas = lista(fora.0, fora.1, &|k| parcela(densidade(k)), " + ");
            passo(
                frase(
                    "Some os que ficam de fora e use o complemento",
                    "Add the ones left out and use the complement",
                ),
                if fora.0 == fora.1 {
                    format!("1 − {parcelas}{igual}")
                } else {
                    format!("1 − ({parcelas}){igual}")
                },
            )
        } else if let (Distribuicao::Geometrica { q, .. }, true) = (self.d, ate >= max) {
            passo(
                frase(
                    "Some a série: é a chance de só falhar antes",
                    "Sum the series: it is the chance of only failing before",
                ),
                format!("{}^{}{igual}", n(q), n(de - 1.0)),
            )
        } else if quantos == 1.0 {
            passo(
                frase("É um valor só", "It is a single value"),
                format!("P(X = {}){igual}", n(de)),
            )
        } else if quantos <= POUCOS {
            let parcelas = lista(de, ate, &|k| parcela(densidade(k)), " + ");
            passo(some, format!("{parcelas}{igual}"))
        } else {
            // Uma parcela que nem cabe em `f64` fica nas reticências.
            let termo = |k: f64| match densidade(k) {
                p if p < MENOR_EXATO => "…".to_owned(),
                p => r(p),
            };
            passo(some, format!("{}{igual}", lista(de, ate, &termo, " + ")))
        });
        passos
    }

    /// P(X = k) com os números do problema.
    fn formula(&self) -> String {
        use Distribuicao as D;
        let c = |a: String, b: String| format!("C({a}{} {b})", separador());
        let k = || "k".to_owned();
        match self.d {
            D::Binomial { n: m, p, q } => {
                let m = n(m);
                let combinacao = c(m.clone(), k());
                format!("{combinacao} · {}^k · {}^({m} − k)", n(p), n(q))
            }
            D::Poisson { taxa } => format!("e^(−{0}) · {0}^k / k!", n(taxa)),
            D::Geometrica { p, q } => format!("{}^(k − 1) · {}", n(q), n(p)),
            D::BinomialNegativa { r: s, p, q } => {
                let combinacao = c("k − 1".to_owned(), n(s - 1.0));
                format!("{combinacao} · {}^{2} · {}^(k − {2})", n(p), n(q), n(s))
            }
            D::Hipergeometrica {
                total,
                sucessos,
                amostra,
            } => {
                let resto = c(n(total - sucessos), format!("{} − k", n(amostra)));
                let todas = c(n(total), n(amostra));
                format!("{} · {resto} / {todas}", c(n(sucessos), k()))
            }
            _ => String::new(),
        }
    }

    // --------------------------------------------------------------- quantil

    /// O x do visor, dos passos e da cópia. Com x muito maior que o desvio, ou
    /// colado em 1 na beta, 10 algarismos não separam os valores: na
    /// N(1000000; 0,001²), 1000000,002 já é outra probabilidade.
    fn x_do_quantil(&self, x: f64) -> String {
        let curto = r(x);
        let longo = match self.d.momentos().desvio {
            Momento::Valor(s) => x.abs() > 1000.0 * s,
            _ => false,
        };
        if self.d.discreta() || !(longo || curto == "1") {
            return curto;
        }
        // e^y multiplica o erro relativo de y por |y|: na log-normal os últimos
        // dos 15 algarismos podem não ser certos.
        let amplia = match self.d {
            Distribuicao::LogNormal { .. } => x.ln().abs().max(1.0),
            _ => 1.0,
        };
        let erro = x.abs() * f64::EPSILON * amplia;
        numero_com_erro(x, erro, ALGARISMOS_DIGITADOS)
    }

    fn passos_quantil(
        &self,
        p: f64,
        acima: bool,
        resposta: &str,
        obtida: &str,
    ) -> Result<Vec<Passo>, Erro> {
        use Distribuicao as D;
        let mut passos = Vec::new();
        // Com a cauda de cima pequena, 1 − p não guardaria os algarismos: a conta
        // segue por ela. Nas de fórmula fechada, sempre.
        let formula_fechada = matches!(
            self.d,
            D::Exponencial { .. } | D::Weibull { .. } | D::Uniforme { .. }
        );
        let pela_de_cima = acima && (p < 0.01 || formula_fechada);
        let abaixo = if acima { diferenca(1.0, p) } else { p };
        if acima && !pela_de_cima {
            passos.push(passo(
                frase("Passe para a cauda de baixo", "Switch to the lower tail"),
                format!("P(X ≤ x) = 1 − {} = {}", n(p), n(abaixo)),
            ));
        }
        let inverta = frase("Inverta a acumulada", "Invert the cumulative");
        let isole = frase("Isole x na acumulada", "Solve the cumulative for x");
        // P(X > x), sem escrever uma subtração que perderia algarismos.
        let sobra = if acima {
            n(p)
        } else {
            format!("1 − {}", n(p))
        };
        match self.d {
            D::Normal { mu, sigma } | D::LogNormal { mu, sigma } => {
                // Desfazer a conta em x devolveria z sem os algarismos que μ comeu.
                let padrao = Distribuicao::nova("N", &[0.0, 1.0])?;
                let z = if acima {
                    padrao.quantil_superior(p)?
                } else {
                    padrao.quantil(p)?
                };
                passos.push(if pela_de_cima {
                    passo(
                        frase(
                            "Inverta a acumulada pela simetria",
                            "Invert the cumulative by symmetry",
                        ),
                        format!("z = −Φ⁻¹({}) = {}", n(p), r(z)),
                    )
                } else {
                    passo(inverta, format!("z = Φ⁻¹({}) = {}", n(abaixo), r(z)))
                });
                let z = if z < 0.0 {
                    format!("({})", parcela(z))
                } else {
                    parcela(z)
                };
                let conta = format!("{} + {z} · {}", n(mu), n(sigma));
                passos.push(if matches!(self.d, D::Normal { .. }) {
                    passo(
                        frase("Desfaça a padronização", "Undo the standardization"),
                        format!("x = {conta} = {resposta}"),
                    )
                } else {
                    passo(
                        frase(
                            "Desfaça a padronização e o logaritmo",
                            "Undo the standardization and the logarithm",
                        ),
                        format!("x = e^({conta}) = {resposta}"),
                    )
                });
            }
            D::Exponencial { taxa } => passos.push(passo(
                isole,
                format!("x = −ln({sobra}) / {} = {resposta}", n(taxa)),
            )),
            D::Weibull { forma, escala } => passos.push(passo(
                isole,
                format!(
                    "x = {} · (−ln({sobra}))^(1 / {}) = {resposta}",
                    n(escala),
                    n(forma)
                ),
            )),
            D::Uniforme { min, max } => {
                let largura = format!("({} − {})", n(max), operando(min));
                let conta = if acima {
                    format!("{} − {} · {largura}", n(max), n(p))
                } else {
                    format!("{} + {} · {largura}", n(min), n(p))
                };
                passos.push(passo(isole, format!("x = {conta} = {resposta}")));
            }
            _ if pela_de_cima => passos.push(passo(
                frase("Inverta a cauda de cima", "Invert the upper tail"),
                format!("P(X > x) = {}  →  x = {resposta}", n(p)),
            )),
            _ => passos.push(passo(
                inverta,
                format!("x = F⁻¹({}) = {resposta}", n(abaixo)),
            )),
        }
        let sinal = if acima { '>' } else { '≤' };
        passos.push(passo(
            frase("Confira", "Check"),
            format!("P(X {sinal} {resposta}) = {obtida}"),
        ));
        Ok(passos)
    }

    fn passos_quantil_discreto(
        &self,
        p: f64,
        acima: bool,
        k: f64,
        obtida: f64,
    ) -> Result<Vec<Passo>, Erro> {
        let alvo = n(p);
        let (min, max) = self.d.suporte();
        let (sinal, atende, falha) = if acima {
            ('>', '≤', '>')
        } else {
            ('≤', '≥', '<')
        };
        let mut passos = vec![passo(
            frase(
                "Procure o menor k que atende",
                "Find the smallest k that fits",
            ),
            format!("P(X {sinal} k) {atende} {alvo}"),
        )];
        if k > min {
            let c = self.d.caudas(k - 1.0)?;
            let antes = if acima { c.acima } else { c.ate };
            passos.push(passo(
                frase(
                    "O anterior ainda não atende",
                    "The one before does not fit yet",
                ),
                format!("P(X {sinal} {}){}", n(k - 1.0), comparado(antes, falha, p)),
            ));
        }
        // Acima do maior valor a sobra é zero de verdade.
        let obtida = if k >= max {
            format!(" = {} {atende} {alvo}", r(obtida))
        } else {
            comparado(obtida, atende, p)
        };
        passos.push(passo(
            frase(
                "Este é o primeiro que atende",
                "This is the first that fits",
            ),
            format!("P(X {sinal} {}){obtida}", n(k)),
        ));
        Ok(passos)
    }

    /// `evento` é o que [`Distribuicao::faixa`] devolve.
    fn grafico(&self, evento: Option<(f64, f64)>) -> Grafico {
        match self.d {
            Distribuicao::Uniforme { min, max } => caixa(min, max, evento),
            d if d.discreta() => barras(&d, evento),
            d => curva(&d, evento.as_slice()),
        }
    }
}

/// Valores de `de` a `ate`: todos, se forem poucos, ou o começo e o fim.
fn lista(de: f64, ate: f64, escrever: &dyn Fn(f64) -> String, junta: &str) -> String {
    let quantos = ate - de + 1.0;
    let mostra = |i: u32| escrever(de + f64::from(i));
    let mut partes: Vec<String>;
    if quantos <= POUCOS {
        partes = (0..quantos as u32).map(mostra).collect();
    } else {
        partes = (0..3).map(mostra).collect();
        partes.push("…".to_owned());
        if ate.is_finite() {
            partes.push(escrever(ate));
        }
        partes.dedup_by(|a, b| a == "…" && b == "…");
    }
    partes.join(junta)
}

// ------------------------------------------------------------------ gráfico

/// A densidade da uniforme é um degrau: a curva sobe e desce na vertical.
fn caixa(min: f64, max: f64, evento: Option<(f64, f64)>) -> Grafico {
    let largura = diferenca(max, min);
    let (margem, h) = (largura / 4.0, largura.recip());
    Grafico::Curva {
        pontos: vec![
            (min - margem, 0.0),
            (min, 0.0),
            (min, h),
            (max, h),
            (max, 0.0),
            (max + margem, 0.0),
        ],
        destaque: evento.map_or_else(Vec::new, |(a, b)| vec![(a, h), (b, h)]),
    }
}

/// Faixa de x que mostra o grosso da área. A cauda longa é cortada, para uma
/// Cauchy não virar um risco no meio de um eixo enorme.
fn faixa_do_grafico(d: &Distribuicao) -> (f64, f64) {
    let (min, max) = d.suporte();
    let q = |p: f64, sem_resposta: f64| d.quantil_aproximado(p).unwrap_or(sem_resposta);
    // Um quantil que não cabe em `f64` fica na ponta em que saiu.
    let embaixo = if min.is_finite() { min } else { -1e300 };
    let em_cima = if max.is_finite() { max } else { 1e300 };
    let meio = q(0.5, embaixo);
    let (q1, q3) = (q(0.25, embaixo), q(0.75, em_cima));
    let esquerda = (meio - 8.0 * (meio - q1))
        .min(q(0.05, embaixo))
        .max(q(0.0005, embaixo));
    let direita = (meio + 8.0 * (q3 - meio))
        .max(q(0.95, em_cima))
        .min(q(0.9995, em_cima));
    // Perto da ponta do suporte, vai até ela.
    let folga = (direita - esquerda) / 4.0;
    (
        if esquerda - min <= folga {
            min
        } else {
            esquerda
        },
        if max - direita <= folga { max } else { direita },
    )
}

/// `regioes` são os trechos a pintar, da esquerda para a direita e sem se cruzar.
pub(super) fn curva(d: &Distribuicao, regioes: &[(f64, f64)]) -> Grafico {
    /// Par, para o ponto do meio cair no pico das simétricas.
    const TRECHOS: u32 = 240;
    let (x0, x1) = faixa_do_grafico(d);
    let largura = x1 - x0;
    let em = |i: u32| x0 + largura * (f64::from(i) / f64::from(TRECHOS));
    // Um pico colado na ponta sobe dentro do primeiro trecho.
    let perto_da_ponta = |j: u32| largura / f64::from(TRECHOS) / f64::from(1 << j);
    let mut xs = vec![x0];
    xs.extend((1..=10).rev().map(|j| x0 + perto_da_ponta(j)));
    xs.extend((1..TRECHOS).map(em));
    xs.extend((1..=10).map(|j| x1 - perto_da_ponta(j)));
    xs.push(x1);
    let altura = |x: f64| d.densidade_no_grafico(x);
    let mut pontos: Vec<(f64, f64)> = xs.into_iter().map(|x| (x, altura(x))).collect();
    // Densidade infinita, ou com um pico fino demais na ponta, é cortada na
    // altura que tem a 1% da largura: o resto da curva continua legível.
    let (a, b) = (x0 + 0.01 * largura, x1 - 0.01 * largura);
    let maior = |m: f64, p: &(f64, f64)| m.max(p.1);
    let dentro = pontos
        .iter()
        .filter(|(x, _)| (a..=b).contains(x))
        .fold(0.0, maior);
    let pico = pontos.iter().fold(0.0, maior);
    let teto = if pico > 3.0 * dentro { dentro } else { pico };
    for (_, y) in &mut pontos {
        *y = y.min(teto);
    }
    let mut destaque: Vec<(f64, f64)> = Vec::new();
    for (a, b) in regioes {
        let (a, b) = (a.max(x0), b.min(x1));
        if a >= b {
            continue;
        }
        // Entre duas regiões a lista atravessa o vão em y = 0.
        if let Some(&(fim, _)) = destaque.last()
            && fim < a
        {
            destaque.extend([(fim, 0.0), (a, 0.0)]);
        }
        destaque.push((a, altura(a).min(teto)));
        destaque.extend(pontos.iter().filter(|(x, _)| *x > a && *x < b));
        destaque.push((b, altura(b).min(teto)));
    }
    Grafico::Curva { pontos, destaque }
}

fn barras(d: &Distribuicao, evento: Option<(f64, f64)>) -> Grafico {
    const MAIS_BARRAS: f64 = 120.0;
    let (min, max) = d.suporte();
    let q = |p: f64, sem_resposta: f64| d.quantil_aproximado(p).unwrap_or(sem_resposta);
    let de = q(0.0005, min);
    let ate = q(0.9995, de).max(de + 3.0).min(max);
    // Com valores demais, mostra um a cada `salto`. A altura continua sendo
    // P(X = k); juntar vizinhos daria barras que nenhum k tem.
    let salto = ((ate - de + 1.0) / MAIS_BARRAS).ceil();
    // A contagem passa pela borda do evento, para ela aparecer.
    let borda = evento.map_or(de, |(a, b)| if a > min { a } else { b });
    let borda = if (de..=ate).contains(&borda) {
        borda
    } else {
        de
    };
    let primeiro = de + (borda - de) % salto;
    let quantas = ((ate - primeiro) / salto).floor() as u32;
    let (destaque, barras) = (0..=quantas)
        .map(|i| primeiro + salto * f64::from(i))
        .map(|k| (k, d.densidade(k)))
        .partition(|(k, _)| evento.is_some_and(|(a, b)| (a..=b).contains(k)));
    Grafico::Barras { barras, destaque }
}
