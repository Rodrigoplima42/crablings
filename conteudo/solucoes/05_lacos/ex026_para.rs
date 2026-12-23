// Exercício 26: Para cada
//
// O for repete um bloco para cada valor de uma sequência. O intervalo 1..5 vai
// de 1 a 4: o fim fica de fora. Já 1..=5 inclui o 5.
//
// Saída esperada:
//   1
//   2
//   3

fn main() {
    for numero in 1..=3 {
        println!("{numero}");
    }
}
