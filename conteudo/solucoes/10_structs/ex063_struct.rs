// Exercício 63: Criando um tipo seu
//
// Uma struct junta, em um tipo novo, valores que andam juntos. Cada um deles é
// um campo, com nome e tipo. Ao criar um valor desse tipo, todos os campos
// precisam ser preenchidos.

struct Livro {
    titulo: String,
    paginas: u32,
}

fn main() {
    let livro = Livro {
        titulo: String::from("Dom Casmurro"),
        paginas: 256,
    };
    teste::igual!(livro.titulo, "Dom Casmurro");
    teste::igual!(livro.paginas, 256);
}
