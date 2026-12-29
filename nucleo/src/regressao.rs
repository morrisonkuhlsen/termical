//! Reta de mínimos quadrados e correlação de uma lista de pares.
//!
//! Sxx, Sxy e Syy são frações exatas ([`Amostra`]). Daí saem também exatos a soma
//! dos quadrados dos resíduos, que num ajuste quase perfeito é uma diferença de
//! números quase iguais, e os quadrados de r, de sₑ e de t: só a raiz arredonda.
//!
//! Fórmulas: N. Draper e H. Smith, "Applied Regression Analysis", 3ª ed.,
//! capítulo 1.

use crate::dados::{Amostra, Medida, dividido, recusa, soma};
use crate::distribuicoes::Distribuicao;
use crate::expressao::racional::Racional;
use crate::modo::Erro;
use crate::variavel::raiz_decimal;

/// Meia unidade do 15º algarismo, em fração do valor: o que uma planilha, que
/// guarda 15, pode ter arredondado.
const ARREDONDAMENTO: f64 = 5e-15;

pub(crate) struct Pares {
    pub x: Amostra,
    pub y: Amostra,
    /// Σ(xᵢ − x̄)(yᵢ − ȳ).
    pub sxy: Racional,
}

fn raiz(valor: &Racional) -> f64 {
    raiz_decimal(valor).valor()
}

/// Dobro do posto de cada valor, com o posto médio nos empates. O dobro é inteiro.
fn postos(amostra: &Amostra) -> Vec<i64> {
    let mut ordem: Vec<usize> = (0..amostra.valores.len()).collect();
    ordem.sort_by(|a, b| amostra.valores[*a].total_cmp(&amostra.valores[*b]));
    let mut postos = vec![0; ordem.len()];
    let mut antes = 0;
    for iguais in ordem.chunk_by(|a, b| amostra.valores[*a] == amostra.valores[*b]) {
        let ate = antes + iguais.len();
        for i in iguais {
            postos[*i] = (antes + ate + 1) as i64;
        }
        antes = ate;
    }
    postos
}

impl Pares {
    pub fn novos(pares: &[(f64, f64)]) -> Result<Self, Erro> {
        if pares.is_empty() {
            return recusa(
                "A lista está vazia: preencha x e y e inclua",
                "The list is empty: fill in x and y and add them",
            );
        }
        let x: Vec<f64> = pares.iter().map(|p| p.0).collect();
        let y: Vec<f64> = pares.iter().map(|p| p.1).collect();
        let (x, y) = (Amostra::nova(&x)?, Amostra::nova(&y)?);
        let produtos = x.desvios.iter().zip(&y.desvios).map(|(a, b)| a.vezes(b));
        let sxy = soma(produtos).racional();
        let sxy = sxy.vezes(&x.unidade).vezes(&y.unidade);
        Ok(Self { x, y, sxy })
    }

    pub fn n(&self) -> u64 {
        self.x.n()
    }

    /// A medida da tecla `id`, fora a previsão. `None` se ela não existe.
    pub fn medida(&self, id: &str) -> Option<Result<Medida, Erro>> {
        Some(match id {
            "r" => self.correlacao(),
            "b1" => self.inclinacao(),
            "b0" => self.intercepto(),
            "r2" => self.determinacao(),
            "cov" => self.covariancia(),
            "rs" => self.spearman(),
            "se" => self.erro_residual(),
            "tb" => self.t(),
            "pb" => self.p_valor(),
            _ => return None,
        })
    }

    // --------------------------------------------------------- condições

    fn dois_pares(&self) -> Result<(), Erro> {
        if self.n() < 2 {
            return recusa(
                "Com um par só não há reta nem correlação: inclua mais um",
                "A single pair has no line or correlation: add one more",
            );
        }
        Ok(())
    }

