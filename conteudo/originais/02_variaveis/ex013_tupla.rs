// Exercício 13: Vários valores em um
//
// Uma tupla junta valores, que podem ser de tipos diferentes. Cada um é lido
// pela posição, a partir do zero: o primeiro é tupla.0, o segundo é tupla.1.
//
// Saída esperada:
//   Caneta custa 3 reais

fn main() {
    let produto = ("Caneta", 3);
    println!("{} custa {} reais", produto.1, produto.2);
}
