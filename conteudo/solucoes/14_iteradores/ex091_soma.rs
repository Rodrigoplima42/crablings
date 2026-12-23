// Exercício 91: Resumindo tudo em um valor
//
// Um iterador também pode ser resumido: count conta, max acha o maior e sum
// soma. Como a soma pode ser de vários tipos, você precisa dizer qual quer.

fn main() {
    let precos = vec![10, 25, 5];
    let total: i32 = precos.iter().sum();
    teste::igual!(total, 40);
}
