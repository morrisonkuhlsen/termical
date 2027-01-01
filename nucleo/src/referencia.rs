//! Porta de entrada do harness: liga o nome usado em `referencia/*.tsv` à
//! função que o programa de fato usa.
//!
//! Só chame funções do núcleo aqui. Nada de fórmula, tabela ou valor fixo.
//! `None` quer dizer "ainda não existe" e faz o teste da fase falhar.

use crate::dados::Amostra;
use crate::distribuicoes::Distribuicao;
use crate::inferencia::{self, Desvio, DoisDesvios, DuasMedias, DuasProporcoes, Media, Proporcao};
use crate::modo::Erro;
use crate::regressao::Pares;
use crate::variavel::Tabela;
use crate::{combinatoria, especiais, eventos, expressao as analisador};

/// Funções em ponto flutuante. Formato dos argumentos: `docs/ESPEC.md`.
#[must_use]
pub fn numerico(funcao: &str, args: &[f64]) -> Option<Result<Vec<f64>, Erro>> {
    if let ("ln_gama", &[x]) = (funcao, args) {
        return Some(Ok(vec![especiais::ln_gama(x)]));
    }
    if funcao == "dad.mo" {
        return Some(Amostra::nova(args).map(|a| a.modas().0));
    }
    if let Some(valores) = inferencia(funcao, args) {
        return Some(valores);
    }
    let valor = evento(funcao, args)
        .or_else(|| variavel(funcao, args))
        .or_else(|| dados(funcao, args))
        .or_else(|| regressao(funcao, args))
        .or_else(|| distribuicao(funcao, args));
    valor.map(|r| r.map(|v| vec![v]))
}

/// Teclas do modo Eventos.
fn evento(funcao: &str, args: &[f64]) -> Option<Result<f64, Erro>> {
    let exata = match (funcao, args) {
        ("un", &[a, b, ab]) => eventos::uniao(a, b, ab).map(|u| u.valor),
        ("cond", &[ab, b]) => eventos::condicional(ab, b),
        ("inter", &[c, b]) => eventos::intersecao(c, b),
        ("tot", &[a, c, d]) => eventos::total(a, c, d).map(|t| t.total),
        ("bay", &[a, c, d]) => eventos::bayes(a, c, d).map(|(valor, _)| valor),
        ("comp", &[a]) => eventos::complementar(a),
        ("dif", &[a, ab]) => eventos::sem_b(a, ab),
        ("odds", &[a]) => eventos::chance(a).map(|c| c.valor),
        ("um", &[p, n]) => return Some(eventos::pelo_menos_um(p, n).map(|u| u.valor)),
        _ => return None,
    };
    Some(exata.map(|v| v.para_f64().0))
}

/// Teclas do modo Variável aleatória, com x₁ p₁ x₂ p₂ …
fn variavel(funcao: &str, args: &[f64]) -> Option<Result<f64, Erro>> {
    let funcao = funcao.strip_prefix("va.")?;
    let pares: Vec<(f64, f64)> = args.as_chunks().0.iter().map(|&[x, p]| (x, p)).collect();
    let tabela = match Tabela::nova(&pares) {
        Ok(tabela) => tabela,
        Err(e) => return Some(Err(e)),
    };
    Some(Ok(match funcao {
        "E" => tabela.media().para_f64().0,
        "E2" => tabela.segundo_momento().para_f64().0,
        "V" => tabela.variancia().para_f64().0,
        "DP" => tabela.desvio(),
        "H" => tabela.entropia(),
        _ => return None,
    }))
}

/// Teclas do modo Dados.
fn dados(funcao: &str, args: &[f64]) -> Option<Result<f64, Erro>> {
    let id = funcao.strip_prefix("dad.")?;
    let amostra = match Amostra::nova(args) {
        Ok(amostra) => amostra,
        Err(e) => return Some(Err(e)),
    };
    amostra
        .medida(id)
        .map(|medida| medida.map(|m| m.aproximado()))
}

/// Teclas do modo Regressão, com x₁ y₁ x₂ y₂ … A previsão recebe antes o x novo.
fn regressao(funcao: &str, args: &[f64]) -> Option<Result<f64, Erro>> {
    let id = funcao.strip_prefix("reg.")?;
    let (novo, args) = match (id, args) {
        ("prever", [novo, resto @ ..]) => (Some(*novo), resto),
        _ => (None, args),
    };
    let lista: Vec<(f64, f64)> = args.as_chunks().0.iter().map(|&[x, y]| (x, y)).collect();
    let pares = match Pares::novos(&lista) {
        Ok(pares) => pares,
        Err(e) => return Some(Err(e)),
    };
    let medida = match novo {
        Some(x) => pares.previsao(x),
        None => pares.medida(id)?,
    };
    Some(medida.map(|m| m.aproximado()))
}

