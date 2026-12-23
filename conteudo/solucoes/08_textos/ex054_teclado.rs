// Exercício 54: Lendo do teclado
//
// O read_line lê uma linha e a acrescenta ao texto que você emprestou. O Enter
// vem junto, no fim, então quase sempre se usa trim depois.
//
// O expect é um unwrap com uma mensagem sua. Aqui, a entrada já vem pronta:
// você não precisa digitar nada.
//
// Entrada do programa:
//   Rita
//
// Saída esperada:
//   Oi, Rita!

use std::io;

fn main() {
    let mut nome = String::new();
    io::stdin().read_line(&mut nome).expect("não consegui ler");
    println!("Oi, {}!", nome.trim());
}
