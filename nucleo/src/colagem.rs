//! Lista colada de planilha, texto ou página, em linhas de números.

use crate::formato::ler_numero;
use crate::idioma::{frase, ingles};
use crate::modo::Erro;

/// Linhas de `colunas` valores cada.
///
/// Separam os valores: espaço, tabulação, quebra de linha, `;` e a vírgula
/// seguida de espaço. A vírgula entre dígitos é decimal; em inglês, onde a marca
/// decimal é o ponto, toda vírgula separa. Uma primeira linha sem nenhum número é
/// o cabeçalho da planilha e fica de fora.
///
/// # Errors
/// Texto sem número, valor que não é número ou linha com outra quantidade de
/// valores. Com mais de uma coluna, um texto de uma linha só vale se os valores
/// fecham as linhas.
pub fn ler_colagem(texto: &str, colunas: usize) -> Result<Vec<Vec<f64>>, Erro> {
    let colunas = colunas.max(1);
    let mut linhas: Vec<(usize, Vec<&str>)> = texto
        .lines()
        .enumerate()
        .map(|(i, linha)| (i + 1, separa(linha)))
        .filter(|(_, valores)| !valores.is_empty())
        .collect();
    let numero = |texto: &str| ler_numero("", texto).ok();
    // Só o que não tem algarismo é título: "1.5" no lugar de "1,5" é um erro a
    // mostrar, e não uma linha a pular.
    let titulo = |t: &&str| !t.contains(|c: char| c.is_ascii_digit());
    if linhas.len() > 1 && linhas[0].1.iter().all(titulo) {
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
        assert_eq!(um("1.5,2, -3"), Ok(vec![1.5, 2.0, -3.0]));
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
