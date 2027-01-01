//! O que a calculadora sabe e o que cada comando muda. Não conhece janela.

use std::collections::{HashMap, VecDeque};

use nucleo::colagem::ler_colagem;
use nucleo::expressao::nomes_em_simbolos;
use nucleo::formato::{ler_numero, numero, para_campo};
use nucleo::idioma::{frase, ingles, marca_decimal, separador};
use nucleo::modo::{Acao, Campo, Entrada, Erro, Modo, Resultado, Saida, Tecla, TipoCampo};

pub const LIMITE_NUMERO: usize = 12;
const LIMITE_TEXTO: usize = 60;
const LIMITE_HISTORICO: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aba {
    /// Só existe quando a conta tem gráfico.
    Grafico,
    Passos,
    Historico,
    /// A tabela, no lugar do histórico nos modos que têm uma.
    Valores,
}

/// Tudo o que um botão pode pedir. Mouse e teclado passam por aqui.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comando {
    Digita(char),
    Apaga,
    Limpa,
    TrocaSinal,
    CampoAnterior,
    ProximoCampo,
    GuardaMemoria,
    UsaMemoria,
    Iguala,
    Campo(usize),
    Funcao(usize),
    /// Tecla própria do modo, no lugar de MS ou MR.
    Extra(usize),
    AlternaMenu,
    AlternaTema,
    AlternaPainel,
    EscolheModo(usize),
    MostraAba(Aba),
    Restaura(usize),
    LimpaHistorico,
    /// Tira uma linha da tabela.
    Tira(usize),
    /// Tira a linha e a devolve aos campos, para corrigir e incluir de novo.
    Edita(usize),
    LimpaTabela,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Copia {
    Resultado,
    /// Com a conta na frente: `C(5; 2) = 10`.
    Conta,
}

/// Item do histórico: o que mostrar e o que é preciso para voltar a ele.
#[derive(Debug, Clone, PartialEq)]
pub struct Guardado {
    pub linha: String,
    pub resultado: String,
    modo: usize,
    tecla: &'static str,
    opcao: &'static str,
    valores: HashMap<String, String>,
    ans: Option<f64>,
}

/// Tecla e campos de um modo, lembrados quando a pessoa sai e volta.
#[derive(Default)]
struct Lembranca {
    tecla: &'static str,
    opcao: &'static str,
    valores: HashMap<String, String>,
    tabela: String,
    /// A tabela é a de exemplo: a primeira linha incluída toma o lugar dela, como
    /// o primeiro dígito num campo.
    exemplo: bool,
}

pub struct Estado {
    modos: Vec<Box<dyn Modo>>,
    lembrancas: Vec<Lembranca>,
    atual: usize,
    campos: Vec<Campo>,
    ativo: usize,
    /// O campo acabou de receber o foco: o próximo dígito substitui o valor.
    fresco: bool,
    memoria: Option<f64>,
    ans: Option<f64>,
    /// `Ans` que a conta na tela usa. Só muda quando a pessoa edita ou repete o
    /// `=`; senão `Ans+1` mudaria sozinho no visor logo depois do `=`.
    ans_da_conta: Option<f64>,
    historico: VecDeque<Guardado>,
    /// Modo e entrada do resultado guardado: a conta só se refaz se mudarem.
    calculado: (usize, Entrada),
    resultado: Result<Saida, Erro>,
    /// O erro à vista é o da linha que não entrou na tabela, e sai na próxima
    /// ação.
    recusada: bool,
    /// A última conta certa deste modo tinha gráfico. Com erro na tela a aba
    /// continua lá, para não sumir e voltar a cada dígito.
    com_grafico: bool,
    modo_do_resultado: usize,
    /// O que foi copiado desde a última mudança.
    copiado: Option<Copia>,
    pub menu: bool,
    pub painel: bool,
    aba: Aba,
    /// `None` segue o sistema.
    pub escuro: Option<bool>,
}

