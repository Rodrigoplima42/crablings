// Exercício 87: Tipos diferentes na mesma lista
//
// Todos os itens de um Vec têm o mesmo tipo. Para misturar tipos que têm um
// trait em comum, a lista guarda caixas de "algo que tem esse trait":
//
//   Vec<Box<dyn Trait>>
//
// O dyn avisa que o tipo exato só será conhecido com o programa rodando.

trait Forma {
    fn area(&self) -> f64;
}

struct Quadrado(f64);
struct Triangulo(f64, f64);

impl Forma for Quadrado {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Forma for Triangulo {
    fn area(&self) -> f64 {
        self.0 * self.1 / 2.0
    }
}

fn main() {
    let formas: Vec<Box<dyn Forma>> = vec![Box::new(Quadrado(2.0)), Box::new(Triangulo(3.0, 4.0))];
    let mut total = 0.0;
    for forma in &formas {
        total += forma.area();
    }
    teste::igual!(total, 10.0);
}