    fn x_varia(&self) -> Result<(), Erro> {
        self.dois_pares()?;
        if !self.x.varia() {
            return recusa(
                "Todos os x são iguais: a reta e a correlação pedem pelo menos dois x diferentes",
                "All x are equal: the line and the correlation take at least two different x",
            );
        }
        Ok(())
    }

    fn os_dois_variam(&self) -> Result<(), Erro> {
        self.x_varia()?;
        if !self.y.varia() {
            return recusa(
                "Todos os y são iguais: a correlação divide pelo desvio de y, que é zero",
                "All y are equal: the correlation divides by the standard deviation of y, which is zero",
            );
        }
        Ok(())
    }

    /// n − 2. Com dois pares a reta passa pelos dois, e não sobra resíduo.
    fn graus(&self) -> Result<Racional, Erro> {
        self.x_varia()?;
        if self.n() < 3 {
            return recusa(
                "O erro padrão dos resíduos divide por n − 2: inclua pelo menos três pares",
                "The residual standard error divides by n − 2: add at least three pairs",
            );
        }
        Ok(Racional::natural(self.n() - 2))
    }

    fn tem_residuo(&self) -> Result<(), Erro> {
        if !self.y.varia() {
            return recusa(
                "Todos os y são iguais: a reta é horizontal, sem resíduo, e t seria 0/0",
                "All y are equal: the line is horizontal with no residuals, and t would be 0/0",
            );
        }
        if self.residuos().e_zero() {
            return recusa(
                "Todos os pontos estão na reta: o erro padrão é zero, e t e o p-valor dividem por ele",
                "Every point is on the line: the standard error is zero, and t and the p-value divide by it",
            );
        }
        Ok(())
    }

    /// Os resíduos existem, mas são do tamanho do que arredondar x e y no 15º
    /// algarismo já faria: sₑ ≤ 5·10⁻¹⁵·(‖y‖ + |b₁|·‖x‖)/√n.
    ///
    /// É o aviso "essentially perfect fit" de `summary.lm`, do R, que compara a
    /// variância dos resíduos com 10⁻³⁰·(média² + variância de ŷ). Lá o limite é o
    /// erro da conta em `f64`; aqui a conta é exata, e o que resta é o dos dados.
    pub fn quase_perfeito(&self) -> bool {
        let Ok(residual) = self.erro_residual() else {
            return false;
        };
        let n = Racional::natural(self.n());
        // √(Σv²/n), com Σv² = Σ(v − v̄)² + n·v̄².
        let tamanho = |a: &Amostra| {
            let quadrado = dividido(&a.quadrados, &n).mais(&a.media.vezes(&a.media));
            Racional::do_digitado(raiz(&quadrado))
        };
        let b1 = self.b1();
        let b1 = if b1.negativo() { b1.oposto() } else { b1 };
        let dos_dados = tamanho(&self.y).mais(&b1.vezes(&tamanho(&self.x)));
        let limite = dos_dados.vezes(&Racional::do_digitado(ARREDONDAMENTO));
        let residual = residual.racional();
        !residual.e_zero() && !limite.menos(&residual).negativo()
    }

    // ------------------------------------------------------------ contas

    fn r2_exato(&self) -> Racional {
        let produto = self.x.quadrados.vezes(&self.y.quadrados);
        dividido(&self.sxy.vezes(&self.sxy), &produto)
    }

    /// Σ(yᵢ − ŷᵢ)² = Syy − Sxy²/Sxx.
    pub fn residuos(&self) -> Racional {
        let explicada = dividido(&self.sxy.vezes(&self.sxy), &self.x.quadrados);
        self.y.quadrados.menos(&explicada)
    }

    fn b1(&self) -> Racional {
        dividido(&self.sxy, &self.x.quadrados)
    }

    pub fn correlacao(&self) -> Result<Medida, Erro> {
        self.os_dois_variam()?;
        let negativa = self.sxy.negativo();
        Ok(Medida::raiz(&self.r2_exato(), negativa))
    }

