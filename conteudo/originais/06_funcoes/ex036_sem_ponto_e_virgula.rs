// Exercício 36: O ponto e vírgula que atrapalha
//
// Um ponto e vírgula no fim faz o Rust jogar fora o valor da expressão. Por
// isso, a linha que dá o resultado de uma função não leva um.
//
// O () que aparece na mensagem de erro é o jeito do Rust de dizer "nada".

fn area(largura: i32, altura: i32) -> i32 {
    largura * altura;
}

fn main() {
    teste::igual!(area(3, 5), 15);
}
