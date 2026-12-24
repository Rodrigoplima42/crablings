//! O crablings mostra um exercício de Rust por vez e o reavalia sempre que o arquivo é salvo.

mod curso;
mod executor;
mod explicador;
mod interativo;
mod realce;
mod tela;
mod terminal;
mod validador;

use curso::{Curso, Exercicio};
use executor::{Executor, Situacao};
use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;

const AJUDA: &str = "\
Uso: ./crablings [comando]

  (sem comando)       modo interativo: reavalia a cada vez que você salva o arquivo
  rodar [n]           avalia um exercício uma vez
  dica [n] [quantas]  mostra a primeira dica, ou as primeiras \"quantas\"
  teoria [n]          explica a teoria por trás do exercício
  lista               mostra todos os exercícios e o que já foi feito
  recomecar <n>       devolve o exercício ao estado original
  validar [n...]      confere o conteúdo do curso, todo ou só estes (para quem edita os exercícios)
  ajuda               mostra este texto

Sem o número, rodar, dica e teoria usam o primeiro exercício pendente.";

type Resposta<T> = Result<T, Box<dyn Error>>;

fn main() -> ExitCode {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    match executar(&argumentos) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(erro) => {
            eprintln!("{erro}");
            ExitCode::FAILURE
        }
    }
}

/// Devolve se deu certo: em rodar, se o exercício passou; em validar, se não há problemas.
fn executar(argumentos: &[String]) -> Resposta<bool> {
    let comando = argumentos.first().map_or("", String::as_str);
    let resto = argumentos.get(1..).unwrap_or_default();
    if ["ajuda", "-h", "--help"].contains(&comando) {
        println!("{AJUDA}");
        return Ok(true);
    }

    let raiz = PathBuf::from(std::env::var("CRABLINGS_RAIZ").map_err(|_| "Rode pelo script ./crablings")?);
    let temporario = PathBuf::from(std::env::var("CRABLINGS_TEMPORARIO")?);
    let mut curso = Curso::abrir(&raiz)?;
    curso.preparar_exercicios()?;
    let executor = Executor::novo(&raiz, &temporario);

    match comando {
        "" => {
            // Com tudo feito, abre no último: é pelo menu que se revê um exercício ou se reseta tudo.
            let inicial = curso.primeiro_pendente().unwrap_or(curso.exercicios.len() - 1);
            interativo::rodar(&mut curso, &executor, inicial)?;
        }
        "rodar" | "dica" | "teoria" => {
            let pedido = match resto.first() {
                Some(numero) => Some(escolher(&curso, numero)?),
                None => curso.primeiro_pendente(),
            };
            let Some(indice) = pedido else {
                tela::fim();
                return Ok(true);
            };
            let exercicio = curso.exercicios[indice].clone();
            if comando == "teoria" {
                tela::cabecalho(&curso, &exercicio);
                tela::teoria(&exercicio);
                return Ok(true);
            }
            let resultado = executor.avaliar(&exercicio, &exercicio.arquivo())?;
            if comando == "dica" {
                let quantas = match resto.get(1) {
                    Some(texto) => texto.parse().map_err(|_| format!("\"{texto}\" não é uma quantidade de dicas."))?,
                    None => 1,
                };
                tela::cabecalho(&curso, &exercicio);
                tela::dicas(&exercicio, &resultado, quantas);
                return Ok(true);
            }
            let passou = resultado.situacao == Situacao::Passou;
            if passou {
                curso.marcar_feito(&exercicio)?;
            }
            tela::cabecalho(&curso, &exercicio);
            tela::resultado(&resultado);
            if passou {
                tela::solucao(&exercicio);
            }
            return Ok(passou);
        }
        "lista" => tela::lista(&curso),
        "recomecar" => {
            let numero = resto.first().ok_or("Diga qual exercício: ./crablings recomecar 12")?;
            let exercicio = curso.exercicios[escolher(&curso, numero)?].clone();
            curso.recomecar(&exercicio)?;
            println!("Pronto: {} voltou ao original.", tela::caminho(&exercicio.arquivo()));
        }
        "validar" => {
            let mut escolhidos: Vec<&Exercicio> = Vec::new();
            for numero in resto {
                escolhidos.push(&curso.exercicios[escolher(&curso, numero)?]);
            }
            if resto.is_empty() {
                escolhidos.extend(&curso.exercicios);
            }
            return Ok(validador::validar(&escolhidos, &executor));
        }
        _ => return Err(format!("Não conheço o comando \"{comando}\".\n\n{AJUDA}").into()),
    }
    Ok(true)
}

fn escolher(curso: &Curso, pedido: &str) -> Resposta<usize> {
    let indice = pedido.parse().ok().and_then(|numero| curso.por_numero(numero));
    Ok(indice.ok_or(format!("Não existe o exercício \"{pedido}\"."))?)
}
