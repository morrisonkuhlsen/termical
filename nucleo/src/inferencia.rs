//! Intervalos de confiança, testes, tamanho de amostra, poder e tamanho de efeito.
//!
//! Entram resumos: média, desvio, n e contagens. Tudo o que é racional neles
//! (diferenças, s²/n, os graus de Welch e os quadrados de t e de z) é fração exata
//! dos decimais digitados, como em [`crate::dados`]: 1000000,1 − 1000000,2 não
//! perde nada, e s = 1e200 não estoura em s². Só arredondam a raiz, o crítico e a
//! cauda.
//!
//! Limites da entrada:
//! - n das médias e dos desvios: de 2 a 1.000.000, e n₁ + n₂ até 1.000.000 em
//!   Welch, porque os graus de liberdade das distribuições vão até 1.000.000;
//! - n das proporções e do poder, que usam a normal: de 1 a 1e15;
//! - confiança a partir de 0,001% e α até 0,99999: além disso o crítico é quase
//!   zero e α/2 em `f64` já não o define com todos os algarismos.

use crate::dados::{Medida, dividido, recusa};
use crate::distribuicoes::{Caudas, Distribuicao, Evento, inteiro, na_faixa};
use crate::expressao::racional::Racional;
use crate::formato::numero;
use crate::idioma::frase;
use crate::modo::Erro;

/// Os graus de liberdade das distribuições vão até aqui.
const MAIOR_N: f64 = 1e6;
/// Nas contas com a normal o limite é n caber exato em `f64`, com folga.
const MAIOR_N_NORMAL: f64 = 1e15;
/// Acima disto o arredondamento de z² já decidiria a unidade do n mínimo.
const MAIOR_MINIMO: f64 = 1e12;
/// Erro relativo de z², com folga: o do quantil é de poucas unidades de 2⁻⁵².
const ERRO_DO_MINIMO: f64 = 1e-14;
const MENOR_CONFIANCA: f64 = 0.001;
const MAIOR_ALFA: f64 = 0.99999;
/// O quantil aceita caudas a partir de 1e−300, e a daqui é α/2.
const MENOR_ALFA: f64 = 2e-300;
/// Fora desta faixa a cauda sai do logaritmo da estatística.
const CABE: std::ops::Range<f64> = 1e-290..1e290;
/// Amostra pequena para contar com o teorema central do limite.
const AMOSTRA_PEQUENA: u64 = 30;
/// Contagem pequena para a normal aproximar a binomial.
const CONTAGEM_PEQUENA: u64 = 5;