impl Estado {
    /// `None` quando não há modo nenhum para mostrar.
    pub fn novo(modos: Vec<Box<dyn Modo>>) -> Option<Self> {
        let lembrancas = modos
            .iter()
            .map(|m| Lembranca {
                tecla: m
                    .teclas()
                    .iter()
                    .find(|t| t.acao == Acao::Escolhe)
                    .map_or("", |t| t.id),
                opcao: m.opcao_inicial(),
                valores: HashMap::new(),
                tabela: m.exemplo().unwrap_or_default(),
                exemplo: m.exemplo().is_some(),
            })
            .collect::<Vec<_>>();
        let (primeira, modo) = (lembrancas.first()?, modos.first()?);
        let campos = modo.campos(primeira.tecla, primeira.opcao);
        let ativo = modo.campo_inicial(primeira.tecla, primeira.opcao);
        let mut estado = Self {
            modos,
            lembrancas,
            atual: 0,
            campos,
            ativo,
            fresco: true,
            memoria: None,
            ans: None,
            ans_da_conta: None,
            historico: VecDeque::new(),
            calculado: (0, Entrada::default()),
            resultado: Err(Erro(String::new())),
            recusada: false,
            com_grafico: false,
            modo_do_resultado: 0,
            copiado: None,
            menu: false,
            painel: true,
            aba: Aba::Grafico,
            escuro: None,
        };
        estado.calculado.1 = estado.monta_entrada();
        estado.calcula();
        Some(estado)
    }

    pub fn modos(&self) -> &[Box<dyn Modo>] {
        &self.modos
    }

    pub fn atual(&self) -> usize {
        self.atual
    }

    pub fn modo(&self) -> &dyn Modo {
        self.modos[self.atual].as_ref()
    }

    pub fn campos(&self) -> &[Campo] {
        &self.campos
    }

    pub fn ativo(&self) -> usize {
        self.ativo
    }

    pub fn valor(&self, i: usize) -> &str {
        let campo = &self.campos[i];
        self.lembrancas[self.atual]
            .valores
            .get(&campo.id)
            .unwrap_or(&campo.padrao)
    }

    pub fn memoria(&self) -> Option<f64> {
        self.memoria
    }

    pub fn historico(&self) -> &VecDeque<Guardado> {
        &self.historico
    }

    pub fn resultado(&self) -> &Result<Saida, Erro> {
        &self.resultado
    }

    /// O modo tem tabela: os campos são a linha nova, e `=` inclui.
    pub fn tem_tabela(&self) -> bool {
        self.modo().exemplo().is_some()
    }

    /// Quantos campos, a partir do primeiro, são a linha nova da tabela.
    pub fn colunas(&self) -> usize {
        let Lembranca { tecla, opcao, .. } = self.lembrancas[self.atual];
        self.modo().colunas(tecla, opcao).min(self.campos.len())
    }

    /// As linhas da tabela, cada uma com um valor por campo.
    pub fn tabela(&self) -> Vec<Vec<&str>> {
        let linhas = self.lembrancas[self.atual].tabela.lines();
        linhas.map(|l| l.split(' ').collect()).collect()
    }

    /// A tabela ainda é a de exemplo.
    pub fn com_exemplo(&self) -> bool {
        self.lembrancas[self.atual].exemplo
    }

    /// Tirar a última linha da tabela.
    pub fn tira_a_ultima(&self) -> Comando {
        Comando::Tira(self.tabela().len().saturating_sub(1))
    }

    fn tipo(&self) -> Option<TipoCampo> {
        self.campos.get(self.ativo).map(|c| c.tipo)
    }

    /// A aba à vista. Sem gráfico para mostrar, é o passo a passo.
    pub fn aba(&self) -> Aba {
        match self.aba {
            Aba::Grafico if !self.com_grafico => Aba::Passos,
            Aba::Historico | Aba::Valores => self.ultima_aba(),
            aba => aba,
        }
    }

    /// Histórico ou, nos modos com tabela, os valores dela.
    pub fn ultima_aba(&self) -> Aba {
        if self.tem_tabela() {
            Aba::Valores
        } else {
            Aba::Historico
        }
    }

    pub fn com_grafico(&self) -> bool {
        self.com_grafico
    }

    /// A tecla é a conta do modo neste momento, ou a opção dela.
    pub fn acesa(&self, tecla: &Tecla) -> bool {
        let agora = &self.lembrancas[self.atual];
        match tecla.acao {
            Acao::Escolhe => tecla.id == agora.tecla,
            Acao::Opcao => self.modo().acende(tecla.id, agora.opcao),
            Acao::Insere(_) => false,
        }
    }

    fn disponivel_na_opcao(&self, tecla: &Tecla) -> bool {
        self.modo()
            .troca(tecla.id, self.lembrancas[self.atual].opcao)
            .is_some()
            && self.modo().leva(tecla.id, &self.monta_entrada()).is_some()
    }

