//! Tudo o que é impresso na tela.

use crate::curso::{Curso, Exercicio};
use crate::executor::{Erro, Resultado, Situacao};
use crate::explicador::explicar;
use crate::realce::colorir;
use crate::terminal::{amarelo, apagado, ciano, negrito, verde, vermelho};
use std::path::Path;

const MAX_ERROS: usize = 3;
const MAX_LINHAS_SEM_FIM: usize = 8;
const LARGURA_BARRA: usize = 30;

pub fn cabecalho(curso: &Curso, exercicio: &Exercicio) {
    let (feitos, total) = (curso.total_feitos(), curso.exercicios.len());
    let cheio = feitos * LARGURA_BARRA / total;
    let barra = verde("█".repeat(cheio)) + &apagado("░".repeat(LARGURA_BARRA - cheio));
    println!("{}  {barra}  {feitos}/{total}\n", negrito("CRABLINGS"));
    println!("{}", negrito(format!("Exercício {}: {}", exercicio.numero, exercicio.titulo)));
    println!("{}\n", ciano(caminho(&exercicio.arquivo())));
}

pub fn resultado(r: &Resultado) {
    let linhas = if r.situacao == Situacao::NaoTermina { MAX_LINHAS_SEM_FIM } else { usize::MAX };
    saida(&r.saida, linhas);

    let ruim = |texto: &str| println!("{}", vermelho(negrito(format!("✗ {texto}"))));
    match r.situacao {
        Situacao::Passou => println!("{}", verde(negrito("✓ Passou!"))),
        Situacao::NaoCompila => {
            ruim("Ainda não compila");
            erros(&r.erros);
        }
        Situacao::Falhou => ruim("Compila, mas ainda não está certo"),
        Situacao::Caiu => {
            ruim("Compila, mas um erro derrubou o programa");
            erros(&r.erros);
        }
        Situacao::SaidaDiferente => {
            ruim("Compila, mas a saída não é a esperada");
            primeira_diferenca(&r.esperada, &r.saida);
        }
        Situacao::NaoTermina => ruim("O programa não termina"),
    }
}

fn erros(erros: &[Erro]) {
    println!();
    for erro in erros.iter().take(MAX_ERROS) {
        let codigo = if erro.codigo.is_empty() { String::new() } else { apagado(format!(" ({})", erro.codigo)) };
        if erro.linha == 0 {
            println!("{}{codigo}\n", erro.mensagem);
            continue;
        }
        println!("{}{}{codigo}", vermelho(format!("linha {}: ", erro.linha)), erro.mensagem);
        let margem = format!("{:5} | ", erro.linha);
        println!("{}{}", apagado(&margem), erro.trecho.replace('\t', " "));
        if erro.coluna > 0 {
            println!("{}{}", " ".repeat(margem.len() + erro.coluna - 1), vermelho("^"));
        }
        println!();
    }
    if erros.len() > MAX_ERROS {
        println!(
            "{}",
            apagado(format!(
                "... e mais {} erro(s). Comece pelo primeiro: os outros costumam ser consequência.",
                erros.len() - MAX_ERROS
            ))
        );
    }
}

fn saida(texto: &str, maximo: usize) {
    if texto.trim().is_empty() {
        return;
    }
    println!("{}", apagado("Saída do programa:"));
    for linha in texto.lines().take(maximo) {
        let recuada = format!("  {linha}");
        match linha.chars().next() {
            Some('✓') => println!("{}", verde(recuada)),
            Some('✗') => println!("{}", vermelho(recuada)),
            _ => println!("{recuada}"),
        }
    }
    println!();
}

fn primeira_diferenca(esperada: &str, obtida: &str) {
    let (mut a, mut b) = (esperada.lines(), obtida.lines());
    for numero in 1.. {
        let (x, y) = (a.next(), b.next());
        if x != y {
            let mostrar = |linha: Option<&str>| linha.map_or("(nada)".to_string(), |l| format!("\"{l}\""));
            println!("  A primeira diferença está na linha {numero} da saída:");
            println!("    esperado: {}\n    obtido:   {}", mostrar(x), mostrar(y));
            return;
        }
        if x.is_none() {
            return;
        }
    }
}

/// O botão de dica: explica o erro atual e mostra as primeiras dicas do exercício.
pub fn dicas(exercicio: &Exercicio, r: &Resultado, quantas: usize) {
    println!();
    if let Some(explicacao) = explicar(r) {
        println!("{}", amarelo(negrito("O que esse erro quer dizer")));
        recuado(explicacao);
        if let Some(erro) = r.erros.first().filter(|erro| !erro.codigo.is_empty()) {
            println!(
                "{}",
                apagado(format!("  Para a explicação oficial, em inglês: rustc --explain {}\n", erro.codigo))
            );
        }
    }
    let dicas = exercicio.dicas();
    for (i, dica) in dicas.iter().enumerate().take(quantas) {
        println!("{}", amarelo(negrito(format!("Dica {} de {}", i + 1, dicas.len()))));
        recuado(dica);
    }
}

/// O botão de teoria: o que está por trás do exercício, sem entregar a resposta.
pub fn teoria(exercicio: &Exercicio) {
    let texto = exercicio.teoria();
    let mut linhas = texto.lines();
    let Some(titulo) = linhas.next() else { return };
    println!("{}", amarelo(negrito(format!("Teoria: {titulo}"))));
    for linha in linhas {
        match linha {
            "" => println!(),
            codigo if codigo.starts_with("    ") => println!("  {}", colorir(codigo)),
            _ => println!("  {linha}"),
        }
    }
}

fn recuado(texto: &str) {
    for linha in texto.lines() {
        println!("  {linha}");
    }
    println!();
}

pub fn solucao(exercicio: &Exercicio) {
    println!("{}", apagado(format!("Compare com uma solução possível: {}", caminho(&exercicio.solucao()))));
}

/// Uma linha por tópico, para caber na tela.
pub fn mapa(curso: &Curso, atual: &Exercicio) {
    println!("{}\n", negrito(format!("Progresso: {}/{}", curso.total_feitos(), curso.exercicios.len())));
    for topico in curso.por_topico() {
        let marcas: String = topico.iter().map(|e| if e == atual { amarelo("▶") } else { marca(curso, e) }).collect();
        let (primeiro, ultimo) = (&topico[0], &topico[topico.len() - 1]);
        println!("  {:<20} {:3} a {:<3}  {marcas}", primeiro.topico, primeiro.numero, ultimo.numero);
    }
    println!();
}

pub fn lista(curso: &Curso) {
    for topico in curso.por_topico() {
        println!("{}", negrito(&topico[0].topico));
        for e in topico {
            println!("  {} {:3}  {}", marca(curso, e), e.numero, e.titulo);
        }
    }
    println!("\nFeitos: {}/{}", curso.total_feitos(), curso.exercicios.len());
}

fn marca(curso: &Curso, exercicio: &Exercicio) -> String {
    if curso.feito(exercicio) { verde("✓") } else { apagado("·") }
}

pub fn fim() {
    println!("{}", verde(negrito("Você terminou todos os exercícios. Parabéns!")));
}

/// Relativo à pasta atual, se estiver dentro dela.
pub fn caminho(arquivo: &Path) -> String {
    let atual = std::env::current_dir().unwrap_or_default();
    arquivo.strip_prefix(atual).unwrap_or(arquivo).display().to_string()
}
