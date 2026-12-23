// Exercício 82: Um erro seu
//
// Quando uma função pode falhar de vários jeitos, um enum diz qual foi. O ?
// converte sozinho um erro em outro, desde que você ensine como, com um From:
//
//   impl From<ErroDeLa> for MeuErro

use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
enum Erro {
    NaoENumero,
    Negativo,
}

impl From<ParseIntError> for Erro {
    fn from(_: ParseIntError) -> Self {
        Erro::NaoENumero
    }
}

fn ler_preco(texto: &str) -> Result<i32, Erro> {
    let preco = texto.parse::<i32>()?;
    if preco < 0 {
        return Err(Erro::Negativo);
    }
    Ok(preco)
}

fn main() {
    teste::igual!(ler_preco("15"), Ok(15));
    teste::igual!(ler_preco("-1"), Err(Erro::Negativo));
    teste::igual!(ler_preco("caro"), Err(Erro::NaoENumero));
}