    /// O comando faz alguma coisa agora. Se não faz, a tecla fica apagada.
    pub fn disponivel(&self, comando: Comando) -> bool {
        match comando {
            Comando::CampoAnterior | Comando::ProximoCampo => self.campos.len() > 1,
            Comando::GuardaMemoria => self.valor_do_resultado().is_some(),
            Comando::UsaMemoria => self.memoria.is_some() && self.tipo().is_some(),
            Comando::Funcao(i) => self.modo().teclas().get(i).is_some_and(|t| match t.acao {
                Acao::Escolhe => true,
                Acao::Insere(_) => self.tipo() == Some(TipoCampo::Texto),
                Acao::Opcao => self.disponivel_na_opcao(t),
            }),
            Comando::Extra(i) => self
                .modo()
                .extras()
                .get(i)
                .is_some_and(|t| self.disponivel_na_opcao(t)),
            Comando::Digita(_) | Comando::Apaga | Comando::Limpa | Comando::TrocaSinal => {
                self.tipo().is_some()
            }
            Comando::Campo(i) => i < self.campos.len(),
            Comando::EscolheModo(i) => i < self.modos.len(),
            Comando::Restaura(i) => i < self.historico.len(),
            // Com erro na tela, `=` só serve se um Ans mais novo puder resolvê-lo.
            Comando::MostraAba(Aba::Grafico) => self.com_grafico,
            Comando::Iguala => {
                self.tem_tabela() || self.resultado.is_ok() || self.ans != self.ans_da_conta
            }
            Comando::Tira(i) | Comando::Edita(i) => i < self.tabela().len(),
            Comando::LimpaTabela => !self.tabela().is_empty(),
            Comando::AlternaMenu
            | Comando::AlternaTema
            | Comando::AlternaPainel
            | Comando::MostraAba(_)
            | Comando::LimpaHistorico => true,
        }
    }

    pub fn executa(&mut self, comando: Comando) {
        if !self.disponivel(comando) {
            return;
        }
        self.copiado = None;
        self.esquece_a_recusa();
        match comando {
            Comando::Digita(c) => {
                self.digita(c);
            }
            Comando::Apaga => self.apaga(),
            Comando::Limpa => self.escreve(String::new()),
            Comando::TrocaSinal => self.troca_sinal(),
            Comando::CampoAnterior => self.anda(self.campos.len() - 1),
            Comando::ProximoCampo => self.anda(1),
            Comando::GuardaMemoria => self.memoria = self.valor_do_resultado(),
            Comando::UsaMemoria => self.usa_memoria(),
            Comando::Iguala if self.tem_tabela() => self.inclui(),
            Comando::Iguala => self.iguala(),
            Comando::Campo(i) => {
                self.ativo = i;
                self.fresco = true;
            }
            Comando::Funcao(i) => self.funcao(i),
            Comando::Extra(i) => self.troca_opcao(self.modo().extras()[i].id),
            Comando::AlternaMenu => self.menu = !self.menu,
            Comando::AlternaTema => self.escuro = Some(!self.escuro.unwrap_or(false)),
            Comando::AlternaPainel => self.painel = !self.painel,
            Comando::EscolheModo(i) => {
                self.menu = false;
                self.atual = i;
                self.aba = Aba::Grafico;
                self.recomeca();
                self.recalcula();
            }
            Comando::MostraAba(aba) => self.aba = aba,
            Comando::Restaura(i) => self.restaura(i),
            Comando::LimpaHistorico => self.historico.clear(),
            Comando::Tira(i) => {
                self.tira(i);
            }
            Comando::Edita(i) => self.edita(i),
            Comando::LimpaTabela => self.muda_tabela(String::new()),
        }
    }

    /// Texto para a área de transferência: o resultado e, no segundo pedido
    /// seguido, a conta junto. `None` quando não há resultado.
    pub fn copia(&mut self) -> Option<String> {
        let saida = self.resultado.as_ref().ok()?;
        let resultado = em_texto(&saida.resultado);
        let (copiado, texto) = if self.copiado == Some(Copia::Resultado) {
            let conta = self.modo().conta_copiada(&saida.linha, &resultado);
            (Copia::Conta, conta)
        } else {
            (Copia::Resultado, resultado)
        };
        self.copiado = Some(copiado);
        Some(para_colar(&texto))
    }

