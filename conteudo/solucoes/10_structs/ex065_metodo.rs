// Exercício 65: Métodos
//
// Um método é uma função que pertence a um tipo. Ele fica em um bloco impl, e
// o primeiro parâmetro é &self: o próprio valor, emprestado. Os campos são
// lidos com self. na frente.

struct Retangulo {
    largura: u32,
    altura: u32,
}

impl Retangulo {
    fn area(&self) -> u32 {
        self.largura * self.altura
    }
}

fn main() {
    let tela = Retangulo {
        largura: 4,
        altura: 3,
    };
    teste::igual!(tela.area(), 12);
}
