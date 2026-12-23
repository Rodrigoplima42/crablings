// Exercício 33: Recebendo valores
//
// Os valores que uma função recebe ficam entre os parênteses. O tipo de cada
// um é obrigatório: em uma função, o Rust nunca adivinha.
//
// O tipo &str é o de um texto entre aspas.
//
// Saída esperada:
//   Olá, Bia!

fn main() {
    saudar("Bia");
}

fn saudar(nome: &str) {
    println!("Olá, {nome}!");
}
