// Exercício 40: Emprestando
//
// Passar um String a uma função também passa a posse. Se ela só precisa olhar,
// empreste: o tipo do parâmetro ganha um & e quem chama também escreve um &.
//
// Não use clone aqui: não há por que copiar um texto só para medi-lo.

fn tamanho(texto: &String) -> usize {
    texto.len()
}

fn main() {
    let frase = String::from("bom dia");
    teste::igual!(tamanho(&frase), 7);
    teste::igual!(frase, "bom dia");
}
