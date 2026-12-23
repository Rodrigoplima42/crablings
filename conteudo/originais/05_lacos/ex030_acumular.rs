// Exercício 30: Cuidado com o let dentro do laço
//
// Um let cria uma variável nova. Se ele estiver dentro de um bloco, ela some
// quando o bloco acaba, mesmo que tenha o nome de outra que está fora.

fn main() {
    let mut soma = 0;
    for numero in 1..=4 {
        let soma = soma + numero;
    }
    teste::igual!(soma, 10);
}
