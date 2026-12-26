// Exercício 57: Listas que crescem
//
// Um array, escrito [1, 2, 3], tem tamanho fixo. Um Vec é uma lista que pode
// crescer: ele é criado com vec![1, 2, 3], e o push acrescenta no fim.

fn main() {
    let mut compras = vec!["pão", "leite"];
    compras.push("café");
    teste::igual!(compras.len(), 3);
}
