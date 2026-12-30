//! Lista colada de planilha, texto ou página, em linhas de números.

use crate::formato::ler_numero;
use crate::idioma::{frase, ingles};
use crate::modo::Erro;

/// Linhas de `colunas` valores cada.
///
/// Separam os valores: espaço, tabulação, quebra de linha, `;` e a vírgula
/// seguida de espaço. A vírgula entre dígitos é decimal; em inglês, onde a marca
/// decimal é o ponto, toda vírgula separa. Uma primeira linha só de palavras é o
/// cabeçalho da planilha e fica de fora.
///
/// O que pode ser lido de dois jeitos é recusado: em inglês, a vírgula colada entre
/// dois algarismos, porque `1,200` pode ser mil e duzentos e `1,25`, um e um quarto
/// de quem usa vírgula decimal; em português a vírgula colada só ao valor de
/// depois, como em `10 ,5`.
///
/// # Errors
/// Texto sem número, valor que não é número ou linha com outra quantidade de
/// valores. Com mais de uma coluna, um texto de uma linha só vale se os valores
/// fecham as linhas.
pub fn ler_colagem(texto: &str, colunas: usize) -> Result<Vec<Vec<f64>>, Erro> {
    let colunas = colunas.max(1);
    // Marca que alguns programas põem no começo do texto (BOM).
    let texto = texto.trim_start_matches('\u{feff}');
    if let Some((i, trecho)) = texto
        .lines()
        .enumerate()
        .find_map(|(i, linha)| Some((i + 1, ambiguo(linha)?)))
    {
        return Err(dois_jeitos(&trecho, i));
    }
    let mut linhas: Vec<(usize, Vec<&str>)> = texto
        .lines()
        .enumerate()
        .map(|(i, linha)| (i + 1, separa(linha)))
        .filter(|(_, valores)| !valores.is_empty())
        .collect();
    // Planilhas escrevem a potência com E maiúsculo.
    let numero = |texto: &str| ler_numero("", &texto.replace('E', "e")).ok();
    // Título tem palavra e nenhum algarismo, como "Taxa %": "1.5" no lugar de "1,5"
    // ou um valor que falta são erros a mostrar, e não linhas a pular.
    let falta = |t: &&str| {
        t.contains(|c: char| c.is_ascii_digit() || c == '#')
            || ["na", "n/a", "nan", "null"].contains(&&*t.to_lowercase())
    };
    let titulo = |textos: &[&str]| {
        textos.iter().any(|t| t.contains(char::is_alphabetic)) && !textos.iter().any(falta)
    };
    if linhas.len() > 1 && titulo(&linhas[0].1) {
        linhas.remove(0);
    }
    if linhas.is_empty() {
        return Err(Erro(
            frase(
                "O texto colado não tem números",
                "The pasted text has no numbers",
            )
            .to_owned(),
        ));
    }
    let uma_so = linhas.len() == 1;
    let mut saida = Vec::new();
    for (i, textos) in linhas {
        let certa = if colunas == 1 || uma_so {
            textos.len().is_multiple_of(colunas)
        } else {
            textos.len() == colunas
        };
        if !certa {
            let n = textos.len();
            return Err(Erro(frase(
                format!("Cole {colunas} valores por linha: a linha {i} tem {n}"),
                format!("Paste {colunas} values per row: row {i} has {n}"),
            )));
        }
        let valores: Vec<f64> = textos
            .iter()
            .map(|t| numero(t).ok_or_else(|| nao_e_numero(t, i)))
            .collect::<Result<_, _>>()?;
        saida.extend(valores.chunks(colunas).map(<[f64]>::to_vec));
    }
    Ok(saida)
}

fn separa(linha: &str) -> Vec<&str> {
    linha
        .split(|c: char| c.is_whitespace() || c == ';' || (ingles() && c == ','))
        // Depois do corte no espaço, a vírgula que separa ficou no fim.
        .map(|t| t.trim_end_matches(','))
        .filter(|t| !t.is_empty())
        .collect()
}

