// Exercício 69: Funções que pertencem ao tipo
//
// Uma função dentro do impl que não recebe self não precisa de um valor pronto
// para ser chamada. Ela é chamada pelo tipo, com ::, como em String::from. É
// costume criar uma chamada new, que monta um valor novo.
//
// Dentro do impl, Self é o próprio tipo.

struct Pet {
    nome: String,
    idade: u32,
}

impl Pet {
    fn new(nome: &str) -> Self {
        Self {
            nome: nome.to_string(),
            idade: 0,
        }
    }
}

fn main() {
    let pet = Pet::new("Mingau");
    teste::igual!(pet.nome, "Mingau");
    teste::igual!(pet.idade, 0);
}
