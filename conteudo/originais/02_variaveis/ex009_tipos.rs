// Exercício 9: Cada valor tem um tipo
//
// Você pode escrever o tipo de uma variável depois de dois pontos. Os mais
// comuns são:
//
//   i32   número inteiro
//   f64   número com casas decimais
//   bool  true ou false
//   char  uma letra ou símbolo
//
// Conserte o tipo, e não o valor.

fn main() {
    let altura: i32 = 1.75;
    teste::igual!(altura, 1.75);
}
