// Exercício 60: De uma chave a um valor
//
// Um HashMap guarda pares de chave e valor. Ele faz parte do Rust, mas precisa
// ser trazido com use, no começo do arquivo.
//
// O insert acrescenta um par, e mapa["chave"] lê o valor.

use std::collections::HashMap;

fn main() {
    let mut precos = HashMap::new();
    precos.insert("café", 5);
    precos.insert("bolo", 8);
    teste::igual!(precos["bolo"], 8);
}
