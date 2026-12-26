// Exercício 66: Mudando um campo
//
// Os campos são lidos e mudados com um ponto. O mut é da variável inteira: não
// dá para marcar só um campo.

struct Jogador {
    nome: String,
    pontos: u32,
}

fn main() {
    let mut jogador = Jogador {
        nome: String::from("Lia"),
        pontos: 0,
    };
    jogador.pontos += 10;
    teste::igual!(jogador.nome, "Lia");
    teste::igual!(jogador.pontos, 10);
}
