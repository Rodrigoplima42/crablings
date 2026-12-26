// Exercício 90: Uma função sem nome
//
// Uma closure é uma função sem nome, guardada em uma variável. Os parâmetros
// vão entre barras: |x| x + 1. Diferente de uma função fn, ela enxerga as
// variáveis que estão em volta.

fn main() {
    let desconto = 3;
    fn aplicar(preco: i32) -> i32 {
        preco - desconto
    }
    teste::igual!(aplicar(10), 7);
}
