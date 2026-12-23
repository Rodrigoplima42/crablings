// Exercício 23: O if também dá um valor
//
// Em Rust, o if pode ficar do lado direito de um let. O valor é a última
// expressão do bloco escolhido, sem ponto e vírgula. Os dois lados precisam
// dar o mesmo tipo.

fn main() {
    let socio = true;
    let preco = if socio { 10 } else { "vinte" };
    teste::igual!(preco, 10);
}
