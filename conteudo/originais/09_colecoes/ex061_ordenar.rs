// Exercício 61: Ordenando
//
// O sort ordena a própria lista e não devolve nada. Por isso, não há o que
// guardar em outra variável, e a lista precisa ser mut.

fn main() {
    let notas = vec![7, 10, 4];
    let notas = notas.sort();
    teste::igual!(notas, vec![4, 7, 10]);
}
