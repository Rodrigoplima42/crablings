// Exercício 60: Um pedaço da lista
//
// Com &lista[inicio..fim] você empresta só um pedaço dela, chamado de fatia. O
// início entra e o fim fica de fora, como no for.
//
// Pegue os três do meio.

fn main() {
    let numeros = vec![10, 20, 30, 40, 50];
    let meio = &numeros[1..4];
    teste::igual!(meio, [20, 30, 40]);
}
