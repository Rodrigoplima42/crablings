// Exercício 16: O que sobra da divisão
//
// O % dá o resto de uma divisão de inteiros. É útil para saber se um número é
// par, por exemplo: o resto da divisão dele por 2 é zero.
//
// São 17 balas para 5 crianças.

fn main() {
    let para_cada = 17 / 5;
    let sobram = 17 % 5;
    teste::igual!(para_cada, 3);
    teste::igual!(sobram, 2);
}
