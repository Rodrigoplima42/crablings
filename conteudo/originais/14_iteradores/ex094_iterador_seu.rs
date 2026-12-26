// Exercício 94: Um iterador seu
//
// Qualquer tipo pode ser percorrido por um for, desde que tenha o trait
// Iterator. Ele pede o tipo dos itens e um método next, que devolve
// Some(item) enquanto houver algo e None quando acabar.
//
// Este conta para trás, até 1.

struct Contagem {
    atual: u32,
}

impl Iterator for Contagem {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        todo!("devolva o número atual e diminua-o, ou None se ele for 0")
    }
}

fn main() {
    let numeros: Vec<u32> = Contagem { atual: 3 }.collect();
    teste::igual!(numeros, vec![3, 2, 1]);
}