/// Teclas do modo Inferência. Intervalo dá os dois limites; teste, a estatística e
/// o p bilateral.
fn inferencia(funcao: &str, args: &[f64]) -> Option<Result<Vec<f64>, Erro>> {
    Some(match (funcao, args) {
        ("im", &[m, s, n, conf]) => Media::nova(m, s, n)
            .and_then(|a| a.intervalo(conf))
            .map(|i| i.limites.to_vec()),
        ("ip", &[x, n, conf]) => Proporcao::nova(x, n)
            .and_then(|a| a.intervalo(conf))
            .map(|i| i.limites.to_vec()),
        ("iv", &[s, n, conf]) => Desvio::novo(s, n)
            .and_then(|a| a.intervalo(conf))
            .map(|i| i.limites.to_vec()),
        ("idm", &[m1, s1, n1, m2, s2, n2, conf]) => DuasMedias::novas([m1, s1, n1, m2, s2, n2])
            .and_then(|a| a.intervalo(conf))
            .map(|i| i.limites.to_vec()),
        ("idp", &[x1, n1, x2, n2, conf]) => DuasProporcoes::novas([x1, n1, x2, n2])
            .and_then(|a| a.intervalo(conf))
            .map(|i| i.limites.to_vec()),
        ("tm", &[m, s, n, mu]) => Media::nova(m, s, n)
            .and_then(|a| a.teste(mu))
            .map(|t| t.par().to_vec()),
        ("tp", &[x, n, p0]) => Proporcao::nova(x, n)
            .and_then(|a| a.teste(p0))
            .map(|t| t.par().to_vec()),
        ("tv", &[s, n, sigma]) => Desvio::novo(s, n)
            .and_then(|a| a.teste(sigma))
            .map(|t| t.par().to_vec()),
        ("t2", &[m1, s1, n1, m2, s2, n2]) => DuasMedias::novas([m1, s1, n1, m2, s2, n2])
            .and_then(|a| a.teste())
            .map(|t| t.par().to_vec()),
        ("tp2", &[x1, n1, x2, n2]) => DuasProporcoes::novas([x1, n1, x2, n2])
            .and_then(|a| a.teste())
            .map(|t| t.par().to_vec()),
        ("tf", &[s1, n1, s2, n2]) => DoisDesvios::novos([s1, n1, s2, n2])
            .and_then(|a| a.teste())
            .map(|t| t.par().to_vec()),
        ("nm", &[sigma, erro, conf]) => {
            inferencia::minimo_da_media(sigma, erro, conf).map(|m| vec![m.n])
        }
        ("np", &[p, erro, conf]) => {
            inferencia::minimo_da_proporcao(p, erro, conf).map(|m| vec![m.n])
        }
        ("pw", &[diferenca, sigma, n, alfa]) => {
            inferencia::poder(diferenca, sigma, n, alfa).map(|p| vec![p.poder])
        }
        ("dc", &[m1, s1, n1, m2, s2, n2]) => {
            DuasMedias::novas([m1, s1, n1, m2, s2, n2]).map(|a| vec![a.efeito().aproximado()])
        }
        _ => return None,
    })
}

/// `<D>.<função>`, com os parâmetros da distribuição e depois x ou p.
fn distribuicao(funcao: &str, args: &[f64]) -> Option<Result<f64, Erro>> {
    let (id, funcao) = funcao.split_once('.')?;
    let (&x, parametros) = args.split_last()?;
    let d = match Distribuicao::nova(id, parametros) {
        Ok(d) => d,
        Err(e) => return Some(Err(e)),
    };
    Some(match funcao {
        "pdf" if !d.discreta() => Ok(d.densidade(x)),
        "pmf" if d.discreta() => Ok(d.densidade(x)),
        "cdf" => d.caudas(x).map(|c| c.ate),
        "sf" => d.caudas(x).map(|c| c.acima),
        "quantil" => d.quantil(x),
        _ => return None,
    })
}

/// Contagem exata. Devolve todos os dígitos, sem separador.
#[must_use]
pub fn exato(funcao: &str, args: &[u32]) -> Option<Result<String, Erro>> {
    let valor = match (funcao, args) {
        ("fat", &[n]) => combinatoria::fatorial(n),
        ("ate", &[n, ultimo]) => combinatoria::fatorial_ate(n, ultimo),
        ("arr", &[n, k]) => combinatoria::arranjo(n, k),
        ("comb", &[n, k]) => combinatoria::combinacao(n, k),
        ("rep", &[n, k]) => combinatoria::combinacao_repeticao(n, k),
        ("pot", &[n, k]) => combinatoria::potencia(n, k),
        ("circ", &[n]) => combinatoria::circular(n),
        ("pr", &[a, b, c]) => combinatoria::permutacao_repeticao(a, b, c),
        ("des", &[n]) => combinatoria::desarranjo(n),
        ("sti", &[n, k]) => combinatoria::stirling2(n, k),
        ("cat", &[n]) => combinatoria::catalan(n),
        _ => return None,
    };
    Some(valor.map(|v| v.to_string()))
}

/// Expressão livre, na sintaxe da calculadora.
#[must_use]
pub fn expressao(texto: &str) -> Option<Result<f64, Erro>> {
    Some(analisador::resolver(texto, None).map(|conta| conta.valor))
}