/// O primeiro trecho da linha que pode ser um número ou dois.
fn ambiguo(linha: &str) -> Option<String> {
    let pedacos = |separa: fn(char) -> bool| {
        linha
            .split(move |c| c == ';' || separa(c))
            .map(|t| t.trim_end_matches(','))
            .filter(|t| !t.is_empty())
    };
    if ingles() {
        if let Some(t) = pedacos(char::is_whitespace).find(|t| virgula_colada(t)) {
            return Some(t.to_owned());
        }
    } else {
        let colada = |t: &&str| t.starts_with(',');
        if let Some(t) = pedacos(char::is_whitespace).skip(1).find(colada) {
            return Some(t.to_owned());
        }
    }
    // O espaço que não quebra a linha separa milhares: 1 234,5.
    let estreito = |c: char| matches!(c, '\u{a0}' | '\u{202f}' | '\u{2009}');
    pedacos(|c| c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{202f}' | '\u{2009}'))
        .find(|t| com_milhares(t, estreito))
        .map(str::to_owned)
}

fn virgula_colada(texto: &str) -> bool {
    let algarismo = |b: u8| b.is_ascii_digit();
    texto
        .as_bytes()
        .windows(3)
        .any(|t| algarismo(t[0]) && t[1] == b',' && algarismo(t[2]))
}

/// `1 234 567,8`: um grupo de até três algarismos e os outros de três.
fn com_milhares(texto: &str, separa: impl Fn(char) -> bool) -> bool {
    let sem_sinal = texto.trim_start_matches(['+', '-', '−']);
    let inteiro = sem_sinal
        .split(|c: char| !c.is_ascii_digit() && !separa(c))
        .next()
        .unwrap_or("");
    let mut grupos = inteiro.split(separa);
    let digitos = |g: &str| g.bytes().all(|b| b.is_ascii_digit());
    let primeiro = grupos
        .next()
        .is_some_and(|g| (1..=3).contains(&g.len()) && digitos(g));
    let mut resto = grupos.peekable();
    primeiro && resto.peek().is_some() && resto.all(|g| g.len() == 3 && digitos(g))
}

fn dois_jeitos(texto: &str, linha: usize) -> Erro {
    let curto: String = texto.chars().take(20).collect();
    Erro(frase(
        format!(
            "Na linha {linha}, “{curto}” pode ser um número ou dois: use vírgula só nas casas decimais, não separe os milhares e ponha um espaço ou ; entre os valores"
        ),
        format!(
            "In row {linha}, “{curto}” could be one number or two: use a point for decimals, do not separate thousands, and put a space or ; between values"
        ),
    ))
}

fn nao_e_numero(texto: &str, linha: usize) -> Erro {
    let curto: String = texto.chars().take(20).collect();
    Erro(frase(
        format!(
            "Na linha {linha}, “{curto}” não é um número: use vírgula nas casas decimais e não separe os milhares"
        ),
        format!(
            "In row {linha}, “{curto}” is not a number: use a point for decimals and do not separate thousands"
        ),
    ))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::idioma::{Idioma, usar};

    #[test]
    fn separadores() {
        let um = |t: &str| ler_colagem(t, 1).map(|l| l.concat());
        for texto in [
            "1,5 2 −3",
            "1,5, 2, -3",
            "1,5;2;-3",
            "1,5\n2\r\n-3\n\n",
            "1,5\t2\t-3",
            "valor\n1,5\n2\n-3",
        ] {
            assert_eq!(um(texto), Ok(vec![1.5, 2.0, -3.0]), "{texto:?}");
        }
        assert_eq!(um("1,2,3").map_err(|e| e.0.contains("1,2,3")), Err(true));
        assert_eq!(
            um("7\n1.5").map_err(|e| e.0.starts_with("Na linha 2")),
            Err(true)
        );
        assert!(um("").is_err() && um("a b").is_err() && um("1 dois 3").is_err());
        assert!(um("1e999").is_err());
        // O primeiro valor errado não passa por cabeçalho.
        assert!(um("1.5\n2").is_err());
        usar(Idioma::Ingles);
        assert_eq!(um("1.5, 2, -3"), Ok(vec![1.5, 2.0, -3.0]));
        usar(Idioma::Portugues);
    }

    /// O que tem duas leituras é recusado, com a linha.
    #[test]
    fn duas_leituras() {
        let um = |t: &str| ler_colagem(t, 1).map(|l| l.concat());
        for texto in [
            "10 ,5 ,7",
            "1\u{a0}234,5",
            "3 1\u{202f}234\u{202f}567 4",
            "−1\u{a0}234",
        ] {
            let e = um(texto).unwrap_err().0;
            assert!(e.contains("um número ou dois"), "{texto:?}: {e}");
        }
        assert_eq!(
            um("7\n10 ,5").map_err(|e| e.0.starts_with("Na linha 2")),
            Err(true)
        );
        assert_eq!(um("3\n,5\n7"), Ok(vec![3.0, 0.5, 7.0]));
        assert_eq!(um("10\u{a0}20 , 30"), Ok(vec![10.0, 20.0, 30.0]));
        assert_eq!(um("\u{feff}1E3 2,5E-07"), Ok(vec![1000.0, 2.5e-7]));
        for titulo in ["Taxa %", "Preço / un", "Receita (R$)", "x"] {
            let texto = format!("{titulo}\n1\n2");
            assert_eq!(um(&texto), Ok(vec![1.0, 2.0]), "{titulo}");
        }
        for falta in ["NA\n1\n2", "-\n1\n2", "#N/D\n1\n2"] {
            assert!(um(falta).is_err(), "{falta}");
        }

        usar(Idioma::Ingles);
        for texto in [
            "Revenue\n1,200\n1,350\n1,500",
            "1,234.5",
            "7 -1,234,567",
            "1,200, 1,350",
            "$1,200",
            "1,25\n2,5",
            "1.234,56",
            "3.5,1,200",
            "1200,350,1.5",
        ] {
            assert!(um(texto).is_err(), "{texto:?}");
        }
        assert!(ler_colagem("1,234\n2,345", 2).is_err());
        assert!(ler_colagem("x,y\n1,2.1", 2).is_err());
        assert_eq!(um("1200, 350;1.5"), Ok(vec![1200.0, 350.0, 1.5]));
        assert_eq!(um("10 ,5 ,7"), Ok(vec![10.0, 5.0, 7.0]));
        let pares = Ok(vec![vec![1.0, 2.1], vec![2.0, 300.0]]);
        assert_eq!(ler_colagem("x,y\n1, 2.1\n2;300", 2), pares);
        usar(Idioma::Portugues);
    }

    #[test]
    fn duas_colunas() {
        let certo = Ok(vec![vec![1.0, 2.1], vec![2.0, 3.9]]);
        for texto in [
            "1 2,1\n2 3,9",
            "x\ty\n1\t2,1\n2\t3,9",
            "1 2,1 2 3,9",
            "1; 2,1\n2; 3,9",
        ] {
            assert_eq!(ler_colagem(texto, 2), certo, "{texto:?}");
        }
        // Os x numa linha e os y na outra não viram pares errados.
        assert!(ler_colagem("1 2 3 4\n5 6 7 8", 2).is_err());
        assert!(ler_colagem("1 2 3", 2).is_err());
    }
}
