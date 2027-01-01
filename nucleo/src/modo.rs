//! Contrato entre o cálculo e a interface.
//!
//! Um modo descreve suas teclas e campos e calcula uma [`Saida`]. A interface
//! desenha qualquer modo a partir disso, sem `match` por modo.

use std::fmt;

use crate::idioma::frase;

/// O que acontece quando a tecla de função é apertada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    /// Passa a ser a conta do modo e fica acesa.
    Escolhe,
    /// Escreve este texto no campo ativo. Apagar logo depois tira o texto inteiro.
    Insere(&'static str),
    /// Muda a opção da conta, como o evento em P(X > a), sem trocar a tecla
    /// escolhida. Quem decide a opção nova é [`Modo::troca`].
    Opcao,
}

/// Tecla de função de um modo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tecla {
    /// Identificador estável, usado no histórico e nos testes.
    pub id: &'static str,
    /// Texto curto na tecla.
    pub rotulo: &'static str,
    /// Nome por extenso, para dica e leitor de tela.
    pub nome: &'static str,
    pub acao: Acao,
}

/// O que cabe num campo. Decide o que o teclado aceita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoCampo {
    /// Um número com vírgula decimal e sinal.
    Numero,
    /// Texto livre: aceita operadores e letras.
    Texto,
}

/// Campo que o usuário preenche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Campo {
    pub id: String,
    pub rotulo: String,
    pub padrao: String,
    pub tipo: TipoCampo,
}

/// O que a interface entrega para o cálculo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Entrada {
    pub tecla: String,
    /// Opção da conta, nos modos que têm uma. Vazia vale a inicial.
    pub opcao: String,
    /// Pares (id do campo, texto digitado).
    pub campos: Vec<(String, String)>,
    /// Tabela, nos modos que têm uma: uma linha de texto por linha dela, com um
    /// espaço entre os valores, na ordem dos campos.
    pub lista: String,
    /// Último resultado guardado com `=`. `None` quando ainda não há um.
    pub ans: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Resultado {
    /// `texto` é o que aparece no visor; `valor` alimenta MS e Ans.
    /// `valor` é `None` quando o número exato não cabe em `f64`, como 1000!.
    Numero {
        texto: String,
        valor: Option<f64>,
    },
    Intervalo {
        de: f64,
        ate: f64,
    },
    /// Linhas da matriz, todas do mesmo tamanho.
    Matriz(Vec<Vec<f64>>),
    Texto(String),
}

