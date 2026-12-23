// Exercício 72: Opções que guardam valores
//
// Cada opção de um enum pode guardar valores. No match, eles ganham nomes
// entre parênteses e podem ser usados do lado direito da seta.

enum Forma {
    Quadrado(u32),
    Retangulo(u32, u32),
}

fn area(forma: Forma) -> u32 {
    match forma {
        Forma::Quadrado(lado) => lado * lado,
        Forma::Retangulo(largura, altura) => largura * altura,
    }
}

fn main() {
    teste::igual!(area(Forma::Quadrado(3)), 9);
    teste::igual!(area(Forma::Retangulo(2, 5)), 10);
}
