// Exercício 85: Uma função para vários tipos
//
// Uma função genérica serve para vários tipos. O nome entre < > representa o
// tipo que vier. Depois de dois pontos, você diz do que ele precisa ser capaz.
//
// Para comparar com > e <, o trait é PartialOrd.

fn maior<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn main() {
    teste::igual!(maior(3, 8), 8);
    teste::igual!(maior(2.5, 1.5), 2.5);
    teste::igual!(maior("ana", "bia"), "bia");
}