    /// Confirmação da última cópia, até a próxima mudança.
    pub fn aviso_de_copia(&self) -> Option<&'static str> {
        Some(match self.copiado? {
            Copia::Resultado => frase(
                "Resultado copiado. F8 de novo copia com a conta",
                "Result copied. F8 again copies it with the expression",
            ),
            Copia::Conta => frase("Conta e resultado copiados", "Expression and result copied"),
        })
    }

    fn valor_do_resultado(&self) -> Option<f64> {
        match &self.resultado {
            Ok(Saida {
                resultado: Resultado::Numero { valor, .. },
                ..
            }) => *valor,
            _ => None,
        }
    }

    /// Escreve um caractere do teclado, físico ou da tela. Devolve se ele serve
    /// no campo ativo.
    pub fn digita(&mut self, c: char) -> bool {
        self.copiado = None;
        self.esquece_a_recusa();
        match self.tipo() {
            None => false,
            Some(TipoCampo::Numero) => self.digita_numero(c),
            Some(TipoCampo::Texto) => {
                let c = match c {
                    '-' => '−',
                    '*' => '×',
                    '/' => '÷',
                    // Em inglês o ponto é a marca decimal e a vírgula separa.
                    '.' if !ingles() => ',',
                    ';' if ingles() => ',',
                    c => c,
                };
                let serve = c.is_ascii_digit()
                    || c.is_alphabetic()
                    || c == marca_decimal()
                    || "+−×÷^!();,√".contains(c);
                if serve {
                    self.insere(c.encode_utf8(&mut [0; 4]));
                }
                serve
            }
        }
    }

    fn digita_numero(&mut self, c: char) -> bool {
        let base = if self.fresco {
            ""
        } else {
            self.valor(self.ativo)
        };
        let marca = marca_decimal();
        let novo = match c {
            '0'..='9' => match base {
                "0" => c.to_string(),
                "−0" => format!("−{c}"),
                _ => format!("{base}{c}"),
            },
            // Em inglês a vírgula seria a dos milhares: 1,000 não pode virar 1.
            ',' if ingles() => return false,
            ',' | '.' => match base {
                "" | "−" => format!("{base}0{marca}"),
                _ if base.contains(marca) => base.to_owned(),
                _ => format!("{base}{marca}"),
            },
            // No meio do número o sinal não quer dizer nada: fica como está.
            '-' | '−' if base.is_empty() => "−".to_owned(),
            '-' | '−' => base.to_owned(),
            _ => return false,
        };
        if novo.chars().count() <= LIMITE_NUMERO {
            self.escreve(novo);
        }
        true
    }

    /// Acrescenta ao campo de texto. Um operador logo ao entrar continua a conta;
    /// o resto substitui o que estava lá.
    fn insere(&mut self, texto: &str) {
        let continua = texto.starts_with(['+', '−', '×', '÷', '^', '!', ';', ')'])
            || (ingles() && texto.starts_with(','));
        let base = if self.fresco && !continua {
            ""
        } else {
            self.valor(self.ativo)
        };
        // `sqrt` vira `√` assim que a palavra se completa.
        let novo = nomes_em_simbolos(&format!("{base}{texto}"));
        if novo.chars().count() <= LIMITE_TEXTO {
            self.escreve(novo);
        }
    }

    fn apaga(&mut self) {
        let mut novo = self.valor(self.ativo).to_owned();
        let inteiro = (self.tipo() == Some(TipoCampo::Texto))
            .then(|| {
                self.modo()
                    .teclas()
                    .iter()
                    .filter_map(|t| match t.acao {
                        Acao::Insere(texto) if novo.ends_with(texto) => Some(texto.len()),
                        _ => None,
                    })
                    .max()
            })
            .flatten();
        match inteiro {
            Some(n) if n > 0 => novo.truncate(novo.len() - n),
            _ => {
                novo.pop();
            }
        }
        self.escreve(novo);
    }

    fn troca_sinal(&mut self) {
        if self.tipo() == Some(TipoCampo::Texto) {
            return self.insere("−");
        }
        let valor = self.valor(self.ativo);
        let novo = match valor.strip_prefix(['−', '-']) {
            Some(resto) => resto.to_owned(),
            None => format!("−{valor}"),
        };
        self.escreve(novo);
    }

    fn escreve(&mut self, novo: String) {
        let id = self.campos[self.ativo].id.clone();
        self.lembrancas[self.atual].valores.insert(id, novo);
        self.fresco = false;
        self.recalcula();
    }

    fn anda(&mut self, passo: usize) {
        self.ativo = (self.ativo + passo) % self.campos.len();
        self.fresco = true;
    }

    fn usa_memoria(&mut self) {
        let (Some(valor), Some(tipo)) = (self.memoria, self.tipo()) else {
            return;
        };
        let texto = para_campo(valor, tipo);
        match tipo {
            TipoCampo::Numero => {
                self.escreve(texto);
                self.fresco = true;
            }
            TipoCampo::Texto => self.insere(&texto),
        }
    }

    fn funcao(&mut self, i: usize) {
        match self.modo().teclas()[i] {
            Tecla {
                acao: Acao::Insere(texto),
                ..
            } => self.insere(texto),
            Tecla {
                acao: Acao::Opcao,
                id,
                ..
            } => self.troca_opcao(id),
            Tecla { id, .. } => {
                self.lembrancas[self.atual].tecla = id;
                self.sai_do_historico();
                self.recomeca();
                self.recalcula();
            }
        }
    }

    fn troca_opcao(&mut self, tecla: &str) {
        let agora = &self.lembrancas[self.atual];
        let Some(nova) = self.modo().troca(tecla, agora.opcao) else {
            return;
        };
        let Some(levados) = self.modo().leva(tecla, &self.monta_entrada()) else {
            return;
        };
        self.lembrancas[self.atual].valores.extend(levados);
        self.lembrancas[self.atual].opcao = nova;
        self.sai_do_historico();
        self.recomeca();
        self.recalcula();
    }

    /// Mudar a conta com o histórico à vista mostra a conta nova; as outras abas
    /// ficam onde estão.
    fn sai_do_historico(&mut self) {
        if self.aba == Aba::Historico {
            self.aba = Aba::Grafico;
        }
    }

    fn iguala(&mut self) {
        // Apertar `=` de novo repete a conta com o Ans que ela mesma produziu.
        self.ans_da_conta = self.ans;
        self.recalcula_se_mudou();
        let Ok(saida) = &self.resultado else { return };
        let lembranca = &self.lembrancas[self.atual];
        let novo = Guardado {
            linha: saida.linha.clone(),
            resultado: em_texto(&saida.resultado),
            modo: self.atual,
            tecla: lembranca.tecla,
            opcao: lembranca.opcao,
            // Só os campos desta conta: restaurar não mexe nos das outras teclas.
            valores: (0..self.campos.len())
                .map(|i| (self.campos[i].id.clone(), self.valor(i).to_owned()))
                .collect(),
            ans: self.ans_da_conta,
        };
        self.historico
            .retain(|h| h.linha != novo.linha || h.resultado != novo.resultado);
        self.historico.push_front(novo);
        self.historico.truncate(LIMITE_HISTORICO);
        // Sem valor, como em 1000!, Ans fica vazio: manter o anterior faria a
        // próxima conta usar um número que não é o do visor.
        self.ans = self.valor_do_resultado();
        self.fresco = true;
        self.aba = Aba::Historico;
    }

    /// Põe a linha dos campos no fim da tabela. Com um campo ainda vazio, vai até
    /// ele: Enter depois de x leva a P(x).
    fn inclui(&mut self) {
        let vazio = |i: &usize| self.valor(*i).is_empty();
        let n = self.colunas();
        let primeiro = (0..n).find(vazio);
        if let Some(i) = primeiro
            && !(0..n).all(|i| vazio(&i))
        {
            self.ativo = i;
            self.fresco = true;
            return;
        }
        let mut entrada = self.monta_entrada();
        if self.com_exemplo() {
            entrada.lista.clear();
        }
        self.poe_na_tabela(entrada);
    }

    /// Põe a linha dos campos no fim da lista de `entrada`, que vira a tabela.
    /// Devolve se ela entrou; recusada, continua nos campos.
    fn poe_na_tabela(&mut self, entrada: Entrada) -> bool {
        match self.modo().inclui(&entrada) {
            Ok(linha) => {
                let mut tabela = entrada.lista;
                if !tabela.is_empty() {
                    tabela.push('\n');
                }
                tabela.push_str(&linha);
                for campo in &self.campos[..self.colunas()] {
                    self.lembrancas[self.atual].valores.remove(&campo.id);
                }
                self.ativo = 0;
                self.fresco = true;
                self.muda_tabela(tabela);
                true
            }
            Err(e) => {
                self.resultado = Err(e);
                self.recusada = true;
                false
            }
        }
    }

    /// Texto colado. Nos modos com tabela, uma lista entra inteira ou não entra;
    /// um número só vai para o campo ativo, como em qualquer campo de número.
    pub fn cola(&mut self, texto: &str) {
        self.copiado = None;
        self.esquece_a_recusa();
        match self.tipo() {
            None => {}
            Some(TipoCampo::Texto) => {
                for c in texto.chars() {
                    self.digita(c);
                }
            }
            Some(TipoCampo::Numero) => {
                if let Err(e) = self.cola_numeros(texto) {
                    self.resultado = Err(e);
                    self.recusada = true;
                }
            }
        }
    }

    fn cola_numeros(&mut self, texto: &str) -> Result<(), Erro> {
        let valores = ler_colagem(texto, 1)?;
        if let [valor] = &valores[..] {
            // Inteiro, e não dígito a dígito: o limite do campo cortaria o fim, e o
            // número seria outro.
            self.escreve(para_campo(valor[0], TipoCampo::Numero));
            self.fresco = true;
            return Ok(());
        }
        if !self.tem_tabela() {
            return Err(Erro(
                frase(
                    "Este campo pede um número só: cole um de cada vez",
                    "This field takes a single number: paste one at a time",
                )
                .to_owned(),
            ));
        }
        let colunas = self.colunas();
        let mut entrada = self.monta_entrada();
        if self.com_exemplo() {
            entrada.lista.clear();
        }
        for linha in ler_colagem(texto, colunas)? {
            for (campo, valor) in entrada.campos.iter_mut().zip(&linha) {
                campo.1 = para_campo(*valor, TipoCampo::Numero);
            }
            let nova = self.modo().inclui(&entrada)?;
            if !entrada.lista.is_empty() {
                entrada.lista.push('\n');
            }
            entrada.lista.push_str(&nova);
        }
        self.muda_tabela(entrada.lista);
        Ok(())
    }

    fn muda_tabela(&mut self, tabela: String) {
        let lembranca = &mut self.lembrancas[self.atual];
        lembranca.tabela = tabela;
        lembranca.exemplo = false;
        self.aba = Aba::Valores;
        self.recalcula();
    }

    /// Devolve a linha tirada.
    fn tira(&mut self, i: usize) -> String {
        let tabela = self.lembrancas[self.atual].tabela.clone();
        let mut linhas: Vec<&str> = tabela.lines().collect();
        let tirada = linhas.remove(i).to_owned();
        self.muda_tabela(linhas.join("\n"));
        tirada
    }

    fn edita(&mut self, i: usize) {
        // A linha que está nos campos, nova ou em correção, só existe ali: sem
        // guardá-la antes, a escolhida a apagaria. Entra no fim, e por isso `i`
        // continua valendo; pelo mesmo motivo o exemplo não sai aqui.
        let pendente = (0..self.colunas()).any(|c| !self.valor(c).is_empty());
        if pendente && !self.poe_na_tabela(self.monta_entrada()) {
            return;
        }
        let linha = self.tira(i);
        for (campo, valor) in self.campos.iter().zip(linha.split(' ')) {
            let valores = &mut self.lembrancas[self.atual].valores;
            valores.insert(campo.id.clone(), valor.to_owned());
        }
        self.ativo = 0;
        self.fresco = true;
        self.recalcula();
    }

    /// Volta ao resultado da tabela depois de uma linha recusada.
    fn esquece_a_recusa(&mut self) {
        if std::mem::take(&mut self.recusada) {
            self.calcula();
        }
    }

    fn restaura(&mut self, i: usize) {
        let h = self.historico[i].clone();
        self.menu = false;
        self.atual = h.modo;
        let lembranca = &mut self.lembrancas[h.modo];
        lembranca.tecla = h.tecla;
        lembranca.opcao = h.opcao;
        lembranca.valores.extend(h.valores);
        self.aba = Aba::Grafico;
        self.recomeca();
        self.ans_da_conta = h.ans;
        self.recalcula_se_mudou();
        // Volta também o Ans de que a conta depende: senão `=` ou um dígito a
        // mais refaria a conta com outro número. As outras contas não mexem nele.
        let sem_ans = Entrada {
            ans: None,
            ..self.calculado.1.clone()
        };
        if h.ans.is_some() && self.modo().calcular(&sem_ans) != self.resultado {
            self.ans = h.ans;
        }
    }

    /// Relê os campos e volta ao inicial.
    fn recomeca(&mut self) {
        let Lembranca { tecla, opcao, .. } = self.lembrancas[self.atual];
        self.campos = self.modo().campos(tecla, opcao);
        self.ativo = self.modo().campo_inicial(tecla, opcao);
        self.fresco = true;
    }

    fn recalcula(&mut self) {
        self.ans_da_conta = self.ans;
        self.recalcula_se_mudou();
    }

    fn recalcula_se_mudou(&mut self) {
        let pedido = (self.atual, self.monta_entrada());
        if pedido != self.calculado {
            self.calculado = pedido;
            self.calcula();
        }
    }

    fn calcula(&mut self) {
        let mudou_de_modo = self.modo_do_resultado != self.atual;
        self.modo_do_resultado = self.atual;
        self.resultado = self.modo().calcular(&self.calculado.1);
        match &self.resultado {
            Ok(saida) => self.com_grafico = saida.grafico.is_some(),
            Err(_) if mudou_de_modo => self.com_grafico = false,
            Err(_) => {}
        }
    }

    fn monta_entrada(&self) -> Entrada {
        Entrada {
            tecla: self.lembrancas[self.atual].tecla.to_owned(),
            opcao: self.lembrancas[self.atual].opcao.to_owned(),
            campos: (0..self.campos.len())
                .map(|i| (self.campos[i].id.clone(), self.valor(i).to_owned()))
                .collect(),
            lista: self.lembrancas[self.atual].tabela.clone(),
            ans: self.ans_da_conta,
        }
    }
}

