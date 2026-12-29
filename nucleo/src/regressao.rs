//! Reta de mínimos quadrados e correlação de uma lista de pares.
//!
//! Sxx, Sxy e Syy são frações exatas ([`Amostra`]). Daí saem também exatos a soma
//! dos quadrados dos resíduos, que num ajuste quase perfeito é uma diferença de
//! números quase iguais, e os quadrados de r, de sₑ e de t: só a raiz arredonda.
//!
//! Fórmulas: N. Draper e H. Smith, "Applied Regression Analysis", 3ª ed.,
//! capítulo 1.
//!
//! O erro que a entrada já trazia entra como fração do desvio de x e de y (εx e
//! εy, com ε = εx + εy). Os limites são de primeira ordem, com Cauchy-Schwarz nas
//! derivadas, e q = √(1 − r²).

use crate::dados::{Amostra, Medida, dividido, erro_de_entrada, recusa, soma};
use crate::distribuicoes::Distribuicao;
use crate::expressao::racional::Racional;
use crate::modo::Erro;
use crate::variavel::raiz_decimal;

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

    /// Os pontos fogem da reta, e não só pelo arredondamento da entrada.
    fn tem_residuo(&self) -> Result<(), Erro> {
        if !self.y.varia() {
            return recusa(
                "Todos os y são iguais: a reta é horizontal, sem resíduo, e t seria 0/0",
                "All y are equal: the line is horizontal with no residuals, and t would be 0/0",
            );
        }
        let ruido = self.ruido();
        if self.residuos().e_zero() || (ruido > 0.0 && self.q() <= 2.0 * ruido) {
            return recusa(
                "Todos os pontos estão na reta: o erro padrão é zero, e t e o p-valor dividem por ele",
                "Every point is on the line: the standard error is zero, and t and the p-value divide by it",
            );
        }
        Ok(())
    }

    // ------------------------------------------------------------- erros

    fn ruido(&self) -> f64 {
        self.x.ruido() + self.y.ruido()
    }

    fn r2_exato(&self) -> Racional {
        let produto = self.x.quadrados.vezes(&self.y.quadrados);
        dividido(&self.sxy.vezes(&self.sxy), &produto)
    }

    /// √(1 − r²).
    fn q(&self) -> f64 {
        raiz(&dividido(&self.residuos(), &self.y.quadrados))
    }

    /// `ruido` na escala de y/x: o que b₁ pode mudar.
    fn erro_da_inclinacao(&self) -> f64 {
        let ruido = self.x.erro / raiz(&self.x.quadrados);
        let de_x = ruido * raiz(&dividido(&self.y.quadrados, &self.x.quadrados));
        let de_y = self.y.erro / raiz(&self.x.quadrados);
        (de_x + de_y) * (self.n() as f64).sqrt()
    }

    // ------------------------------------------------------------ contas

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
        let ruido = self.ruido();
        let erro = ruido * (self.q() + ruido);
        let negativa = self.sxy.negativo();
        Ok(Medida::raiz(&self.r2_exato(), negativa, erro))
    }

    pub fn determinacao(&self) -> Result<Medida, Erro> {
        self.os_dois_variam()?;
        let r2 = self.r2_exato();
        let ruido = self.ruido();
        let erro = ruido * (2.0 * raiz(&r2) * self.q() + ruido);
        Ok(Medida::exata(&r2, erro))
    }

    pub fn inclinacao(&self) -> Result<Medida, Erro> {
        self.x_varia()?;
        Ok(Medida::exata(&self.b1(), self.erro_da_inclinacao()))
    }

    pub fn intercepto(&self) -> Result<Medida, Erro> {
        self.previsao(0.0)
    }

    /// ŷ = ȳ + b₁(x − x̄).
    pub fn previsao(&self, x: f64) -> Result<Medida, Erro> {
        self.x_varia()?;
        let b1 = self.b1();
        let distancia = Racional::do_digitado(x).menos(&self.x.media);
        let valor = self.y.media.mais(&b1.vezes(&distancia));
        let de_x = self.x.erro + erro_de_entrada(x);
        let mut erro = self.y.erro;
        // Sem erro em x e em y, um produto infinito · 0 não entra na conta.
        if de_x > 0.0 {
            erro += b1.para_f64().0.abs() * de_x;
        }
        if self.x.erro + self.y.erro > 0.0 {
            erro += distancia.para_f64().0.abs() * self.erro_da_inclinacao();
        }
        Ok(Medida::exata(&valor, erro))
    }

    pub fn covariancia(&self) -> Result<Medida, Erro> {
        if self.n() < 2 {
            return recusa(
                "A covariância amostral divide por n − 1: inclua pelo menos dois pares",
                "The sample covariance divides by n − 1: add at least two pairs",
            );
        }
        let graus = Racional::natural(self.n() - 1);
        let desvio = |a: &Amostra| raiz(&dividido(&a.quadrados, &graus));
        let folga = (self.n() as f64 / (self.n() - 1) as f64).sqrt();
        let (ex, ey) = (self.x.erro * folga, self.y.erro * folga);
        let erro = if ex + ey > 0.0 {
            desvio(&self.x) * ey + desvio(&self.y) * ex + ex * ey
        } else {
            0.0
        };
        Ok(Medida::exata(&dividido(&self.sxy, &graus), erro))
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
        Ok(Medida::raiz(&quadrado, xy < 0, 0.0))
    }

    /// sₑ = √(SQE/(n − 2)).
    pub fn erro_residual(&self) -> Result<Medida, Erro> {
        let graus = self.graus()?;
        let quadrado = dividido(&self.residuos(), &graus);
        // A projeção não aumenta distâncias: ‖e‖ muda em até √n(δy + |b₁|δx).
        let mut erro = self.y.erro;
        if self.x.erro > 0.0 {
            erro += self.b1().para_f64().0.abs() * self.x.erro;
        }
        let n = self.n() as f64;
        Ok(Medida::raiz(
            &quadrado,
            false,
            erro * (n / (n - 2.0)).sqrt(),
        ))
    }

    /// Erro padrão de b₁, sₑ/√Sxx.
    pub fn erro_padrao_da_inclinacao(&self) -> Result<Medida, Erro> {
        let quadrado = dividido(&self.residuos(), &self.graus()?);
        Ok(Medida::raiz(
            &dividido(&quadrado, &self.x.quadrados),
            false,
            0.0,
        ))
    }

    /// t = b₁/(sₑ/√Sxx), calculado por t² = (n − 2)·Sxy²/(Sxx·SQE).
    pub fn t(&self) -> Result<Medida, Erro> {
        let graus = self.graus()?;
        self.tem_residuo()?;
        let quadrado = dividido(
            &graus.vezes(&self.sxy).vezes(&self.sxy),
            &self.x.quadrados.vezes(&self.residuos()),
        );
        // t = √(n − 2)·r/q, e dt/dr = √(n − 2)/q³, com r incerto em q·ε.
        let ruido = self.ruido();
        let erro = if ruido > 0.0 {
            let q = self.q();
            (self.n() as f64 - 2.0).sqrt() * ruido * (q + ruido) / q.powi(3)
        } else {
            0.0
        };
        Ok(Medida::raiz(&quadrado, self.sxy.negativo(), erro))
    }

    /// p bilateral de H₀: β₁ = 0, o dobro da cauda acima de |t|.
    pub fn p_valor(&self) -> Result<Medida, Erro> {
        let t = self.t()?;
        let modulo = t.aproximado().abs();
        let lei = Distribuicao::nova("t", &[self.n() as f64 - 2.0])?;
        // Além do maior `f64` a cauda também some: o maior serve.
        let p = 2.0 * lei.caudas(modulo.min(f64::MAX))?.acima;
        let erro = if t.erro() > 0.0 {
            2.0 * lei.densidade(modulo.min(f64::MAX)) * t.erro()
        } else {
            0.0
        };
        Ok(Medida::de_f64(p.min(1.0), erro))
    }
}
