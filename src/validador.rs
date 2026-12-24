//! Para quem mexe no conteúdo: confere se todo original falha, toda solução passa e há dicas e teoria.

use crate::curso::Exercicio;
use crate::executor::{Executor, Resultado, Situacao};
use crate::explicador::explicar;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::thread;

const MINIMO_DICAS: usize = 2;

pub fn validar(exercicios: &[&Exercicio], executor: &Executor) -> bool {
    let proximo = AtomicUsize::new(0);
    let (envio, chegada) = channel();
    thread::scope(|escopo| {
        for _ in 0..thread::available_parallelism().map_or(1, usize::from) {
            let (envio, proximo) = (envio.clone(), &proximo);
            escopo.spawn(move || {
                while let Some(exercicio) = exercicios.get(proximo.fetch_add(1, Ordering::Relaxed)) {
                    for problema in conferir(exercicio, executor) {
                        let _ = envio.send(format!("✗ {}: {problema}", exercicio.nome));
                    }
                }
            });
        }
    });
    drop(envio);

    let mut problemas: Vec<String> = chegada.iter().collect();
    problemas.sort();
    for problema in &problemas {
        println!("{problema}");
    }
    println!("{} exercícios conferidos, {} problema(s).", exercicios.len(), problemas.len());
    problemas.is_empty()
}

fn conferir(exercicio: &Exercicio, executor: &Executor) -> Vec<String> {
    let mut problemas = Vec::new();
    match executor.avaliar(exercicio, &exercicio.original()) {
        Err(erro) => problemas.push(erro.to_string()),
        Ok(r) => {
            if r.situacao == Situacao::Passou {
                problemas.push("o original já passa sem o aluno fazer nada".to_string());
            }
            if !r.erros.is_empty() && explicar(&r).is_none() {
                problemas.push(format!("falta explicar: {}", resumir(&r)));
            }
            if r.situacao == Situacao::NaoCompila && r.erros[0].linha == 0 {
                problemas.push(format!("o erro não aponta uma linha: {}", resumir(&r)));
            }
        }
    }
    match executor.avaliar(exercicio, &exercicio.solucao()) {
        Err(erro) => problemas.push(erro.to_string()),
        Ok(r) if r.situacao != Situacao::Passou => problemas.push(format!("a solução não passa: {}", resumir(&r))),
        Ok(_) => {}
    }
    if exercicio.dicas().len() < MINIMO_DICAS {
        problemas.push(format!("tem menos de {MINIMO_DICAS} dicas"));
    }
    if exercicio.teoria().is_empty() {
        problemas.push("falta a teoria".to_string());
    }
    problemas
}

/// Em uma linha só, o motivo de o exercício não ter passado.
fn resumir(r: &Resultado) -> String {
    match r.erros.first() {
        Some(erro) => format!("linha {}: {} {}", erro.linha, erro.codigo, erro.mensagem),
        None if r.situacao == Situacao::NaoTermina => "não termina".to_string(),
        None => format!("saída: {}", r.saida.replace('\n', " ")),
    }
}