pub const ALGARISMOS_INTERVALO: usize = 7;
pub const ALGARISMOS_MATRIZ: usize = 4;
/// Os que distinguem qualquer `f64`.
const ALGARISMOS_F64: usize = 17;

/// Com o sinal de menos do teclado, que planilhas e programas entendem.
pub fn para_colar(texto: &str) -> String {
    texto.replace('−', "-")
}

/// O número da tabela com os algarismos que `cabe` aceita. Cortar o fim esconderia
/// o expoente, e 1,23e−7 pareceria 1,23. Sem lugar nem para um algarismo, `…`.
pub fn valor_que_cabe(texto: &str, cabe: impl Fn(&str) -> bool) -> String {
    if cabe(texto) {
        return texto.to_owned();
    }
    let menores = ler_numero("", texto).ok().and_then(|valor| {
        (1..=ALGARISMOS_F64)
            .rev()
            .map(|n| numero(valor, n))
            .find(|t| cabe(t))
    });
    menores.unwrap_or_else(|| "…".to_owned())
}

/// Limites longe de zero e perto um do outro levam mais algarismos: com 7, os de
/// 1000000,1 a 1000000,3 pareceriam iguais.
fn algarismos_do_intervalo(de: f64, ate: f64) -> usize {
    /// Algarismos que sobram para a largura do intervalo.
    const DA_LARGURA: f64 = 4.0;
    /// Todo decimal com até 15 volta igual de um `f64`; além disso é ruído.
    const MAIS: usize = 15;
    let perdidos = (de.abs().max(ate.abs()) / (ate - de)).log10().ceil();
    // A conversão satura, e leva a 0 o que não é número (limites iguais a zero).
    ((perdidos + DA_LARGURA) as usize).clamp(ALGARISMOS_INTERVALO, MAIS)
}

/// Resultado numa linha só.
pub fn em_texto(resultado: &Resultado) -> String {
    match resultado {
        Resultado::Numero { texto, .. } | Resultado::Texto(texto) => texto.clone(),
        Resultado::Intervalo { de, ate } => {
            let algarismos = algarismos_do_intervalo(*de, *ate);
            format!(
                "[{}{} {}]",
                numero(*de, algarismos),
                separador(),
                numero(*ate, algarismos)
            )
        }
        Resultado::Matriz(linhas) => {
            let linhas: Vec<String> = linhas
                .iter()
                .map(|l| {
                    let celulas: Vec<String> =
                        l.iter().map(|v| numero(*v, ALGARISMOS_MATRIZ)).collect();
                    celulas.join(" ")
                })
                .collect();
            format!("[{}]", linhas.join("; "))
        }
    }
}
