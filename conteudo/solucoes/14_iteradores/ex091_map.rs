// Exercício 91: Transformando cada item
//
// O map aplica uma closure a cada item. Ele é preguiçoso: sozinho, não faz
// nada, só descreve o que fazer. O collect é que percorre tudo e junta o
// resultado.

fn main() {
    let numeros = vec![1, 2, 3];
    let dezenas: Vec<i32> = numeros.iter().map(|n| n * 10).collect();
    teste::igual!(dezenas, vec![10, 20, 30]);
}