type Nomes = [&'static str; 2];
const N: [Nomes; 3] = [["n", "n"], ["n₁", "n₁"], ["n₂", "n₂"]];
const S: [Nomes; 3] = [
    ["O desvio s", "The standard deviation s"],
    ["O desvio s₁", "The standard deviation s₁"],
    ["O desvio s₂", "The standard deviation s₂"],
];
const SUCESSOS: [Nomes; 3] = [
    ["O número de sucessos", "The number of successes"],
    [
        "O número de sucessos da amostra 1",
        "The number of successes in sample 1",
    ],
    [
        "O número de sucessos da amostra 2",
        "The number of successes in sample 2",
    ],
];

// ----------------------------------------------------------- peças comuns

fn lido(valor: f64) -> Racional {
    Racional::do_digitado(valor)
}

fn quadrado(valor: &Racional) -> Racional {
    valor.vezes(valor)
}

fn metade(valor: &Racional) -> Racional {
    dividido(valor, &Racional::natural(2))
}

fn um_menos(valor: &Racional) -> Racional {
    Racional::natural(1).menos(valor)
}

fn menor_que(a: &Racional, b: &Racional) -> bool {
    a.menos(b).negativo()
}

fn positivo(nome: Nomes, valor: f64) -> Result<(), Erro> {
    // Abaixo disto o `f64` já perdeu algarismos, e dizer a faixa não ajuda ninguém.
    if valor > 0.0 && valor < f64::MIN_POSITIVE {
        let nome = frase(nome[0], nome[1]);
        return Err(Erro(frase(
            format!("{nome} é pequeno demais: troque a unidade dos dados"),
            format!("{nome} is too small: change the unit of the data"),
        )));
    }
    na_faixa(nome, valor, f64::MIN_POSITIVE, f64::MAX)
}

/// Maior que 0 e menor que 1.
fn entre_zero_e_um(nome: Nomes, valor: f64) -> Result<(), Erro> {
    if valor > 0.0 && valor < 1.0 {
        return Ok(());
    }
    let nome = frase(nome[0], nome[1]);
    Err(Erro(frase(
        format!("{nome} precisa ser maior que 0 e menor que 1"),
        format!("{nome} must be greater than 0 and less than 1"),
    )))
}

fn normal() -> Result<Distribuicao, Erro> {
    Distribuicao::nova("N", &[0.0, 1.0])
}

/// α/2, com α = 1 − conf/100 nos decimais digitados: em `f64`, 1 − 0,999999999
/// ficaria com 8 algarismos.
pub(crate) fn meia_alfa(conf: f64) -> Result<Racional, Erro> {
    if conf <= 0.0 || conf >= 100.0 {
        return recusa(
            "A confiança precisa ser maior que 0% e menor que 100%",
            "The confidence must be greater than 0% and less than 100%",
        );
    }
    if conf < MENOR_CONFIANCA {
        let menor = numero(MENOR_CONFIANCA, 10);
        return Err(Erro(frase(
            format!("A confiança precisa ser pelo menos {menor}%"),
            format!("The confidence must be at least {menor}%"),
        )));
    }
    let conf = dividido(&lido(conf), &Racional::natural(100));
    Ok(metade(&um_menos(&conf)))
}

fn critico(lei: &Distribuicao, conf: f64) -> Result<f64, Erro> {
    lei.quantil_superior(meia_alfa(conf)?.para_f64().0)
}

/// Os limites em `f64`. Um que não cabe nele não tem como ir para o visor.
fn limites(de: &Medida, ate: &Medida) -> Result<[f64; 2], Erro> {
    match (de.valor(), ate.valor()) {
        (Some(de), Some(ate)) => Ok([de, ate]),
        _ => recusa(
            "O intervalo passa dos números que cabem aqui: troque a unidade dos dados",
            "The interval is beyond the numbers that fit here: change the unit of the data",
        ),
    }
}

/// Estimativa ± crítico · erro padrão.
pub(crate) struct Simetrico {
    pub centro: Medida,
    pub erro: Medida,
    pub critico: f64,
    pub margem: Medida,
    pub de: Medida,
    pub ate: Medida,
    pub limites: [f64; 2],
    pub lei: Distribuicao,
}

impl Simetrico {
    fn novo(centro: &Racional, erro: Medida, lei: Distribuicao, conf: f64) -> Result<Self, Erro> {
        let critico = critico(&lei, conf)?;
        let margem = lido(critico).vezes(&erro.racional());
        let (de, ate) = (centro.menos(&margem), centro.mais(&margem));
        let (de, ate) = (Medida::exata(&de), Medida::exata(&ate));
        Ok(Self {
            centro: Medida::exata(centro),
            erro,
            critico,
            margem: Medida::exata(&margem),
            limites: limites(&de, &ate)?,
            de,
            ate,
            lei,
        })
    }

    /// Algum limite fica fora dos valores que a grandeza pode ter.
    pub fn passa_de(&self, menor: f64, maior: f64) -> bool {
        self.limites[0] < menor || self.limites[1] > maior
    }
}

pub(crate) struct Teste {
    pub estatistica: Medida,
    pub lei: Distribuicao,
    /// Vazio na normal.
    pub graus: Vec<Medida>,
    /// P(abaixo da estatística) e P(acima dela), cada uma calculada direto.
    pub esquerda: f64,
    pub direita: f64,
    pub p: f64,
}

impl Teste {
    /// t e z, pelo quadrado exato: as duas caudas são iguais.
    fn simetrico(
        quadrado: &Racional,
        negativa: bool,
        lei: Distribuicao,
        graus: Vec<Medida>,
    ) -> Result<Self, Erro> {
        let estatistica = Medida::raiz(quadrado, negativa);
        // Além do maior `f64` a cauda também some: o maior serve.
        let modulo = estatistica.aproximado().abs().min(f64::MAX);
        let Caudas { ate, acima } = lei.caudas(modulo)?;
        let (esquerda, direita) = if negativa { (acima, ate) } else { (ate, acima) };
        Ok(Self {
            estatistica,
            lei,
            graus,
            esquerda,
            direita,
            p: (2.0 * acima).min(1.0),
        })
    }

    /// χ² e F: o p bilateral é o dobro da menor cauda.
    fn de_razao(valor: &Racional, lei: Distribuicao, graus: Vec<Medida>) -> Result<Self, Erro> {
        let estatistica = Medida::exata(valor);
        let x = estatistica.aproximado();
        let Caudas { ate, acima } = if CABE.contains(&x) {
            lei.caudas(x)?
        } else {
            lei.caudas_do_log(logaritmo(valor))?
        };
        Ok(Self {
            estatistica,
            lei,
            graus,
            esquerda: ate,
            direita: acima,
            p: (2.0 * ate.min(acima)).min(1.0),
        })
    }

    pub fn menor_cauda(&self) -> f64 {
        self.esquerda.min(self.direita)
    }

    /// Estatística e p bilateral.
    pub fn par(&self) -> [f64; 2] {
        [self.estatistica.aproximado(), self.p]
    }
}

/// ln de um racional positivo de qualquer tamanho.
fn logaritmo(valor: &Racional) -> f64 {
    // `Medida::logaritmo` cobre os pequenos demais para um `f64`, e não os grandes.
    if menor_que(valor, &Racional::natural(1)) {
        Medida::exata(valor).logaritmo()
    } else {
        -Medida::exata(&dividido(&Racional::natural(1), valor)).logaritmo()
    }
}

// ------------------------------------------------------------ um desvio

pub(crate) struct Desvio {
    pub s: Racional,
    pub n: u64,
}

impl Desvio {
    pub fn novo(s: f64, n: f64) -> Result<Self, Erro> {
        Self::com_nome(s, n, 0)
    }

    /// `qual` é 0 para amostra única, 1 ou 2.
    fn com_nome(s: f64, n: f64, qual: usize) -> Result<Self, Erro> {
        positivo(S[qual], s)?;
        inteiro(N[qual], n, 2.0, MAIOR_N)?;
        Ok(Self {
            s: lido(s),
            n: n as u64,
        })
    }

    pub fn graus(&self) -> Racional {
        Racional::natural(self.n - 1)
    }

    /// (n − 1)·s², a soma dos quadrados dos desvios.
    pub fn quadrados(&self) -> Racional {
        self.graus().vezes(&quadrado(&self.s))
    }

    /// s²/n, a variância estimada da média.
    pub fn da_media(&self) -> Racional {
        dividido(&quadrado(&self.s), &Racional::natural(self.n))
    }

    pub fn pequena(&self) -> bool {
        self.n < AMOSTRA_PEQUENA
    }

    fn lei(&self) -> Result<Distribuicao, Erro> {
        Distribuicao::nova("Q", &[self.graus().para_f64().0])
    }

    /// De (n − 1)·s²/χ² com o crítico de cima até o mesmo com o de baixo: NIST/SEMATECH
    /// e-Handbook of Statistical Methods, seção 1.3.5.8.
    pub fn intervalo(&self, conf: f64) -> Result<DaVariancia, Erro> {
        let lei = self.lei()?;
        let meia = meia_alfa(conf)?.para_f64().0;
        let (baixo, cima) = (lei.quantil(meia)?, lei.quantil_superior(meia)?);
        let limite = |critico: f64| dividido(&self.quadrados(), &lido(critico));
        let (de, ate) = (limite(cima), limite(baixo));
        let (variancia, desvio) = (
            [Medida::exata(&de), Medida::exata(&ate)],
            [Medida::raiz(&de, false), Medida::raiz(&ate, false)],
        );
        Ok(DaVariancia {
            limites: limites(&variancia[0], &variancia[1])?,
            criticos: [baixo, cima],
            desvio,
            variancia,
            lei,
        })
    }

    /// χ² = (n − 1)·s²/σ₀²: NIST/SEMATECH e-Handbook, seção 1.3.5.8.
    pub fn teste(&self, sigma: f64) -> Result<Teste, Erro> {
        positivo(["O desvio σ₀", "The standard deviation σ₀"], sigma)?;
        let valor = dividido(&self.quadrados(), &quadrado(&lido(sigma)));
        Teste::de_razao(&valor, self.lei()?, vec![Medida::exata(&self.graus())])
    }
}

pub(crate) struct DaVariancia {
    /// χ² de baixo e de cima.
    pub criticos: [f64; 2],
    pub variancia: [Medida; 2],
    pub desvio: [Medida; 2],
    pub limites: [f64; 2],
    pub lei: Distribuicao,
}

pub(crate) struct DoisDesvios {
    pub a: Desvio,
    pub b: Desvio,
}

impl DoisDesvios {
    /// s₁ n₁ s₂ n₂.
    pub fn novos([s1, n1, s2, n2]: [f64; 4]) -> Result<Self, Erro> {
        Ok(Self {
            a: Desvio::com_nome(s1, n1, 1)?,
            b: Desvio::com_nome(s2, n2, 2)?,
        })
    }

    /// F = s₁²/s₂².
    pub fn teste(&self) -> Result<Teste, Erro> {
        let graus = [self.a.graus(), self.b.graus()];
        let lei = Distribuicao::nova("F", &graus.each_ref().map(|g| g.para_f64().0))?;
        let valor = quadrado(&dividido(&self.a.s, &self.b.s));
        Teste::de_razao(&valor, lei, graus.iter().map(Medida::exata).collect())
    }
}

// --------------------------------------------------------------- médias

pub(crate) struct Media {
    pub media: Racional,
    pub desvio: Desvio,
}

impl Media {
    pub fn nova(media: f64, s: f64, n: f64) -> Result<Self, Erro> {
        Self::com_nome(media, s, n, 0)
    }

    fn com_nome(media: f64, s: f64, n: f64, qual: usize) -> Result<Self, Erro> {
        Ok(Self {
            media: lido(media),
            desvio: Desvio::com_nome(s, n, qual)?,
        })
    }

    /// s/√n.
    pub fn erro(&self) -> Medida {
        Medida::raiz(&self.desvio.da_media(), false)
    }

    fn lei(&self) -> Result<Distribuicao, Erro> {
        Distribuicao::nova("t", &[self.desvio.graus().para_f64().0])
    }

    pub fn intervalo(&self, conf: f64) -> Result<Simetrico, Erro> {
        Simetrico::novo(&self.media, self.erro(), self.lei()?, conf)
    }

    /// t = (x̄ − μ₀)/(s/√n).
    pub fn teste(&self, mu: f64) -> Result<Teste, Erro> {
        let diferenca = self.media.menos(&lido(mu));
        Teste::simetrico(
            &dividido(&quadrado(&diferenca), &self.desvio.da_media()),
            diferenca.negativo(),
            self.lei()?,
            vec![Medida::exata(&self.desvio.graus())],
        )
    }
}

pub(crate) struct DuasMedias {
    pub a: Media,
    pub b: Media,
}

impl DuasMedias {
    /// m₁ s₁ n₁ m₂ s₂ n₂.
    pub fn novas([m1, s1, n1, m2, s2, n2]: [f64; 6]) -> Result<Self, Erro> {
        Ok(Self {
            a: Media::com_nome(m1, s1, n1, 1)?,
            b: Media::com_nome(m2, s2, n2, 2)?,
        })
    }

    pub fn diferenca(&self) -> Racional {
        self.a.media.menos(&self.b.media)
    }

    /// s₁²/n₁ + s₂²/n₂.
    fn variancia(&self) -> Racional {
        self.a.desvio.da_media().mais(&self.b.desvio.da_media())
    }

    pub fn erro(&self) -> Medida {
        Medida::raiz(&self.variancia(), false)
    }

    /// Graus de Welch–Satterthwaite: B. Welch, "The generalization of 'Student's'
    /// problem when several different population variances are involved", Biometrika
    /// 34 (1947), e NIST/SEMATECH e-Handbook, seção 1.3.5.3.
    pub fn graus(&self) -> Racional {
        let parcela = |m: &Media| dividido(&quadrado(&m.desvio.da_media()), &m.desvio.graus());
        let soma = parcela(&self.a).mais(&parcela(&self.b));
        dividido(&quadrado(&self.variancia()), &soma)
    }

    /// Os graus de Welch chegam a n₁ + n₂ − 2.
    fn lei(&self) -> Result<Distribuicao, Erro> {
        if (self.a.desvio.n + self.b.desvio.n) as f64 > MAIOR_N {
            let maior = numero(MAIOR_N, 10);
            return Err(Erro(frase(
                format!("A soma n₁ + n₂ não pode passar de {maior}"),
                format!("The sum n₁ + n₂ cannot exceed {maior}"),
            )));
        }
        Distribuicao::nova("t", &[self.graus().para_f64().0])
    }

    pub fn intervalo(&self, conf: f64) -> Result<Simetrico, Erro> {
        Simetrico::novo(&self.diferenca(), self.erro(), self.lei()?, conf)
    }

    /// t de Welch.
    pub fn teste(&self) -> Result<Teste, Erro> {
        let diferenca = self.diferenca();
        Teste::simetrico(
            &dividido(&quadrado(&diferenca), &self.variancia()),
            diferenca.negativo(),
            self.lei()?,
            vec![Medida::exata(&self.graus())],
        )
    }

    /// ((n₁ − 1)·s₁² + (n₂ − 1)·s₂²)/(n₁ + n₂ − 2).
    fn variancia_combinada(&self) -> Racional {
        let (a, b) = (&self.a.desvio, &self.b.desvio);
        dividido(
            &a.quadrados().mais(&b.quadrados()),
            &a.graus().mais(&b.graus()),
        )
    }

    pub fn desvio_combinado(&self) -> Medida {
        Medida::raiz(&self.variancia_combinada(), false)
    }

    /// d = (x̄₁ − x̄₂)/s combinado: J. Cohen, "A power primer", Psychological
    /// Bulletin 112 (1992), tabela 1.
    pub fn efeito(&self) -> Medida {
        let diferenca = self.diferenca();
        let quadrado = dividido(&quadrado(&diferenca), &self.variancia_combinada());
        Medida::raiz(&quadrado, diferenca.negativo())
    }

    pub fn pequena(&self) -> bool {
        self.a.desvio.pequena() || self.b.desvio.pequena()
    }
}

// ----------------------------------------------------------- proporções

pub(crate) struct Proporcao {
    pub sucessos: u64,
    pub n: u64,
}

impl Proporcao {
    /// n = 1 vale: nada aqui divide por n − 1, e o aviso de contagem pequena aparece.
    pub fn nova(sucessos: f64, n: f64) -> Result<Self, Erro> {
        Self::com_nome(sucessos, n, 0)
    }

    fn com_nome(sucessos: f64, n: f64, qual: usize) -> Result<Self, Erro> {
        inteiro(N[qual], n, 1.0, MAIOR_N_NORMAL)?;
        inteiro(SUCESSOS[qual], sucessos, 0.0, n)?;
        Ok(Self {
            sucessos: sucessos as u64,
            n: n as u64,
        })
    }

    pub fn fracassos(&self) -> u64 {
        self.n - self.sucessos
    }

    pub fn p(&self) -> Racional {
        dividido(
            &Racional::natural(self.sucessos),
            &Racional::natural(self.n),
        )
    }

    /// p̂(1 − p̂)/n.
    fn variancia(&self) -> Racional {
        let p = self.p();
        dividido(&p.vezes(&um_menos(&p)), &Racional::natural(self.n))
    }

    pub fn poucos(&self) -> bool {
        self.sucessos.min(self.fracassos()) < CONTAGEM_PEQUENA
    }

    /// Com probabilidade p, esperam-se menos de 5 sucessos ou fracassos.
    pub fn poucos_esperados(&self, p: &Racional) -> bool {
        let (n, minimo) = (
            Racional::natural(self.n),
            Racional::natural(CONTAGEM_PEQUENA),
        );
        menor_que(&n.vezes(p), &minimo) || menor_que(&n.vezes(&um_menos(p)), &minimo)
    }

    /// Intervalo de Wilson: L. Brown, T. Cai e A. DasGupta, "Interval Estimation for
    /// a Binomial Proportion", Statistical Science 16 (2001), e NIST/SEMATECH
    /// e-Handbook, seção 7.2.4.1. O de Wald vai junto, para comparar.
    pub fn intervalo(&self, conf: f64) -> Result<Wilson, Erro> {
        let wald = Simetrico::novo(
            &self.p(),
            Medida::raiz(&self.variancia(), false),
            normal()?,
            conf,
        )?;
        let (x, n) = (Racional::natural(self.sucessos), Racional::natural(self.n));
        let z2 = quadrado(&lido(wald.critico));
        let base = n.mais(&z2);
        // Centro e margem com os dois termos multiplicados por n.
        let centro = dividido(&x.mais(&metade(&z2)), &base);
        let dentro = dividido(&x.vezes(&Racional::natural(self.fracassos())), &n)
            .mais(&metade(&metade(&z2)));
        let margem = Medida::raiz(&dividido(&z2.vezes(&dentro), &quadrado(&base)), false);
        // Os limites são as raízes de (n + z²)p² − (2x + z²)p + x²/n = 0. A maior
        // soma parcelas positivas; a menor sai do produto das duas, porque centro −
        // margem cancelaria perto de zero (Numerical Recipes, 3ª ed., seção 5.6).
        let ate = if self.fracassos() == 0 {
            Racional::natural(1)
        } else {
            centro.mais(&margem.racional())
        };
        let de = dividido(&quadrado(&x), &n.vezes(&base).vezes(&ate));
        let (de, ate) = (Medida::exata(&de), Medida::exata(&ate));
        Ok(Wilson {
            centro: Medida::exata(&centro),
            margem,
            limites: limites(&de, &ate)?,
            de,
            ate,
            wald,
        })
    }

    /// z = (p̂ − p₀)/√(p₀(1 − p₀)/n), com o erro padrão que vale sob H₀.
    pub fn teste(&self, p0: f64) -> Result<Teste, Erro> {
        entre_zero_e_um(["A proporção p₀", "The proportion p₀"], p0)?;
        let diferenca = self.p().menos(&lido(p0));
        Teste::simetrico(
            &dividido(&quadrado(&diferenca), &self.variancia_sob(p0)),
            diferenca.negativo(),
            normal()?,
            Vec::new(),
        )
    }

    fn variancia_sob(&self, p0: f64) -> Racional {
        let p0 = lido(p0);
        dividido(&p0.vezes(&um_menos(&p0)), &Racional::natural(self.n))
    }

    pub fn erro_sob(&self, p0: f64) -> Medida {
        Medida::raiz(&self.variancia_sob(p0), false)
    }
}

pub(crate) struct Wilson {
    pub centro: Medida,
    pub margem: Medida,
    pub de: Medida,
    pub ate: Medida,
    pub limites: [f64; 2],
    /// O de Wald, que traz também o z crítico.
    pub wald: Simetrico,
}

pub(crate) struct DuasProporcoes {
    pub a: Proporcao,
    pub b: Proporcao,
}

impl DuasProporcoes {
    /// x₁ n₁ x₂ n₂.
    pub fn novas([x1, n1, x2, n2]: [f64; 4]) -> Result<Self, Erro> {
        Ok(Self {
            a: Proporcao::com_nome(x1, n1, 1)?,
            b: Proporcao::com_nome(x2, n2, 2)?,
        })
    }

    pub fn diferenca(&self) -> Racional {
        self.a.p().menos(&self.b.p())
    }

    /// Intervalo de Wald, com um erro padrão por amostra.
    pub fn intervalo(&self, conf: f64) -> Result<Simetrico, Erro> {
        let variancia = self.a.variancia().mais(&self.b.variancia());
        if variancia.e_zero() {
            return recusa(
                "As duas amostras só têm sucessos ou só fracassos: o erro padrão de Wald é zero, e não há intervalo",
                "Each sample has only successes or only failures: the Wald standard error is zero, so there is no interval",
            );
        }
        let erro = Medida::raiz(&variancia, false);
        Simetrico::novo(&self.diferenca(), erro, normal()?, conf)
    }

    /// (x₁ + x₂)/(n₁ + n₂), a proporção comum sob H₀.
    pub fn combinada(&self) -> Racional {
        dividido(
            &Racional::natural(self.a.sucessos + self.b.sucessos),
            &Racional::natural(self.a.n + self.b.n),
        )
    }

    fn variancia_combinada(&self) -> Racional {
        let p = self.combinada();
        let inverso = |n: u64| dividido(&Racional::natural(1), &Racional::natural(n));
        p.vezes(&um_menos(&p))
            .vezes(&inverso(self.a.n).mais(&inverso(self.b.n)))
    }

    pub fn erro_combinado(&self) -> Medida {
        Medida::raiz(&self.variancia_combinada(), false)
    }

    /// z com a proporção combinada: NIST/SEMATECH e-Handbook, seção 7.3.3.
    pub fn teste(&self) -> Result<Teste, Erro> {
        let variancia = self.variancia_combinada();
        if variancia.e_zero() {
            return recusa(
                "As duas amostras só têm sucessos, ou só fracassos: sem variação não há o que testar",
                "Both samples have only successes, or only failures: with no variation there is nothing to test",
            );
        }
        let diferenca = self.diferenca();
        Teste::simetrico(
            &dividido(&quadrado(&diferenca), &variancia),
            diferenca.negativo(),
            normal()?,
            Vec::new(),
        )
    }

    pub fn poucos(&self) -> bool {
        self.a.poucos() || self.b.poucos()
    }

    pub fn poucos_esperados(&self) -> bool {
        let p = self.combinada();
        self.a.poucos_esperados(&p) || self.b.poucos_esperados(&p)
    }
}

// ------------------------------------------------------------- n mínimo

pub(crate) struct Minimo {
    pub critico: f64,
    /// O valor da fórmula, antes de arredondar para cima.
    pub valor: Medida,
    pub n: f64,
}

/// O menor inteiro a partir de z²·`razao`, e no mínimo 1.
///
/// z² vem arredondado. Se o valor cai a menos de um erro desse arredondamento
/// abaixo de um inteiro, não há como saber de que lado ele está: vale o inteiro
/// seguinte, porque um a mais cumpre a margem pedida e um a menos pode não cumprir.
fn minimo(razao: &Racional, conf: f64) -> Result<Minimo, Erro> {
    let critico = critico(&normal()?, conf)?;
    let valor = Medida::exata(&quadrado(&lido(critico)).vezes(razao));
    let n = (valor.aproximado() * (1.0 + ERRO_DO_MINIMO))
        .ceil()
        .max(1.0);
    if n > MAIOR_MINIMO {
        let maior = numero(MAIOR_MINIMO, 1);
        return Err(Erro(frase(
            format!("A amostra passaria de {maior}: aceite um erro maior"),
            format!("The sample would exceed {maior}: accept a larger error"),
        )));
    }
    Ok(Minimo { critico, valor, n })
}

const ERRO: Nomes = ["O erro", "The error"];

/// n = (z·σ/E)²: resolve E = z·σ/√n.
pub(crate) fn minimo_da_media(sigma: f64, erro: f64, conf: f64) -> Result<Minimo, Erro> {
    positivo(SIGMA, sigma)?;
    positivo(ERRO, erro)?;
    minimo(&quadrado(&dividido(&lido(sigma), &lido(erro))), conf)
}

/// n = z²·p(1 − p)/E²: resolve E = z·√(p(1 − p)/n).
///
/// p = 0 e p = 1 são recusados: a fórmula daria n = 0, como se uma população sem
/// variação conhecida dispensasse a amostra.
pub(crate) fn minimo_da_proporcao(p: f64, erro: f64, conf: f64) -> Result<Minimo, Erro> {
    if p <= 0.0 || p >= 1.0 {
        let meio = numero(0.5, 1);
        return Err(Erro(frase(
            format!(
                "A proporção prevista precisa ser maior que 0 e menor que 1: sem palpite, use {meio}"
            ),
            format!(
                "The expected proportion must be greater than 0 and less than 1: with no guess, use {meio}"
            ),
        )));
    }
    entre_zero_e_um(ERRO, erro)?;
    let p = lido(p);
    let variancia = p.vezes(&um_menos(&p));
    minimo(&dividido(&variancia, &quadrado(&lido(erro))), conf)
}

// ---------------------------------------------------------------- poder

const SIGMA: Nomes = ["O desvio σ", "The standard deviation σ"];

pub(crate) struct Poder {
    pub meia_alfa: Racional,
    pub critico: f64,
    /// diferença·√n/σ, a média de z quando a diferença existe.
    pub deslocamento: Medida,
    /// As áreas além do crítico de cima e do de baixo.
    pub acima: f64,
    pub abaixo: f64,
    pub poder: f64,
    /// 1 − poder, calculado direto: com poder perto de 1 ele é minúsculo.
    pub beta: f64,
}

/// Poder do teste z bilateral de uma média, com σ conhecido.
///
/// Quando a diferença existe, z ~ N(δ; 1): o poder é P(z > c) + P(z < −c), e β é a
/// área entre os críticos.
pub(crate) fn poder(diferenca: f64, sigma: f64, n: f64, alfa: f64) -> Result<Poder, Erro> {
    positivo(SIGMA, sigma)?;
    inteiro(N[0], n, 1.0, MAIOR_N_NORMAL)?;
    let nivel = ["O nível α", "The level α"];
    entre_zero_e_um(nivel, alfa)?;
    na_faixa(nivel, alfa, MENOR_ALFA, MAIOR_ALFA)?;
    let meia_alfa = metade(&lido(alfa));
    let lei = normal()?;
    let critico = lei.quantil_superior(meia_alfa.para_f64().0)?;
    let razao = dividido(&lido(diferenca), &lido(sigma));
    let deslocamento = Medida::raiz(&quadrado(&razao).vezes(&lido(n)), razao.negativo());
    let delta = deslocamento.aproximado().clamp(-f64::MAX, f64::MAX);
    let acima = lei.caudas(critico - delta)?.acima;
    let abaixo = lei.caudas(-critico - delta)?.ate;
    let entre = Evento::Entre(-critico - delta, critico - delta);
    Ok(Poder {
        meia_alfa,
        critico,
        deslocamento,
        acima,
        abaixo,
        poder: (acima + abaixo).min(1.0),
        beta: lei.probabilidade(entre)?.p,
    })
}

/// n menor que o que se costuma pedir para a média ser perto da normal.
pub(crate) fn amostra_pequena(n: f64) -> bool {
    n < AMOSTRA_PEQUENA as f64
}

/// Com este n e este p, a normal aproxima mal a binomial.
pub(crate) fn poucos_com(n: f64, p: f64) -> bool {
    let contagem = Proporcao {
        sucessos: 0,
        n: n as u64,
    };
    contagem.poucos_esperados(&lido(p))
}
