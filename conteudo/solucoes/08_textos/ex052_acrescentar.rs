// Exercício 52: Acrescentando a um texto
//
// Em um String, push acrescenta uma letra, que é um char, e push_str
// acrescenta um texto.

fn main() {
    let mut risada = String::from("ha");
    risada.push_str("haha");
    risada.push('!');
    teste::igual!(risada, "hahaha!");
}
