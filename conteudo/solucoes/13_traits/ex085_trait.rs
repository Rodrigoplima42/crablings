// Exercício 85: Capacidades em comum
//
// Um trait é uma lista de métodos que um tipo promete ter. Outros tipos podem
// fazer a mesma promessa, cada um do seu jeito, com impl Trait for Tipo.

trait Animal {
    fn som(&self) -> String;
}

struct Gato;
struct Pato;

impl Animal for Gato {
    fn som(&self) -> String {
        "miau".to_string()
    }
}

impl Animal for Pato {
    fn som(&self) -> String {
        "quá".to_string()
    }
}

fn main() {
    teste::igual!(Gato.som(), "miau");
    teste::igual!(Pato.som(), "quá");
}
