// Exercício 81: Passando o erro adiante
//
// O ? depois de um Result abre o Ok ou, se for um Err, sai da função na hora
// devolvendo o erro. Por isso, a função também precisa devolver um Result.
//
// O tipo do erro de converter um texto em inteiro é ParseIntError.

use std::num::ParseIntError;

fn somar(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let a: i32 = a.parse()?;
    let b: i32 = b.parse()?;
    Ok(a + b)
}

fn main() {
    teste::igual!(somar("2", "3"), Ok(5));
    teste::igual!(somar("2", "três").is_err(), true);
}