    pub fn determinacao(&self) -> Result<Medida, Erro> {
        self.os_dois_variam()?;
        Ok(Medida::exata(&self.r2_exato()))
    }

    pub fn inclinacao(&self) -> Result<Medida, Erro> {
        self.x_varia()?;
        Ok(Medida::exata(&self.b1()))
    }

    pub fn intercepto(&self) -> Result<Medida, Erro> {
        self.previsao(0.0)
    }

    /// ŷ = ȳ + b₁(x − x̄).
    pub fn previsao(&self, x: f64) -> Result<Medida, Erro> {
        self.x_varia()?;
        let distancia = Racional::do_digitado(x).menos(&self.x.media);
        let valor = self.y.media.mais(&self.b1().vezes(&distancia));
        Ok(Medida::exata(&valor))
    }

    pub fn covariancia(&self) -> Result<Medida, Erro> {
        if self.n() < 2 {
            return recusa(
                "A covariância amostral divide por n − 1: inclua pelo menos dois pares",
                "The sample covariance divides by n − 1: add at least two pairs",
            );
        }
        let graus = Racional::natural(self.n() - 1);
        Ok(Medida::exata(&dividido(&self.sxy, &graus)))
    }

    /// Correlação de Pearson dos postos, que vale também com empates: M. Kendall e
    /// J. Gibbons, "Rank Correlation Methods", 5ª ed., seção 3.8.
    pub fn spearman(&self) -> Result<Medida, Erro> {
        self.os_dois_variam()?;
        let centro = self.n() as i64 + 1;
        let (a, b) = (postos(&self.x), postos(&self.y));
        // Até 1000 pares, cada soma fica abaixo de 4·10⁸ e os produtos, de 2⁶⁴.
        let soma = |u: &[i64], v: &[i64]| -> i64 {
            let pares = u.iter().zip(v);
            pares.map(|(a, b)| (a - centro) * (b - centro)).sum()
        };
        let natural = |v: i64| Racional::natural(v.unsigned_abs());
        let xy = soma(&a, &b);
        let quadrado = dividido(
            &natural(xy).potencia(2),
            &natural(soma(&a, &a)).vezes(&natural(soma(&b, &b))),
        );
        Ok(Medida::raiz(&quadrado, xy < 0))
    }

    /// sₑ = √(SQE/(n − 2)).
    pub fn erro_residual(&self) -> Result<Medida, Erro> {
        let graus = self.graus()?;
        let quadrado = dividido(&self.residuos(), &graus);
        Ok(Medida::raiz(&quadrado, false))
    }

    /// Erro padrão de b₁, sₑ/√Sxx.
    pub fn erro_padrao_da_inclinacao(&self) -> Result<Medida, Erro> {
        let quadrado = dividido(&self.residuos(), &self.graus()?);
        let quadrado = dividido(&quadrado, &self.x.quadrados);
        Ok(Medida::raiz(&quadrado, false))
    }

    /// t = b₁/(sₑ/√Sxx), calculado por t² = (n − 2)·Sxy²/(Sxx·SQE).
    pub fn t(&self) -> Result<Medida, Erro> {
        let graus = self.graus()?;
        self.tem_residuo()?;
        let quadrado = dividido(
            &graus.vezes(&self.sxy).vezes(&self.sxy),
            &self.x.quadrados.vezes(&self.residuos()),
        );
        Ok(Medida::raiz(&quadrado, self.sxy.negativo()))
    }

    /// p bilateral de H₀: β₁ = 0, o dobro da cauda acima de |t|.
    pub fn p_valor(&self) -> Result<Medida, Erro> {
        let t = self.t()?;
        let modulo = t.aproximado().abs();
        let lei = Distribuicao::nova("t", &[self.n() as f64 - 2.0])?;
        // Além do maior `f64` a cauda também some: o maior serve.
        let p = 2.0 * lei.caudas(modulo.min(f64::MAX))?.acima;
        Ok(Medida::de_f64(p.min(1.0)))
    }
}
