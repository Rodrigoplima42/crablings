// Exercício 19: E, ou, não
//
// Para juntar condições:
//
//   a && b   verdadeiro se as duas forem
//   a || b   verdadeiro se pelo menos uma for
//   !a       o contrário

fn main() {
    let tem_ingresso = true;
    let idade = 15;
    let com_adulto = true;
    let entra = tem_ingresso and (idade >= 16 or com_adulto);
    teste::igual!(entra, true);
}
