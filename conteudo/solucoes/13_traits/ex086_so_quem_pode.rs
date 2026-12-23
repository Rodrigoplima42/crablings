// Exercício 86: Só para quem cumpre a promessa
//
// Com &impl Trait, a função aceita uma referência a qualquer tipo que tenha
// aquele trait. Um tipo que não o tem é recusado, mesmo que pareça servir.

trait Preco {
    fn preco(&self) -> u32;
}

struct Livro;
struct Caneca;

impl Preco for Livro {
    fn preco(&self) -> u32 {
        40
    }
}

impl Preco for Caneca {
    fn preco(&self) -> u32 {
        25
    }
}

fn com_frete(item: &impl Preco) -> u32 {
    item.preco() + 10
}

fn main() {
    teste::igual!(com_frete(&Livro), 50);
    teste::igual!(com_frete(&Caneca), 35);
}
