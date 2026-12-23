// Exercício 56: A posição que não existe
//
// As posições começam em zero. Pedir uma que não existe com lista[n] derruba o
// programa. O get é o jeito cuidadoso: ele devolve um "talvez", e o unwrap_or
// diz o que usar quando não há nada.
//
// Conserte a função para que ela devolva 0 quando a posição não existir.

fn nota(notas: &Vec<i32>, posicao: usize) -> i32 {
    *notas.get(posicao).unwrap_or(&0)
}

fn main() {
    let notas = vec![7, 9, 5];
    teste::igual!(nota(&notas, 2), 5);
    teste::igual!(nota(&notas, 3), 0);
}
