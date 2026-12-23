// Exercício 14: Inteiros e decimais não se misturam
//
// O Rust faz contas com +, -, * e /, mas só entre números do mesmo tipo. Ele
// não converte um inteiro em decimal por conta própria.

fn main() {
    let total = 3.0 * 2.5;
    teste::igual!(total, 7.5);
}