/// Descrição do gráfico em coordenadas dos dados. Quem desenha é a interface.
///
/// Todo ponto é finito e nenhuma altura é negativa. `destaque` é a região do
/// evento, e vem vazio quando ela cai fora da faixa mostrada ou não tem valores.
#[derive(Debug, Clone, PartialEq)]
pub enum Grafico {
    /// Linha que liga `pontos`, de x que nunca diminui; dois pontos com o mesmo x
    /// são um degrau vertical. A faixa mostrada vai do primeiro ao último ponto.
    ///
    /// `destaque` é o trecho da mesma curva a pintar até y = 0. Começa e acaba
    /// exatamente nas bordas do evento, ou da faixa, e ali os lados descem na
    /// vertical. Densidade que cresce sem limite já vem cortada numa altura
    /// legível, a mesma nos dois.
    ///
    /// Duas caudas, como as de um teste bilateral, vêm na mesma lista: a da
    /// esquerda desce a y = 0 na borda dela, um trecho em y = 0 atravessa o meio, e
    /// a da direita sobe na vertical onde começa. Esse trecho não tem área a pintar.
    Curva {
        pontos: Vec<(f64, f64)>,
        destaque: Vec<(f64, f64)>,
    },
    /// Pares (k, altura), cada lista com k crescente. `barras` são as de fora do
    /// evento e `destaque` as de dentro: nenhuma está nas duas, e o gráfico é a
    /// união. A distância entre vizinhas é a mesma em todo o gráfico, e passa de 1
    /// quando há valores demais: aí aparece um k a cada tantos, com a altura dele.
    Barras {
        barras: Vec<(f64, f64)>,
        destaque: Vec<(f64, f64)>,
    },
    /// Colunas encostadas, da esquerda para a direita, a primeira a partir de `de`.
    /// `largura` é a de cada classe, maior que zero. `media` é uma linha vertical,
    /// sempre dentro da faixa.
    Histograma {
        de: f64,
        largura: f64,
        contagens: Vec<u32>,
        media: f64,
    },
    Dispersao {
        pontos: Vec<(f64, f64)>,
        /// (inclinação, intercepto).
        reta: Option<(f64, f64)>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passo {
    pub titulo: String,
    pub conta: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Saida {
    /// Linha pequena acima do resultado, como `P(X > 1,96), X ~ N(0; 1)`.
    pub linha: String,
    pub resultado: Resultado,
    pub passos: Vec<Passo>,
    /// Pares (nome, valor) mostrados no painel.
    pub fatos: Vec<(String, String)>,
    pub grafico: Option<Grafico>,
}

/// Erro de entrada, já escrito para o usuário ler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Erro(pub String);

impl fmt::Display for Erro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Erro {}

pub trait Modo {
    fn id(&self) -> &'static str;
    fn titulo(&self) -> &'static str;
    fn resumo(&self) -> &'static str;
    fn teclas(&self) -> &'static [Tecla];
    /// Campos dependem da tecla escolhida e da opção. Opção vazia vale a inicial.
    fn campos(&self, tecla: &str, opcao: &str) -> Vec<Campo>;
    /// Campo que recebe o foco ao escolher a tecla ou a opção.
    fn campo_inicial(&self, _tecla: &str, _opcao: &str) -> usize {
        0
    }
    /// Opção com que o modo abre.
    fn opcao_inicial(&self) -> &'static str {
        ""
    }
    /// Até duas teclas de [`Acao::Opcao`] que tomam o lugar de MS e MR no teclado.
    fn extras(&self) -> &'static [Tecla] {
        &[]
    }
    /// Opção depois de apertar uma tecla de [`Acao::Opcao`]. `None` deixa a tecla
    /// apagada.
    fn troca(&self, _tecla: &str, _opcao: &str) -> Option<&'static str> {
        None
    }
    /// Campos (id, valor) que a troca muda, para a conta nova continuar a que está
    /// na tela. `None` deixa a tecla apagada: o valor não sobrevive à troca.
    fn leva(&self, _tecla: &str, _entrada: &Entrada) -> Option<Vec<(String, String)>> {
        Some(Vec::new())
    }
    /// A tecla de [`Acao::Opcao`] está acesa com esta opção.
    fn acende(&self, _tecla: &str, _opcao: &str) -> bool {
        false
    }
    /// Tabela com que o modo abre, para ele abrir com um resultado. `None` nos
    /// modos sem tabela. Nos outros, os primeiros campos são a linha nova.
    fn exemplo(&self) -> Option<String> {
        None
    }
    /// Quantos dos campos, a partir do primeiro, são a linha nova da tabela. Os
    /// outros são da conta, como o x de uma previsão, e ficam ao incluir.
    fn colunas(&self, tecla: &str, opcao: &str) -> usize {
        self.campos(tecla, opcao).len()
    }
    /// A linha nova, pronta para ir ao fim de [`Entrada::lista`].
    ///
    /// # Errors
    /// Devolve [`Erro`] quando os campos não formam uma linha.
    fn inclui(&self, _entrada: &Entrada) -> Result<String, Erro> {
        Err(Erro(
            frase("Esta conta não tem tabela", "This function has no table").to_owned(),
        ))
    }
    /// A conta com o resultado, numa linha só, para copiar. `linha` é a de
    /// [`Saida`].
    fn conta_copiada(&self, linha: &str, resultado: &str) -> String {
        format!("{} = {resultado}", linha.trim_end_matches([' ', '=']))
    }
    /// # Errors
    /// Devolve [`Erro`] quando a entrada não permite o cálculo.
    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro>;
}

/// Modos disponíveis, na ordem do menu. Cada fase acrescenta os seus aqui.
#[must_use]
pub fn modos() -> Vec<Box<dyn Modo>> {
    vec![
        Box::new(crate::modos::probabilidade::Probabilidade),
        Box::new(crate::modos::eventos::Eventos),
        Box::new(crate::modos::variavel::Variavel),
        Box::new(crate::modos::contagem::Contagem),
        Box::new(crate::modos::expressao::Expressao),
        Box::new(crate::modos::dados::Dados),
        Box::new(crate::modos::regressao::Regressao),
        Box::new(crate::modos::inferencia::Inferencia),
    ]
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::HashSet;

    /// Todo modo abre com um resultado, e os ids não se repetem.
    #[test]
    fn modos_abrem_com_os_padroes() {
        let modos = modos();
        let titulos: Vec<_> = modos.iter().map(|m| m.titulo()).collect();
        assert_eq!(
            titulos,
            [
                "Probabilidade",
                "Eventos",
                "Variável aleatória",
                "Contagem",
                "Expressão",
                "Dados",
                "Regressão",
                "Inferência"
            ]
        );
        assert_eq!(
            modos.iter().map(|m| m.id()).collect::<HashSet<_>>().len(),
            modos.len()
        );
        for modo in &modos {
            let ids: HashSet<_> = modo.teclas().iter().map(|t| t.id).collect();
            assert_eq!(ids.len(), modo.teclas().len(), "{}", modo.id());
            for tecla in modo.teclas() {
                if tecla.acao == Acao::Opcao {
                    continue;
                }
                let campos = modo.campos(tecla.id, "");
                let entrada = Entrada {
                    tecla: tecla.id.to_owned(),
                    campos: campos.into_iter().map(|c| (c.id, c.padrao)).collect(),
                    lista: modo.exemplo().unwrap_or_default(),
                    ..Entrada::default()
                };
                let saida = modo.calcular(&entrada);
                assert!(saida.is_ok(), "{} {}: {saida:?}", modo.id(), tecla.id);
            }
        }
    }
}
