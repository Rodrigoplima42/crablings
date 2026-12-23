// Exercício 57: Mudando os itens
//
// Para mudar os itens de uma lista dentro de um for, empreste-a com &mut. Cada
// item é então uma referência, e o asterisco chega ao valor.

fn main() {
    let mut precos = vec![10, 20, 30];
    for preco in &mut precos {
        *preco += 1;
    }
    teste::igual!(precos, vec![11, 21, 31]);
}
