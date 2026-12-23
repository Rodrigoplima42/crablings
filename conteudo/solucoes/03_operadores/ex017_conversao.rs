// Exercício 17: Convertendo números
//
// Quando os números já estão em variáveis, a conversão é feita com as:
//
//   let metros = 5;
//   let decimal = metros as f64;

fn main() {
    let quantidade: i32 = 4;
    let preco: f64 = 2.5;
    let total = quantidade as f64 * preco;
    teste::igual!(total, 10.0);
}
