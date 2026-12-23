// Exercício 29: Pulando uma volta
//
// Dentro de um laço, break sai dele de vez, e continue só pula para a próxima
// volta.
//
// Some os números de 1 a 10, menos os múltiplos de 3.

fn main() {
    let mut soma = 0;
    for numero in 1..=10 {
        if numero % 3 == 0 {
            continue;
        }
        soma += numero;
    }
    teste::igual!(soma, 37);
}
